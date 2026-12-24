/// Windows lets every app read selected text and send keys, so there is nothing to ask for.
pub fn accessibility_granted() -> bool {
    true
}

pub fn request_accessibility() -> bool {
    true
}

pub fn open_accessibility_settings() {}
