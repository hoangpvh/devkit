#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod win;

#[cfg(target_os = "macos")]
pub use mac::*;
#[cfg(windows)]
pub use win::*;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Anchor {
    Mouse,
    /// Measured from the top-left of the primary screen.
    Text(Point),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    /// The bundle identifier on macOS, the executable's file name on Windows.
    pub bundle_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text { plain: String, rtf: Option<String>, html: Option<String> },
    Image { png: Vec<u8>, width: u32, height: u32 },
}

/// What the user does in other apps, as far as offering a translation needs to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    MouseDown { at: Point },
    MouseUp { at: Point, multi_click: bool },
    KeyDown { selects_text: bool },
    ModifiersChanged(HeldModifiers),
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeldModifiers {
    None,
    OnlyShift,
    Other,
}

pub enum SelectedText {
    Text(String),
    Empty,
    Unsupported,
}
