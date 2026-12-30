use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::detour;

use crate::config;
use crate::rva::{
    ENTRY_WIDGET_APPLY_STYLE, ENTRY_WIDGET_SET_ALPHA, ENTRY_WIDGET_SET_VISIBLE, RVA_AS_CONTAINER, RVA_ASSIGN_UNIQUE_ID,
    RVA_CLONE_REGISTRY, RVA_DEEP_CLONE, RVA_DESTROY_WIDGET, RVA_INIT_WIDGET, RVA_INSERT_CHILD, RVA_UITEXT_REFRESH,
    RVA_WIDGET_APPLY_STYLE, RVA_WIDGET_INVALIDATE, RVA_WIDGET_SET_ALPHA, RVA_WIDGET_SET_VISIBLE, VT_PANEL, VT_TEXT, VT_TRAPEZOID,
    base, is_pointer, read,
};

pub const TXT_TAB_EMOTES: u32 = 0xBEBE_800A;

const STYLE_SHARD_ON: u32 = 0x27A6_23FA;
const STYLE_SHARD_OFF: u32 = 0x8EDF_2714;
const STYLE_TEXT_ON: u32 = 0x0E61_1526;
const STYLE_TEXT_OFF: u32 = 0xB6C8_514D;

const OWNED_WIDGET_FIELDS: [usize; 8] = [0x78, 0x90, 0xB8, 0xE8, 0xF0, 0xF8, 0x100, 0x140];
const OWNED_CONTAINER_FIELDS: [usize; 3] = [0x160, 0x170, 0x1B0];
const OWNED_TEXT_FIELDS: [usize; 2] = [0x168, 0x1B8];
const OWNED_WIDGET_CLASS_FIELDS: &[(usize, &[(usize, usize)])] = &[
    (0x0631_00A0, &[(0x1C8, 0x1C0), (0x1D8, 0x1D0)]),
    (0x061A_0F90, &[(0x178, 0), (0x170, 0), (0x168, 0)]),
    (0x061A_7660, &[(0x170, 0), (0x168, 0)]),
    (0x061A_3690, &[(0x170, 0), (0x168, 0)]),
];

#[derive(Clone, Copy)]
enum Owned {
    Clear,
    Reject,
}

const OWNED_BEHAVIOUR_FIELDS: &[(usize, &[(usize, Owned)])] = &[
    (0x061B_ED90, &[(0x80, Owned::Clear), (0x60, Owned::Reject), (0x68, Owned::Reject), (0x70, Owned::Reject)]),
    (0x061B_D1E0, &[(0x80, Owned::Clear), (0x1C0, Owned::Clear), (0xB8, Owned::Reject)]),
    (0x061B_0380, &[(0x50, Owned::Clear)]),
    (0x061A_9EF0, &[(0x70, Owned::Reject)]),
    (0x061B_3B00, &[(0x150, Owned::Clear)]),
];

#[derive(Clone, Copy)]
struct PillRecord {
    idx: usize,
    sp_tabs: usize,
    src_wpn: usize,
    src_veh: usize,
    src_trp: usize,
    src_txt: usize,
    src_items: usize,
    items_shard: usize,
    items_trp: usize,
    items_txt: usize,
    cloned: usize,
    shard_container: usize,
    trp_shard: usize,
    txt_label: usize,
    heat_ind: usize,
}

static PILLS: Mutex<Vec<PillRecord>> = Mutex::new(Vec::new());
const WATCH_CAP: usize = 48;
static WATCH_SET: [AtomicUsize; WATCH_CAP] = [const { AtomicUsize::new(0) }; WATCH_CAP];
static HAS_PILLS: AtomicBool = AtomicBool::new(false);
static INJECT_DISABLED: AtomicBool = AtomicBool::new(false);
static NEED_VISUAL_SYNC: AtomicBool = AtomicBool::new(false);

static ORIG_SET_VISIBLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_ALPHA: AtomicUsize = AtomicUsize::new(0);
static ORIG_APPLY_STYLE: AtomicUsize = AtomicUsize::new(0);

const MAX_PILL_SLOTS: usize = 8;
static PILL_NEXT_IDX: AtomicUsize = AtomicUsize::new(0);
static PILL_WAS_VISIBLE: [AtomicBool; MAX_PILL_SLOTS] = [const { AtomicBool::new(false) }; MAX_PILL_SLOTS];
static PILL_WAS_ON_EMOTES: [AtomicBool; MAX_PILL_SLOTS] = [const { AtomicBool::new(false) }; MAX_PILL_SLOTS];
static PILL_LOGGED_SYNC: [AtomicBool; MAX_PILL_SLOTS] = [const { AtomicBool::new(false) }; MAX_PILL_SLOTS];
static PILL_POST_LOG_AT: [AtomicU64; MAX_PILL_SLOTS] = [const { AtomicU64::new(0) }; MAX_PILL_SLOTS];
static PILL_POST_LOGGED: [AtomicBool; MAX_PILL_SLOTS] = [const { AtomicBool::new(false) }; MAX_PILL_SLOTS];
static PILL_ALPHA_SRC: [AtomicUsize; MAX_PILL_SLOTS] = [const { AtomicUsize::new(0) }; MAX_PILL_SLOTS];
static PILL_ALPHA_DST: [AtomicUsize; MAX_PILL_SLOTS] = [const { AtomicUsize::new(0) }; MAX_PILL_SLOTS];
static LAST_ALPHA_POLL_MS: AtomicU64 = AtomicU64::new(0);

fn register_watch(ptr: usize) {
    if ptr == 0 {
        return;
    }
    for slot in &WATCH_SET {
        let cur = slot.load(Ordering::Relaxed);
        if cur == ptr {
            return;
        }
        if cur == 0 && slot.compare_exchange(0, ptr, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
            return;
        }
    }
}

#[inline]
fn is_watched(ptr: usize) -> bool {
    if !HAS_PILLS.load(Ordering::Relaxed) || ptr == 0 {
        return false;
    }
    for slot in &WATCH_SET {
        let v = slot.load(Ordering::Relaxed);
        if v == 0 {
            return false;
        }
        if v == ptr {
            return true;
        }
    }
    false
}

thread_local! {
    static IN_VISUAL_SYNC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn request_visual_sync() {
    NEED_VISUAL_SYNC.store(true, Ordering::Release);
}

pub fn is_cloned_label(widget: usize) -> bool {
    if !is_watched(widget) {
        return false;
    }
    PILLS.lock().map(|g| g.iter().any(|p| p.txt_label == widget)).unwrap_or(false)
}

fn is_pill_alive(base: usize, p: &PillRecord) -> bool {
    read::<usize>(p.cloned) == Some(base + 0x0631_00A0)
        && read::<usize>(p.txt_label) == Some(base + VT_TEXT)
        && read::<u32>(p.txt_label + 0x198) == Some(TXT_TAB_EMOTES)
}

unsafe fn call_orig_set_visible(widget: usize, vis: u8) {
    let f_addr = ORIG_SET_VISIBLE.load(Ordering::Acquire);
    if f_addr != 0 && is_pointer(widget) {
        let f: unsafe extern "win64" fn(usize, u8) = unsafe { std::mem::transmute(f_addr) };
        unsafe { f(widget, vis) };
    }
}

unsafe fn call_orig_set_alpha(widget: usize, alpha: u8) {
    let f_addr = ORIG_SET_ALPHA.load(Ordering::Acquire);
    if f_addr != 0 && is_pointer(widget) {
        let f: unsafe extern "win64" fn(usize, u8) = unsafe { std::mem::transmute(f_addr) };
        unsafe { f(widget, alpha) };
    }
}

unsafe fn call_orig_apply_style(widget: usize, force: u8) {
    let f_addr = ORIG_APPLY_STYLE.load(Ordering::Acquire);
    if f_addr != 0 && is_pointer(widget) {
        let f: unsafe extern "win64" fn(usize, u8) = unsafe { std::mem::transmute(f_addr) };
        unsafe { f(widget, force) };
    }
}

pub unsafe fn invalidate_widget(base: usize, widget: usize, flags: u32) {
    if base != 0 && is_pointer(widget) {
        if let Some(cur) = read::<u32>(widget + 0x14C) {
            if (cur & flags) == flags {
                unsafe { *((widget + 0x14C) as *mut u32) = cur & !flags };
            }
        }
        let f: unsafe extern "win64" fn(usize, u32) = unsafe { std::mem::transmute(base + RVA_WIDGET_INVALIDATE) };
        unsafe { f(widget, flags) };
    }
}

fn read_cstr_preview(ptr: usize) -> String {
    if !is_pointer(ptr) {
        return "<null>".into();
    }
    let Some(buf) = read::<[u8; 24]>(ptr) else {
        return "<unreadable>".into();
    };
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

fn log_pill_layout_diag(tag: &str, p: &PillRecord) {
    let fmt_txt = |w: usize| -> String {
        let f148 = read::<u32>(w + 0x148).unwrap_or(0);
        let f14c = read::<u32>(w + 0x14C).unwrap_or(0);
        let idx = read::<i32>(w + 0x130).unwrap_or(-99);
        let f8 = read::<usize>(w + 0xF8).unwrap_or(0);
        let col = if is_pointer(f8) { read::<i32>(f8 + 0x1C).unwrap_or(-9) } else { -9 };
        let aw = read::<f32>(w + 0x118).unwrap_or(-1.0);
        let ah = read::<f32>(w + 0x11C).unwrap_or(-1.0);
        let ax = read::<f32>(w + 0x120).unwrap_or(-1.0);
        let ay = read::<f32>(w + 0x124).unwrap_or(-1.0);
        let p1b0 = read::<usize>(w + 0x1B0).unwrap_or(0);
        let s = read_cstr_preview(p1b0);
        let sty = read::<u32>(w + 0x12C).unwrap_or(0);
        let a = read::<u8>(w + 0x157).unwrap_or(0);
        let ev = read::<u8>(w + 0x155).unwrap_or(0);
        format!(
            "[ev={ev} a={a} idx={idx} 148={f148:#x} 14c={f14c:#x} f8={f8:#x}(col={col}) sz=({aw:.1},{ah:.1}) pos=({ax:.1},{ay:.1}) sty={sty:#x} txt='{s}']"
        )
    };
    let cw = read::<f32>(p.cloned + 0x118).unwrap_or(-1.0);
    let ch = read::<f32>(p.cloned + 0x11C).unwrap_or(-1.0);
    let cx = read::<f32>(p.cloned + 0x120).unwrap_or(-1.0);
    let cy = read::<f32>(p.cloned + 0x124).unwrap_or(-1.0);
    let ce8 = read::<usize>(p.cloned + 0xE8).unwrap_or(0);
    let c1c4 = read::<u32>(p.cloned + 0x1C4).unwrap_or(0);
    let c1d4 = read::<u32>(p.cloned + 0x1D4).unwrap_or(0);
    let trp_sty = read::<u32>(p.trp_shard + 0x12C).unwrap_or(0);
    let trp_a = read::<u8>(p.trp_shard + 0x157).unwrap_or(0);
    let sh_vis = read::<u8>(p.shard_container + 0x154).unwrap_or(0);
    tracing::info!(
        "lucia_emotes[tab]: {tag} pill#{} cloned[a={} e8={ce8:#x} cols={c1c4} rows={c1d4} sz=({cw:.1},{ch:.1}) pos=({cx:.1},{cy:.1})] trp[a={trp_a} sty={trp_sty:#x}] shard_v={sh_vis} src_txt{} our_txt{}",
        p.idx,
        read::<u8>(p.cloned + 0x157).unwrap_or(0),
        fmt_txt(p.src_txt),
        fmt_txt(p.txt_label)
    );
}

unsafe fn sync_one_pill_ui(base: usize, p: &PillRecord, override_alpha_u8: Option<u8>) {
    if !is_pill_alive(base, p) {
        let slot = p.idx % MAX_PILL_SLOTS;
        PILL_ALPHA_SRC[slot].store(0, Ordering::Relaxed);
        PILL_ALPHA_DST[slot].store(0, Ordering::Relaxed);
        return;
    }
    let show_pill = config::enabled() && crate::wheel::can_open_emotes();
    let on_emotes = show_pill && crate::wheel::is_emote_wheel_active();

    let src_u8 = override_alpha_u8.or_else(|| read::<u8>(p.src_veh + 0x157)).unwrap_or(100);
    let alpha_u8 = if show_pill { src_u8 } else { 0 };
    let now_visible = show_pill && alpha_u8 > 0;
    let slot = p.idx % MAX_PILL_SLOTS;
    let was_visible = PILL_WAS_VISIBLE[slot].swap(now_visible, Ordering::AcqRel);
    let was_on_emotes = PILL_WAS_ON_EMOTES[slot].swap(on_emotes, Ordering::AcqRel);
    let became_visible = now_visible && !was_visible;
    let left_emotes = was_on_emotes && !on_emotes;

    unsafe {
        if on_emotes || left_emotes {
            let clothes_on = !on_emotes && crate::wheel::is_clothes_tab_active();
            let want_items_shard_vis = u8::from(!clothes_on);
            if is_pointer(p.items_shard) && read::<u8>(p.items_shard + 0x154) != Some(want_items_shard_vis) {
                call_orig_set_visible(p.items_shard, want_items_shard_vis);
            }
            if is_pointer(p.items_trp) {
                let want = if clothes_on { STYLE_SHARD_ON } else { STYLE_SHARD_OFF };
                if read::<u32>(p.items_trp + 0x12C) != Some(want) || became_visible || left_emotes {
                    *((p.items_trp + 0x12C) as *mut u32) = want;
                    call_orig_apply_style(p.items_trp, 1);
                }
            }
            if is_pointer(p.items_txt) {
                let want = if clothes_on { STYLE_TEXT_ON } else { STYLE_TEXT_OFF };
                if read::<u32>(p.items_txt + 0x12C) != Some(want) || became_visible || left_emotes {
                    *((p.items_txt + 0x12C) as *mut u32) = want;
                    call_orig_apply_style(p.items_txt, 1);
                    invalidate_widget(base, p.items_txt, 0x616);
                    invalidate_widget(base, p.src_items, 0x16);
                }
            }
        }
        if read::<u8>(p.cloned + 0x154) != Some(u8::from(show_pill)) {
            call_orig_set_visible(p.cloned, u8::from(show_pill));
        }
        if read::<u8>(p.cloned + 0x157) != Some(alpha_u8) {
            call_orig_set_alpha(p.cloned, alpha_u8);
        }
        let want_shard_vis = u8::from(!on_emotes);
        if is_pointer(p.shard_container) && read::<u8>(p.shard_container + 0x154) != Some(want_shard_vis) {
            call_orig_set_visible(p.shard_container, want_shard_vis);
        }
        if is_pointer(p.heat_ind) && read::<u8>(p.heat_ind + 0x154) != Some(0) {
            call_orig_set_visible(p.heat_ind, 0);
        }
        if is_pointer(p.trp_shard) {
            let src_trp_vis = read::<u8>(p.src_trp + 0x154).unwrap_or(1);
            let src_trp_alp = read::<u8>(p.src_trp + 0x157).unwrap_or(100);
            if read::<u8>(p.trp_shard + 0x154) != Some(src_trp_vis) {
                call_orig_set_visible(p.trp_shard, src_trp_vis);
            }
            if read::<u8>(p.trp_shard + 0x157) != Some(src_trp_alp) {
                call_orig_set_alpha(p.trp_shard, src_trp_alp);
            }
            let want = if on_emotes { STYLE_SHARD_ON } else { STYLE_SHARD_OFF };
            if read::<u32>(p.trp_shard + 0x12C) != Some(want) || became_visible {
                *((p.trp_shard + 0x12C) as *mut u32) = want;
                call_orig_apply_style(p.trp_shard, 1);
            }
        }
        if is_pointer(p.txt_label) {
            let src_txt_vis = read::<u8>(p.src_txt + 0x154).unwrap_or(1);
            let src_txt_alp = read::<u8>(p.src_txt + 0x157).unwrap_or(100);
            if read::<u8>(p.txt_label + 0x154) != Some(src_txt_vis) {
                call_orig_set_visible(p.txt_label, src_txt_vis);
            }
            if read::<u8>(p.txt_label + 0x157) != Some(src_txt_alp) {
                call_orig_set_alpha(p.txt_label, src_txt_alp);
            }

            let cur_190 = read::<usize>(p.txt_label + 0x190).unwrap_or(0);
            let cur_198 = read::<u32>(p.txt_label + 0x198).unwrap_or(0);
            let mut need_invalidate = became_visible;
            if cur_190 != 0 || cur_198 != TXT_TAB_EMOTES || became_visible {
                *((p.txt_label + 0x190) as *mut usize) = 0;
                *((p.txt_label + 0x198) as *mut u32) = TXT_TAB_EMOTES;
                let _ = crate::wheel::call_orig_uitext_refresh(p.txt_label);
                need_invalidate = true;
            }

            let want = if on_emotes { STYLE_TEXT_ON } else { STYLE_TEXT_OFF };
            if read::<u32>(p.txt_label + 0x12C) != Some(want) || became_visible {
                *((p.txt_label + 0x12C) as *mut u32) = want;
                call_orig_apply_style(p.txt_label, 1);
                need_invalidate = true;
            }

            if need_invalidate {
                invalidate_widget(base, p.txt_label, 0x616);
                invalidate_widget(base, p.cloned, 0x16);
            }

            if now_visible && !PILL_LOGGED_SYNC[slot].swap(true, Ordering::AcqRel) {
                log_pill_layout_diag("sync", p);
                PILL_POST_LOG_AT[slot].store(ms().saturating_add(120), Ordering::Release);
            }
        }
    }
}

#[inline]
fn any_pill_needs_ui_sync() -> bool {
    if NEED_VISUAL_SYNC.load(Ordering::Acquire) {
        return true;
    }
    if !HAS_PILLS.load(Ordering::Relaxed) {
        return false;
    }
    let now = ms();
    let prev = LAST_ALPHA_POLL_MS.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < 16 {
        return false;
    }
    LAST_ALPHA_POLL_MS.store(now, Ordering::Relaxed);
    let show = config::enabled() && crate::wheel::can_open_emotes();
    for slot in 0..MAX_PILL_SLOTS {
        let src = PILL_ALPHA_SRC[slot].load(Ordering::Relaxed);
        let dst = PILL_ALPHA_DST[slot].load(Ordering::Relaxed);
        if src == 0 || dst == 0 {
            continue;
        }
        let want = if show { read::<u8>(src + 0x157).unwrap_or(0) } else { 0 };
        if read::<u8>(dst + 0x157) != Some(want) {
            return true;
        }
        let due = PILL_POST_LOG_AT[slot].load(Ordering::Acquire);
        if due != 0 && !PILL_POST_LOGGED[slot].load(Ordering::Relaxed) && now >= due {
            return true;
        }
    }
    false
}

pub unsafe fn flush_visual_sync_on_ui_thread() {
    if IN_VISUAL_SYNC.with(|c| c.get()) || !any_pill_needs_ui_sync() {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let snapshot: Vec<PillRecord> = {
        let Ok(g) = PILLS.lock() else { return };
        if g.is_empty() {
            return;
        }
        g.clone()
    };
    NEED_VISUAL_SYNC.store(false, Ordering::Release);
    IN_VISUAL_SYNC.with(|c| c.set(true));
    let now = ms();
    for p in &snapshot {
        unsafe { sync_one_pill_ui(b, p, None) };
        let slot = p.idx % MAX_PILL_SLOTS;
        let due = PILL_POST_LOG_AT[slot].load(Ordering::Acquire);
        if due != 0 && now >= due && !PILL_POST_LOGGED[slot].swap(true, Ordering::AcqRel) {
            log_pill_layout_diag("post-frame", p);
        }
    }
    IN_VISUAL_SYNC.with(|c| c.set(false));
}

unsafe extern "win64" fn hook_set_alpha(widget: usize, mut alpha: u8) {
    if !is_watched(widget) || IN_VISUAL_SYNC.with(|c| c.get()) {
        unsafe { call_orig_set_alpha(widget, alpha) };
        return;
    }
    let b = base();
    if b != 0 {
        let snapshot: Vec<PillRecord> = PILLS.lock().map(|g| g.clone()).unwrap_or_default();
        for p in &snapshot {
            if widget == p.cloned {
                let show = config::enabled() && crate::wheel::can_open_emotes();
                alpha = if show { read::<u8>(p.src_veh + 0x157).unwrap_or(alpha) } else { 0 };
            }
        }
        unsafe { call_orig_set_alpha(widget, alpha) };
        IN_VISUAL_SYNC.with(|c| c.set(true));
        for p in &snapshot {
            if widget == p.src_veh {
                unsafe { sync_one_pill_ui(b, p, Some(alpha)) };
            }
        }
        IN_VISUAL_SYNC.with(|c| c.set(false));
        return;
    }
    unsafe { call_orig_set_alpha(widget, alpha) };
}

unsafe extern "win64" fn hook_set_visible(widget: usize, mut vis: u8) {
    if !is_watched(widget) {
        unsafe { call_orig_set_visible(widget, vis) };
        if !IN_VISUAL_SYNC.with(|c| c.get()) {
            unsafe { flush_visual_sync_on_ui_thread() };
        }
        return;
    }
    let b = base();
    if b != 0 && !IN_VISUAL_SYNC.with(|c| c.get()) {
        let snapshot: Vec<PillRecord> = PILLS.lock().map(|g| g.clone()).unwrap_or_default();
        let show = config::enabled() && crate::wheel::can_open_emotes();
        let on_emotes = show && crate::wheel::is_emote_wheel_active();
        for p in &snapshot {
            if widget == p.cloned {
                vis = u8::from(show);
            } else if widget == p.shard_container {
                vis = u8::from(!on_emotes);
            } else if widget == p.heat_ind {
                vis = 0;
            } else if on_emotes && widget == p.items_shard {
                vis = 1;
            }
        }
        unsafe { call_orig_set_visible(widget, vis) };
        unsafe { flush_visual_sync_on_ui_thread() };
        return;
    }
    unsafe { call_orig_set_visible(widget, vis) };
}

unsafe extern "win64" fn hook_apply_style(widget: usize, mut force: u8) {
    if !is_watched(widget) {
        unsafe { call_orig_apply_style(widget, force) };
        if !IN_VISUAL_SYNC.with(|c| c.get()) {
            unsafe { flush_visual_sync_on_ui_thread() };
        }
        return;
    }
    let b = base();
    if b != 0 && !IN_VISUAL_SYNC.with(|c| c.get()) {
        let snapshot: Vec<PillRecord> = PILLS.lock().map(|g| g.clone()).unwrap_or_default();
        let show = config::enabled() && crate::wheel::can_open_emotes();
        let on_emotes = show && crate::wheel::is_emote_wheel_active();
        let mut hit_our_txt = false;
        let mut hit_cloned = 0usize;
        for p in &snapshot {
            if widget == p.trp_shard {
                let want = if on_emotes { STYLE_SHARD_ON } else { STYLE_SHARD_OFF };
                unsafe { *((widget + 0x12C) as *mut u32) = want };
                force = 1;
            } else if widget == p.txt_label {
                let want = if on_emotes { STYLE_TEXT_ON } else { STYLE_TEXT_OFF };
                unsafe { *((widget + 0x12C) as *mut u32) = want };
                force = 1;
                hit_our_txt = true;
                hit_cloned = p.cloned;
            } else if on_emotes && widget == p.items_trp {
                unsafe { *((widget + 0x12C) as *mut u32) = STYLE_SHARD_OFF };
                force = 1;
            } else if on_emotes && widget == p.items_txt {
                unsafe { *((widget + 0x12C) as *mut u32) = STYLE_TEXT_OFF };
                force = 1;
                hit_our_txt = true;
                hit_cloned = p.src_items;
            }
        }
        unsafe { call_orig_apply_style(widget, force) };
        if hit_our_txt {
            unsafe {
                invalidate_widget(b, widget, 0x616);
                invalidate_widget(b, hit_cloned, 0x16);
            }
        }
        unsafe { flush_visual_sync_on_ui_thread() };
        return;
    }
    unsafe { call_orig_apply_style(widget, force) };
}

pub fn install_hooks(b: usize) {
    let hooks: &[(&str, usize, &[u8], usize, &AtomicUsize)] = &[
        (
            "WidgetSetVisible",
            RVA_WIDGET_SET_VISIBLE,
            ENTRY_WIDGET_SET_VISIBLE,
            hook_set_visible as *const () as usize,
            &ORIG_SET_VISIBLE,
        ),
        ("WidgetSetAlpha", RVA_WIDGET_SET_ALPHA, ENTRY_WIDGET_SET_ALPHA, hook_set_alpha as *const () as usize, &ORIG_SET_ALPHA),
        (
            "WidgetApplyStyle",
            RVA_WIDGET_APPLY_STYLE,
            ENTRY_WIDGET_APPLY_STYLE,
            hook_apply_style as *const () as usize,
            &ORIG_APPLY_STYLE,
        ),
    ];
    for &(name, rva, entry, hook, original) in hooks {
        unsafe { detour::install(name, b + rva, entry, hook, original) };
    }
}

unsafe fn as_container(base: usize, widget: *mut c_void) -> *mut c_void {
    if widget.is_null() || !is_pointer(widget as usize) {
        return std::ptr::null_mut();
    }
    type AsContainer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    let f: AsContainer = unsafe { std::mem::transmute(base + RVA_AS_CONTAINER) };
    unsafe { f(widget) }
}

unsafe fn container_children(base: usize, widget: *mut c_void) -> Option<(u32, *mut *mut c_void)> {
    let container = unsafe { as_container(base, widget) };
    if container.is_null() || !is_pointer(container as usize) {
        return None;
    }
    let count = read::<u32>(container as usize + 0x16C)?;
    let ptr = read::<usize>(container as usize + 0x170)?;
    if count == 0 || count > 64 || !is_pointer(ptr) {
        return None;
    }
    Some((count, ptr as *mut *mut c_void))
}

unsafe fn find_uitext(base: usize, node: *mut c_void, depth: u32) -> *mut c_void {
    if node.is_null() || !is_pointer(node as usize) || depth > 8 {
        return std::ptr::null_mut();
    }
    if read::<usize>(node as usize) == Some(base + VT_TEXT) {
        return node;
    }
    let Some((count, children)) = (unsafe { container_children(base, node) }) else {
        return std::ptr::null_mut();
    };
    for i in 0..count as usize {
        let child = unsafe { *children.add(i) };
        let found = unsafe { find_uitext(base, child, depth + 1) };
        if !found.is_null() {
            return found;
        }
    }
    std::ptr::null_mut()
}

unsafe fn locate_pill_parts(base: usize, pill_grid: usize) -> (usize, usize, usize, usize) {
    let (mut shard_container, mut trp_shard, mut txt_label, mut heat_ind) = (0, 0, 0, 0);
    let mut trp_seen = 0usize;
    if let Some((count, children)) = unsafe { container_children(base, pill_grid as *mut c_void) } {
        for i in 0..count as usize {
            let c = unsafe { *children.add(i) } as usize;
            let Some(vt) = read::<usize>(c) else { continue };
            if vt == base + VT_PANEL {
                if shard_container == 0 {
                    shard_container = c;
                } else {
                    heat_ind = c;
                }
            } else if vt == base + VT_TRAPEZOID {
                trp_seen += 1;
                if trp_seen == 2 {
                    trp_shard = c;
                }
            } else if vt == base + VT_TEXT && txt_label == 0 {
                txt_label = c;
            }
        }
    }
    (shard_container, trp_shard, txt_label, heat_ind)
}

unsafe fn collect_own_behaviours(node: *mut c_void, out: &mut Vec<usize>) {
    let Some(bset) = read::<usize>(node as usize + 0x78).filter(|&p| is_pointer(p)) else {
        return;
    };
    let Some(arr) = read::<usize>(bset).filter(|&p| is_pointer(p)) else {
        return;
    };
    let count = usize::from(read::<u16>(bset + 8).unwrap_or(0)).min(16);
    for i in 0..count {
        if let Some(b) = read::<usize>(arr + i * 8).filter(|&p| is_pointer(p)) {
            out.push(b);
        }
    }
}

fn widget_class_fields(base: usize, vt: usize) -> &'static [(usize, usize)] {
    OWNED_WIDGET_CLASS_FIELDS.iter().find(|(v, _)| base + v == vt).map_or(&[], |(_, f)| *f)
}

fn owned_beh_fields(base: usize, vt: usize) -> &'static [(usize, Owned)] {
    OWNED_BEHAVIOUR_FIELDS.iter().find(|(v, _)| base + v == vt).map_or(&[], |(_, f)| *f)
}

unsafe fn empty_field(node: *mut c_void, off: usize, count_at: usize) {
    unsafe { *((node as usize + off) as *mut usize) = 0 };
    if count_at != 0 {
        unsafe { *((node as usize + count_at) as *mut u64) = 0 };
    }
}

unsafe fn behaviour_alias_check(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) -> Option<(u32, usize)> {
    let mut sb = Vec::new();
    let mut cb = Vec::new();
    unsafe { collect_own_behaviours(src, &mut sb) };
    unsafe { collect_own_behaviours(clone, &mut cb) };
    if sb.len() != cb.len() {
        return None;
    }
    for (&s, &c) in sb.iter().zip(&cb) {
        if s == c {
            return Some((depth, 0x78));
        }
        let svt = read::<usize>(s).unwrap_or(0);
        let cvt = read::<usize>(c).unwrap_or(0);
        if svt == 0 || svt != cvt {
            continue;
        }
        for &(off, policy) in owned_beh_fields(base, svt) {
            let cv = read::<usize>(c + off).unwrap_or(0);
            let sv = read::<usize>(s + off).unwrap_or(0);
            if cv == 0 || cv != sv {
                continue;
            }
            match policy {
                Owned::Clear => unsafe { *((c + off) as *mut usize) = 0 },
                Owned::Reject => return Some((depth, off)),
            }
        }
    }
    None
}

unsafe fn clone_alias_check(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) -> Option<(u32, usize)> {
    if src.is_null() || clone.is_null() || depth > 8 {
        return None;
    }
    for off in OWNED_WIDGET_FIELDS {
        let cv = read::<usize>(clone as usize + off).unwrap_or(0);
        let sv = read::<usize>(src as usize + off).unwrap_or(0);
        if cv != 0 && cv == sv {
            return Some((depth, off));
        }
    }
    let ckey = read::<usize>(clone as usize + 0x80).unwrap_or(0);
    let skey = read::<usize>(src as usize + 0x80).unwrap_or(0);
    if ckey != 0 && ckey == skey {
        unsafe { *((clone as usize + 0x80) as *mut usize) = 0 };
    }
    if let Some(hit) = unsafe { behaviour_alias_check(base, src, clone, depth) } {
        return Some(hit);
    }
    let c_barr = read::<usize>(clone as usize + 0xB8).unwrap_or(0);
    let s_barr = read::<usize>(src as usize + 0xB8).unwrap_or(0);
    let c_bcnt = usize::from(read::<u16>(clone as usize + 0xC0).unwrap_or(0)).min(32);
    let s_bcnt = usize::from(read::<u16>(src as usize + 0xC0).unwrap_or(0)).min(32);
    if is_pointer(c_barr) && is_pointer(s_barr) {
        for i in 0..c_bcnt.min(s_bcnt) {
            let cb = read::<usize>(c_barr + i * 8).unwrap_or(0);
            let sb = read::<usize>(s_barr + i * 8).unwrap_or(0);
            if cb != 0 && cb == sb {
                return Some((depth, 0xB8));
            }
        }
    }

    let src_vt = read::<usize>(src as usize).unwrap_or(0);
    let clone_vt = read::<usize>(clone as usize).unwrap_or(0);
    if src_vt == 0 || src_vt != clone_vt {
        return Some((depth, 0));
    }
    for &(off, count_at) in widget_class_fields(base, src_vt) {
        let cv = read::<usize>(clone as usize + off).unwrap_or(0);
        let sv = read::<usize>(src as usize + off).unwrap_or(0);
        if cv != 0 && cv == sv {
            unsafe { empty_field(clone, off, count_at) };
        }
    }
    if src_vt == base + VT_TEXT {
        for off in OWNED_TEXT_FIELDS {
            let cv = read::<usize>(clone as usize + off).unwrap_or(0);
            let sv = read::<usize>(src as usize + off).unwrap_or(0);
            if cv != 0 && cv == sv {
                return Some((depth, off));
            }
        }
        return None;
    }
    let sc = unsafe { as_container(base, src) };
    let cc = unsafe { as_container(base, clone) };
    if sc.is_null() || cc.is_null() {
        return None;
    }
    for off in OWNED_CONTAINER_FIELDS {
        let cv = read::<usize>(cc as usize + off).unwrap_or(0);
        let sv = read::<usize>(sc as usize + off).unwrap_or(0);
        if cv != 0 && cv == sv {
            return Some((depth, off));
        }
    }
    let (Some((sn, sp)), Some((cn, cp))) = (unsafe { container_children(base, src) }, unsafe { container_children(base, clone) })
    else {
        return None;
    };
    for i in 0..sn.min(cn) as usize {
        if let Some(hit) = unsafe { clone_alias_check(base, *sp.add(i), *cp.add(i), depth + 1) } {
            return Some(hit);
        }
    }
    None
}

unsafe fn destroy_after_unshare(base: usize, src: *mut c_void, clone: *mut c_void) {
    unsafe fn unshare(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) {
        if src.is_null() || clone.is_null() || depth > 8 {
            return;
        }
        let zero_if_shared = |s: *mut c_void, c: *mut c_void, off: usize| {
            let cv = read::<usize>(c as usize + off).unwrap_or(0);
            let sv = read::<usize>(s as usize + off).unwrap_or(0);
            if cv != 0 && cv == sv {
                unsafe { *((c as usize + off) as *mut usize) = 0 };
            }
        };
        for off in OWNED_WIDGET_FIELDS {
            zero_if_shared(src, clone, off);
        }
        let src_vt = read::<usize>(src as usize).unwrap_or(0);
        let clone_vt = read::<usize>(clone as usize).unwrap_or(0);
        if src_vt == clone_vt {
            for &(off, count_at) in widget_class_fields(base, clone_vt) {
                let cv = read::<usize>(clone as usize + off).unwrap_or(0);
                let sv = read::<usize>(src as usize + off).unwrap_or(0);
                if cv != 0 && cv == sv {
                    unsafe { empty_field(clone, off, count_at) };
                }
            }
        }
        if src_vt == base + VT_TEXT {
            for off in OWNED_TEXT_FIELDS {
                zero_if_shared(src, clone, off);
            }
            return;
        }
        let sc = unsafe { as_container(base, src) };
        let cc = unsafe { as_container(base, clone) };
        if sc.is_null() || cc.is_null() {
            return;
        }
        if let (Some((sn, sp)), Some((cn, cp))) =
            (unsafe { container_children(base, src) }, unsafe { container_children(base, clone) })
        {
            for i in 0..sn.min(cn) as usize {
                unsafe { unshare(base, *sp.add(i), *cp.add(i), depth + 1) };
            }
        }
        for off in OWNED_CONTAINER_FIELDS {
            zero_if_shared(sc, cc, off);
        }
    }
    unsafe { unshare(base, src, clone, 0) };
    type DestroyWidget = unsafe extern "system" fn(*mut c_void);
    let destroy_widget: DestroyWidget = unsafe { std::mem::transmute(base + RVA_DESTROY_WIDGET) };
    unsafe { destroy_widget(clone) };
}

pub unsafe fn try_inject_from_items_text(base: usize, items_txt: usize) {
    if INJECT_DISABLED.load(Ordering::Acquire) || base == 0 || !is_pointer(items_txt) {
        return;
    }

    let mut found_pair: Option<(usize, usize, usize, usize)> = None;
    let mut cur = items_txt;
    for _ in 0..4 {
        let Some(parent) = read::<usize>(cur + 0x70).filter(|&p| is_pointer(p)) else {
            break;
        };
        if let Some((cnt, kids)) = unsafe { container_children(base, parent as *mut c_void) } {
            if cnt == 3 && (unsafe { *kids.add(2) } as usize) == cur {
                let wpn = unsafe { *kids.add(0) } as usize;
                let veh = unsafe { *kids.add(1) } as usize;
                found_pair = Some((wpn, veh, cur, parent));
                break;
            }
        }
        cur = parent;
    }
    let Some((src_wpn, pre_tab_veh, src_items, sp_tabs)) = found_pair else {
        return;
    };
    let veh_txt = unsafe { find_uitext(base, pre_tab_veh as *mut c_void, 0) } as usize;
    if !is_pointer(veh_txt) {
        return;
    }

    let Some((count, children)) = (unsafe { container_children(base, sp_tabs as *mut c_void) }) else {
        return;
    };
    if count != 3 {
        return;
    }
    for i in 0..count as usize {
        let c = unsafe { *children.add(i) };
        let t = unsafe { find_uitext(base, c, 0) };
        if !t.is_null() && read::<u32>(t as usize + 0x198) == Some(TXT_TAB_EMOTES) {
            return;
        }
    }
    if PILLS.lock().map(|g| g.iter().any(|p| p.sp_tabs == sp_tabs)).unwrap_or(true) {
        return;
    }

    type GetCloneDesc = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    type DeepCloneFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void, *mut c_void) -> u8;
    type InitWidgetFn = unsafe extern "system" fn(*mut c_void);
    type AssignIdFn = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
    type InsertChildFn = unsafe extern "system" fn(*mut c_void, *mut c_void, i32) -> u8;
    type DestroyWidget = unsafe extern "system" fn(*mut c_void);
    type RefreshText = unsafe extern "system" fn(*mut c_void) -> u8;

    let Some(vt_addr) = read::<usize>(pre_tab_veh).filter(|&p| is_pointer(p)) else {
        return;
    };
    let Some(get_desc_addr) = read::<usize>(vt_addr + 16).filter(|&p| is_pointer(p)) else {
        return;
    };
    let get_clone_desc: GetCloneDesc = unsafe { std::mem::transmute(get_desc_addr) };
    let clone_desc = unsafe { get_clone_desc(pre_tab_veh as *mut c_void) };
    let Some(reg_ptr) = read::<usize>(base + RVA_CLONE_REGISTRY).filter(|&p| is_pointer(p)) else {
        return;
    };
    if clone_desc.is_null() {
        return;
    }

    let deep_clone: DeepCloneFn = unsafe { std::mem::transmute(base + RVA_DEEP_CLONE) };
    let init_widget: InitWidgetFn = unsafe { std::mem::transmute(base + RVA_INIT_WIDGET) };
    let assign_unique_id: AssignIdFn = unsafe { std::mem::transmute(base + RVA_ASSIGN_UNIQUE_ID) };
    let insert_child: InsertChildFn = unsafe { std::mem::transmute(base + RVA_INSERT_CHILD) };
    let destroy_widget: DestroyWidget = unsafe { std::mem::transmute(base + RVA_DESTROY_WIDGET) };
    let refresh_text: RefreshText = unsafe { std::mem::transmute(base + RVA_UITEXT_REFRESH) };

    let mut cloned: *mut c_void = std::ptr::null_mut();
    let ok = unsafe { deep_clone(pre_tab_veh as *mut c_void, clone_desc, &mut cloned, reg_ptr as *mut c_void) };
    if ok == 0 || cloned.is_null() {
        tracing::warn!("lucia_emotes[tab]: deep clone of PRE_Tab_Vehicle failed");
        return;
    }
    unsafe { init_widget(cloned) };

    let cloned_text = unsafe { find_uitext(base, cloned, 0) };
    if cloned_text.is_null() {
        unsafe { destroy_widget(cloned) };
        return;
    }

    unsafe {
        let orig_1b0 = read::<usize>(veh_txt + 0x1B0).unwrap_or(0);
        let c190 = (cloned_text as usize + 0x190) as *mut usize;
        let c1b0 = (cloned_text as usize + 0x1B0) as *mut usize;
        if c190.read() != 0 {
            c190.write(0);
        }
        if c1b0.read() != 0 && c1b0.read() == orig_1b0 {
            c1b0.write(0);
        }
    }

    if let Some((depth, off)) = unsafe { clone_alias_check(base, pre_tab_veh as *mut c_void, cloned, 0) } {
        tracing::info!("lucia_emotes[tab]: clone shares owned field depth={depth} off={off:#x}; destroying safely");
        unsafe { destroy_after_unshare(base, pre_tab_veh as *mut c_void, cloned) };
        INJECT_DISABLED.store(true, Ordering::Release);
        return;
    }

    unsafe {
        *((cloned_text as usize + 0x198) as *mut u32) = TXT_TAB_EMOTES;
    }

    let Some((count_now, _)) = (unsafe { container_children(base, sp_tabs as *mut c_void) }) else {
        unsafe { destroy_widget(cloned) };
        return;
    };
    unsafe { assign_unique_id(sp_tabs as *mut c_void, cloned, count_now) };
    let inserted = unsafe { insert_child(sp_tabs as *mut c_void, cloned, 2) };
    if inserted == 0 {
        tracing::warn!("lucia_emotes[tab]: InsertChild into SP_Tabs failed; destroying clone");
        unsafe { destroy_widget(cloned) };
        return;
    }
    let refresh_ret = unsafe { refresh_text(cloned_text) };
    unsafe {
        invalidate_widget(base, cloned_text as usize, 0x616);
        invalidate_widget(base, cloned as usize, 0x16);
    }

    let (_, src_trp, src_txt, _) = unsafe { locate_pill_parts(base, pre_tab_veh) };
    let (items_shard, items_trp, items_txt, _) = unsafe { locate_pill_parts(base, src_items) };
    let (shard_container, trp_shard, txt_label, heat_ind) = unsafe { locate_pill_parts(base, cloned as usize) };
    let idx = PILL_NEXT_IDX.fetch_add(1, Ordering::Relaxed);
    let slot = idx % MAX_PILL_SLOTS;
    PILL_ALPHA_SRC[slot].store(pre_tab_veh, Ordering::Release);
    PILL_ALPHA_DST[slot].store(cloned as usize, Ordering::Release);
    let rec = PillRecord {
        idx,
        sp_tabs,
        src_wpn,
        src_veh: pre_tab_veh,
        src_trp,
        src_txt: if src_txt != 0 { src_txt } else { veh_txt },
        src_items,
        items_shard,
        items_trp,
        items_txt,
        cloned: cloned as usize,
        shard_container,
        trp_shard,
        txt_label: if txt_label != 0 { txt_label } else { cloned_text as usize },
        heat_ind,
    };
    register_watch(rec.src_wpn);
    register_watch(rec.src_veh);
    register_watch(rec.src_items);
    register_watch(rec.items_shard);
    register_watch(rec.items_trp);
    register_watch(rec.items_txt);
    register_watch(rec.cloned);
    register_watch(rec.shard_container);
    register_watch(rec.trp_shard);
    register_watch(rec.txt_label);
    register_watch(rec.heat_ind);
    if let Ok(mut g) = PILLS.lock() {
        g.retain(|p| is_pill_alive(base, p));
        g.push(rec);
    }
    HAS_PILLS.store(true, Ordering::Release);

    IN_VISUAL_SYNC.with(|c| c.set(true));
    unsafe { sync_one_pill_ui(base, &rec, None) };
    IN_VISUAL_SYNC.with(|c| c.set(false));

    tracing::info!(
        "lucia_emotes[tab]: INJECTED visible 4th tab 'EMOTES' into SP_Tabs @ {sp_tabs:#x} (cloned={:#x}, shard={shard_container:#x}, trp={trp_shard:#x}, txt={:#x}, alpha={}, refresh_ret={refresh_ret}, 1b0={:#x})",
        cloned as usize,
        rec.txt_label,
        read::<u8>(pre_tab_veh + 0x157).unwrap_or(0),
        read::<usize>(rec.txt_label + 0x1B0).unwrap_or(0)
    );
}
