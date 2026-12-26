use super::sessions::TrackedProcess;
use super::{log_cursor, PlaytimeTracker};
use crate::playtime::log::{
    file_identity, parse_gameprocess_line, read_head, recent_game_events, tracked_processes,
    EventKind, GameProcessEvent,
};
use crate::playtime::model::EndReason;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

impl PlaytimeTracker {
    pub(super) fn initialize_at_log_end(&mut self) {
        match std::fs::metadata(&self.log_path) {
            Ok(metadata) => {
                let (device, inode, modified) = file_identity(&metadata);
                let head = File::open(&self.log_path)
                    .and_then(|mut handle| read_head(&mut handle))
                    .unwrap_or_default();
                self.state.source = log_cursor(device, inode, metadata.len(), modified, &head);
            }
            Err(_) => {
                self.state.source = log_cursor(0, 0, 0, 0.0, &[]);
            }
        }
    }

    pub(super) fn discover_games_already_running(&mut self) {
        let Ok(events) = recent_game_events(&self.log_path, None) else {
            return;
        };

        let now = (self.clock)();
        for event in tracked_processes(events) {
            self.handle_earlier_start(&event, now);
        }
    }

    pub(super) fn resume_sessions(&mut self, now: f64) {
        self.restore_running_games();

        loop {
            let (events, advanced) = self.read_new_events();
            if !advanced {
                break;
            }

            for mut event in events {
                event.timestamp = event.timestamp.min(now);
                match event.kind {
                    EventKind::Start => self.handle_earlier_start(&event, now),
                    EventKind::End => self.handle_earlier_end(&event),
                    EventKind::Remove => {
                        self.finish_earlier_session(&event, EndReason::SteamRunningList)
                    }
                };
            }
        }

        self.end_missing_sessions(now);
    }

    // ! The stored session only knows its first process, often a launcher
    // that has exited since: the lines before the cursor name the others.
    fn restore_running_games(&mut self) {
        let logged = if self.log_is_the_one_read_before() {
            recent_game_events(&self.log_path, Some(self.state.source.offset)).unwrap_or_default()
        } else {
            Vec::new()
        };

        for event in tracked_processes(logged) {
            if self.state.active_sessions.contains_key(&event.app_id) {
                if let Some(process) = self.logged_process(&event) {
                    self.running
                        .entry(event.app_id)
                        .or_default()
                        .processes
                        .push(process);
                }
            }
        }

        for (app_id, session) in &self.state.active_sessions {
            let game = self.running.entry(app_id.clone()).or_default();
            if game.processes.is_empty() {
                game.processes
                    .extend(session.root_pid.map(|pid| TrackedProcess {
                        pid,
                        created_at: session.process_create_time,
                    }));
            }
        }
    }

    fn log_is_the_one_read_before(&self) -> bool {
        let Ok(mut handle) = File::open(&self.log_path) else {
            return false;
        };
        let Ok(metadata) = handle.metadata() else {
            return false;
        };
        let (device, inode, _) = file_identity(&metadata);

        read_head(&mut handle).is_ok_and(|head| self.is_known_log(device, inode, &head))
    }

    // ! A rotated log can reuse the device and inode, and Windows
    // always reports 0: only the head fingerprint is reliable.
    fn is_known_log(&self, device: u64, inode: u64, head: &[u8]) -> bool {
        let source = &self.state.source;
        source.known
            && head.starts_with(&source.head)
            && source.device == device
            && source.inode == inode
    }

    pub(super) fn read_new_events(&mut self) -> (Vec<GameProcessEvent>, bool) {
        let Ok(mut handle) = File::open(&self.log_path) else {
            return (Vec::new(), false);
        };
        let Ok(metadata) = handle.metadata() else {
            return (Vec::new(), false);
        };

        let Ok(head) = read_head(&mut handle) else {
            return (Vec::new(), false);
        };
        let (device, inode, modified) = file_identity(&metadata);
        let same_file = self.is_known_log(device, inode, &head);

        let mut offset = if same_file {
            self.state.source.offset
        } else {
            0
        };
        if offset > metadata.len() {
            offset = 0;
        }

        if handle.seek(SeekFrom::Start(offset)).is_err() {
            return (Vec::new(), false);
        }

        let read = match handle.read(&mut self.read_buffer) {
            Ok(read) => read,
            Err(_) => return (Vec::new(), false),
        };
        let bytes = &self.read_buffer[..read];

        let Some(last_line_end) = bytes.iter().rposition(|byte| *byte == b'\n') else {
            if !same_file {
                self.state.source = log_cursor(device, inode, offset, modified, &head);
            }
            return (Vec::new(), !same_file);
        };

        let events = String::from_utf8_lossy(&bytes[..=last_line_end])
            .lines()
            .filter_map(parse_gameprocess_line)
            .collect();
        let new_offset = offset + last_line_end as u64 + 1;
        self.state.source = log_cursor(device, inode, new_offset, modified, &head);

        (events, true)
    }
}
