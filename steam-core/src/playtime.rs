use std::sync::Arc;

use crate::model::{SteamAccount, SteamInstallation};
use crate::processes::ProcessFacts;

pub const CHECKPOINT_INTERVAL: f64 = 30.0;

// ! Rotation is detected when these bytes change: Windows has no inode in std.
const LOG_HEAD_SIZE: u64 = 256;

pub fn installation_key(installation: &SteamInstallation) -> String {
    use sha1::{Digest, Sha1};
    use std::fmt::Write as _;
    // ! The recorded history is stored under the path as `canonicalize` writes it,
    // `\\?\` included: any other form of it would lose that history.
    let config_dir = &installation.config_dir;
    let key = config_dir
        .canonicalize()
        .unwrap_or_else(|_| config_dir.clone());
    let digest = Sha1::digest(key.as_os_str().as_encoded_bytes());
    digest
        .iter()
        .fold(String::with_capacity(digest.len() * 2), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

// ! Steam stamps its log to the second and can write a line a few seconds after the event.
const LOG_DELAY: f64 = 5.0;
// ! A longer silence between two polls means the computer slept or its clock jumped, since the application polls every few seconds.
const MAX_POLL_GAP: f64 = 30.0;
const READ_CHUNK_SIZE: u64 = 4 * 1024 * 1024;
const DISCOVERY_READ_SIZE: u64 = 16 * 1024 * 1024;

pub type ClockRef = Arc<dyn Fn() -> f64 + Send + Sync>;
pub type ProbeRef = Arc<dyn Fn(u32) -> ProcessFacts + Send + Sync>;
pub type AccountProvider = Arc<dyn Fn() -> Option<SteamAccount> + Send + Sync>;

mod log;
mod model;
mod store;
mod tracker;

pub use log::{parse_gameprocess_line, running_game_events, EventKind, GameProcessEvent};
pub use model::*;
pub use store::{clear_stored_history, recorded_account_count, stored_installations};
pub use tracker::{system_clock, PlaytimeTracker};
