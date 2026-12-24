use std::thread;
use std::time::{Duration, Instant};

use objc2_app_kit::NSRunningApplication;
use tauri::AppHandle;

const REFOCUS_TIMEOUT: Duration = Duration::from_millis(800);
const REFOCUS_POLL: Duration = Duration::from_millis(20);
// Electron apps need a moment after activation before their menu handles ⌘C.
const REFOCUS_SETTLE: Duration = Duration::from_millis(120);

pub fn hand_back(app: &AppHandle) {
    let _ = app.hide();
}

pub fn wait_until_handed_back() {
    let deadline = Instant::now() + REFOCUS_TIMEOUT;
    while NSRunningApplication::currentApplication().isActive() && Instant::now() < deadline {
        thread::sleep(REFOCUS_POLL);
    }
    thread::sleep(REFOCUS_SETTLE);
}
