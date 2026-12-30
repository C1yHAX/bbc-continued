//! Keeps the combat keys working where the game switches them off.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::FREE_COMBAT_ON;
use crate::game::{BASE, Hook, Placed, log_once, place_all, rd};

const DISABLE_PLAYER_FIRING_RVA: usize = 0x0451_2980;
const DISABLE_PLAYER_FIRING_ENTRY: [u8; 7] = [0x53, 0x48, 0x83, 0xec, 0x20, 0x89, 0xd3];
const DISABLE_CONTROL_ACTION_RVA: usize = 0x04be_d290;

const DISABLE_CONTROL_ACTION_ENTRY: [u8; 14] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x30];
const DISABLE_RELATED_CONTROLS_RVA: usize = 0x04be_d5a0;
const DISABLE_RELATED_CONTROLS_ENTRY: [u8; 9] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x89, 0xd6];
const INPUT_DISABLE_RVA: usize = 0x0198_c8a0;
const INPUT_DISABLE_RELATED_RVA: usize = 0x00e7_7590;
const INPUT_DISABLE_ENTRY: [u8; 9] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x28];
const INPUT_ID_OF_HASH_RVA: usize = 0x00b1_b050;
const CLUB_STAGE_MOVEMENT_INPUT_HASHES: &[u32] = &[0xd9d0_e1c0, 0x8ffc_75d6, 0x71e5_e8ef, 0x0b52_4fdb];

const COMBAT_INPUT_HASHES: &[u32] = &[
    0x07ce_1e61,
    0xf84f_a74f,
    0xb238_fe0b,
    0x09ad_d391,
    0xac4b_d4f1,
    0xe30c_d707,
    0x7384_6677,
    0x7339_01f3,
    0x50ba_1a77,
    0xd7ca_fcef,
    0xf433_0038,
    0xee28_04d0,
    0x27ad_4433,
    0x889a_626f,
    0x0c97_bac7,
    0x215b_d5f2,
    0x72c2_88e6,
    0xb5ee_efb7,
    0x6070_d032,
];

static ORIG_INPUT_DISABLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_INPUT_DISABLE_RELATED: AtomicUsize = AtomicUsize::new(0);
static COMBAT_INPUT_IDS: Mutex<Vec<(usize, Vec<u32>)>> = Mutex::new(Vec::new());
static CLUB_STAGE_INPUT_IDS: Mutex<Vec<(usize, Vec<u32>)>> = Mutex::new(Vec::new());
static ORIG_DISABLE_FIRING: AtomicUsize = AtomicUsize::new(0);
static ORIG_DISABLE_CTRL: AtomicUsize = AtomicUsize::new(0);
static ORIG_DISABLE_RELATED: AtomicUsize = AtomicUsize::new(0);

#[inline]
fn is_combat_input_hash(hash: u32) -> bool {
    COMBAT_INPUT_HASHES.contains(&hash)
}

#[inline]
fn is_club_stage_movement_input_hash(hash: u32) -> bool {
    CLUB_STAGE_MOVEMENT_INPUT_HASHES.contains(&hash)
}

extern "C" fn hook_disable_player_firing(player_idx: u8, disable: u8) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(u8, u8) = unsafe { std::mem::transmute(ORIG_DISABLE_FIRING.load(Ordering::Acquire)) };
        return o(player_idx, disable);
    }
    if disable != 0 {
        log_once(13, player_idx as u32, format_args!("blocked DISABLE_PLAYER_FIRING(player={player_idx}, true)"));
        return;
    }
    let orig: extern "C" fn(u8, u8) = unsafe { std::mem::transmute(ORIG_DISABLE_FIRING.load(Ordering::Acquire)) };
    orig(player_idx, disable);
}

extern "C" fn hook_disable_control_action(pad_idx: i32, input_hash: u32, disable_related: u8) {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !stage_on {
        let o: extern "C" fn(i32, u32, u8) = unsafe { std::mem::transmute(ORIG_DISABLE_CTRL.load(Ordering::Acquire)) };
        return o(pad_idx, input_hash, disable_related);
    }
    if pad_idx == 0 && combat_on && is_combat_input_hash(input_hash) {
        log_once(14, input_hash, format_args!("blocked DISABLE_CONTROL_ACTION for combat input {input_hash:#010x}"));
        return;
    }
    if pad_idx == 0 && stage_on && is_club_stage_movement_input_hash(input_hash) {
        log_once(62, input_hash, format_args!("kept stage jump/climb input {input_hash:#010x} enabled while on club shift"));
        return;
    }
    let orig: extern "C" fn(i32, u32, u8) = unsafe { std::mem::transmute(ORIG_DISABLE_CTRL.load(Ordering::Acquire)) };
    orig(pad_idx, input_hash, disable_related);
}

extern "C" fn hook_disable_related_controls(pad_idx: i32, input_hash: u32) {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !stage_on {
        let o: extern "C" fn(i32, u32) = unsafe { std::mem::transmute(ORIG_DISABLE_RELATED.load(Ordering::Acquire)) };
        return o(pad_idx, input_hash);
    }
    if pad_idx == 0 && combat_on && is_combat_input_hash(input_hash) {
        log_once(15, input_hash, format_args!("blocked DISABLE_RELATED_CONTROLS for combat input {input_hash:#010x}"));
        return;
    }
    if pad_idx == 0 && stage_on && is_club_stage_movement_input_hash(input_hash) {
        log_once(
            63,
            input_hash,
            format_args!("kept stage jump/climb related input {input_hash:#010x} enabled while on club shift"),
        );
        return;
    }
    let orig: extern "C" fn(i32, u32) = unsafe { std::mem::transmute(ORIG_DISABLE_RELATED.load(Ordering::Acquire)) };
    orig(pad_idx, input_hash);
}

fn is_combat_input_id(map: usize, id_ptr: *const u8) -> bool {
    if map == 0 || id_ptr.is_null() {
        return false;
    }
    let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
    if id == 0 {
        return false;
    }
    let mut g = COMBAT_INPUT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    if !g.iter().any(|(m, _)| *m == map) {
        let base = BASE.load(Ordering::Acquire);
        let id_of: extern "C" fn(usize, *mut u32, u32) = unsafe { std::mem::transmute(base + INPUT_ID_OF_HASH_RVA) };
        let ids: Vec<u32> = COMBAT_INPUT_HASHES
            .iter()
            .map(|&h| {
                let mut out: u32 = 0;
                id_of(map, &mut out, h);
                out & 0x00ff_ffff
            })
            .filter(|&v| v != 0)
            .collect();
        tracing::info!("classic-mode: control map {map:#x}: {} combat inputs found", ids.len());
        g.push((map, ids));
    }
    g.iter().any(|(m, ids)| *m == map && ids.contains(&id))
}

fn is_club_stage_input_id(map: usize, id_ptr: *const u8) -> bool {
    if map == 0 || id_ptr.is_null() {
        return false;
    }
    let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
    if id == 0 {
        return false;
    }
    let mut g = CLUB_STAGE_INPUT_IDS.lock().unwrap_or_else(|e| e.into_inner());
    if !g.iter().any(|(m, _)| *m == map) {
        let base = BASE.load(Ordering::Acquire);
        let id_of: extern "C" fn(usize, *mut u32, u32) = unsafe { std::mem::transmute(base + INPUT_ID_OF_HASH_RVA) };
        let ids: Vec<u32> = CLUB_STAGE_MOVEMENT_INPUT_HASHES
            .iter()
            .map(|&h| {
                let mut out: u32 = 0;
                id_of(map, &mut out, h);
                out & 0x00ff_ffff
            })
            .filter(|&v| v != 0)
            .collect();
        tracing::info!("classic-mode: control map {map:#x}: {} stage-movement inputs found", ids.len());
        g.push((map, ids));
    }
    g.iter().any(|(m, ids)| *m == map && ids.contains(&id))
}

extern "C" fn hook_input_disable(map: usize, id_ptr: *const u8, flag: u32) {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !stage_on {
        let o: extern "C" fn(usize, *const u8, u32) = unsafe { std::mem::transmute(ORIG_INPUT_DISABLE.load(Ordering::Acquire)) };
        return o(map, id_ptr, flag);
    }
    if combat_on && is_combat_input_id(map, id_ptr) {
        let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
        log_once(56, id, format_args!("kept combat input {id:#x} enabled (game asked to disable it)"));
        return;
    }
    if stage_on && is_club_stage_input_id(map, id_ptr) {
        let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
        log_once(64, id, format_args!("kept stage jump/climb input {id:#x} enabled while on club shift"));
        return;
    }
    let orig: extern "C" fn(usize, *const u8, u32) = unsafe { std::mem::transmute(ORIG_INPUT_DISABLE.load(Ordering::Acquire)) };
    orig(map, id_ptr, flag);
}

extern "C" fn hook_input_disable_related(map: usize, id_ptr: *const u8, flag: u32) {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !stage_on {
        let o: extern "C" fn(usize, *const u8, u32) =
            unsafe { std::mem::transmute(ORIG_INPUT_DISABLE_RELATED.load(Ordering::Acquire)) };
        return o(map, id_ptr, flag);
    }
    if combat_on && is_combat_input_id(map, id_ptr) {
        let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
        log_once(57, id, format_args!("kept combat input {id:#x} and its related inputs enabled"));
        return;
    }
    if stage_on && is_club_stage_input_id(map, id_ptr) {
        let id: u32 = unsafe { rd::<u32>(id_ptr as usize) } & 0x00ff_ffff;
        log_once(65, id, format_args!("kept stage jump/climb input {id:#x} and its related inputs enabled"));
        return;
    }
    let orig: extern "C" fn(usize, *const u8, u32) =
        unsafe { std::mem::transmute(ORIG_INPUT_DISABLE_RELATED.load(Ordering::Acquire)) };
    orig(map, id_ptr, flag);
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 5] = [
        (
            "DISABLE_PLAYER_FIRING",
            DISABLE_PLAYER_FIRING_RVA,
            &DISABLE_PLAYER_FIRING_ENTRY,
            hook_disable_player_firing as *const (),
            &ORIG_DISABLE_FIRING,
        ),
        (
            "DISABLE_CONTROL_ACTION",
            DISABLE_CONTROL_ACTION_RVA,
            &DISABLE_CONTROL_ACTION_ENTRY,
            hook_disable_control_action as *const (),
            &ORIG_DISABLE_CTRL,
        ),
        (
            "DISABLE_RELATED_CONTROLS",
            DISABLE_RELATED_CONTROLS_RVA,
            &DISABLE_RELATED_CONTROLS_ENTRY,
            hook_disable_related_controls as *const (),
            &ORIG_DISABLE_RELATED,
        ),
        ("InputDisable", INPUT_DISABLE_RVA, &INPUT_DISABLE_ENTRY, hook_input_disable as *const (), &ORIG_INPUT_DISABLE),
        (
            "InputDisableRelated",
            INPUT_DISABLE_RELATED_RVA,
            &INPUT_DISABLE_ENTRY,
            hook_input_disable_related as *const (),
            &ORIG_INPUT_DISABLE_RELATED,
        ),
    ];
    place_all(base, &hooks)
}
