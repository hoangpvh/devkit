use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use super::apps::{self, AppInfo};
use super::pasteboard::{self, Content};
use super::{paste, storage};
use crate::error::{AppResult, ErrorCode};
use crate::{floating, permissions, preferences};

const STORE_FILE: &str = "clipboard.json";
const SETTINGS_FILE: &str = "clipboard-settings.json";
const IMAGES_DIR: &str = "images";
const CHANGED_EVENT: &str = "clipboard://changed";
const SAVE_FAILED_EVENT: &str = "clipboard://save-failed";
const POLL_INTERVAL: Duration = Duration::from_millis(500);
const MAX_UNPINNED_ITEMS: usize = 200;
const MAX_ITEM_CHARS: usize = 50_000;
const MAX_PREVIEW_CHARS: usize = 3_000;
const MAX_IMAGE_BYTES: usize = 20_000_000;
const MAX_TOTAL_IMAGE_BYTES: u64 = 300_000_000;
const PASSWORD_MANAGERS: [(&str, &str); 6] = [
    ("1Password", "com.1password.1password"),
    ("Bitwarden", "com.bitwarden.desktop"),
    ("KeePassXC", "org.keepassxc.keepassxc"),
    ("Keychain Access", "com.apple.keychainaccess"),
    ("Passwords", "com.apple.Passwords"),
    ("Proton Pass", "me.proton.pass.electron"),
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClipImage {
    path: String,
    width: u32,
    height: u32,
    hash: String,
    #[serde(default)]
    bytes: u64,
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

    fn image_bytes(&self) -> u64 {
        self.image.as_ref().map_or(0, |image| image.bytes)
    }

    fn to_content(&self) -> Option<Content> {
        match &self.image {
            Some(image) => {
                let png = fs::read(&image.path).ok()?;
                Some(Content::Image { png, width: image.width, height: image.height })
            }
            None => Some(Content::Text { plain: self.text.clone(), rtf: self.rtf.clone(), html: self.html.clone() }),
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
        let previous =
            self.items.iter().position(|item| item.has_same_content(&captured)).map(|index| self.items.remove(index));
        self.next_id += 1;
        let item = ClipItem {
            id: self.next_id,
            rtf: captured.rtf.or_else(|| previous.as_ref().and_then(|item| item.rtf.clone())),
            html: captured.html.or_else(|| previous.as_ref().and_then(|item| item.html.clone())),
            source_app: previous.as_ref().and_then(|item| item.source_app.clone()).or(captured.source_app),
            pinned: previous.as_ref().is_some_and(|item| item.pinned),
            text: captured.text,
            image: captured.image,
            copied_at: now,
        };
        self.items.insert(0, item);
        self.drop_oldest_unpinned(MAX_TOTAL_IMAGE_BYTES);
        true
    }

    fn drop_oldest_unpinned(&mut self, image_budget: u64) {
        let mut unpinned_seen = 0;
        let mut image_bytes = self.pinned_image_bytes();
        self.items.retain(|item| {
            if item.pinned {
                return true;
            }
            unpinned_seen += 1;
            image_bytes += item.image_bytes();
            unpinned_seen <= MAX_UNPINNED_ITEMS && (item.image.is_none() || image_bytes <= image_budget)
        });
    }

    fn pinned_image_bytes(&self) -> u64 {
        self.items.iter().filter(|item| item.pinned).map(ClipItem::image_bytes).sum()
    }

    fn measure_images_saved_by_0_1(&mut self) {
        for image in self.items.iter_mut().filter_map(|item| item.image.as_mut()).filter(|image| image.bytes == 0) {
            image.bytes = fs::metadata(&image.path).map_or(0, |file| file.len());
        }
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
        self.items.iter().filter_map(|item| item.image.as_ref().map(|image| image.path.as_str())).collect()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardSettings {
    ignored_apps: Vec<AppInfo>,
}

impl Default for ClipboardSettings {
    fn default() -> Self {
        let ignored_apps = PASSWORD_MANAGERS
            .iter()
            .map(|(name, bundle_id)| AppInfo { name: name.to_string(), bundle_id: bundle_id.to_string() })
            .collect();
        Self { ignored_apps }
    }
}

impl ClipboardSettings {
    fn ignores_any(&self, sources: [Option<&AppInfo>; 2]) -> bool {
        sources
            .into_iter()
            .flatten()
            .any(|source| self.ignored_apps.iter().any(|ignored| ignored.bundle_id == source.bundle_id))
    }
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
    suppressed_until: Mutex<Option<Instant>>,
    images_dir: Option<PathBuf>,
}

pub fn suppress_recording(app: &AppHandle, duration: Duration) {
    let state = app.state::<ClipboardState>();
    *state.suppressed_until.lock().unwrap() = Some(Instant::now() + duration);
}

fn is_suppressed(state: &ClipboardState) -> bool {
    state.suppressed_until.lock().unwrap().is_some_and(|until| Instant::now() < until)
}

pub fn start(app: &AppHandle) {
    let mut history: History = storage::load(app, STORE_FILE);
    history.measure_images_saved_by_0_1();
    app.manage(ClipboardState {
        history: Mutex::new(history),
        settings: Mutex::new(storage::load(app, SETTINGS_FILE)),
        suppressed_until: Mutex::new(None),
        images_dir: storage::data_dir(app, IMAGES_DIR),
    });
    let app = app.clone();
    thread::spawn(move || watch_pasteboard(app));
}

fn watch_pasteboard(app: AppHandle) {
    let mut last_change = pasteboard::change_count();
    let mut previous_source = apps::frontmost();
    loop {
        thread::sleep(POLL_INTERVAL);
        let source = apps::frontmost();
        // The copy may have happened just before the user switched apps, so both sides of the switch count.
        let sources = [source.clone(), std::mem::replace(&mut previous_source, source.clone())];
        let change = pasteboard::change_count();
        if change == last_change {
            continue;
        }
        last_change = change;
        let state = app.state::<ClipboardState>();
        if !preferences::current(&app).records_clipboard() || is_suppressed(&state) {
            continue;
        }
        if state.settings.lock().unwrap().ignores_any(sources.each_ref().map(Option::as_ref)) {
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
    if png.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    png.hash(&mut hasher);
    let hash = format!("{:016x}", hasher.finish());
    let path = dir.join(format!("{hash}.png"));
    if !path.exists() {
        storage::write_private(&path, png).ok()?;
    }
    Some(ClipImage { path: path.display().to_string(), width, height, hash, bytes: png.len() as u64 })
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
    if let Err(error) = storage::save(app, STORE_FILE, &*state.history.lock().unwrap()) {
        let _ = app.emit(SAVE_FAILED_EVENT, error);
    }
    remove_orphan_images(state);
    let _ = app.emit(CHANGED_EVENT, ());
}

fn now_millis() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn write_item(state: &ClipboardState, id: u64, plain_only: bool) -> AppResult<()> {
    let content =
        state.history.lock().unwrap().find(id).and_then(ClipItem::to_content).ok_or(ErrorCode::ClipMissing)?;
    if pasteboard::write(&content, plain_only) { Ok(()) } else { Err(ErrorCode::ClipboardWrite.into()) }
}

#[tauri::command]
pub fn clipboard_history(state: State<ClipboardState>) -> Vec<ClipSummary> {
    state.history.lock().unwrap().items.iter().map(ClipSummary::from).collect()
}

#[tauri::command]
pub fn clipboard_copy(id: u64, state: State<ClipboardState>) -> AppResult<()> {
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
) -> AppResult<PasteOutcome> {
    write_item(&state, id, plain_text)?;
    for label in ["main", floating::PICKER_WINDOW] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.hide();
        }
    }
    floating::hand_focus_back(&app);
    let pasted = permissions::accessibility_granted();
    if pasted {
        paste::paste_into_frontmost_app_soon();
    }
    Ok(PasteOutcome { pasted })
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
pub fn clipboard_erase_all(app: AppHandle, state: State<ClipboardState>) {
    state.history.lock().unwrap().items.clear();
    persist_and_notify(&app, &state);
}

#[tauri::command]
pub fn clipboard_settings(state: State<ClipboardState>) -> ClipboardSettings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn clipboard_running_apps(app: AppHandle) -> Vec<AppInfo> {
    let own_id = &app.config().identifier;
    apps::running_regular_apps().into_iter().filter(|running| running.bundle_id != *own_id).collect()
}

#[tauri::command]
pub fn clipboard_set_ignored(
    bundle_id: String,
    name: String,
    ignored: bool,
    app: AppHandle,
    state: State<ClipboardState>,
) -> AppResult<ClipboardSettings> {
    let mut settings = state.settings.lock().unwrap();
    settings.ignored_apps.retain(|existing| existing.bundle_id != bundle_id);
    if ignored {
        settings.ignored_apps.push(AppInfo { name, bundle_id });
        settings.ignored_apps.sort();
    }
    storage::save(&app, SETTINGS_FILE, &*settings)?;
    Ok(settings.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Captured {
        Captured { text: value.into(), ..Captured::default() }
    }

    fn image(hash: &str) -> Captured {
        Captured {
            image: Some(ClipImage {
                path: format!("/tmp/{hash}.png"),
                width: 10,
                height: 10,
                hash: hash.into(),
                bytes: 10,
            }),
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
    fn drops_the_oldest_images_once_they_outgrow_their_budget() {
        let mut history = History::default();
        history.record(image("pinned"), 0);
        history.toggle_pin(1);
        for (n, hash) in ["old", "middle", "new"].into_iter().enumerate() {
            history.record(image(hash), n as i64 + 1);
        }
        history.record(text("words"), 9);
        history.drop_oldest_unpinned(30);

        assert_eq!(history.referenced_images(), ["/tmp/new.png", "/tmp/middle.png", "/tmp/pinned.png"]);
        assert!(history.items.iter().any(|item| item.text == "words"));
    }

    #[test]
    fn refuses_images_over_the_size_limit() {
        let dir = tempfile::tempdir().unwrap();
        assert!(save_image(dir.path(), &vec![0; MAX_IMAGE_BYTES + 1], 1, 1).is_none());
        assert_eq!(save_image(dir.path(), &[1, 2, 3], 1, 1).unwrap().bytes, 3);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn ignores_password_managers_even_right_after_switching_away() {
        let settings = ClipboardSettings::default();
        let vault = AppInfo { name: "Bitwarden".into(), bundle_id: "com.bitwarden.desktop".into() };
        let editor = AppInfo { name: "TextEdit".into(), bundle_id: "com.apple.TextEdit".into() };

        assert!(settings.ignores_any([Some(&vault), Some(&vault)]));
        assert!(settings.ignores_any([Some(&editor), Some(&vault)]));
        assert!(!settings.ignores_any([Some(&editor), Some(&editor)]));
        assert!(!settings.ignores_any([None, None]));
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
