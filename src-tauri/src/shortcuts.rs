use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, State, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::error::{AppError, AppResult, ErrorCode};
use crate::modules::storage;
use crate::preferences::{self, ModuleId, Preferences};
use crate::{floating, popover};

const STORE_FILE: &str = "shortcuts.json";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    TogglePopover,
    ClipboardPicker,
    TranslateClipboard,
}

impl Action {
    fn is_available(self, preferences: &Preferences) -> bool {
        match self {
            Self::TogglePopover => true,
            Self::ClipboardPicker => preferences.is_enabled(ModuleId::Clipboard),
            Self::TranslateClipboard => preferences.is_enabled(ModuleId::Translate),
        }
    }
}

const DEFAULT_BINDINGS: [(Action, &str); 3] = [
    (Action::TogglePopover, "Cmd+Shift+Space"),
    (Action::ClipboardPicker, "Cmd+Shift+KeyV"),
    (Action::TranslateClipboard, "Ctrl+Alt+KeyT"),
];

#[derive(Serialize, Deserialize, Default)]
struct StoredBindings(BTreeMap<Action, String>);

pub struct ShortcutsState {
    bindings: Mutex<BTreeMap<Action, String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    action: Action,
    accelerator: String,
    registered: bool,
    available: bool,
}

fn default_bindings() -> BTreeMap<Action, String> {
    DEFAULT_BINDINGS.iter().map(|(action, accelerator)| (*action, accelerator.to_string())).collect()
}

fn parse(accelerator: &str) -> Option<Shortcut> {
    Shortcut::from_str(accelerator).ok()
}

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, pressed, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let action = app
                .state::<ShortcutsState>()
                .bindings
                .lock()
                .unwrap()
                .iter()
                .find(|(_, accelerator)| parse(accelerator).is_some_and(|shortcut| &shortcut == pressed))
                .map(|(action, _)| *action);
            match action {
                Some(Action::TogglePopover) => popover::toggle(app),
                Some(Action::ClipboardPicker) => floating::toggle_picker(app),
                Some(Action::TranslateClipboard) => crate::modules::translate::translate_selection(app),
                None => {}
            }
        })
        .build()
}

pub fn start(app: &AppHandle) {
    let mut bindings = default_bindings();
    bindings.extend(storage::load::<StoredBindings>(app, STORE_FILE).0);
    app.manage(ShortcutsState { bindings: Mutex::new(bindings) });
    register_all(app);
}

/// Frees the shortcuts of disabled modules so other apps can use them.
pub fn sync(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    register_all(app);
}

fn register_all(app: &AppHandle) {
    let preferences = preferences::current(app);
    let state = app.state::<ShortcutsState>();
    for (action, accelerator) in state.bindings.lock().unwrap().iter() {
        if !action.is_available(&preferences) {
            continue;
        }
        if let Some(shortcut) = parse(accelerator)
            && let Err(error) = app.global_shortcut().register(shortcut)
        {
            eprintln!("DevKit: cannot register {accelerator} ({error})");
        }
    }
}

fn describe(app: &AppHandle, state: &ShortcutsState) -> Vec<Binding> {
    let preferences = preferences::current(app);
    state
        .bindings
        .lock()
        .unwrap()
        .iter()
        .map(|(action, accelerator)| Binding {
            action: *action,
            accelerator: accelerator.clone(),
            available: action.is_available(&preferences),
            registered: parse(accelerator).is_some_and(|shortcut| app.global_shortcut().is_registered(shortcut)),
        })
        .collect()
}

fn persist(app: &AppHandle, state: &ShortcutsState) -> AppResult<()> {
    let bindings = state.bindings.lock().unwrap().clone();
    storage::save(app, STORE_FILE, &StoredBindings(bindings))
}

#[tauri::command]
pub fn shortcuts_list(app: AppHandle, state: State<ShortcutsState>) -> Vec<Binding> {
    describe(&app, &state)
}

#[tauri::command]
pub fn shortcuts_set(
    action: Action,
    accelerator: String,
    app: AppHandle,
    state: State<ShortcutsState>,
) -> AppResult<Vec<Binding>> {
    let shortcut = parse(&accelerator).ok_or(ErrorCode::ShortcutInvalid)?;
    let previous = {
        let bindings = state.bindings.lock().unwrap();
        let taken_by_other =
            bindings.iter().any(|(other, existing)| *other != action && parse(existing) == Some(shortcut));
        if taken_by_other {
            return Err(ErrorCode::ShortcutTaken.into());
        }
        bindings.get(&action).cloned()
    };

    let global = app.global_shortcut();
    if let Some(old) = previous.as_deref().and_then(parse) {
        let _ = global.unregister(old);
    }
    if let Err(error) = global.register(shortcut) {
        if let Some(old) = previous.as_deref().and_then(parse) {
            let _ = global.register(old);
        }
        return Err(AppError::with_detail(ErrorCode::ShortcutUnavailable, error));
    }
    state.bindings.lock().unwrap().insert(action, accelerator);
    persist(&app, &state)?;
    Ok(describe(&app, &state))
}

#[tauri::command]
pub fn shortcuts_reset(app: AppHandle, state: State<ShortcutsState>) -> AppResult<Vec<Binding>> {
    *state.bindings.lock().unwrap() = default_bindings();
    sync(&app);
    persist(&app, &state)?;
    Ok(describe(&app, &state))
}

#[tauri::command]
pub fn shortcuts_suspend(suspended: bool, app: AppHandle) {
    if suspended {
        let _ = app.global_shortcut().unregister_all();
    } else {
        register_all(&app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_accelerators_parse() {
        for (_, accelerator) in DEFAULT_BINDINGS {
            assert!(parse(accelerator).is_some(), "{accelerator} should parse");
        }
    }

    #[test]
    fn accelerators_recorded_from_key_codes_parse() {
        for accelerator in ["Cmd+Shift+KeyV", "Ctrl+Alt+Digit1", "Alt+Cmd+Space", "Ctrl+Shift+F5", "Cmd+Alt+Slash"] {
            assert!(parse(accelerator).is_some(), "{accelerator} should parse");
        }
    }

    #[test]
    fn stored_bindings_round_trip() {
        let json = r#"{"clipboardPicker":"Ctrl+Alt+KeyV"}"#;
        let stored: StoredBindings = serde_json::from_str(json).unwrap();
        assert_eq!(stored.0.get(&Action::ClipboardPicker).map(String::as_str), Some("Ctrl+Alt+KeyV"));
    }
}
