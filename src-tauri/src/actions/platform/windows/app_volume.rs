use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::core::{Interface, PWSTR};

use crate::actions::error::ActionError;
use crate::config::VolumeChange;

/// Adjusts or toggles mute on every active audio session belonging to `app`
/// (matched case-insensitively by executable filename or stem, e.g. `"discord.exe"` or `"discord"`).
pub fn app_volume(app: &str, change: VolumeChange) -> Result<(), ActionError> {
    let target = normalize_app_name(app);
    if target.is_empty() {
        return Err(ActionError::NotFound(app.to_string()));
    }

    unsafe {
        let com_init = CoInitializeEx(None, COINIT_MULTITHREADED);
        let needs_uninit = com_init.is_ok();
        let result = apply_app_volume(&target, change);
        if needs_uninit {
            CoUninitialize();
        }
        result
    }
}

fn normalize_app_name(raw: &str) -> String {
    let name = Path::new(raw.trim())
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(raw.trim())
        .to_ascii_lowercase();
    name.strip_suffix(".exe").unwrap_or(&name).to_string()
}

unsafe fn process_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()? };
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
    };
    let _ = unsafe { CloseHandle(handle) };
    ok.ok()?;
    let path = OsString::from_wide(&buf[..len as usize]).to_string_lossy().into_owned();
    Some(normalize_app_name(&path))
}

unsafe fn apply_app_volume(target: &str, change: VolumeChange) -> Result<(), ActionError> {
    let enumerator: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
            .map_err(|e| ActionError::Sound(format!("audio enumerator failed: {e}")))?;
    let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }
        .map_err(|e| ActionError::Sound(format!("no default output device: {e}")))?;
    let manager: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None) }
        .map_err(|e| ActionError::Sound(format!("audio session manager failed: {e}")))?;
    let sessions = unsafe { manager.GetSessionEnumerator() }
        .map_err(|e| ActionError::Sound(format!("session enumerator failed: {e}")))?;
    let count = unsafe { sessions.GetCount() }
        .map_err(|e| ActionError::Sound(format!("session count failed: {e}")))?;

    let mut matched = 0usize;
    for i in 0..count {
        let Ok(control) = (unsafe { sessions.GetSession(i) }) else {
            continue;
        };
        let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
            continue;
        };
        let Ok(pid) = (unsafe { control2.GetProcessId() }) else {
            continue;
        };
        let Some(name) = (unsafe { process_name(pid) }) else {
            continue;
        };
        if name != target {
            continue;
        }
        let Ok(vol) = control.cast::<ISimpleAudioVolume>() else {
            continue;
        };
        match change {
            VolumeChange::Step { step } => {
                let current = unsafe { vol.GetMasterVolume() }
                    .map_err(|e| ActionError::Sound(format!("get volume failed: {e}")))?;
                let next = (current + f32::from(step) / 100.0).clamp(0.0, 1.0);
                unsafe { vol.SetMasterVolume(next, std::ptr::null()) }
                    .map_err(|e| ActionError::Sound(format!("set volume failed: {e}")))?;
                if step > 0 && unsafe { vol.GetMute().unwrap_or_default().as_bool() } {
                    let _ = unsafe { vol.SetMute(false, std::ptr::null()) };
                }
            }
            VolumeChange::Set { level } => {
                let next = (f32::from(level) / 100.0).clamp(0.0, 1.0);
                unsafe { vol.SetMasterVolume(next, std::ptr::null()) }
                    .map_err(|e| ActionError::Sound(format!("set volume failed: {e}")))?;
            }
            VolumeChange::MuteToggle => {
                let muted = unsafe { vol.GetMute() }
                    .map_err(|e| ActionError::Sound(format!("get mute failed: {e}")))?
                    .as_bool();
                unsafe { vol.SetMute(!muted, std::ptr::null()) }
                    .map_err(|e| ActionError::Sound(format!("set mute failed: {e}")))?;
            }
        }
        matched += 1;
    }

    if matched == 0 {
        return Err(ActionError::NotFound(format!("audio session for {target}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_app_names() {
        assert_eq!(normalize_app_name("Discord.exe"), "discord");
        assert_eq!(normalize_app_name("spotify"), "spotify");
        assert_eq!(
            normalize_app_name(r"C:\Program Files\App\MyApp.EXE"),
            "myapp"
        );
    }
}
