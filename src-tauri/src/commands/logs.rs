use steam_core::error_code::ErrorCode;
use steam_kit::desktop::logs;
use steam_kit::logging::{self, LogSnapshot};

#[tauri::command(async)]
pub fn logs_snapshot(previous: bool) -> Result<LogSnapshot, ErrorCode> {
    Ok(logging::logs_snapshot(previous)?)
}

#[tauri::command(async)]
pub fn logs_open_directory() -> Result<(), ErrorCode> {
    logging::run("logs_open_directory", || Ok(logs::open_directory()?))
}
