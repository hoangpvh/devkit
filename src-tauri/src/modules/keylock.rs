use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::clock::now_ms;
use crate::error::{AppResult, ErrorCode};
use crate::platform::keylock::{KeyboardBlock, block, release};
use crate::platform::permissions::accessibility_granted;
use crate::platform::window;

pub const KEYLOCK_WINDOW: &str = "keylock";
const CHANGED_EVENT: &str = "keylock://changed";
const MIN_LOCK_SECS: u64 = 10;
const MAX_LOCK_SECS: u64 = 10 * 60;

#[derive(Default)]
pub struct KeylockState {
    block: Mutex<Option<KeyboardBlock>>,
    unlocks_at_ms: Mutex<Option<u64>>,
    generation: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KeylockStatus {
    locked: bool,
    unlocks_at_ms: Option<u64>,
}

fn status(state: &KeylockState) -> KeylockStatus {
    let unlocks_at_ms = *state.unlocks_at_ms.lock().unwrap();
    KeylockStatus { locked: unlocks_at_ms.is_some(), unlocks_at_ms }
}

fn announce(app: &AppHandle) {
    let _ = app.emit(CHANGED_EVENT, status(&app.state::<KeylockState>()));
}

fn unlock(app: &AppHandle) {
    let state = app.state::<KeylockState>();
    state.generation.fetch_add(1, Ordering::SeqCst);
    *state.unlocks_at_ms.lock().unwrap() = None;
    if let Some(blocked) = state.block.lock().unwrap().take() {
        release(app, blocked);
    }
    if let Some(overlay) = app.get_webview_window(KEYLOCK_WINDOW) {
        let _ = overlay.hide();
    }
    announce(app);
}

#[tauri::command]
pub async fn keylock_lock(app: AppHandle, seconds: u64) -> AppResult<KeylockStatus> {
    if !accessibility_granted() {
        return Err(ErrorCode::AccessibilityRequired.into());
    }
    let state = app.state::<KeylockState>();
    if state.block.lock().unwrap().is_none() {
        let blocked = block(&app).ok_or(ErrorCode::KeyboardTapRefused)?;
        *state.block.lock().unwrap() = Some(blocked);
    }

    let duration = Duration::from_secs(seconds.clamp(MIN_LOCK_SECS, MAX_LOCK_SECS));
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    *state.unlocks_at_ms.lock().unwrap() = Some(now_ms() + duration.as_millis() as u64);

    if let Some(overlay) = app.get_webview_window(KEYLOCK_WINDOW) {
        let _ = overlay.center();
        window::present(&app, &overlay);
    }
    announce(&app);

    let timer_app = app.clone();
    thread::spawn(move || {
        thread::sleep(duration);
        if timer_app.state::<KeylockState>().generation.load(Ordering::SeqCst) == generation {
            unlock(&timer_app);
        }
    });
    Ok(status(&state))
}

#[tauri::command]
pub fn keylock_unlock(app: AppHandle) {
    unlock(&app);
}

#[tauri::command]
pub fn keylock_status(state: State<KeylockState>) -> KeylockStatus {
    status(&state)
}
