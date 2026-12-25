use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, Window, WindowEvent};

use crate::platform;
use crate::preferences;

const MAIN_WINDOW: &str = "main";

// Clicking the tray icon blurs the open popover before the click arrives,
// so without this grace period the click would re-open what blur just closed.
const REOPEN_GUARD: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct PopoverState {
    hidden_by_blur_at: Mutex<Option<Instant>>,
    tray_located: AtomicBool,
}

pub fn mark_tray_located(app: &AppHandle) {
    app.state::<PopoverState>().tray_located.store(true, Ordering::Relaxed);
}

pub fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    open(app);
}

pub fn toggle_from_tray(app: &AppHandle) {
    if !closed_just_now(app) {
        toggle(app);
    }
}

pub fn open(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    let tray_located = app.state::<PopoverState>().tray_located.load(Ordering::Relaxed);
    platform::window::present_popover(app, &window, tray_located);
}

fn closed_just_now(app: &AppHandle) -> bool {
    let state = app.state::<PopoverState>();
    let hidden_at = *state.hidden_by_blur_at.lock().unwrap();
    hidden_at.is_some_and(|at| at.elapsed() < REOPEN_GUARD)
}

fn hide_once_left(window: &Window) {
    let left = window.clone();
    platform::window::after_leaving(window, move || {
        if left.label() == MAIN_WINDOW {
            *left.state::<PopoverState>().hidden_by_blur_at.lock().unwrap() = Some(Instant::now());
        }
        let _ = left.hide();
    });
}

pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if crate::floating::FLOATING_WINDOWS.contains(&window.label()) {
        if let WindowEvent::Focused(false) = event {
            hide_once_left(window);
        }
        return;
    }
    if window.label() != MAIN_WINDOW {
        return;
    }
    match event {
        // Granting a permission means leaving for System Settings, so the welcome guide stays put.
        WindowEvent::Focused(false) if preferences::current(window.app_handle()).onboarded => {
            hide_once_left(window);
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = window.hide();
        }
        _ => {}
    }
}
