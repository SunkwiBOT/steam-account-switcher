use steam_core::error_code::ErrorCode;
use steam_kit::desktop::links;
use steam_kit::desktop::release_notes::ReleaseNotes;
use steam_kit::logging;

// ! Never an address given by the page.
#[tauri::command(async)]
pub fn open_repository(window: tauri::WebviewWindow) -> Result<(), ErrorCode> {
    logging::run("open_repository", || {
        Ok(links::open(&window, env!("CARGO_PKG_REPOSITORY"))?)
    })
}

#[tauri::command(async)]
pub fn open_web_link(
    window: tauri::WebviewWindow,
    release_notes: tauri::State<'_, ReleaseNotes>,
    url: String,
) -> Result<(), ErrorCode> {
    logging::run("open_web_link", || {
        Ok(links::open_release_link(&window, &release_notes, &url)?)
    })
}
