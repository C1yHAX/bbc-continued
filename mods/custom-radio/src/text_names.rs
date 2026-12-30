use std::ffi::CString;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use bbc_runtime::detour;

use crate::native_stations::{CUSTOM_LABEL_HASH_BASE, MAX_NATIVE_STATIONS};

const RVA_RESOLVE_TEXT: usize = 0x00C3_F5D0;
const ENTRY_RESOLVE_TEXT: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28];

static ORIG_RESOLVE_TEXT: AtomicUsize = AtomicUsize::new(0);
static LOGGED: AtomicU32 = AtomicU32::new(0);
const KEY_DONOR_HASH: u32 = 0x9D0E_24FD;
#[repr(C)]
struct Entry {
    vtable: AtomicUsize,
    text: AtomicUsize,
}
unsafe impl Sync for Entry {}

static VTABLE_FNS: OnceLock<[usize; 8]> = OnceLock::new();
static ENTRIES: [Entry; MAX_NATIVE_STATIONS] =
    [const { Entry { vtable: AtomicUsize::new(0), text: AtomicUsize::new(0) } }; MAX_NATIVE_STATIONS];
static NAMES: Mutex<Vec<CString>> = Mutex::new(Vec::new());

unsafe extern "win64" fn v_noop(_this: usize) -> usize {
    0
}

unsafe extern "win64" fn v_get(this: usize, _flags: u32, buf: usize) -> bool {
    let text = unsafe { (*(this as *const Entry)).text.load(Ordering::Acquire) };
    if text == 0 || buf < 0x10000 {
        return false;
    }
    unsafe { ((buf + 0x18) as *mut usize).write(text) };
    true
}

fn vtable() -> usize {
    let tbl = VTABLE_FNS.get_or_init(|| {
        let mut fns = [v_noop as *const () as usize; 8];
        fns[1] = v_get as *const () as usize;
        fns
    });
    (tbl as *const [usize; 8]) as usize
}

pub fn set_name(idx: usize, name: &str) {
    if idx >= MAX_NATIVE_STATIONS {
        return;
    }
    let Ok(c) = CString::new(name.replace('\0', "")) else { return };
    let ptr = c.as_ptr() as usize;
    NAMES.lock().unwrap_or_else(|e| e.into_inner()).push(c);
    ENTRIES[idx].text.store(ptr, Ordering::Release);
}

unsafe extern "win64" fn hook_resolve_text(key: usize, hash: u32, r: usize) -> usize {
    let idx = hash.wrapping_sub(CUSTOM_LABEL_HASH_BASE) as usize;
    if idx < MAX_NATIVE_STATIONS && ENTRIES[idx].text.load(Ordering::Acquire) != 0 {
        ENTRIES[idx].vtable.store(vtable(), Ordering::Release);
        let e = &ENTRIES[idx] as *const Entry;
        {
            type Orig = unsafe extern "win64" fn(usize, u32, usize) -> usize;
            let orig: Orig = unsafe { std::mem::transmute(ORIG_RESOLVE_TEXT.load(Ordering::Acquire)) };
            let _ = unsafe { orig(key, KEY_DONOR_HASH, r) };
        }
        if LOGGED.fetch_add(1, Ordering::Relaxed) < 3 {
            tracing::info!("custom-radio text: station name {hash:#x} served to the radio menu");
        }
        return e as usize;
    }
    type Orig = unsafe extern "win64" fn(usize, u32, usize) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_RESOLVE_TEXT.load(Ordering::Acquire)) };
    unsafe { orig(key, hash, r) }
}

pub fn install(base: usize) -> bool {
    let hook = hook_resolve_text as *const () as usize;
    unsafe { detour::install("station names", base + RVA_RESOLVE_TEXT, ENTRY_RESOLVE_TEXT, hook, &ORIG_RESOLVE_TEXT) }
}
