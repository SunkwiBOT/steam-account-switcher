// ! Any other target would build an application that detects nothing.
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
compile_error!("steam-core supports Linux, Windows and macOS only.");

use steam_kit::identity::AppIdentity;

pub const APP: AppIdentity = AppIdentity {
    name: "Steam Account Switcher",
    user_agent: concat!("SteamAccountSwitcher/", env!("CARGO_PKG_VERSION")),
};

pub mod accounts;
pub mod autologin;
pub mod error;
pub mod error_code;
pub mod games;
pub mod local_time;
pub mod metadata;
pub mod model;
pub mod pathdetect;
pub mod playtime;
pub mod processes;
pub mod ranks;
pub mod schema;
pub mod vdf;
#[cfg(not(windows))]
pub mod vdf_registry;
#[cfg(windows)]
pub mod windows_registry;
