use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use steam_core::error::SteamError;
use steam_core::error_code::ErrorCode;
use steam_core::model::without_verbatim_prefix;
use steam_kit::folders::Folders;
use steam_kit::logging;
use steam_kit::storage::rusqlite::{self, Connection, OptionalExtension, Transaction};
use steam_kit::storage::{put_setting, read_setting, Database};
use steam_kit::util::write_private;

use super::Settings;
use crate::failures::FailureLog;
use crate::retained_accounts::SavedAccountProfile;

pub struct SettingsStore {
    database: Database,
    pub(super) data: Settings,
    // ! The defaults stand in for stored settings that could not be read: saving them would erase the stored folders, colours and notes.
    unread: bool,
    save_failures: FailureLog,
}

impl SettingsStore {
    pub fn load(database: Database) -> Self {
        let (data, unread) = match database.read("read_settings", read_settings) {
            Ok(data) => (data, false),
            Err(error) => {
                logging::storage_error("load_settings", &error);
                (Settings::default(), true)
            }
        };
        let mut store = Self {
            database,
            data,
            unread,
            save_failures: FailureLog::default(),
        };

        if !store.data.unreadable_account_notes.is_empty() {
            let notes = std::mem::take(&mut store.data.unreadable_account_notes);
            let exported = notes.len();
            store.data.unreadable_account_notes =
                export_unreadable_notes(store.database.path(), notes);
            // ! Only the copies now safe in a file leave the database.
            if store.data.unreadable_account_notes.len() < exported {
                let _ = store.save();
            }
        }
        store
    }

    pub fn data(&self) -> &Settings {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut Settings {
        &mut self.data
    }

    pub fn save(&mut self) -> Result<(), ErrorCode> {
        let saved = if self.unread {
            Err(SteamError::config(ErrorCode::SettingsSaveFailed))
        } else {
            self.database
                .transaction("save_settings", |transaction| {
                    write_settings(transaction, &self.data)
                })
                .map_err(SteamError::from)
        };
        self.save_failures.record("save_settings", &saved);

        saved.map_err(|_| ErrorCode::SettingsSaveFailed)
    }
}

fn read_text(connection: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    connection
        .query_row("SELECT value FROM setting WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()
}

const NOTES_KEY: &str = "account_notes";
const UNREADABLE_NOTES_KEY: &str = "account_notes_unreadable";

// ! Notes cannot be rebuilt from Steam: an unparsable value
// is kept as it is, with every copy from an earlier run.
fn read_notes(
    connection: &Connection,
) -> rusqlite::Result<(BTreeMap<String, String>, Vec<String>)> {
    let mut kept = connection
        .prepare("SELECT value FROM setting WHERE key LIKE ?1 ORDER BY key")?
        .query_map([format!("{UNREADABLE_NOTES_KEY}%")], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    let Some(text) = read_text(connection, NOTES_KEY)? else {
        return Ok((BTreeMap::new(), kept));
    };

    let notes = match serde_json::from_str(&text) {
        Ok(notes) => notes,
        Err(error) => {
            logging::write(&format!(
                "action=read_account_notes status=failed result=kept_aside category={:?} line={} column={}",
                error.classify(),
                error.line(),
                error.column()
            ));
            kept.push(text);
            BTreeMap::new()
        }
    };
    Ok((notes, kept))
}

fn export_unreadable_notes(database_path: &Path, notes: Vec<String>) -> Vec<String> {
    let Some(directory) = database_path.parent().filter(|path| path.is_dir()) else {
        return notes;
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    notes
        .into_iter()
        .enumerate()
        .filter_map(|(index, text)| {
            let path = directory.join(format!("account-notes-recovered-{stamp}-{index}.json"));
            match write_private(&path, &text) {
                Ok(()) => {
                    logging::write(&format!(
                        "action=export_account_notes status=ok file={}",
                        path.file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    ));
                    None
                }
                Err(error) => {
                    logging::write(&format!(
                        "action=export_account_notes status=failed error={error}"
                    ));
                    Some(text)
                }
            }
        })
        .collect()
}

pub(super) fn read_settings(connection: &Connection) -> rusqlite::Result<Settings> {
    let defaults = Settings::default();
    // ! Up to 2.4.0, the roots were stored with the prefix of `canonicalize` on Windows.
    let roots = |sql: &str| -> rusqlite::Result<Vec<String>> {
        let mut roots = connection
            .prepare(sql)?
            .query_map([], |row| row.get::<_, String>(0))?
            .map(|root| Ok(without_verbatim_prefix(root?.into()).display().to_string()))
            .collect::<rusqlite::Result<Vec<_>>>()?;
        roots.sort();
        roots.dedup();
        Ok(roots)
    };

    let guard_account_profiles = connection
        .prepare(
            "SELECT steam_id, account_name, persona_name, avatar_path, timestamp FROM retained_account",
        )?
        .query_map([], |row| {
            let avatar: Option<String> = row.get(3)?;
            Ok((
                row.get::<_, String>(0)?,
                SavedAccountProfile {
                    account_name: row.get(1)?,
                    persona_name: row.get(2)?,
                    avatar_path: avatar.map(PathBuf::from),
                    timestamp: row.get(4)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<BTreeMap<_, _>>>()?;

    let (account_notes, unreadable_account_notes) = read_notes(connection)?;

    Ok(Settings {
        language: read_setting(connection, "language")?.unwrap_or(defaults.language),
        show_account_names: read_setting(connection, "show_account_names")?
            .unwrap_or(defaults.show_account_names),
        show_steam_ids: read_setting(connection, "show_steam_ids")?
            .unwrap_or(defaults.show_steam_ids),
        show_installation_selector: read_setting(connection, "show_installation_selector")?
            .unwrap_or(defaults.show_installation_selector),
        tracking_enabled: read_setting(connection, "tracking_enabled")?
            .unwrap_or(defaults.tracking_enabled),
        close_to_tray: read_setting(connection, "close_to_tray")?.unwrap_or(defaults.close_to_tray),
        update_interval: read_setting(connection, "update_interval")?
            .unwrap_or(defaults.update_interval),
        search_scope: read_setting(connection, "search_scope")?.unwrap_or(defaults.search_scope),
        vault_lock_interval: read_setting(connection, "vault_lock_interval")?
            .unwrap_or(defaults.vault_lock_interval),
        last_update_check_at: read_setting::<Option<u64>>(connection, "last_update_check_at")?
            .flatten(),
        hidden_installations: roots(
            "SELECT root FROM installation WHERE hidden = 1 ORDER BY root",
        )?,
        custom_installations: roots(
            "SELECT root FROM installation WHERE custom = 1 ORDER BY root",
        )?,
        folders: Folders::read(connection)?,
        account_notes,
        unreadable_account_notes,
        guard_account_profiles,
        vault_offer_dismissed: read_setting(connection, "vault_offer_dismissed")?
            .unwrap_or(defaults.vault_offer_dismissed),
    })
}

pub(super) fn write_settings(
    transaction: &Transaction<'_>,
    settings: &Settings,
) -> rusqlite::Result<()> {
    // ! `setting` also holds keys of `steam_kit::storage`: only the ones written below are touched.
    transaction.execute_batch(
        "DELETE FROM installation;
         DELETE FROM retained_account;",
    )?;

    put_setting(transaction, "language", &settings.language)?;
    put_setting(
        transaction,
        "show_account_names",
        &settings.show_account_names,
    )?;
    put_setting(transaction, "show_steam_ids", &settings.show_steam_ids)?;
    put_setting(
        transaction,
        "show_installation_selector",
        &settings.show_installation_selector,
    )?;
    put_setting(transaction, "tracking_enabled", &settings.tracking_enabled)?;
    put_setting(transaction, "close_to_tray", &settings.close_to_tray)?;
    put_setting(transaction, "update_interval", &settings.update_interval)?;
    put_setting(transaction, "search_scope", &settings.search_scope)?;
    put_setting(
        transaction,
        "vault_lock_interval",
        &settings.vault_lock_interval,
    )?;
    put_setting(
        transaction,
        "last_update_check_at",
        &settings.last_update_check_at,
    )?;
    put_setting(
        transaction,
        "vault_offer_dismissed",
        &settings.vault_offer_dismissed,
    )?;
    put_setting(transaction, NOTES_KEY, &settings.account_notes)?;
    transaction.execute(
        "DELETE FROM setting WHERE key LIKE ?1",
        [format!("{UNREADABLE_NOTES_KEY}%")],
    )?;
    for (index, text) in settings.unreadable_account_notes.iter().enumerate() {
        transaction.execute(
            "INSERT INTO setting (key, value) VALUES (?1, ?2)",
            (format!("{UNREADABLE_NOTES_KEY}.{index:04}"), text),
        )?;
    }

    settings.folders.write(transaction)?;

    let mut installations: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for root in &settings.hidden_installations {
        installations.entry(root).or_default().0 = true;
    }
    for root in &settings.custom_installations {
        installations.entry(root).or_default().1 = true;
    }
    for (root, (hidden, custom)) in installations {
        transaction.execute(
            "INSERT INTO installation (root, hidden, custom) VALUES (?1, ?2, ?3)",
            (root, hidden, custom),
        )?;
    }

    for (steam_id, profile) in &settings.guard_account_profiles {
        transaction.execute(
            "INSERT INTO retained_account (steam_id, account_name, persona_name, avatar_path, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            (
                steam_id,
                &profile.account_name,
                &profile.persona_name,
                profile
                    .avatar_path
                    .as_ref()
                    .map(|path| path.to_string_lossy().to_string()),
                profile.timestamp,
            ),
        )?;
    }
    Ok(())
}
