use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::bubble;
use crate::platform::permissions::{accessibility_granted, open_accessibility_settings, request_accessibility};

const GRANTED_EVENT: &str = "permissions://accessibility-granted";
const GRANT_POLL: Duration = Duration::from_secs(2);

pub fn start(app: &AppHandle) {
    if accessibility_granted() {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        while !accessibility_granted() {
            thread::sleep(GRANT_POLL);
        }
        // macOS leaves key events out of a monitor that was installed before the grant.
        bubble::restart(&app);
        let _ = app.emit(GRANTED_EVENT, ());
    });
}

#[tauri::command]
pub fn accessibility_status() -> bool {
    accessibility_granted()
}

#[tauri::command]
pub fn accessibility_request() -> bool {
    request_accessibility()
}

#[tauri::command]
pub fn accessibility_open_settings() {
    open_accessibility_settings();
}
