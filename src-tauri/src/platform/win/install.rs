use std::path::Path;
use std::process::Command;

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use crate::error::{AppError, AppResult, ErrorCode};

const UNINSTALLER: &str = "uninstall.exe";
const WITHOUT_QUESTIONS: &str = "/P";
// Read by windows/hooks.nsh, which then also deletes the settings and the clipboard history.
const ERASE_DATA: &str = "/ERASEDATA";

/// The installer decides where DevKit lives, so there is no copy that cannot be updated.
pub fn runs_from_temporary_location(_executable: &Path) -> bool {
    false
}

pub fn uninstall(app: AppHandle) -> AppResult<()> {
    let failed = |detail: String| AppError::with_detail(ErrorCode::UninstallFailed, detail);
    let executable = std::env::current_exe().map_err(|error| failed(error.to_string()))?;
    let uninstaller = executable.with_file_name(UNINSTALLER);
    if !uninstaller.is_file() {
        return Err(failed(format!("{} is missing", uninstaller.display())));
    }
    let login_item = app.autolaunch();
    if login_item.is_enabled().unwrap_or(false) {
        login_item.disable().map_err(|error| failed(error.to_string()))?;
    }
    Command::new(uninstaller)
        .args([WITHOUT_QUESTIONS, ERASE_DATA])
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    app.exit(0);
    Ok(())
}
