use std::io;

use crate::accounts::{read_vdf, write_vdf};
use crate::autologin::WRITE_STEP;
use crate::error::{Result, SteamError};
use crate::error_code::ErrorCode;
use crate::model::SteamInstallation;

const STEAM_PATH: [&str; 5] = ["Registry", "HKCU", "Software", "Valve", "Steam"];

pub fn read_auto_login(installation: &SteamInstallation) -> Result<String> {
    let root = read_vdf("read_auto_login", &installation.registry_path)?;
    let value = root
        .path(&STEAM_PATH)
        .and_then(|steam| steam.get_str("AutoLoginUser"))
        .unwrap_or_default()
        .to_string();
    Ok(value)
}

pub fn write_auto_login(installation: &SteamInstallation, account_name: &str) -> Result<()> {
    if !installation.registry_path.is_file() {
        return Err(SteamError::io(WRITE_STEP, io::ErrorKind::NotFound.into()));
    }

    let mut root = read_vdf(WRITE_STEP, &installation.registry_path)?;
    let steam = root
        .path_mut(&STEAM_PATH, true)
        .ok_or_else(|| SteamError::config(ErrorCode::SteamRegistryFailed))?;

    steam.set_string("AutoLoginUser", account_name);
    steam.set_string(
        "RememberPassword",
        if account_name.is_empty() { "0" } else { "1" },
    );
    steam.set_string("AlreadyLoggedIn", "0");

    write_vdf(WRITE_STEP, &installation.registry_path, &root)
}
