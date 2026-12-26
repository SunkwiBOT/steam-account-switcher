use std::collections::BTreeMap;

use steam_kit::storage::{rusqlite, Database};

use crate::error::Result;
use crate::model::SteamAccount;
use crate::ranks::{self, DEFAULT_TEMPLATE, UNRANKED};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankChoice {
    pub template: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Entry {
    template: String,
    rank: String,
}

#[derive(Debug, Clone)]
pub struct RankStore {
    database: Database,
    entries: BTreeMap<String, Entry>,
}

impl RankStore {
    // ! A database that cannot be read starts empty: the account then shows as unranked instead of blocking the application.
    pub fn load(database: Database) -> Self {
        let entries = database
            .read("read_ranks", |connection| {
                let mut statement =
                    connection.prepare("SELECT steam_id, template, rank FROM rank_choice")?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        Entry {
                            template: row.get(1)?,
                            rank: row.get(2)?,
                        },
                    ))
                })?;
                rows.collect::<rusqlite::Result<BTreeMap<_, _>>>()
            })
            .unwrap_or_default();
        Self { database, entries }
    }

    pub fn choice_for(&self, account: &SteamAccount) -> RankChoice {
        let Some(entry) = self.entries.get(&account_key(account)) else {
            return RankChoice {
                template: DEFAULT_TEMPLATE.to_string(),
                value: UNRANKED.to_string(),
            };
        };

        let template = if ranks::template(&entry.template).is_some() {
            entry.template.clone()
        } else {
            DEFAULT_TEMPLATE.to_string()
        };

        RankChoice {
            value: ranks::normalize(&template, &entry.rank),
            template,
        }
    }

    // ! Leaves this copy as it is, so the state lock is not
    // held during the write; `apply` then records the choice.
    pub fn save_rank(
        &self,
        account: &SteamAccount,
        template: &str,
        value: &str,
    ) -> Result<RankChoice> {
        let template = if ranks::template(template).is_some() {
            template.to_string()
        } else {
            DEFAULT_TEMPLATE.to_string()
        };
        let value = ranks::normalize(&template, value);
        let key = account_key(account);
        self.database.transaction("save_rank", |transaction| {
            transaction.execute(
                "INSERT INTO rank_choice (steam_id, account_name, persona_name, template, rank)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(steam_id) DO UPDATE SET
                    account_name = excluded.account_name,
                    persona_name = excluded.persona_name,
                    template = excluded.template,
                    rank = excluded.rank",
                (
                    &key,
                    &account.account_name,
                    &account.persona_name,
                    &template,
                    &value,
                ),
            )?;
            Ok(())
        })?;
        Ok(RankChoice { template, value })
    }

    // ! As `save_rank`: `forget` then drops the choice from this copy.
    pub fn delete_rank(&self, steam_id: &str) -> Result<()> {
        self.database.transaction("delete_rank", |transaction| {
            transaction.execute("DELETE FROM rank_choice WHERE steam_id = ?1", [steam_id])
        })?;
        Ok(())
    }

    pub fn forget(&mut self, steam_id: &str) {
        self.entries.remove(steam_id);
    }

    pub fn apply(&mut self, account: &SteamAccount, choice: RankChoice) {
        self.entries.insert(
            account_key(account),
            Entry {
                template: choice.template,
                rank: choice.value,
            },
        );
    }
}

fn account_key(account: &SteamAccount) -> String {
    if account.steam_id.is_empty() {
        account.account_name.clone()
    } else {
        account.steam_id.clone()
    }
}
