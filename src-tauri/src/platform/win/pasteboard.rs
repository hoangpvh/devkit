use clipboard_win::options::NoClear;
use clipboard_win::{Clipboard, formats, raw};

use super::dib;
use crate::platform::Content;

const OPEN_ATTEMPTS: usize = 20;
const MAX_FORMATTING_BYTES: usize = 300_000;
const MAX_SNAPSHOT_BYTES: usize = 500_000_000;
const HTML_FORMAT: &str = "HTML Format";
const RTF_FORMAT: &str = "Rich Text Format";
const PNG_FORMAT: &str = "PNG";
// Password managers add these so clipboard tools leave their secrets alone.
const PRIVATE_FORMATS: [&str; 2] = ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore"];
const HISTORY_ALLOWED_FORMAT: &str = "CanIncludeInClipboardHistory";
// These only mean something to the program that put them there, while it still owns the clipboard.
const OWNER_ONLY_FORMATS: [&str; 2] = ["DataObject", "Ole Private Data"];
const FIRST_REGISTERED_FORMAT: u32 = 0xC000;

/// Every representation that is plain memory, so files, secrets and app-specific data survive a round trip.
pub struct Snapshot(Vec<(u32, Vec<u8>)>);

pub fn change_count() -> u32 {
    raw::seq_num().map_or(0, |number| number.get())
}

pub fn read() -> Option<Content> {
    let _clipboard = Clipboard::new_attempts(OPEN_ATTEMPTS).ok()?;
    if is_private() {
        return None;
    }
    read_text_content().or_else(read_image)
}

pub fn read_text() -> Option<String> {
    match read()? {
        Content::Text { plain, .. } => Some(plain),
        Content::Image { .. } => None,
    }
}

pub fn write(content: &Content, plain_only: bool) -> bool {
    let Ok(_clipboard) = Clipboard::new_attempts(OPEN_ATTEMPTS) else {
        return false;
    };
    if raw::empty().is_err() {
        return false;
    }
    match content {
        Content::Text { plain, rtf, html } => {
            let wrote = raw::set_string_with(plain, NoClear).is_ok();
            if !plain_only {
                write_formatting(RTF_FORMAT, rtf.as_deref());
                write_formatting(HTML_FORMAT, html.as_deref());
            }
            wrote
        }
        Content::Image { png, .. } => {
            let wrote_png = write_named(PNG_FORMAT, png);
            let wrote_bitmap =
                dib::from_png(png).is_some_and(|bitmap| raw::set_without_clear(formats::CF_DIB, &bitmap).is_ok());
            wrote_png || wrote_bitmap
        }
    }
}

/// `None` when not everything could be saved, because restoring the rest would lose part of what was copied.
pub fn snapshot() -> Option<Snapshot> {
    snapshot_within(MAX_SNAPSHOT_BYTES)
}

fn snapshot_within(mut budget: usize) -> Option<Snapshot> {
    let _clipboard = Clipboard::new_attempts(OPEN_ATTEMPTS).ok()?;
    let mut saved = Vec::new();
    for format in raw::EnumFormats::new().filter(|format| is_plain_memory(*format)) {
        let bytes = read_format(format).unwrap_or_default();
        budget = budget.checked_sub(bytes.len())?;
        saved.push((format, bytes));
    }
    Some(Snapshot(saved))
}

pub fn restore(snapshot: &Snapshot) -> bool {
    let Ok(_clipboard) = Clipboard::new_attempts(OPEN_ATTEMPTS) else {
        return false;
    };
    if raw::empty().is_err() {
        return false;
    }
    let restored = snapshot.0.iter().filter(|(format, bytes)| {
        // Marks such as the ones password managers use carry no data, which Windows would refuse.
        let bytes = if bytes.is_empty() { &[0][..] } else { bytes };
        raw::set_without_clear(*format, bytes).is_ok()
    });
    restored.count() == snapshot.0.len()
}

/// Bitmaps, metafiles and palettes are handles instead; Windows also offers bitmaps as `CF_DIB`, which is copied.
fn is_plain_memory(format: u32) -> bool {
    let is_standard = matches!(
        format,
        formats::CF_TEXT
            | formats::CF_SYLK
            | formats::CF_DIF
            | formats::CF_TIFF
            | formats::CF_OEMTEXT
            | formats::CF_DIB
            | formats::CF_RIFF
            | formats::CF_WAVE
            | formats::CF_UNICODETEXT
            | formats::CF_HDROP
            | formats::CF_LOCALE
            | formats::CF_DIBV5
    );
    let is_registered = format >= FIRST_REGISTERED_FORMAT
        && raw::format_name_big(format).is_some_and(|name| !OWNER_ONLY_FORMATS.contains(&name.as_str()));
    is_standard || is_registered
}

fn is_private() -> bool {
    let marked = PRIVATE_FORMATS.into_iter().any(is_available);
    let excluded = read_named(HISTORY_ALLOWED_FORMAT).is_some_and(|flag| flag.iter().all(|byte| *byte == 0));
    marked || excluded
}

fn read_text_content() -> Option<Content> {
    let mut plain = Vec::new();
    raw::get_string(&mut plain).ok()?;
    Some(Content::Text {
        plain: String::from_utf8_lossy(&plain).into_owned(),
        rtf: read_formatting(RTF_FORMAT),
        html: read_formatting(HTML_FORMAT),
    })
}

fn read_image() -> Option<Content> {
    let original = read_named(PNG_FORMAT).and_then(|png| {
        let (width, height) = dib::png_size(&png)?;
        Some(Content::Image { png, width, height })
    });
    original.or_else(|| {
        let png = dib::to_png(&read_format(formats::CF_DIB)?)?;
        Some(Content::Image { png: png.bytes, width: png.width, height: png.height })
    })
}

fn read_formatting(name: &str) -> Option<String> {
    let mut bytes = read_named(name)?;
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    (bytes.len() <= MAX_FORMATTING_BYTES).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

fn write_formatting(name: &str, text: Option<&str>) {
    if let Some(text) = text {
        let mut bytes = text.as_bytes().to_vec();
        bytes.push(0);
        write_named(name, &bytes);
    }
}

fn is_available(name: &str) -> bool {
    raw::register_format(name).is_some_and(|format| raw::is_format_avail(format.get()))
}

fn read_named(name: &str) -> Option<Vec<u8>> {
    read_format(raw::register_format(name)?.get())
}

fn read_format(format: u32) -> Option<Vec<u8>> {
    if !raw::is_format_avail(format) {
        return None;
    }
    let mut bytes = Vec::new();
    raw::get_vec(format, &mut bytes).ok()?;
    Some(bytes)
}

fn write_named(name: &str, bytes: &[u8]) -> bool {
    raw::register_format(name).is_some_and(|format| raw::set_without_clear(format.get(), bytes).is_ok())
}

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, MutexGuard};

    use super::*;

    static CLIPBOARD: Mutex<()> = Mutex::new(());

    fn borrow_clipboard() -> MutexGuard<'static, ()> {
        CLIPBOARD.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn text(plain: &str) -> Content {
        Content::Text { plain: plain.into(), rtf: None, html: None }
    }

    fn put(items: &[(u32, &[u8])]) {
        let items = items.iter().map(|(format, bytes)| (*format, bytes.to_vec())).collect();
        assert!(restore(&Snapshot(items)));
    }

    fn overwrite_and_restore() {
        let saved = snapshot().unwrap();
        assert!(write(&text("selected"), true));
        assert!(restore(&saved));
    }

    /// A DROPFILES header followed by the wide path and two zeros.
    fn dropped_file(path: &str) -> Vec<u8> {
        let mut bytes = Vec::new();
        for field in [20u32, 0, 0, 0, 1] {
            bytes.extend(field.to_le_bytes());
        }
        bytes.extend(path.encode_utf16().chain([0, 0]).flat_map(u16::to_le_bytes));
        bytes
    }

    #[test]
    fn copied_files_survive_a_borrowed_clipboard() {
        let _clipboard = borrow_clipboard();
        let file = dropped_file(r"C:\Windows\notepad.exe");
        put(&[(formats::CF_HDROP, &file)]);
        overwrite_and_restore();

        let _open = Clipboard::new_attempts(OPEN_ATTEMPTS).unwrap();
        assert!(read_format(formats::CF_HDROP).unwrap().starts_with(&file));
    }

    #[test]
    fn a_clipboard_too_large_to_save_whole_is_not_saved_in_part() {
        let _clipboard = borrow_clipboard();
        assert!(write(&text("a long text"), true));
        assert!(snapshot_within(8).is_none());
        assert_eq!(read(), Some(text("a long text")));
    }

    #[test]
    fn a_copied_password_survives_and_stays_marked_as_private() {
        let _clipboard = borrow_clipboard();
        let mark = raw::register_format(PRIVATE_FORMATS[0]).unwrap().get();
        let password: Vec<u8> = "hunter2\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        put(&[(formats::CF_UNICODETEXT, &password), (mark, &[])]);
        assert_eq!(read(), None);
        overwrite_and_restore();

        assert_eq!(read(), None, "the private mark must come back with the password");
        let _open = Clipboard::new_attempts(OPEN_ATTEMPTS).unwrap();
        assert!(read_format(formats::CF_UNICODETEXT).unwrap().starts_with(&password));
    }

    #[test]
    fn secrets_kept_out_of_the_windows_history_stay_out_of_this_one() {
        let _clipboard = borrow_clipboard();
        let allowed = raw::register_format(HISTORY_ALLOWED_FORMAT).unwrap().get();
        let words: Vec<u8> = "words\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
        put(&[(formats::CF_UNICODETEXT, &words), (allowed, &0u32.to_le_bytes())]);
        assert_eq!(read(), None);
        put(&[(formats::CF_UNICODETEXT, &words), (allowed, &1u32.to_le_bytes())]);
        assert_eq!(read(), Some(text("words")));
    }

    #[test]
    fn text_and_images_come_back_as_they_were_written() {
        let _clipboard = borrow_clipboard();
        let before = change_count();
        let formatted =
            Content::Text {
                plain: "Xin chào".into(), rtf: Some(r"{\rtf1 hi}".into()), html: Some("<b>hi</b>".into())
            };
        assert!(write(&formatted, false));
        assert_eq!(read(), Some(formatted.clone()));
        assert_ne!(change_count(), before);

        assert!(write(&formatted, true));
        assert_eq!(read(), Some(text("Xin chào")));

        let image = dib::sample_png();
        assert!(write(&Content::Image { png: image.clone(), width: 3, height: 2 }, false));
        assert_eq!(read(), Some(Content::Image { png: image, width: 3, height: 2 }));
    }
}
