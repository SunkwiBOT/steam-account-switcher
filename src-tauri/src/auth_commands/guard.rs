use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{CodeInfo, ConfirmationItem, SteamGuardFlows};
use steam_kit::desktop::window;
use steam_kit::logging::{self, auth_error};
use steam_kit::secret::{revealed, Secret};
use tauri::{AppHandle, State};

use super::vault::vault_snapshot;
use crate::catalog;
use crate::commands::SnapshotDto;
use crate::state::AppState;
use crate::steam_guard::on_worker;

#[tauri::command(async)]
pub fn steam_guard_code(
    state: State<'_, AppState>,
    steam_id: String,
) -> Result<CodeInfo, ErrorCode> {
    logging::read("steam_guard_code", || {
        let code = state.authenticator().code(&steam_id);

        code.map_err(|error| error.code().into())
    })
}

#[tauri::command(async)]
pub fn steam_guard_revocation_code(
    state: State<'_, AppState>,
    steam_id: String,
) -> Result<String, ErrorCode> {
    logging::read("steam_guard_revocation_code", || {
        let code = state.authenticator().revocation_code(&steam_id);

        code.map_err(|error| error.code().into())
    })
}

#[tauri::command]
pub async fn steam_guard_import(
    app: AppHandle,
    steam_id: Option<String>,
    passkey: Option<Secret>,
) -> Result<Option<SnapshotDto>, ErrorCode> {
    const ACTION: &str = "steam_guard_import";

    on_worker(app, ACTION, move |guard| {
        let locale = guard.state.locale();
        let dialog = window::any_file_dialog(
            guard.app,
            catalog::text(locale, "backup_import_title"),
            catalog::text(locale, "backup_all_files"),
        );
        let Some(chosen) = dialog.blocking_pick_file() else {
            return Ok(None);
        };
        let path = chosen
            .into_path()
            .map_err(|_| ErrorCode::BackupTargetUnsafe)?;

        guard
            .authenticator()
            .import(&path, revealed(&passkey), steam_id.as_deref())
            .map_err(|error| auth_error(ACTION, &error))?;
        Ok(Some(vault_snapshot(guard.state)))
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_confirmations(
    app: AppHandle,
    steam_id: String,
) -> Result<Vec<ConfirmationItem>, ErrorCode> {
    const ACTION: &str = "steam_guard_confirmations";

    on_worker(app, ACTION, move |guard| {
        Ok(guard.read_confirmations(ACTION, &steam_id)?)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_confirmation_action(
    app: AppHandle,
    steam_id: String,
    id: String,
    nonce: String,
    accept: bool,
) -> Result<(), ErrorCode> {
    const ACTION: &str = "steam_guard_confirmation_action";

    on_worker(app, ACTION, move |guard| {
        Ok(guard.answer_confirmation(ACTION, &steam_id, &id, &nonce, accept)?)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_remove(
    app: AppHandle,
    steam_id: String,
    revocation_code: Option<Secret>,
) -> Result<SnapshotDto, ErrorCode> {
    const ACTION: &str = "steam_guard_remove";

    on_worker(app, ACTION, move |guard| {
        guard.remove_from_steam(ACTION, &steam_id, revealed(&revocation_code))?;

        guard.state.forget_what_is_left(&steam_id);
        Ok(vault_snapshot(guard.state))
    })
    .await
}
