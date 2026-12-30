//! Takes the place of `xinput1_4.dll` in ports without a mod loader: passes every call on to
//! Windows and starts the DLLs in `mods` right before the game.

use std::ffi::{CStr, c_void};
use std::sync::OnceLock;

use bbc_runtime::title::{self, Title};
use bbc_runtime::{folders, logging, modules, plugins};
use windows_sys::Win32::Foundation::ERROR_DEVICE_NOT_CONNECTED;
use windows_sys::Win32::System::LibraryLoader::GetProcAddress;

type Function = unsafe extern "system" fn(usize, usize, usize, usize, usize) -> u32;

/// `name` is a text or, below 0x10000, a number.
fn system_function(name: *const u8) -> Option<Function> {
    static SYSTEM: OnceLock<Option<usize>> = OnceLock::new();
    let library = SYSTEM.get_or_init(|| modules::load_from_windows("xinput1_4.dll").map(|library| library as usize));
    let function = unsafe { GetProcAddress((*library)? as _, name) }?;
    Some(unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, Function>(function) })
}

const fn name(name: &CStr) -> *const u8 {
    name.as_ptr().cast()
}

const fn number(number: usize) -> *const u8 {
    std::ptr::without_provenance(number)
}

macro_rules! forward {
    ($($function:ident => $system:expr;)*) => {$(
        #[unsafe(no_mangle)]
        unsafe extern "system" fn $function(a: usize, b: usize, c: usize, d: usize, e: usize) -> u32 {
            static SYSTEM: OnceLock<Option<Function>> = OnceLock::new();
            match SYSTEM.get_or_init(|| system_function($system)) {
                Some(function) => unsafe { function(a, b, c, d, e) },
                None => ERROR_DEVICE_NOT_CONNECTED,
            }
        }
    )*};
}

forward! {
    proxy_xinput_get_state => name(c"XInputGetState");
    proxy_xinput_set_state => name(c"XInputSetState");
    proxy_xinput_get_capabilities => name(c"XInputGetCapabilities");
    proxy_xinput_enable => name(c"XInputEnable");
    proxy_xinput_get_battery_information => name(c"XInputGetBatteryInformation");
    proxy_xinput_get_keystroke => name(c"XInputGetKeystroke");
    proxy_xinput_get_audio_device_ids => name(c"XInputGetAudioDeviceIds");
    proxy_ord_100 => number(100);
    proxy_ord_101 => number(101);
    proxy_ord_102 => number(102);
    proxy_ord_103 => number(103);
    proxy_ord_104 => number(104);
    proxy_ord_108 => number(108);
    proxy_ord_109 => number(109);
}

/// Tells `bbc_mods.dll` that it gets started.
#[unsafe(no_mangle)]
extern "C" fn bbc_loader_active() -> u32 {
    1
}

fn start(title: Title) {
    logging::to_file("bbc-loader.log");
    if title.has_built_in_mods() {
        return tracing::warn!("this port has BBC Mods built in, nothing loaded");
    }
    if modules::find(c"bbc_mods.dll").is_some() {
        return tracing::warn!("this port loads the mods itself, xinput1_4.dll is not needed");
    }
    let Some(mods) = modules::load(&folders::root().join("mods").join("bbc_mods.dll")) else {
        return tracing::error!("bbc_mods.dll not loaded: {}", std::io::Error::last_os_error());
    };
    if let Some(init) = unsafe { modules::export::<extern "C" fn(usize, u32)>(mods, c"bbc_mod_init") } {
        init(title.base, title.tls_index);
    }
    plugins::start(plugins::installed(), title);
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(_: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    const PROCESS_ATTACH: u32 = 1;
    if reason == PROCESS_ATTACH {
        title::on_start(start);
    }
    1
}
