use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, LogicalSize, Manager, State};

use super::selection::{self, Selection};
use super::storage;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::platform::Anchor;
use crate::{floating, preferences};

const ENDPOINT: &str = "https://api.mymemory.translated.net/get";
const SETTINGS_FILE: &str = "translate-settings.json";
const MAX_CHUNK_BYTES: usize = 450;
const MAX_TOTAL_CHARS: usize = 5000;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const TRANSLATOR_SIZE: LogicalSize<f64> = LogicalSize { width: 360.0, height: 180.0 };
const CONSENT_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 270.0);
const PENDING_EVENT: &str = "translate://pending";

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct TranslateSettings {
    email: Option<String>,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Translation {
    text: String,
    detected: String,
    truncated: bool,
}

#[derive(Debug, PartialEq)]
struct TranslatedChunk {
    text: String,
    detected: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PendingTranslation {
    text: Option<String>,
    needs_permission: bool,
}

impl PendingTranslation {
    pub fn of(text: Option<String>) -> Self {
        Self { text, needs_permission: false }
    }

    pub fn needs_permission() -> Self {
        Self { text: None, needs_permission: true }
    }
}

#[derive(Default)]
pub struct TranslateState {
    pending: Mutex<Option<PendingTranslation>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiResponse {
    response_data: ApiData,
    response_status: Option<serde_json::Value>,
    response_details: Option<String>,
    quota_finished: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiData {
    translated_text: Option<String>,
    detected_language: Option<String>,
}

pub fn translate_selection(app: &AppHandle) {
    if floating::is_visible(app, floating::TRANSLATOR_WINDOW) {
        floating::dismiss(app, floating::TRANSLATOR_WINDOW);
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let pending = match selection::read_selected_text(&app) {
            Selection::Text(text) => PendingTranslation::of(Some(text)),
            Selection::Nothing => PendingTranslation::of(None),
            Selection::NeedsPermission => PendingTranslation::needs_permission(),
        };
        open_translator(&app, pending, Anchor::Mouse);
    });
}

pub fn open_translator(app: &AppHandle, pending: PendingTranslation, anchor: Anchor) {
    *app.state::<TranslateState>().pending.lock().unwrap() = Some(pending);
    if let Some(window) = app.get_webview_window(floating::TRANSLATOR_WINDOW) {
        let consented = preferences::current(app).translation_consent;
        let _ = window.set_size(if consented { TRANSLATOR_SIZE } else { CONSENT_SIZE });
    }
    floating::show_at(app, floating::TRANSLATOR_WINDOW, anchor, PENDING_EVENT);
}

#[tauri::command]
pub fn translate_take_pending(state: State<TranslateState>) -> Option<PendingTranslation> {
    state.pending.lock().unwrap().take()
}

#[tauri::command]
pub fn translate_email(app: AppHandle) -> Option<String> {
    storage::load::<TranslateSettings>(&app, SETTINGS_FILE).email
}

#[tauri::command]
pub fn translate_set_email(app: AppHandle, email: String) -> AppResult<Option<String>> {
    let email = parse_email(&email)?;
    storage::save(&app, SETTINGS_FILE, &TranslateSettings { email: email.clone() })?;
    Ok(email)
}

fn parse_email(input: &str) -> AppResult<Option<String>> {
    let email = input.trim();
    if email.is_empty() {
        return Ok(None);
    }
    let looks_valid = !email.contains(char::is_whitespace)
        && email.split_once('@').is_some_and(|(name, domain)| {
            !name.is_empty()
                && !domain.contains('@')
                && domain.split('.').count() >= 2
                && domain.split('.').all(|label| !label.is_empty())
        });
    if looks_valid { Ok(Some(email.into())) } else { Err(ErrorCode::InvalidEmail.into()) }
}

fn http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .https_only(true)
            .build()
            .unwrap_or_default()
    })
}

fn require_consent(consent_given: bool) -> AppResult<()> {
    if consent_given { Ok(()) } else { Err(ErrorCode::ConsentRequired.into()) }
}

#[tauri::command]
pub async fn translate(app: AppHandle, text: String, target: String) -> AppResult<Translation> {
    require_consent(preferences::current(&app).translation_consent)?;
    let email = translate_email(app);
    let (text, truncated) = limit_length(&text, MAX_TOTAL_CHARS);
    let mut translated = String::new();
    let mut detected = String::new();

    for chunk in split_into_chunks(text, MAX_CHUNK_BYTES) {
        if chunk.trim().is_empty() {
            translated.push_str(&chunk);
            continue;
        }
        let piece = translate_chunk(chunk.trim(), &target, email.as_deref()).await?;
        if detected.is_empty() {
            detected = piece.detected;
        }
        let leading = &chunk[..chunk.len() - chunk.trim_start().len()];
        let trailing = &chunk[chunk.trim_end().len()..];
        translated.push_str(leading);
        translated.push_str(&piece.text);
        translated.push_str(trailing);
    }
    Ok(Translation { text: translated, detected, truncated })
}

fn limit_length(text: &str, max_chars: usize) -> (&str, bool) {
    match text.char_indices().nth(max_chars) {
        Some((end, _)) => (&text[..end], true),
        None => (text, false),
    }
}

async fn translate_chunk(chunk: &str, target: &str, email: Option<&str>) -> AppResult<TranslatedChunk> {
    let response = http_client()
        .get(ENDPOINT)
        .query(&request_params(chunk, target, email))
        .send()
        .await
        .map_err(|error| request_error(error, ErrorCode::TranslationOffline))?;
    if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(ErrorCode::TranslationQuota.into());
    }
    let body = response.json().await.map_err(|error| request_error(error, ErrorCode::TranslationUnreadable))?;
    into_translation(body)
}

// The URL carries the text being translated and the email, so it must never reach an error message.
fn request_error(error: reqwest::Error, code: ErrorCode) -> AppError {
    let code = if error.is_timeout() { ErrorCode::TranslationTimeout } else { code };
    AppError::with_detail(code, error.without_url())
}

fn request_params(chunk: &str, target: &str, email: Option<&str>) -> Vec<(&'static str, String)> {
    let mut params = vec![("q", chunk.to_string()), ("langpair", format!("Autodetect|{target}"))];
    params.extend(email.map(|email| ("de", email.to_string())));
    params
}

fn into_translation(response: ApiResponse) -> AppResult<TranslatedChunk> {
    if response.quota_finished == Some(true) {
        return Err(ErrorCode::TranslationQuota.into());
    }
    let status_ok = response
        .response_status
        .as_ref()
        .is_some_and(|status| status.as_u64() == Some(200) || status.as_str() == Some("200"));
    let Some(text) = response.response_data.translated_text.filter(|_| status_ok) else {
        return Err(AppError { code: ErrorCode::TranslationRejected, detail: response.response_details });
    };
    Ok(TranslatedChunk {
        text: decode_entities(&text),
        detected: response.response_data.detected_language.unwrap_or_default(),
    })
}

fn decode_entities(text: &str) -> String {
    text.replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

// MyMemory's terms ask for no more than one paragraph per request, so a blank line always ends a chunk.
fn split_into_chunks(text: &str, max_bytes: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for piece in text.split_inclusive(['\n', '.', '!', '?', '。', '！', '？']) {
        let ends_paragraph = piece == "\n" && current.ends_with('\n');
        if !current.is_empty() && (ends_paragraph || current.len() + piece.len() > max_bytes) {
            chunks.push(std::mem::take(&mut current));
        }
        if piece.len() > max_bytes {
            chunks.extend(split_by_bytes(piece, max_bytes));
        } else {
            current.push_str(piece);
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn split_by_bytes(text: &str, max_bytes: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for character in text.chars() {
        if current.len() + character.len_utf8() > max_bytes {
            chunks.push(std::mem::take(&mut current));
        }
        current.push(character);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(json: serde_json::Value) -> ApiResponse {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn reads_translation_and_detected_language() {
        let result = into_translation(response(serde_json::json!({
            "responseData": {"translatedText": "It&#39;s fine", "detectedLanguage": "vi"},
            "responseStatus": 200,
            "quotaFinished": false
        })));
        assert_eq!(result, Ok(TranslatedChunk { text: "It's fine".into(), detected: "vi".into() }));
    }

    #[test]
    fn reports_exhausted_quota() {
        let result = into_translation(response(serde_json::json!({
            "responseData": {"translatedText": "MYMEMORY WARNING"},
            "responseStatus": 429,
            "quotaFinished": true
        })));
        assert_eq!(result, Err(ErrorCode::TranslationQuota.into()));
    }

    #[test]
    fn sends_the_email_only_when_one_is_saved() {
        let without = request_params("xin chào", "en", None);
        assert!(without.iter().all(|(name, _)| *name != "de"));

        let with = request_params("xin chào", "en", Some("me@example.com"));
        assert!(with.contains(&("de", "me@example.com".into())));
    }

    #[test]
    fn accepts_a_trimmed_email_and_treats_blank_as_removal() {
        assert_eq!(parse_email("  me@example.com "), Ok(Some("me@example.com".into())));
        assert_eq!(parse_email("   "), Ok(None));
    }

    #[test]
    fn rejects_malformed_emails() {
        for input in ["me", "@example.com", "me@example", "me@example.", "me@@example.com", "m e@example.com"] {
            assert!(parse_email(input).is_err(), "{input}");
        }
    }

    #[test]
    fn surfaces_api_error_details() {
        let result = into_translation(response(serde_json::json!({
            "responseData": {"translatedText": "INVALID TARGET LANGUAGE"},
            "responseStatus": "403",
            "responseDetails": "INVALID TARGET LANGUAGE"
        })));
        assert_eq!(result, Err(AppError::with_detail(ErrorCode::TranslationRejected, "INVALID TARGET LANGUAGE")));
    }

    #[test]
    fn refuses_to_translate_without_consent() {
        assert_eq!(require_consent(false), Err(ErrorCode::ConsentRequired.into()));
        assert_eq!(require_consent(true), Ok(()));
    }

    #[test]
    fn reports_when_text_was_cut() {
        assert_eq!(limit_length("xin chào", 100), ("xin chào", false));
        assert_eq!(limit_length("ảảảả", 3), ("ảảả", true));
        assert_eq!(limit_length("ảảả", 3), ("ảảả", false));
    }

    #[test]
    fn never_sends_two_paragraphs_in_one_request() {
        let text = "First line\nstill first.\n\nSecond paragraph.";
        let chunks = split_into_chunks(text, 450);

        assert_eq!(chunks.concat(), text);
        assert!(chunks.iter().all(|chunk| !chunk.trim().contains("\n\n")), "{chunks:?}");
        assert!(chunks.iter().any(|chunk| chunk.contains("First line\nstill first.")));
    }

    #[test]
    fn chunks_respect_the_byte_limit_and_keep_all_text() {
        let text = "Câu một rất dài. ".repeat(60) + "\nDòng cuối";
        let chunks = split_into_chunks(&text, 100);

        assert!(chunks.iter().all(|chunk| chunk.len() <= 100));
        assert_eq!(chunks.concat(), text);
    }

    #[test]
    fn splits_a_single_huge_sentence_on_character_boundaries() {
        let text = "ả".repeat(300);
        let chunks = split_into_chunks(&text, 100);

        assert!(chunks.iter().all(|chunk| chunk.len() <= 100));
        assert_eq!(chunks.concat(), text);
    }
}
