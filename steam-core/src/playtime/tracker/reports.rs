use super::PlaytimeTracker;
use crate::local_time::{local_date, local_midnight};
use crate::playtime::model::{
    AccountPlaytime, ActiveGame, DailyPlaytime, EndReason, GamePlaytime, MachineGamePlaytime,
    PlaytimeState, PlaytimeStatistics, SessionPlaytime, SessionRecord,
};
use std::collections::{HashMap, HashSet};
use time::Duration;

impl PlaytimeTracker {
    pub fn account_seconds(&self, account_id: &str) -> f64 {
        let stored = self
            .state
            .accounts
            .get(account_id)
            .map(|account| account.total_seconds)
            .unwrap_or(0.0);

        let now = (self.clock)();
        stored
            + self
                .state
                .active_sessions
                .values()
                .filter(|session| session.account_id == account_id)
                .map(|session| session.played_until(now))
                .sum::<f64>()
    }

    pub fn session_count(&self, account_id: Option<&str>) -> usize {
        count_sessions(&self.state, account_id)
    }

    pub fn global_seconds(&self) -> f64 {
        let stored: f64 = self
            .state
            .accounts
            .values()
            .map(|account| account.total_seconds)
            .sum();

        let now = (self.clock)();
        stored
            + self
                .state
                .active_sessions
                .values()
                .map(|session| session.played_until(now))
                .sum::<f64>()
    }

    pub fn active_games(&self) -> Vec<ActiveGame> {
        let now = (self.clock)();
        let mut games: Vec<ActiveGame> = self
            .state
            .active_sessions
            .values()
            .map(|session| ActiveGame {
                app_id: session.app_id.clone(),
                name: self.game_name(session),
                account_id: session.account_id.clone(),
                elapsed_seconds: session.played_until(now),
            })
            .collect();

        games.sort_by_key(|game| game.name.to_lowercase());
        games
    }

    pub fn account_games(&self, account_id: &str) -> Vec<GamePlaytime> {
        let mut games: HashMap<String, GamePlaytime> = HashMap::new();

        if let Some(account) = self.state.accounts.get(account_id) {
            for (app_id, game) in &account.games {
                games.insert(
                    app_id.clone(),
                    GamePlaytime {
                        app_id: app_id.clone(),
                        name: if game.name.is_empty() {
                            self.catalog.display_name_for(app_id)
                        } else {
                            game.name.clone()
                        },
                        seconds: game.total_seconds,
                        sessions: game.sessions,
                        active: false,
                    },
                );
            }
        }

        let now = (self.clock)();
        for session in self.state.active_sessions.values() {
            if session.account_id != account_id {
                continue;
            }

            let live = session.played_until(now);
            let entry = games.entry(session.app_id.clone()).or_insert(GamePlaytime {
                app_id: session.app_id.clone(),
                name: self.game_name(session),
                seconds: 0.0,
                sessions: 0,
                active: true,
            });
            entry.seconds += live;
            entry.active = true;
        }

        let mut games: Vec<GamePlaytime> = games.into_values().collect();
        games.sort_by(|left, right| {
            right
                .seconds
                .partial_cmp(&left.seconds)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        games
    }

    pub fn account_playtimes(&self) -> Vec<AccountPlaytime> {
        let active_accounts: HashSet<&str> = self
            .state
            .active_sessions
            .values()
            .map(|session| session.account_id.as_str())
            .collect();

        let mut summaries: Vec<AccountPlaytime> = self
            .state
            .accounts
            .iter()
            .map(|(account_id, account)| {
                let games = self.account_games(account_id);
                AccountPlaytime {
                    account_id: account_id.clone(),
                    account_name: account.account_name.clone(),
                    persona_name: account.persona_name.clone(),
                    seconds: self.account_seconds(account_id),
                    game_count: games.len(),
                    active: active_accounts.contains(account_id.as_str()),
                }
            })
            .collect();

        summaries.sort_by(|left, right| {
            right
                .seconds
                .partial_cmp(&left.seconds)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| {
                    let left_label = if left.persona_name.is_empty() {
                        &left.account_name
                    } else {
                        &left.persona_name
                    };
                    let right_label = if right.persona_name.is_empty() {
                        &right.account_name
                    } else {
                        &right.persona_name
                    };
                    left_label.to_lowercase().cmp(&right_label.to_lowercase())
                })
        });

        summaries
    }

    pub fn machine_games(&self) -> Vec<MachineGamePlaytime> {
        struct Aggregate {
            name: String,
            seconds: f64,
            sessions: u64,
            accounts: HashSet<String>,
            active: bool,
        }

        let mut aggregate: HashMap<String, Aggregate> = HashMap::new();
        for account in self.account_playtimes() {
            for game in self.account_games(&account.account_id) {
                let entry = aggregate.entry(game.app_id.clone()).or_insert(Aggregate {
                    name: game.name.clone(),
                    seconds: 0.0,
                    sessions: 0,
                    accounts: HashSet::new(),
                    active: false,
                });
                entry.seconds += game.seconds;
                entry.sessions += game.sessions;
                entry.accounts.insert(account.account_id.clone());
                entry.active |= game.active;
            }
        }

        let mut games: Vec<MachineGamePlaytime> = aggregate
            .into_iter()
            .map(|(app_id, entry)| MachineGamePlaytime {
                app_id,
                name: entry.name,
                seconds: entry.seconds,
                sessions: entry.sessions,
                account_count: entry.accounts.len(),
                active: entry.active,
            })
            .collect();

        games.sort_by(|left, right| {
            right
                .seconds
                .partial_cmp(&left.seconds)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        games
    }

    // ! The running sessions too.
    pub fn session_history(&self, account_id: Option<&str>) -> Vec<SessionPlaytime> {
        let now = (self.clock)();
        // ! A game Steam has no name for is looked up in its files each time it is asked.
        let mut looked_up: HashMap<&str, String> = HashMap::new();

        let finished = self.state.sessions.iter().map(|record| (record, false));
        let running = self
            .state
            .active_sessions
            .values()
            .map(|record| (record, true));
        let mut sessions: Vec<SessionPlaytime> = finished
            .chain(running)
            .filter(|(record, _)| !record.account_id.is_empty() && !record.app_id.is_empty())
            .filter(|(record, _)| account_id.is_none_or(|wanted| record.account_id == wanted))
            .map(|(record, active)| {
                let game_name = if record.game_name.is_empty() {
                    looked_up
                        .entry(&record.app_id)
                        .or_insert_with(|| self.game_name(record))
                        .clone()
                } else {
                    record.game_name.clone()
                };
                session_view(record, game_name, now, active)
            })
            .collect();

        sessions.sort_by(|left, right| {
            right
                .started_at
                .partial_cmp(&left.started_at)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| right.session_id.cmp(&left.session_id))
        });
        sessions
    }

    pub fn daily_playtime(&self, days: i64, sessions: &[SessionPlaytime]) -> Vec<DailyPlaytime> {
        let days = days.clamp(1, 366);
        let now = (self.clock)();
        let first_day = local_date(now as i64) - Duration::days(days - 1);
        let midnights: Vec<f64> = (0..=days)
            .map(|offset| local_midnight(first_day + Duration::days(offset)) as f64)
            .collect();
        let mut buckets: Vec<DailyPlaytime> = (0..days)
            .map(|offset| DailyPlaytime {
                day: first_day + Duration::days(offset),
                seconds: 0.0,
                sessions: 0,
            })
            .collect();

        for session in sessions {
            if session.duration_seconds <= 0.0 {
                continue;
            }

            let start = session.started_at;
            let mut end = session.ended_at.unwrap_or(now).min(now);
            // ! A clock set back during the session can leave it
            // ending before it started, with time played all the same.
            if end <= start {
                end = start + session.duration_seconds;
            }

            // ! Below 1 when the computer slept during the session: only the
            // total played is recorded, so it is spread over the whole span.
            let rate = session.duration_seconds / (end - start);
            let first = midnights
                .partition_point(|midnight| *midnight <= start)
                .saturating_sub(1);

            for (bucket, bounds) in buckets.iter_mut().zip(midnights.windows(2)).skip(first) {
                if bounds[0] >= end {
                    break;
                }

                let overlap = end.min(bounds[1]) - start.max(bounds[0]);
                if overlap > 0.0 {
                    bucket.seconds += overlap * rate;
                    bucket.sessions += 1;
                }
            }
        }

        buckets
    }

    pub fn history_statistics(&self, sessions: &[SessionPlaytime]) -> PlaytimeStatistics {
        let durations = || sessions.iter().map(|session| session.duration_seconds);

        PlaytimeStatistics {
            session_count: sessions.len(),
            average_session_seconds: if sessions.is_empty() {
                0.0
            } else {
                durations().sum::<f64>() / sessions.len() as f64
            },
            longest_session_seconds: durations().fold(0.0, f64::max),
            history_started_at: self.state.history_started_at,
        }
    }
}

fn session_view(
    record: &SessionRecord,
    game_name: String,
    now: f64,
    active: bool,
) -> SessionPlaytime {
    let started_at = record
        .tracked_started_at
        .unwrap_or(if record.started_at > 0.0 {
            record.started_at
        } else {
            now
        });
    let ended_at = if active { None } else { record.ended_at };
    let duration_seconds = match (active, record.duration_seconds) {
        (true, _) => record.played_until(now),
        (false, Some(duration)) => duration,
        (false, None) => (ended_at.unwrap_or(now) - started_at).max(0.0),
    };

    SessionPlaytime {
        session_id: record.session_id.clone(),
        account_id: record.account_id.clone(),
        account_name: record.account_name.clone(),
        persona_name: record.persona_name.clone(),
        app_id: record.app_id.clone(),
        game_name,
        launch_timestamp: if record.launch_timestamp > 0.0 {
            record.launch_timestamp
        } else {
            started_at
        },
        started_at,
        ended_at,
        duration_seconds,
        active,
        tracking_mode: record.tracking_mode,
        end_reason: if active {
            None
        } else {
            Some(record.end_reason.unwrap_or(EndReason::Unknown))
        },
        exit_code: record.exit_code,
        root_pid: record.root_pid,
        process_create_time: record.process_create_time,
    }
}

// ! From the counters, so a live snapshot never scans the whole session history.
fn count_sessions(state: &PlaytimeState, account_id: Option<&str>) -> usize {
    let completed: usize = match account_id {
        Some(account_id) => state
            .accounts
            .get(account_id)
            .map(|account| {
                account
                    .games
                    .values()
                    .map(|game| game.sessions as usize)
                    .sum()
            })
            .unwrap_or(0),
        None => state
            .accounts
            .values()
            .flat_map(|account| account.games.values())
            .map(|game| game.sessions as usize)
            .sum(),
    };
    let active = match account_id {
        Some(account_id) => state
            .active_sessions
            .values()
            .filter(|session| session.account_id == account_id)
            .count(),
        None => state.active_sessions.len(),
    };
    completed + active
}
