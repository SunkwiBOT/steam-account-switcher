use std::path::PathBuf;

use steam_core::model::same_path;
use steam_kit::desktop::data_folder;

mod model;
mod store;

pub use model::*;
pub use store::*;

pub fn config_dir() -> PathBuf {
    data_folder::path(env!("DATA_FOLDER"))
}

pub const LOG_FILE: &str = "steam-account-switcher.log";

pub fn database_path() -> PathBuf {
    config_dir().join("steam-account-switcher.db")
}
