#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use steam_account_switcher_lib::failures::FailureLog;
use steam_account_switcher_lib::state::{AppState, EXIT};
use steam_account_switcher_lib::tray::TRAY;
use steam_account_switcher_lib::{
    auth_commands, catalog, commands, open_url, settings, steam_guard,
};
use steam_core::APP;
use steam_kit::desktop::release_notes::ReleaseNotes;
use steam_kit::desktop::updates::{self, PendingUpdate};
use steam_kit::desktop::{startup, tray, window};
use steam_kit::{events, logging};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

fn main() {
    updates::exit_if_selftest();
    window::prepare_display(APP.name);
    // ! Before the state is built, so a database that cannot be opened leaves a trace.
    logging::init(&settings::config_dir(), settings::LOG_FILE);
    logging::log_panics();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            window::show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None::<Vec<&str>>,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(PendingUpdate::default())
        .manage(ReleaseNotes::new(APP, env!("CARGO_PKG_REPOSITORY")))
        .invoke_handler(tauri::generate_handler![
            commands::logs::logs_snapshot,
            commands::logs::logs_open_directory,
            commands::clipboard::clipboard_write_text,
            commands::snapshots::snapshot,
            commands::accounts::account_login_name,
            commands::snapshots::playtime_snapshot,
            commands::snapshots::refresh,
            commands::preferences::select_installation,
            commands::preferences::set_masked,
            commands::preferences::set_steam_ids_visible,
            commands::preferences::set_vault_offer_dismissed,
            commands::preferences::set_installation_selector_shown,
            commands::tracking::set_tracking_enabled,
            commands::tracking::clear_playtime_data,
            commands::preferences::set_language,
            commands::preferences::set_close_to_tray,
            commands::preferences::set_update_interval,
            commands::preferences::set_search_scope,
            commands::preferences::set_vault_lock_interval,
            commands::preferences::set_installation_hidden,
            commands::preferences::add_custom_installation,
            commands::preferences::remove_custom_installation,
            commands::preferences::create_folder,
            commands::preferences::update_folder,
            commands::preferences::delete_folder,
            commands::preferences::assign_folder,
            commands::preferences::set_account_color,
            commands::preferences::set_account_note,
            commands::preferences::set_folder_color,
            commands::preferences::set_folder_icon,
            commands::preferences::set_window_active,
            commands::preferences::app_info,
            open_url::open_repository,
            open_url::open_web_link,
            commands::accounts::add_steam_account,
            commands::updates::check_for_update,
            commands::updates::download_update,
            commands::updates::apply_update,
            commands::accounts::running_steam_games,
            commands::accounts::switch_account,
            commands::accounts::remove_account,
            commands::accounts::answer_steam_closing,
            commands::accounts::forget_saved_account,
            commands::accounts::set_rank,
            commands::reports::account_report,
            commands::reports::machine_report,
            commands::preferences::autostart_status,
            commands::preferences::set_autostart,
            commands::preferences::tray_shown,
            auth_commands::vault::authenticator_unlock,
            auth_commands::vault::authenticator_lock,
            auth_commands::vault::authenticator_set_passphrase,
            auth_commands::vault::authenticator_start_over,
            auth_commands::guard::steam_guard_code,
            auth_commands::guard::steam_guard_revocation_code,
            auth_commands::guard::steam_guard_import,
            auth_commands::backup::steam_guard_export_backup,
            auth_commands::backup::steam_guard_import_backup,
            auth_commands::guard::steam_guard_confirmations,
            auth_commands::guard::steam_guard_confirmation_action,
            auth_commands::guard::steam_guard_remove,
            auth_commands::login::steam_guard_login_password,
            auth_commands::login::steam_guard_login_finish,
            auth_commands::login::steam_guard_login_cancel,
            auth_commands::link::steam_guard_link_start,
            auth_commands::link::steam_guard_link_finalize,
            auth_commands::link::steam_guard_link_transfer_start,
            auth_commands::link::steam_guard_link_transfer_finish,
            auth_commands::link::steam_guard_link_revoke,
            auth_commands::link::steam_guard_link_cancel,
            frontend_ready,
        ])
        .setup(|app| {
            logging::write(&format!(
                "start: {} {}",
                app.package_info().name,
                app.package_info().version
            ));
            logging::write(&format!(
                "environment: os={} arch={} debug={}",
                std::env::consts::OS,
                std::env::consts::ARCH,
                cfg!(debug_assertions)
            ));
            {
                let state = app.state::<AppState>();
                let inner = state.lock();
                logging::write(&format!(
                    "catalog: installations={} accounts={} tracker_available={}",
                    inner.installations.len(),
                    inner.accounts.len(),
                    inner.tracker.is_some()
                ));
                drop(inner);
                let vault = state.authenticator().status();
                logging::write(&format!(
                    "vault: {vault} load_error={}",
                    vault.error.is_some()
                ));
                if let Some(backup) = state.take_corrupt_db_backup() {
                    startup::report_recovered_database(
                        app.handle(),
                        APP.name,
                        catalog::text(state.locale(), "startup_database_recovered"),
                        &backup,
                    );
                }
            }
            if let Some(main_window) = app.get_webview_window(window::MAIN_WINDOW) {
                let icon = include_bytes!("../icons/128x128.png");
                window::set_icon(&main_window, icon, "accountswitcher");
            }
            tray::install(app.handle(), TRAY);
            start_playtime_loop(app.handle().clone());
            updates::cleanup_stale_backup();
            commands::preferences::refresh_autostart(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                let app = window.app_handle();
                let state = app.state::<AppState>();
                let close_to_tray = state.lock().settings.data().close_to_tray;
                if EXIT.close(window, api, close_to_tray) {
                    state.set_window_active(false);
                }
            }
            WindowEvent::Focused(focused) => {
                window
                    .app_handle()
                    .state::<AppState>()
                    .set_window_active(*focused);
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("failed to build the Steam Account Switcher window");

    // ! After `build`, so a second launch has already handed over
    // to the first one, and before `run`, which opens the window.
    app.manage(AppState::new(&settings::database_path()));

    app.run(|app_handle, event| {
        // ! Closing every window on macOS leaves the app running in the Dock; a Dock click raises it again.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = &event {
            window::show_main_window(app_handle);
        }

        if let tauri::RunEvent::ExitRequested { api, .. } = &event {
            if EXIT.blocks(app_handle) {
                api.prevent_exit();
                return;
            }
        }
        if matches!(
            event,
            tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }
        ) {
            app_handle.state::<AppState>().close_tracker();
        }
        if matches!(event, tauri::RunEvent::Exit) {
            logging::write("exit: normal");
        }
    });
}

fn start_playtime_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tick: u64 = 0;
        let mut poll_failures = FailureLog::default();
        loop {
            std::thread::sleep(Duration::from_millis(1000));
            tick += 1;

            let state = app.state::<AppState>();

            // ! Before the idle skip so the vault lock deadline stays exact in the background.
            if state.lock_vault_if_due() {
                let _ = app.emit(events::VAULT_LOCKED, ());
            }

            let active = state.window_active();

            if !active && !tick.is_multiple_of(5) {
                continue;
            }

            let changed = match state.tracker() {
                Some(tracker) => match tracker.lock() {
                    Ok(mut tracker) => {
                        let polled = tracker.poll();
                        poll_failures.record("playtime_poll", &polled);
                        polled.unwrap_or(false)
                    }
                    Err(_) => false,
                },
                None => false,
            };

            if active {
                let _ = app.emit("playtime-tick", changed);
            }

            let refresh_due = if active {
                tick.is_multiple_of(15)
            } else {
                tick.is_multiple_of(60)
            };
            if refresh_due {
                if state.follow_changes() {
                    tray::refresh_menu(&app);
                    let _ = app.emit(events::ACCOUNTS_CHANGED, ());
                } else if !active && in_sight(&app) {
                    // ! A window in sight but out of focus hears of nothing else.
                    let _ = app.emit("snapshot-outdated", ());
                }
                // ! Sent even when it is the same: only the page knows which answer it holds.
                if active {
                    let _ = app.emit("steam-running", state.is_steam_running());
                }
            }
        }
    });
}

fn in_sight(app: &AppHandle) -> bool {
    app.get_webview_window(window::MAIN_WINDOW)
        .is_some_and(|window| {
            window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
        })
}

// ! Called by the page once it listens, so the first measurement cannot come before.
#[tauri::command(async)]
fn frontend_ready(app: AppHandle) {
    if app.state::<AppState>().mark_frontend_ready() {
        steam_guard::start_clock_offset_loop(app);
    }
}
