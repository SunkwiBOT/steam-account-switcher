use std::path::{Path, PathBuf};

use steam_account_switcher_lib::commands::dto;
use steam_kit::authenticator::{
    CodeInfo, ConfirmationItem, ConfirmationKind, GuardKind, GuardMethod, LinkConfirmKind,
    LinkStart, LinkStatus, LoginBegin, LoginResult, VaultStatusDto,
};
use steam_kit::desktop::updates::{UpdateInfoDto, UpdateProgressDto};
use steam_kit::locale::Language;
use steam_kit::logging::LogSnapshot;
use steam_kit::preferences::{SearchScope, UpdateInterval, VaultLockInterval};
use ts_rs::{Config, TS};

fn config(out_dir: &Path) -> Config {
    Config::new().with_out_dir(out_dir)
}

fn export<T: TS + 'static>(cfg: &Config) {
    T::export_all(cfg).expect("bindings written");
}

fn main() {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: export-bindings <output directory>"),
    );

    if dir.exists() {
        for entry in std::fs::read_dir(&dir).expect("readable output directory") {
            let path = entry.expect("directory entry").path();
            if path.extension().is_some_and(|extension| extension == "ts") {
                std::fs::remove_file(path).expect("stale binding removed");
            }
        }
    }

    let cfg = config(&dir);

    export::<Language>(&cfg);
    export::<UpdateInterval>(&cfg);
    export::<SearchScope>(&cfg);
    export::<VaultLockInterval>(&cfg);

    export::<dto::InstallationDto>(&cfg);
    export::<dto::InstallationSettingDto>(&cfg);
    export::<dto::SettingsDto>(&cfg);
    export::<dto::TrackingHistoryDto>(&cfg);
    export::<dto::TrackingInstallationDto>(&cfg);
    export::<dto::AccountDto>(&cfg);
    export::<VaultStatusDto>(&cfg);
    export::<dto::FolderDto>(&cfg);
    export::<dto::ActiveGameDto>(&cfg);
    export::<dto::SnapshotDto>(&cfg);
    export::<dto::CreatedFolderDto>(&cfg);
    export::<dto::SwitchResultDto>(&cfg);
    export::<steam_core::accounts::SwitchOutcomeKind>(&cfg);
    export::<dto::AccountPlaytimeCellDto>(&cfg);
    export::<dto::PlaytimeSnapshotDto>(&cfg);
    export::<dto::GameDto>(&cfg);
    export::<dto::MachineGameDto>(&cfg);
    export::<dto::AccountPlaytimeDto>(&cfg);
    export::<dto::SessionDto>(&cfg);
    export::<dto::DailyPointDto>(&cfg);
    export::<dto::StatisticsDto>(&cfg);
    export::<dto::ReportDto>(&cfg);
    export::<dto::RankTemplateDto>(&cfg);
    export::<dto::RankEntryDto>(&cfg);
    export::<dto::AppInfoDto>(&cfg);
    export::<UpdateInfoDto>(&cfg);
    export::<UpdateProgressDto>(&cfg);
    export::<dto::BackupImportDto>(&cfg);
    export::<steam_core::model::InstallKind>(&cfg);
    export::<steam_core::ranks::RankKind>(&cfg);
    export::<LogSnapshot>(&cfg);

    export::<steam_core::error_code::ErrorCode>(&cfg);
    export::<CodeInfo>(&cfg);
    export::<ConfirmationKind>(&cfg);
    export::<LinkStatus>(&cfg);
    export::<LinkConfirmKind>(&cfg);
    export::<ConfirmationItem>(&cfg);
    export::<GuardMethod>(&cfg);
    export::<GuardKind>(&cfg);
    export::<LoginBegin>(&cfg);
    export::<LoginResult>(&cfg);
    export::<LinkStart>(&cfg);
}
