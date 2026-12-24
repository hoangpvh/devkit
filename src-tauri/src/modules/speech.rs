use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::error::{AppError, AppResult, ErrorCode};

const SAY: &str = "/usr/bin/say";
const FINISHED_EVENT: &str = "speech://finished";
const EXIT_POLL: Duration = Duration::from_millis(100);
const PREFERRED_VOICES: &[(&str, &[&str])] = &[
    ("vi", &["Linh"]),
    ("en", &["Samantha", "Daniel", "Flo (English (US))"]),
    ("ja", &["Kyoko", "Flo (Japanese (Japan))"]),
    ("ko", &["Yuna", "Flo (Korean (South Korea))"]),
    ("zh", &["Tingting", "Flo (Chinese (China mainland))"]),
];

#[derive(Debug, Clone, PartialEq)]
struct Voice {
    name: String,
    locale: String,
}

#[derive(Default)]
pub struct SpeechState {
    current: Mutex<Option<Child>>,
}

fn list_voices() -> Vec<Voice> {
    Command::new(SAY)
        .args(["-v", "?"])
        .output()
        .map(|output| parse_voices(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

/// Lists the voices again when none fits, because one may have been installed since.
fn find_voice(language: &str) -> Option<String> {
    static KNOWN: Mutex<Vec<Voice>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap();
    voice_for(language, &known).or_else(|| {
        *known = list_voices();
        voice_for(language, &known)
    })
}

fn parse_voices(listing: &str) -> Vec<Voice> {
    listing
        .lines()
        .filter_map(|line| {
            let (description, _sample) = line.split_once('#')?;
            let (name, locale) = description.trim_end().rsplit_once(char::is_whitespace)?;
            Some(Voice { name: name.trim().to_owned(), locale: locale.to_owned() })
        })
        .collect()
}

fn language_of(locale: &str) -> &str {
    locale.split(['_', '-']).next().unwrap_or(locale)
}

fn voice_for(language: &str, voices: &[Voice]) -> Option<String> {
    let language = language_of(language).to_lowercase();
    let preferred = PREFERRED_VOICES.iter().find(|(code, _)| *code == language).map_or(&[][..], |(_, names)| *names);
    preferred
        .iter()
        .find(|name| voices.iter().any(|voice| voice.name == **name))
        .map(|name| (*name).to_owned())
        .or_else(|| {
            voices
                .iter()
                .find(|voice| language_of(&voice.locale).eq_ignore_ascii_case(&language))
                .map(|voice| voice.name.clone())
        })
}

fn stop_current(state: &SpeechState) {
    if let Some(mut child) = state.current.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub fn silence(app: &AppHandle) {
    stop_current(&app.state::<SpeechState>());
}

fn notify_when_finished(app: AppHandle, pid: u32) {
    thread::spawn(move || {
        loop {
            thread::sleep(EXIT_POLL);
            let state = app.state::<SpeechState>();
            let mut current = state.current.lock().unwrap();
            let Some(child) = current.as_mut().filter(|child| child.id() == pid) else {
                return;
            };
            if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                *current = None;
                drop(current);
                let _ = app.emit(FINISHED_EVENT, ());
                return;
            }
        }
    });
}

#[tauri::command]
pub fn speech_speak(app: AppHandle, state: State<SpeechState>, text: String, language: String) -> AppResult<()> {
    stop_current(&state);
    let voice = find_voice(&language).ok_or(ErrorCode::VoiceMissing)?;
    let child = Command::new(SAY)
        .args(["-v", &voice, "--"])
        .arg(text)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| AppError::with_detail(ErrorCode::SpeechFailed, error))?;
    let pid = child.id();
    *state.current.lock().unwrap() = Some(child);
    notify_when_finished(app, pid);
    Ok(())
}

#[tauri::command]
pub fn speech_stop(app: AppHandle, state: State<SpeechState>) {
    stop_current(&state);
    let _ = app.emit(FINISHED_EVENT, ());
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "\
Albert              en_US    # Hello! My name is Albert.
Eddy (English (US)) en_US    # Hello! My name is Eddy.
Kyoko               ja_JP    # こんにちは! 私の名前はKyokoです。
Linh                vi_VN    # Xin chào! Tên tôi là Linh.
Samantha            en_US    # Hello! My name is Samantha.
Grandma (Chinese (China mainland)) zh_CN    # 你好！我叫Grandma。
";

    #[test]
    fn parses_names_with_spaces_and_parentheses() {
        let voices = parse_voices(LISTING);
        assert_eq!(voices.len(), 6);
        assert_eq!(voices[1], Voice { name: "Eddy (English (US))".into(), locale: "en_US".into() });
    }

    #[test]
    fn prefers_natural_voices_and_falls_back_to_any_for_the_language() {
        let voices = parse_voices(LISTING);
        assert_eq!(voice_for("en", &voices).as_deref(), Some("Samantha"));
        assert_eq!(voice_for("vi", &voices).as_deref(), Some("Linh"));
        assert_eq!(voice_for("zh-CN", &voices).as_deref(), Some("Grandma (Chinese (China mainland))"));
        assert_eq!(voice_for("ko", &voices), None);
    }
}
