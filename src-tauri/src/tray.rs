use steam_core::model::is_selected_account;
use steam_kit::desktop::tray::{self, Tray, TrayContent};
use steam_kit::desktop::window;
use steam_kit::events;
use tauri::menu::{CheckMenuItem, MenuItemKind};
use tauri::{AppHandle, Emitter, Manager};

use crate::catalog;
use crate::state::{AppState, EXIT};

const ACCOUNT_PREFIX: &str = "account:";
const REFRESH: &str = "refresh";

pub const TRAY: Tray = Tray {
    id: "steam-account-switcher-tray",
    exit: EXIT,
    content,
    on_menu_event,
};

fn content(app: &AppHandle) -> tauri::Result<TrayContent> {
    let state = app.state::<AppState>();
    let locale = state.locale();
    let (accounts, auto_login_user, masked) = {
        let inner = state.lock();
        (
            inner.accounts.clone(),
            inner.auto_login_user.clone(),
            inner.settings.data().masked(),
        )
    };
    let mut entries = Vec::with_capacity(accounts.len().max(1));

    for (index, account) in accounts.iter().enumerate() {
        entries.push(MenuItemKind::Check(CheckMenuItem::with_id(
            app,
            format!("{ACCOUNT_PREFIX}{}", account.steam_id),
            tray::menu_label(&account_label(account, index + 1, masked, locale)),
            true,
            is_selected_account(account, &auto_login_user),
            None::<&str>,
        )?));
    }
    if entries.is_empty() {
        entries.push(tray::note(app, catalog::text(locale, "tray_no_accounts"))?);
    }

    Ok(TrayContent {
        open: catalog::text(locale, "tray_open"),
        actions: vec![(REFRESH, catalog::text(locale, "tray_refresh"))],
        entries,
        quit: catalog::text(locale, "tray_quit"),
    })
}

fn account_label(
    account: &steam_core::model::SteamAccount,
    index: usize,
    masked: bool,
    locale: &str,
) -> String {
    if masked {
        return if account.persona_name.is_empty() {
            catalog::account_label(locale, index)
        } else {
            account.persona_name.clone()
        };
    }

    if !account.account_name.is_empty() && account.account_name != account.display_name() {
        format!("{} ({})", account.display_name(), account.account_name)
    } else {
        account.display_name().to_string()
    }
}

fn on_menu_event(app: &AppHandle, id: &str) {
    if id == REFRESH {
        app.state::<AppState>().refresh_accounts();
        tray::refresh_menu(app);
        let _ = app.emit(events::ACCOUNTS_CHANGED, ());
        return;
    }

    if let Some(steam_id) = id.strip_prefix(ACCOUNT_PREFIX) {
        // ! The click already toggled the check mark, whether or not a switch follows.
        tray::refresh_menu(app);
        window::show_main_window(app);

        // ! The tray never switches on its own: the interface asks for the confirmation.
        if !app.state::<AppState>().is_switching() {
            let _ = app.emit("switch-requested", steam_id);
        }
    }
}
