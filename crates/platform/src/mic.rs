//! All microphones at once: whether they are muted, and muting or unmuting every one of them, as for a meeting.
//! Call from a thread with COM, such as one from `util::thread`.
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

fn volumes() -> Vec<IAudioEndpointVolume> {
    unsafe {
        let Ok(e) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return vec![] };
        let Ok(all) = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) else { return vec![] };
        (0..all.GetCount().unwrap_or(0)).filter_map(|i| all.Item(i).ok()).filter_map(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()).collect()
    }
}

/// Whether every microphone is muted; `None` when there is none.
pub fn muted() -> Option<bool> {
    let all = volumes();
    (!all.is_empty()).then(|| all.iter().all(|v| unsafe { v.GetMute() }.is_ok_and(|m| m.as_bool())))
}

/// Mutes or unmutes every microphone, and says how they are afterwards.
pub fn set(mute: bool) -> Option<bool> {
    for v in volumes() {
        unsafe {
            let _ = v.SetMute(mute, std::ptr::null());
        }
    }
    muted()
}
