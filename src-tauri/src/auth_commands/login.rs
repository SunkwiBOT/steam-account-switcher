use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{GuardKind, LoginBegin, LoginResult, SteamGuardFlows};
use steam_kit::error_code::ErrorCode as KitCode;
use steam_kit::logging;
use steam_kit::secret::{revealed, Secret};
use tauri::{AppHandle, State};

use crate::commands::login_name;
use crate::state::AppState;
use crate::steam_guard::on_worker;

#[tauri::command]
pub async fn steam_guard_login_password(
    app: AppHandle,
    steam_id: Option<String>,
    account_name: Option<String>,
    password: Secret,
) -> Result<LoginBegin, ErrorCode> {
    const ACTION: &str = "steam_guard_login_password";

    on_worker(app, ACTION, move |guard| {
        // ! An imported authenticator may hold no sign-in name: the page then asks for it.
        let account_name = match steam_id {
            Some(steam_id) => login_name(guard.state, &steam_id).ok(),
            None => account_name,
        }
        .ok_or(ErrorCode::AuthenticatorMissing)?;

        Ok(guard.sign_in_with_password(ACTION, &account_name, &password)?)
    })
    .await
}

#[tauri::command]
pub async fn steam_guard_login_finish(
    app: AppHandle,
    session_id: String,
    guard_kind: Option<GuardKind>,
    code: Option<Secret>,
    steam_id: String,
) -> Result<LoginResult, ErrorCode> {
    const ACTION: &str = "steam_guard_login_finish";

    on_worker(app, ACTION, move |guard| {
        Ok(guard.finish_sign_in(
            ACTION,
            &session_id,
            guard_kind,
            revealed(&code),
            |signed_in, account_name| {
                if signed_in == steam_id {
                    Ok(account_name.to_owned())
                } else {
                    Err(KitCode::AccountMismatch.into())
                }
            },
        )?)
    })
    .await
}

#[tauri::command(async)]
pub fn steam_guard_login_cancel(state: State<'_, AppState>, session_id: String) {
    logging::write("action=steam_guard_login_cancel status=cancelled");
    state.authenticator().cancel_session(&session_id);
}
