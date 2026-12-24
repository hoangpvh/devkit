use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Foundation::TypedEventHandler;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::MediaPlayer;
use windows::Media::SpeechSynthesis::{SpeechSynthesizer, VoiceInformation};
use windows::core::HSTRING;

use crate::error::{AppError, AppResult, ErrorCode};

pub struct Utterance {
    player: MediaPlayer,
    finished: Arc<AtomicBool>,
}

impl Utterance {
    pub fn start(text: &str, language: &str) -> AppResult<Self> {
        let voice = voice_for(language).ok_or(ErrorCode::VoiceMissing)?;
        play(text, &voice).map_err(|error| AppError::with_detail(ErrorCode::SpeechFailed, error))
    }

    pub fn is_over(&mut self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }

    pub fn stop(self) {}
}

impl Drop for Utterance {
    fn drop(&mut self) {
        let _ = self.player.Close();
    }
}

fn voice_for(language: &str) -> Option<VoiceInformation> {
    let wanted = primary_language(language);
    SpeechSynthesizer::AllVoices()
        .ok()?
        .into_iter()
        .find(|voice| voice.Language().is_ok_and(|tag| primary_language(&tag.to_string()) == wanted))
}

fn primary_language(tag: &str) -> String {
    tag.split('-').next().unwrap_or(tag).to_lowercase()
}

fn play(text: &str, voice: &VoiceInformation) -> windows::core::Result<Utterance> {
    let synthesizer = SpeechSynthesizer::new()?;
    synthesizer.SetVoice(voice)?;
    let audio = synthesizer.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?;
    let utterance = Utterance { player: MediaPlayer::new()?, finished: Arc::default() };
    let player = &utterance.player;
    // Otherwise the media keys and the volume overlay would treat this as a song.
    player.CommandManager()?.SetIsEnabled(false)?;
    player.SetSource(&MediaSource::CreateFromStream(&audio, &audio.ContentType()?)?)?;
    let ended = utterance.finished.clone();
    player.MediaEnded(&TypedEventHandler::new(move |_, _| {
        ended.store(true, Ordering::Relaxed);
        Ok(())
    }))?;
    let failed = utterance.finished.clone();
    player.MediaFailed(&TypedEventHandler::new(move |_, _| {
        failed.store(true, Ordering::Relaxed);
        Ok(())
    }))?;
    player.Play()?;
    Ok(utterance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_a_voice_by_its_main_language() {
        assert_eq!(primary_language("zh-CN"), "zh");
        assert_eq!(primary_language("VI"), "vi");
    }
}
