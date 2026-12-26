use super::log::EventKind;
use super::model::{EndReason, LogCursor, PlaytimeState};
use super::store::{load_state, save_state, SaveScope};
use super::{
    installation_key, AccountProvider, ClockRef, ProbeRef, CHECKPOINT_INTERVAL, LOG_DELAY,
    READ_CHUNK_SIZE,
};
use crate::error::{Result, SteamError};
use crate::games::SteamGameCatalog;
use crate::model::SteamInstallation;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use steam_kit::storage::Database;
use steam_kit::util::now_unix;

mod ingest;
mod reports;
mod sessions;

use sessions::RunningGame;

pub struct PlaytimeTracker {
    enabled: bool,
    database: Database,
    installation: String,
    log_path: PathBuf,
    catalog: SteamGameCatalog,
    state: PlaytimeState,
    last_checkpoint: f64,
    last_poll: f64,
    running: HashMap<String, RunningGame>,
    clock: ClockRef,
    probe: ProbeRef,
    account_provider: AccountProvider,
    dirty: bool,
    // ! Set when the stored history could not be read: saving would overwrite it with an empty one.
    unread: Option<SteamError>,
    stored_sessions: usize,
    // ! Reused, as a new 4 MiB buffer would be zeroed at
    // every poll: only its first `read` bytes mean anything.
    read_buffer: Vec<u8>,
}

impl PlaytimeTracker {
    pub fn with_tracking(
        installation: &SteamInstallation,
        database: Database,
        clock: ClockRef,
        probe: ProbeRef,
        account_provider: AccountProvider,
        enabled: bool,
    ) -> Self {
        let now = clock();
        let log_path = installation.game_log_path();
        let key = installation_key(installation);

        let (state, unread) = match load_state(&database, &key) {
            Ok(Some(state)) => (state, None),
            Ok(None) => (PlaytimeState::fresh(now), None),
            Err(error) => (PlaytimeState::fresh(now), Some(error)),
        };

        let stored_sessions = state.sessions.len();
        let mut tracker = Self {
            enabled,
            database,
            installation: key,
            log_path,
            catalog: SteamGameCatalog::new(installation),
            state,
            last_checkpoint: now,
            last_poll: now,
            running: HashMap::new(),
            clock,
            probe,
            account_provider,
            dirty: false,
            unread,
            stored_sessions,
            read_buffer: vec![0_u8; READ_CHUNK_SIZE as usize],
        };

        if !enabled {
            let sessions: Vec<_> = tracker
                .state
                .active_sessions
                .iter()
                .map(|(id, session)| {
                    (
                        id.clone(),
                        session.last_seen_at.unwrap_or(session.started_at),
                    )
                })
                .collect();
            for (id, end) in sessions {
                tracker.finish_session(&id, end, EndReason::TrackingDisabled, None);
            }
        } else {
            if tracker.state.active_sessions.is_empty() {
                tracker.initialize_at_log_end();
                tracker.discover_games_already_running();
            } else {
                tracker.resume_sessions(now);
            }
            // ! A failed save leaves `dirty` set, so the first poll retries and reports it.
            let _ = tracker.persist();
        }

        tracker
    }

    pub fn unread(&self) -> Option<&SteamError> {
        self.unread.as_ref()
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<()> {
        if self.enabled == enabled {
            return Ok(());
        }
        // ! A history that could not be read is never saved, so stopping has nothing to wait for; starting still reports it.
        if !enabled && self.unread.is_some() {
            self.switch(enabled);
            return Ok(());
        }

        if self.enabled {
            self.poll()?;
        }
        self.persist_transition(|tracker| tracker.switch(enabled))
    }

    fn switch(&mut self, enabled: bool) {
        let now = (self.clock)();
        let ids: Vec<_> = self.state.active_sessions.keys().cloned().collect();
        for id in ids {
            self.finish_session(&id, now, EndReason::TrackingDisabled, None);
        }

        self.enabled = enabled;
        self.last_checkpoint = now;
        self.last_poll = now;
        self.initialize_at_log_end();
        if enabled {
            self.discover_games_already_running();
        }
    }

    pub fn clear_all_history(&mut self) -> Result<()> {
        // ! What could not be read is deleted here on purpose, so nothing is left to protect.
        let unread = self.unread.take();
        let cleared = self.persist_transition_scoped(SaveScope::EveryInstallation, |tracker| {
            let now = (tracker.clock)();
            tracker.state = PlaytimeState::fresh(now);
            tracker.last_checkpoint = now;
            tracker.last_poll = now;
            tracker.running.clear();
            tracker.initialize_at_log_end();
            if tracker.enabled {
                tracker.discover_games_already_running();
            }
        });

        if cleared.is_err() {
            self.unread = unread;
        }
        cleared
    }

    fn persist_transition(&mut self, action: impl FnOnce(&mut Self)) -> Result<()> {
        self.persist_transition_scoped(SaveScope::ThisInstallation, action)
    }

    fn persist_transition_scoped(
        &mut self,
        scope: SaveScope,
        action: impl FnOnce(&mut Self),
    ) -> Result<()> {
        let previous = (
            self.state.clone(),
            self.enabled,
            self.last_checkpoint,
            self.last_poll,
            self.running.clone(),
            self.dirty,
        );
        action(self);
        if let Err(error) = self.persist_scoped(scope) {
            (
                self.state,
                self.enabled,
                self.last_checkpoint,
                self.last_poll,
                self.running,
                self.dirty,
            ) = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn poll(&mut self) -> Result<bool> {
        if !self.enabled {
            return Ok(false);
        }
        let now = (self.clock)();
        let (events, cursor_changed) = self.read_new_events();
        let mut changed = cursor_changed;

        for mut event in events {
            // ! These lines were written since the last poll, but can read as another time: the
            // clock was corrected, or it is the hour repeated when daylight saving time ends.
            event.timestamp = event.timestamp.max(self.last_poll - LOG_DELAY).min(now);
            changed |= match event.kind {
                EventKind::Start => self.handle_start(&event),
                EventKind::End => self.handle_end(&event),
                EventKind::Remove => self.finish_session(
                    &event.app_id,
                    event.timestamp,
                    EndReason::SteamRunningList,
                    None,
                ),
            };
        }

        changed |= self.reconcile_processes(now);
        self.last_poll = now;

        if !self.state.active_sessions.is_empty()
            && (now - self.last_checkpoint).abs() >= CHECKPOINT_INTERVAL
        {
            self.last_checkpoint = now;
            changed = true;
        }

        if changed || self.dirty {
            self.persist()?;
        }
        Ok(changed)
    }

    pub fn close(&mut self) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        self.poll()?;
        self.persist()
    }

    fn persist(&mut self) -> Result<()> {
        self.persist_scoped(SaveScope::ThisInstallation)
    }

    fn persist_scoped(&mut self, scope: SaveScope) -> Result<()> {
        let result = self.save(scope);
        self.dirty = result.is_err();
        if result.is_ok() {
            self.stored_sessions = self.state.sessions.len();
        }
        result
    }

    fn save(&self, scope: SaveScope) -> Result<()> {
        if self.unread.is_some() {
            return Err(SteamError::io(
                "save_playtime",
                std::io::Error::other("stored history could not be read"),
            ));
        }
        save_state(
            &self.database,
            &self.installation,
            &self.state,
            scope,
            self.stored_sessions,
        )
    }
}

pub(super) fn log_cursor(
    device: u64,
    inode: u64,
    offset: u64,
    modified: f64,
    head: &[u8],
) -> LogCursor {
    LogCursor {
        known: true,
        device,
        inode,
        modified,
        offset,
        head: head.to_vec(),
    }
}

pub(super) fn new_session_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{nanos:032x}{count:08x}")
}

pub fn system_clock() -> ClockRef {
    Arc::new(now_unix)
}
