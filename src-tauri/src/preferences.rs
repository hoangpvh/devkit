use std::collections::BTreeSet;
use std::sync::Mutex;

use objc2_foundation::NSLocale;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::AppResult;
use crate::modules::{awake, storage, system};
use crate::{bubble, shortcuts, tray};

const STORE_FILE: &str = "preferences.json";
const CHANGED_EVENT: &str = "preferences://changed";
const FILES_WRITTEN_BY_0_1: [&str; 2] = ["clipboard.json", "shortcuts.json"];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum ModuleId {
    Ports,
    System,
    Clipboard,
    Translate,
    Utilities,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LanguageChoice {
    #[default]
    System,
    En,
    Vi,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    En,
    Vi,
}

impl LanguageChoice {
    fn resolve(self, system_languages: &[String]) -> Language {
        match self {
            Self::En => Language::En,
            Self::Vi => Language::Vi,
            Self::System => match system_languages.first() {
                Some(tag) if tag == "vi" || tag.starts_with("vi-") => Language::Vi,
                _ => Language::En,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub language: LanguageChoice,
    pub disabled_modules: BTreeSet<ModuleId>,
    pub selection_bubble: bool,
    pub translation_consent: bool,
    pub check_for_updates: bool,
    pub onboarded: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: LanguageChoice::System,
            disabled_modules: BTreeSet::new(),
            selection_bubble: true,
            translation_consent: false,
            check_for_updates: true,
            onboarded: false,
        }
    }
}

impl Preferences {
    pub fn is_enabled(&self, module: ModuleId) -> bool {
        !self.disabled_modules.contains(&module)
    }

    pub fn records_clipboard(&self) -> bool {
        self.onboarded && self.is_enabled(ModuleId::Clipboard)
    }

    pub fn watches_selection(&self) -> bool {
        self.onboarded && self.selection_bubble && self.is_enabled(ModuleId::Translate)
    }

    pub fn language(&self) -> Language {
        let system: Vec<String> = NSLocale::preferredLanguages().iter().map(|tag| tag.to_string()).collect();
        self.language.resolve(&system)
    }

    fn apply(&mut self, patch: PreferencesPatch) {
        if let Some(language) = patch.language {
            self.language = language;
        }
        if let Some(disabled_modules) = patch.disabled_modules {
            self.disabled_modules = disabled_modules;
        }
        if let Some(selection_bubble) = patch.selection_bubble {
            self.selection_bubble = selection_bubble;
        }
        if let Some(translation_consent) = patch.translation_consent {
            self.translation_consent = translation_consent;
        }
        if let Some(check_for_updates) = patch.check_for_updates {
            self.check_for_updates = check_for_updates;
        }
        if let Some(onboarded) = patch.onboarded {
            self.onboarded = onboarded;
        }
    }
}

#[derive(Deserialize, Default, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct PreferencesPatch {
    language: Option<LanguageChoice>,
    disabled_modules: Option<BTreeSet<ModuleId>>,
    selection_bubble: Option<bool>,
    translation_consent: Option<bool>,
    check_for_updates: Option<bool>,
    onboarded: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PreferencesView {
    #[serde(flatten)]
    preferences: Preferences,
    resolved_language: Language,
}

impl From<Preferences> for PreferencesView {
    fn from(preferences: Preferences) -> Self {
        Self { resolved_language: preferences.language(), preferences }
    }
}

pub struct PreferencesState(Mutex<Preferences>);

pub fn start(app: &AppHandle) {
    let preferences = if storage::exists(app, STORE_FILE) {
        storage::load(app, STORE_FILE)
    } else if FILES_WRITTEN_BY_0_1.iter().any(|name| storage::exists(app, name)) {
        system::keep_menu_bar_stats_from_0_1(app);
        let upgraded = Preferences { onboarded: true, ..Preferences::default() };
        let _ = storage::save(app, STORE_FILE, &upgraded);
        upgraded
    } else {
        Preferences::default()
    };
    app.manage(PreferencesState(Mutex::new(preferences)));
}

pub fn current(app: &AppHandle) -> Preferences {
    app.state::<PreferencesState>().0.lock().unwrap().clone()
}

#[tauri::command]
pub fn preferences_get(app: AppHandle) -> PreferencesView {
    current(&app).into()
}

#[tauri::command]
pub fn preferences_update(
    patch: PreferencesPatch,
    app: AppHandle,
    state: State<PreferencesState>,
) -> AppResult<PreferencesView> {
    let updated = {
        let mut preferences = state.0.lock().unwrap();
        let mut updated = preferences.clone();
        updated.apply(patch);
        storage::save(&app, STORE_FILE, &updated)?;
        *preferences = updated.clone();
        updated
    };
    shortcuts::sync(&app);
    bubble::sync(&app);
    system::refresh_tray(&app);
    if !updated.is_enabled(ModuleId::Utilities) {
        awake::stop(&app);
    }
    tray::relabel(&app);
    let view = PreferencesView::from(updated);
    let _ = app.emit(CHANGED_EVENT, &view);
    Ok(view)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|tag| tag.to_string()).collect()
    }

    #[test]
    fn nothing_is_recorded_or_watched_before_onboarding() {
        let fresh = Preferences::default();
        assert!(!fresh.records_clipboard());
        assert!(!fresh.watches_selection());
        assert!(!fresh.translation_consent);

        let ready = Preferences { onboarded: true, ..Preferences::default() };
        assert!(ready.records_clipboard());
        assert!(ready.watches_selection());
    }

    #[test]
    fn disabling_a_module_stops_its_background_work() {
        let mut preferences = Preferences { onboarded: true, ..Preferences::default() };
        let patch = serde_json::from_str(r#"{"disabledModules":["clipboard","translate"]}"#).unwrap();
        preferences.apply(patch);

        assert!(!preferences.records_clipboard());
        assert!(!preferences.watches_selection());
        assert!(preferences.is_enabled(ModuleId::Ports));
    }

    #[test]
    fn a_patch_leaves_unmentioned_preferences_alone() {
        let mut preferences = Preferences { onboarded: true, translation_consent: true, ..Preferences::default() };
        preferences.apply(serde_json::from_str(r#"{"language":"vi"}"#).unwrap());

        assert_eq!(preferences.language, LanguageChoice::Vi);
        assert!(preferences.onboarded && preferences.translation_consent);
    }

    #[test]
    fn follows_the_first_system_language_and_falls_back_to_english() {
        assert_eq!(LanguageChoice::System.resolve(&tags(&["vi-VN", "en-US"])), Language::Vi);
        assert_eq!(LanguageChoice::System.resolve(&tags(&["en-VN", "vi-VN"])), Language::En);
        assert_eq!(LanguageChoice::System.resolve(&tags(&["ja-JP"])), Language::En);
        assert_eq!(LanguageChoice::System.resolve(&[]), Language::En);
        assert_eq!(LanguageChoice::Vi.resolve(&tags(&["en-US"])), Language::Vi);
    }
}
