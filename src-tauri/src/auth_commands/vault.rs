use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{AuthError, Authenticator, SteamGuardFlows, VaultStatus};
use steam_kit::logging::{self, auth_error};
use steam_kit::secret::{revealed, Secret};
use tauri::AppHandle;

use crate::commands::{build_snapshot, SnapshotDto};
use crate::state::AppState;
use crate::steam_guard::on_worker;

pub(super) fn vault_snapshot(state: &AppState) -> SnapshotDto {
    let snapshot = build_snapshot(state);
    logging::write(&format!("vault: {}", snapshot.vault.status));
    snapshot
}

async fn update_vault(
    app: AppHandle,
    action: &'static str,
    change: impl FnOnce(&mut Authenticator) -> Result<VaultStatus, AuthError> + Send + 'static,
) -> Result<SnapshotDto, ErrorCode> {
    on_worker(app, action, move |guard| {
        let changed = {
            let mut vault = guard.authenticator();
            change(&mut vault).map_err(|error| (auth_error(action, &error), vault.is_damaged()))
        };
        let status = changed.map_err(|(code, damaged)| {
            // ! Often found by this very attempt: the page still shows a vault that only waits for its password.
            if damaged {
                guard.accounts_changed();
            }
            code
        })?;

        // ! Before the snapshot, which carries the time left until the automatic lock.
        guard.state.note_vault_status(&status);
        Ok(vault_snapshot(guard.state))
    })
    .await
}

#[tauri::command]
pub async fn authenticator_unlock(
    app: AppHandle,
    passphrase: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    update_vault(app, "authenticator_unlock", move |vault| {
        vault.unlock(&passphrase)
    })
    .await
}

#[tauri::command]
pub async fn authenticator_lock(app: AppHandle) -> Result<SnapshotDto, ErrorCode> {
    update_vault(app, "authenticator_lock", |vault| {
        vault.lock()?;
        Ok(vault.status())
    })
    .await
}

#[tauri::command]
pub async fn authenticator_set_passphrase(
    app: AppHandle,
    passphrase: Option<Secret>,
    current_password: Option<Secret>,
) -> Result<SnapshotDto, ErrorCode> {
    update_vault(app, "authenticator_set_passphrase", move |vault| {
        vault.set_passphrase(revealed(&passphrase), revealed(&current_password))
    })
    .await
}

#[tauri::command]
pub async fn authenticator_start_over(
    app: AppHandle,
    passphrase: Secret,
) -> Result<SnapshotDto, ErrorCode> {
    update_vault(app, "authenticator_start_over", move |vault| {
        vault.start_over(&passphrase)
    })
    .await
}
