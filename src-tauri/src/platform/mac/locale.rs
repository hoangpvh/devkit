use objc2_foundation::NSLocale;

pub fn preferred_languages() -> Vec<String> {
    NSLocale::preferredLanguages().iter().map(|tag| tag.to_string()).collect()
}
