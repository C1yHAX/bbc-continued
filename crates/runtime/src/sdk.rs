//! The interface that `bbc_mods.dll` offers to the plugins in `mods`.

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::modules;

pub const HOST: &CStr = c"bbc_mods.dll";

pub type Push = extern "C" fn(list: *mut c_void, text: *const u8, length: usize);
pub type Values = extern "C" fn(list: *mut c_void, push: Push);

type Text = *const c_char;
type SetLabel = unsafe extern "C" fn(u32, *const u8, usize);
type RegisterSwitch = unsafe extern "C" fn(Text, Text, Text, Text, extern "C" fn() -> bool, extern "C" fn(bool));
type RegisterChoice = unsafe extern "C" fn(Text, Text, Text, Text, Values, extern "C" fn() -> usize, extern "C" fn(usize));
type RegisterSlider =
    unsafe extern "C" fn(Text, Text, Text, Text, i32, i32, i32, Text, bool, i32, extern "C" fn() -> i32, extern "C" fn(i32));
type Log = unsafe extern "C" fn(*const u8, usize);

struct Interface {
    set_label: SetLabel,
    register_switch: RegisterSwitch,
    register_choice: RegisterChoice,
    register_slider: RegisterSlider,
    log: Log,
}

static INTERFACE: OnceLock<Interface> = OnceLock::new();
static TLS_INDEX: AtomicU32 = AtomicU32::new(u32::MAX);

/// False if `bbc_mods.dll` is missing or too old.
pub fn init(tls_index: u32) -> bool {
    set_title_tls_index(tls_index);
    let interface = unsafe {
        (|| {
            Some(Interface {
                set_label: export(c"bbc_sdk_set_dynamic_label")?,
                register_switch: export(c"bbc_sdk_register_switch")?,
                register_choice: export(c"bbc_sdk_register_choice")?,
                register_slider: export(c"bbc_sdk_register_slider")?,
                log: export(c"bbc_sdk_log")?,
            })
        })()
    };
    interface.is_some_and(|interface| INTERFACE.set(interface).is_ok())
}

/// # Safety
/// `T` must be the function pointer type of that export.
pub unsafe fn export<T: Copy>(name: &CStr) -> Option<T> {
    unsafe { modules::export(modules::find(HOST)?, name) }
}

pub fn set_title_tls_index(index: u32) {
    TLS_INDEX.store(index, Ordering::Release);
}

/// The slot of the game's static thread data, see [`crate::title::Title`].
pub fn title_tls_index() -> Option<u32> {
    Some(TLS_INDEX.load(Ordering::Acquire)).filter(|index| *index != u32::MAX)
}

/// Text for a label of the game, or `None` to remove it.
pub fn set_dynamic_label(hash: u32, text: Option<&str>) {
    let Some(host) = INTERFACE.get() else { return };
    let (start, length) = text.map_or((std::ptr::null(), 0), |text| (text.as_ptr(), text.len()));
    unsafe { (host.set_label)(hash, start, length) };
}

pub fn log(text: &str) {
    if let Some(host) = INTERFACE.get() {
        unsafe { (host.log)(text.as_ptr(), text.len()) };
    }
}

/// An on/off switch in Mod Settings, saved in `mods.ini`.
pub fn register_switch(group: &str, key: &str, label: &str, help: &str, get: extern "C" fn() -> bool, set: extern "C" fn(bool)) {
    let (Some(host), Some([group, key, label, help])) = (INTERFACE.get(), texts([group, key, label, help])) else { return };
    unsafe { (host.register_switch)(group.as_ptr(), key.as_ptr(), label.as_ptr(), help.as_ptr(), get, set) };
}

/// A list of values in Mod Settings.
pub fn register_choice(
    group: &str,
    key: &str,
    label: &str,
    help: &str,
    values: Values,
    get: extern "C" fn() -> usize,
    set: extern "C" fn(usize),
) {
    let (Some(host), Some([group, key, label, help])) = (INTERFACE.get(), texts([group, key, label, help])) else { return };
    unsafe { (host.register_choice)(group.as_ptr(), key.as_ptr(), label.as_ptr(), help.as_ptr(), values, get, set) };
}

pub struct Slider<'a> {
    pub group: &'a str,
    pub key: &'a str,
    pub label: &'a str,
    pub help: &'a str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub suffix: &'a str,
    /// The value for "on" of a former switch with the same key.
    pub legacy_on: Option<i32>,
    pub get: extern "C" fn() -> i32,
    pub set: extern "C" fn(i32),
}

/// A number in Mod Settings, saved in `mods.ini`.
pub fn register_slider(slider: Slider) {
    let Slider { group, key, label, help, min, max, step, suffix, legacy_on, get, set } = slider;
    let (Some(host), Some([group, key, label, help, suffix])) = (INTERFACE.get(), texts([group, key, label, help, suffix]))
    else {
        return;
    };
    unsafe {
        (host.register_slider)(
            group.as_ptr(),
            key.as_ptr(),
            label.as_ptr(),
            help.as_ptr(),
            min,
            max,
            step,
            suffix.as_ptr(),
            legacy_on.is_some(),
            legacy_on.unwrap_or(0),
            get,
            set,
        )
    };
}

/// Calls `run` once per frame on the game's script thread.
pub fn on_script_frame(run: extern "C" fn()) -> bool {
    unsafe { export::<extern "C" fn(extern "C" fn()) -> i32>(c"bbc_sdk_script_frame_v1") }
        .is_some_and(|register| register(run) == 0)
}

fn texts<const N: usize>(texts: [&str; N]) -> Option<[CString; N]> {
    let texts: Vec<CString> = texts.into_iter().map(CString::new).collect::<Result<_, _>>().ok()?;
    texts.try_into().ok()
}
