use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    Internal,
    CommandFailed,
    ProcessProtected,
    ProcessNotPermitted,
    ProcessGone,
    ClipMissing,
    ClipboardWrite,
    StorageFailed,
    ShortcutInvalid,
    ShortcutTaken,
    ShortcutUnavailable,
    AccessibilityRequired,
    KeyboardTapRefused,
    KeepAwakeFailed,
    SpeechFailed,
    VoiceMissing,
    SystemStatsUnavailable,
    InvalidEmail,
    ConsentRequired,
    TranslationOffline,
    TranslationTimeout,
    TranslationUnreadable,
    TranslationQuota,
    TranslationRejected,
    UpdatesNotConfigured,
    UpdateCheckFailed,
    UpdateInstallFailed,
    OpenFailed,
    UninstallFailed,
}

/// The interface owns the wording, so commands only report a code plus optional technical detail.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct AppError {
    pub code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn with_detail(code: ErrorCode, detail: impl ToString) -> Self {
        Self { code, detail: Some(detail.to_string()) }
    }
}

impl From<ErrorCode> for AppError {
    fn from(code: ErrorCode) -> Self {
        Self { code, detail: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_to_the_shape_the_interface_expects() {
        let plain = serde_json::to_value(AppError::from(ErrorCode::ConsentRequired)).unwrap();
        assert_eq!(plain, serde_json::json!({ "code": "consentRequired" }));

        let detailed = serde_json::to_value(AppError::with_detail(ErrorCode::CommandFailed, "lsof")).unwrap();
        assert_eq!(detailed, serde_json::json!({ "code": "commandFailed", "detail": "lsof" }));
    }
}
