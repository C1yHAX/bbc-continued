//! Mouse movement and wheel for the scene camera, read along with the starter.

use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

use bbc_runtime::{memory, modules};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRegisteredRawInputDevices, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RID_INPUT, RIDEV_INPUTSINK, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG, RI_MOUSE_WHEEL, RegisterClassW, WM_INPUT,
    WNDCLASSW,
};
use windows_sys::w;

const DEVICE: u32 = size_of::<RAWINPUTDEVICE>() as u32;
const HEADER: u32 = size_of::<RAWINPUTHEADER>() as u32;
const PACKET: usize = size_of::<RAWINPUT>();
const DESKTOP: u16 = 1;
const MOUSE: u16 = 2;

static LISTENING: AtomicBool = AtomicBool::new(false);
static CAPTURING: AtomicBool = AtomicBool::new(false);
static MOVED_X: AtomicI32 = AtomicI32::new(0);
static MOVED_Y: AtomicI32 = AtomicI32::new(0);
static TURNED: AtomicI32 = AtomicI32::new(0);
static TURNED_FOR_KEYS: AtomicI32 = AtomicI32::new(0);
static USED: AtomicBool = AtomicBool::new(false);
static GET_DATA: AtomicUsize = AtomicUsize::new(0);
static GET_BUFFER: AtomicUsize = AtomicUsize::new(0);

/// The mouse has only one reader per process. If the starter is that reader this reads along,
/// otherwise it opens its own invisible window.
pub fn listen() {
    if LISTENING.swap(true, Ordering::AcqRel) {
        return;
    }
    if !starter_reads_mouse() {
        std::thread::spawn(|| unsafe { own_window() });
    } else if !read_along() {
        tracing::warn!("intimacy: the starter's mouse input is out of reach, the scene camera needs a controller");
    }
}

/// Starts or stops counting for the camera.
pub fn set_capture(on: bool) {
    if !(CAPTURING.swap(on, Ordering::Relaxed) && on) {
        take_deltas();
    }
}

/// Movement and wheel since the last call.
pub fn take_deltas() -> (i32, i32, i32) {
    let take = |count: &AtomicI32| count.swap(0, Ordering::Relaxed);
    (take(&MOVED_X), take(&MOVED_Y), take(&TURNED))
}

pub fn take_bind_wheel() -> i32 {
    TURNED_FOR_KEYS.swap(0, Ordering::Relaxed)
}

pub fn take_mouse_activity() -> bool {
    USED.swap(false, Ordering::Relaxed)
}

fn starter_reads_mouse() -> bool {
    let mut devices: [RAWINPUTDEVICE; 32] = unsafe { std::mem::zeroed() };
    let mut room = devices.len() as u32;
    let count = unsafe { GetRegisteredRawInputDevices(devices.as_mut_ptr(), &mut room, DEVICE) } as usize;
    devices.iter().take(count).any(|device| (device.usUsagePage, device.usUsage) == (DESKTOP, MOUSE))
}

fn read_along() -> bool {
    let hooks = [
        (c"GetRawInputData", on_data as *const () as usize, &GET_DATA),
        (c"GetRawInputBuffer", on_buffer as *const () as usize, &GET_BUFFER),
    ];
    let own = modules::own_path();
    let mut found = false;
    for module in modules::all().into_iter().filter(|module| modules::path(*module) != own) {
        for (name, hook, original) in hooks {
            for slot in modules::imports(module, name) {
                let function = memory::read(slot).unwrap_or(0);
                let first = original.compare_exchange(0, function, Ordering::AcqRel, Ordering::Acquire).is_ok();
                if first || original.load(Ordering::Acquire) == function {
                    found |= unsafe { memory::patch(slot, &hook.to_le_bytes()) }.is_ok();
                }
            }
        }
    }
    found
}

unsafe extern "system" fn on_data(input: HRAWINPUT, command: u32, data: *mut c_void, size: *mut u32, header: u32) -> u32 {
    type Get = unsafe extern "system" fn(HRAWINPUT, u32, *mut c_void, *mut u32, u32) -> u32;
    let get: Get = unsafe { std::mem::transmute(GET_DATA.load(Ordering::Acquire)) };
    let length = unsafe { get(input, command, data, size, header) };
    if command == RID_INPUT && !data.is_null() && length != u32::MAX && length as usize >= PACKET {
        count(&unsafe { data.cast::<RAWINPUT>().read_unaligned() });
    }
    length
}

unsafe extern "system" fn on_buffer(data: *mut RAWINPUT, size: *mut u32, header: u32) -> u32 {
    type Get = unsafe extern "system" fn(*mut RAWINPUT, *mut u32, u32) -> u32;
    let get: Get = unsafe { std::mem::transmute(GET_BUFFER.load(Ordering::Acquire)) };
    let packets = unsafe { get(data, size, header) };
    if !data.is_null() && packets != u32::MAX {
        let mut at = data.cast::<u8>();
        for _ in 0..packets {
            let header = unsafe { at.cast::<RAWINPUTHEADER>().read_unaligned() };
            if header.dwType == RIM_TYPEMOUSE {
                count(&unsafe { at.cast::<RAWINPUT>().read_unaligned() });
            }
            at = unsafe { at.add((header.dwSize as usize).next_multiple_of(8)) };
        }
    }
    packets
}

fn count(input: &RAWINPUT) {
    if input.header.dwType != RIM_TYPEMOUSE {
        return;
    }
    let mouse = unsafe { input.data.mouse };
    let buttons = unsafe { mouse.Anonymous.Anonymous };
    let has_turned = u32::from(buttons.usButtonFlags) & RI_MOUSE_WHEEL != 0;
    let turned = if has_turned { i32::from(buttons.usButtonData as i16) } else { 0 };
    if mouse.lLastX != 0 || mouse.lLastY != 0 || buttons.usButtonFlags != 0 {
        USED.store(true, Ordering::Relaxed);
    }
    TURNED_FOR_KEYS.fetch_add(turned, Ordering::Relaxed);
    if !CAPTURING.load(Ordering::Relaxed) {
        return;
    }
    TURNED.fetch_add(turned, Ordering::Relaxed);
    if mouse.usFlags & MOUSE_MOVE_ABSOLUTE == 0 {
        MOVED_X.fetch_add(mouse.lLastX, Ordering::Relaxed);
        MOVED_Y.fetch_add(mouse.lLastY, Ordering::Relaxed);
    }
}

unsafe fn own_window() {
    let class = WNDCLASSW { lpfnWndProc: Some(on_message), lpszClassName: w!("BBC mouse"), ..unsafe { std::mem::zeroed() } };
    unsafe {
        RegisterClassW(&class);
        let (none, nobody) = (ptr::null_mut(), ptr::null_mut());
        let window = CreateWindowExW(0, class.lpszClassName, ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, none, nobody, ptr::null());
        let device = RAWINPUTDEVICE { usUsagePage: DESKTOP, usUsage: MOUSE, dwFlags: RIDEV_INPUTSINK, hwndTarget: window };
        if window.is_null() || RegisterRawInputDevices(&device, 1, DEVICE) == 0 {
            tracing::warn!("intimacy: no mouse input: {}", std::io::Error::last_os_error());
            return;
        }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_INPUT {
        let mut input: RAWINPUT = unsafe { std::mem::zeroed() };
        let mut size = PACKET as u32;
        let length = unsafe { GetRawInputData(l as HRAWINPUT, RID_INPUT, (&raw mut input).cast(), &mut size, HEADER) };
        if length as usize == PACKET {
            count(&input);
        }
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(x: i32, wheel: i16) -> RAWINPUT {
        let mut input: RAWINPUT = unsafe { std::mem::zeroed() };
        input.header.dwType = RIM_TYPEMOUSE;
        input.header.dwSize = PACKET as u32;
        input.data.mouse.lLastX = x;
        input.data.mouse.Anonymous.Anonymous.usButtonFlags = if wheel == 0 { 0 } else { RI_MOUSE_WHEEL as u16 };
        input.data.mouse.Anonymous.Anonymous.usButtonData = wheel as u16;
        input
    }

    unsafe extern "system" fn two_packets(data: *mut RAWINPUT, _: *mut u32, _: u32) -> u32 {
        unsafe {
            data.write(packet(5, 0));
            data.add(1).write(packet(-2, -120));
        }
        2
    }

    #[test]
    fn packets_are_counted_while_capturing() {
        assert_eq!(PACKET, 48);
        GET_BUFFER.store(two_packets as *const () as usize, Ordering::Release);
        let mut buffer: [RAWINPUT; 2] = unsafe { std::mem::zeroed() };
        let mut read = || unsafe { on_buffer(buffer.as_mut_ptr(), ptr::null_mut(), HEADER) };
        assert_eq!(read(), 2);
        assert_eq!((take_deltas(), take_bind_wheel(), take_mouse_activity()), ((0, 0, 0), -120, true));
        set_capture(true);
        read();
        assert_eq!(take_deltas(), (3, 0, -120));
        read();
        set_capture(false);
        assert_eq!((take_deltas(), take_bind_wheel()), ((0, 0, 0), -240));
    }
}
