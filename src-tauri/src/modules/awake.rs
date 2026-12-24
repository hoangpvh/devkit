use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::clock::now_ms;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::tray::{self, TitleSlot};

const CAFFEINATE: &str = "/usr/bin/caffeinate";
const CHANGED_EVENT: &str = "awake://changed";
const EXIT_POLL: Duration = Duration::from_secs(2);
const TRAY_MARK: &str = "☕";

struct Session {
    child: Child,
    keep_display_on: bool,
    ends_at_ms: Option<u64>,
}

#[derive(Default)]
pub struct AwakeState {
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

fn caffeinate_args(minutes: Option<u64>, keep_display_on: bool) -> Vec<String> {
    let mut args = vec!["-i".to_owned()];
    if keep_display_on {
        args.push("-d".into());
    }
    if let Some(minutes) = minutes {
        args.extend(["-t".into(), (minutes * 60).to_string()]);
    }
    // Ties caffeinate to DevKit so a quit or crash never leaves the Mac awake.
    args.extend(["-w".into(), std::process::id().to_string()]);
    args
}

fn changed(app: &AppHandle) {
    let state = app.state::<AwakeState>();
    let active = state.session.lock().unwrap().is_some();
    tray::set_title_part(app, TitleSlot::KeepAwake, active.then(|| TRAY_MARK.to_owned()));
    let _ = app.emit(CHANGED_EVENT, status(&state));
}

fn stop_session(state: &AwakeState) {
    if let Some(mut session) = state.session.lock().unwrap().take() {
        let _ = session.child.kill();
        let _ = session.child.wait();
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

fn watch_until_exit(app: AppHandle, pid: u32) {
    thread::spawn(move || {
        loop {
            thread::sleep(EXIT_POLL);
            let state = app.state::<AwakeState>();
            let mut session = state.session.lock().unwrap();
            let Some(current) = session.as_mut().filter(|current| current.child.id() == pid) else {
                return;
            };
            if matches!(current.child.try_wait(), Ok(Some(_)) | Err(_)) {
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
    let child = Command::new(CAFFEINATE)
        .args(caffeinate_args(minutes, keep_display_on))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| AppError::with_detail(ErrorCode::KeepAwakeFailed, error))?;
    let pid = child.id();
    *state.session.lock().unwrap() =
        Some(Session { child, keep_display_on, ends_at_ms: minutes.map(|minutes| now_ms() + minutes * 60_000) });
    watch_until_exit(app.clone(), pid);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_caffeinate_arguments() {
        let pid = std::process::id().to_string();
        assert_eq!(caffeinate_args(None, false), vec!["-i", "-w", &pid]);
        assert_eq!(caffeinate_args(Some(30), true), vec!["-i", "-d", "-t", "1800", "-w", &pid]);
    }
}
