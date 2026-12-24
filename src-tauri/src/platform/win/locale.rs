use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows::core::PWSTR;

pub fn preferred_languages() -> Vec<String> {
    let mut count = 0;
    let mut length = 0;
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut length).is_err() {
            return Vec::new();
        }
        let mut names = vec![0u16; length as usize];
        let buffer = Some(PWSTR(names.as_mut_ptr()));
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer, &mut length).is_err() {
            return Vec::new();
        }
        split_names(&names)
    }
}

/// The names arrive as one block, each ending in a zero.
fn split_names(names: &[u16]) -> Vec<String> {
    names.split(|unit| *unit == 0).filter(|name| !name.is_empty()).map(String::from_utf16_lossy).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_the_block_windows_returns() {
        let block: Vec<u16> = "vi-VN\0en-US\0\0".encode_utf16().collect();
        assert_eq!(split_names(&block), ["vi-VN", "en-US"]);
        assert!(split_names(&[0, 0]).is_empty());
    }

    #[test]
    fn this_computer_has_a_language() {
        assert!(!preferred_languages().is_empty());
    }
}
