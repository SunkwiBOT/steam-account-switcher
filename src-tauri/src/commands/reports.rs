use super::dto::*;
use crate::{avatars, state::AppState};
use std::sync::Arc;
use steam_core::error_code::ErrorCode;
use steam_core::metadata::RankStore;
use steam_core::model::{masked_identity, SteamAccount, MASKED_LABEL};
use steam_core::playtime::{
    AccountPlaytime, DailyPlaytime, GamePlaytime, MachineGamePlaytime, PlaytimeStatus,
    PlaytimeTracker, SessionPlaytime,
};
use steam_kit::logging;
use tauri::State;

const DAILY_POINTS: i64 = 90;

fn daily_points(entries: Vec<DailyPlaytime>) -> Vec<DailyPointDto> {
    entries
        .into_iter()
        .map(|entry| DailyPointDto {
            day: format!(
                "{:04}-{:02}-{:02}",
                entry.day.year(),
                entry.day.month() as u8,
                entry.day.day()
            ),
            seconds: entry.seconds,
            sessions: entry.sessions,
        })
        .collect()
}

struct Catalog {
    accounts: Vec<SteamAccount>,
    masked: bool,
}

impl Catalog {
    fn account(&self, steam_id: &str) -> Option<&SteamAccount> {
        self.accounts
            .iter()
            .find(|account| account.steam_id == steam_id)
    }

    fn avatar(&self, steam_id: &str) -> Option<String> {
        self.account(steam_id)
            .and_then(|account| account.avatar_path.as_deref())
            .and_then(avatars::data_url)
    }

    fn identity(&self, steam_id: &str, recorded: &str, persona: &str) -> (String, String) {
        if let Some(account) = self.account(steam_id) {
            return masked_identity(account, self.masked);
        }

        let gone = SteamAccount {
            steam_id: steam_id.to_string(),
            account_name: recorded.to_string(),
            persona_name: persona.to_string(),
            avatar_path: None,
            most_recent: false,
            timestamp: None,
        };
        masked_identity(&gone, self.masked)
    }

    // ! The page takes an empty one, while names are masked, as an identity it must show as hidden.
    fn persona_name(&self, steam_id: &str, recorded: &str) -> String {
        self.account(steam_id)
            .map_or(recorded, |account| &account.persona_name)
            .to_string()
    }

    fn account_name(&self, account_id: &str, recorded: &str) -> String {
        self.account(account_id)
            .map(|account| account.account_name.as_str())
            .filter(|name| !name.is_empty())
            .unwrap_or(recorded)
            .to_string()
    }
}

fn report_for_account(
    tracker: &PlaytimeTracker,
    account: &SteamAccount,
    ranks: &RankStore,
    catalog: &Catalog,
) -> ReportDto {
    let games = tracker.account_games(&account.steam_id);
    let session_count: u64 = games.iter().map(|game| game.sessions).sum();
    let choice = ranks.choice_for(account);
    let sessions = tracker.session_history(Some(&account.steam_id));
    let game_count = games.len();

    ReportDto {
        account_id: Some(account.steam_id.clone()),
        total_seconds: tracker.account_seconds(&account.steam_id),
        game_count,
        account_count: 1,
        session_count,
        rank: choice.value,
        rank_template: choice.template,
        statistics: tracker.history_statistics(&sessions).into(),
        games: games.into_iter().map(game_dto).collect(),
        machine_games: Vec::new(),
        accounts: Vec::new(),
        daily: daily_points(tracker.daily_playtime(DAILY_POINTS, &sessions)),
        sessions: sessions
            .iter()
            .map(|session| session_dto(session, catalog))
            .collect(),
        machine: false,
    }
}

fn game_dto(game: GamePlaytime) -> GameDto {
    GameDto {
        app_id: game.app_id,
        name: game.name,
        sessions: game.sessions,
        seconds: game.seconds,
        status: if game.active {
            PlaytimeStatus::Running
        } else {
            PlaytimeStatus::Finished
        },
    }
}

fn machine_game_dto(game: MachineGamePlaytime) -> MachineGameDto {
    MachineGameDto {
        app_id: game.app_id,
        name: game.name,
        accounts: game.account_count,
        sessions: game.sessions,
        seconds: game.seconds,
        status: if game.active {
            PlaytimeStatus::Running
        } else {
            PlaytimeStatus::Finished
        },
    }
}

fn account_playtime_dto(account: AccountPlaytime, catalog: &Catalog) -> AccountPlaytimeDto {
    let (display_name, initial) = catalog.identity(
        &account.account_id,
        &account.account_name,
        &account.persona_name,
    );

    AccountPlaytimeDto {
        display_name,
        account_name: if catalog.masked {
            MASKED_LABEL.to_string()
        } else {
            catalog.account_name(&account.account_id, &account.account_name)
        },
        persona_name: catalog.persona_name(&account.account_id, &account.persona_name),
        initial,
        avatar: catalog.avatar(&account.account_id),
        games: account.game_count,
        seconds: account.seconds,
        status: if account.active {
            PlaytimeStatus::Running
        } else {
            PlaytimeStatus::Finished
        },
        account_id: account.account_id,
    }
}

fn session_dto(session: &SessionPlaytime, catalog: &Catalog) -> SessionDto {
    let (display_name, initial) = catalog.identity(
        &session.account_id,
        &session.account_name,
        &session.persona_name,
    );

    SessionDto {
        session_id: session.session_id.clone(),
        account_id: session.account_id.clone(),
        account_name: (!catalog.masked).then(|| session.account_name.clone()),
        display_name,
        persona_name: catalog.persona_name(&session.account_id, &session.persona_name),
        initial,
        game_name: session.game_name.clone(),
        app_id: session.app_id.clone(),
        started_at: session.started_at,
        ended_at: session.ended_at,
        launch_timestamp: session.launch_timestamp,
        process_create_time: session.process_create_time,
        root_pid: session.root_pid,
        coverage: session.tracking_mode,
        end_reason: session.end_reason,
        exit_code: session.exit_code,
        status: if session.active {
            PlaytimeStatus::Running
        } else {
            PlaytimeStatus::Finished
        },
        seconds: session.duration_seconds,
    }
}

#[tauri::command(async)]
pub fn account_report(
    state: State<'_, AppState>,
    steam_id: String,
) -> Result<ReportDto, ErrorCode> {
    logging::read("account_report", || {
        let (tracker, account, ranks, catalog) = report_context(&state, Some(&steam_id))?;
        let Some(account) = account else {
            return Err(ErrorCode::AccountUnavailable);
        };

        let tracker = tracker.ok_or(ErrorCode::PlaytimeUnavailable)?;
        let tracker = tracker.lock().map_err(|_| ErrorCode::PlaytimeBusy)?;

        Ok(report_for_account(&tracker, &account, &ranks, &catalog))
    })
}

#[tauri::command(async)]
pub fn machine_report(state: State<'_, AppState>) -> Result<ReportDto, ErrorCode> {
    logging::read("machine_report", || {
        let (tracker, _account, _ranks, catalog) = report_context(&state, None)?;
        let tracker = tracker.ok_or(ErrorCode::PlaytimeUnavailable)?;
        let tracker = tracker.lock().map_err(|_| ErrorCode::PlaytimeBusy)?;

        let games = tracker.machine_games();
        let accounts = tracker.account_playtimes();
        let tracked = accounts
            .iter()
            .filter(|account| account.seconds > 0.0 || account.active)
            .count();
        let sessions = tracker.session_history(None);
        let statistics = tracker.history_statistics(&sessions);

        Ok(ReportDto {
            account_id: None,
            total_seconds: tracker.global_seconds(),
            game_count: games.len(),
            account_count: tracked,
            session_count: statistics.session_count as u64,
            rank: String::new(),
            rank_template: String::new(),
            statistics: statistics.into(),
            games: Vec::new(),
            machine_games: games.into_iter().map(machine_game_dto).collect(),
            accounts: accounts
                .into_iter()
                .map(|account| account_playtime_dto(account, &catalog))
                .collect(),
            daily: daily_points(tracker.daily_playtime(DAILY_POINTS, &sessions)),
            sessions: sessions
                .iter()
                .map(|session| session_dto(session, &catalog))
                .collect(),
            machine: true,
        })
    })
}

type ReportContext = (
    Option<Arc<std::sync::Mutex<PlaytimeTracker>>>,
    Option<SteamAccount>,
    RankStore,
    Catalog,
);

fn report_context(state: &AppState, steam_id: Option<&str>) -> Result<ReportContext, ErrorCode> {
    let accounts = state.display_accounts();
    let inner = state.lock();
    let account = steam_id.and_then(|steam_id| {
        accounts
            .iter()
            .find(|account| account.steam_id == steam_id)
            .cloned()
    });
    let catalog = Catalog {
        accounts,
        masked: inner.settings.data().masked(),
    };
    Ok((inner.tracker.clone(), account, inner.ranks.clone(), catalog))
}
