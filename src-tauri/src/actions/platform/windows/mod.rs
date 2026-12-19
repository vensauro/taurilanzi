mod app_volume;
mod apps;
mod brightness;
mod keyboard;
mod media;
mod mouse;
mod scancodes;

pub use app_volume::app_volume;
pub use apps::{close_app, open};
pub use keyboard::{press_combo, type_text};
pub use media::media_key;
pub use mouse::mouse_scroll;

use crate::actions::error::ActionError;

/// Windows lets any app send keystrokes, except to apps running as administrator.
pub fn accessibility_granted() -> bool {
    true
}

pub fn request_accessibility() {}

pub fn open_accessibility_settings() -> Result<(), ActionError> {
    Ok(())
}
