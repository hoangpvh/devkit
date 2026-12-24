use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use super::apps::{self, AppInfo};
use super::pasteboard::{self, Content};
use super::{paste, storage};
use crate::floating;

const STORE_FILE: &str = "clipboard.json";
const SETTINGS_FILE: &str = "clipboard-settings.json";
const IMAGES_DIR: &str = "images";
const CHANGED_EVENT: &str = "clipboard://changed";
const POLL_INTERVAL: Duration = Duration::from_millis(500);
const MAX_UNPINNED_ITEMS: usize = 200;
const MAX_ITEM_CHARS: usize = 50_000;
const MAX_PREVIEW_CHARS: usize = 3_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClipImage {
    path: String,
    width: u32,
    height: u32,
    hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    id: u64,
    #[serde(default)]
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rtf: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    html: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    image: Option<ClipImage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source_app: Option<String>,
    copied_at: i64,
    pinned: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Captured {
    text: String,
    rtf: Option<String>,
    html: Option<String>,
    image: Option<ClipImage>,
    source_app: Option<String>,
}

impl ClipItem {
    fn has_same_content(&self, captured: &Captured) -> bool {
        match (&self.image, &captured.image) {
            (Some(mine), Some(theirs)) => mine.hash == theirs.hash,
            (None, None) => self.text == captured.text,
            _ => false,
        }
    }

    fn to_content(&self) -> Option<Content> {
        match &self.image {
            Some(image) => {
                let png = fs::read(&image.path).ok()?;
                Some(Content::Image { png, width: image.width, height: image.height })
            }
            None => Some(Content::Text {
                plain: self.text.clone(),
                rtf: self.rtf.clone(),
                html: self.html.clone(),
            }),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct History {
    items: Vec<ClipItem>,
    next_id: u64,
}

impl History {
    pub fn record(&mut self, captured: Captured, now: i64) -> bool {
        let is_text = captured.image.is_none();
        if is_text && (captured.text.trim().is_empty() || captured.text.chars().count() > MAX_ITEM_CHARS) {
            return false;
        }
        let previous = self
            .items
            .iter()
            .position(|item| item.has_same_content(&captured))
            .map(|index| self.items.remove(index));
        self.next_id += 1;
        let item = ClipItem {
            id: self.next_id,
            rtf: captured.rtf.or_else(|| previous.as_ref().and_then(|item| item.rtf.clone())),
            html: captured.html.or_else(|| previous.as_ref().and_then(|item| item.html.clone())),
            source_app: previous
                .as_ref()
                .and_then(|item| item.source_app.clone())
                .or(captured.source_app),
            pinned: previous.as_ref().is_some_and(|item| item.pinned),
            text: captured.text,
            image: captured.image,
            copied_at: now,
        };
        self.items.insert(0, item);
        self.drop_oldest_unpinned();
        true
    }

    fn drop_oldest_unpinned(&mut self) {
        let mut unpinned_seen = 0;
        self.items.retain(|item| {
            if item.pinned {
                return true;
            }
            unpinned_seen += 1;
            unpinned_seen <= MAX_UNPINNED_ITEMS
        });
    }

    fn find(&self, id: u64) -> Option<&ClipItem> {
        self.items.iter().find(|item| item.id == id)
    }

    fn toggle_pin(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.pinned = !item.pinned;
        }
    }

    fn remove(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    fn clear_unpinned(&mut self) {
        self.items.retain(|item| item.pinned);
    }

    fn referenced_images(&self) -> Vec<&str> {
        self.items
            .iter()
            .filter_map(|item| item.image.as_ref().map(|image| image.path.as_str()))
            .collect()
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardSettings {
    ignored_apps: Vec<AppInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipSummary {
    id: u64,
    text: String,
    image: Option<ClipImage>,
    has_formatting: bool,
    source_app: Option<String>,
    copied_at: i64,
    pinned: bool,
}

impl From<&ClipItem> for ClipSummary {
    fn from(item: &ClipItem) -> Self {
        Self {
            id: item.id,
            text: item.text.chars().take(MAX_PREVIEW_CHARS).collect(),
            image: item.image.clone(),
            has_formatting: item.rtf.is_some() || item.html.is_some(),
            source_app: item.source_app.clone(),
            copied_at: item.copied_at,
            pinned: item.pinned,
        }
    }
}

pub struct ClipboardState {
    history: Mutex<History>,
    settings: Mutex<ClipboardSettings>,
    recording: AtomicBool,
    suppressed_until: Mutex<Option<Instant>>,
    images_dir: Option<PathBuf>,
}

pub fn suppress_recording(app: &AppHandle, duration: Duration) {
    let state = app.state::<ClipboardState>();
    *state.suppressed_until.lock().unwrap() = Some(Instant::now() + duration);
}

fn is_suppressed(state: &ClipboardState) -> bool {
    state
        .suppressed_until
        .lock()
        .unwrap()
        .is_some_and(|until| Instant::now() < until)
}

pub fn start(app: &AppHandle) {
    app.manage(ClipboardState {
        history: Mutex::new(storage::load(app, STORE_FILE)),
        settings: Mutex::new(storage::load(app, SETTINGS_FILE)),
        recording: AtomicBool::new(true),
        suppressed_until: Mutex::new(None),
        images_dir: storage::data_dir(app, IMAGES_DIR),
    });
    let app = app.clone();
    thread::spawn(move || watch_pasteboard(app));
}

fn watch_pasteboard(app: AppHandle) {
    let mut last_change = pasteboard::change_count();
    loop {
        thread::sleep(POLL_INTERVAL);
        let change = pasteboard::change_count();
        if change == last_change {
            continue;
        }
        last_change = change;
        let state = app.state::<ClipboardState>();
        if !state.recording.load(Ordering::Relaxed) || is_suppressed(&state) {
            continue;
        }
        let source = apps::frontmost();
        if source.as_ref().is_some_and(|source| is_ignored(&state, source)) {
            continue;
        }
        let Some(captured) = pasteboard::read().and_then(|content| capture(&state, content, source)) else {
            continue;
        };
        let recorded = state.history.lock().unwrap().record(captured, now_millis());
        if recorded {
            persist_and_notify(&app, &state);
        }
    }
}

fn is_ignored(state: &ClipboardState, source: &AppInfo) -> bool {
    state
        .settings
        .lock()
        .unwrap()
        .ignored_apps
        .iter()
        .any(|ignored| ignored.bundle_id == source.bundle_id)
}

fn capture(state: &ClipboardState, content: Content, source: Option<AppInfo>) -> Option<Captured> {
    let source_app = source.map(|source| source.name);
    match content {
        Content::Text { plain, rtf, html } => Some(Captured { text: plain, rtf, html, image: None, source_app }),
        Content::Image { png, width, height } => {
            let image = save_image(state.images_dir.as_deref()?, &png, width, height)?;
            Some(Captured { image: Some(image), source_app, ..Captured::default() })
        }
    }
}

fn save_image(dir: &Path, png: &[u8], width: u32, height: u32) -> Option<ClipImage> {
    let mut hasher = DefaultHasher::new();
    png.hash(&mut hasher);
    let hash = format!("{:016x}", hasher.finish());
    let path = dir.join(format!("{hash}.png"));
    if !path.exists() {
        fs::write(&path, png).ok()?;
    }
    Some(ClipImage { path: path.display().to_string(), width, height, hash })
}

fn remove_orphan_images(state: &ClipboardState) {
    let Some(dir) = &state.images_dir else {
        return;
    };
    let history = state.history.lock().unwrap();
    let referenced = history.referenced_images();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !referenced.contains(&path.display().to_string().as_str()) {
            let _ = fs::remove_file(path);
        }
    }
}

fn persist_and_notify(app: &AppHandle, state: &ClipboardState) {
    storage::save(app, STORE_FILE, &*state.history.lock().unwrap());
    remove_orphan_images(state);
    let _ = app.emit(CHANGED_EVENT, ());
}

fn now_millis() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn write_item(state: &ClipboardState, id: u64, plain_only: bool) -> Result<(), String> {
    let content = state
        .history
        .lock()
        .unwrap()
        .find(id)
        .and_then(ClipItem::to_content)
        .ok_or("Mục này không còn nữa")?;
    if pasteboard::write(&content, plain_only) {
        Ok(())
    } else {
        Err("Không ghi được vào clipboard".into())
    }
}

#[tauri::command]
pub fn clipboard_history(state: State<ClipboardState>) -> Vec<ClipSummary> {
    state.history.lock().unwrap().items.iter().map(ClipSummary::from).collect()
}

#[tauri::command]
pub fn clipboard_copy(id: u64, state: State<ClipboardState>) -> Result<(), String> {
    write_item(&state, id, false)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PasteOutcome {
    pasted: bool,
}

#[tauri::command]
pub fn clipboard_paste(
    id: u64,
    plain_text: bool,
    app: AppHandle,
    state: State<ClipboardState>,
) -> Result<PasteOutcome, String> {
    write_item(&state, id, plain_text)?;
    for label in ["main", floating::PICKER_WINDOW] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.hide();
        }
    }
    floating::hand_focus_back(&app);
    let pasted = paste::can_paste();
    if pasted {
        paste::paste_into_frontmost_app_soon();
    }
    Ok(PasteOutcome { pasted })
}

#[tauri::command]
pub fn clipboard_can_paste() -> bool {
    paste::can_paste()
}

#[tauri::command]
pub fn clipboard_request_paste_permission() -> bool {
    paste::request_permission()
}

#[tauri::command]
pub fn clipboard_toggle_pin(id: u64, app: AppHandle, state: State<ClipboardState>) {
    state.history.lock().unwrap().toggle_pin(id);
    persist_and_notify(&app, &state);
}

#[tauri::command]
pub fn clipboard_delete(id: u64, app: AppHandle, state: State<ClipboardState>) {
    state.history.lock().unwrap().remove(id);
    persist_and_notify(&app, &state);
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle, state: State<ClipboardState>) {
    state.history.lock().unwrap().clear_unpinned();
    persist_and_notify(&app, &state);
}

#[tauri::command]
pub fn clipboard_set_recording(enabled: bool, state: State<ClipboardState>) {
    state.recording.store(enabled, Ordering::Relaxed);
}

#[tauri::command]
pub fn clipboard_settings(state: State<ClipboardState>) -> ClipboardSettings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn clipboard_running_apps() -> Vec<AppInfo> {
    apps::running_regular_apps()
        .into_iter()
        .filter(|app| app.bundle_id != "com.phamhoang.devkit")
        .collect()
}

#[tauri::command]
pub fn clipboard_set_ignored(
    bundle_id: String,
    name: String,
    ignored: bool,
    app: AppHandle,
    state: State<ClipboardState>,
) -> ClipboardSettings {
    let mut settings = state.settings.lock().unwrap();
    settings.ignored_apps.retain(|existing| existing.bundle_id != bundle_id);
    if ignored {
        settings.ignored_apps.push(AppInfo { name, bundle_id });
        settings.ignored_apps.sort();
    }
    storage::save(&app, SETTINGS_FILE, &*settings);
    settings.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Captured {
        Captured { text: value.into(), ..Captured::default() }
    }

    fn image(hash: &str) -> Captured {
        Captured {
            image: Some(ClipImage { path: format!("/tmp/{hash}.png"), width: 10, height: 10, hash: hash.into() }),
            ..Captured::default()
        }
    }

    #[test]
    fn moves_repeated_text_to_the_top_and_keeps_its_pin_and_source() {
        let mut history = History::default();
        history.record(Captured { source_app: Some("Safari".into()), ..text("a") }, 1);
        history.record(text("b"), 2);
        history.toggle_pin(1);
        history.record(Captured { source_app: Some("DevKit".into()), ..text("a") }, 3);

        let texts: Vec<_> = history.items.iter().map(|item| item.text.as_str()).collect();
        assert_eq!(texts, ["a", "b"]);
        assert!(history.items[0].pinned);
        assert_eq!(history.items[0].source_app.as_deref(), Some("Safari"));
        assert_eq!(history.items[0].copied_at, 3);
    }

    #[test]
    fn keeps_formatting_when_the_same_text_is_copied_again_without_it() {
        let mut history = History::default();
        history.record(Captured { html: Some("<b>a</b>".into()), ..text("a") }, 1);
        history.record(text("a"), 2);

        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].html.as_deref(), Some("<b>a</b>"));
    }

    #[test]
    fn deduplicates_images_by_hash_and_never_merges_them_with_text() {
        let mut history = History::default();
        history.record(image("abc"), 1);
        history.record(text(""), 2);
        history.record(image("abc"), 3);
        history.record(image("def"), 4);

        assert_eq!(history.items.len(), 2);
        assert_eq!(history.referenced_images(), ["/tmp/def.png", "/tmp/abc.png"]);
    }

    #[test]
    fn ignores_blank_text() {
        let mut history = History::default();
        assert!(!history.record(text("   \n"), 1));
        assert!(history.items.is_empty());
    }

    #[test]
    fn caps_unpinned_items_but_never_drops_pinned_ones() {
        let mut history = History::default();
        history.record(text("keep me"), 0);
        history.toggle_pin(1);
        for n in 0..MAX_UNPINNED_ITEMS + 10 {
            history.record(text(&format!("item {n}")), n as i64);
        }

        assert_eq!(history.items.len(), MAX_UNPINNED_ITEMS + 1);
        assert!(history.items.iter().any(|item| item.text == "keep me"));
    }

    #[test]
    fn clearing_keeps_pinned_items() {
        let mut history = History::default();
        history.record(text("a"), 1);
        history.record(text("b"), 2);
        history.toggle_pin(2);
        history.clear_unpinned();

        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].text, "b");
    }

    #[test]
    fn loads_history_saved_by_the_previous_version() {
        let old = r#"{"items":[{"id":1,"text":"hi","copiedAt":5,"pinned":true}],"nextId":1}"#;
        let history: History = serde_json::from_str(old).unwrap();
        assert_eq!(history.items[0].text, "hi");
        assert!(history.items[0].image.is_none());
    }
}
