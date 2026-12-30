use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::detour::{self, is_function};
use bbc_runtime::memory::read;
use bbc_runtime::{sdk, thread};

use crate::audio::NowPlaying;

pub const WHEEL_ROOT_HASH: u32 = 0xAAE9_639C;
pub const WHEEL_CTRL_HASH: u32 = 0xD00D_4C5F;
const WHEEL_RADIO_LIST_HASH: u32 = 0xF0A8_4036;

const RVA_UI_REFRESH_FIELD: usize = 0x044D_1200;
const RVA_GET_MAX_POOL: usize = 0x0230_1D90;
const ENTRY_GET_MAX_POOL: &[u8] = &[0x8B, 0x81, 0x10, 0x02, 0x00, 0x00];
const ENTRY_UI_REFRESH_FIELD: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89];

const RVA_UI_EVENT: usize = 0x056B_6B10;
const ENTRY_UI_EVENT: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53];
const RVA_UI_REPLY: usize = 0x0230_C540;
const ENTRY_UI_REPLY: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];
const R_SONG_TITLE: usize = 0x0B8;
const R_ARTIST_NAME: usize = 0x0BC;
const R_AUDIO_ENABLED: usize = 0x0C0;
const R_NAME_WITH_BAR: usize = 0x0E1;
const R_PLAYBACK_BAR_VIS: usize = 0x0E2;
const R_SKIP_AVAIL: usize = 0x0E3;
const R_TIME_PLAYED: usize = 0x0E4;
const R_TIME_REMAINING: usize = 0x0E8;
const R_PLAYBACK_NORM: usize = 0x0EC;
const R_FOCUSED_TRAY: usize = 0x100;
const R_SET_FOCUSED: usize = 0x110;
const R_SET_COUNT: usize = 0x114;
const R_ITEM_COUNTER: usize = 0x118;
const R_QUICK_LEFT: usize = 0x190;
const R_QUICK_RIGHT: usize = 0x1A0;
const ROOT_SIZE: usize = 0x1B0;

pub const TXT_RADIO_SONG_A: u32 = 0xBEBE_2001;
pub const TXT_RADIO_SONG_B: u32 = 0xBEBE_2011;
pub const TXT_RADIO_ARTIST_A: u32 = 0xBEBE_2002;
pub const TXT_RADIO_ARTIST_B: u32 = 0xBEBE_2012;

static BASE: AtomicUsize = AtomicUsize::new(0);
static HAVE_REFRESH_FIELD: AtomicBool = AtomicBool::new(false);

#[unsafe(no_mangle)]
static CR_ORIG_UI_EVENT: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
static CR_ORIG_UI_REPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_MAX_POOL: AtomicUsize = AtomicUsize::new(0);
static LOGGED_POOL_EXPAND: AtomicBool = AtomicBool::new(false);

static AUDIO_MENU_OPEN: AtomicBool = AtomicBool::new(false);
static AUDIO_MENU_SEEN_MS: AtomicU64 = AtomicU64::new(0);
static AUDIO_MENU_CLOSED_MS: AtomicU64 = AtomicU64::new(0);
static LAST_SET_FOCUSED: AtomicI32 = AtomicI32::new(-1);
static LAST_ROOT: AtomicUsize = AtomicUsize::new(0);
static LAST_ROOT_MS: AtomicU64 = AtomicU64::new(0);
static WHEEL_CTX: AtomicUsize = AtomicUsize::new(0);
static WHEEL_TID: AtomicU32 = AtomicU32::new(0);
static NEED_REDRAW: AtomicBool = AtomicBool::new(false);
static LAST_TRAY_IDX: AtomicI32 = AtomicI32::new(-1);
static SEEN_STOCK_COUNT: AtomicI32 = AtomicI32::new(0);
static OVERRIDDEN: AtomicBool = AtomicBool::new(false);
static SONG_HASH: AtomicU32 = AtomicU32::new(TXT_RADIO_SONG_A);
static SHOWN_SONG_HASH: AtomicU32 = AtomicU32::new(0);
static LINES_LANG: AtomicU32 = AtomicU32::new(0);
static SHOWN_ARTIST_HASH: AtomicU32 = AtomicU32::new(0);
static ARTIST_HASH: AtomicU32 = AtomicU32::new(TXT_RADIO_ARTIST_A);
static LOGGED_ROOT: AtomicBool = AtomicBool::new(false);
static LOGGED_APPLIED: AtomicBool = AtomicBool::new(false);
static LAST_LABELS: std::sync::Mutex<(String, String)> = std::sync::Mutex::new((String::new(), String::new()));

thread_local! {
    static IN_OUR_REFRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PREV_ROOT_FIELDS: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0; 2]) };
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
}

unsafe extern "C" {
    fn cr_ui_event_stub();
    fn cr_ui_reply_stub();
}

std::arch::global_asm!(
    ".p2align 4",
    ".globl cr_ui_event_stub",
    "cr_ui_event_stub:",
    "push rcx", "push rdx", "push r8", "push r9", "push rax", "push r10", "push r11",
    "sub rsp, 0x60",
    "movups [rsp + 0x20], xmm0", "movups [rsp + 0x30], xmm1",
    "movups [rsp + 0x40], xmm2", "movups [rsp + 0x50], xmm3",
    "xor ecx, ecx",
    "call {ui_cb}",
    "movups xmm0, [rsp + 0x20]", "movups xmm1, [rsp + 0x30]",
    "movups xmm2, [rsp + 0x40]", "movups xmm3, [rsp + 0x50]",
    "add rsp, 0x60",
    "pop r11", "pop r10", "pop rax", "pop r9", "pop r8", "pop rdx", "pop rcx",
    "jmp qword ptr [rip + CR_ORIG_UI_EVENT]",

    ".p2align 4",
    ".globl cr_ui_reply_stub",
    "cr_ui_reply_stub:",
    "push rcx", "push rdx", "push r8", "push r9", "push rax", "push r10", "push r11",
    "sub rsp, 0x60",
    "movups [rsp + 0x20], xmm0", "movups [rsp + 0x30], xmm1",
    "movups [rsp + 0x40], xmm2", "movups [rsp + 0x50], xmm3",
    "mov ecx, 1",
    "call {ui_cb}",
    "movups xmm0, [rsp + 0x20]", "movups xmm1, [rsp + 0x30]",
    "movups xmm2, [rsp + 0x40]", "movups xmm3, [rsp + 0x50]",
    "add rsp, 0x60",
    "pop r11", "pop r10", "pop rax", "pop r9", "pop r8", "pop rdx", "pop rcx",
    "jmp qword ptr [rip + CR_ORIG_UI_REPLY]",

    ui_cb = sym cr_ui_callback,
);

extern "C" fn cr_ui_callback(is_object: u32, rdx: usize, r8: usize) {
    let Some(root_hash) = read::<u32>(rdx) else {
        return;
    };
    let is_obj = is_object != 0;
    if root_hash == WHEEL_ROOT_HASH {
        on_wheel_refresh(is_obj, r8);
    } else if root_hash == WHEEL_CTRL_HASH {
        on_controller_refresh(is_obj, r8);
    }
}

extern "C" fn cr_tick_callback() {
    crate::radio::tick();
}

fn compute_radio_pool_cap(cap: u32, total: u32, known: u32) -> u32 {
    total.max(known).saturating_add(2).max(cap).min(128)
}

unsafe extern "win64" fn hook_get_max_pool(this: usize) -> u32 {
    type Orig = unsafe extern "win64" fn(usize) -> u32;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_GET_MAX_POOL.load(Ordering::Acquire)) };
    let cap = unsafe { orig(this) };
    if this > 0x10000
        && read::<u32>(this + 0x108) == Some(WHEEL_ROOT_HASH)
        && read::<u32>(this + 0x10C) == Some(WHEEL_RADIO_LIST_HASH)
    {
        let tot = read::<u32>(this + 0x120).unwrap_or(0);
        let known = (crate::native_stations::stock_wheel_count() + crate::native_stations::registered_count()) as u32;
        let needed = compute_radio_pool_cap(cap, tot, known);
        if needed > cap {
            unsafe { ((this + 0x210) as *mut u32).write_volatile(needed) };
            if !LOGGED_POOL_EXPAND.swap(true, Ordering::AcqRel) {
                tracing::info!(
                    "custom-radio wheel: expanded Radio Wheel UI list pool cap {cap} -> {needed} (total={tot}, known={known}, persisted=[+0x210])"
                );
            }
            return needed;
        }
    }
    cap
}

pub fn install(base: usize) {
    BASE.store(base, Ordering::Release);

    HAVE_REFRESH_FIELD.store(is_function(base + RVA_UI_REFRESH_FIELD, ENTRY_UI_REFRESH_FIELD), Ordering::Release);
    let hook = |name, rva, entry, hook: *const (), original| unsafe {
        detour::install(name, base + rva, entry, hook as usize, original)
    };
    hook("menu events", RVA_UI_EVENT, ENTRY_UI_EVENT, cr_ui_event_stub as _, &CR_ORIG_UI_EVENT);
    hook("menu replies", RVA_UI_REPLY, ENTRY_UI_REPLY, cr_ui_reply_stub as _, &CR_ORIG_UI_REPLY);
    hook("list size", RVA_GET_MAX_POOL, ENTRY_GET_MAX_POOL, hook_get_max_pool as _, &ORIG_GET_MAX_POOL);
    if !sdk::on_script_frame(cr_tick_callback) {
        tracing::warn!("the radio wheel is not updated: bbc_mods.dll is too old");
    }
}

pub fn is_audio_menu_open() -> bool {
    if !AUDIO_MENU_OPEN.load(Ordering::Acquire) {
        return false;
    }
    let age = ms().saturating_sub(AUDIO_MENU_SEEN_MS.load(Ordering::Relaxed));
    age < 15_000
}

pub fn audio_menu_recent(grace_ms: u64) -> bool {
    let now = ms();
    if AUDIO_MENU_OPEN.load(Ordering::Acquire) && now.saturating_sub(AUDIO_MENU_SEEN_MS.load(Ordering::Relaxed)) < 2500 {
        return true;
    }
    let closed = AUDIO_MENU_CLOSED_MS.load(Ordering::Relaxed);
    closed != 0 && now.saturating_sub(closed) < grace_ms
}

pub fn request_redraw() {
    NEED_REDRAW.store(true, Ordering::Release);
}

pub fn update_dynamic_labels(np: &NowPlaying) {
    let song_line = if np.title.is_empty() {
        np.station.clone()
    } else if !np.playing {
        format!("{} [{}]", np.title, crate::lang::t(crate::lang::Text::Paused))
    } else {
        np.title.clone()
    };
    let raw_artist = if np.artist.is_empty() { np.station.as_str() } else { np.artist.as_str() };
    let short_artist: String = if raw_artist.chars().count() > 24 {
        let cut: String = raw_artist.chars().take(23).collect();
        format!("{cut}...")
    } else {
        raw_artist.to_string()
    };

    let vol = crate::radio::current_volume_pct();
    let using_kb = crate::radio::last_input_was_keyboard();
    use crate::lang::{Text, t};
    let play_lbl = if np.playing { t(Text::Pause) } else { t(Text::Play) };
    let show_mod_vol = crate::game_bridge::snapshot().in_vehicle || crate::radio::play_on_foot_enabled();
    let mut hints: Vec<String> = Vec::with_capacity(3);
    if np.skippable {
        hints.push(if using_kb { t(Text::SkipKeyboard) } else { t(Text::SkipPad) }.to_string());
    }
    if show_mod_vol {
        hints.push(if using_kb { format!("Home/End Vol {vol}%") } else { format!("R3 Vol {vol}%") });
    }
    hints.push(if using_kb { format!("F6 {play_lbl}") } else { format!("X {play_lbl}") });
    let controls_hint = hints.join("  •  ");
    let artist_line = format!("{short_artist}  •  {controls_hint}");

    let mut changed = false;
    {
        let mut last = LAST_LABELS.lock().unwrap_or_else(|e| e.into_inner());
        if last.0 != song_line {
            let shown = SHOWN_SONG_HASH.load(Ordering::Acquire);
            let base_h = if shown != 0 { shown } else { SONG_HASH.load(Ordering::Relaxed) };
            let next_h = if base_h == TXT_RADIO_SONG_A { TXT_RADIO_SONG_B } else { TXT_RADIO_SONG_A };
            sdk::set_dynamic_label(next_h, Some(&song_line));
            SONG_HASH.store(next_h, Ordering::Release);
            last.0 = song_line;
            changed = true;
        }
        if last.1 != artist_line {
            let shown = SHOWN_ARTIST_HASH.load(Ordering::Acquire);
            let base_h = if shown != 0 { shown } else { ARTIST_HASH.load(Ordering::Relaxed) };
            let next_h = if base_h == TXT_RADIO_ARTIST_A { TXT_RADIO_ARTIST_B } else { TXT_RADIO_ARTIST_A };
            sdk::set_dynamic_label(next_h, Some(&artist_line));
            ARTIST_HASH.store(next_h, Ordering::Release);
            last.1 = artist_line;
            changed = true;
        }
    }
    if changed || AUDIO_MENU_OPEN.load(Ordering::Relaxed) {
        NEED_REDRAW.store(true, Ordering::Release);
    }
}

pub fn clear_dynamic_labels() {
    sdk::set_dynamic_label(TXT_RADIO_SONG_A, None);
    sdk::set_dynamic_label(TXT_RADIO_SONG_B, None);
    sdk::set_dynamic_label(TXT_RADIO_ARTIST_A, None);
    sdk::set_dynamic_label(TXT_RADIO_ARTIST_B, None);
    let mut last = LAST_LABELS.lock().unwrap_or_else(|e| e.into_inner());
    last.0.clear();
    last.1.clear();
}

#[inline]
fn looks_like_ptr64(v: u64) -> bool {
    (0x0000_0001_0000_0000..=0x0000_7FFF_FFFF_FFFF).contains(&v)
}

fn is_valid_root(r: usize) -> bool {
    if (r & 0xF) != 0 || r < 0x1_0000_0000 || r > 0x7FFF_FFFF_F000 {
        return false;
    }
    let Some(ql) = read::<usize>(r + R_QUICK_LEFT) else { return false };
    let Some(qr) = read::<usize>(r + R_QUICK_RIGHT) else { return false };
    if ql < 0x1_0000_0000 || qr < 0x1_0000_0000 || ql == qr || (ql & 7) != 0 || (qr & 7) != 0 {
        return false;
    }
    let Some(tl) = read::<u64>(ql) else { return false };
    let Some(tr) = read::<u64>(qr) else { return false };
    if tl == 0 || tl != tr {
        return false;
    }
    if read::<u64>(r + R_SONG_TITLE).is_none_or(looks_like_ptr64) || read::<u64>(r + R_AUDIO_ENABLED).is_none_or(looks_like_ptr64)
    {
        return false;
    }
    let b_en = read::<u8>(r + R_AUDIO_ENABLED).unwrap_or(2);
    let b_bar = read::<u8>(r + R_PLAYBACK_BAR_VIS).unwrap_or(2);
    let b_skip = read::<u8>(r + R_SKIP_AVAIL).unwrap_or(2);
    let t_play = read::<u32>(r + R_TIME_PLAYED).unwrap_or(u32::MAX);
    let t_rem = read::<u32>(r + R_TIME_REMAINING).unwrap_or(u32::MAX);
    let norm = read::<f32>(r + R_PLAYBACK_NORM).unwrap_or(-1.0);
    const MAX_MS_24H: u32 = 86_400_000;
    b_en <= 1
        && b_bar <= 1
        && b_skip <= 1
        && t_play <= MAX_MS_24H
        && t_rem <= MAX_MS_24H
        && norm.is_finite()
        && (-0.01..=1.01).contains(&norm)
}

fn record_root(cand: usize, via: &str) {
    LAST_ROOT.store(cand, Ordering::Release);
    LAST_ROOT_MS.store(ms(), Ordering::Relaxed);
    WHEEL_CTX.store(thread::script(), Ordering::Release);
    WHEEL_TID.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
    if !LOGGED_ROOT.swap(true, Ordering::AcqRel) {
        tracing::info!("custom-radio wheel: discovered WeaponWheelRoot at {cand:#x} (via {via})");
    }
}

fn write<T: Copy>(at: usize, v: T) {
    unsafe { (at as *mut T).write_unaligned(v) }
}

fn refresh_field(addr: usize) {
    if !HAVE_REFRESH_FIELD.load(Ordering::Relaxed) {
        return;
    }
    let b = BASE.load(Ordering::Relaxed);
    if b == 0 {
        return;
    }
    unsafe {
        let f: extern "win64" fn(u32, usize) = std::mem::transmute(b + RVA_UI_REFRESH_FIELD);
        f(WHEEL_ROOT_HASH, addr);
    }
}

pub fn on_controller_refresh(is_object: bool, addr: usize) {
    if is_object || !crate::radio::is_enabled() {
        return;
    }
    if let Some(screen_id) = read::<i32>(addr) {
        if screen_id == 2 {
            if read::<u8>(addr.wrapping_sub(4)).is_some_and(|b| b <= 1)
                && read::<u8>(addr.wrapping_sub(3)).is_some_and(|b| b <= 1)
            {
                AUDIO_MENU_OPEN.store(true, Ordering::Release);
                AUDIO_MENU_SEEN_MS.store(ms(), Ordering::Relaxed);
                NEED_REDRAW.store(true, Ordering::Release);
            }
        } else if (screen_id == 0 || screen_id == 1)
            && read::<u8>(addr.wrapping_sub(4)).is_some_and(|b| b <= 1)
            && read::<u8>(addr.wrapping_sub(3)).is_some_and(|b| b <= 1)
        {
            if AUDIO_MENU_OPEN.swap(false, Ordering::AcqRel) {
                AUDIO_MENU_CLOSED_MS.store(ms(), Ordering::Relaxed);
            }
        }
    }
    if read::<u8>(addr) == Some(1) && read::<i32>(addr + 3) == Some(2) && read::<u8>(addr.wrapping_sub(1)).is_some_and(|b| b <= 1)
    {
        if AUDIO_MENU_OPEN.swap(false, Ordering::AcqRel) {
            AUDIO_MENU_CLOSED_MS.store(ms(), Ordering::Relaxed);
        }
    }
}

pub fn on_wheel_refresh(is_object: bool, addr: usize) {
    if !crate::radio::is_enabled() || IN_OUR_REFRESH.with(|f| f.get()) {
        return;
    }

    if is_object {
        if is_valid_root(addr) {
            record_root(addr, "ui_reply");
            AUDIO_MENU_OPEN.store(true, Ordering::Release);
            AUDIO_MENU_SEEN_MS.store(ms(), Ordering::Relaxed);
            NEED_REDRAW.store(true, Ordering::Release);
        }
        return;
    }

    let prev = PREV_ROOT_FIELDS.with(|p| {
        let old = p.get();
        p.set([old[1], addr]);
        old
    });

    let mut r = LAST_ROOT.load(Ordering::Acquire);
    if r == 0 || addr < r || addr >= r + ROOT_SIZE {
        if prev[0].wrapping_add(4) == prev[1] && prev[1].wrapping_add(4) == addr {
            for &(off, tag) in &[(R_ITEM_COUNTER, "item_counter"), (R_AUDIO_ENABLED, "audio_triple")] {
                if addr >= off {
                    let cand = addr - off;
                    if is_valid_root(cand) {
                        record_root(cand, tag);
                        r = cand;
                        break;
                    }
                }
            }
        }
        if (r == 0 || addr < r || addr >= r + ROOT_SIZE) && prev[1].wrapping_add(1) == addr && addr >= R_SKIP_AVAIL {
            let cand = addr - R_SKIP_AVAIL;
            if is_valid_root(cand) {
                record_root(cand, "bar_skip_pair");
                r = cand;
            }
        }
        if (r == 0 || addr < r || addr >= r + ROOT_SIZE) && prev[1].wrapping_add(4) == addr && addr >= R_ARTIST_NAME {
            let cand = addr - R_ARTIST_NAME;
            if is_valid_root(cand) {
                record_root(cand, "song_artist_pair");
                r = cand;
            }
        }
    }

    if r == 0 || addr < r || addr >= r + ROOT_SIZE {
        return;
    }
    let off = addr - r;

    if matches!(
        off,
        R_SONG_TITLE
            | R_ARTIST_NAME
            | R_AUDIO_ENABLED
            | R_PLAYBACK_BAR_VIS
            | R_SKIP_AVAIL
            | R_TIME_PLAYED
            | R_TIME_REMAINING
            | R_PLAYBACK_NORM
            | R_FOCUSED_TRAY
            | R_SET_FOCUSED
    ) {
        AUDIO_MENU_OPEN.store(true, Ordering::Release);
        AUDIO_MENU_SEEN_MS.store(ms(), Ordering::Relaxed);
        WHEEL_CTX.store(thread::script(), Ordering::Release);
        WHEEL_TID.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
    }

    if off == R_FOCUSED_TRAY
        && let Some(idx) = read::<i32>(addr)
    {
        LAST_TRAY_IDX.store(idx, Ordering::Relaxed);
        NEED_REDRAW.store(true, Ordering::Release);
    }
    if off == R_SET_FOCUSED {
        if let Some(idx) = read::<i32>(addr) {
            LAST_SET_FOCUSED.store(idx, Ordering::Relaxed);
        }
        NEED_REDRAW.store(true, Ordering::Release);
    }

    if !should_override_wheel() {
        if OVERRIDDEN.load(Ordering::Acquire) {
            NEED_REDRAW.store(true, Ordering::Release);
        }
        return;
    }
    let Some(np) = crate::radio::active_now_playing() else {
        return;
    };
    begin_override(r);
    apply_field(r, off, &np);
    if matches!(off, R_FOCUSED_TRAY | R_AUDIO_ENABLED) {
        NEED_REDRAW.store(true, Ordering::Release);
    }
}

fn live_stock_count(r: usize) -> i32 {
    let stock_n = crate::native_stations::stock_wheel_count() as i32;
    let ours = crate::native_stations::registered_count() as i32;
    if r != 0
        && let Some(n) = read::<i32>(r + R_SET_COUNT)
        && n - ours > stock_n
        && n - ours <= stock_n + 16
    {
        SEEN_STOCK_COUNT.fetch_max(n - ours, Ordering::Relaxed);
    }
    stock_n.max(SEEN_STOCK_COUNT.load(Ordering::Relaxed))
}

static SAVED_TEXT: AtomicU64 = AtomicU64::new(0);
static SAVED_NAME_WITH_BAR: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn begin_override(r: usize) {
    if !OVERRIDDEN.swap(true, Ordering::AcqRel) {
        let song = read::<u32>(r + R_SONG_TITLE).unwrap_or(0) as u64;
        let artist = read::<u32>(r + R_ARTIST_NAME).unwrap_or(0) as u64;
        SAVED_TEXT.store(song | (artist << 32), Ordering::Release);
        SAVED_NAME_WITH_BAR.store(read::<u8>(r + R_NAME_WITH_BAR).unwrap_or(0), Ordering::Release);
    }
}

pub fn shows_ours() -> bool {
    should_override_wheel()
}

const TXT_OFF: u32 = 0x2BA4_28DE;

fn radio_off_now() -> bool {
    if crate::game_bridge::snapshot().in_vehicle {
        crate::radio::car_radio_off()
    } else if crate::radio::play_on_foot_enabled() {
        false
    } else {
        !crate::radio::world_set_plays_ours()
    }
}

fn should_override_wheel() -> bool {
    if crate::native_stations::registered_count() > 0 {
        let snap = crate::game_bridge::snapshot();
        let r = LAST_ROOT.load(Ordering::Acquire);
        let stock_n = live_stock_count(r);
        if !snap.in_vehicle {
            let focused = if r != 0 && stock_n > 0 { read::<i32>(r + R_SET_FOCUSED) } else { None };
            let ours_focused = |i: i32| i >= stock_n && (i - stock_n + 1) as usize == crate::radio::active_station();
            if crate::radio::play_on_foot_enabled() && !crate::radio::world_set_plays_ours() {
                return focused.is_none_or(ours_focused);
            }
            return crate::radio::world_set_plays_ours() && focused.is_some_and(ours_focused);
        }
        if crate::radio::car_radio_off() {
            return false;
        }
        let ours = crate::native_stations::registered_count() as i32;
        let focused = if r != 0 { read::<i32>(r + R_SET_FOCUSED) } else { None }.or_else(|| {
            let v = LAST_SET_FOCUSED.load(Ordering::Relaxed);
            (v >= 0).then_some(v)
        });
        if stock_n > 0
            && let Some(f) = focused
            && f >= 0
            && f < stock_n + ours
        {
            return f >= stock_n;
        }
        let tray = LAST_TRAY_IDX.load(Ordering::Relaxed);
        if tray > 0 && stock_n > 0 {
            return tray >= stock_n;
        }
        return crate::native_stations::lookup_by_ptr(snap.game_station_ptr).is_some();
    }
    true
}

fn apply_field(r: usize, off: usize, np: &NowPlaying) {
    match off {
        R_SONG_TITLE => {
            let h = SONG_HASH.load(Ordering::Acquire);
            write(r + R_SONG_TITLE, h);
            SHOWN_SONG_HASH.store(h, Ordering::Release);
            if !LOGGED_APPLIED.swap(true, Ordering::AcqRel) {
                tracing::info!("custom-radio wheel: applied song/artist override ({} - {})", np.artist, np.title);
            }
        }
        R_ARTIST_NAME => {
            let h = ARTIST_HASH.load(Ordering::Acquire);
            write(r + R_ARTIST_NAME, h);
            SHOWN_ARTIST_HASH.store(h, Ordering::Release);
        }
        R_AUDIO_ENABLED => write(r + R_AUDIO_ENABLED, 1u8),
        R_PLAYBACK_BAR_VIS => {
            let bar = u8::from(np.skippable || np.dur_ms > 0);
            write(r + R_PLAYBACK_BAR_VIS, bar);
            if read::<u8>(r + R_NAME_WITH_BAR) != Some(bar) {
                write(r + R_NAME_WITH_BAR, bar);
                refresh_field(r + R_NAME_WITH_BAR);
            }
        }
        R_SKIP_AVAIL => write(r + R_SKIP_AVAIL, u8::from(np.skippable)),
        R_TIME_PLAYED => {
            let played_ms = if np.dur_ms > 0 { np.pos_ms.min(np.dur_ms) } else { np.pos_ms };
            write(r + R_TIME_PLAYED, played_ms.min(86_399_000) as u32);
        }
        R_TIME_REMAINING => {
            let rem_ms = if np.dur_ms > 0 { np.dur_ms.saturating_sub(np.pos_ms) } else { 0 };
            write(r + R_TIME_REMAINING, rem_ms.min(86_399_000) as u32);
        }
        R_PLAYBACK_NORM => {
            let norm = if np.dur_ms > 0 { (np.pos_ms as f32 / np.dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
            write(r + R_PLAYBACK_NORM, norm);
        }
        _ => {}
    }
}

static LOGGED_REDRAW: AtomicBool = AtomicBool::new(false);

pub fn redraw_if_needed() {
    if !NEED_REDRAW.load(Ordering::Acquire) || !is_audio_menu_open() {
        return;
    }
    let lang = crate::lang::current();
    if LINES_LANG.swap(lang, Ordering::AcqRel) != lang
        && let Some(np) = crate::radio::active_now_playing()
    {
        update_dynamic_labels(&np);
    }
    let cur_ctx = thread::script();
    let wheel_ctx = WHEEL_CTX.load(Ordering::Acquire);
    if wheel_ctx != 0 && cur_ctx != wheel_ctx {
        return;
    }
    if wheel_ctx == 0
        && WHEEL_TID.load(Ordering::Relaxed) != 0
        && WHEEL_TID.load(Ordering::Relaxed) != unsafe { GetCurrentThreadId() }
    {
        if cur_ctx == 0 {
            return;
        }
    }
    let r = LAST_ROOT.load(Ordering::Acquire);
    if !is_valid_root(r) {
        return;
    }
    if !should_override_wheel() {
        NEED_REDRAW.store(false, Ordering::Release);
        if OVERRIDDEN.swap(false, Ordering::AcqRel) {
            IN_OUR_REFRESH.with(|f| f.set(true));
            let mut saved = SAVED_TEXT.load(Ordering::Acquire);
            if radio_off_now() {
                saved = TXT_OFF as u64;
            }
            for (off, ours, old) in [
                (R_SONG_TITLE, [TXT_RADIO_SONG_A, TXT_RADIO_SONG_B], saved as u32),
                (R_ARTIST_NAME, [TXT_RADIO_ARTIST_A, TXT_RADIO_ARTIST_B], (saved >> 32) as u32),
            ] {
                if read::<u32>(r + off).is_some_and(|v| ours.contains(&v)) && !ours.contains(&old) {
                    write(r + off, old);
                    refresh_field(r + off);
                }
            }
            write(r + R_PLAYBACK_BAR_VIS, 0u8);
            write(r + R_NAME_WITH_BAR, SAVED_NAME_WITH_BAR.load(Ordering::Acquire));
            refresh_field(r + R_NAME_WITH_BAR);
            write(r + R_SKIP_AVAIL, 0u8);
            write(r + R_TIME_PLAYED, 0u32);
            write(r + R_TIME_REMAINING, 0u32);
            write(r + R_PLAYBACK_NORM, 0f32);
            for off in [R_PLAYBACK_BAR_VIS, R_SKIP_AVAIL, R_TIME_PLAYED, R_TIME_REMAINING, R_PLAYBACK_NORM] {
                refresh_field(r + off);
            }
            IN_OUR_REFRESH.with(|f| f.set(false));
        }
        return;
    }
    let Some(np) = crate::radio::active_now_playing() else {
        NEED_REDRAW.store(false, Ordering::Release);
        return;
    };
    NEED_REDRAW.store(false, Ordering::Release);
    begin_override(r);

    IN_OUR_REFRESH.with(|f| f.set(true));
    for &off in &[
        R_SONG_TITLE,
        R_ARTIST_NAME,
        R_AUDIO_ENABLED,
        R_PLAYBACK_BAR_VIS,
        R_SKIP_AVAIL,
        R_TIME_PLAYED,
        R_TIME_REMAINING,
        R_PLAYBACK_NORM,
    ] {
        apply_field(r, off, &np);
        refresh_field(r + off);
    }
    IN_OUR_REFRESH.with(|f| f.set(false));
    if !LOGGED_REDRAW.swap(true, Ordering::AcqRel) {
        tracing::info!("custom-radio wheel: pushed full Radio Wheel redraw ({} - {})", np.artist, np.title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_pool_cap_expands_beyond_30_and_clamps() {
        assert_eq!(compute_radio_pool_cap(30, 41, 41), 43);
        assert_eq!(compute_radio_pool_cap(30, 22, 22), 30);
        assert_eq!(compute_radio_pool_cap(30, 0, 41), 43);
        assert_eq!(compute_radio_pool_cap(30, 200, 41), 128);
    }
}
