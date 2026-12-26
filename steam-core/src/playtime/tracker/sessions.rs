use super::{new_session_id, PlaytimeTracker};
use crate::model::SteamAccount;
use crate::playtime::log::{probe_event_process, GameProcessEvent};
use crate::playtime::model::{EndReason, SessionRecord, TrackingMode};
use crate::playtime::LOG_DELAY;

#[derive(Debug, Clone, Default)]
pub(super) struct RunningGame {
    pub(super) processes: Vec<TrackedProcess>,
    missing_since: Option<f64>,
}

#[derive(Debug, Clone)]
pub(super) struct TrackedProcess {
    pub(super) pid: u32,
    pub(super) created_at: Option<f64>,
}

impl PlaytimeTracker {
    // ! A short-lived process may already be gone: the end line still to come closes its session.
    pub(super) fn handle_start(&mut self, event: &GameProcessEvent) -> bool {
        let Some(pid) = event.pid else {
            return false;
        };

        let process = TrackedProcess {
            pid,
            created_at: (self.probe)(pid).start_time,
        };
        // ! The log decides, not the processes: a launcher read as started and already gone has its end line further on.
        let goes_on = self
            .running
            .get(&event.app_id)
            .is_some_and(|game| !game.processes.is_empty());
        self.add_process(event, process, goes_on, event.timestamp, TrackingMode::Full)
    }

    // ! A start logged before the tracker was there to see it only counts when that process is still alive, and from now on.
    pub(super) fn handle_earlier_start(&mut self, event: &GameProcessEvent, now: f64) -> bool {
        if !probe_event_process(event, self.probe.as_ref()).running {
            return false;
        }

        let goes_on = self.is_running(&event.app_id);
        self.logged_process(event).is_some_and(|process| {
            self.add_process(event, process, goes_on, now, TrackingMode::Partial)
        })
    }

    fn add_process(
        &mut self,
        event: &GameProcessEvent,
        process: TrackedProcess,
        goes_on: bool,
        started_at: f64,
        tracking_mode: TrackingMode,
    ) -> bool {
        if let Some(session) = self.state.active_sessions.get(&event.app_id) {
            if self.is_tracked(event) {
                return false;
            }

            if goes_on {
                self.running
                    .entry(event.app_id.clone())
                    .or_default()
                    .processes
                    .push(process);
                return false;
            }

            let last_seen_at = session.last_seen_at.unwrap_or(session.started_at);
            self.finish_session(
                &event.app_id,
                event.timestamp.min(last_seen_at + LOG_DELAY),
                EndReason::ReplacedByNewLaunch,
                None,
            );
        }

        self.start_session(event, process, started_at, tracking_mode)
    }

    // ! The first process is often a launcher that exits while the game goes on.
    pub(super) fn handle_end(&mut self, event: &GameProcessEvent) -> bool {
        if !self.is_tracked(event) {
            return false;
        }

        if let Some(session) = self.state.active_sessions.get_mut(&event.app_id) {
            if session.root_pid == event.pid {
                session.exit_code = event.exit_code;
            }
        }

        let Some(game) = self.running.get_mut(&event.app_id) else {
            return false;
        };
        game.processes
            .retain(|process| Some(process.pid) != event.pid);

        game.processes.is_empty()
            && self.finish_session(
                &event.app_id,
                event.timestamp,
                EndReason::RootProcessExitLog,
                event.exit_code,
            )
    }

    pub(super) fn handle_earlier_end(&mut self, event: &GameProcessEvent) -> bool {
        if self.is_tracked(event) {
            self.count_time_closed(event);
        }

        self.handle_end(event)
    }

    pub(super) fn finish_earlier_session(
        &mut self,
        event: &GameProcessEvent,
        reason: EndReason,
    ) -> bool {
        self.count_time_closed(event);
        self.finish_session(&event.app_id, event.timestamp, reason, None)
    }

    fn count_time_closed(&mut self, event: &GameProcessEvent) {
        if let Some(session) = self.state.active_sessions.get_mut(&event.app_id) {
            if session
                .last_seen_at
                .is_none_or(|last_seen_at| last_seen_at < event.timestamp)
            {
                session.ran_until(event.timestamp);
            }
        }
    }

    fn is_tracked(&self, event: &GameProcessEvent) -> bool {
        self.running.get(&event.app_id).is_some_and(|game| {
            game.processes
                .iter()
                .any(|process| Some(process.pid) == event.pid)
        })
    }

    fn start_session(
        &mut self,
        event: &GameProcessEvent,
        process: TrackedProcess,
        started_at: f64,
        tracking_mode: TrackingMode,
    ) -> bool {
        let Some(account) = self.resolve_active_account() else {
            return false;
        };
        if account.steam_id.is_empty() {
            return false;
        }

        let game_name = self.catalog.name_for(&event.app_id);

        let account_state = self
            .state
            .accounts
            .entry(account.steam_id.clone())
            .or_default();
        account_state.account_name = account.account_name.clone();
        account_state.persona_name = account.persona_name.clone();

        self.state.active_sessions.insert(
            event.app_id.clone(),
            SessionRecord {
                session_id: new_session_id(),
                account_id: account.steam_id,
                account_name: account.account_name,
                persona_name: account.persona_name,
                app_id: event.app_id.clone(),
                game_name,
                root_pid: event.pid,
                process_create_time: process.created_at,
                launch_timestamp: event.timestamp,
                detected_at: (self.clock)(),
                started_at,
                last_seen_at: Some(started_at),
                tracking_mode,
                ..SessionRecord::default()
            },
        );
        self.running.insert(
            event.app_id.clone(),
            RunningGame {
                processes: vec![process],
                missing_since: None,
            },
        );
        true
    }

    pub(super) fn finish_session(
        &mut self,
        app_id: &str,
        ended_at: f64,
        end_reason: EndReason,
        exit_code: Option<i32>,
    ) -> bool {
        let Some(session) = self.state.active_sessions.remove(app_id) else {
            return false;
        };
        self.running.remove(app_id);

        let started_at = if session.started_at > 0.0 {
            session.started_at
        } else {
            ended_at
        };
        let seconds = session.played_until(ended_at);
        let ended_at = ended_at.max(started_at);
        let game_name = self.game_name(&session);

        if let Some(account) = self.state.accounts.get_mut(&session.account_id) {
            account.total_seconds += seconds;
            let game = account.games.entry(session.app_id.clone()).or_default();
            game.name = game_name.clone();
            game.total_seconds += seconds;
            game.sessions += 1;
            game.last_played_at = Some(ended_at);
        }

        let session_id = if session.session_id.is_empty() {
            new_session_id()
        } else {
            session.session_id.clone()
        };

        if !self
            .state
            .sessions
            .iter()
            .any(|record| record.session_id == session_id)
        {
            self.state.sessions.push(SessionRecord {
                root_pid: session.root_pid,
                process_create_time: session.process_create_time,
                ended_at: Some(ended_at),
                duration_seconds: Some(seconds),
                tracked_started_at: Some(started_at),
                session_id,
                end_reason: Some(end_reason),
                exit_code: session.exit_code.or(exit_code),
                ..session
            });
        }

        true
    }

    // ! A process can disappear before Steam writes its end line, which
    // holds the exact time and exit code: the session waits for it a little.
    pub(super) fn reconcile_processes(&mut self, now: f64) -> bool {
        let mut changed = false;
        let app_ids: Vec<String> = self.state.active_sessions.keys().cloned().collect();

        for app_id in app_ids {
            if self.is_running(&app_id) {
                if let Some(game) = self.running.get_mut(&app_id) {
                    game.missing_since = None;
                }
                if let Some(session) = self.state.active_sessions.get_mut(&app_id) {
                    session.seen_running(now);
                }
                continue;
            }

            let missing_since = *self
                .running
                .entry(app_id.clone())
                .or_default()
                .missing_since
                .get_or_insert(now);
            if (now - missing_since).abs() >= LOG_DELAY {
                changed |=
                    self.finish_session(&app_id, missing_since, EndReason::ProcessExit, None);
            }
        }

        changed
    }

    pub(super) fn end_missing_sessions(&mut self, now: f64) {
        let app_ids: Vec<String> = self.state.active_sessions.keys().cloned().collect();

        for app_id in app_ids {
            let running = self.is_running(&app_id);
            let Some(session) = self.state.active_sessions.get_mut(&app_id) else {
                continue;
            };

            if running {
                session.ran_until(now);
            } else {
                let last_seen_at = session.last_seen_at.unwrap_or(now);
                self.finish_session(
                    &app_id,
                    now.min(last_seen_at + LOG_DELAY),
                    EndReason::ProcessMissingAfterRestart,
                    None,
                );
            }
        }
    }

    pub(super) fn resolve_active_account(&self) -> Option<SteamAccount> {
        (self.account_provider)()
    }

    pub(super) fn game_name(&self, session: &SessionRecord) -> String {
        if !session.game_name.is_empty() {
            return session.game_name.clone();
        }
        self.catalog.display_name_for(&session.app_id)
    }

    // ! A dead process keeps the time of its launch, so that another one given the same pid later is not taken for it.
    pub(super) fn logged_process(&self, event: &GameProcessEvent) -> Option<TrackedProcess> {
        let facts = probe_event_process(event, self.probe.as_ref());
        let created_at = if facts.running {
            facts.start_time
        } else {
            Some(event.timestamp)
        };

        event.pid.map(|pid| TrackedProcess { pid, created_at })
    }

    fn is_running(&self, app_id: &str) -> bool {
        self.running.get(app_id).is_some_and(|game| {
            game.processes.iter().any(|process| {
                let facts = (self.probe)(process.pid);
                let reused = facts
                    .start_time
                    .zip(process.created_at)
                    .is_some_and(|(actual, expected)| (actual - expected).abs() > 2.0);

                facts.running && !reused
            })
        })
    }
}
