use steam_core::error_code::ErrorCode;
use steam_kit::desktop::clipboard;
use steam_kit::logging;
use tauri::AppHandle;

#[tauri::command]
pub async fn clipboard_write_text(app: AppHandle, text: String) -> Result<(), ErrorCode> {
    const ACTION: &str = "clipboard_write_text";

    logging::run_async(ACTION, async {
        Ok(clipboard::write(app, text, ACTION).await?)
    })
    .await
}
