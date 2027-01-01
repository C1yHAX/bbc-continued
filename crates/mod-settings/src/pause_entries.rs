use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::{detour, memory};

use crate::switches;

const RVA_TEXT_LOOKUP: usize = 0x0375_D280;
const PROLOGUE_TEXT_LOOKUP: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x45, 0x31, 0xC9, 0x31, 0xF6];

const RVA_PATH_KEY: usize = 0x01A3_F210;
const VT_SP_FOCUS_GROUP: usize = 0x061B_9F10;

const RVA_FOCUSABLE_SET_FOCUSED: usize = 0x0230_B020;

const SLOT_PAGE_HOST_ENTER: u32 = 0x062F_6DA8;
const SLOT_PAGE_HOST_EXIT: u32 = 0x062F_6DB0;
const SLOT_LAUNCH_NODE_EXEC: u32 = 0x0658_E8D0;

const RVA_RESOLVE_HASH: usize = 0x0001_9DA0;
const RVA_LOOKUP_UIVIEW: usize = 0x0169_DA90;
const RVA_AS_CONTAINER: usize = 0x0059_3240;
const RVA_CLONE_REGISTRY: usize = 0x0697_35F0;
const RVA_DEEP_CLONE: usize = 0x019D_49E0;
const RVA_INIT_WIDGET: usize = 0x0195_C2C0;
const RVA_ASSIGN_UNIQUE_ID: usize = 0x0066_BD60;
const RVA_INSERT_CHILD: usize = 0x0199_8580;
const RVA_DESTROY_WIDGET: usize = 0x006B_9A90;
const RVA_UITEXT_REFRESH: usize = 0x00B8_51E0;

const VT_LIST_PANEL: usize = 0x0631_AD00;
const VT_SIDEBAR_BUTTON: usize = 0x0631_0470;
const VT_TEXT: usize = 0x061A_2C90;
const VT_FOCUSABLE_BEH: usize = 0x061B_9AE0;
const VT_BUTTON_ACTION_BEH: usize = 0x061B_ED90;
const PAUSE_LANDING_PAGE_KEY: u32 = 0xEC21_20BE;
const SIDEBAR_STACK_PANEL_ID: u32 = 0x2482_E34C;
const HASH_SETTINGS_LABEL: u32 = 0x2226_FB22;
const HASH_LARP_SETTINGS_LABEL: u32 = 0x5386_0577;
const APP_HASH_SETTINGS_MENU: u32 = 0x7241_7E17;
const EVENT_OPEN_SETTINGS: u32 = 0x0FD0_408D;

const HASH_MODS: u32 = 0xBEBD_0007;
const APP_MODS: u32 = 0xBEBD_00A2;

const ENTRIES: [(u32, u32); 1] = [(HASH_MODS, APP_MODS)];

const INJECT_MAX_TRIES: u32 = 240;

static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_TEXT_LOOKUP: AtomicUsize = AtomicUsize::new(0);
static ORIG_PAGE_HOST_ENTER: AtomicUsize = AtomicUsize::new(0);
static ORIG_PAGE_HOST_EXIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_LAUNCH_NODE_EXEC: AtomicUsize = AtomicUsize::new(0);

const MAX_BEHS: usize = 48;
static ENTRY_BEHS: [[AtomicUsize; MAX_BEHS]; 1] = [const { [const { AtomicUsize::new(0) }; MAX_BEHS] }; 1];
static SETTINGS_BEHS: [AtomicUsize; MAX_BEHS] = [const { AtomicUsize::new(0) }; MAX_BEHS];
static LAST_FOCUS: AtomicU32 = AtomicU32::new(0);
static FOCUS_GROUP: AtomicUsize = AtomicUsize::new(0);
static BUTTONS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static KEYS: std::sync::Mutex<[Vec<(u32, u32)>; 2]> = std::sync::Mutex::new([Vec::new(), Vec::new()]);
static HOST_LOGS: AtomicU32 = AtomicU32::new(0);
static LAST_FOCUS_MS: AtomicU64 = AtomicU64::new(0);

static LAUNCH_TRACES: AtomicU32 = AtomicU32::new(0);

static PAUSE_LANDING_ACTIVE: AtomicBool = AtomicBool::new(false);
static INJECT_DONE: AtomicBool = AtomicBool::new(false);
static INJECT_TRIES: AtomicU32 = AtomicU32::new(0);
static INJECT_DISABLED: AtomicBool = AtomicBool::new(false);

unsafe fn lookup_live_pause_view(base: usize) -> *mut c_void {
    type ResolveHash = unsafe extern "system" fn(u32, *mut u32);
    type LookupView = unsafe extern "system" fn(u32) -> *mut c_void;
    let resolve: ResolveHash = unsafe { std::mem::transmute(base + RVA_RESOLVE_HASH) };
    let lookup: LookupView = unsafe { std::mem::transmute(base + RVA_LOOKUP_UIVIEW) };
    let mut resolved = 0u32;
    unsafe { resolve(PAUSE_LANDING_PAGE_KEY, &mut resolved) };
    if resolved == 0 {
        return std::ptr::null_mut();
    }
    unsafe { lookup(resolved) }
}

unsafe fn as_container(base: usize, widget: *mut c_void) -> *mut c_void {
    if widget.is_null() {
        return std::ptr::null_mut();
    }
    type AsContainer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    let f: AsContainer = unsafe { std::mem::transmute(base + RVA_AS_CONTAINER) };
    unsafe { f(widget) }
}

unsafe fn container_children(base: usize, widget: *mut c_void) -> Option<(u32, *mut *mut c_void)> {
    let container = unsafe { as_container(base, widget) };
    if container.is_null() {
        return None;
    }
    let count = unsafe { *((container as usize + 0x16C) as *const u32) };
    let ptr = unsafe { *((container as usize + 0x170) as *const *mut *mut c_void) };
    if count == 0 || count > 256 || ptr.is_null() {
        return None;
    }
    Some((count, ptr))
}

unsafe fn find_sidebar_stack_panel(base: usize, node: *mut c_void, depth: u32) -> *mut c_void {
    if node.is_null() || depth > 16 {
        return std::ptr::null_mut();
    }
    let vt = unsafe { *(node as *const usize) };
    if vt == base + VT_LIST_PANEL {
        let id = unsafe { *((node as usize + 0x134) as *const u32) };
        if id == SIDEBAR_STACK_PANEL_ID {
            return node;
        }
    }
    let Some((count, children)) = (unsafe { container_children(base, node) }) else {
        return std::ptr::null_mut();
    };
    for i in 0..count as usize {
        let found = unsafe { find_sidebar_stack_panel(base, *children.add(i), depth + 1) };
        if !found.is_null() {
            return found;
        }
    }
    std::ptr::null_mut()
}

unsafe fn find_button_uitext(base: usize, node: *mut c_void, depth: u32) -> *mut c_void {
    if node.is_null() || depth > 8 {
        return std::ptr::null_mut();
    }
    let vt = unsafe { *(node as *const usize) };
    if vt == base + VT_TEXT {
        return node;
    }
    let Some((count, children)) = (unsafe { container_children(base, node) }) else {
        return std::ptr::null_mut();
    };
    for i in 0..count as usize {
        let found = unsafe { find_button_uitext(base, *children.add(i), depth + 1) };
        if !found.is_null() {
            return found;
        }
    }
    std::ptr::null_mut()
}

unsafe fn button_behaviours(base: usize, button: *mut c_void) -> (usize, usize) {
    let bset = unsafe { *((button as usize + 0x78) as *const *const c_void) };
    if bset.is_null() {
        return (0, 0);
    }
    let arr = unsafe { *(bset as *const *const usize) };
    let count = usize::from(unsafe { *((bset as usize + 8) as *const u16) }).min(16);
    if arr.is_null() {
        return (0, 0);
    }
    let (mut action, mut focus) = (0usize, 0usize);
    for i in 0..count {
        let b = unsafe { *arr.add(i) };
        if b == 0 {
            continue;
        }
        let vt = unsafe { *(b as *const usize) };
        if vt == base + VT_BUTTON_ACTION_BEH && action == 0 {
            action = b;
        } else if vt == base + VT_FOCUSABLE_BEH && focus == 0 {
            focus = b;
        }
    }
    (action, focus)
}

/// Some starters add rows of their own that are copies of Settings. They keep its label but do something else.
unsafe fn opens_settings(base: usize, button: *mut c_void) -> bool {
    let mut behaviours = Vec::new();
    unsafe { collect_own_behaviours(button, &mut behaviours) };
    behaviours.into_iter().any(|behaviour| unsafe {
        *(behaviour as *const usize) == base + VT_BUTTON_ACTION_BEH && *((behaviour + 0x78) as *const u32) == EVENT_OPEN_SETTINGS
    })
}

const OWNED_WIDGET_FIELDS: [usize; 8] = [0x78, 0x90, 0xB8, 0xE8, 0xF0, 0xF8, 0x100, 0x140];
const OWNED_CONTAINER_FIELDS: [usize; 3] = [0x160, 0x170, 0x1B0];
const OWNED_TEXT_FIELDS: [usize; 2] = [0x168, 0x1B8];

unsafe fn clone_alias_check(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) -> Option<(u32, usize)> {
    if src.is_null() || clone.is_null() || depth > 8 {
        return None;
    }
    let read = |p: *mut c_void, off: usize| unsafe { *((p as usize + off) as *const usize) };
    for off in OWNED_WIDGET_FIELDS {
        let v = read(clone, off);
        if v != 0 && v == read(src, off) {
            return Some((depth, off));
        }
    }
    let key = read(clone, 0x80);
    if key != 0 && key == read(src, 0x80) {
        unsafe { *((clone as usize + 0x80) as *mut usize) = 0 };
    }
    if let Some(hit) = unsafe { behaviour_alias_check(base, src, clone, depth) } {
        return Some(hit);
    }
    let src_vt = unsafe { *(src as *const usize) };
    let clone_vt = unsafe { *(clone as *const usize) };
    if src_vt != clone_vt {
        return Some((depth, 0));
    }
    for &(off, count_at) in widget_class_fields(base, src_vt) {
        let v = read(clone, off);
        if v != 0 && v == read(src, off) {
            unsafe { empty_field(clone, off, count_at) };
            tracing::info!(
                depth,
                vt = format_args!("{:#x}", src_vt.wrapping_sub(base)),
                field = format_args!("{off:#x}"),
                "pause_menu: clone widget shared an owned field with Settings; the clone's is now its own (empty)"
            );
        }
    }
    if src_vt == base + VT_TEXT {
        for off in OWNED_TEXT_FIELDS {
            let v = read(clone, off);
            if v != 0 && v == read(src, off) {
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
        let v = read(cc, off);
        if v != 0 && v == read(sc, off) {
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

const OWNED_WIDGET_CLASS_FIELDS: &[(usize, &[(usize, usize)])] = &[
    (0x0631_00A0, &[(0x1C8, 0x1C0), (0x1D8, 0x1D0)]),
    (0x061A_0F90, &[(0x178, 0), (0x170, 0), (0x168, 0)]),
    (0x061A_7660, &[(0x170, 0), (0x168, 0)]),
];

fn widget_class_fields(base: usize, vt: usize) -> &'static [(usize, usize)] {
    OWNED_WIDGET_CLASS_FIELDS.iter().find(|(v, _)| base + v == vt).map_or(&[], |(_, f)| *f)
}

unsafe fn empty_field(node: *mut c_void, off: usize, count_at: usize) {
    unsafe { *((node as usize + off) as *mut usize) = 0 };
    if count_at != 0 {
        unsafe { *((node as usize + count_at) as *mut u64) = 0 };
    }
}

fn owned_fields(base: usize, vt: usize) -> &'static [(usize, Owned)] {
    OWNED_BEHAVIOUR_FIELDS.iter().find(|(v, _)| base + v == vt).map_or(&[], |(_, f)| *f)
}

unsafe fn behaviour_alias_check(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) -> Option<(u32, usize)> {
    let mut sb = Vec::new();
    let mut cb = Vec::new();
    unsafe { collect_own_behaviours(src, &mut sb) };
    unsafe { collect_own_behaviours(clone, &mut cb) };
    if sb.len() != cb.len() {
        tracing::warn!(depth, stock = sb.len(), clone = cb.len(), "pause_menu: clone has a different behaviour count");
        return None;
    }
    let image = base..base + 0x0B00_0000;
    for (&s, &c) in sb.iter().zip(&cb) {
        if s == c {
            tracing::warn!(depth, beh = format_args!("{s:#x}"), "pause_menu: clone SHARES a behaviour object with Settings");
            return Some((depth, 0x78));
        }
        let svt = unsafe { *(s as *const usize) };
        let cvt = unsafe { *(c as *const usize) };
        if svt != cvt {
            continue;
        }
        let read = |p: usize, off: usize| unsafe { *((p + off) as *const usize) };
        for &(off, policy) in owned_fields(base, svt) {
            let v = read(c, off);
            if v == 0 || v != read(s, off) {
                continue;
            }
            match policy {
                Owned::Clear => {
                    unsafe { *((c + off) as *mut usize) = 0 };
                    tracing::warn!(
                        depth,
                        vt = format_args!("{:#x}", svt.wrapping_sub(base)),
                        field = format_args!("{off:#x}"),
                        "pause_menu: clone behaviour shared an owned buffer with Settings; cleared in the clone"
                    );
                }
                Owned::Reject => {
                    tracing::warn!(
                        depth,
                        vt = format_args!("{:#x}", svt.wrapping_sub(base)),
                        field = format_args!("{off:#x}"),
                        "pause_menu: clone behaviour shares an owned node with Settings; entry not added"
                    );
                    return Some((depth, off));
                }
            }
        }
        for off in (0x30..0x100).step_by(8) {
            let v = read(c, off);
            if v != 0 && v == read(s, off) && v % 8 == 0 && v >= 0x1_0000_0000 && v < 0x8_0000_0000 && !image.contains(&v) {
                tracing::info!(
                    depth,
                    vt = format_args!("{:#x}", svt.wrapping_sub(base)),
                    field = format_args!("{off:#x}"),
                    value = format_args!("{v:#x}"),
                    "pause_menu: clone behaviour field equal to Settings' (shared heap pointer?)"
                );
            }
        }
    }
    None
}

unsafe fn clone_settings_button(
    base: usize,
    stack_panel: *mut c_void,
    settings_btn: *mut c_void,
    settings_text: *mut c_void,
    label_hash: u32,
    dst_idx: u32,
) -> *mut c_void {
    type GetCloneDesc = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    type DeepCloneFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void, *mut c_void) -> u8;
    type InitWidgetFn = unsafe extern "system" fn(*mut c_void);
    type AssignIdFn = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
    type InsertChildFn = unsafe extern "system" fn(*mut c_void, *mut c_void, i32) -> u8;
    type DestroyWidget = unsafe extern "system" fn(*mut c_void);
    type RefreshText = unsafe extern "system" fn(*mut c_void) -> u8;
    type SetFocused = unsafe extern "system" fn(*mut c_void, u8) -> u8;

    let btn_vt = unsafe { *(settings_btn as *const *const usize) };
    if btn_vt.is_null() {
        return std::ptr::null_mut();
    }
    let get_clone_desc: GetCloneDesc = unsafe { std::mem::transmute(*btn_vt.add(2)) };
    let clone_desc = unsafe { get_clone_desc(settings_btn) };
    let clone_registry = unsafe { *((base + RVA_CLONE_REGISTRY) as *const *mut c_void) };
    if clone_desc.is_null() || clone_registry.is_null() {
        return std::ptr::null_mut();
    }
    let deep_clone: DeepCloneFn = unsafe { std::mem::transmute(base + RVA_DEEP_CLONE) };
    let init_widget: InitWidgetFn = unsafe { std::mem::transmute(base + RVA_INIT_WIDGET) };
    let assign_unique_id: AssignIdFn = unsafe { std::mem::transmute(base + RVA_ASSIGN_UNIQUE_ID) };
    let insert_child: InsertChildFn = unsafe { std::mem::transmute(base + RVA_INSERT_CHILD) };
    let destroy_widget: DestroyWidget = unsafe { std::mem::transmute(base + RVA_DESTROY_WIDGET) };
    let refresh_text: RefreshText = unsafe { std::mem::transmute(base + RVA_UITEXT_REFRESH) };

    let mut cloned: *mut c_void = std::ptr::null_mut();
    let ok = unsafe { deep_clone(settings_btn, clone_desc, &mut cloned, clone_registry) };
    if ok == 0 || cloned.is_null() {
        tracing::warn!("pc_settings: deep clone of the Settings button failed");
        return std::ptr::null_mut();
    }
    unsafe { init_widget(cloned) };

    let cloned_text = unsafe { find_button_uitext(base, cloned, 0) };
    if cloned_text.is_null() {
        tracing::warn!("pc_settings: cloned button has no text widget; destroying clone");
        unsafe { destroy_widget(cloned) };
        return std::ptr::null_mut();
    }

    unsafe {
        let orig_190 = *((settings_text as usize + 0x190) as *const usize);
        let orig_1b0 = *((settings_text as usize + 0x1B0) as *const usize);
        let c190 = (cloned_text as usize + 0x190) as *mut usize;
        let c1b0 = (cloned_text as usize + 0x1B0) as *mut usize;
        if c190.read() != 0 && (c190.read() == orig_190 || orig_190 == 0) {
            c190.write(0);
        }
        if c1b0.read() != 0 && c1b0.read() == orig_1b0 {
            c1b0.write(0);
        }
    }

    if let Some((depth, off)) = unsafe { clone_alias_check(base, settings_btn, cloned, 0) } {
        tracing::warn!(
            depth,
            field = format_args!("{off:#x}"),
            "pc_settings: clone shares an owned pointer with Settings; entry NOT added (disabled for this run)"
        );
        unsafe { destroy_after_unshare(base, settings_btn, cloned) };
        INJECT_DISABLED.store(true, Ordering::Release);
        return std::ptr::null_mut();
    }

    unsafe {
        *((cloned_text as usize + 0x198) as *mut u32) = label_hash;
    }
    let Some((count_now, _)) = (unsafe { container_children(base, stack_panel) }) else {
        unsafe { destroy_widget(cloned) };
        return std::ptr::null_mut();
    };
    unsafe { assign_unique_id(stack_panel, cloned, count_now) };
    let inserted = unsafe { insert_child(stack_panel, cloned, dst_idx as i32) };
    if inserted == 0 {
        tracing::warn!("pc_settings: child insert failed; destroying clone");
        unsafe { destroy_widget(cloned) };
        return std::ptr::null_mut();
    }
    let _ = unsafe { refresh_text(cloned_text) };

    let (_, focus) = unsafe { button_behaviours(base, cloned) };
    if focus != 0 && unsafe { *((focus + 0x40) as *const u8) } != 0 {
        let set_focused: SetFocused = unsafe { std::mem::transmute(base + RVA_FOCUSABLE_SET_FOCUSED) };
        let _ = unsafe { set_focused(focus as *mut c_void, 0) };
    }
    cloned
}

unsafe fn destroy_after_unshare(base: usize, src: *mut c_void, clone: *mut c_void) {
    unsafe fn unshare(base: usize, src: *mut c_void, clone: *mut c_void, depth: u32) {
        if src.is_null() || clone.is_null() || depth > 8 {
            return;
        }
        let zero_if_shared = |s: *mut c_void, c: *mut c_void, off: usize| unsafe {
            let cp = (c as usize + off) as *mut usize;
            if cp.read() != 0 && cp.read() == *((s as usize + off) as *const usize) {
                cp.write(0);
            }
        };
        for off in OWNED_WIDGET_FIELDS {
            zero_if_shared(src, clone, off);
        }
        let node_vt = unsafe { *(clone as *const usize) };
        if node_vt == unsafe { *(src as *const usize) } {
            for &(off, count_at) in widget_class_fields(base, node_vt) {
                let (c, sv) = unsafe { (*((clone as usize + off) as *const usize), *((src as usize + off) as *const usize)) };
                if c != 0 && c == sv {
                    unsafe { empty_field(clone, off, count_at) };
                }
            }
        }
        let (cset, sset) = unsafe { (*((clone as usize + 0x78) as *const usize), *((src as usize + 0x78) as *const usize)) };
        if cset != 0 && sset != 0 && cset != sset {
            let (carr, sarr) = unsafe { (*(cset as *const usize), *(sset as *const usize)) };
            let n = usize::from(unsafe { *((cset + 8) as *const u16) })
                .min(usize::from(unsafe { *((sset + 8) as *const u16) }))
                .min(16);
            if carr != 0 && sarr != 0 && carr != sarr {
                for i in 0..n {
                    let (c, sb) = unsafe { (*((carr + i * 8) as *const usize), *((sarr + i * 8) as *const usize)) };
                    if c == 0 {
                        continue;
                    }
                    if c == sb {
                        unsafe { *((carr + i * 8) as *mut usize) = 0 };
                        continue;
                    }
                    let cvt = unsafe { *(c as *const usize) };
                    if sb != 0 && unsafe { *(sb as *const usize) } == cvt {
                        for &(off, _) in owned_fields(base, cvt) {
                            let cp = (c + off) as *mut usize;
                            if unsafe { cp.read() } != 0 && unsafe { cp.read() } == unsafe { *((sb + off) as *const usize) } {
                                unsafe { cp.write(0) };
                            }
                        }
                    }
                }
            }
        }
        let src_vt = unsafe { *(src as *const usize) };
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
        let kids = (unsafe { container_children(base, src) }, unsafe { container_children(base, clone) });
        if let (Some((sn, sp)), Some((cn, cp))) = kids {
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

unsafe fn collect_behaviours(base: usize, node: *mut c_void, depth: u32, out: &mut Vec<usize>) {
    if node.is_null() || depth > 8 || out.len() >= MAX_BEHS {
        return;
    }
    let bset = unsafe { *((node as usize + 0x78) as *const usize) };
    if bset != 0 {
        let arr = unsafe { *(bset as *const usize) };
        let count = usize::from(unsafe { *((bset + 8) as *const u16) }).min(16);
        if arr != 0 {
            for i in 0..count {
                let b = unsafe { *((arr + i * 8) as *const usize) };
                if b != 0 && out.len() < MAX_BEHS && !out.contains(&b) {
                    out.push(b);
                }
            }
        }
    }
    if let Some((n, kids)) = unsafe { container_children(base, node) } {
        for i in 0..n as usize {
            unsafe { collect_behaviours(base, *kids.add(i), depth + 1, out) };
        }
    }
}

unsafe fn collect_own_behaviours(node: *mut c_void, out: &mut Vec<usize>) {
    let bset = unsafe { *((node as usize + 0x78) as *const usize) };
    if bset == 0 {
        return;
    }
    let arr = unsafe { *(bset as *const usize) };
    let count = usize::from(unsafe { *((bset + 8) as *const u16) }).min(16);
    if arr == 0 {
        return;
    }
    for i in 0..count {
        let b = unsafe { *((arr + i * 8) as *const usize) };
        if b != 0 {
            out.push(b);
        }
    }
}

unsafe fn subtree_classes(base: usize, node: *mut c_void, depth: u32, out: &mut Vec<String>) {
    if node.is_null() || depth > 8 || out.len() >= 32 {
        return;
    }
    let vt = unsafe { *(node as *const usize) }.wrapping_sub(base);
    out.push(format!("d{depth}:{vt:#x}"));
    if let Some((n, kids)) = unsafe { container_children(base, node) } {
        for i in 0..n as usize {
            unsafe { subtree_classes(base, *kids.add(i), depth + 1, out) };
        }
    }
}

unsafe fn collect_keys(base: usize, node: *mut c_void, depth: u32, out: &mut Vec<(u32, u32)>) {
    if node.is_null() || depth > 8 || out.len() >= 64 {
        return;
    }
    let a = unsafe { *((node as usize + 0x80) as *const u32) };
    let b = unsafe { *((node as usize + 0x84) as *const u32) };
    if a != 0 {
        out.push((a, b));
    }
    if let Some((n, kids)) = unsafe { container_children(base, node) } {
        for i in 0..n as usize {
            unsafe { collect_keys(base, *kids.add(i), depth + 1, out) };
        }
    }
}

unsafe fn focused_button(base: usize) -> (u32, String) {
    let group = FOCUS_GROUP.load(Ordering::Acquire);
    if group == 0 || unsafe { *(group as *const usize) } != base + VT_SP_FOCUS_GROUP {
        return (0, "no focus group".into());
    }
    let path = unsafe { *((group + 0x78) as *const usize) };
    let count = unsafe { *((group + 0x80) as *const usize) };
    if path == 0 || count == 0 || count > 32 {
        return (0, format!("path {path:#x} count {count}"));
    }
    let ids: Vec<String> = (0..count).map(|i| format!("{:#x}", unsafe { *((path + i * 4) as *const u32) })).collect();
    type PathKey = unsafe extern "system" fn(usize, usize, *mut [u32; 2]);
    let path_key: PathKey = unsafe { std::mem::transmute(base + RVA_PATH_KEY) };
    let mut key = [0u32; 2];
    unsafe { path_key(path, count, &mut key) };
    let key = (key[0], key[1]);
    let keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
    for (k, code) in [(0usize, 1u32), (1, 2)] {
        if keys[k].contains(&key) {
            return (code, format!("path [{}] key {:#x}/{:#x}", ids.join(" "), key.0, key.1));
        }
    }
    if let Some(code) = sidebar_rows().lock().ok().and_then(|r| r.lookup(key)) {
        return (code, format!("script entry {code}"));
    }
    (3, format!("path [{}] key {:#x}/{:#x} (mods {:?}, settings {:?})", ids.join(" "), key.0, key.1, keys[0], keys[1]))
}

fn store_behaviours(slots: &[AtomicUsize; MAX_BEHS], list: &[usize]) {
    for (i, slot) in slots.iter().enumerate() {
        slot.store(list.get(i).copied().unwrap_or(0), Ordering::Release);
    }
}

fn clear_behaviours() {
    for set in &ENTRY_BEHS {
        store_behaviours(set, &[]);
    }
    store_behaviours(&SETTINGS_BEHS, &[]);
}

include!("pause_ui.rs");
unsafe fn inject_entries(base: usize) -> bool {
    let view = unsafe { lookup_live_pause_view(base) };
    if view.is_null() {
        return false;
    }
    let stack_panel = unsafe { find_sidebar_stack_panel(base, view, 0) };
    if stack_panel.is_null() {
        return false;
    }
    let Some((count, children)) = (unsafe { container_children(base, stack_panel) }) else {
        return false;
    };
    let mut settings: Option<(u32, *mut c_void, *mut c_void)> = None;
    let mut present = [std::ptr::null_mut::<c_void>(); ENTRIES.len()];
    let mut script_present = [std::ptr::null_mut::<c_void>(); SCRIPT_COUNT];
    for i in 0..count as usize {
        let child = unsafe { *children.add(i) };
        if child.is_null() || unsafe { *(child as *const usize) } != base + VT_SIDEBAR_BUTTON {
            continue;
        }
        let text = unsafe { find_button_uitext(base, child, 0) };
        if text.is_null() {
            continue;
        }
        let label = unsafe { *((text as usize + 0x198) as *const u32) };
        if let Some(slot) = script_present.get_mut(label.wrapping_sub(sidebar::LABEL) as usize) {
            *slot = child;
        }
        if label == HASH_SETTINGS_LABEL && settings.is_none_or(|(_, found, _)| !unsafe { opens_settings(base, found) }) {
            settings = Some((i as u32, child, text));
        }
        for (k, (hash, _)) in ENTRIES.iter().enumerate() {
            if label == *hash {
                present[k] = child;
            }
        }
    }
    let Some((settings_idx, settings_btn, settings_text)) = settings else {
        return false;
    };
    let mut panel_behs = Vec::new();
    unsafe { collect_own_behaviours(stack_panel, &mut panel_behs) };
    let group = panel_behs.iter().copied().find(|&b| unsafe { *(b as *const usize) } == base + VT_SP_FOCUS_GROUP).unwrap_or(0);
    FOCUS_GROUP.store(group, Ordering::Release);
    BUTTONS[1].store(settings_btn as usize, Ordering::Release);
    let mut settings_behs = Vec::new();
    unsafe { collect_behaviours(base, settings_btn, 0, &mut settings_behs) };
    store_behaviours(&SETTINGS_BEHS, &settings_behs);
    BUTTONS[0].store(0, Ordering::Release);
    let mut slot = settings_idx + 1;
    if (slot as usize) < (count as usize) {
        let next_child = unsafe { *children.add(slot as usize) };
        if !next_child.is_null() && unsafe { *(next_child as *const usize) } == base + VT_SIDEBAR_BUTTON {
            let next_text = unsafe { find_button_uitext(base, next_child, 0) };
            if !next_text.is_null() && unsafe { *((next_text as usize + 0x198) as *const u32) } == HASH_LARP_SETTINGS_LABEL {
                slot += 1;
            }
        }
    }
    let mut added = 0u32;
    let mut counts = [0usize; 1];
    for (k, (hash, app)) in ENTRIES.iter().enumerate() {
        if *app == APP_MODS && switches::tabs().is_empty() {
            continue;
        }
        let button = if !present[k].is_null() {
            present[k]
        } else {
            if INJECT_DISABLED.load(Ordering::Acquire) {
                break;
            }
            let b = unsafe { clone_settings_button(base, stack_panel, settings_btn, settings_text, *hash, slot) };
            if b.is_null() {
                break;
            }
            added += 1;
            b
        };
        BUTTONS[k].store(button as usize, Ordering::Release);
        let mut behs = Vec::new();
        unsafe { collect_behaviours(base, button, 0, &mut behs) };
        behs.retain(|b| !settings_behs.contains(b));
        counts[k] = behs.len();
        store_behaviours(&ENTRY_BEHS[k], &behs);
        slot += 1;
    }
    added += unsafe { insert_script_buttons(base, stack_panel, settings_btn, settings_text, script_present, slot) };
    LAST_FOCUS.store(0, Ordering::Release);
    {
        let mut keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
        for (k, slot) in keys.iter_mut().enumerate() {
            slot.clear();
            let button = BUTTONS[k].load(Ordering::Acquire);
            if button != 0 {
                unsafe { collect_keys(base, button as *mut c_void, 0, slot) };
            }
        }
    }
    let key_counts = {
        let keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
        (keys[0].len(), keys[1].len())
    };
    {
        let mut classes = Vec::new();
        unsafe { subtree_classes(base, settings_btn, 0, &mut classes) };
        tracing::info!(widgets = %classes.join(" "), "pause_menu: widget classes inside the Settings button (and its copies)");
    }
    let focusables = |set: &[AtomicUsize; MAX_BEHS]| focus_flags(base, set).2;
    tracing::info!(
        added,
        settings_idx,
        focusable = ?(focusables(&ENTRY_BEHS[0]), focusables(&SETTINGS_BEHS)),
        focus_group = format_args!("{group:#x}"),
        keys = ?key_counts,
        settings_behaviours = settings_behs.len(),
        mod_entry_behaviours = counts[0],
        "pause_menu: Mod Settings entry ready below Settings"
    );
    true
}

static LABELS: std::sync::Mutex<Vec<(u32, &'static std::ffi::CStr)>> = std::sync::Mutex::new(Vec::new());

const DYN_RING_SLOTS: usize = 512;
const DYN_BUF_LEN: usize = 256;

struct DynRing {
    ring: Box<[[u8; DYN_BUF_LEN]; DYN_RING_SLOTS]>,
    next: usize,
    entries: Vec<(u32, *const c_char)>,
}

unsafe impl Send for DynRing {}

static DYN_LABELS: std::sync::OnceLock<std::sync::Mutex<DynRing>> = std::sync::OnceLock::new();

fn dyn_labels() -> &'static std::sync::Mutex<DynRing> {
    DYN_LABELS.get_or_init(|| {
        std::sync::Mutex::new(DynRing { ring: Box::new([[0u8; DYN_BUF_LEN]; DYN_RING_SLOTS]), next: 0, entries: Vec::new() })
    })
}

pub fn set_dynamic_label(hash: u32, text: Option<&str>) {
    let translated = text.map(crate::lang::tr);
    let text = translated.as_deref();
    let mut d = dyn_labels().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = text {
        let cleaned: String = s.chars().filter(|&c| c != '\0').collect();
        let mut end = cleaned.len().min(DYN_BUF_LEN - 1);
        while end > 0 && !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        let bytes = &cleaned.as_bytes()[..end];
        if let Some(&(_, ptr)) = d.entries.iter().find(|(h, _)| *h == hash) {
            let cur = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_bytes();
            if cur == bytes {
                return;
            }
        }
        let slot = d.next;
        d.next = (d.next + 1) % DYN_RING_SLOTS;
        let buf = &mut d.ring[slot];
        buf[..bytes.len()].copy_from_slice(bytes);
        buf[bytes.len()] = 0;
        let ptr = buf.as_ptr() as *const c_char;
        d.entries.retain(|(h, p)| *h != hash && *p != ptr);
        d.entries.push((hash, ptr));
    } else {
        d.entries.retain(|(h, _)| *h != hash);
    }
}

pub fn set_label(hash: u32, text: Option<&'static std::ffi::CStr>) {
    let mut l = LABELS.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|(h, _)| *h != hash);
    if let Some(t) = text {
        l.push((hash, t));
    }
}

unsafe extern "system" fn hook_text_lookup(ctx: *mut c_void, hash: u32, flag: u32) -> *const c_char {
    if let Some(m) = DYN_LABELS.get()
        && let Ok(d) = m.try_lock()
        && let Some(&(_, ptr)) = d.entries.iter().find(|(h, _)| *h == hash)
    {
        return ptr;
    }
    if let Ok(l) = LABELS.try_lock()
        && let Some((_, t)) = l.iter().find(|(h, _)| *h == hash)
    {
        return crate::lang::static_label(t).as_ptr();
    }
    if hash == HASH_MODS {
        return if crate::lang::is_zh() { c"模组设置".as_ptr() } else { c"Mod Settings".as_ptr() };
    }
    if let Some(text) = crate::native_screen::text_for(hash) {
        return text;
    }
    type Orig = unsafe extern "system" fn(*mut c_void, u32, u32) -> *const c_char;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_TEXT_LOOKUP.load(Ordering::Acquire)) };
    unsafe { orig(ctx, hash, flag) }
}

unsafe extern "system" fn hook_page_enter(host: *mut c_void, a1: usize, a2: usize, a3: usize) -> usize {
    type Orig = unsafe extern "system" fn(*mut c_void, usize, usize, usize) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_PAGE_HOST_ENTER.load(Ordering::Acquire)) };
    let ret = unsafe { orig(host, a1, a2, a3) };
    let base = IMAGE_BASE.load(Ordering::Acquire);
    if base == 0 || host.is_null() {
        return ret;
    }
    let page = unsafe { *((host as usize + 0x188) as *const u32) };
    if page == PAUSE_LANDING_PAGE_KEY && HOST_LOGS.fetch_add(1, Ordering::AcqRel) < 40 {
        tracing::info!(host = format_args!("{:#x}", host as usize), "pause_menu: landing page host +0x48");
    }
    if page != PAUSE_LANDING_PAGE_KEY {
        return ret;
    }
    if !PAUSE_LANDING_ACTIVE.swap(true, Ordering::AcqRel) {
        INJECT_DONE.store(false, Ordering::Release);
        INJECT_TRIES.store(0, Ordering::Release);
    }
    let setup_done = unsafe { *((host as usize + 0x181) as *const u8) } != 0;
    if setup_done && !INJECT_DONE.load(Ordering::Acquire) {
        let tries = INJECT_TRIES.fetch_add(1, Ordering::AcqRel);
        if tries >= INJECT_MAX_TRIES {
            INJECT_DONE.store(true, Ordering::Release);
            tracing::warn!("pause_menu: sidebar not found on the landing page; entries not added");
        } else if unsafe { inject_entries(base) } {
            INJECT_DONE.store(true, Ordering::Release);
        }
    }
    ret
}

unsafe extern "system" fn hook_page_exit(host: *mut c_void, a1: usize, a2: usize, a3: usize) -> usize {
    if !host.is_null() && unsafe { *((host as usize + 0x188) as *const u32) } == PAUSE_LANDING_PAGE_KEY {
        if HOST_LOGS.fetch_add(1, Ordering::AcqRel) < 40 {
            tracing::info!(host = format_args!("{:#x}", host as usize), "pause_menu: landing page host +0x50");
        }
        let base = IMAGE_BASE.load(Ordering::Acquire);
        if base != 0 && INJECT_DONE.load(Ordering::Acquire) {
            let (focus, detail) = unsafe { focused_button(base) };
            LAST_FOCUS.store(focus, Ordering::Release);
            LAST_FOCUS_MS.store(ms().max(1), Ordering::Release);
            tracing::info!(
                focus = ["none", "Mod Settings", "stock Settings", "another button"].get(focus as usize).copied().unwrap_or("script entry"),
                detail = %detail,
                "pause_menu: landing page leaves"
            );
        }
        PAUSE_LANDING_ACTIVE.store(false, Ordering::Release);
        INJECT_DONE.store(false, Ordering::Release);
        INJECT_TRIES.store(0, Ordering::Release);
        clear_behaviours();
    }
    type Orig = unsafe extern "system" fn(*mut c_void, usize, usize, usize) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_PAGE_HOST_EXIT.load(Ordering::Acquire)) };
    unsafe { orig(host, a1, a2, a3) }
}

fn focus_flags(base: usize, set: &[AtomicUsize; MAX_BEHS]) -> (bool, bool, usize) {
    let (mut focused, mut hovered, mut n) = (false, false, 0);
    for slot in set {
        let b = slot.load(Ordering::Acquire);
        if b == 0 {
            continue;
        }
        unsafe {
            if *(b as *const usize) != base + VT_FOCUSABLE_BEH {
                continue;
            }
            n += 1;
            focused |= *((b + 0x40) as *const u8) != 0;
            hovered |= *((b + 0x41) as *const u8) != 0;
        }
    }
    (focused, hovered, n)
}

unsafe extern "system" fn hook_launch_node_exec(node: *mut c_void, a1: usize, a2: usize, a3: usize) -> usize {
    let base = IMAGE_BASE.load(Ordering::Acquire);
    if !node.is_null() && base != 0 {
        let app = unsafe { *((node as usize + 0x20) as *const u32) };
        if app == APP_HASH_SETTINGS_MENU {
            let landing = PAUSE_LANDING_ACTIVE.load(Ordering::Acquire);
            let (mods, stock) = if landing {
                (focus_flags(base, &ENTRY_BEHS[0]), focus_flags(base, &SETTINGS_BEHS))
            } else {
                ((false, false, 0), (false, false, 0))
            };
            if LAUNCH_TRACES.fetch_add(1, Ordering::AcqRel) < 10 {
                tracing::info!(
                    landing,
                    node = format_args!("{:#x}", node as usize),
                    mod_entry = ?mods,
                    stock_settings = ?stock,
                    "pause_menu: Settings launch (focused, hovered, focus behaviours)"
                );
            }
            let (now_focus, detail) = unsafe { focused_button(base) };
            let last = LAST_FOCUS.load(Ordering::Acquire);
            let fresh = ms().saturating_sub(LAST_FOCUS_MS.load(Ordering::Acquire)) <= 2_000;
            let decided = match now_focus {
                1..=2 | 4.. => now_focus,
                _ if fresh => last,
                _ => 0,
            };
            if decided >= 4
                && (now_focus == decided || !landing)
                && sidebar_rows().lock().is_ok_and(|mut rows| rows.click(decided))
            {
                LAST_FOCUS.store(0, Ordering::Release);
                tracing::info!("BBCVIHook native pause route {} selected", decided);
                return 1;
            }
            let pick_mods = decided == 1;
            if LAUNCH_TRACES.load(Ordering::Acquire) <= 10 {
                tracing::info!(now_focus, detail = %detail, last_focus = last, fresh, pick_mods, "pause_menu: launch decision");
            }
            if pick_mods {
                tracing::info!("pause_menu: opening the native Mod Settings screen");
                crate::native_screen::request(crate::native_screen::SCREEN_MODS);
            } else {
                tracing::info!(now_focus, last_focus = last, fresh, "pause_menu: opening the stock Settings screen");
                crate::native_screen::request_stock();
            }
        }
    }
    type Orig = unsafe extern "system" fn(*mut c_void, usize, usize, usize) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_LAUNCH_NODE_EXEC.load(Ordering::Acquire)) };
    unsafe { orig(node, a1, a2, a3) }
}

/// Adds the mod entry and its screen to the pause menu: all hooks or none. The entry itself comes last.
pub fn install(base: usize) {
    use crate::native_screen as ns;

    if std::env::var_os("BBC_PAUSE_ENTRIES").is_some_and(|v| v == "0") {
        return;
    }
    let detours: [(&str, usize, &[u8], *const (), &AtomicUsize); 4] = [
        ("settings tabs", ns::RVA_FILL_TABS, ns::PROLOGUE_FILL_TABS, ns::hook_fill_tabs as _, &ns::ORIG_FILL_TABS),
        ("settings rows", ns::RVA_FILL_ROWS, ns::PROLOGUE_FILL_ROWS, ns::hook_fill_rows as _, &ns::ORIG_FILL_ROWS),
        (
            "settings update",
            ns::RVA_SCREEN_UPDATE,
            ns::PROLOGUE_SCREEN_UPDATE,
            ns::hook_screen_update as _,
            &ns::ORIG_SCREEN_UPDATE,
        ),
        ("text lookup", RVA_TEXT_LOOKUP, PROLOGUE_TEXT_LOOKUP, hook_text_lookup as _, &ORIG_TEXT_LOOKUP),
    ];
    let slots: [(u32, *const (), &AtomicUsize); 4] = [
        (ns::SLOT_SETTINGS_APP_EXIT, ns::hook_settings_app_exit as _, &ns::ORIG_SETTINGS_APP_EXIT),
        (SLOT_LAUNCH_NODE_EXEC, hook_launch_node_exec as _, &ORIG_LAUNCH_NODE_EXEC),
        (SLOT_PAGE_HOST_EXIT, hook_page_exit as _, &ORIG_PAGE_HOST_EXIT),
        (SLOT_PAGE_HOST_ENTER, hook_page_enter as _, &ORIG_PAGE_HOST_ENTER),
    ];
    let current = |slot: u32| memory::read::<usize>(base + slot as usize).filter(|f| memory::is_executable(*f));
    if let Some((name, ..)) = detours.iter().find(|(_, rva, entry, ..)| !detour::is_function(base + rva, entry)) {
        return tracing::warn!("pause menu: {name} not found, Mod Settings are only in the launcher");
    }
    if slots.iter().any(|(slot, ..)| current(*slot).is_none()) {
        return tracing::warn!("pause menu: page functions not found, Mod Settings are only in the launcher");
    }

    IMAGE_BASE.store(base, Ordering::Release);
    ns::init(base);
    for (name, rva, entry, hook, original) in detours {
        if !unsafe { detour::install(name, base + rva, entry, hook as usize, original) } {
            return;
        }
    }
    for (slot, hook, original) in slots {
        original.store(current(slot).unwrap_or_default(), Ordering::Release);
        if let Err(e) = unsafe { memory::patch(base + slot as usize, &(hook as usize).to_le_bytes()) } {
            return tracing::warn!("pause menu: {e}");
        }
    }
    tracing::info!("pause menu: {} mod pages", switches::tabs().len());
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: usize = 0x1_4000_0000;

    /// A row of the pause menu whose buttons send these events.
    fn row(events: &[u32]) -> *mut c_void {
        let place = |words: Vec<usize>| words.leak().as_mut_ptr() as usize;
        let button = |event: &u32| {
            let mut words = vec![0; 16];
            (words[0], words[0x78 / 8]) = (BASE + VT_BUTTON_ACTION_BEH, *event as usize);
            place(words)
        };
        let buttons = place(events.iter().map(button).collect());
        let mut row = vec![0; 16];
        row[0x78 / 8] = place(vec![buttons, events.len()]);
        place(row) as *mut c_void
    }

    #[test]
    fn copies_of_the_settings_row_can_do_something_else() {
        const EXIT_GAME: u32 = 0x4558_4954;
        assert!(unsafe { opens_settings(BASE, row(&[EVENT_OPEN_SETTINGS, 0])) });
        assert!(!unsafe { opens_settings(BASE, row(&[EXIT_GAME, 0])) });
        assert!(!unsafe { opens_settings(BASE, row(&[])) });
    }
}
