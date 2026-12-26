fn main() {
    tauri_build::build();
    steam_kit::build_data_folder::export_name();
    steam_kit::build_catalog::write(&["tray_", "backup_", "startup_", "exit_", "error_"]);
}
