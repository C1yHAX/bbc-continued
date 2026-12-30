//! The C interface for plugins in `mods`. Names and signatures must stay as they are.

use std::ffi::{CStr, c_char};
use std::slice;
use std::sync::atomic::{AtomicUsize, Ordering};

use intimacy::{bbc_pose, bbc_video, pose_event, texture_stream};
use mod_settings::switches::CValuesFn;
use mod_settings::{frame, lang, pause_entries, switches};

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_version() -> u32 {
    1
}

/// Hooks a function of the game. 0 means success.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_detour(
    target: usize,
    entry: *const u8,
    entry_length: usize,
    rip_relative: *const usize,
    rip_relative_length: usize,
    hook: usize,
    original: *mut usize,
) -> i32 {
    if target == 0 || entry.is_null() || hook == 0 || original.is_null() {
        return -1;
    }
    let next = AtomicUsize::new(0);
    let placed = unsafe {
        let rip_relative = if rip_relative.is_null() { &[] } else { slice::from_raw_parts(rip_relative, rip_relative_length) };
        bbc_runtime::detour::detour_rip(target, slice::from_raw_parts(entry, entry_length), rip_relative, hook, &next)
    };
    match placed {
        Ok(()) => {
            unsafe { original.write(next.load(Ordering::Acquire)) };
            0
        }
        Err(e) => {
            tracing::warn!("plugin hook at {target:#x}: {e}");
            -2
        }
    }
}

/// Text for a label of the game. Null removes it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_set_dynamic_label(hash: u32, text: *const u8, length: usize) {
    if text.is_null() {
        pause_entries::set_dynamic_label(hash, None);
    } else if let Some(text) = unsafe { utf8(text, length) } {
        pause_entries::set_dynamic_label(hash, Some(text));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_register_switch(
    group: *const c_char,
    key: *const c_char,
    label: *const c_char,
    help: *const c_char,
    get: extern "C" fn() -> bool,
    set: extern "C" fn(bool),
) {
    if let Some([group, key, label, help]) = unsafe { keep([group, key, label, help]) } {
        switches::register_c_switch(group, key, label, help, get, set);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_register_choice(
    group: *const c_char,
    key: *const c_char,
    label: *const c_char,
    help: *const c_char,
    values: CValuesFn,
    get: extern "C" fn() -> usize,
    set: extern "C" fn(usize),
) {
    if let Some([group, key, label, help]) = unsafe { keep([group, key, label, help]) } {
        switches::register_c_choice(group, key, label, help, values, get, set);
    }
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn bbc_sdk_register_slider(
    group: *const c_char,
    key: *const c_char,
    label: *const c_char,
    help: *const c_char,
    min: i32,
    max: i32,
    step: i32,
    suffix: *const c_char,
    has_legacy_on: bool,
    legacy_on: i32,
    get: extern "C" fn() -> i32,
    set: extern "C" fn(i32),
) {
    if let Some([group, key, label, help, suffix]) = unsafe { keep([group, key, label, help, suffix]) } {
        let legacy_on = has_legacy_on.then_some(legacy_on);
        switches::register_c_slider(group, key, label, help, min, max, step, suffix, legacy_on, get, set);
    }
}

/// 0 follows the game, 1 is Chinese, 2 is English.
#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_ui_language() -> u8 {
    lang::mode()
}

/// Translates a label and returns its length, or 0 if it stays as it is. Nothing is written if
/// `capacity` is too small.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_translate_utf8(input: *const u8, length: usize, output: *mut u8, capacity: usize) -> usize {
    if !lang::is_zh() {
        return 0;
    }
    match unsafe { utf8(input, length) } {
        Some(label) => unsafe { copy_translation(label, &lang::tr(label), output, capacity) },
        None => 0,
    }
}

unsafe fn copy_translation(label: &str, translation: &str, output: *mut u8, capacity: usize) -> usize {
    if translation == label {
        return 0;
    }
    if !output.is_null() && translation.len() <= capacity {
        unsafe { std::ptr::copy_nonoverlapping(translation.as_ptr(), output, translation.len()) };
    }
    translation.len()
}

/// Writes a line to `bbc-mods.log`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_log(text: *const u8, length: usize) {
    if let Some(text) = unsafe { utf8(text, length) } {
        tracing::info!("{text}");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_hook_enabled_v1() -> bool {
    crate::SCRIPTS_AT_START.get().copied().unwrap_or(false)
}

/// Calls `callback` once per frame on the game's script thread. 0 means success.
#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_script_frame_v1(callback: Option<frame::Callback>) -> i32 {
    match callback {
        _ if !frame::ready() => -2,
        Some(callback) if frame::subscribe(callback) => 0,
        _ => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_frame_release_v1(release: Option<frame::ReleaseFn>) -> bool {
    frame::ready() && release.is_some_and(frame::register_release)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_renderer_v1(draw: Option<bbc_video::Frame>) -> i32 {
    bbc_video::connect(draw).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_map_events_v1(listener: Option<extern "C" fn(u32, u32) -> i32>) -> i32 {
    intimacy::map_events(listener).into()
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_stream_v1(lookup: Option<texture_stream::Lookup>) -> i32 {
    intimacy::connect_textures(lookup).into()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_pose_v1(
    op: u32,
    ped: usize,
    owner: u64,
    channel: u32,
    rows: *const bbc_pose::Row,
    count: u32,
) -> i32 {
    unsafe { bbc_pose::update(op, ped, owner, channel, rows, count) }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_pose_pass_v1(listener: Option<pose_event::Listener>) -> Option<pose_event::Evaluate> {
    pose_event::register(listener)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bbc_sdk_notice_v1(op: u32, token: u32, data: *const u8) -> i32 {
    unsafe { intimacy::sdk_notice(op, token, data) }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_pause_v1(op: u32, slot: u32, generation: u32) -> i32 {
    pause_entries::pause_request(op, slot, generation)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_tile_v1(op: u32, id: u32, icon: u64) -> i32 {
    intimacy::client_tile(op, id, icon)
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_sdk_phone_v1(op: u32, argument: u32) -> i32 {
    intimacy::phone_request(op, argument)
}

/// Body Studio passes on each body part that the game loads.
#[unsafe(no_mangle)]
pub extern "C" fn bbc_contact_drawable_v1(handler: usize, category: u32, item: u32, drawable: usize) {
    intimacy::receive_drawable(handler, category, item, drawable);
}

unsafe fn utf8<'a>(text: *const u8, length: usize) -> Option<&'a str> {
    if text.is_null() || length == 0 || length > isize::MAX as usize {
        return None;
    }
    std::str::from_utf8(unsafe { slice::from_raw_parts(text, length) }).ok()
}

/// Copies that live as long as the process.
unsafe fn keep<const N: usize>(texts: [*const c_char; N]) -> Option<[&'static str; N]> {
    let mut kept = [""; N];
    for (text, kept) in texts.into_iter().zip(&mut kept) {
        if text.is_null() {
            return None;
        }
        *kept = unsafe { CStr::from_ptr(text) }.to_str().ok()?.to_owned().leak();
    }
    Some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translations_never_overrun_the_buffer() {
        let label = "模组设置";
        let mut buffer = vec![0xFF; label.len() + 1];
        let mut copy = |text, capacity| unsafe { copy_translation("Mods", text, buffer.as_mut_ptr(), capacity) };
        assert_eq!(copy("Mods", label.len()), 0);
        assert_eq!(copy(label, label.len() - 1), label.len());
        assert!(buffer.iter().all(|byte| *byte == 0xFF));
        let written = unsafe { copy_translation("Mods", label, buffer.as_mut_ptr(), label.len()) };
        assert_eq!((written, &buffer[..written], buffer[written]), (label.len(), label.as_bytes(), 0xFF));
        assert_eq!(unsafe { copy_translation("Mods", label, std::ptr::null_mut(), 0) }, label.len());
    }
}
