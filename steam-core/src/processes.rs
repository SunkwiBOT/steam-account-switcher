use crate::error_code::ErrorCode;
#[cfg(target_os = "linux")]
use std::collections::HashMap;
use std::path::Path;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::process::Child;
use std::sync::{Mutex, MutexGuard};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use sandbox::SandboxedProcesses;
use steam_kit::launch;
use steam_kit::logging;
#[cfg(target_os = "linux")]
use steam_kit::util::now_unix;
use sysinfo::{
    Pid, Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, Uid, UpdateKind,
};

use crate::error::{Result, SteamError};
#[cfg(target_os = "linux")]
use crate::model::InstallKind;
use crate::model::SteamInstallation;

#[cfg(target_os = "linux")]
mod sandbox;

#[cfg(windows)]
pub const STEAM_PROCESS_NAMES: &[&str] = &["steam.exe", "steamwebhelper.exe"];

// ! The real client runs from inside the data root as `steam_osx`; the `/Applications/Steam.app` stub exits as soon as it hands off.
#[cfg(target_os = "macos")]
pub const STEAM_PROCESS_NAMES: &[&str] = &["steam_osx", "steamwebhelper"];

#[cfg(target_os = "linux")]
pub const STEAM_PROCESS_NAMES: &[&str] = &[
    "steam",
    "steam.sh",
    "steamwebhelper",
    "steam-runtime-supervisor",
    "steam-runtime-launcher",
    "steam-runtime-check-requirements",
];

// ! The kernel's `comm` field, which `Process::name()` reads on Linux, is capped at 15 bytes.
#[cfg(target_os = "linux")]
const PROCESS_NAME_LIMIT: usize = 15;

fn is_steam_process(name: &str) -> bool {
    let lowered = name.to_ascii_lowercase();
    STEAM_PROCESS_NAMES.iter().any(|candidate| {
        let candidate = truncated_process_name(candidate);
        lowered == candidate || lowered == format!("{candidate}.exe")
    })
}

fn truncated_process_name(candidate: &str) -> String {
    let lowered = candidate.to_ascii_lowercase();
    #[cfg(target_os = "linux")]
    {
        lowered.chars().take(PROCESS_NAME_LIMIT).collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        lowered
    }
}

// ! `steam -shutdown` runs as a `steam` process of its own and outlives the client; counting it as a client would make the shutdown never finish.
fn is_shutdown_request(process: &Process) -> bool {
    process.cmd().iter().any(|argument| argument == "-shutdown")
}

const POLL_INTERVAL: Duration = Duration::from_millis(250);
// ! Steam waits by itself for a game that has just closed to
// reach Steam Cloud, which takes minutes on a slow connection.
const STOP_LIMIT: Duration = Duration::from_secs(10 * 60);
const KILL_TIMEOUT: Duration = Duration::from_secs(8);
const LAUNCH_ATTEMPTS: usize = 4;
const LAUNCH_TIMING: LaunchTiming = LaunchTiming {
    attempt: Duration::from_secs(8),
    // ! How long the launcher takes to hand off is documented nowhere: this gap is cautious.
    retry_gap: Duration::from_millis(1500),
    starting: Duration::from_secs(30),
};
// ! A client that crashes as it starts does so within this time.
const START_WATCH: Duration = Duration::from_secs(15);
// ! An update replaces the client by a new process: a shorter absence is not the end of it.
const START_GONE: Duration = Duration::from_secs(3);
// ! Steam's main process can close before its helpers
// do: a launch right away may be handed to one of those.
const SHUTDOWN_SETTLE: Duration = Duration::from_millis(1500);
// ! `steam_processes` counts a leftover `-shutdown` helper:
// it gets this long to finish before a launch goes on anyway.
const SHUTDOWN_HELPER_GRACE: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ProcessFacts {
    pub running: bool,
    // ! Never changes for a given process and monitor,
    // so it tells two processes with the same pid apart.
    pub start_time: Option<f64>,
    // ! The same instant on the clock as it is set now.
    pub start_time_now: Option<f64>,
}

#[derive(Debug)]
pub struct ProcessMonitor {
    system: System,
    #[cfg(target_os = "linux")]
    sandboxes: HashMap<PathBuf, SandboxedProcesses>,
}

impl Default for ProcessMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessMonitor {
    pub fn new() -> Self {
        Self {
            // ! Only sysinfo's backend for platforms it does not support returns an error;
            // the app is built for Linux, Windows and macOS, which it supports.
            system: System::new().expect("sysinfo supports this platform"),
            #[cfg(target_os = "linux")]
            sandboxes: HashMap::new(),
        }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet)
                .with_cmd(UpdateKind::OnlyIfNotSet),
        );
    }

    // ! Read back from this process itself rather than an OS-specific call, so the Steam of another user is never treated as this one's client.
    fn own_process(&self) -> Option<&Process> {
        self.system.process(Pid::from_u32(std::process::id()))
    }

    fn belongs_to_user(&self, process: &Process) -> bool {
        let own = self.own_process();

        same_user(own.and_then(Process::user_id), process.user_id())
            .unwrap_or_else(|| is_ours_without_owner(own, process))
    }

    fn steam_processes_matching(&self, exclude_shutdown_requests: bool) -> Vec<(u32, String)> {
        let own_pid = std::process::id();
        self.system
            .processes()
            .iter()
            .filter(|(pid, _)| pid.as_u32() != own_pid)
            .filter(|(_, process)| process.status() != ProcessStatus::Zombie)
            .filter(|(_, process)| is_steam_process(&process.name().to_string_lossy()))
            .filter(|(_, process)| self.belongs_to_user(process))
            .filter(|(_, process)| !exclude_shutdown_requests || !is_shutdown_request(process))
            .map(|(pid, process)| (pid.as_u32(), process.name().to_string_lossy().to_string()))
            .collect()
    }

    pub fn steam_processes(&self) -> Vec<(u32, String)> {
        self.steam_processes_matching(false)
    }

    pub fn steam_client_processes(&self) -> Vec<(u32, String)> {
        self.steam_processes_matching(true)
    }

    pub fn is_steam_running(&self) -> bool {
        !self.steam_client_processes().is_empty()
    }

    fn filtered_for(
        &self,
        processes: Vec<(u32, String)>,
        installation: &SteamInstallation,
    ) -> Vec<(u32, String)> {
        processes
            .into_iter()
            .filter(|(pid, _)| {
                self.system
                    .process(Pid::from_u32(*pid))
                    .is_some_and(|process| matches_installation(process, installation))
            })
            .collect()
    }

    pub fn steam_processes_for(&self, installation: &SteamInstallation) -> Vec<(u32, String)> {
        self.filtered_for(self.steam_processes(), installation)
    }

    pub fn steam_client_processes_for(
        &self,
        installation: &SteamInstallation,
    ) -> Vec<(u32, String)> {
        self.filtered_for(self.steam_client_processes(), installation)
    }

    pub fn is_steam_running_for(&self, installation: &SteamInstallation) -> bool {
        !self.steam_client_processes_for(installation).is_empty()
    }

    fn kill_steam(&self, installation: &SteamInstallation) {
        for (pid, _) in self.steam_client_processes_for(installation) {
            if let Some(process) = self.system.process(Pid::from_u32(pid)) {
                let _ = process.kill();
            }
        }
    }

    pub fn process_facts(&mut self, pid: u32) -> ProcessFacts {
        let target = Pid::from_u32(pid);
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[target]),
            true,
            ProcessRefreshKind::nothing(),
        );

        match self.system.process(target) {
            Some(process) if process.status() != ProcessStatus::Zombie => ProcessFacts {
                running: true,
                start_time: Some(process.start_time() as f64),
                start_time_now: Some(start_time_now(process)),
            },
            _ => ProcessFacts::default(),
        }
    }

    // ! A Snap shares the process numbers of the system; Flatpak gives its applications their own.
    pub fn logged_process_facts(
        &mut self,
        installation: &SteamInstallation,
        pid: u32,
    ) -> ProcessFacts {
        #[cfg(target_os = "linux")]
        if installation.kind == InstallKind::Flatpak {
            return self
                .sandbox_of(installation)
                .map(|sandbox| sandbox.facts(pid))
                .unwrap_or_default();
        }
        #[cfg(not(target_os = "linux"))]
        let _ = installation;

        self.process_facts(pid)
    }

    #[cfg(target_os = "linux")]
    fn sandbox_of(&mut self, installation: &SteamInstallation) -> Option<&SandboxedProcesses> {
        let known = self
            .sandboxes
            .get(&installation.root)
            .is_some_and(SandboxedProcesses::client_is_running);

        if !known {
            self.refresh();
            // ! The client itself: its web helper can be in a sandbox of its own.
            let started = self
                .steam_client_processes_for(installation)
                .into_iter()
                .filter(|(_, name)| name == STEAM_PROCESS_NAMES[0])
                .find_map(|(pid, _)| SandboxedProcesses::seen_by(pid).ok());
            if let Some(sandbox) = started {
                self.sandboxes.insert(installation.root.clone(), sandbox);
            }
        }

        self.sandboxes.get(&installation.root)
    }
}

// ! Linux counts a process's start from the boot, whose date sysinfo reads once per `System`: it is wrong once the clock has been corrected.
#[cfg(target_os = "linux")]
fn start_time_now(process: &Process) -> f64 {
    now_unix() - process.run_time() as f64
}

#[cfg(not(target_os = "linux"))]
fn start_time_now(process: &Process) -> f64 {
    process.start_time() as f64
}

// ! `None` when an owner cannot be read.
fn same_user(mine: Option<&Uid>, theirs: Option<&Uid>) -> Option<bool> {
    Some(mine? == theirs?)
}

// ! Windows hides the owner of another user's process, but also of one this user runs as administrator.
#[cfg(windows)]
fn is_ours_without_owner(own: Option<&Process>, process: &Process) -> bool {
    is_in_own_session(
        own.and_then(Process::session_id),
        process.session_id(),
        process.pid(),
        crate::windows_registry::active_process_pid(),
    )
}

#[cfg(not(windows))]
fn is_ours_without_owner(_own: Option<&Process>, _process: &Process) -> bool {
    true
}

// ! `published` is the pid this user's Steam writes in the registry.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_in_own_session(
    own: Option<Pid>,
    session: Option<Pid>,
    pid: Pid,
    published: Option<u32>,
) -> bool {
    (session.is_some() && session == own) || published == Some(pid.as_u32())
}

// ! The launcher script (`steam.sh`) and the client it hands off to are
// different files under the root. Windows' `SteamPath` is stored in lower case.
fn matches_installation(process: &Process, installation: &SteamInstallation) -> bool {
    match process.exe() {
        Some(exe) if !exe.as_os_str().is_empty() => {
            runs_from(process.pid(), exe, &installation.root)
        }
        // ! `exe()` can come back empty across a UID or
        // namespace boundary: the client may still be there.
        _ => true,
    }
}

// ! Flatpak mounts its own folder over the home folder, so its client
// reports the path a native one would have: folders are looked up
// through `/proc/<pid>/root` and compared by identity, never by name.
#[cfg(target_os = "linux")]
fn runs_from(pid: Pid, exe: &Path, root: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    let Ok(root) = std::fs::metadata(root) else {
        return false;
    };
    let process_root = PathBuf::from(format!("/proc/{pid}/root"));

    exe.ancestors()
        .skip(1)
        .filter_map(|folder| folder.strip_prefix("/").ok())
        .filter_map(|folder| std::fs::metadata(process_root.join(folder)).ok())
        .any(|folder| folder.dev() == root.dev() && folder.ino() == root.ino())
}

#[cfg(not(target_os = "linux"))]
fn runs_from(_pid: Pid, exe: &Path, root: &Path) -> bool {
    contained_in(exe, root)
}

#[cfg(not(target_os = "linux"))]
fn contained_in(exe: &Path, root: &Path) -> bool {
    let exe = crate::model::resolve(exe);
    let root = crate::model::resolve(root);
    #[cfg(windows)]
    {
        let exe = exe.to_string_lossy().to_ascii_lowercase();
        let root = root.to_string_lossy().to_ascii_lowercase();
        Path::new(&exe).starts_with(Path::new(&root))
    }
    #[cfg(not(windows))]
    {
        exe.starts_with(&root)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StopOrder {
    #[default]
    Wait,
    GiveUp,
    Force,
}

pub trait StopWatch {
    fn order(&self, waited: Duration) -> StopOrder;
    fn over(&self);
}

pub fn terminate_steam(installation: &SteamInstallation, watch: &dyn StopWatch) -> Result<()> {
    let mut monitor = ProcessMonitor::new();
    monitor.refresh();
    if !monitor.is_steam_running_for(installation) {
        wait_for_shutdown_helpers(&mut monitor, installation, SHUTDOWN_HELPER_GRACE);
        return Ok(());
    }

    let mut shutdown = request_shutdown_process(installation);
    let stopped = wait_for_stop(&mut monitor, installation, &mut shutdown, watch);
    watch.over();
    if let Some(child) = shutdown {
        launch::reap_in_background(child);
    }
    stopped?;

    wait_for_shutdown_helpers(&mut monitor, installation, SHUTDOWN_HELPER_GRACE);
    sleep(SHUTDOWN_SETTLE);
    Ok(())
}

fn wait_for_stop(
    monitor: &mut ProcessMonitor,
    installation: &SteamInstallation,
    shutdown: &mut Option<Child>,
    watch: &dyn StopWatch,
) -> Result<()> {
    let asked_at = Instant::now();
    let mut killed_at: Option<Instant> = None;

    loop {
        reap(shutdown);
        monitor.refresh();
        if !monitor.is_steam_running_for(installation) {
            return Ok(());
        }

        if let Some(killed_at) = killed_at {
            if killed_at.elapsed() >= KILL_TIMEOUT {
                return Err(SteamError::config(ErrorCode::SteamStopFailed));
            }
        } else {
            let waited = asked_at.elapsed();
            match watch.order(waited) {
                StopOrder::Wait if waited < STOP_LIMIT => {}
                StopOrder::Wait | StopOrder::GiveUp => {
                    return Err(SteamError::config(ErrorCode::SteamStillClosing));
                }
                StopOrder::Force => {
                    monitor.kill_steam(installation);
                    killed_at = Some(Instant::now());
                }
            }
        }
        sleep(POLL_INTERVAL);
    }
}

// ! Else it stays a zombie for as long as Steam takes to close.
fn reap(shutdown: &mut Option<Child>) {
    if let Some(child) = shutdown.as_mut() {
        if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
            *shutdown = None;
        }
    }
}

// ! A launch while a shutdown request still runs only feeds that dying helper.
fn wait_for_shutdown_helpers(
    monitor: &mut ProcessMonitor,
    installation: &SteamInstallation,
    timeout: Duration,
) {
    let deadline = Instant::now() + timeout;
    loop {
        monitor.refresh();
        if monitor.steam_processes_for(installation).is_empty() {
            return;
        }
        if Instant::now() >= deadline {
            return;
        }
        sleep(Duration::from_millis(200));
    }
}

fn run_detached(installation: &SteamInstallation, command: &[String]) -> Result<()> {
    let child = run_detached_process(installation, command)?;
    launch::reap_in_background(child);
    Ok(())
}

// ! In Steam's own folder, as its shortcut does: the Windows client looks for some of its files there.
fn run_detached_process(installation: &SteamInstallation, command: &[String]) -> Result<Child> {
    let (program, arguments) = command
        .split_first()
        .ok_or_else(|| SteamError::config(ErrorCode::SteamStartFailed))?;

    launch::detached(program)
        .args(arguments)
        .current_dir(&installation.root)
        .spawn()
        .map_err(|error| SteamError::io("start_steam", error))
}

struct LaunchTiming {
    attempt: Duration,
    retry_gap: Duration,
    starting: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClientState {
    Absent,
    #[cfg_attr(not(windows), allow(dead_code))]
    Starting,
    Ready,
}

// ! A start is no longer watched once another operation
// begins, or it would bring back a client closed on purpose.
static OPERATION: Mutex<u64> = Mutex::new(0);

fn current_operation() -> MutexGuard<'static, u64> {
    OPERATION.lock().unwrap_or_else(|error| error.into_inner())
}

pub fn launch_steam_verified(installation: &SteamInstallation) -> Result<()> {
    if installation.launch_command.is_empty() {
        return Err(SteamError::config(ErrorCode::SteamStartFailed));
    }

    let mut monitor = ProcessMonitor::new();
    bring_up(
        || run_detached(installation, &installation.launch_command),
        || {
            monitor.refresh();
            client_state(&mut monitor, installation)
        },
        &LAUNCH_TIMING,
    )
}

// ! The `steam` launcher hands its command line to a running client and exits:
// a launch while the previous one is still closing silently does nothing.
fn bring_up(
    mut start: impl FnMut() -> Result<()>,
    mut state: impl FnMut() -> ClientState,
    timing: &LaunchTiming,
) -> Result<()> {
    for attempt in 1..=LAUNCH_ATTEMPTS {
        start()?;
        let mut reached = wait_while(&mut state, timing.attempt, |state| {
            state != ClientState::Ready
        });
        if reached == ClientState::Starting {
            reached = wait_while(&mut state, timing.starting, |state| {
                state == ClientState::Starting
            });
        }
        // ! Still starting after all this time: it installs its own update, and signs the chosen account in when it is done.
        if reached != ClientState::Absent {
            return Ok(());
        }
        if attempt < LAUNCH_ATTEMPTS {
            sleep(timing.retry_gap);
        }
    }

    Err(SteamError::config(ErrorCode::SteamStartFailed))
}

fn wait_while(
    state: &mut impl FnMut() -> ClientState,
    timeout: Duration,
    goes_on: impl Fn(ClientState) -> bool,
) -> ClientState {
    let deadline = Instant::now() + timeout;
    loop {
        let reached = state();
        if !goes_on(reached) || Instant::now() >= deadline {
            return reached;
        }
        sleep(POLL_INTERVAL);
    }
}

pub fn watch_start(installation: SteamInstallation, lost: impl FnOnce() + Send + 'static) {
    if !cfg!(windows) {
        return;
    }
    let operation = *current_operation();

    std::thread::spawn(move || {
        let mut monitor = ProcessMonitor::new();
        let kept = keep_started(
            || {
                dies_within(START_WATCH, START_GONE, || {
                    monitor.refresh();
                    monitor.is_steam_running_for(&installation)
                })
            },
            || {
                let current = current_operation();
                (*current == operation).then(|| {
                    let started = run_detached(&installation, &installation.launch_command).is_ok();
                    logging::write(&format!("action=start_steam_again started={started}"));
                    started
                })
            },
        );
        if !kept && *current_operation() == operation {
            logging::write("action=start_steam_again status=failed result=closed_again");
            lost();
        }
    });
}

// ! `start_again` answers `None` when Steam was closed on purpose meanwhile.
fn keep_started(
    mut dies: impl FnMut() -> bool,
    start_again: impl FnOnce() -> Option<bool>,
) -> bool {
    if !dies() {
        return true;
    }

    match start_again() {
        Some(started) => started && !dies(),
        None => true,
    }
}

fn dies_within(watch: Duration, gone: Duration, mut is_running: impl FnMut() -> bool) -> bool {
    let started_at = Instant::now();
    let mut missing_since: Option<Instant> = None;

    loop {
        if is_running() {
            missing_since = None;
            if started_at.elapsed() >= watch {
                return false;
            }
        } else if missing_since.get_or_insert_with(Instant::now).elapsed() >= gone {
            return true;
        }
        sleep(POLL_INTERVAL);
    }
}

// ! The launcher is a process named "steam" too, there well before the
// real client: on Windows only the registry's PID tells them apart.
#[cfg(windows)]
fn client_state(monitor: &mut ProcessMonitor, installation: &SteamInstallation) -> ClientState {
    if steam_owns_a_running_pid(monitor) {
        ClientState::Ready
    } else if monitor.is_steam_running_for(installation) {
        ClientState::Starting
    } else {
        ClientState::Absent
    }
}

// ! A published pid proves nothing here: `steam.pid` survives
// a reboot, and Flatpak numbers its processes apart.
#[cfg(not(windows))]
fn client_state(monitor: &mut ProcessMonitor, installation: &SteamInstallation) -> ClientState {
    if monitor.is_steam_running_for(installation) {
        ClientState::Ready
    } else {
        ClientState::Absent
    }
}

#[cfg(windows)]
fn steam_owns_a_running_pid(monitor: &mut ProcessMonitor) -> bool {
    crate::windows_registry::active_process_pid()
        .is_some_and(|pid| pid != 0 && monitor.process_facts(pid).running)
}

// ! `steam -shutdown` may start a whole client that verifies the installation for
// half a minute first: the runtime helper talks to the running one through its pipe.
fn request_shutdown_process(installation: &SteamInstallation) -> Option<Child> {
    if installation.launch_command.is_empty() {
        return None;
    }

    #[cfg(target_os = "linux")]
    if let Some(command) = shutdown_command(installation) {
        if let Ok(mut child) = run_detached_process(installation, &command) {
            let asked = child_exits(&mut child);
            launch::reap_in_background(child);
            if asked {
                return None;
            }
        }
    }

    let mut command = installation.launch_command.clone();
    command.push("-shutdown".to_string());
    run_detached_process(installation, &command).ok()
}

// ! The helper normally exits at once. One still alive after these 2 seconds
// is left running: killing it would also kill the shutdown request it relays.
#[cfg(target_os = "linux")]
fn child_exits(child: &mut Child) -> bool {
    const ATTEMPTS: usize = 20;
    const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(100);
    for _ in 0..ATTEMPTS {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => sleep(EXIT_POLL_INTERVAL),
            Err(_) => return false,
        }
    }
    true
}

// ! The helper writes to the pipe under `$HOME/.steam`, which is the native client's: run for a Flatpak or Snap installation, it would close a native Steam running next to it.
#[cfg(target_os = "linux")]
fn shutdown_command(installation: &SteamInstallation) -> Option<Vec<String>> {
    if installation.kind != InstallKind::Native {
        return None;
    }

    let mut bases = vec![installation.root.clone()];
    if let Some(prefix) = &installation.prefix {
        bases.push(prefix.join("root"));
    }

    bases
        .into_iter()
        .flat_map(|base| {
            ["amd64", "i386"].map(|arch| {
                base.join(format!(
                    "ubuntu12_32/steam-runtime/{arch}/usr/bin/steam-runtime-steam-remote"
                ))
            })
        })
        .find(|path| path.is_file())
        .map(|path| vec![path.to_string_lossy().to_string(), "-shutdown".to_string()])
}

pub trait ProcessControl: Send + Sync {
    fn begin_operation(&self);
    fn is_running(&self, installation: &SteamInstallation) -> bool;
    fn terminate(&self, installation: &SteamInstallation, watch: &dyn StopWatch) -> Result<()>;
    fn launch(&self, installation: &SteamInstallation) -> Result<()>;
}

#[derive(Debug, Default)]
pub struct SystemProcesses;

impl ProcessControl for SystemProcesses {
    fn begin_operation(&self) {
        *current_operation() += 1;
    }

    fn is_running(&self, installation: &SteamInstallation) -> bool {
        let mut monitor = ProcessMonitor::new();
        monitor.refresh();
        monitor.is_steam_running_for(installation)
    }

    fn terminate(&self, installation: &SteamInstallation, watch: &dyn StopWatch) -> Result<()> {
        terminate_steam(installation, watch)
    }

    fn launch(&self, installation: &SteamInstallation) -> Result<()> {
        launch_steam_verified(installation)
    }
}
