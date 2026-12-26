use steam_core::error_code::ErrorCode;
use steam_kit::desktop::release_notes::ReleaseNotes;
use steam_kit::desktop::updates::{self, PendingUpdate, UpdateInfoDto};
use steam_kit::logging;
use steam_kit::util::now_unix;
use tauri::{AppHandle, State};

use crate::state::{save_or_restore, AppState};

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    state: State<'_, AppState>,
    release_notes: State<'_, ReleaseNotes>,
) -> Result<Option<UpdateInfoDto>, ErrorCode> {
    let found = updates::check(&app, &release_notes).await?;

    let mut inner = state.lock();
    let previous = inner.settings.data().clone();
    inner.settings.data_mut().last_update_check_at = Some(now_unix() as u64);
    if save_or_restore(&mut inner.settings, previous).is_err() {
        logging::write("action=save_update_check status=failed category=settings_save_failed");
    }

    Ok(found)
}

#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<String, ErrorCode> {
    Ok(updates::download(&app, &pending).await?)
}

#[tauri::command]
pub async fn apply_update(
    app: AppHandle,
    state: State<'_, AppState>,
    pending: State<'_, PendingUpdate>,
    version: String,
) -> Result<(), ErrorCode> {
    updates::apply(&app, &pending, &version, || state.begin_update_install()).await
}
