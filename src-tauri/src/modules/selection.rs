use std::thread;
use std::time::{Duration, Instant};

use tauri::AppHandle;

use super::clipboard;
use crate::platform::permissions::accessibility_granted;
use crate::platform::selection::selected_text;
use crate::platform::{SelectedText, keys, pasteboard};

const COPY_WAIT: Duration = Duration::from_millis(800);
const COPY_POLL: Duration = Duration::from_millis(15);
// Covers the synthetic copy plus the restore of the user's clipboard, so neither
// shows up in clipboard history.
const SUPPRESS_HISTORY_FOR: Duration = Duration::from_millis(1500);

pub enum Selection {
    Text(String),
    Nothing,
    NeedsPermission,
}

pub fn read_selected_text(app: &AppHandle) -> Selection {
    if !accessibility_granted() {
        return Selection::NeedsPermission;
    }
    let text = match selected_text() {
        SelectedText::Text(text) => Some(text),
        SelectedText::Empty | SelectedText::Unsupported => selected_text_via_copy(app),
    };
    text.filter(|text| !text.trim().is_empty()).map_or(Selection::Nothing, Selection::Text)
}

pub fn selected_text_via_copy(app: &AppHandle) -> Option<String> {
    clipboard::suppress_recording(app, SUPPRESS_HISTORY_FOR);
    let saved = pasteboard::snapshot()?;
    let before = pasteboard::change_count();
    keys::send_copy();

    let deadline = Instant::now() + COPY_WAIT;
    while pasteboard::change_count() == before && Instant::now() < deadline {
        thread::sleep(COPY_POLL);
    }
    if pasteboard::change_count() == before {
        return None;
    }
    let copied = pasteboard::read_text();
    clipboard::suppress_recording(app, SUPPRESS_HISTORY_FOR);
    pasteboard::restore(&saved);
    copied
}
