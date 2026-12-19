use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
};

use crate::actions::error::ActionError;
use crate::config::ScrollDirection;

/// Standard Windows wheel detent size (`WHEEL_DELTA`).
const WHEEL_DELTA: i32 = 120;

/// Sends a mouse wheel scroll event via `SendInput`.
pub fn mouse_scroll(direction: ScrollDirection, amount: u8) -> Result<(), ActionError> {
    let ticks = i32::from(amount.max(1));
    let delta = ticks * WHEEL_DELTA;
    let (flags, mouse_data) = match direction {
        ScrollDirection::Up => (MOUSEEVENTF_WHEEL, delta as u32),
        ScrollDirection::Down => (MOUSEEVENTF_WHEEL, (-delta) as u32),
        ScrollDirection::Right => (MOUSEEVENTF_HWHEEL, delta as u32),
        ScrollDirection::Left => (MOUSEEVENTF_HWHEEL, (-delta) as u32),
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: mouse_data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
    if sent != 1 {
        return Err(ActionError::KeysRefused);
    }
    Ok(())
}
