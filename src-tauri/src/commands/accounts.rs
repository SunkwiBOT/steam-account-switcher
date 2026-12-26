use steam_core::accounts::SwitchOutcomeKind;
use steam_core::error::SteamError;
use steam_core::error_code::ErrorCode;
use steam_core::model::{SteamAccount, SteamInstallation};
use steam_core::processes::{self, StopOrder};
use steam_kit::desktop::tray;
use steam_kit::{events, logging};
use tauri::{Emitter, State};

use super::{
    build_snapshot,
    dto::{SnapshotDto, SwitchResultDto},
};
use crate::failures;
use crate::state::AppState;
use crate::steam_guard::on_worker;
use crate::steam_stop::SteamStop;

const FORGET_ACTION: &str = "forget_saved_account";

pub(crate) fn login_name(state: &AppState, steam_id: &str) -> Result<String, ErrorCode> {
    login_name_for(&state.display_accounts(), steam_id)
}

fn login_name_for(accounts: &[SteamAccount], steam_id: &str) -> Result<String, ErrorCode> {
    accounts
        .iter()
        .find(|account| account.steam_id == steam_id)
        .map(|account| account.account_name.clone())
        .filter(|name| !name.is_empty())
        .ok_or(ErrorCode::AccountUnavailable)
}

#[tauri::command(async)]
pub fn account_login_name(
    state: State<'_, AppState>,
    steam_id: String,
) -> Result<String, ErrorCode> {
    logging::read("account_login_name", || login_name(&state, &steam_id))
}

fn watch_start(app: tauri::AppHandle, installation: &SteamInstallation) {
    processes::watch_start(installation.clone(), move || {
        let _ = app.emit("steam-keeps-closing", ());
    });
}

// ! A failure half-way has already changed Steam's files.
fn read_accounts_after<T>(
    state: &AppState,
    action: &'static str,
    result: Result<Result<T, SteamError>, tauri::Error>,
) -> Result<T, ErrorCode> {
    state.refresh_accounts();

    result
        .map_err(|_| ErrorCode::WorkerFailed)?
        .map_err(|error| failures::log(action, &error))
}

// ! A page only takes the snapshot of a success.
fn show_accounts_after<T>(app: &tauri::AppHandle, result: &Result<T, ErrorCode>) {
    tray::refresh_menu(app);
    if result.is_err() {
        let _ = app.emit(events::ACCOUNTS_CHANGED, ());
    }
}

#[tauri::command]
pub async fn add_steam_account(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run_async("add_steam_account", async {
        let operation = state.begin_steam_operation()?;
        let manager = state
            .lock()
            .manager
            .clone()
            .ok_or(ErrorCode::NoSteamInstallation)?;

        let stop = SteamStop::new(&app, state.stop_answer.clone());
        let watched = app.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let _operation = operation;
            let started = manager.add_account(&stop);
            if started.is_ok() {
                watch_start(watched, &manager.installation);
            }
            started
        })
        .await;

        let started = read_accounts_after(&state, "add_steam_account", result);
        show_accounts_after(&app, &started);
        started?;
        Ok(build_snapshot(&state))
    })
    .await
}

#[tauri::command]
pub async fn running_steam_games(state: State<'_, AppState>) -> Result<Vec<String>, ErrorCode> {
    logging::run_async("running_steam_games", async {
        // ! The selected installation alone: a switch closes no other Steam.
        let (installation, monitor) = {
            let inner = state.lock();
            let manager = inner
                .manager
                .as_ref()
                .ok_or(ErrorCode::NoSteamInstallation)?;
            (
                manager.installation.clone(),
                std::sync::Arc::clone(&inner.monitor),
            )
        };
        tauri::async_runtime::spawn_blocking(move || {
            // ! The shared monitor, not a new one: it alone dates processes as
            // the clock did before a correction, like the log lines written then.
            let probe = crate::state::process_probe(monitor, installation.clone());
            let events = steam_core::playtime::running_game_events(
                &installation.game_log_path(),
                probe.as_ref(),
            )
            .map_err(|error| failures::log("running_steam_games", &error))?;
            let catalog = steam_core::games::SteamGameCatalog::new(&installation);

            let mut games = std::collections::BTreeMap::new();
            for event in events {
                games
                    .entry(event.app_id.clone())
                    .or_insert_with(|| catalog.display_name_for(&event.app_id));
            }
            Ok(games.into_values().collect())
        })
        .await
        .map_err(|_| ErrorCode::WorkerFailed)?
    })
    .await
}

#[tauri::command]
pub async fn switch_account(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    steam_id: String,
) -> Result<SwitchResultDto, ErrorCode> {
    logging::run_async("switch_account", async {
        let operation = state.begin_steam_operation()?;
        let manager = state
            .lock()
            .manager
            .clone()
            .ok_or(ErrorCode::NoSteamInstallation)?;

        let identifier = steam_id.clone();
        let stop = SteamStop::new(&app, state.stop_answer.clone());
        let watched = app.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let _operation = operation;
            let asks_which_account = manager.asks_which_account();
            let switched = manager.switch_account(&identifier, &stop);
            if matches!(&switched, Ok(outcome) if outcome.kind() != SwitchOutcomeKind::AlreadyActive)
            {
                watch_start(watched, &manager.installation);
            }
            switched.map(|outcome| (outcome, asks_which_account))
        })
        .await;

        let switched = read_accounts_after(&state, "switch_account", result);
        show_accounts_after(&app, &switched);
        let (outcome, asks_which_account) = switched?;

        logging::write(&format!(
            "action=switch_account outcome={:?} steam_asks_which_account={}",
            outcome.kind(),
            asks_which_account
                .as_ref()
                .map_or("unknown", |asks| if *asks { "yes" } else { "no" })
        ));
        Ok(SwitchResultDto {
            snapshot: build_snapshot(&state),
            outcome: outcome.kind(),
            steam_asks_which_account: asks_which_account.unwrap_or(false),
        })
    })
    .await
}

#[tauri::command]
pub async fn remove_account(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    steam_id: String,
    cleanup_userdata: bool,
) -> Result<SnapshotDto, ErrorCode> {
    let stop = SteamStop::new(&app, state.stop_answer.clone());
    let removed = remove_account_for(&state, &steam_id, cleanup_userdata, stop).await;
    show_accounts_after(&app, &removed);
    removed
}

async fn remove_account_for(
    state: &AppState,
    steam_id: &str,
    cleanup_userdata: bool,
    stop: SteamStop,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run_async("remove_account", async {
        let operation = state.begin_steam_operation()?;
        state.display_accounts();
        let manager = state
            .lock()
            .manager
            .clone()
            .ok_or(ErrorCode::NoSteamInstallation)?;

        let identifier = steam_id.to_string();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let _operation = operation;
            manager.remove_account(&identifier, cleanup_userdata, &stop)
        })
        .await;

        read_accounts_after(state, "remove_account", result)?;
        state.forget_what_is_left(steam_id);
        Ok(build_snapshot(state))
    })
    .await
}

#[tauri::command]
pub fn answer_steam_closing(state: State<'_, AppState>, force: bool) -> Result<(), ErrorCode> {
    logging::run("answer_steam_closing", || {
        state.stop_answer.set(if force {
            StopOrder::Force
        } else {
            StopOrder::GiveUp
        });
        Ok(())
    })
}

#[tauri::command]
pub async fn forget_saved_account(
    app: tauri::AppHandle,
    steam_id: String,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker(app, FORGET_ACTION, move |guard| {
        let snapshot = forget_saved_account_for(guard.state, &steam_id)?;
        tray::refresh_menu(guard.app);
        Ok(snapshot)
    })
    .await
}

fn forget_saved_account_for(state: &AppState, steam_id: &str) -> Result<SnapshotDto, ErrorCode> {
    let _operation = state.begin_steam_operation()?;
    let manager = state.lock().manager.clone();
    let local = state.is_local_account(steam_id)
        || match manager {
            Some(manager) => manager
                .find_by_steam_id(steam_id)
                .map_err(|error| failures::log(FORGET_ACTION, &error))?
                .is_some(),
            None => false,
        };

    let failed = |error| logging::auth_error(FORGET_ACTION, &error);
    let unfinished = {
        let mut vault = state.authenticator();
        // ! An account Steam still lists loses only a link it never finished.
        if local && !vault.pending_ids().iter().any(|id| id == steam_id) {
            return Err(ErrorCode::AccountLocal);
        }
        vault.forget_local(steam_id).map_err(failed)?
    };
    if let Some(mut link) = unfinished {
        let active = link.is_active_on_steam();
        state
            .authenticator()
            .settle_unfinished(link, active)
            .map_err(failed)?;
    }

    state.forget_what_is_left(steam_id);
    Ok(build_snapshot(state))
}

#[tauri::command(async)]
pub fn set_rank(
    state: State<'_, AppState>,
    steam_id: String,
    template: String,
    rank: String,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_rank", || {
        let (account, ranks) = {
            let inner = state.lock();
            let account = inner
                .accounts
                .iter()
                .find(|account| account.steam_id == steam_id)
                .cloned()
                .ok_or(ErrorCode::AccountUnavailable)?;
            (account, inner.ranks.clone())
        };

        let choice = ranks
            .save_rank(&account, &template, &rank)
            .map_err(|error| failures::log("set_rank", &error))?;
        state.lock().ranks.apply(&account, choice);
        Ok(build_snapshot(&state))
    })
}
