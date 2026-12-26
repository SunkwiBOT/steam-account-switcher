use crate::error_code::ErrorCode;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use steam_kit::util::{now_unix, write_atomic, WriteMode};

use crate::autologin;
use crate::error::{Result, SteamError};
use crate::model::{
    is_selected_account, parse_timestamp, parse_vdf_bool, SteamAccount, SteamInstallation,
};
use crate::processes::{ProcessControl, StopWatch, SystemProcesses};
use crate::vdf::{self, VdfObject};

const CONFIG_KEYS: [&str; 4] = ["InstallConfigStore", "Software", "Valve", "Steam"];
const LOCAL_KEYS: [&str; 4] = ["MachineUserConfigStore", "Software", "Valve", "Steam"];
const CONNECT_CACHE: &str = "ConnectCache";
const WEB_SIGN_IN_KEYS: [&str; 3] = ["InstallConfigStore", "WebStorage", "Auth"];
const ASK_WHICH_ACCOUNT: &str = "AlwaysShowUserChooser";

const AVATAR_SUFFIXES: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];

// ! Steam's own files stay well under it, `config.vdf` included.
const MAX_VDF_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SwitchOutcomeKind {
    Switched,
    AlreadyActive,
    Started,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchOutcome {
    Switched { account_name: String },
    AlreadyActive { account_name: String },
    Started { account_name: String },
}

impl SwitchOutcome {
    pub fn kind(&self) -> SwitchOutcomeKind {
        match self {
            SwitchOutcome::Switched { .. } => SwitchOutcomeKind::Switched,
            SwitchOutcome::AlreadyActive { .. } => SwitchOutcomeKind::AlreadyActive,
            SwitchOutcome::Started { .. } => SwitchOutcomeKind::Started,
        }
    }
}

#[derive(Clone)]
pub struct SteamManager {
    pub installation: SteamInstallation,
    processes: Arc<dyn ProcessControl>,
}

impl std::fmt::Debug for SteamManager {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SteamManager")
            .field("installation", &self.installation)
            .finish_non_exhaustive()
    }
}

impl SteamManager {
    pub fn new(installation: SteamInstallation) -> Self {
        Self {
            installation,
            processes: Arc::new(SystemProcesses),
        }
    }

    pub fn list_accounts(&self) -> Result<Vec<SteamAccount>> {
        let data = self.read_loginusers()?;
        let Some(users) = data.get_object("users") else {
            return Ok(Vec::new());
        };

        let mut accounts = Vec::new();
        for (steam_id, value) in users.iter() {
            let Some(info) = value.as_object() else {
                continue;
            };
            // ! It names files and folders below: anything but a number could lead out of Steam's.
            if parse_steam_id(steam_id).is_none() {
                continue;
            }

            let account_name = info.get_str("AccountName").unwrap_or_default().to_string();
            let persona_name = info.get_str("PersonaName").unwrap_or_default().to_string();

            accounts.push(SteamAccount {
                steam_id: steam_id.to_string(),
                avatar_path: self.find_avatar_path(steam_id, &account_name),
                most_recent: is_marked_current(info),
                timestamp: info.get_str("Timestamp").and_then(parse_timestamp),
                account_name,
                persona_name,
            });
        }

        accounts.sort_by(|left, right| {
            right
                .timestamp
                .unwrap_or(0)
                .cmp(&left.timestamp.unwrap_or(0))
                .then_with(|| left.most_recent.cmp(&right.most_recent).reverse())
                .then_with(|| {
                    left.account_name
                        .to_lowercase()
                        .cmp(&right.account_name.to_lowercase())
                })
        });

        Ok(accounts)
    }

    pub fn find_by_steam_id(&self, steam_id: &str) -> Result<Option<SteamAccount>> {
        Ok(self
            .list_accounts()?
            .into_iter()
            .find(|account| account.steam_id == steam_id))
    }

    pub fn auto_login_user(&self) -> Result<String> {
        autologin::read_auto_login(&self.installation)
    }

    // ! `AutoLoginUser` and the flag in `loginusers.vdf` must agree: a
    // switch that ended Steam in the middle of a write leaves them apart.
    pub fn selected_account(&self) -> Result<Option<SteamAccount>> {
        let auto_login_user = self.auto_login_user()?;
        if auto_login_user.is_empty() {
            return Ok(None);
        }
        Ok(self
            .list_accounts()?
            .into_iter()
            .find(|account| is_selected_account(account, &auto_login_user)))
    }

    // ! For playtime only, never the target of a switch (see `selected_account`).
    pub fn most_recently_played_account(&self) -> Result<Option<SteamAccount>> {
        let accounts = self.list_accounts()?;
        if let Some(account) = accounts.iter().find(|account| account.most_recent) {
            return Ok(Some(account.clone()));
        }
        Ok(accounts
            .into_iter()
            .max_by_key(|account| account.timestamp.unwrap_or(0)))
    }

    pub fn set_auto_login_user(&self, account_name: &str) -> Result<()> {
        autologin::write_auto_login(&self.installation, account_name)
    }

    // ! A write that silently does not stick would sign Steam in to the wrong account.
    pub fn set_auto_login_user_verified(&self, account_name: &str) -> Result<()> {
        self.set_auto_login_user(account_name)?;
        let stored = self.auto_login_user()?;
        if stored != account_name {
            return Err(SteamError::config(ErrorCode::SteamRegistryFailed));
        }
        Ok(())
    }

    pub fn find_avatar_path(&self, steam_id: &str, account_name: &str) -> Option<PathBuf> {
        let directories = [
            self.installation.config_dir.join("avatarcache"),
            self.installation.root.join("config/avatarcache"),
            self.installation.root.join("appcache/avatarcache"),
        ];

        let mut names = vec![steam_id.to_string()];
        // ! The login name comes from a file Steam rewrites: never join it as a path unless it is a plain file name.
        if is_plain_file_name(account_name) {
            names.push(account_name.to_string());
        }
        for suffix in ["_full", "_medium", "_icon"] {
            names.push(format!("{steam_id}{suffix}"));
        }

        for directory in &directories {
            for name in &names {
                for suffix in AVATAR_SUFFIXES {
                    let candidate = directory.join(format!("{name}{suffix}"));
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }

        let wanted: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        let mut fallback: Option<PathBuf> = None;
        for directory in &directories {
            let Ok(entries) = fs::read_dir(directory) else {
                continue;
            };

            for entry in entries.flatten().take(1000) {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let extension = path
                    .extension()
                    .map(|value| format!(".{}", value.to_string_lossy().to_lowercase()))
                    .unwrap_or_default();
                if !AVATAR_SUFFIXES.contains(&extension.as_str()) {
                    continue;
                }

                let stem = path
                    .file_stem()
                    .map(|value| value.to_string_lossy().to_lowercase())
                    .unwrap_or_default();

                if wanted.iter().any(|candidate| candidate == &stem) {
                    return Some(path);
                }
                if !steam_id.is_empty()
                    && stem.contains(&steam_id.to_lowercase())
                    && fallback.is_none()
                {
                    fallback = Some(path);
                }
            }
        }

        fallback
    }

    // ! With this setting of Steam on, it shows its list
    // of accounts instead of signing the chosen one in.
    pub fn asks_which_account(&self) -> Result<bool> {
        let config = read_vdf("read_config", &self.config_vdf_path())?;

        Ok(config
            .path(&WEB_SIGN_IN_KEYS)
            .is_some_and(|sign_in| read_bool(sign_in, ASK_WHICH_ACCOUNT)))
    }

    pub fn switch_account(&self, steam_id: &str, watch: &dyn StopWatch) -> Result<SwitchOutcome> {
        // ! An unknown account would put a name Steam never saw into `AutoLoginUser`.
        let account = self
            .find_by_steam_id(steam_id)?
            .ok_or_else(|| SteamError::config(ErrorCode::AccountUnavailable))?;
        let account_name = account.account_name.clone();

        if account_name.is_empty() {
            return Err(SteamError::config(ErrorCode::AccountUnavailable));
        }

        self.processes.begin_operation();
        let running = self.processes.is_running(&self.installation);
        let is_selected = self
            .selected_account()?
            .is_some_and(|selected| selected.steam_id == account.steam_id);

        if is_selected && running {
            return Ok(SwitchOutcome::AlreadyActive { account_name });
        }

        if running {
            self.processes.terminate(&self.installation, watch)?;
        }

        self.set_auto_login_user_verified(&account_name)?;
        self.prepare_loginusers_auto_login(&account.steam_id)?;
        self.processes.launch(&self.installation)?;

        Ok(if is_selected {
            SwitchOutcome::Started { account_name }
        } else {
            SwitchOutcome::Switched { account_name }
        })
    }

    pub fn add_account(&self, watch: &dyn StopWatch) -> Result<()> {
        self.stop_steam(watch)?;
        self.set_auto_login_user("")?;
        self.clear_loginusers_auto_login()?;
        self.processes.launch(&self.installation)
    }

    pub fn clear_loginusers_auto_login(&self) -> Result<()> {
        let mut data = self.read_loginusers()?;
        let Some(users) = data.get_object_mut("users") else {
            return Ok(());
        };

        for steam_id in users.keys().map(str::to_string).collect::<Vec<_>>() {
            let Some(info) = users.get_object_mut(&steam_id) else {
                continue;
            };
            mark_current(info, false);
        }

        self.write_loginusers(&data)
    }

    pub fn prepare_loginusers_auto_login(&self, steam_id: &str) -> Result<()> {
        let mut data = self.read_loginusers()?;
        let Some(users) = data.get_object_mut("users") else {
            return Ok(());
        };

        let timestamp = now_unix() as i64;
        let ids: Vec<String> = users.keys().map(str::to_string).collect();

        for candidate in ids {
            let Some(info) = users.get_object_mut(&candidate) else {
                continue;
            };
            let is_target = candidate == steam_id;
            mark_current(info, is_target);
            if is_target {
                info.set_string("RememberPassword", "1");
                info.set_string("WantsOfflineMode", "0");
                info.set_string("SkipOfflineModeWarning", "0");
                info.set_string("Timestamp", timestamp.to_string());
            }
        }

        self.write_loginusers(&data)
    }

    pub fn remove_account(
        &self,
        steam_id: &str,
        cleanup_userdata: bool,
        watch: &dyn StopWatch,
    ) -> Result<()> {
        let account = self
            .find_by_steam_id(steam_id)?
            .ok_or_else(|| SteamError::config(ErrorCode::AccountUnavailable))?;

        // ! Steam keeps `loginusers.vdf` in memory and rewrites it on
        // exit: edited while the client runs, the entry comes back.
        self.stop_steam(watch)?;

        // ! Before the account leaves the list, so a failure here can be retried.
        self.remove_saved_sign_in(&account.account_name)?;
        if cleanup_userdata {
            self.remove_userdata(&account.steam_id)?;
        }

        let mut data = self.read_loginusers()?;
        if let Some(users) = data.get_object_mut("users") {
            users.remove(&account.steam_id);
        }
        self.write_loginusers(&data)?;

        if self
            .auto_login_user()?
            .eq_ignore_ascii_case(&account.account_name)
        {
            self.set_auto_login_user("")?;
        }

        Ok(())
    }

    pub fn remove_userdata(&self, steam_id: &str) -> Result<()> {
        // ! Userdata folders use the low 32 bits of the Steam ID.
        const INDIVIDUAL_BASE: u64 = 76_561_197_960_265_728;
        let account_id = parse_steam_id(steam_id)
            .and_then(|id| id.checked_sub(INDIVIDUAL_BASE))
            .and_then(|id| u32::try_from(id).ok())
            .filter(|id| *id != 0)
            .ok_or_else(|| SteamError::config(ErrorCode::UnsafeDataRemoval))?;

        // ! Never resolved: this folder can be a link to the one of another
        // account, and `remove_dir_all` then removes the link alone.
        let target = self.installation.userdata_dir.join(account_id.to_string());
        match fs::remove_dir_all(target) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(SteamError::io("remove_userdata", error))
            }
            _ => Ok(()),
        }
    }

    fn stop_steam(&self, watch: &dyn StopWatch) -> Result<()> {
        self.processes.begin_operation();
        if self.processes.is_running(&self.installation) {
            self.processes.terminate(&self.installation, watch)?;
        }
        Ok(())
    }

    pub fn is_steam_running(&self) -> bool {
        self.processes.is_running(&self.installation)
    }

    fn config_vdf_path(&self) -> PathBuf {
        self.installation.config_dir.join("config.vdf")
    }

    fn read_loginusers(&self) -> Result<VdfObject> {
        read_vdf("read_loginusers", &self.installation.loginusers_path)
    }

    fn write_loginusers(&self, data: &VdfObject) -> Result<()> {
        write_vdf("write_loginusers", &self.installation.loginusers_path, data)
    }

    // ! `local.vdf` holds the refresh token that signs an account in without its
    // password. Older clients, and SteamCMD, keep it under the same key in `config.vdf`.
    fn remove_saved_sign_in(&self, account_name: &str) -> Result<()> {
        edit_vdf("edit_config", &self.config_vdf_path(), |data| {
            let Some(steam) = data.path_mut(&CONFIG_KEYS, false) else {
                return false;
            };
            let listed = steam
                .get_object_mut("Accounts")
                .is_some_and(|accounts| accounts.remove(account_name).is_some());

            remove_connect_cache(steam, account_name) || listed
        })?;

        let Some(local) = self.installation.local_vdf_path() else {
            return Ok(());
        };
        edit_vdf("edit_local", &local, |data| {
            data.path_mut(&LOCAL_KEYS, false)
                .is_some_and(|steam| remove_connect_cache(steam, account_name))
        })
    }
}

// ! `ConnectCache` names each account by the CRC-32 of its lower-case login name in hexadecimal, not always zero-padded, followed by one more digit.
fn remove_connect_cache(steam: &mut VdfObject, account_name: &str) -> bool {
    let Some(cache) = steam.get_object_mut(CONNECT_CACHE) else {
        return false;
    };
    let account = u64::from(crc32fast::hash(account_name.to_lowercase().as_bytes()));
    let keys: Vec<String> = cache
        .keys()
        .filter(|key| u64::from_str_radix(key, 16).is_ok_and(|key| key >> 4 == account))
        .map(str::to_string)
        .collect();

    for key in &keys {
        cache.remove(key);
    }
    !keys.is_empty()
}

fn edit_vdf(
    step: &'static str,
    path: &Path,
    edit: impl FnOnce(&mut VdfObject) -> bool,
) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }

    let mut data = read_vdf(step, path)?;
    if edit(&mut data) {
        write_vdf(step, path, &data)?;
    }
    Ok(())
}

// ! The current client uses `AutoLogin`, but still obeys the older pair when it
// finds one, then deletes it: an older key that is there is the newer information.
fn is_marked_current(info: &VdfObject) -> bool {
    let key = if info.get_str("MostRecent").is_some() {
        "MostRecent"
    } else {
        "AutoLogin"
    };
    read_bool(info, key)
}

// ! Always both spellings: each client reads its own, and neither may keep an older answer.
fn mark_current(info: &mut VdfObject, current: bool) {
    let value = if current { "1" } else { "0" };
    for key in ["AutoLogin", "MostRecent", "AllowAutoLogin"] {
        info.set_string(key, value);
    }
}

fn read_bool(object: &VdfObject, key: &str) -> bool {
    object.get_str(key).map(parse_vdf_bool).unwrap_or(false)
}

fn parse_steam_id(text: &str) -> Option<u64> {
    text.parse()
        .ok()
        .filter(|_| text.bytes().all(|byte| byte.is_ascii_digit()))
}

pub fn read_vdf(step: &'static str, path: &Path) -> Result<VdfObject> {
    if !path.exists() {
        return Ok(VdfObject::new());
    }

    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_VDF_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| SteamError::io(step, error))?;
    if bytes.len() as u64 > MAX_VDF_BYTES {
        return Err(SteamError::Vdf {
            step,
            offset: bytes.len(),
        });
    }

    let text = String::from_utf8(bytes).map_err(|error| SteamError::Vdf {
        step,
        offset: error.utf8_error().valid_up_to(),
    })?;
    vdf::parse(&text).map_err(|error| SteamError::Vdf {
        step,
        offset: error.offset,
    })
}

pub fn write_vdf(step: &'static str, path: &Path, data: &VdfObject) -> Result<()> {
    let text = vdf::dump_verified(data).map_err(|error| SteamError::Vdf {
        step,
        offset: error.offset,
    })?;
    write_atomic(path, &text, WriteMode::PreserveExisting)
        .map_err(|error| SteamError::io(step, error))
}

fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}
