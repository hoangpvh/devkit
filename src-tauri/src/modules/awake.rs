use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::clock::now_ms;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::platform::awake::Assertion;
use crate::tray::{self, TitleSlot};

const CHANGED_EVENT: &str = "awake://changed";
const END_POLL: Duration = Duration::from_secs(2);
const TRAY_MARK: &str = "☕";

struct Session {
    id: u64,
    assertion: Assertion,
    keep_display_on: bool,
    ends_at_ms: Option<u64>,
}

#[derive(Default)]
pub struct AwakeState {
    last_id: AtomicU64,
    session: Mutex<Option<Session>>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AwakeStatus {
    active: bool,
    keep_display_on: bool,
    ends_at_ms: Option<u64>,
}

fn status(state: &AwakeState) -> AwakeStatus {
    match state.session.lock().unwrap().as_ref() {
        Some(session) => {
            AwakeStatus { active: true, keep_display_on: session.keep_display_on, ends_at_ms: session.ends_at_ms }
        }
        None => AwakeStatus { active: false, keep_display_on: false, ends_at_ms: None },
    }
}

fn changed(app: &AppHandle) {
    let state = app.state::<AwakeState>();
    let active = state.session.lock().unwrap().is_some();
    tray::set_title_part(app, TitleSlot::KeepAwake, active.then(|| TRAY_MARK.to_owned()));
    let _ = app.emit(CHANGED_EVENT, status(&state));
}

fn stop_session(state: &AwakeState) {
    if let Some(session) = state.session.lock().unwrap().take() {
        session.assertion.end();
    }
}

/// A module that is off has no button left to end this with.
pub fn stop(app: &AppHandle) {
    let state = app.state::<AwakeState>();
    if state.session.lock().unwrap().is_some() {
        stop_session(&state);
        changed(app);
    }
}

fn watch_until_over(app: AppHandle, id: u64) {
    thread::spawn(move || {
        loop {
            thread::sleep(END_POLL);
            let state = app.state::<AwakeState>();
            let mut session = state.session.lock().unwrap();
            let Some(current) = session.as_mut().filter(|current| current.id == id) else {
                return;
            };
            if current.assertion.is_over() {
                *session = None;
                drop(session);
                changed(&app);
                return;
            }
        }
    });
}

#[tauri::command]
pub fn awake_start(
    app: AppHandle,
    state: State<AwakeState>,
    minutes: Option<u64>,
    keep_display_on: bool,
) -> AppResult<AwakeStatus> {
    stop_session(&state);
    let assertion = Assertion::start(minutes, keep_display_on)
        .map_err(|error| AppError::with_detail(ErrorCode::KeepAwakeFailed, error))?;
    let id = state.last_id.fetch_add(1, Ordering::Relaxed) + 1;
    let ends_at_ms = minutes.map(|minutes| now_ms() + minutes * 60_000);
    *state.session.lock().unwrap() = Some(Session { id, assertion, keep_display_on, ends_at_ms });
    watch_until_over(app.clone(), id);
    changed(&app);
    Ok(status(&state))
}

#[tauri::command]
pub fn awake_stop(app: AppHandle, state: State<AwakeState>) -> AwakeStatus {
    stop_session(&state);
    changed(&app);
    status(&state)
}

#[tauri::command]
pub fn awake_status(state: State<AwakeState>) -> AwakeStatus {
    status(&state)
}
