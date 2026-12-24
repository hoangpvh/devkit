pub mod apps;
pub mod awake;
pub mod focus;
pub mod input;
pub mod install;
pub mod keylock;
pub mod keys;
pub mod locale;
pub mod pasteboard;
pub mod permissions;
pub mod ports;
pub mod private_files;
pub mod selection;
pub mod shortcuts;
pub mod speech;
pub mod system;
pub mod tray;
pub mod window;

use tauri::{App, Builder, Wry};

pub fn configure(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}

pub fn prepare(app: &mut App) {
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    window::convert_all(app.handle());
}
