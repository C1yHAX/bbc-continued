use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

use bbc_runtime::detour;
use body_core::CharacterSlot;

use crate::obody_target;
use crate::rva::{self, Vec3, base, entity_bone_world_pos, is_pointer, rd};

const RVA_GET_SCRIPT_DIRECTOR: usize = 0x04EE_7630;
const RVA_IS_SCRIPT_CAM: usize = 0x01DD_2290;
const RVA_GET_RENDERING_CAM_PTR: usize = 0x04F4_A070;
const RVA_CAM_POOL_PTR: usize = 0x09A6_31F0;
const RVA_IS_CAM_RENDERING: usize = 0x03CE_1470;
const RVA_IS_CAM_ACTIVE: usize = 0x03CE_1530;
const RVA_DOES_CAM_EXIST: usize = 0x03CE_3B70;
const RVA_GET_CAM_COORD: usize = 0x0585_4FD0;
const RVA_CAM_CREATE: usize = 0x05A7_34C0;
const RVA_CAM_DEACTIVATE: usize = 0x05A7_3450;
const RVA_SET_CAM_COORD: usize = 0x05DA_D4B0;
const RVA_SET_CAM_FOV: usize = 0x05DA_D420;
const RVA_SET_CAM_NEAR_CLIP: usize = 0x03CD_E840;
const RVA_POINT_CAM_AT_COORD: usize = 0x03CE_0260;
const RVA_SET_CAM_ACTIVE: usize = 0x03CD_EA40;
const ENTRY_SET_CAM_ACTIVE: &[u8] = &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xD3, 0x89, 0xCE];
const RVA_SET_CAM_ACTIVE_WITH_INTERP: usize = 0x03CD_EAA0;
const ENTRY_SET_CAM_ACTIVE_WITH_INTERP: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
const RVA_RENDER_SCRIPT_CAMS: usize = 0x05B7_EB50;
const ENTRY_RENDER_SCRIPT_CAMS: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x44, 0x89, 0xC0];

static ORIG_SET_CAM_ACTIVE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_CAM_ACTIVE_WITH_INTERP: AtomicUsize = AtomicUsize::new(0);
static ORIG_RENDER_SCRIPT_CAMS: AtomicUsize = AtomicUsize::new(0);
static ZOOM_LOCK_ACTIVE: AtomicBool = AtomicBool::new(false);
static ZOOM_CAM_A_ID: AtomicI32 = AtomicI32::new(-1);
static ZOOM_CAM_B_ID: AtomicI32 = AtomicI32::new(-1);
static CAPTURED_WARDROBE_CAM: AtomicI32 = AtomicI32::new(-1);

thread_local! {
    static IN_OUR_CAM_CALL: Cell<bool> = const { Cell::new(false) };
}

#[inline]
fn is_our_zoom_cam(cam_id: i32) -> bool {
    cam_id >= 0 && (cam_id == ZOOM_CAM_A_ID.load(Ordering::Acquire) || cam_id == ZOOM_CAM_B_ID.load(Ordering::Acquire))
}

unsafe extern "win64" fn hook_set_cam_active(cam_id: i32, active: u8) {
    if ZOOM_LOCK_ACTIVE.load(Ordering::Acquire) && !IN_OUR_CAM_CALL.with(|f| f.get()) {
        if active != 0 && !is_our_zoom_cam(cam_id) {
            if cam_id >= 0 {
                CAPTURED_WARDROBE_CAM.store(cam_id, Ordering::Release);
            }
            return;
        }
        if active == 0 && is_our_zoom_cam(cam_id) {
            return;
        }
    }
    let orig = ORIG_SET_CAM_ACTIVE.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(i32, u8) = unsafe { std::mem::transmute(orig) };
        f(cam_id, active);
    }
}

unsafe extern "win64" fn hook_set_cam_active_with_interp(
    cam_to: i32,
    cam_from: i32,
    duration_ms: i32,
    graph_pos: i32,
    graph_rot: i32,
) {
    if ZOOM_LOCK_ACTIVE.load(Ordering::Acquire) && !IN_OUR_CAM_CALL.with(|f| f.get()) {
        if !is_our_zoom_cam(cam_to) {
            if cam_to >= 0 {
                CAPTURED_WARDROBE_CAM.store(cam_to, Ordering::Release);
            }
            return;
        }
    }
    let orig = ORIG_SET_CAM_ACTIVE_WITH_INTERP.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(i32, i32, i32, i32, i32) = unsafe { std::mem::transmute(orig) };
        f(cam_to, cam_from, duration_ms, graph_pos, graph_rot);
    }
}

unsafe extern "win64" fn hook_render_script_cams(render: u8, ease: u8, ease_time_ms: i32, p3: u8, p4: u8, p5: i32) {
    if ZOOM_LOCK_ACTIVE.load(Ordering::Acquire) && !IN_OUR_CAM_CALL.with(|f| f.get()) && render == 0 {
        return;
    }
    let orig = ORIG_RENDER_SCRIPT_CAMS.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(u8, u8, i32, u8, u8, i32) = unsafe { std::mem::transmute(orig) };
        f(render, ease, ease_time_ms, p3, p4, p5);
    }
}

pub fn install(game_base: usize) {
    for (name, rva, entry, hook, orig) in [
        (
            "SET_CAM_ACTIVE",
            RVA_SET_CAM_ACTIVE,
            ENTRY_SET_CAM_ACTIVE,
            hook_set_cam_active as *const () as usize,
            &ORIG_SET_CAM_ACTIVE,
        ),
        (
            "SET_CAM_ACTIVE_WITH_INTERP",
            RVA_SET_CAM_ACTIVE_WITH_INTERP,
            ENTRY_SET_CAM_ACTIVE_WITH_INTERP,
            hook_set_cam_active_with_interp as *const () as usize,
            &ORIG_SET_CAM_ACTIVE_WITH_INTERP,
        ),
        (
            "RENDER_SCRIPT_CAMS",
            RVA_RENDER_SCRIPT_CAMS,
            ENTRY_RENDER_SCRIPT_CAMS,
            hook_render_script_cams as *const () as usize,
            &ORIG_RENDER_SCRIPT_CAMS,
        ),
    ] {
        unsafe { detour::install(name, game_base + rva, entry, hook, orig) };
    }
}

const CAM_META_DEFAULT_SCRIPTED: u32 = 0x0192_86A9;

const SALON_NEAR_CLIP: f32 = 0.05;

const SKEL_HEAD: u32 = 0x34C5_3E77;
const SKEL_L_UPPERARM: u32 = crate::bones::SKEL_L_UPPERARM_TAG;
const SKEL_R_UPPERARM: u32 = crate::bones::SKEL_R_UPPERARM_TAG;
const SKEL_L_HAND: u32 = 0xA49B_BD43;
const SKEL_R_HAND: u32 = 0xB35A_BA83;
const SKEL_L_FOOT: u32 = 0x3EC3_BB37;
const SKEL_R_FOOT: u32 = 0xAFCE_3373;

#[repr(align(16))]
#[derive(Clone, Copy)]
struct AlignedVec4([f32; 4]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomZone {
    Full,
    Face,
    Armpits,
    Hands,
    Feet,
}

struct CamState {
    wardrobe_cam: i32,
    ref_cam: i32,
    zoom_cam_a: i32,
    zoom_cam_b: i32,
    use_b: bool,
    active_cam: i32,
    active_zone: ZoomZone,
    owns_render_script_cams: bool,
    base_cam_pos: Option<Vec3>,
    base_cam_fwd: Option<Vec3>,
    smooth_cam_pos: Option<Vec3>,
    smooth_look_pt: Option<Vec3>,
    interp_until_ms: u64,
    last_track_ms: u64,
    pending_deactivate_zoom: bool,
    alloc_fail_logged: bool,
    reclaim_logged: bool,
}

static STATE: Mutex<CamState> = Mutex::new(CamState {
    wardrobe_cam: -1,
    ref_cam: -1,
    zoom_cam_a: -1,
    zoom_cam_b: -1,
    use_b: false,
    active_cam: -1,
    active_zone: ZoomZone::Full,
    owns_render_script_cams: false,
    base_cam_pos: None,
    base_cam_fwd: None,
    smooth_cam_pos: None,
    smooth_look_pt: None,
    interp_until_ms: 0,
    last_track_ms: 0,
    pending_deactivate_zoom: false,
    alloc_fail_logged: false,
    reclaim_logged: false,
});

struct NativesLockGuard {
    lock_obj: usize,
    unlock_fn: extern "win64" fn(usize),
}

impl Drop for NativesLockGuard {
    fn drop(&mut self) {
        (self.unlock_fn)(self.lock_obj);
    }
}

fn acquire_natives_lock() -> Option<NativesLockGuard> {
    let b = base();
    if b == 0 {
        return None;
    }
    let lock_fn: extern "win64" fn(usize) = unsafe { std::mem::transmute(b + rva::RVA_LOCK) };
    let unlock_fn: extern "win64" fn(usize) = unsafe { std::mem::transmute(b + rva::RVA_UNLOCK) };
    let lock_obj = b + rva::RVA_NATIVES_LOCK;
    lock_fn(lock_obj);
    Some(NativesLockGuard { lock_obj, unlock_fn })
}

fn get_script_director() -> usize {
    let b = base();
    if b == 0 {
        return 0;
    }
    let f: extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_DIRECTOR) };
    f()
}

fn is_script_cam(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let dir = get_script_director();
    let b = base();
    if !is_pointer(dir) || b == 0 {
        return false;
    }
    let f: extern "win64" fn(usize, i32) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_SCRIPT_CAM) };
    f(dir, cam_id) != 0
}

fn get_rendering_cam_raw() -> i32 {
    let b = base();
    if b == 0 {
        return -1;
    }
    let get_ptr: extern "win64" fn(u8) -> usize = unsafe { std::mem::transmute(b + RVA_GET_RENDERING_CAM_PTR) };
    let cam_ptr = get_ptr(1);
    if !is_pointer(cam_ptr) {
        return -1;
    }
    let Some(pool) = (unsafe { rd::<usize>(b + RVA_CAM_POOL_PTR) }) else {
        return -1;
    };
    if !is_pointer(pool) {
        return -1;
    }
    let (Some(pool_base), Some(elem_size), Some(pool_cap), Some(flags_ptr)) =
        (unsafe { rd::<usize>(pool) }, unsafe { rd::<u32>(pool + 0x08) }, unsafe { rd::<u32>(pool + 0x0C) }, unsafe {
            rd::<usize>(pool + 0x28)
        })
    else {
        return -1;
    };
    let es = elem_size as usize;
    if !is_pointer(pool_base) || !is_pointer(flags_ptr) || es == 0 || cam_ptr < pool_base {
        return -1;
    }
    let off = cam_ptr - pool_base;
    if off % es != 0 {
        return -1;
    }
    let idx = off / es;
    if idx >= pool_cap as usize {
        return -1;
    }
    let Some(flag_word) = (unsafe { rd::<u32>(flags_ptr + idx * 4) }) else {
        return -1;
    };
    let generation = (flag_word >> 24) & 0x7F;
    let handle = ((idx as i32) << 8) | (generation as i32);
    if does_cam_exist(handle) { handle } else { -1 }
}

fn get_rendering_script_cam() -> i32 {
    let h = get_rendering_cam_raw();
    if h >= 0 && is_script_cam(h) { h } else { -1 }
}

fn is_cam_rendering(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let f: extern "win64" fn(i32) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_CAM_RENDERING) };
    f(cam_id) != 0
}

fn is_cam_active(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let f: extern "win64" fn(i32) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_CAM_ACTIVE) };
    f(cam_id) != 0
}

fn does_cam_exist(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let f: extern "win64" fn(i32) -> u8 = unsafe { std::mem::transmute(b + RVA_DOES_CAM_EXIST) };
    f(cam_id) != 0
}

fn get_cam_coord(cam_id: i32) -> Option<Vec3> {
    if cam_id < 0 || !does_cam_exist(cam_id) {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    let mut out = AlignedVec4([0.0; 4]);
    let f: extern "win64" fn(*mut AlignedVec4, i32) = unsafe { std::mem::transmute(b + RVA_GET_CAM_COORD) };
    f(&mut out, cam_id);
    let v = Vec3::new(out.0[0], out.0[1], out.0[2]);
    if v.x.is_finite() && v.y.is_finite() && v.z.is_finite() && (v.x != 0.0 || v.y != 0.0 || v.z != 0.0) { Some(v) } else { None }
}

fn ensure_zoom_cam(slot: &mut i32) -> i32 {
    if *slot >= 0 && does_cam_exist(*slot) {
        return *slot;
    }
    let dir = get_script_director();
    let b = base();
    if !is_pointer(dir) || b == 0 {
        return -1;
    }
    let create_fn: extern "win64" fn(usize, u32) -> i32 = unsafe { std::mem::transmute(b + RVA_CAM_CREATE) };
    let id = create_fn(dir, CAM_META_DEFAULT_SCRIPTED);
    if id >= 0 && does_cam_exist(id) {
        *slot = id;
        id
    } else {
        *slot = -1;
        -1
    }
}

fn deactivate_cam(cam_id: i32) {
    if cam_id < 0 || !does_cam_exist(cam_id) {
        return;
    }
    let dir = get_script_director();
    let b = base();
    if !is_pointer(dir) || b == 0 {
        return;
    }
    let deact: extern "win64" fn(usize, i32) = unsafe { std::mem::transmute(b + RVA_CAM_DEACTIVATE) };
    deact(dir, cam_id);
}

fn configure_zoom_cam(cam_id: i32, pos: Vec3, look_pt: Vec3, fov: f32) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let p = AlignedVec4([pos.x, pos.y, pos.z, 0.0]);
    let l = AlignedVec4([look_pt.x, look_pt.y, look_pt.z, 0.0]);
    let set_coord: extern "win64" fn(i32, *const AlignedVec4, u8) = unsafe { std::mem::transmute(b + RVA_SET_CAM_COORD) };
    let set_fov: extern "win64" fn(i32, f32) = unsafe { std::mem::transmute(b + RVA_SET_CAM_FOV) };
    let set_near: extern "win64" fn(i32, f32) = unsafe { std::mem::transmute(b + RVA_SET_CAM_NEAR_CLIP) };
    let point_at: extern "win64" fn(i32, *const AlignedVec4) = unsafe { std::mem::transmute(b + RVA_POINT_CAM_AT_COORD) };
    set_coord(cam_id, &p, 1);
    set_fov(cam_id, fov);
    set_near(cam_id, SALON_NEAR_CLIP);
    point_at(cam_id, &l);
}

fn set_cam_active(cam_id: i32, active: bool) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let addr = ORIG_SET_CAM_ACTIVE.load(Ordering::Acquire);
    let target = if addr != 0 { addr } else { b + RVA_SET_CAM_ACTIVE };
    IN_OUR_CAM_CALL.with(|f| f.set(true));
    let f: extern "win64" fn(i32, u8) = unsafe { std::mem::transmute(target) };
    f(cam_id, u8::from(active));
    IN_OUR_CAM_CALL.with(|f| f.set(false));
}

fn set_cam_active_with_interp(cam_to: i32, cam_from: i32, duration_ms: i32) {
    let b = base();
    if b == 0 || cam_to < 0 || cam_from < 0 {
        return;
    }
    let addr = ORIG_SET_CAM_ACTIVE_WITH_INTERP.load(Ordering::Acquire);
    let target = if addr != 0 { addr } else { b + RVA_SET_CAM_ACTIVE_WITH_INTERP };
    IN_OUR_CAM_CALL.with(|f| f.set(true));
    let f: extern "win64" fn(i32, i32, i32, i32, i32) = unsafe { std::mem::transmute(target) };
    f(cam_to, cam_from, duration_ms, 1, 1);
    IN_OUR_CAM_CALL.with(|f| f.set(false));
}

fn render_script_cams(render: bool, ease: bool, ease_time_ms: i32) {
    let b = base();
    if b == 0 {
        return;
    }
    let addr = ORIG_RENDER_SCRIPT_CAMS.load(Ordering::Acquire);
    let target = if addr != 0 { addr } else { b + RVA_RENDER_SCRIPT_CAMS };
    IN_OUR_CAM_CALL.with(|f| f.set(true));
    let f: extern "win64" fn(u8, u8, i32, u8, u8, i32) = unsafe { std::mem::transmute(target) };
    f(u8::from(render), u8::from(ease), ease_time_ms, 1, 0, 0);
    IN_OUR_CAM_CALL.with(|f| f.set(false));
}

fn ped_world_pos(ped: usize) -> Option<Vec3> {
    let p = rva::entity_world_pos(ped)?;
    if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() { Some(p) } else { None }
}

fn checked_bone_pos(ped: usize, tag: u32, ped_pos: Vec3) -> Option<Vec3> {
    let p = entity_bone_world_pos(ped, tag)?;
    if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() && p.dist(ped_pos) < 2.5 { Some(p) } else { None }
}

fn find_preview_ped(cam_pos: Vec3) -> Option<usize> {
    let targets = crate::wardrobe_naked::target_peds_for_player();
    let mut best: Option<(f32, usize)> = None;
    for (ped, _slot) in targets {
        if let Some(p) = ped_world_pos(ped) {
            let d = p.sub(cam_pos).len();
            if d.is_finite() && d < 12.0 {
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, ped));
                }
            }
        }
    }
    best.map(|(_, ped)| ped)
}

fn compute_zone_framing(
    zone: ZoomZone,
    ped: usize,
    ped_pos: Vec3,
    slot: CharacterSlot,
    ref_cam_pos: Vec3,
    fallback_fwd: Option<Vec3>,
) -> Option<(Vec3, Vec3, Vec3, f32)> {
    let mut to_cam = Vec3::new(ref_cam_pos.x - ped_pos.x, ref_cam_pos.y - ped_pos.y, 0.0);
    if to_cam.len() < 0.15 {
        if let Some(f) = fallback_fwd {
            to_cam = Vec3::new(-f.x, -f.y, 0.0);
        }
    }
    if to_cam.len() < 0.05 {
        return None;
    }
    let to_cam = to_cam.normalize();
    let cam_fwd = Vec3::new(-to_cam.x, -to_cam.y, 0.0);
    let cam_right = Vec3::new(cam_fwd.y, -cam_fwd.x, 0.0);

    match zone {
        ZoomZone::Full => None,
        ZoomZone::Face => {
            let head =
                checked_bone_pos(ped, SKEL_HEAD, ped_pos).unwrap_or_else(|| Vec3::new(ped_pos.x, ped_pos.y, ped_pos.z + 0.65));
            let dist = if slot.is_male() { 1.60 } else { 1.40 };
            let menu_shift = -0.115;
            let look = Vec3::new(head.x + cam_right.x * menu_shift, head.y + cam_right.y * menu_shift, head.z + 0.015);
            let cam_pos = Vec3::new(look.x + to_cam.x * dist, look.y + to_cam.y * dist, look.z + 0.02);
            Some((cam_pos, look, head, 20.0))
        }
        ZoomZone::Armpits => {
            let l_sh = checked_bone_pos(ped, SKEL_L_UPPERARM, ped_pos);
            let r_sh = checked_bone_pos(ped, SKEL_R_UPPERARM, ped_pos);
            let anchor = match (l_sh, r_sh) {
                (Some(l), Some(r)) => Vec3::new((l.x + r.x) * 0.5, (l.y + r.y) * 0.5, (l.z + r.z) * 0.5 - 0.04),
                (Some(p), None) | (None, Some(p)) => Vec3::new(p.x, p.y, p.z - 0.04),
                (None, None) => Vec3::new(ped_pos.x, ped_pos.y, ped_pos.z + 0.38),
            };
            let dist = if slot.is_male() { 1.32 } else { 1.15 };
            let menu_shift = -0.105;
            let look = Vec3::new(anchor.x + cam_right.x * menu_shift, anchor.y + cam_right.y * menu_shift, anchor.z);
            let cam_pos = Vec3::new(look.x + to_cam.x * dist, look.y + to_cam.y * dist, look.z + 0.02);
            Some((cam_pos, look, anchor, 22.0))
        }
        ZoomZone::Hands => {
            let lh = checked_bone_pos(ped, SKEL_L_HAND, ped_pos);
            let rh = checked_bone_pos(ped, SKEL_R_HAND, ped_pos);
            let anchor = match (lh, rh) {
                (Some(l), Some(r)) => {
                    let dl = l.dist(ref_cam_pos);
                    let dr = r.dist(ref_cam_pos);
                    if (dl - dr).abs() < 0.18 {
                        Vec3::new((l.x + r.x) * 0.5, (l.y + r.y) * 0.5, (l.z + r.z) * 0.5)
                    } else if dl < dr {
                        l
                    } else {
                        r
                    }
                }
                (Some(p), None) | (None, Some(p)) => p,
                (None, None) => Vec3::new(ped_pos.x, ped_pos.y, ped_pos.z - 0.05),
            };
            let dist = 1.05;
            let menu_shift = -0.095;
            let look = Vec3::new(anchor.x + cam_right.x * menu_shift, anchor.y + cam_right.y * menu_shift, anchor.z - 0.01);
            let cam_pos = Vec3::new(look.x + to_cam.x * dist, look.y + to_cam.y * dist, look.z + 0.12);
            Some((cam_pos, look, anchor, 20.0))
        }
        ZoomZone::Feet => {
            let lf = checked_bone_pos(ped, SKEL_L_FOOT, ped_pos);
            let rf = checked_bone_pos(ped, SKEL_R_FOOT, ped_pos);
            let anchor = match (lf, rf) {
                (Some(l), Some(r)) => Vec3::new((l.x + r.x) * 0.5, (l.y + r.y) * 0.5, (l.z + r.z) * 0.5),
                (Some(p), None) | (None, Some(p)) => p,
                (None, None) => Vec3::new(ped_pos.x, ped_pos.y, ped_pos.z - 0.85),
            };
            let dist = if slot.is_male() { 1.60 } else { 1.40 };
            let menu_shift = -0.11;
            let look = Vec3::new(anchor.x + cam_right.x * menu_shift, anchor.y + cam_right.y * menu_shift, anchor.z + 0.02);
            let cam_pos = Vec3::new(look.x + to_cam.x * dist, look.y + to_cam.y * dist, look.z + 0.38);
            Some((cam_pos, look, anchor, 24.0))
        }
    }
}

pub fn update(desired: ZoomZone, slot: CharacterSlot, now_ms: u64) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());

    if st.active_zone == ZoomZone::Full && desired == ZoomZone::Full {
        if st.pending_deactivate_zoom && now_ms >= st.interp_until_ms {
            if let Some(_lock) = acquire_natives_lock() {
                if st.zoom_cam_a >= 0 {
                    deactivate_cam(st.zoom_cam_a);
                }
                if st.zoom_cam_b >= 0 {
                    deactivate_cam(st.zoom_cam_b);
                }
            }
            st.pending_deactivate_zoom = false;
        }
        if !st.pending_deactivate_zoom {
            if let Some((pos, fwd, _right)) = obody_target::live_camera_frame() {
                st.base_cam_pos = Some(pos);
                st.base_cam_fwd = Some(fwd);
            }
        }
        return;
    }

    let _lock = match acquire_natives_lock() {
        Some(g) => g,
        None => return,
    };

    if desired == ZoomZone::Full {
        if st.active_zone != ZoomZone::Full {
            ZOOM_LOCK_ACTIVE.store(false, Ordering::Release);
            let captured = CAPTURED_WARDROBE_CAM.swap(-1, Ordering::AcqRel);
            if captured >= 0 && is_script_cam(captured) && !is_our_zoom_cam(captured) {
                st.wardrobe_cam = captured;
            }
            let wcam = st.wardrobe_cam;
            let from_cam = st.active_cam;
            if st.owns_render_script_cams {
                if wcam >= 0 && is_script_cam(wcam) {
                    set_cam_active(wcam, true);
                }
                render_script_cams(false, true, 320);
                st.owns_render_script_cams = false;
                st.pending_deactivate_zoom = true;
            } else if wcam >= 0 && is_script_cam(wcam) {
                if from_cam >= 0 && does_cam_exist(from_cam) && from_cam != wcam {
                    set_cam_active_with_interp(wcam, from_cam, 320);
                    deactivate_cam(from_cam);
                    if st.zoom_cam_a >= 0 && st.zoom_cam_a != from_cam {
                        deactivate_cam(st.zoom_cam_a);
                    }
                    if st.zoom_cam_b >= 0 && st.zoom_cam_b != from_cam {
                        deactivate_cam(st.zoom_cam_b);
                    }
                    st.pending_deactivate_zoom = false;
                } else {
                    set_cam_active(wcam, true);
                    if st.zoom_cam_a >= 0 {
                        deactivate_cam(st.zoom_cam_a);
                    }
                    if st.zoom_cam_b >= 0 {
                        deactivate_cam(st.zoom_cam_b);
                    }
                    st.pending_deactivate_zoom = false;
                }
            } else {
                if st.zoom_cam_a >= 0 {
                    deactivate_cam(st.zoom_cam_a);
                }
                if st.zoom_cam_b >= 0 {
                    deactivate_cam(st.zoom_cam_b);
                }
                st.pending_deactivate_zoom = false;
            }
            st.active_cam = -1;
            st.active_zone = ZoomZone::Full;
            st.smooth_cam_pos = None;
            st.smooth_look_pt = None;
            st.reclaim_logged = false;
            st.interp_until_ms = now_ms.saturating_add(360);
            tracing::info!("vi_body [wardrobe_cam]: native interp -> Full (wardrobe_cam={wcam})");
        }
        return;
    }

    if st.active_zone == ZoomZone::Full {
        let raw_cur = get_rendering_cam_raw();
        if raw_cur >= 0 && !is_our_zoom_cam(raw_cur) {
            st.ref_cam = raw_cur;
        }
        let script_cur = if raw_cur >= 0 && is_script_cam(raw_cur) { raw_cur } else { -1 };
        let cap = CAPTURED_WARDROBE_CAM.load(Ordering::Acquire);
        if script_cur >= 0 && !is_our_zoom_cam(script_cur) {
            st.wardrobe_cam = script_cur;
        } else if cap >= 0 && is_script_cam(cap) && !is_our_zoom_cam(cap) {
            st.wardrobe_cam = cap;
        } else {
            st.wardrobe_cam = -1;
        }
        if let Some((pos, fwd, _right)) = obody_target::live_camera_frame() {
            st.base_cam_pos = Some(pos);
            st.base_cam_fwd = Some(fwd);
        }
    }

    let ref_cam_pos = get_cam_coord(st.ref_cam).or_else(|| get_cam_coord(st.wardrobe_cam)).or(st.base_cam_pos);
    let Some(ref_cam_pos) = ref_cam_pos else {
        return;
    };
    let Some(ped) = find_preview_ped(ref_cam_pos) else {
        return;
    };
    let Some(ped_pos) = ped_world_pos(ped) else {
        return;
    };
    let Some((cam_pos, look_pt, bone_pt, fov)) = compute_zone_framing(desired, ped, ped_pos, slot, ref_cam_pos, st.base_cam_fwd)
    else {
        return;
    };

    if desired != st.active_zone {
        let was_full = st.active_zone == ZoomZone::Full;
        let from_cam = if was_full { st.wardrobe_cam } else { st.active_cam };
        let next_cam = if st.use_b {
            let id = ensure_zoom_cam(&mut st.zoom_cam_b);
            ZOOM_CAM_B_ID.store(id, Ordering::Release);
            id
        } else {
            let id = ensure_zoom_cam(&mut st.zoom_cam_a);
            ZOOM_CAM_A_ID.store(id, Ordering::Release);
            id
        };
        if next_cam < 0 {
            if !st.alloc_fail_logged {
                st.alloc_fail_logged = true;
                tracing::warn!("vi_body [wardrobe_cam]: failed to allocate DEFAULT_SCRIPTED_CAMERA (0x019286a9)");
            }
            return;
        }
        st.alloc_fail_logged = false;
        st.use_b = !st.use_b;

        configure_zoom_cam(next_cam, cam_pos, look_pt, fov);
        st.smooth_cam_pos = Some(cam_pos);
        st.smooth_look_pt = Some(look_pt);
        ZOOM_LOCK_ACTIVE.store(true, Ordering::Release);

        let dur = if was_full { 380 } else { 320 };
        if from_cam >= 0 && is_script_cam(from_cam) && from_cam != next_cam {
            set_cam_active_with_interp(next_cam, from_cam, dur);
            deactivate_cam(from_cam);
        } else {
            set_cam_active(next_cam, true);
            if was_full {
                render_script_cams(true, true, dur);
                st.owns_render_script_cams = true;
            }
        }

        let other_zoom = if next_cam == st.zoom_cam_a { st.zoom_cam_b } else { st.zoom_cam_a };
        if other_zoom >= 0 && other_zoom != from_cam {
            deactivate_cam(other_zoom);
        }

        st.active_cam = next_cam;
        st.active_zone = desired;
        st.pending_deactivate_zoom = false;
        st.reclaim_logged = false;
        st.interp_until_ms = now_ms.saturating_add(dur as u64 + 40);
        st.last_track_ms = now_ms;
        let now_rendering = get_rendering_cam_raw();
        let actual_dist = cam_pos.dist(look_pt);
        tracing::info!(
            "vi_body [wardrobe_cam]: native interp -> {desired:?} (cam={next_cam}, from={from_cam}, ref_cam={}, render_now={now_rendering}, owns_rsc={}, fov={fov:.1}, dist={actual_dist:.2}m, ped=({:.2},{:.2},{:.2}), bone=({:.2},{:.2},{:.2}), cam=({:.2},{:.2},{:.2}), look=({:.2},{:.2},{:.2}))",
            st.ref_cam,
            st.owns_render_script_cams,
            ped_pos.x,
            ped_pos.y,
            ped_pos.z,
            bone_pt.x,
            bone_pt.y,
            bone_pt.z,
            cam_pos.x,
            cam_pos.y,
            cam_pos.z,
            look_pt.x,
            look_pt.y,
            look_pt.z,
        );
    } else if now_ms >= st.interp_until_ms {
        let cam = st.active_cam;
        if cam >= 0 && does_cam_exist(cam) {
            let alpha = 0.22f32;
            let sm_pos = match st.smooth_cam_pos {
                Some(prev) => Vec3::new(
                    prev.x + (cam_pos.x - prev.x) * alpha,
                    prev.y + (cam_pos.y - prev.y) * alpha,
                    prev.z + (cam_pos.z - prev.z) * alpha,
                ),
                None => cam_pos,
            };
            let sm_look = match st.smooth_look_pt {
                Some(prev) => Vec3::new(
                    prev.x + (look_pt.x - prev.x) * alpha,
                    prev.y + (look_pt.y - prev.y) * alpha,
                    prev.z + (look_pt.z - prev.z) * alpha,
                ),
                None => look_pt,
            };
            st.smooth_cam_pos = Some(sm_pos);
            st.smooth_look_pt = Some(sm_look);
            configure_zoom_cam(cam, sm_pos, sm_look, fov);

            if !is_cam_rendering(cam) {
                let cur_script = get_rendering_script_cam();
                if cur_script >= 0 && cur_script != cam && !is_our_zoom_cam(cur_script) {
                    st.wardrobe_cam = cur_script;
                    deactivate_cam(cur_script);
                }
                if !is_cam_active(cam) || (cur_script >= 0 && cur_script != cam) {
                    set_cam_active(cam, true);
                }
                if cur_script < 0 || st.owns_render_script_cams {
                    render_script_cams(true, false, 0);
                    st.owns_render_script_cams = true;
                }
                if !st.reclaim_logged {
                    st.reclaim_logged = true;
                    tracing::info!(
                        "vi_body [wardrobe_cam]: re-asserted zoom cam={cam} (raw_render={}, script_render={cur_script}, active={})",
                        get_rendering_cam_raw(),
                        is_cam_active(cam)
                    );
                }
            }
            st.last_track_ms = now_ms;
        } else {
            ZOOM_LOCK_ACTIVE.store(false, Ordering::Release);
            st.active_cam = -1;
            st.active_zone = ZoomZone::Full;
            st.smooth_cam_pos = None;
            st.smooth_look_pt = None;
        }
    }
}

pub fn reset_immediate() {
    ZOOM_LOCK_ACTIVE.store(false, Ordering::Release);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let captured = CAPTURED_WARDROBE_CAM.swap(-1, Ordering::AcqRel);
    if captured >= 0 && !is_our_zoom_cam(captured) {
        st.wardrobe_cam = captured;
    }
    let had_zoom = st.active_zone != ZoomZone::Full || st.active_cam >= 0 || st.owns_render_script_cams;
    if had_zoom {
        if let Some(_lock) = acquire_natives_lock() {
            if st.zoom_cam_a >= 0 {
                deactivate_cam(st.zoom_cam_a);
            }
            if st.zoom_cam_b >= 0 {
                deactivate_cam(st.zoom_cam_b);
            }
            if st.owns_render_script_cams {
                if st.wardrobe_cam >= 0 && does_cam_exist(st.wardrobe_cam) {
                    set_cam_active(st.wardrobe_cam, true);
                }
                render_script_cams(false, false, 0);
            } else if st.wardrobe_cam >= 0 && does_cam_exist(st.wardrobe_cam) {
                set_cam_active(st.wardrobe_cam, true);
            }
        }
        tracing::info!(
            "vi_body [wardrobe_cam]: restored native Wardrobe cam (wcam={}, owns_rsc={})",
            st.wardrobe_cam,
            st.owns_render_script_cams
        );
    }
    st.active_cam = -1;
    st.active_zone = ZoomZone::Full;
    st.wardrobe_cam = -1;
    st.ref_cam = -1;
    st.owns_render_script_cams = false;
    st.base_cam_pos = None;
    st.base_cam_fwd = None;
    st.smooth_cam_pos = None;
    st.smooth_look_pt = None;
    st.interp_until_ms = 0;
    st.pending_deactivate_zoom = false;
    st.alloc_fail_logged = false;
    st.reclaim_logged = false;
}
