// ! Both paths come from a native dialog opened here: a script in the page
// must choose neither the file that is read nor where the secrets are written.

use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{backup_file_name, SteamGuardFlows, BACKUP_EXTENSION};
use steam_kit::desktop::window;
use steam_kit::logging::auth_error;
use steam_kit::secret::{revealed, Secret};
use tauri::{AppHandle, Wry};
use tauri_plugin_dialog::FileDialogBuilder;

use super::vault::vault_snapshot;
use crate::catalog;
use crate::commands::dto::BackupImportDto;
use crate::steam_guard::{on_worker, SteamGuard};

fn backup_dialog(guard: &SteamGuard<'_>, title: &'static str) -> FileDialogBuilder<Wry> {
    let locale = guard.state.locale();

    window::file_dialog(guard.app, catalog::text(locale, title)).add_filter(
        catalog::text(locale, "backup_file_filter"),
        &[BACKUP_EXTENSION],
    )
}

#[tauri::command]
pub async fn steam_guard_export_backup(
    app: AppHandle,
    steam_id: Option<String>,
    password: Option<Secret>,
) -> Result<Option<usize>, ErrorCode> {
    const ACTION: &str = "steam_guard_export_backup";

    on_worker(app, ACTION, move |guard| {
        let chosen = backup_dialog(guard, "backup_export_title")
            .set_file_name(backup_file_name())
            .blocking_save_file();
        let Some(chosen) = chosen else {
            return Ok(None);
        };
        let path = chosen
            .into_path()
            .map_err(|_| ErrorCode::BackupTargetUnsafe)?;

        let count = guard
            .authenticator()
            .export_backup(&path, steam_id.as_deref(), revealed(&password))
            .map_err(|error| auth_error(ACTION, &error))?;
        Ok(Some(count))
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_import_backup(
    app: AppHandle,
    password: Option<Secret>,
) -> Result<Option<BackupImportDto>, ErrorCode> {
    const ACTION: &str = "steam_guard_import_backup";

    on_worker(app, ACTION, move |guard| {
        let Some(chosen) = backup_dialog(guard, "backup_import_title").blocking_pick_file() else {
            return Ok(None);
        };
        let path = chosen
            .into_path()
            .map_err(|_| ErrorCode::BackupTargetUnsafe)?;

        let result = guard
            .authenticator()
            .import_backup(&path, revealed(&password))
            .map_err(|error| auth_error(ACTION, &error))?;

        Ok(Some(BackupImportDto {
            imported: result.imported,
            skipped: result.skipped,
            snapshot: vault_snapshot(guard.state),
        }))
    })
    .await
}
