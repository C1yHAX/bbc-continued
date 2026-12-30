use std::ffi::CString;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock;
use bbc_runtime::detour::{self, is_function};
use bbc_runtime::memory::read;

const RVA_FEED_POST_HELP: usize = 0x0225_CB60;
const ENTRY_FEED_POST_HELP: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0x48, 0x89, 0xD7, 0x44, 0x8B, 0x42, 0x58];
const RVA_HELP_ITEM_CTOR: usize = 0x0237_EA50;
const ENTRY_HELP_ITEM_CTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xBA, 0x04, 0x00, 0x00, 0x00, 0x48, 0x89, 0xCE];
const HELP_ITEM_KIND: u32 = 0xEDE1_1BCF;
const RVA_FEED_DISMISS: usize = 0x0225_D290;
const ENTRY_FEED_DISMISS: &[u8] =
    &[0x48, 0x83, 0xEC, 0x38, 0x48, 0x8D, 0x44, 0x24, 0x20, 0x48, 0x81, 0xC1, 0x18, 0x14, 0x00, 0x00];
const CHANNEL_HELP: u32 = 4;
const RVA_FEED_GUARD: usize = 0x074F_6B00;
const RVA_FEED_OBJ_PTR: usize = 0x078A_EF28;

const GAME_WAIT_MAX_MS: u64 = 15_000;

static BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_POST: AtomicUsize = AtomicUsize::new(0);
static ORIG_DISMISS: AtomicUsize = AtomicUsize::new(0);
static OUR_POST: AtomicBool = AtomicBool::new(false);
static GAME_HANDLE: AtomicU32 = AtomicU32::new(0);
static GAME_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static ENTRY_OK: AtomicU8 = AtomicU8::new(0);
pub enum Msg {
    Text(crate::lang::Text),
    Volume(u8),
    Raw(String),
}

impl Msg {
    fn text(&self) -> String {
        use crate::lang::{Text, t};
        match self {
            Msg::Text(k) => t(*k).to_string(),
            Msg::Volume(v) => format!("{}{v}%", t(Text::VolumePrefix)),
            Msg::Raw(s) => s.clone(),
        }
    }
}

static PENDING: Mutex<Option<(Msg, f32, bool)>> = Mutex::new(None);
static SHOWN: Mutex<Option<(u32, u64, bool, CString)>> = Mutex::new(None);

pub fn install(base: usize) {
    BASE.store(base, Ordering::Release);
    let ok = is_function(base + RVA_FEED_POST_HELP, ENTRY_FEED_POST_HELP)
        && is_function(base + RVA_HELP_ITEM_CTOR, ENTRY_HELP_ITEM_CTOR)
        && is_function(base + RVA_FEED_DISMISS, ENTRY_FEED_DISMISS);
    ENTRY_OK.store(if ok { 1 } else { 2 }, Ordering::Release);
    if !ok {
        tracing::warn!("no messages in the game: help text functions not found");
        return;
    }
    let (post, dismiss) = (hook_post as *const () as usize, hook_dismiss as *const () as usize);
    unsafe {
        detour::install("help texts", base + RVA_FEED_POST_HELP, ENTRY_FEED_POST_HELP, post, &ORIG_POST);
        detour::install("help text end", base + RVA_FEED_DISMISS, ENTRY_FEED_DISMISS, dismiss, &ORIG_DISMISS);
    }
}

unsafe extern "system" fn hook_post(feed: usize, item: *const u8) -> u32 {
    let orig: unsafe extern "system" fn(usize, *const u8) -> u32 =
        unsafe { std::mem::transmute(ORIG_POST.load(Ordering::Acquire)) };
    let handle = unsafe { orig(feed, item) };
    if !OUR_POST.load(Ordering::Acquire) && handle != 0 {
        let ms = unsafe { std::ptr::read_unaligned(item.add(0x4C) as *const f32) };
        let ms = if ms.is_finite() && ms > 0.0 { (ms as u64).min(GAME_WAIT_MAX_MS) } else { GAME_WAIT_MAX_MS };
        GAME_UNTIL_MS.store(clock::ms() + ms, Ordering::Release);
        GAME_HANDLE.store(handle, Ordering::Release);
        if let Some(s) = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            s.0 = 0;
            s.1 = 0;
        }
    }
    handle
}

unsafe extern "system" fn hook_dismiss(feed: usize, channel: u32, handle: u32) {
    let orig: unsafe extern "system" fn(usize, u32, u32) = unsafe { std::mem::transmute(ORIG_DISMISS.load(Ordering::Acquire)) };
    unsafe { orig(feed, channel, handle) };
    if channel == CHANNEL_HELP && handle != 0 {
        let _ = GAME_HANDLE.compare_exchange(handle, 0, Ordering::AcqRel, Ordering::Relaxed);
    }
}

fn game_text_showing(now: u64) -> bool {
    GAME_HANDLE.load(Ordering::Acquire) != 0 && now < GAME_UNTIL_MS.load(Ordering::Acquire)
}

pub fn request(msg: Msg, duration_secs: f32) {
    queue(msg, duration_secs, false);
}

pub fn request_minor(msg: Msg, duration_secs: f32) {
    queue(msg, duration_secs, true);
}

fn queue(msg: Msg, duration_secs: f32, minor: bool) {
    let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if minor && p.as_ref().is_some_and(|q| !q.2) {
        return;
    }
    *p = Some((msg, duration_secs, minor));
}

pub fn post_pending() {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let now = clock::ms();
    let (expired, major_showing) = SHOWN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map_or((false, false), |s| (s.0 != 0 && now >= s.1, now < s.1 && !s.2));
    let pending = {
        let mut p = PENDING.lock().unwrap_or_else(|e| e.into_inner());
        if game_text_showing(now) || (p.as_ref().is_some_and(|q| q.2) && major_showing) { None } else { p.take() }
    };
    if !expired && pending.is_none() {
        return;
    }
    if ENTRY_OK.load(Ordering::Acquire) != 1 {
        return;
    }
    let Some(guard) = read::<i32>(base + RVA_FEED_GUARD) else { return };
    let feed = read::<usize>(base + RVA_FEED_OBJ_PTR).unwrap_or(0);
    if (guard.wrapping_add(1) & !1) == 0 || !(0x10000..0x7FFF_FFFF_FFFF).contains(&feed) {
        if let Some(p) = pending {
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
        }
        return;
    }
    let shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some((handle, ..)) = shown.as_ref().filter(|s| s.0 != 0) {
        let handle = *handle;
        let dismiss: unsafe extern "system" fn(usize, u32, u32) = unsafe { std::mem::transmute(base + RVA_FEED_DISMISS) };
        unsafe { dismiss(feed, CHANNEL_HELP, handle) };
    }
    let Some((msg, secs, minor)) = pending else {
        if shown.as_ref().is_some_and(|s| s.0 == 0) {
            *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = shown;
        }
        return;
    };
    let Ok(text) = CString::new(msg.text().replace('\0', "")) else { return };
    #[repr(C, align(16))]
    struct HelpItem {
        raw: [u8; 0x80],
    }
    let mut item = HelpItem { raw: [0u8; 0x80] };
    let handle: u32;
    unsafe {
        let p = item.raw.as_mut_ptr();
        let ctor: unsafe extern "system" fn(*mut u8) -> *mut u8 = std::mem::transmute(base + RVA_HELP_ITEM_CTOR);
        ctor(p);
        std::ptr::write_unaligned(p.add(0x34) as *mut u32, HELP_ITEM_KIND);
        std::ptr::write_unaligned(p.add(0x4C) as *mut f32, secs.clamp(1.5, 15.0) * 1000.0);
        std::ptr::write_unaligned(p.add(0x60) as *mut *const i8, text.as_ptr());
        let post: unsafe extern "system" fn(usize, *const HelpItem) -> u32 = std::mem::transmute(base + RVA_FEED_POST_HELP);
        OUR_POST.store(true, Ordering::Release);
        handle = post(feed, &item);
        OUR_POST.store(false, Ordering::Release);
    }
    tracing::info!("custom-radio feed: help text #{handle} [{}]", text.to_string_lossy());
    let until = now + (secs.clamp(1.5, 15.0) * 1000.0) as u64;
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some((handle, until, minor, text));
}
