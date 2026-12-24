use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::preferences;

const AVAILABLE_EVENT: &str = "updates://available";
const PROGRESS_EVENT: &str = "updates://progress";
const FIRST_CHECK_AFTER: Duration = Duration::from_secs(20);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AvailableUpdate {
    version: String,
    notes: Option<String>,
}

impl From<&Update> for AvailableUpdate {
    fn from(update: &Update) -> Self {
        Self { version: update.version.clone(), notes: update.body.clone() }
    }
}

#[derive(Default)]
pub struct UpdatesState {
    found: Mutex<Option<Update>>,
}

pub fn start(app: &AppHandle) {
    if !is_configured(app) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_AFTER).await;
        loop {
            if preferences::current(&app).check_for_updates
                && let Ok(Some(update)) = find_update(&app).await
            {
                let _ = app.emit(AVAILABLE_EVENT, update);
            }
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

fn is_configured(app: &AppHandle) -> bool {
    app.config().plugins.0.get("updater").is_some_and(|updater| {
        let has_key = updater["pubkey"].as_str().is_some_and(|key| !key.is_empty());
        let has_endpoint = updater["endpoints"].as_array().is_some_and(|endpoints| !endpoints.is_empty());
        has_key && has_endpoint
    })
}

async fn find_update(app: &AppHandle) -> AppResult<Option<AvailableUpdate>> {
    let check_failed = |error| AppError::with_detail(ErrorCode::UpdateCheckFailed, error);
    let updater = app.updater_builder().timeout(REQUEST_TIMEOUT).build().map_err(check_failed)?;
    let update = updater.check().await.map_err(check_failed)?;
    let summary = update.as_ref().map(AvailableUpdate::from);
    *app.state::<UpdatesState>().found.lock().unwrap() = update;
    Ok(summary)
}

/// macOS runs apps opened straight from a disk image or the Downloads folder from a read-only copy.
fn runs_from_temporary_location(executable: &Path) -> bool {
    let path = executable.to_string_lossy();
    path.starts_with("/Volumes/") || path.contains("/AppTranslocation/")
}

#[tauri::command]
pub fn installed_temporarily() -> bool {
    std::env::current_exe().is_ok_and(|executable| runs_from_temporary_location(&executable))
}

#[tauri::command]
pub fn updates_supported(app: AppHandle) -> bool {
    is_configured(&app)
}

#[tauri::command]
pub fn updates_found(state: State<UpdatesState>) -> Option<AvailableUpdate> {
    state.found.lock().unwrap().as_ref().map(AvailableUpdate::from)
}

#[tauri::command]
pub async fn updates_check(app: AppHandle) -> AppResult<Option<AvailableUpdate>> {
    if !is_configured(&app) {
        return Err(ErrorCode::UpdatesNotConfigured.into());
    }
    find_update(&app).await
}

#[tauri::command]
pub async fn updates_install(app: AppHandle) -> AppResult<()> {
    let update = app.state::<UpdatesState>().found.lock().unwrap().clone();
    let Some(update) = update else {
        return Ok(());
    };
    let mut downloaded = 0;
    let progress_app = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let percent = total.filter(|total| *total > 0).map(|total| downloaded * 100 / total);
                let _ = progress_app.emit(PROGRESS_EVENT, percent);
            },
            || {},
        )
        .await
        .map_err(|error| AppError::with_detail(ErrorCode::UpdateInstallFailed, error))?;
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_copies_that_cannot_be_updated() {
        for path in [
            "/Volumes/DevKit/DevKit.app/Contents/MacOS/devkit",
            "/private/var/folders/x/T/AppTranslocation/ABC/d/DevKit.app/Contents/MacOS/devkit",
        ] {
            assert!(runs_from_temporary_location(Path::new(path)), "{path}");
        }
        assert!(!runs_from_temporary_location(Path::new("/Applications/DevKit.app/Contents/MacOS/devkit")));
    }
}
