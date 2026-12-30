use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::thread;

use crate::rva::{
    ENTRY_ALLOC_SCRIPT_OBJECT, ENTRY_GET_ENTITY_HEADING, ENTRY_GET_PED_CAPSULE_H, ENTRY_GET_ROOM_OR_CHAR_HASH,
    ENTRY_IS_PED_JASON, ENTRY_VM_INVOKE_FN, RVA_ALLOC_SCRIPT_OBJECT, RVA_GET_ENTITY_HEADING, RVA_GET_PED_CAPSULE_H,
    RVA_GET_ROOM_OR_CHAR_HASH, RVA_IS_PED_JASON, RVA_VM_INVOKE_FN, Vec3, base, entity_world_pos, is_function, is_pointer, ms,
    read,
};

const SCRIPT_FREEROAM_MAIN: u32 = 0x5B5E_EFFE;
const MODULE_WARDROBE_LIB: u32 = 0x08D1_7348;
const IFACE_IWARDROBE: u32 = 0x4513;
const TYPE_CATALOG_LOADER: u32 = 0x0D79;

const SCRIPT_OBJ_HEADER_SIZE: usize = 8;
const RAW_OFF_WORLD_SERVICES_WARDROBE: usize = 0x80 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_WARDROBE_FLAGS: usize = 0x18 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_WARDROBE_PROTAG_INV: usize = 0x98 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_WARDROBE_CATALOG_MGR: usize = 0xB0 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_WARDROBE_CATALOG: usize = 0x140 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_WARDROBE_OWNS_CATALOG: usize = 0x150 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_CAT_PROTAG_INV: usize = 0x00 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_CAT_HASH: usize = 0x08 + SCRIPT_OBJ_HEADER_SIZE;
const RAW_OFF_CAT_FLAGS: usize = 0x3C + SCRIPT_OBJ_HEADER_SIZE;

const FN_GET_WORLD_SERVICES: u32 = 0x0000_1D0B;
const FN_GET_WARDROBE_CATALOG_HASH: u32 = 0x0048_0894;
const FN_WARDROBE_REQUEST_ASSETS: u32 = 0x0065_CCB5;
const FN_WARDROBE_OPEN: u32 = 0x0016_7C57;
const FN_CATALOG_CTOR: u32 = 0x0085_F28C;
const FN_CATALOG_LOAD: u32 = 0x0085_F4AE;

static CACHED_PROG_08D17348: AtomicUsize = AtomicUsize::new(0);
static CACHED_CLASS_0D79: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_WARDROBE_OBJ: AtomicUsize = AtomicUsize::new(0);
static PENDING_OPEN: AtomicBool = AtomicBool::new(false);
static PENDING_PREWARM: AtomicBool = AtomicBool::new(false);
static PENDING_PREWARM_IS_JASON: AtomicBool = AtomicBool::new(true);
static LAST_PREWARM_CHECK_MS: AtomicU64 = AtomicU64::new(0);
static FIRST_VALID_PED_MS: AtomicU64 = AtomicU64::new(0);
static PENDING_DEADLINE_MS: AtomicU64 = AtomicU64::new(0);
static SESSION_WAS_SEEN_ACTIVE: AtomicBool = AtomicBool::new(false);
static OPEN_SENT_AT_MS: AtomicU64 = AtomicU64::new(0);
static INACTIVE_SINCE_MS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Default)]
pub struct OpenParams {
    pub feet_pos: Vec3,
    pub heading: f32,
    pub room_or_char_hash: u32,
    pub is_jason: bool,
}

static PENDING_PARAMS: Mutex<OpenParams> =
    Mutex::new(OpenParams { feet_pos: Vec3::ZERO, heading: 0.0, room_or_char_hash: 0, is_jason: true });

#[repr(C)]
struct ScriptFnDesc {
    code_offset: u32,
    _pad: u32,
    program: usize,
}

#[inline]
pub fn has_pending_work() -> bool {
    PENDING_OPEN.load(Ordering::Acquire) || PENDING_PREWARM.load(Ordering::Acquire)
}

fn is_ped_jason_locked(b: usize, ped: usize) -> Option<bool> {
    if b == 0 || !is_pointer(ped) || !is_function(b + RVA_IS_PED_JASON, ENTRY_IS_PED_JASON) {
        return None;
    }
    let f: unsafe extern "win64" fn(usize) -> u8 = unsafe { core::mem::transmute(b + RVA_IS_PED_JASON) };
    Some(unsafe { f(ped) } != 0)
}

pub fn maybe_queue_prewarm_locked(ped: usize) {
    if PENDING_OPEN.load(Ordering::Acquire) || PENDING_PREWARM.load(Ordering::Acquire) {
        return;
    }
    let now = ms();
    let first = FIRST_VALID_PED_MS.load(Ordering::Acquire);
    if first == 0 {
        FIRST_VALID_PED_MS.store(now, Ordering::Release);
        return;
    }
    if now.saturating_sub(first) < 4000 {
        return;
    }
    let prev = LAST_PREWARM_CHECK_MS.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < 2500 {
        return;
    }
    LAST_PREWARM_CHECK_MS.store(now, Ordering::Relaxed);

    let b = base();
    let Some(is_jason) = is_ped_jason_locked(b, ped) else {
        return;
    };
    PENDING_PREWARM_IS_JASON.store(is_jason, Ordering::Release);
    PENDING_PREWARM.store(true, Ordering::Release);
}

pub fn queue_open_locked(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return false;
    }
    let Some(mut pos) = entity_world_pos(ped) else {
        tracing::info!("wardrobe: player ped world position unavailable");
        return false;
    };

    let capsule_h = if is_function(b + RVA_GET_PED_CAPSULE_H, ENTRY_GET_PED_CAPSULE_H) {
        let f: unsafe extern "win64" fn(usize) -> f32 = unsafe { core::mem::transmute(b + RVA_GET_PED_CAPSULE_H) };
        let h = unsafe { f(ped) };
        if h.is_finite() && (0.2..=4.0).contains(&h) { h } else { 1.8 }
    } else {
        1.8
    };
    pos.z -= capsule_h * 0.5;

    let heading = if is_function(b + RVA_GET_ENTITY_HEADING, ENTRY_GET_ENTITY_HEADING) {
        let f: unsafe extern "win64" fn(usize) -> f32 = unsafe { core::mem::transmute(b + RVA_GET_ENTITY_HEADING) };
        let h = unsafe { f(ped) };
        if h.is_finite() { h } else { 0.0 }
    } else {
        0.0
    };

    let room_or_char_hash = if is_function(b + RVA_GET_ROOM_OR_CHAR_HASH, ENTRY_GET_ROOM_OR_CHAR_HASH) {
        let f: unsafe extern "win64" fn(u8) -> u32 = unsafe { core::mem::transmute(b + RVA_GET_ROOM_OR_CHAR_HASH) };
        unsafe { f(0) }
    } else {
        0
    };

    let is_jason = is_ped_jason_locked(b, ped).unwrap_or(true);

    if let Ok(mut guard) = PENDING_PARAMS.lock() {
        *guard = OpenParams { feet_pos: pos, heading, room_or_char_hash, is_jason };
    }
    PENDING_DEADLINE_MS.store(ms().saturating_add(2500), Ordering::Release);
    PENDING_OPEN.store(true, Ordering::Release);
    tracing::info!(
        "wardrobe: queued native Safehouse Wardrobe open at feet=({:.2},{:.2},{:.2}) hdg={:.1} val18={:#010x} protag={}",
        pos.x,
        pos.y,
        pos.z,
        heading,
        room_or_char_hash,
        if is_jason { "Jason" } else { "Lucia" }
    );
    true
}

pub fn is_session_active() -> bool {
    if PENDING_OPEN.load(Ordering::Acquire) {
        return true;
    }
    let obj = ACTIVE_WARDROBE_OBJ.load(Ordering::Acquire);
    if !is_pointer(obj) {
        return false;
    }
    let flags = read::<u32>(obj + RAW_OFF_WARDROBE_FLAGS).unwrap_or(0);
    if (flags & 0x5) != 0 {
        SESSION_WAS_SEEN_ACTIVE.store(true, Ordering::Release);
        INACTIVE_SINCE_MS.store(0, Ordering::Release);
        return true;
    }
    let now = ms();
    let elapsed = now.saturating_sub(OPEN_SENT_AT_MS.load(Ordering::Acquire));
    if !SESSION_WAS_SEEN_ACTIVE.load(Ordering::Acquire) && elapsed < 1200 {
        return true;
    }
    let since = INACTIVE_SINCE_MS.load(Ordering::Acquire);
    if since == 0 {
        INACTIVE_SINCE_MS.store(now, Ordering::Release);
        return true;
    }
    if now.saturating_sub(since) < 250 {
        return true;
    }
    ACTIVE_WARDROBE_OBJ.store(0, Ordering::Release);
    SESSION_WAS_SEEN_ACTIVE.store(false, Ordering::Release);
    INACTIVE_SINCE_MS.store(0, Ordering::Release);
    tracing::info!("wardrobe: native Safehouse Wardrobe session ended (flags={flags:#x})");
    false
}

/// The script that is running, if it is the main script of free roam.
fn current_freeroam_script() -> Option<usize> {
    let script = thread::script_state();
    let id = read::<usize>(script + 0x08).and_then(|own| read::<u32>(own + 0x2B8));
    (id == Some(SCRIPT_FREEROAM_MAIN)).then_some(script)
}

fn find_program_08d17348(vm_ctx: usize) -> Option<usize> {
    let cached = CACHED_PROG_08D17348.load(Ordering::Acquire);
    if is_pointer(cached) && read::<u32>(cached + 0x10) == Some(MODULE_WARDROBE_LIB) {
        return Some(cached);
    }

    let frame = read::<usize>(vm_ctx + 0x48).filter(|&p| is_pointer(p))?;
    let cur_prog = read::<usize>(frame + 0x08).filter(|&p| is_pointer(p))?;
    if read::<u32>(cur_prog + 0x10) == Some(MODULE_WARDROBE_LIB) {
        CACHED_PROG_08D17348.store(cur_prog, Ordering::Release);
        return Some(cur_prog);
    }

    let mod_count = read::<u32>(cur_prog + 0x140).unwrap_or(0).min(64) as usize;
    let mod_arr = read::<usize>(cur_prog + 0x148).filter(|&p| is_pointer(p))?;
    for i in 0..mod_count {
        let Some(mod_prog) = read::<usize>(mod_arr + i * 0x18).filter(|&p| is_pointer(p)) else {
            continue;
        };
        if read::<u32>(mod_prog + 0x10) == Some(MODULE_WARDROBE_LIB) {
            CACHED_PROG_08D17348.store(mod_prog, Ordering::Release);
            return Some(mod_prog);
        }
    }
    None
}

unsafe fn invoke_script_fn(b: usize, vm_ctx: usize, program: usize, code_offset: u32, args: &[u64], ret_out: &mut [u64]) -> bool {
    if !is_function(b + RVA_VM_INVOKE_FN, ENTRY_VM_INVOKE_FN) {
        tracing::warn!("wardrobe: scrVM::InvokeScriptFunction prologue mismatch");
        return false;
    }
    let Some(orig_sp) = read::<usize>(vm_ctx + 0x90).filter(|&p| is_pointer(p)) else {
        return false;
    };
    let Some(orig_state) = read::<u8>(vm_ctx + 0x10) else {
        return false;
    };
    if orig_state != 1 {
        tracing::info!("wardrobe: skipping script invoke while vm_ctx state={orig_state} (!= 1)");
        return false;
    }
    let (Some(frame), Some(frame_end)) =
        (read::<usize>(vm_ctx + 0x48).filter(|&p| is_pointer(p)), read::<usize>(vm_ctx + 0x58).filter(|&p| is_pointer(p)))
    else {
        return false;
    };
    if frame.saturating_add(0x70) >= frame_end {
        tracing::info!("wardrobe: script frame stack nearly full ({frame:#x} / {frame_end:#x})");
        return false;
    }

    let invoke: unsafe extern "win64" fn(usize, *const ScriptFnDesc, u32, *const u64, *mut u64, u32) =
        unsafe { core::mem::transmute(b + RVA_VM_INVOKE_FN) };
    let desc = ScriptFnDesc { code_offset, _pad: 0, program };

    let post_state;
    unsafe {
        ((vm_ctx + 0x90) as *mut usize).write(orig_sp + 0x40);
        ((vm_ctx + 0x10) as *mut u8).write(1);

        invoke(vm_ctx, &desc, args.len() as u32, args.as_ptr(), ret_out.as_mut_ptr(), ret_out.len() as u32);

        post_state = ((vm_ctx + 0x10) as *const u8).read();
        ((vm_ctx + 0x90) as *mut usize).write(orig_sp);
        ((vm_ctx + 0x10) as *mut u8).write(orig_state);
    }
    if post_state != 2 {
        tracing::warn!("wardrobe: script fn {code_offset:#x} returned with unexpected vm state={post_state} (expected 2)");
        return false;
    }
    true
}

fn verify_iwardrobe_object(obj: usize, prog_08d17348: usize) -> bool {
    let Some(cls) = read::<usize>(obj).filter(|&p| is_pointer(p)) else {
        return false;
    };
    if read::<usize>(cls + 0x50) != Some(prog_08d17348) {
        return false;
    }
    let iface_count = read::<u16>(cls + 0x80).unwrap_or(0).min(128) as usize;
    let Some(iface_arr) = read::<usize>(cls + 0x60).filter(|&p| is_pointer(p)) else {
        return false;
    };
    for i in 0..iface_count {
        if read::<u32>(iface_arr + i * 8) == Some(IFACE_IWARDROBE) {
            return true;
        }
    }
    false
}

fn find_catalog_loader_class(prog_08d17348: usize) -> Option<usize> {
    let cached = CACHED_CLASS_0D79.load(Ordering::Acquire);
    if is_pointer(cached) && read::<usize>(cached + 0x50) == Some(prog_08d17348) {
        return Some(cached);
    }

    let mod_count = read::<u32>(prog_08d17348 + 0x144).unwrap_or(0).min(128) as usize;
    let mod_arr = read::<usize>(prog_08d17348 + 0x148).filter(|&p| is_pointer(p))?;
    for i in 0..mod_count {
        let entry = mod_arr + i * 0x18;
        let base_id = read::<u32>(entry + 0x10)?;
        let end_id = read::<u32>(entry + 0x14)?;
        if base_id <= TYPE_CATALOG_LOADER && TYPE_CATALOG_LOADER < end_id {
            let sub_prog = read::<usize>(entry).filter(|&p| is_pointer(p))?;
            let classes_arr = read::<usize>(sub_prog + 0x30).filter(|&p| is_pointer(p))?;
            let local_idx = (TYPE_CATALOG_LOADER - base_id) as usize;
            let cls = classes_arr + local_idx * 0x88;
            if is_pointer(cls) && read::<i32>(cls + 0x6C).unwrap_or(-1) >= 0 && read::<usize>(cls + 0x50) == Some(sub_prog) {
                CACHED_CLASS_0D79.store(cls, Ordering::Release);
                return Some(cls);
            }
        }
    }
    None
}

fn find_matching_preloaded_catalog(wardrobe_obj: usize, prog_08d17348: usize, protag_inv: usize, cat_hash: u32) -> Option<usize> {
    let cls_0d79 = find_catalog_loader_class(prog_08d17348)?;
    let cat = read::<usize>(wardrobe_obj + RAW_OFF_WARDROBE_CATALOG).filter(|&p| is_pointer(p))?;
    if read::<usize>(cat) != Some(cls_0d79) {
        return None;
    }
    if read::<usize>(cat + RAW_OFF_CAT_PROTAG_INV) != Some(protag_inv) {
        return None;
    }
    if read::<u32>(cat + RAW_OFF_CAT_HASH) != Some(cat_hash) {
        return None;
    }
    Some(cat)
}

fn resolve_wardrobe_singleton(b: usize, vm_ctx: usize, prog_08d17348: usize) -> Option<(usize, usize)> {
    let mut ws_ret = [0u64; 1];
    if !unsafe { invoke_script_fn(b, vm_ctx, prog_08d17348, FN_GET_WORLD_SERVICES, &[0u64], &mut ws_ret) } {
        return None;
    }
    let world_services = ws_ret[0] as usize;
    if !is_pointer(world_services) {
        return None;
    }
    let wardrobe_obj = read::<usize>(world_services + RAW_OFF_WORLD_SERVICES_WARDROBE).filter(|&p| is_pointer(p))?;
    if !verify_iwardrobe_object(wardrobe_obj, prog_08d17348) {
        return None;
    }
    Some((world_services, wardrobe_obj))
}

fn resolve_catalog_hash(b: usize, vm_ctx: usize, prog_08d17348: usize, is_jason: bool) -> Option<u32> {
    let mut hash_ret = [0u64; 1];
    let ok = unsafe {
        invoke_script_fn(b, vm_ctx, prog_08d17348, FN_GET_WARDROBE_CATALOG_HASH, &[u64::from(is_jason)], &mut hash_ret)
    };
    if !ok {
        return None;
    }
    let h = hash_ret[0] as u32;
    (h != 0).then_some(h)
}

fn run_prewarm_post_unlock(b: usize, vm_ctx: usize, prog_08d17348: usize) {
    let Some((_ws, wardrobe_obj)) = resolve_wardrobe_singleton(b, vm_ctx, prog_08d17348) else {
        return;
    };
    let flags = read::<u32>(wardrobe_obj + RAW_OFF_WARDROBE_FLAGS).unwrap_or(0);
    if (flags & 0x5) != 0 {
        return;
    }

    let mut req_ret = [0u64; 1];
    let _ = unsafe {
        invoke_script_fn(b, vm_ctx, prog_08d17348, FN_WARDROBE_REQUEST_ASSETS, &[wardrobe_obj as u64, 1u64], &mut req_ret)
    };

    let is_jason = PENDING_PREWARM_IS_JASON.load(Ordering::Acquire);
    let Some(cat_hash) = resolve_catalog_hash(b, vm_ctx, prog_08d17348, is_jason) else {
        return;
    };
    let Some(protag_inv) = read::<usize>(wardrobe_obj + RAW_OFF_WARDROBE_PROTAG_INV).filter(|&p| is_pointer(p)) else {
        return;
    };
    let Some(catalog_mgr) = read::<usize>(wardrobe_obj + RAW_OFF_WARDROBE_CATALOG_MGR).filter(|&p| is_pointer(p)) else {
        return;
    };
    if find_matching_preloaded_catalog(wardrobe_obj, prog_08d17348, protag_inv, cat_hash).is_some() {
        return;
    }

    if !is_function(b + RVA_ALLOC_SCRIPT_OBJECT, ENTRY_ALLOC_SCRIPT_OBJECT) {
        tracing::warn!("wardrobe: prewarm skipped (AllocScriptObject prologue mismatch)");
        return;
    }
    let Some(cls_0d79) = find_catalog_loader_class(prog_08d17348) else {
        tracing::warn!("wardrobe: prewarm skipped (type=0xd79 scrClass not found)");
        return;
    };

    let alloc_obj: unsafe extern "win64" fn(*mut usize, usize) = unsafe { core::mem::transmute(b + RVA_ALLOC_SCRIPT_OBJECT) };
    let slot_ptr = (wardrobe_obj + RAW_OFF_WARDROBE_CATALOG) as *mut usize;
    unsafe {
        alloc_obj(slot_ptr, cls_0d79);
        ((wardrobe_obj + RAW_OFF_WARDROBE_OWNS_CATALOG) as *mut u8).write(0);
    }
    let Some(cat_obj) = read::<usize>(wardrobe_obj + RAW_OFF_WARDROBE_CATALOG).filter(|&p| is_pointer(p)) else {
        return;
    };

    let ctor_args: [u64; 7] = [cat_obj as u64, protag_inv as u64, cat_hash as u64, catalog_mgr as u64, 0, 0, 0];
    let mut empty_ret: [u64; 0] = [];
    if !unsafe { invoke_script_fn(b, vm_ctx, prog_08d17348, FN_CATALOG_CTOR, &ctor_args, &mut empty_ret) } {
        unsafe { slot_ptr.write(0) };
        return;
    }
    let mut task_ret = [0u64; 1];
    if !unsafe { invoke_script_fn(b, vm_ctx, prog_08d17348, FN_CATALOG_LOAD, &[cat_obj as u64, 0u64], &mut task_ret) } {
        unsafe { slot_ptr.write(0) };
        return;
    }
    let cat_flags = read::<u32>(cat_obj + RAW_OFF_CAT_FLAGS).unwrap_or(0);
    tracing::info!(
        "wardrobe: pre-warmed native catalog in background for {} (cat={cat_obj:#x}, hash={cat_hash:#010x}, flags={cat_flags:#x}, task={:#x})",
        if is_jason { "Jason" } else { "Lucia" },
        task_ret[0]
    );
}

fn pack_anchor48(p: &OpenParams) -> [u64; 6] {
    let mut raw = [0u8; 48];
    raw[0x00..0x04].copy_from_slice(&p.feet_pos.x.to_le_bytes());
    raw[0x04..0x08].copy_from_slice(&p.feet_pos.y.to_le_bytes());
    raw[0x08..0x0C].copy_from_slice(&p.feet_pos.z.to_le_bytes());
    raw[0x0C..0x10].copy_from_slice(&0.0f32.to_le_bytes());
    raw[0x10..0x14].copy_from_slice(&p.heading.to_le_bytes());
    raw[0x14..0x18].copy_from_slice(&0x0000_0042u32.to_le_bytes());
    raw[0x18..0x1C].copy_from_slice(&p.room_or_char_hash.to_le_bytes());

    let mut slots = [0u64; 6];
    for i in 0..6 {
        slots[i] = u64::from_le_bytes(raw[i * 8..(i + 1) * 8].try_into().unwrap());
    }
    slots
}

pub fn try_dispatch_post_unlock() {
    let want_open = PENDING_OPEN.load(Ordering::Acquire);
    let want_prewarm = PENDING_PREWARM.load(Ordering::Acquire);
    if !want_open && !want_prewarm {
        return;
    }
    if want_open && ms() > PENDING_DEADLINE_MS.load(Ordering::Acquire) {
        PENDING_OPEN.store(false, Ordering::Release);
        tracing::info!("wardrobe: timed out waiting for 5b5eeffe script thread");
        return;
    }

    let Some(vm_ctx) = current_freeroam_script() else {
        return;
    };
    let b = base();
    if b == 0 {
        return;
    }
    let Some(prog_08d17348) = find_program_08d17348(vm_ctx) else {
        return;
    };

    if !want_open {
        if PENDING_PREWARM.compare_exchange(true, false, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            run_prewarm_post_unlock(b, vm_ctx, prog_08d17348);
        }
        return;
    }

    if PENDING_OPEN.compare_exchange(true, false, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return;
    }
    PENDING_PREWARM.store(false, Ordering::Release);

    let params = PENDING_PARAMS.lock().map(|g| *g).unwrap_or_default();

    let Some((world_services, wardrobe_obj)) = resolve_wardrobe_singleton(b, vm_ctx, prog_08d17348) else {
        tracing::warn!("wardrobe: failed to resolve verified IWardrobe singleton");
        return;
    };
    let flags_before = read::<u32>(wardrobe_obj + RAW_OFF_WARDROBE_FLAGS).unwrap_or(0);
    if (flags_before & 0x5) != 0 {
        tracing::info!("wardrobe: Safehouse Wardrobe singleton {wardrobe_obj:#x} already active (flags={flags_before:#x})");
        ACTIVE_WARDROBE_OBJ.store(wardrobe_obj, Ordering::Release);
        return;
    }

    let mut req_ret = [0u64; 1];
    let ok_req = unsafe {
        invoke_script_fn(b, vm_ctx, prog_08d17348, FN_WARDROBE_REQUEST_ASSETS, &[wardrobe_obj as u64, 1u64], &mut req_ret)
    };
    if !ok_req {
        return;
    }

    let preloaded_cat = (|| {
        let protag_inv = read::<usize>(wardrobe_obj + RAW_OFF_WARDROBE_PROTAG_INV).filter(|&p| is_pointer(p))?;
        let cat_hash = resolve_catalog_hash(b, vm_ctx, prog_08d17348, params.is_jason)?;
        find_matching_preloaded_catalog(wardrobe_obj, prog_08d17348, protag_inv, cat_hash)
    })()
    .unwrap_or(0);
    let cat_flags = if preloaded_cat != 0 { read::<u32>(preloaded_cat + RAW_OFF_CAT_FLAGS).unwrap_or(0) } else { 0 };

    let anchor = pack_anchor48(&params);
    let open_args: [u64; 9] =
        [wardrobe_obj as u64, 2u64, anchor[0], anchor[1], anchor[2], anchor[3], anchor[4], anchor[5], preloaded_cat as u64];
    let mut open_ret = [0u64; 1];
    let ok_open = unsafe { invoke_script_fn(b, vm_ctx, prog_08d17348, FN_WARDROBE_OPEN, &open_args, &mut open_ret) };
    if !ok_open {
        return;
    }

    let flags_after = read::<u32>(wardrobe_obj + RAW_OFF_WARDROBE_FLAGS).unwrap_or(0);
    ACTIVE_WARDROBE_OBJ.store(wardrobe_obj, Ordering::Release);
    SESSION_WAS_SEEN_ACTIVE.store((flags_after & 0x5) != 0, Ordering::Release);
    OPEN_SENT_AT_MS.store(ms(), Ordering::Release);
    INACTIVE_SINCE_MS.store(0, Ordering::Release);
    tracing::info!(
        "wardrobe: launched NATIVE Safehouse Wardrobe! prog={prog_08d17348:#x} ws={world_services:#x} obj={wardrobe_obj:#x} req_ret={} preloaded_cat={preloaded_cat:#x} (cat_flags={cat_flags:#x}) task={:#x} flags={flags_before:#x}->{flags_after:#x}",
        req_ret[0],
        open_ret[0]
    );
}
