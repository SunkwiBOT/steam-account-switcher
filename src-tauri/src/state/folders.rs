use steam_core::error_code::ErrorCode;
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::folders::Folders;

use super::{save_or_restore, AppState};
use crate::retained_accounts::SAVED_GUARD_FOLDER_ID;

impl AppState {
    fn change_folders<T>(
        &self,
        change: impl FnOnce(&mut Folders) -> Result<T, KitCode>,
    ) -> Result<T, ErrorCode> {
        let mut inner = self.lock();
        let mut folders = inner.settings.data().folders.clone();
        let changed = change(&mut folders)?;

        let previous = inner.settings.data().clone();
        inner.settings.data_mut().folders = folders;
        save_or_restore(&mut inner.settings, previous)?;
        Ok(changed)
    }

    fn change_folder(
        &self,
        id: &str,
        change: impl FnOnce(&mut Folders) -> Result<(), KitCode>,
    ) -> Result<(), ErrorCode> {
        if id == SAVED_GUARD_FOLDER_ID {
            return Err(ErrorCode::ProtectedFolder);
        }

        self.change_folders(change)
    }

    pub fn create_folder(
        &self,
        name: &str,
        color: Option<&str>,
        icon: Option<&str>,
    ) -> Result<String, ErrorCode> {
        self.change_folders(|folders| folders.create(name, color, icon))
    }

    pub fn update_folder(
        &self,
        id: &str,
        name: &str,
        color: Option<&str>,
        icon: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.change_folder(id, |folders| folders.update(id, name, color, icon))
    }

    pub fn delete_folder(&self, id: &str) -> Result<(), ErrorCode> {
        self.change_folder(id, |folders| {
            folders.delete(id);
            Ok(())
        })
    }

    pub fn set_folder_color(&self, id: &str, color: Option<&str>) -> Result<(), ErrorCode> {
        self.change_folder(id, |folders| folders.set_color(id, color))
    }

    pub fn set_folder_icon(&self, id: &str, icon: Option<&str>) -> Result<(), ErrorCode> {
        self.change_folder(id, |folders| folders.set_icon(id, icon))
    }

    pub fn set_account_folder(
        &self,
        steam_id: &str,
        folder: Option<&str>,
    ) -> Result<(), ErrorCode> {
        if folder == Some(SAVED_GUARD_FOLDER_ID) || !self.is_local_account(steam_id) {
            return Err(ErrorCode::SavedAccountFolder);
        }

        self.change_folders(|folders| {
            folders.assign(steam_id, folder);
            Ok(())
        })
    }

    pub fn set_account_color(&self, steam_id: &str, color: Option<&str>) -> Result<(), ErrorCode> {
        if color.is_some() && !self.is_known_account(steam_id) {
            return Err(ErrorCode::InvalidSteamId);
        }

        self.change_folders(|folders| {
            folders.set_account_color(steam_id, color);
            Ok(())
        })
    }

    fn is_known_account(&self, steam_id: &str) -> bool {
        let (configured, indexed) = {
            let guard = self.authenticator();
            (
                [guard.configured_ids(), guard.pending_ids()].concat(),
                guard.status().indexed,
            )
        };
        let inner = self.lock();

        inner
            .accounts
            .iter()
            .any(|account| account.steam_id == steam_id)
            || configured.iter().any(|id| id == steam_id)
            || (!indexed
                && inner
                    .settings
                    .data()
                    .guard_account_profiles
                    .contains_key(steam_id))
    }

    pub fn set_account_note(&self, steam_id: &str, note: &str) -> Result<(), ErrorCode> {
        if !note.trim().is_empty() && !self.is_known_account(steam_id) {
            return Err(ErrorCode::InvalidSteamId);
        }

        let mut inner = self.lock();
        let previous = inner.settings.data().clone();
        inner.settings.data_mut().set_account_note(steam_id, note)?;
        save_or_restore(&mut inner.settings, previous)
    }
}
