use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::platform::speech::Utterance;

const FINISHED_EVENT: &str = "speech://finished";
const FINISH_POLL: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct SpeechState {
    last_id: AtomicU64,
    current: Mutex<Option<(u64, Utterance)>>,
}

fn stop_current(state: &SpeechState) {
    if let Some((_, utterance)) = state.current.lock().unwrap().take() {
        utterance.stop();
    }
}

pub fn silence(app: &AppHandle) {
    stop_current(&app.state::<SpeechState>());
}

fn notify_when_finished(app: AppHandle, id: u64) {
    thread::spawn(move || {
        loop {
            thread::sleep(FINISH_POLL);
            let state = app.state::<SpeechState>();
            let mut current = state.current.lock().unwrap();
            let Some((_, utterance)) = current.as_mut().filter(|(current_id, _)| *current_id == id) else {
                return;
            };
            if utterance.is_over() {
                *current = None;
                drop(current);
                let _ = app.emit(FINISHED_EVENT, ());
                return;
            }
        }
    });
}

fn speak(app: AppHandle, text: &str, language: &str) -> AppResult<()> {
    let state = app.state::<SpeechState>();
    let id = state.last_id.fetch_add(1, Ordering::SeqCst) + 1;
    stop_current(&state);
    let utterance = Utterance::start(text, language)?;
    let mut current = state.current.lock().unwrap();
    if state.last_id.load(Ordering::SeqCst) != id {
        utterance.stop();
        return Ok(());
    }
    *current = Some((id, utterance));
    drop(current);
    notify_when_finished(app.clone(), id);
    Ok(())
}

#[tauri::command]
pub async fn speech_speak(app: AppHandle, text: String, language: String) -> AppResult<()> {
    tauri::async_runtime::spawn_blocking(move || speak(app, &text, &language))
        .await
        .map_err(|error| AppError::with_detail(ErrorCode::Internal, error))?
}

#[tauri::command]
pub fn speech_stop(app: AppHandle, state: State<SpeechState>) {
    state.last_id.fetch_add(1, Ordering::SeqCst);
    stop_current(&state);
    let _ = app.emit(FINISHED_EVENT, ());
}
