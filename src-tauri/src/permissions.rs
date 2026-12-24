use std::ffi::c_void;
use std::process::Command;
use std::thread;
use std::time::Duration;

use objc2::rc::Retained;
use objc2_foundation::{NSDictionary, NSNumber, NSString};
use tauri::{AppHandle, Emitter};

use crate::bubble;

const GRANTED_EVENT: &str = "permissions://accessibility-granted";
const OPEN: &str = "/usr/bin/open";
const ACCESSIBILITY_PANE: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
const GRANT_POLL: Duration = Duration::from_secs(2);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

pub fn accessibility_granted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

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
        bubble::reinstall(&app);
        let _ = app.emit(GRANTED_EVENT, ());
    });
}

#[tauri::command]
pub fn accessibility_status() -> bool {
    accessibility_granted()
}

#[tauri::command]
pub fn accessibility_request() -> bool {
    let key = NSString::from_str("AXTrustedCheckOptionPrompt");
    let value = NSNumber::new_bool(true);
    let options: Retained<NSDictionary<NSString, NSNumber>> = NSDictionary::from_slices(&[&*key], &[&*value]);
    unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) }
}

#[tauri::command]
pub fn accessibility_open_settings() {
    let _ = Command::new(OPEN).arg(ACCESSIBILITY_PANE).status();
}
