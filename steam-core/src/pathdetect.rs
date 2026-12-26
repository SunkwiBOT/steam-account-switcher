// ! Linux users can have several clients at once: distribution package, Flatpak and Snap.

use std::path::{Path, PathBuf};

use crate::error_code::ErrorCode;
#[cfg(not(windows))]
use crate::model::home_dir;
use crate::model::{resolve, InstallKind, SteamInstallation};

pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        for candidate in executable_names(name) {
            let full = directory.join(candidate);
            if full.is_file() {
                return Some(full);
            }
        }
    }
    None
}

#[cfg(windows)]
fn executable_names(name: &str) -> Vec<String> {
    if name.to_ascii_lowercase().ends_with(".exe") {
        return vec![name.to_string()];
    }
    vec![format!("{name}.exe"), name.to_string()]
}

#[cfg(not(windows))]
fn executable_names(name: &str) -> Vec<String> {
    vec![name.to_string()]
}

#[cfg(windows)]
pub fn detect_all() -> Vec<SteamInstallation> {
    rank_candidates(windows_candidates())
}

#[cfg(target_os = "macos")]
pub fn detect_all() -> Vec<SteamInstallation> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    rank_candidates(macos_candidates(&home))
}

#[cfg(target_os = "linux")]
pub fn detect_all() -> Vec<SteamInstallation> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    rank_candidates(linux_candidates(&home))
}

fn rank_candidates(candidates: Vec<SteamInstallation>) -> Vec<SteamInstallation> {
    let mut unique: Vec<SteamInstallation> = Vec::new();
    for installation in candidates {
        if !looks_installed(&installation) {
            continue;
        }
        let duplicate = unique.iter().any(|existing| {
            existing.kind == installation.kind
                && resolve(&existing.root) == resolve(&installation.root)
                && resolve(&existing.registry_path) == resolve(&installation.registry_path)
        });
        if !duplicate {
            unique.push(installation);
        }
    }

    unique.sort_by_key(|installation| std::cmp::Reverse(installation_score(installation)));
    unique
}

#[cfg(target_os = "linux")]
const CUSTOM_SUBPATHS: [&str; 7] = [
    "",
    ".steam/steam",
    ".steam/root",
    ".local/share/Steam",
    ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    "steam",
    "Steam",
];

#[cfg(target_os = "macos")]
const CUSTOM_SUBPATHS: [&str; 3] = ["", "Library/Application Support/Steam", "Steam"];

#[cfg(windows)]
const CUSTOM_SUBPATHS: [&str; 2] = ["", "Steam"];

pub fn from_custom_path(path: &Path) -> Result<SteamInstallation, ErrorCode> {
    #[cfg(windows)]
    {
        custom_installation(path)
    }
    #[cfg(not(windows))]
    {
        custom_installation(path, home_dir().as_deref())
    }
}

fn custom_installation(
    path: &Path,
    #[cfg(not(windows))] home: Option<&Path>,
) -> Result<SteamInstallation, ErrorCode> {
    let base = resolve(path);
    if !base.is_dir() {
        return Err(ErrorCode::FolderNotFound);
    }

    let candidates = CUSTOM_SUBPATHS.map(|relative| {
        if relative.is_empty() {
            base.clone()
        } else {
            base.join(relative)
        }
    });
    // ! `~/.steam` holds the registry and, one level below, the folder with the accounts.
    let root = candidates
        .iter()
        .find(|candidate| candidate.join("config/loginusers.vdf").is_file())
        .or_else(|| {
            candidates
                .iter()
                .find(|candidate| looks_like_steam_root(candidate))
        })
        .ok_or(ErrorCode::NotSteamFolder)?;

    #[cfg(windows)]
    {
        let launch = root.join("steam.exe");
        let command = if launch.is_file() {
            vec![launch.to_string_lossy().to_string()]
        } else {
            vec!["steam.exe".to_string()]
        };
        Ok(build_installation_windows(root, command))
    }

    #[cfg(not(windows))]
    {
        let kind = custom_kind(root);
        let commands = match kind {
            InstallKind::Flatpak => {
                command_candidates(&[&["flatpak", "run", "com.valvesoftware.Steam"]])
            }
            InstallKind::Snap => command_candidates(&[&["snap", "run", "steam"], &["steam"]]),
            _ => native_custom_commands(root),
        };
        let prefix = custom_prefix(kind, root, home);
        let mut registry = vec![base.join("registry.vdf"), root.join("registry.vdf")];
        registry.extend(prefix.iter().map(|prefix| prefix.join("registry.vdf")));
        Ok(build_installation(kind, root, &registry, &commands, prefix))
    }
}

// ! `steamapps` alone proves nothing: every library folder on another disk has one.
fn looks_like_steam_root(path: &Path) -> bool {
    path.join("registry.vdf").is_file()
        || path.join("userdata").is_dir()
        || path.join("steam.exe").is_file()
        || path.join("steam.sh").is_file()
}

#[cfg(target_os = "linux")]
fn custom_kind(root: &Path) -> InstallKind {
    let text = root.to_string_lossy().to_ascii_lowercase();
    if text.contains(".var/app/com.valvesoftware.steam") {
        InstallKind::Flatpak
    } else if text.contains("/snap/") || text.contains("snap/steam") {
        InstallKind::Snap
    } else {
        InstallKind::Native
    }
}

// ! Wherever its data folder is, a Linux client keeps its registry and its pid in `.steam` under the home folder it sees, which a Flatpak or Snap one has to itself.
#[cfg(target_os = "linux")]
fn custom_prefix(kind: InstallKind, root: &Path, home: Option<&Path>) -> Option<PathBuf> {
    let client_home = match kind {
        InstallKind::Flatpak => root.ancestors().find(|folder| {
            folder
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("com.valvesoftware.Steam"))
        }),
        InstallKind::Snap => root.ancestors().find(|folder| {
            folder
                .parent()
                .is_some_and(|parent| parent.ends_with("snap/steam"))
        }),
        _ => home,
    };

    client_home.map(|folder| folder.join(".steam"))
}

#[cfg(target_os = "macos")]
fn custom_prefix(_kind: InstallKind, _root: &Path, _home: Option<&Path>) -> Option<PathBuf> {
    None
}

#[cfg(target_os = "macos")]
fn custom_kind(_root: &Path) -> InstallKind {
    InstallKind::Native
}

#[cfg(target_os = "linux")]
fn linux_candidates(home: &Path) -> Vec<SteamInstallation> {
    let mut candidates = Vec::new();

    let mut native_roots = vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".steam/debian-installation"),
    ];
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        let steam = PathBuf::from(xdg).join("Steam");
        if !native_roots.contains(&steam) {
            native_roots.insert(0, steam);
        }
    }
    let native_registry = [home.join(".steam/registry.vdf")];
    let native_commands = command_candidates(&[&["steam"], &["steam-native"]]);
    for root in native_roots {
        candidates.push(build_installation(
            InstallKind::Native,
            &root,
            &native_registry,
            &native_commands,
            Some(home.join(".steam")),
        ));
    }

    let flatpak_home = home.join(".var/app/com.valvesoftware.Steam");
    let flatpak_roots = [
        flatpak_home.join(".local/share/Steam"),
        flatpak_home.join(".steam/steam"),
        flatpak_home.join("steam"),
    ];
    let flatpak_registry = [flatpak_home.join(".steam/registry.vdf")];
    let flatpak_commands = command_candidates(&[&["flatpak", "run", "com.valvesoftware.Steam"]]);
    for root in flatpak_roots {
        candidates.push(build_installation(
            InstallKind::Flatpak,
            &root,
            &flatpak_registry,
            &flatpak_commands,
            Some(flatpak_home.join(".steam")),
        ));
    }

    let snap_home = home.join("snap/steam");
    let snap_roots = [
        snap_home.join("common/.local/share/Steam"),
        snap_home.join("current/.local/share/Steam"),
        snap_home.join("common/.steam/steam"),
    ];
    let snap_registry = [
        snap_home.join("common/.steam/registry.vdf"),
        snap_home.join("current/.steam/registry.vdf"),
    ];
    let snap_commands = command_candidates(&[&["snap", "run", "steam"], &["steam"]]);
    for root in snap_roots {
        let prefix = root.parent().map(Path::to_path_buf);
        candidates.push(build_installation(
            InstallKind::Snap,
            &root,
            &snap_registry,
            &snap_commands,
            prefix,
        ));
    }

    candidates
}

// ! The bundle at `/Applications/Steam.app` is a stub that hands off to the real
// client under the data root, so this path stays the same whichever folder is read.
#[cfg(target_os = "macos")]
const MACOS_STEAM_EXECUTABLE: &str = "/Applications/Steam.app/Contents/MacOS/steam_osx";

#[cfg(target_os = "macos")]
fn macos_candidates(home: &Path) -> Vec<SteamInstallation> {
    let root = home.join("Library/Application Support/Steam");
    let commands = command_candidates(&[&[MACOS_STEAM_EXECUTABLE]]);
    vec![build_installation(
        InstallKind::Native,
        &root,
        &[],
        &commands,
        None,
    )]
}

#[cfg(windows)]
fn windows_candidates() -> Vec<SteamInstallation> {
    let mut roots: Vec<PathBuf> = Vec::new();

    if let Some(path) = crate::windows_registry::steam_path() {
        roots.push(path);
    }
    if let Some(path) = crate::windows_registry::steam_install_path() {
        roots.push(path);
    }
    for variable in ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"] {
        if let Some(base) = std::env::var_os(variable) {
            roots.push(PathBuf::from(base).join("Steam"));
        }
    }

    let mut candidates = Vec::new();
    for root in roots {
        let launch = root.join("steam.exe");
        let command = if launch.is_file() {
            vec![launch.to_string_lossy().to_string()]
        } else if let Some(steam) = which("steam") {
            vec![steam.to_string_lossy().to_string()]
        } else {
            vec!["steam.exe".to_string()]
        };

        candidates.push(build_installation_windows(&root, command));
    }

    candidates
}

#[cfg(not(windows))]
fn command_candidates(commands: &[&[&str]]) -> Vec<Vec<String>> {
    commands
        .iter()
        .map(|command| command.iter().map(|part| (*part).to_string()).collect())
        .collect()
}

// ! A custom root's own `steam.sh` comes before the
// `steam` of `PATH`, which may start another installation.
#[cfg(target_os = "linux")]
fn native_custom_commands(root: &Path) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let launcher = root.join("steam.sh");
    if launcher.is_file() {
        commands.push(vec![launcher.to_string_lossy().to_string()]);
    }
    commands.extend(command_candidates(&[&["steam"], &["steam-native"]]));
    commands
}

#[cfg(target_os = "macos")]
fn native_custom_commands(_root: &Path) -> Vec<Vec<String>> {
    command_candidates(&[&[MACOS_STEAM_EXECUTABLE]])
}

#[cfg(not(windows))]
fn build_installation(
    kind: InstallKind,
    root: &Path,
    registry_candidates: &[PathBuf],
    commands: &[Vec<String>],
    prefix: Option<PathBuf>,
) -> SteamInstallation {
    let root = resolve(root);
    let config_dir = root.join("config");

    let mut registry_options: Vec<PathBuf> = registry_candidates.to_vec();
    registry_options.push(root.join("registry.vdf"));
    if let Some(parent) = root.parent() {
        registry_options.push(parent.join("registry.vdf"));
    }
    let registry_path = registry_options
        .iter()
        .find(|candidate| candidate.is_file())
        .cloned()
        .unwrap_or_else(|| registry_options[0].clone());

    SteamInstallation {
        kind,
        config_dir: config_dir.clone(),
        loginusers_path: config_dir.join("loginusers.vdf"),
        registry_path: resolve(&registry_path),
        userdata_dir: root.join("userdata"),
        launch_command: choose_launch_command(commands),
        prefix: prefix.map(|path| resolve(&path)),
        root,
    }
}

#[cfg(windows)]
fn build_installation_windows(root: &Path, launch_command: Vec<String>) -> SteamInstallation {
    let root = resolve(root);
    let config_dir = root.join("config");

    SteamInstallation {
        kind: InstallKind::Windows,
        config_dir: config_dir.clone(),
        loginusers_path: config_dir.join("loginusers.vdf"),
        // ! The Windows client keeps auto-login in the real
        // registry: this path only exists for diagnostics.
        registry_path: root.join("registry.vdf"),
        userdata_dir: root.join("userdata"),
        launch_command,
        prefix: None,
        root,
    }
}

#[cfg(not(windows))]
fn choose_launch_command(commands: &[Vec<String>]) -> Vec<String> {
    commands
        .iter()
        .find(|command| {
            command
                .first()
                .map(|binary| which(binary).is_some() || Path::new(binary).is_file())
                .unwrap_or(false)
        })
        .or_else(|| commands.first())
        .cloned()
        .unwrap_or_default()
}

// ! The registry file is shared by every native candidate: without
// the check of its own folder, missing roots would be listed.
fn looks_installed(installation: &SteamInstallation) -> bool {
    installation.root.is_dir()
        && (installation.config_dir.is_dir()
            || installation.loginusers_path.is_file()
            || installation.registry_path.is_file())
}

fn installation_score(installation: &SteamInstallation) -> (u8, u8, u8) {
    (
        installation.loginusers_path.is_file() as u8,
        installation.registry_path.is_file() as u8,
        installation.config_dir.is_dir() as u8,
    )
}
