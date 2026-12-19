mod apps;
mod keyboard;
mod keycodes;
mod keymap;
mod media;
mod permissions;
mod virtual_keyboard;

pub use apps::{close_app, open};
pub use keyboard::{press_combo, type_text};
pub use media::media_key;
pub use permissions::{accessibility_granted, open_accessibility_settings, request_accessibility};

pub fn app_volume(_app: &str, _change: crate::config::VolumeChange) -> Result<(), crate::actions::error::ActionError> {
    Err(crate::actions::error::ActionError::Sound("per-app volume is only implemented on Windows".into()))
}

pub fn mouse_scroll(_direction: crate::config::ScrollDirection, _amount: u8) -> Result<(), crate::actions::error::ActionError> {
    Err(crate::actions::error::ActionError::Sound("mouse scroll is only implemented on Windows".into()))
}
