use std::sync::MutexGuard;
use std::time::Duration;

use steam_core::error_code::ErrorCode;
use steam_kit::authenticator::{follow_steam_clock, Authenticator, SteamGuardFlows};
use steam_kit::steps::StepGate;
use steam_kit::{events, logging};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

const AUTHENTICATOR_CHECK_INTERVAL: Duration = Duration::from_secs(1);

pub(crate) struct SteamGuard<'a> {
    pub(crate) app: &'a AppHandle,
    pub(crate) state: &'a AppState,
}

impl SteamGuardFlows for SteamGuard<'_> {
    fn authenticator(&self) -> MutexGuard<'_, Authenticator> {
        self.state.authenticator()
    }

    fn steps(&self) -> &StepGate {
        &self.state.steps
    }

    fn accounts_changed(&self) {
        let _ = self.app.emit(events::ACCOUNTS_CHANGED, ());
    }
}

pub(crate) async fn on_worker<T: Send + 'static>(
    app: AppHandle,
    action: &'static str,
    operation: impl FnOnce(&SteamGuard<'_>) -> Result<T, ErrorCode> + Send + 'static,
) -> Result<T, ErrorCode> {
    logging::run_async(action, async {
        tauri::async_runtime::spawn_blocking(move || {
            operation(&SteamGuard {
                app: &app,
                state: app.state::<AppState>().inner(),
            })
        })
        .await
        .map_err(|_| ErrorCode::WorkerFailed)?
    })
    .await
}

pub fn start_clock_offset_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<AppState>();

        // ! Only codes need Steam's clock: Steam is not contacted before the vault holds an authenticator.
        while state.authenticator().configured_ids().is_empty() {
            std::thread::sleep(AUTHENTICATOR_CHECK_INTERVAL);
        }

        let guard = SteamGuard {
            app: &app,
            state: state.inner(),
        };
        follow_steam_clock(&guard, |event, offset| {
            let _ = app.emit(event, offset);
        })
    });
}
