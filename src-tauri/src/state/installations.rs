use std::path::Path;
use std::sync::{Arc, Mutex};

use steam_core::accounts::SteamManager;
use steam_core::error_code::ErrorCode;
use steam_core::model::{SteamAccount, SteamInstallation};
use steam_core::pathdetect;
use steam_core::playtime::PlaytimeTracker;

use super::{build_tracker, root_key, same_path, save_or_restore, AppState, Inner};
use crate::avatars::{self, FileStamp};
use crate::failures;

// ! Steam's files are read without the state lock, so another installation can be selected before the result is stored.
fn is_current(inner: &Inner, manager: &Arc<SteamManager>) -> bool {
    inner
        .manager
        .as_ref()
        .is_some_and(|current| Arc::ptr_eq(current, manager))
}

fn avatar_stamps(accounts: &[SteamAccount]) -> Vec<Option<FileStamp>> {
    accounts
        .iter()
        .map(|account| account.avatar_path.as_deref().and_then(avatars::stamp))
        .collect()
}

impl AppState {
    pub fn reload_installations(&self) {
        let (wanted, hidden, custom_paths) = {
            let inner = self.lock();
            let current = inner
                .manager
                .as_ref()
                .map(|manager| root_key(&manager.installation));
            let settings = inner.settings.data();
            (
                [inner.preferred_installation.clone(), current],
                settings.hidden_installations.clone(),
                settings.custom_installations.clone(),
            )
        };

        let detected = pathdetect::detect_all();
        let mut custom: Vec<SteamInstallation> = Vec::new();
        let mut unusable: Vec<(String, ErrorCode)> = Vec::new();
        for path in custom_paths {
            let installation = match pathdetect::from_custom_path(Path::new(&path)) {
                Ok(installation) => installation,
                Err(error) => {
                    unusable.push((path, error));
                    continue;
                }
            };
            let key = root_key(&installation);
            if !custom.iter().any(|known| root_key(known) == key) {
                custom.push(installation);
            }
        }

        let mut installations: Vec<SteamInstallation> = detected
            .iter()
            .filter(|installation| {
                let key = root_key(installation);
                !hidden.iter().any(|entry| same_path(entry, &key))
            })
            .cloned()
            .collect();

        for installation in &custom {
            let key = root_key(installation);
            if !installations
                .iter()
                .any(|existing| root_key(existing) == key)
            {
                installations.push(installation.clone());
            }
        }

        custom.retain(|installation| {
            let key = root_key(installation);
            !detected.iter().any(|known| root_key(known) == key)
        });
        unusable.retain(|(path, _)| {
            !detected
                .iter()
                .any(|known| same_path(path, &root_key(known)))
        });

        // ! The preferred installation comes first, so showing
        // it again after hiding it brings the selection back.
        let selected = wanted
            .iter()
            .flatten()
            .find_map(|root| {
                installations
                    .iter()
                    .position(|installation| root_key(installation) == *root)
            })
            .unwrap_or(0);

        {
            let mut inner = self.lock();
            inner.detected = detected;
            inner.custom = custom;
            inner.unusable = unusable;
            inner.installations = installations;
            inner.selected = selected;
            if inner.preferred_installation.is_none() {
                inner.preferred_installation = inner.installations.get(selected).map(root_key);
            }
        }

        if let Err(error) = self.activate_installation(selected) {
            let mut inner = self.lock();
            inner.manager = None;
            inner.accounts.clear();
            inner.avatars.clear();
            inner.tracker = None;
            inner.accounts_error = Some(error);
        }
    }

    pub fn select_installation(&self, index: usize) -> Result<(), ErrorCode> {
        self.activate_installation(index)?;

        let mut inner = self.lock();
        inner.preferred_installation = inner
            .manager
            .as_ref()
            .map(|manager| root_key(&manager.installation));
        Ok(())
    }

    fn activate_installation(&self, index: usize) -> Result<(), ErrorCode> {
        let _switch = self.tracking_switch();
        let (installation, already_active) = {
            let mut inner = self.lock();
            let installation = inner
                .installations
                .get(index)
                .cloned()
                .ok_or(ErrorCode::NoSteamInstallation)?;
            let already_active = inner.tracker.is_some()
                && inner
                    .manager
                    .as_ref()
                    .is_some_and(|manager| manager.installation == installation);
            if already_active {
                inner.selected = index;
            }
            (installation, already_active)
        };
        // ! Replacing the tracker would end the sessions of the games being played.
        if already_active {
            self.refresh_accounts();
            return Ok(());
        }

        let manager = Arc::new(SteamManager::new(installation.clone()));
        let (accounts, accounts_error) = match manager.list_accounts() {
            Ok(accounts) => (accounts, None),
            Err(error) => {
                let code = failures::log("select_installation", &error);
                (Vec::new(), Some(code))
            }
        };
        let avatars = avatar_stamps(&accounts);
        let auto_login_user = manager.auto_login_user().unwrap_or_default();

        // ! The I/O runs without the state lock, which the
        // tray menu and the window close handler take too.
        let (previous_tracker, monitor, tracking_enabled) = {
            let inner = self.lock();
            (
                inner.tracker.clone(),
                Arc::clone(&inner.monitor),
                inner.settings.data().tracking_enabled,
            )
        };
        if let Some(tracker) = &previous_tracker {
            tracker
                .lock()
                .map_err(|_| ErrorCode::PlaytimeBusy)?
                .set_enabled(false)
                .map_err(|error| failures::log("select_installation", &error))?;
        }
        let tracker = Arc::new(Mutex::new(build_tracker(
            &manager,
            self.database.clone(),
            monitor,
            tracking_enabled,
        )));

        let mut inner = self.lock();
        inner.selected = index;
        inner.manager = Some(manager);
        inner.tracker = Some(tracker);
        inner.accounts = accounts;
        inner.avatars = avatars;
        inner.accounts_error = accounts_error;
        inner.auto_login_user = auto_login_user;
        Ok(())
    }

    pub fn set_installation_selector_shown(&self, shown: bool) -> Result<(), ErrorCode> {
        let mut inner = self.lock();
        let previous = inner.settings.data().clone();
        inner.settings.data_mut().show_installation_selector = shown;
        save_or_restore(&mut inner.settings, previous)
    }

    pub fn set_installation_hidden(&self, root: &str, hidden: bool) -> Result<(), ErrorCode> {
        {
            let mut inner = self.lock();
            let previous = inner.settings.data().clone();
            let settings = inner.settings.data_mut();
            if hidden {
                settings.hide(root);
            } else {
                settings.show(root);
            }
            save_or_restore(&mut inner.settings, previous)?;
        }
        self.reload_installations();
        Ok(())
    }

    pub fn add_custom_installation(&self, path: &str) -> Result<String, ErrorCode> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err(ErrorCode::SteamFolderRequired);
        }

        let installation = pathdetect::from_custom_path(Path::new(trimmed))?;
        let key = root_key(&installation);

        {
            let mut inner = self.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().add_custom(&key);
            save_or_restore(&mut inner.settings, previous)?;
        }
        self.reload_installations();
        Ok(key)
    }

    pub fn remove_custom_installation(&self, root: &str) -> Result<(), ErrorCode> {
        let custom_paths = self.lock().settings.data().custom_installations.clone();
        // ! A folder can be saved under one that holds it, and is then found below it.
        let above: Vec<String> = custom_paths
            .into_iter()
            .filter(|path| {
                pathdetect::from_custom_path(Path::new(path))
                    .is_ok_and(|installation| root_key(&installation) == root)
            })
            .collect();

        {
            let mut inner = self.lock();
            let previous = inner.settings.data().clone();
            let settings = inner.settings.data_mut();
            settings.remove_custom(root);
            settings
                .custom_installations
                .retain(|path| !above.contains(path));
            save_or_restore(&mut inner.settings, previous)?;
            inner
                .preferred_installation
                .take_if(|preferred| same_path(preferred, root));
        }
        self.reload_installations();
        Ok(())
    }

    pub fn refresh_accounts(&self) -> bool {
        let manager = self.lock().manager.clone();
        let Some(manager) = manager else {
            return false;
        };

        match manager.list_accounts() {
            Ok(accounts) => {
                let avatars = avatar_stamps(&accounts);
                let auto_login_user = manager.auto_login_user().unwrap_or_default();
                let mut inner = self.lock();
                if !is_current(&inner, &manager) {
                    return false;
                }
                let changed = inner.accounts != accounts
                    || inner.avatars != avatars
                    || inner.auto_login_user != auto_login_user
                    || inner.accounts_error.is_some();
                inner.accounts = accounts;
                inner.avatars = avatars;
                inner.auto_login_user = auto_login_user;
                inner.accounts_error = None;
                changed
            }
            Err(error) => {
                let code = error.code();
                let mut inner = self.lock();
                if !is_current(&inner, &manager) {
                    return false;
                }
                let changed = inner.accounts_error != Some(code);
                if changed {
                    failures::log("refresh_accounts", &error);
                }
                inner.accounts_error = Some(code);
                changed
            }
        }
    }

    pub fn follow_changes(&self) -> bool {
        let accounts = self.refresh_accounts();
        let vault = self.read_vault_again();
        accounts || vault
    }

    // ! Enumerates every process: never called with the state lock held, which the tray and the window close handler need.
    pub fn is_steam_running(&self) -> bool {
        let manager = self.lock().manager.clone();
        manager.is_some_and(|manager| manager.is_steam_running())
    }

    pub fn tracker(&self) -> Option<Arc<Mutex<PlaytimeTracker>>> {
        self.lock().tracker.clone()
    }

    pub fn close_tracker(&self) {
        if let Some(tracker) = self.tracker() {
            if let Ok(mut tracker) = tracker.lock() {
                if let Err(error) = tracker.close() {
                    failures::log("playtime_close", &error);
                }
            }
        }
    }
}
