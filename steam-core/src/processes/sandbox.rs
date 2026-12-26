use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

use sysinfo::System;

use super::ProcessFacts;

// ! The unit of the times in `/proc`, the same on every architecture the application is built for.
const TICKS_PER_SECOND: f64 = 100.0;

// ! Inside its sandbox Steam numbers processes from 1: the numbers it logs mean nothing
// outside. The folder stays open, so the games are still found once the client has gone.
#[derive(Debug)]
pub(super) struct SandboxedProcesses {
    folder: File,
    client: (u32, u64),
    booted_at: f64,
}

struct Stat {
    zombie: bool,
    started_ticks: u64,
}

impl SandboxedProcesses {
    pub(super) fn seen_by(client: u32) -> io::Result<Self> {
        let host = Path::new("/proc").join(client.to_string());

        Ok(Self {
            client: (client, read_stat(&host)?.started_ticks),
            folder: File::open(host.join("root/proc"))?,
            booted_at: booted_at(),
        })
    }

    pub(super) fn client_is_running(&self) -> bool {
        let (pid, started_ticks) = self.client;
        read_stat(&Path::new("/proc").join(pid.to_string()))
            .is_ok_and(|stat| stat.started_ticks == started_ticks)
    }

    pub(super) fn facts(&self, pid: u32) -> ProcessFacts {
        let process = format!("/proc/self/fd/{}/{pid}", self.folder.as_raw_fd());

        match read_stat(Path::new(&process)) {
            Ok(stat) if !stat.zombie => {
                let since_boot = stat.started_ticks as f64 / TICKS_PER_SECOND;
                ProcessFacts {
                    running: true,
                    start_time: Some(self.booted_at + since_boot),
                    start_time_now: Some(booted_at() + since_boot),
                }
            }
            _ => ProcessFacts::default(),
        }
    }
}

fn booted_at() -> f64 {
    System::boot_time().unwrap_or_default() as f64
}

// ! The name of the program can hold spaces and brackets:
// the other fields are counted from the last bracket.
fn read_stat(process: &Path) -> io::Result<Stat> {
    const STARTED_FIELD: usize = 19;

    let text = fs::read_to_string(process.join("stat"))?;
    let fields: Vec<&str> = text
        .rsplit_once(')')
        .map(|(_, fields)| fields.split_whitespace().collect())
        .unwrap_or_default();

    match (
        fields.first(),
        fields
            .get(STARTED_FIELD)
            .and_then(|ticks| ticks.parse().ok()),
    ) {
        (Some(state), Some(started_ticks)) => Ok(Stat {
            zombie: *state == "Z",
            started_ticks,
        }),
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}
