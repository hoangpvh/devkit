use objc2_foundation::NSSize;
use tauri::{AppHandle, Emitter, Manager};

use crate::panel::{self, Anchor};

pub const PICKER_WINDOW: &str = "picker";
pub const TRANSLATOR_WINDOW: &str = "translator";
pub const FLOATING_WINDOWS: [&str; 2] = [PICKER_WINDOW, TRANSLATOR_WINDOW];
const PICKER_SHOWN_EVENT: &str = "picker://shown";
const PANEL_GAP: NSSize = NSSize::new(0.0, 6.0);

pub fn is_visible(app: &AppHandle, label: &str) -> bool {
    app.get_webview_window(label)
        .is_some_and(|window| window.is_visible().unwrap_or(false))
}

pub fn toggle_picker(app: &AppHandle) {
    if is_visible(app, PICKER_WINDOW) {
        dismiss(app, PICKER_WINDOW);
    } else {
        show_at(app, PICKER_WINDOW, Anchor::Mouse, PICKER_SHOWN_EVENT);
    }
}

pub fn show_at(app: &AppHandle, label: &str, anchor: Anchor, shown_event: &str) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    panel::present_near(app, &window, anchor, PANEL_GAP);
    let _ = window.emit(shown_event, ());
}

pub fn dismiss(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.hide();
    }
    hand_focus_back(app);
}

pub fn hand_focus_back(app: &AppHandle) {
    let _ = app.hide();
}

#[tauri::command]
pub fn floating_dismiss(label: String, app: AppHandle) {
    if FLOATING_WINDOWS.contains(&label.as_str()) {
        dismiss(&app, &label);
    }
}
