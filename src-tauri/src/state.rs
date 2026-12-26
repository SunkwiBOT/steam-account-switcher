mod folders;
mod installations;
mod runtime;
mod vault;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use steam_core::accounts::SteamManager;
use steam_core::error_code::ErrorCode;
use steam_core::metadata::RankStore;
use steam_core::model::{same_path, SteamAccount, SteamInstallation};
use steam_core::playtime::{system_clock, AccountProvider, PlaytimeTracker, ProbeRef};
use steam_core::processes::ProcessMonitor;
use steam_core::schema::SCHEMA;
use steam_core::APP;
use steam_kit::authenticator::{Authenticator, ClockMark};
use steam_kit::desktop::exit::{ExitGate, ExitRefusal};
use steam_kit::desktop::startup::{self, StartupTexts};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::logging;
use steam_kit::steps::{StepGate, UpdateInstallGuard};
use steam_kit::storage::Database;
use tauri::{AppHandle, Manager};

use crate::avatars::FileStamp;
use crate::settings::{Settings, SettingsStore};
use crate::steam_stop::StopAnswer;
use crate::{catalog, failures};

pub(crate) fn save_or_restore(
    settings: &mut SettingsStore,
    previous: Settings,
) -> Result<(), ErrorCode> {
    settings.save().inspect_err(|_| {
        *settings.data_mut() = previous;
    })
}

pub fn root_key(installation: &SteamInstallation) -> String {
    steam_core::model::resolve(&installation.root)
        .display()
        .to_string()
}

pub fn active_account_for(manager: &SteamManager) -> Option<SteamAccount> {
    manager.most_recently_played_account().ok().flatten()
}

pub struct Inner {
    pub detected: Vec<SteamInstallation>,
    pub custom: Vec<SteamInstallation>,
    pub unusable: Vec<(String, ErrorCode)>,
    pub installations: Vec<SteamInstallation>,
    pub selected: usize,
    pub preferred_installation: Option<String>,
    pub manager: Option<Arc<SteamManager>>,
    pub accounts: Vec<SteamAccount>,
    // ! One per account: Steam replaces a picture under the same name.
    pub avatars: Vec<Option<FileStamp>>,
    pub auto_login_user: String,
    pub ranks: RankStore,
    pub tracker: Option<Arc<Mutex<PlaytimeTracker>>>,
    pub monitor: Arc<Mutex<ProcessMonitor>>,
    pub accounts_error: Option<ErrorCode>,
    pub unlocked_at: Option<ClockMark>,
    // ! Tried again every second: only a new reason to refuse the lock is worth a log line.
    lock_refusal: Option<KitCode>,
    pub settings: SettingsStore,
}

pub struct AppState {
    pub database: Database,
    inner: Mutex<Inner>,
    snapshot_revision: AtomicU64,
    // ! Own mutex, so a long network call never blocks the account list.
    authenticator: Mutex<Authenticator>,
    window_active: AtomicBool,
    // ! Serializes operations that stop Steam or change its login files.
    switching: Arc<AtomicBool>,
    pub(crate) stop_answer: StopAnswer,
    // ! The app must not exit during a step, or a link Steam already accepted could be lost.
    pub(crate) steps: StepGate,
    frontend_ready: AtomicBool,
    corrupt_db_backup: Mutex<Option<String>>,
    // ! Held for a whole change of the tracker: a toggle and an installation switch
    // racing each other must not leave the setting and the live tracker disagreeing.
    tracking_switch: Mutex<()>,
}

pub struct SteamOperationGuard(Arc<AtomicBool>);

impl SteamOperationGuard {
    fn acquire(busy: Arc<AtomicBool>) -> Result<Self, ErrorCode> {
        busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self(busy))
            .map_err(|_| ErrorCode::SteamOperationBusy)
    }
}

impl Drop for SteamOperationGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl AppState {
    pub fn new(database_path: &Path) -> Self {
        let opened = startup::open_database(
            APP.name,
            env!("CARGO_PKG_REPOSITORY"),
            database_path,
            &SCHEMA,
            startup_texts,
        );
        let corrupt_db_backup = opened.backup_name();
        let database = opened.database;
        let settings = SettingsStore::load(database.clone());
        let state = Self {
            database: database.clone(),
            inner: Mutex::new(Inner {
                detected: Vec::new(),
                custom: Vec::new(),
                unusable: Vec::new(),
                installations: Vec::new(),
                selected: 0,
                preferred_installation: None,
                manager: None,
                accounts: Vec::new(),
                avatars: Vec::new(),
                auto_login_user: String::new(),
                ranks: RankStore::load(database.clone()),
                tracker: None,
                monitor: Arc::new(Mutex::new(ProcessMonitor::new())),
                accounts_error: None,
                unlocked_at: None,
                lock_refusal: None,
                settings,
            }),
            snapshot_revision: AtomicU64::new(0),
            authenticator: Mutex::new(Authenticator::new(database, APP)),
            window_active: AtomicBool::new(true),
            switching: Arc::new(AtomicBool::new(false)),
            stop_answer: StopAnswer::default(),
            steps: StepGate::default(),
            frontend_ready: AtomicBool::new(false),
            corrupt_db_backup: Mutex::new(corrupt_db_backup),
            tracking_switch: Mutex::new(()),
        };
        state.reload_installations();
        state
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn locale(&self) -> &'static str {
        self.lock().settings.data().language.resolved()
    }

    pub(crate) fn tracking_switch(&self) -> MutexGuard<'_, ()> {
        self.tracking_switch
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    pub fn take_corrupt_db_backup(&self) -> Option<String> {
        self.corrupt_db_backup
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
    }

    pub fn mark_frontend_ready(&self) -> bool {
        !self.frontend_ready.swap(true, Ordering::SeqCst)
    }

    pub fn begin_update_install(&self) -> Result<UpdateInstallGuard<'_>, ErrorCode> {
        let install = self.steps.begin_update_install()?;

        match self.exit_blocker() {
            Some(reason) => Err(reason),
            None => Ok(install),
        }
    }

    fn exit_blocker(&self) -> Option<ErrorCode> {
        if self.is_switching() {
            return Some(ErrorCode::SteamOperationBusy);
        }
        if self.steps.any() {
            return Some(ErrorCode::LinkInFlight);
        }

        let saved = self.authenticator().save_unsaved_changes();
        saved
            .err()
            .map(|error| logging::auth_error("save_unsaved_changes", &error).into())
    }
}

pub const EXIT: ExitGate = ExitGate {
    title: APP.name,
    refusal: exit_refusal,
};

fn exit_refusal(app: &AppHandle) -> Option<ExitRefusal> {
    let state = app.state::<AppState>();
    let reason = state.exit_blocker()?;
    let message = match reason {
        ErrorCode::SteamOperationBusy => "exit_blocked_steam_operation",
        ErrorCode::LinkInFlight => "exit_blocked_link_in_flight",
        _ => "error_authenticator_not_saved",
    };

    Some(ExitRefusal {
        reason: reason.as_str(),
        message: catalog::text(state.locale(), message),
    })
}

fn startup_texts(locale: &'static str) -> StartupTexts {
    StartupTexts {
        newer: catalog::text(locale, "startup_database_newer"),
        download: catalog::text(locale, "startup_download_latest"),
        quit: catalog::text(locale, "startup_quit"),
        in_use: catalog::text(locale, "error_database_in_use"),
        failed: catalog::text(locale, "startup_database_open_failed"),
    }
}

pub(crate) fn process_probe(
    monitor: Arc<Mutex<ProcessMonitor>>,
    installation: SteamInstallation,
) -> ProbeRef {
    Arc::new(move |pid| {
        monitor
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .logged_process_facts(&installation, pid)
    })
}

pub(crate) fn build_tracker(
    manager: &Arc<SteamManager>,
    database: Database,
    monitor: Arc<Mutex<ProcessMonitor>>,
    enabled: bool,
) -> PlaytimeTracker {
    let provider: AccountProvider = {
        let manager = Arc::clone(manager);
        Arc::new(move || active_account_for(&manager))
    };

    let tracker = PlaytimeTracker::with_tracking(
        &manager.installation,
        database,
        system_clock(),
        process_probe(monitor, manager.installation.clone()),
        provider,
        enabled,
    );
    if let Some(error) = tracker.unread() {
        failures::log("load_playtime", error);
    }
    tracker
}
