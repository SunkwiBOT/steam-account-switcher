use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use steam_core::accounts::SteamManager;
use steam_core::error_code::ErrorCode;
use steam_core::model::SteamAccount;
use steam_core::pathdetect;
use steam_core::processes::StopOrder;
use steam_kit::logging;

use super::{save_or_restore, AppState, SteamOperationGuard};
use crate::failures;

impl AppState {
    // ! Taken before anything a snapshot holds is read, so that the page can discard an older answer.
    pub fn next_snapshot_revision(&self) -> u64 {
        self.snapshot_revision.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn set_privacy(
        &self,
        masked: Option<bool>,
        visible_ids: Option<bool>,
    ) -> Result<(), ErrorCode> {
        let mut inner = self.lock();
        let previous = inner.settings.data().clone();
        if let Some(masked) = masked {
            inner.settings.data_mut().show_account_names = !masked;
        }
        if let Some(visible) = visible_ids {
            inner.settings.data_mut().show_steam_ids = visible;
        }
        save_or_restore(&mut inner.settings, previous)
    }

    pub fn display_accounts(&self) -> Vec<SteamAccount> {
        let (mut ids, stored, indexed) = {
            let mut guard = self.authenticator();
            guard.read_again_if_unread();
            if let Some(warning) = guard.take_recovery_warning() {
                logging::write(&format!("action=recover_link status=failed {warning}"));
            }
            (
                [guard.configured_ids(), guard.pending_ids()].concat(),
                guard.accounts(),
                guard.status().indexed,
            )
        };
        let mut inner = self.lock();
        let local = inner.accounts.clone();
        let previous = inner.settings.data().clone();
        if !indexed {
            ids.extend(
                previous
                    .guard_account_profiles
                    .keys()
                    .filter(|id| !ids.contains(id))
                    .cloned()
                    .collect::<Vec<_>>(),
            );
        }
        let profiles = &mut inner.settings.data_mut().guard_account_profiles;
        let changed = crate::retained_accounts::remember_profiles(profiles, &local, &stored, &ids);
        let accounts = crate::retained_accounts::display_accounts(&local, &ids, profiles);
        if changed {
            // ! A failure is logged by the save itself, and the next call tries again.
            let _ = save_or_restore(&mut inner.settings, previous);
        }
        accounts
    }

    pub fn is_local_account(&self, steam_id: &str) -> bool {
        self.lock()
            .accounts
            .iter()
            .any(|account| account.steam_id == steam_id)
    }

    // ! What the user wrote about an account goes with the last thing that shows it: its
    // authenticator, its unfinished link or its line in a Steam installation. Not being able to tell counts as still there.
    pub fn forget_what_is_left(&self, steam_id: &str) {
        let held = {
            let vault = self.authenticator();
            !vault.status().indexed
                || vault
                    .configured_ids()
                    .into_iter()
                    .chain(vault.pending_ids())
                    .any(|id| id == steam_id)
        };
        if held {
            return;
        }

        let listed = self.may_be_listed_by_steam(steam_id);
        if !listed {
            let ranks = self.lock().ranks.clone();
            match ranks.delete_rank(steam_id) {
                Ok(()) => self.lock().ranks.forget(steam_id),
                Err(error) => {
                    failures::log("forget_account", &error);
                }
            }
        }

        let mut inner = self.lock();
        let previous = inner.settings.data().clone();
        let settings = inner.settings.data_mut();
        settings.guard_account_profiles.remove(steam_id);
        if !listed {
            settings.folders.forget_account(steam_id);
            settings.account_notes.remove(steam_id);
        }

        if let Err(error) = save_or_restore(&mut inner.settings, previous) {
            logging::write(&format!(
                "action=forget_account status=failed error={error}"
            ));
        }
    }

    // ! Hidden installations and unplugged disks too: what they list comes back with them.
    // A saved folder that is there without a Steam in it lists nobody.
    fn may_be_listed_by_steam(&self, steam_id: &str) -> bool {
        if self.is_local_account(steam_id) {
            return true;
        }

        let (installations, custom_paths) = {
            let inner = self.lock();
            (
                [inner.detected.as_slice(), &inner.custom].concat(),
                inner.settings.data().custom_installations.clone(),
            )
        };

        custom_paths.iter().any(|path| {
            pathdetect::from_custom_path(Path::new(path))
                .is_err_and(|error| error == ErrorCode::FolderNotFound)
        }) || installations.into_iter().any(|installation| {
            !installation.root.is_dir()
                || SteamManager::new(installation)
                    .find_by_steam_id(steam_id)
                    .map_or(true, |account| account.is_some())
        })
    }

    pub fn set_window_active(&self, active: bool) {
        self.window_active.store(active, Ordering::Relaxed);
    }

    pub fn window_active(&self) -> bool {
        self.window_active.load(Ordering::Relaxed)
    }

    pub fn begin_steam_operation(&self) -> Result<SteamOperationGuard, ErrorCode> {
        let operation = SteamOperationGuard::acquire(Arc::clone(&self.switching))?;
        // ! The switch is marked before the gate is read, as an install closes the gate before it looks for a switch: one of the two always sees the other.
        if self.steps.is_closed() {
            return Err(ErrorCode::SteamOperationBusy);
        }
        self.stop_answer.set(StopOrder::Wait);

        Ok(operation)
    }

    pub fn is_switching(&self) -> bool {
        self.switching.load(Ordering::SeqCst)
    }
}
