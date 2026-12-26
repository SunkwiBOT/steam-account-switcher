use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{LinkStart, SteamGuardFlows};
use steam_kit::logging;
use steam_kit::secret::Secret;
use tauri::{AppHandle, State};

use super::vault::vault_snapshot;
use crate::commands::SnapshotDto;
use crate::state::AppState;
use crate::steam_guard::on_worker;

#[tauri::command]
pub async fn steam_guard_link_start(
    app: AppHandle,
    steam_id: String,
) -> Result<LinkStart, ErrorCode> {
    const ACTION: &str = "steam_guard_link_start";

    on_worker(app, ACTION, move |guard| {
        let account_name = guard
            .state
            .lock()
            .accounts
            .iter()
            .find(|account| account.steam_id == steam_id)
            .map(|account| account.account_name.clone())
            .unwrap_or_else(|| steam_id.clone());

        Ok(guard.start_link(ACTION, &steam_id, |_| account_name)?)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_finalize(
    app: AppHandle,
    session_id: String,
    confirm_code: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    const ACTION: &str = "steam_guard_link_finalize";

    on_worker(app, ACTION, move |guard| {
        guard.finalize_link(ACTION, &session_id, &confirm_code)?;
        Ok(vault_snapshot(guard.state))
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_transfer_start(
    app: AppHandle,
    session_id: String,
) -> Result<(), ErrorCode> {
    const ACTION: &str = "steam_guard_link_transfer_start";

    on_worker(app, ACTION, move |guard| {
        Ok(guard.start_transfer(ACTION, &session_id)?)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_transfer_finish(
    app: AppHandle,
    session_id: String,
    sms_code: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    const ACTION: &str = "steam_guard_link_transfer_finish";

    on_worker(app, ACTION, move |guard| {
        guard.finish_transfer(ACTION, &session_id, &sms_code)?;
        Ok(vault_snapshot(guard.state))
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_link_revoke(
    app: AppHandle,
    session_id: String,
    revocation_code: Secret,
) -> Result<(), ErrorCode> {
    const ACTION: &str = "steam_guard_link_revoke";

    on_worker(app, ACTION, move |guard| {
        Ok(guard.revoke_link(ACTION, &session_id, &revocation_code)?)
    })
    .await
}

#[tauri::command(async)]
pub fn steam_guard_link_cancel(state: State<'_, AppState>, session_id: String) {
    logging::write("action=steam_guard_link_cancel status=cancelled");
    state.authenticator().cancel_session(&session_id);
}
