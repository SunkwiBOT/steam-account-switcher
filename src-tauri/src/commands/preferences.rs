use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::BACKUP_EXTENSION;
use steam_kit::desktop::{autostart, tray};
use steam_kit::locale::Language;
use steam_kit::logging;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};
use tauri::State;

use super::{
    build_snapshot,
    dto::{AppInfoDto, CreatedFolderDto, SnapshotDto},
};
use crate::settings::MAX_NOTE_BYTES;
use crate::state::{save_or_restore, AppState};

#[tauri::command(async)]
pub fn set_close_to_tray(
    state: State<'_, AppState>,
    close_to_tray: bool,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_close_to_tray", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().close_to_tray = close_to_tray;
            save_or_restore(&mut inner.settings, previous)?;
        }
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_update_interval(
    state: State<'_, AppState>,
    interval: UpdateInterval,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_update_interval", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().update_interval = interval;
            save_or_restore(&mut inner.settings, previous)?;
        }
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_vault_lock_interval(
    state: State<'_, AppState>,
    interval: VaultLockInterval,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_vault_lock_interval", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().vault_lock_interval = interval;
            save_or_restore(&mut inner.settings, previous)?;
        }
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_search_scope(
    state: State<'_, AppState>,
    scope: SearchScope,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_search_scope", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().search_scope = scope;
            save_or_restore(&mut inner.settings, previous)?;
        }
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_language(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    language: Language,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_language", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().language = language;
            save_or_restore(&mut inner.settings, previous)?;
        }
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn select_installation(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    index: usize,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("select_installation", || {
        state.select_installation(index)?;
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_masked(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    masked: bool,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_masked", || {
        state.set_privacy(Some(masked), None)?;
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_steam_ids_visible(
    state: State<'_, AppState>,
    visible: bool,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_steam_ids_visible", || {
        state.set_privacy(None, Some(visible))?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_vault_offer_dismissed(state: State<'_, AppState>) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_vault_offer_dismissed", || {
        {
            let mut inner = state.lock();
            let previous = inner.settings.data().clone();
            inner.settings.data_mut().vault_offer_dismissed = true;
            save_or_restore(&mut inner.settings, previous)?;
        }
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_installation_selector_shown(
    state: State<'_, AppState>,
    shown: bool,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_installation_selector_shown", || {
        state.set_installation_selector_shown(shown)?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_installation_hidden(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    root: String,
    hidden: bool,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_installation_hidden", || {
        state.set_installation_hidden(&root, hidden)?;
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn add_custom_installation(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("add_custom_installation", || {
        state.add_custom_installation(&path)?;
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn remove_custom_installation(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    root: String,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("remove_custom_installation", || {
        state.remove_custom_installation(&root)?;
        tray::refresh_menu(&app);
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn create_folder(
    state: State<'_, AppState>,
    name: String,
    color: Option<String>,
    icon: Option<String>,
) -> Result<CreatedFolderDto, ErrorCode> {
    logging::run("create_folder", || {
        let folder_id = state.create_folder(&name, color.as_deref(), icon.as_deref())?;
        Ok(CreatedFolderDto {
            folder_id,
            snapshot: build_snapshot(&state),
        })
    })
}

#[tauri::command(async)]
pub fn update_folder(
    state: State<'_, AppState>,
    id: String,
    name: String,
    color: Option<String>,
    icon: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("update_folder", || {
        state.update_folder(&id, &name, color.as_deref(), icon.as_deref())?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn delete_folder(state: State<'_, AppState>, id: String) -> Result<SnapshotDto, ErrorCode> {
    logging::run("delete_folder", || {
        state.delete_folder(&id)?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn assign_folder(
    state: State<'_, AppState>,
    steam_id: String,
    folder_id: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("assign_folder", || {
        state.set_account_folder(&steam_id, folder_id.as_deref())?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_account_color(
    state: State<'_, AppState>,
    steam_id: String,
    color: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_account_color", || {
        state.set_account_color(&steam_id, color.as_deref())?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_account_note(
    state: State<'_, AppState>,
    steam_id: String,
    note: String,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_account_note", || {
        state.set_account_note(&steam_id, &note)?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_folder_color(
    state: State<'_, AppState>,
    id: String,
    color: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_folder_color", || {
        state.set_folder_color(&id, color.as_deref())?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_folder_icon(
    state: State<'_, AppState>,
    id: String,
    icon: Option<String>,
) -> Result<SnapshotDto, ErrorCode> {
    logging::run("set_folder_icon", || {
        state.set_folder_icon(&id, icon.as_deref())?;
        Ok(build_snapshot(&state))
    })
}

#[tauri::command(async)]
pub fn set_window_active(state: State<'_, AppState>, active: bool) {
    state.set_window_active(active);
}

#[tauri::command(async)]
pub fn app_info(app: tauri::AppHandle) -> AppInfoDto {
    AppInfoDto {
        name: app.package_info().name.clone(),
        version: app.package_info().version.to_string(),
        repository: env!("CARGO_PKG_REPOSITORY").to_string(),
        backup_extension: BACKUP_EXTENSION.to_string(),
        max_note_bytes: MAX_NOTE_BYTES,
    }
}

pub fn refresh_autostart(app: &tauri::AppHandle) {
    if autostart::refresh(app).is_err() {
        logging::write("autostart: refresh_failed");
    }
}

#[tauri::command(async)]
pub fn autostart_status(app: tauri::AppHandle) -> Result<bool, ErrorCode> {
    logging::read("autostart_status", || Ok(autostart::status(&app)?))
}

#[tauri::command(async)]
pub fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<bool, ErrorCode> {
    logging::run("set_autostart", || Ok(autostart::set(&app, enabled)?))
}

// ! Without `async`: it must run on the main thread.
#[tauri::command]
pub fn tray_shown(app: tauri::AppHandle) -> bool {
    tray::is_shown(&app)
}
