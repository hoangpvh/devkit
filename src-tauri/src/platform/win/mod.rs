pub mod apps;
pub mod awake;
mod dib;
pub mod focus;
mod gestures;
mod hook_thread;
pub mod input;
pub mod install;
pub mod keylock;
pub mod keys;
pub mod locale;
pub mod pasteboard;
pub mod permissions;
mod placement;
pub mod ports;
pub mod private_files;
mod process;
pub mod selection;
pub mod shortcuts;
pub mod speech;
pub mod system;
pub mod tray;
pub mod window;

use tauri::{App, Builder, Wry};

use crate::popover;

/// Windows starts a second copy when the app is opened again, where macOS reopens the running one.
pub fn configure(builder: Builder<Wry>) -> Builder<Wry> {
    builder.plugin(tauri_plugin_single_instance::init(|app, _, _| popover::open(app)))
}

pub fn prepare(_app: &mut App) {}
