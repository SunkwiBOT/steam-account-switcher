use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum InstallKind {
    Native,
    Flatpak,
    Snap,
    Windows,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamInstallation {
    pub kind: InstallKind,
    pub root: PathBuf,
    pub config_dir: PathBuf,
    pub loginusers_path: PathBuf,
    pub registry_path: PathBuf,
    pub userdata_dir: PathBuf,
    pub launch_command: Vec<String>,
    pub prefix: Option<PathBuf>,
}

impl SteamInstallation {
    pub fn game_log_path(&self) -> PathBuf {
        self.root.join("logs/gameprocess_log.txt")
    }

    // ! On Windows they are in the user's own data folder, not in Steam's.
    pub fn local_vdf_path(&self) -> Option<PathBuf> {
        #[cfg(windows)]
        {
            std::env::var_os("LOCALAPPDATA")
                .map(|folder| PathBuf::from(folder).join("Steam").join("local.vdf"))
        }
        #[cfg(not(windows))]
        {
            Some(self.root.join("local.vdf"))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamAccount {
    pub steam_id: String,
    pub account_name: String,
    pub persona_name: String,
    pub avatar_path: Option<PathBuf>,
    pub most_recent: bool,
    pub timestamp: Option<i64>,
}

impl SteamAccount {
    pub fn display_name(&self) -> &str {
        if !self.persona_name.is_empty() {
            &self.persona_name
        } else if !self.account_name.is_empty() {
            &self.account_name
        } else {
            &self.steam_id
        }
    }

    pub fn avatar_initial(&self) -> String {
        let label = self.display_name().trim();
        match label.chars().next() {
            Some(character) => character.to_uppercase().to_string(),
            None => "?".to_string(),
        }
    }
}

pub const MASKED_LABEL: &str = "******";
pub const MASKED_INITIAL: &str = "*";

pub fn masked_identity(account: &SteamAccount, masked: bool) -> (String, String) {
    if masked && account.persona_name.is_empty() {
        (MASKED_LABEL.to_string(), MASKED_INITIAL.to_string())
    } else {
        (account.display_name().to_string(), account.avatar_initial())
    }
}

// ! `AutoLoginUser` alone can lag behind a half-finished switch.
pub fn is_selected_account(account: &SteamAccount, auto_login_user: &str) -> bool {
    account.most_recent
        && !account.account_name.is_empty()
        && account.account_name.eq_ignore_ascii_case(auto_login_user)
}

pub fn parse_timestamp(value: &str) -> Option<i64> {
    value.trim().parse::<i64>().ok().filter(|value| *value > 0)
}

// ! Steam writes `"1"`/`"0"`; older clients used `true`/`false`.
pub fn parse_vdf_bool(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes"
    )
}

pub fn resolve(path: &Path) -> PathBuf {
    let expanded = expand_home(path);
    without_verbatim_prefix(expanded.canonicalize().unwrap_or(expanded))
}

// ! `canonicalize` answers `\\?\C:\…` on Windows, a form no other program shows or writes.
pub fn without_verbatim_prefix(path: PathBuf) -> PathBuf {
    let plain = path
        .to_str()
        .and_then(|text| text.strip_prefix(r"\\?\"))
        .and_then(|rest| match rest.strip_prefix(r"UNC\") {
            Some(share) => Some(PathBuf::from(format!(r"\\{share}"))),
            None if rest.as_bytes().get(1) == Some(&b':') => Some(PathBuf::from(rest)),
            None => None,
        });

    plain.unwrap_or(path)
}

pub fn same_path(left: &str, right: &str) -> bool {
    resolve(Path::new(left)) == resolve(Path::new(right))
}

pub fn expand_home(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(rest) = raw.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }
    path.to_path_buf()
}

pub fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| {
                std::env::var_os("HOMEDRIVE")
                    .zip(std::env::var_os("HOMEPATH"))
                    .map(|(drive, path)| {
                        let mut joined = drive;
                        joined.push(path);
                        joined
                    })
            })
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}
