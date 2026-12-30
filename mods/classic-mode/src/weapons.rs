//! Drawing, aiming and firing where the game says no.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::aim::{local_player_targeting_10b0, targeting_aims_at_essential_ped};
use crate::damage::{IS_DEAD_OR_DYING_RVA, clear_npc_invincibility};
use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, wr};
use crate::people::{
    ENTITY_ID_OFF, ENTITY_TYPE_OFF, ENTITY_TYPE_PED, ENTITY_TYPE_VEHICLE, is_essential_ped, is_in_player_group,
    is_local_player_id, is_protagonist_ped,
};
use crate::zones::GET_PED_FLAGS_COMP_RVA;
use crate::{FREE_COMBAT_ON, KILL_ALLIES, KILL_ESSENTIAL};

const GET_WEAPON_BLOCK_REASON_RVA: usize = 0x0063_2380;
const GET_WEAPON_BLOCK_REASON_ENTRY: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];
const CANNOT_FIRE_AT_PED_RVA: usize = 0x027f_e400;
const CANNOT_FIRE_AT_PED_ENTRY: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x30];
const CAN_EQUIP_WEAPON_RVA: usize = 0x0146_6850;

const CAN_EQUIP_WEAPON_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00];
const GET_WEAPON_BLOCK_INNER_RVA: usize = 0x0379_e800;
const GET_WEAPON_BLOCK_INNER_ENTRY: [u8; 8] = [0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38];
const CAN_FIRE_AT_TARGET_RVA: usize = 0x037b_5720;
const CAN_FIRE_AT_TARGET_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xd6];
const CAN_ATTACK_TARGET_RVA: usize = 0x0379_e6e0;
const CAN_ATTACK_TARGET_ENTRY: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x30, 0x49, 0x89, 0xd6];
const DEFENSIVE_TEST_RVA: usize = 0x0089_f650;
const DEFENSIVE_TEST_ENTRY: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];
const RETICLE_STATE_RVA: usize = 0x027f_23c0;

const RETICLE_STATE_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x58, 0x04, 0x00, 0x00];
const CAN_FIRE_AT_ENTITY_RVA: usize = 0x00d1_c240;

const CAN_FIRE_AT_ENTITY_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x98, 0x00, 0x00, 0x00];
const GET_WEAPON_USE_CODE_RVA: usize = 0x017b_34a0;
const GET_WEAPON_USE_CODE_ENTRY: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x50];
const GUN_FSM_BLOCKED_ENTER_RVA: usize = 0x02c4_b2b0;
const GUN_FSM_BLOCKED_ENTER_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28];
const IS_TARGETING_BLOCKED_RVA: usize = 0x00d1_bb00;
const IS_TARGETING_BLOCKED_ENTRY: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20];
const CAN_FIRE_WEAPON_RVA: usize = 0x0034_97a0;
const CAN_FIRE_WEAPON_ENTRY: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x60, 0x01, 0x00, 0x00];
const CAN_FIRE_AT_VEHICLE_RVA: usize = 0x00d1_cc80;
const CAN_FIRE_AT_VEHICLE_ENTRY: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xcf];
const GET_WEAPON_USE_COMP_RVA: usize = 0x0520_f7a0;

static ORIG_DEFENSIVE_TEST: AtomicUsize = AtomicUsize::new(0);
static ORIG_HOLD_BACK: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
static ORIG_RETICLE_STATE: AtomicUsize = AtomicUsize::new(0);
static ORIG_WEAPON_BLOCK: AtomicUsize = AtomicUsize::new(0);
static ORIG_CANNOT_FIRE: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_EQUIP_WEAPON: AtomicUsize = AtomicUsize::new(0);
static ORIG_WEAPON_BLOCK_INNER: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_FIRE_AT_TARGET: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_ATTACK_TARGET: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_FIRE_AT_ENTITY: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_WEAPON_USE_CODE: AtomicUsize = AtomicUsize::new(0);
static ORIG_GUN_FSM_BLOCKED_ENTER: AtomicUsize = AtomicUsize::new(0);
static ORIG_IS_TARGETING_BLOCKED: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_FIRE_WEAPON: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_FIRE_AT_VEHICLE: AtomicUsize = AtomicUsize::new(0);

extern "C" fn hook_get_weapon_block_reason(ped: usize) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize) -> u32 = unsafe { std::mem::transmute(ORIG_WEAPON_BLOCK.load(Ordering::Acquire)) };
        return o(ped);
    }
    let orig: extern "C" fn(usize) -> u32 = unsafe { std::mem::transmute(ORIG_WEAPON_BLOCK.load(Ordering::Acquire)) };
    let reason = orig(ped);
    if reason == 0 || ped == 0 {
        return reason;
    }
    let base = BASE.load(Ordering::Acquire);
    let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, ped_id) } {
        return reason;
    }

    match reason {
        0x04 | 0x09 | 0x0a | 0x14 | 0x26 | 0x2e | 0x27 | 0x28 => {
            log_once(11, reason, format_args!("bypassed weapon block reason {reason:#x} for player"));
            0
        }
        _ => {
            log_once(12, reason, format_args!("preserved physical/state weapon block reason {reason:#x}"));
            reason
        }
    }
}

extern "C" fn hook_cannot_fire_at_ped(player: usize, target: usize, check_trait: u8) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, u8) -> u8 = unsafe { std::mem::transmute(ORIG_CANNOT_FIRE.load(Ordering::Acquire)) };
        return o(player, target, check_trait);
    }
    let orig: extern "C" fn(usize, usize, u8) -> u8 = unsafe { std::mem::transmute(ORIG_CANNOT_FIRE.load(Ordering::Acquire)) };
    let res = orig(player, target, check_trait);
    if res == 0 || target == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { is_essential_ped(base, player, target) } {
        return res;
    }
    log_once(16, res as u32, format_args!("unblocked aiming/firing at non-essential NPC (reason={res:#x})"));
    0
}

extern "C" fn hook_can_equip_weapon(ped: usize, item: usize, params: usize) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize) -> u8 =
            unsafe { std::mem::transmute(ORIG_CAN_EQUIP_WEAPON.load(Ordering::Acquire)) };
        return o(ped, item, params);
    }
    let base = BASE.load(Ordering::Acquire);
    let mut is_player = false;
    if ped != 0 {
        let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
        if unsafe { is_local_player_id(base, ped_id) } {
            is_player = true;
            let get_flags: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PED_FLAGS_COMP_RVA) };
            let flags = get_flags(ped_id);
            if flags != 0 {
                unsafe {
                    let f58: u8 = rd(flags + 0x58);
                    let fe4: u8 = rd(flags + 0xe4);
                    if (f58 & 0x10) != 0 {
                        wr(flags + 0x58, f58 & !0x10);
                        log_once(25, 0x58, format_args!("cleared CPedFlags +0x58 bit 4 (weapon-equip ban) for player"));
                    }
                    if (fe4 & 0x10) != 0 {
                        wr(flags + 0xe4, fe4 & !0x10);
                        log_once(25, 0xe4, format_args!("cleared CPedFlags +0xe4 bit 4 (weapon-equip reset ban) for player"));
                    }
                }
            }
        }
    }

    let orig: extern "C" fn(usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_CAN_EQUIP_WEAPON.load(Ordering::Acquire)) };
    let res = orig(ped, item, params);
    if res == 0 && is_player && item != 0 {
        let item_def: usize = unsafe { rd(item + 0x28) };
        if item_def != 0 {
            let item_hash: u32 = unsafe { rd(item_def + 0x20) };
            log_once(26, item_hash, format_args!("CanEquipWeapon still returned false for local player item {item_hash:#010x}"));
        }
    }
    res
}

extern "C" fn hook_get_weapon_block_inner(ped: usize, flags_ptr: usize) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize) -> u32 =
            unsafe { std::mem::transmute(ORIG_WEAPON_BLOCK_INNER.load(Ordering::Acquire)) };
        return o(ped, flags_ptr);
    }
    let orig: extern "C" fn(usize, usize) -> u32 =
        unsafe { std::mem::transmute(ORIG_WEAPON_BLOCK_INNER.load(Ordering::Acquire)) };
    let mut reason = orig(ped, flags_ptr);
    if reason == 0 || ped == 0 {
        return reason;
    }
    let base = BASE.load(Ordering::Acquire);
    let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, ped_id) } {
        return reason;
    }
    if reason == 0x0a && flags_ptr != 0 {
        let mut flags: u32 = unsafe { rd::<u32>(flags_ptr) } | 1;
        reason = orig(ped, &mut flags as *mut u32 as usize);
        log_once(33, 0x0a, format_args!("skipped GetWeaponBlockReasonInner hold 0xa for player (next answer {reason:#x})"));
        if reason == 0 {
            return 0;
        }
    }
    match reason {
        0x04 | 0x09 | 0x0a | 0x14 | 0x15 | 0x26 | 0x2e | 0x27 | 0x28 => {
            log_once(33, reason, format_args!("bypassed GetWeaponBlockReasonInner reason {reason:#x} for player"));
            0
        }
        _ => {
            log_once(34, reason, format_args!("preserved GetWeaponBlockReasonInner reason {reason:#x} for player"));
            reason
        }
    }
}

extern "C" fn hook_can_fire_at_target(player: usize, target: usize, flags_ptr: usize) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize) -> u32 =
            unsafe { std::mem::transmute(ORIG_CAN_FIRE_AT_TARGET.load(Ordering::Acquire)) };
        return o(player, target, flags_ptr);
    }
    let orig: extern "C" fn(usize, usize, usize) -> u32 =
        unsafe { std::mem::transmute(ORIG_CAN_FIRE_AT_TARGET.load(Ordering::Acquire)) };
    let reason = orig(player, target, flags_ptr);
    if reason == 0 || player == 0 {
        return reason;
    }
    let base = BASE.load(Ordering::Acquire);
    let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, player_id) } {
        return reason;
    }
    if target != 0
        && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
        && !unsafe { is_essential_ped(base, player, target) }
    {
        match reason {
            0x05 | 0x06 | 0x07 | 0x18 | 0x29 | 0x2a => {
                log_once(36, reason, format_args!("bypassed CanFireWeaponAtTarget reason {reason:#x} on non-essential NPC"));
                return 0;
            }
            _ => {}
        }
    }
    reason
}

extern "C" fn hook_can_attack_target(player: usize, target: usize, a3: u32, a4: u8, a5: u8) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, u32, u8, u8) -> u32 =
            unsafe { std::mem::transmute(ORIG_CAN_ATTACK_TARGET.load(Ordering::Acquire)) };
        return o(player, target, a3, a4, a5);
    }
    let orig: extern "C" fn(usize, usize, u32, u8, u8) -> u32 =
        unsafe { std::mem::transmute(ORIG_CAN_ATTACK_TARGET.load(Ordering::Acquire)) };
    let reason = orig(player, target, a3, a4, a5);
    if reason == 0 || player == 0 {
        return reason;
    }
    let base = BASE.load(Ordering::Acquire);
    let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, player_id) } {
        return reason;
    }
    if target != 0
        && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
        && !unsafe { is_essential_ped(base, player, target) }
    {
        match reason {
            0x19 | 0x1a | 0x1b | 0x1c => {
                log_once(37, reason, format_args!("bypassed CanAttackTarget reason {reason:#x} on non-essential NPC"));
                return 0;
            }
            _ => {}
        }
    }
    reason
}

extern "C" fn hook_defensive_test(ped: usize, flags: u32) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_DEFENSIVE_TEST.load(Ordering::Acquire)) };
        return o(ped, flags);
    }
    let orig: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_DEFENSIVE_TEST.load(Ordering::Acquire)) };
    let res = orig(ped, flags);
    if res == 0 || ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, rd::<u32>(ped + ENTITY_ID_OFF)) } {
        return res;
    }
    log_once(53, flags, format_args!("cleared the player's defensive mode (flags {flags:#x})"));
    0
}

fn hold_back(i: usize, this: usize) -> u8 {
    let orig: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_HOLD_BACK[i].load(Ordering::Acquire)) };
    let res = orig(this);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || this == 0 {
        return res;
    }
    let ped: usize = unsafe { rd(this + 8) };
    if ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, rd::<u32>(ped + ENTITY_ID_OFF)) } {
        return res;
    }
    log_once(54, i as u32, format_args!("released the player's weapon hold-back {i}"));
    0
}

extern "C" fn hook_hold_back_0(this: usize) -> u8 {
    hold_back(0, this)
}

extern "C" fn hook_hold_back_1(this: usize) -> u8 {
    hold_back(1, this)
}

extern "C" fn hook_hold_back_2(this: usize) -> u8 {
    hold_back(2, this)
}

extern "C" fn hook_reticle_state(hud: usize, ped: usize, weapon: usize, out: *mut u8) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize, *mut u8) -> u32 =
            unsafe { std::mem::transmute(ORIG_RETICLE_STATE.load(Ordering::Acquire)) };
        return o(hud, ped, weapon, out);
    }
    let orig: extern "C" fn(usize, usize, usize, *mut u8) -> u32 =
        unsafe { std::mem::transmute(ORIG_RETICLE_STATE.load(Ordering::Acquire)) };
    let state = orig(hud, ped, weapon, out);
    if !out.is_null() && ped != 0 && unsafe { *out } != 0 {
        let base = BASE.load(Ordering::Acquire);
        if unsafe { is_local_player_id(base, rd::<u32>(ped + ENTITY_ID_OFF)) } {
            unsafe { *out = 0 };
            log_once(55, state, format_args!("cleared the blocked (defensive) crosshair (state {state:#x})"));
        }
    }
    state
}

extern "C" fn hook_can_fire_at_entity(attacker: usize, weapon_info: usize, target: usize) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize) -> u8 =
            unsafe { std::mem::transmute(ORIG_CAN_FIRE_AT_ENTITY.load(Ordering::Acquire)) };
        return o(attacker, weapon_info, target);
    }
    let orig: extern "C" fn(usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_CAN_FIRE_AT_ENTITY.load(Ordering::Acquire)) };
    let res = orig(attacker, weapon_info, target);
    if attacker == 0 || target == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let attacker_id: u32 = unsafe { rd(attacker + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, attacker_id) } {
        return res;
    }
    let target_type = unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) };
    if target_type != ENTITY_TYPE_PED {
        if res == 0 && target_type != ENTITY_TYPE_VEHICLE {
            let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
            log_once(
                60,
                (target_type as u32) << 24 | (target_id & 0x1ffff),
                format_args!("allowed CanFireAtEntity for non-ped entity (type={target_type}, entity_id={target_id:#x})"),
            );
            return 1;
        }
        return res;
    }
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    if unsafe { is_essential_ped(base, attacker, target) } {
        return res;
    }
    let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
    let dead = is_dead(target_id) != 0;
    if !dead {
        unsafe { clear_npc_invincibility(base, target) };
        if KILL_ESSENTIAL.load(Ordering::Relaxed) {
            let protag = unsafe { is_protagonist_ped(base, target) };
            let in_grp = unsafe { is_in_player_group(base, attacker, target) };
            if protag || in_grp {
                log_once(
                    65,
                    (target_id & 0x1ffff) | ((res as u32) << 20),
                    format_args!(
                        "aiming at essential NPC under KILL_ESSENTIAL (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp}, orig_can_fire={res})"
                    ),
                );
            }
        }
    }
    if res != 0 {
        return res;
    }
    log_once(
        60,
        (target_id & 0x1ffff) | ((dead as u32) << 20),
        format_args!("allowed CanFireAtEntity for non-essential NPC (entity_id={target_id:#x}, dead={dead})"),
    );
    1
}

extern "C" fn hook_get_weapon_use_code(ped: usize, use_b: u8, no_shortcut: u8, sel: usize) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u8, u8, usize) -> u32 =
            unsafe { std::mem::transmute(ORIG_GET_WEAPON_USE_CODE.load(Ordering::Acquire)) };
        return o(ped, use_b, no_shortcut, sel);
    }
    let orig: extern "C" fn(usize, u8, u8, usize) -> u32 =
        unsafe { std::mem::transmute(ORIG_GET_WEAPON_USE_CODE.load(Ordering::Acquire)) };
    let res = orig(ped, use_b, no_shortcut, sel);
    if res == 1 || ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, ped_id) } {
        return res;
    }
    let get_comp: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_WEAPON_USE_COMP_RVA) };
    let comp = get_comp(ped_id);
    let (a, b, c, d, hold, flags) = if comp != 0 {
        unsafe {
            (
                rd::<u32>(comp + 0x60),
                rd::<u32>(comp + 0x64),
                rd::<u32>(comp + 0x68),
                rd::<u32>(comp + 0x6c),
                rd::<u32>(comp + 0x1c8),
                rd::<u32>(comp + 0x10),
            )
        }
    } else {
        (0, 0, 0, 0, 0xffff_ffff, 0)
    };
    let bypass = match res {
        0x19 | 0x1f | 0x21 | 0x23 => true,
        0x1a => {
            let (player, player_tgt) = unsafe { local_player_targeting_10b0(base) };
            !unsafe { targeting_aims_at_essential_ped(base, player, player_tgt) }
        }
        _ => false,
    };
    let mut key = res;
    key = key.wrapping_mul(0x0100_0193) ^ a;
    key = key.wrapping_mul(0x0100_0193) ^ b;
    key = key.wrapping_mul(0x0100_0193) ^ c;
    key = key.wrapping_mul(0x0100_0193) ^ d;
    key = key.wrapping_mul(0x0100_0193) ^ hold;
    if bypass {
        log_once(
            61,
            key,
            format_args!(
                "bypassed GetWeaponUseCode {res:#x} -> 1 for player (A={a:#x}, B={b:#x}, C={c:#x}, D={d:#x}, hold={hold}, flags={flags:#x})"
            ),
        );
        1
    } else {
        log_once(
            62,
            key,
            format_args!(
                "preserved GetWeaponUseCode {res:#x} for player (A={a:#x}, B={b:#x}, C={c:#x}, D={d:#x}, hold={hold}, flags={flags:#x})"
            ),
        );
        res
    }
}

extern "C" fn hook_gun_fsm_blocked_enter(task: usize, ped: usize) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize) = unsafe { std::mem::transmute(ORIG_GUN_FSM_BLOCKED_ENTER.load(Ordering::Acquire)) };
        return o(task, ped);
    }
    let orig: extern "C" fn(usize, usize) = unsafe { std::mem::transmute(ORIG_GUN_FSM_BLOCKED_ENTER.load(Ordering::Acquire)) };
    if ped != 0 {
        let base = BASE.load(Ordering::Acquire);
        let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
        if unsafe { is_local_player_id(base, ped_id) } {
            let get_comp: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_WEAPON_USE_COMP_RVA) };
            let comp = get_comp(ped_id);
            let (hold, flags) =
                if comp != 0 { unsafe { (rd::<u32>(comp + 0x1c8), rd::<u32>(comp + 0x10)) } } else { (0xffff_ffff, 0) };
            log_once(
                63,
                hold ^ flags.rotate_left(7),
                format_args!("gun FSM entered blocked state 6 for player (hold={hold}, comp43_flags={flags:#x})"),
            );
        }
    }
    orig(task, ped);
}

extern "C" fn hook_is_targeting_blocked(ped: usize, weapon_slot: u32) -> u8 {
    let orig: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_IS_TARGETING_BLOCKED.load(Ordering::Acquire)) };
    let res = orig(ped, weapon_slot);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, ped_id) } {
        return res;
    }
    let (_, targeting) = unsafe { local_player_targeting_10b0(base) };
    if unsafe { targeting_aims_at_essential_ped(base, ped, targeting) } {
        return res;
    }
    let (f0, f2, f3) = if targeting != 0 {
        unsafe {
            let f0: u8 = rd(targeting + 0x15f0);
            let f2: u8 = rd(targeting + 0x15f2);
            let f3: u8 = rd(targeting + 0x15f3);
            if f0 != 0 {
                wr::<u8>(targeting + 0x15f0, 0);
            }
            if f2 != 0 {
                wr::<u8>(targeting + 0x15f2, 0);
            }
            if f3 != 0 {
                wr::<u8>(targeting + 0x15f3, 0);
            }
            (f0, f2, f3)
        }
    } else {
        (0, 0, 0)
    };
    let key = (weapon_slot & 0xff) | ((f0 as u32) << 8) | ((f2 as u32) << 16) | ((f3 as u32) << 24);
    log_once(88, key, format_args!("bypassed IsTargetingBlocked 0x140d1bb00 (slot={weapon_slot}, locks=[{f0}, {f2}, {f3}])"));
    0
}

extern "C" fn hook_can_fire_weapon(ctx: usize, case_id: u32) -> u8 {
    let orig: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_CAN_FIRE_WEAPON.load(Ordering::Acquire)) };
    let res = orig(ctx, case_id);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || ctx == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let shooter: usize = unsafe { rd(ctx) };
    if shooter == 0 || !unsafe { is_local_player_id(base, rd::<u32>(shooter + ENTITY_ID_OFF)) } {
        return res;
    }
    let target: usize = unsafe { rd(ctx + 0x68) };
    let target_is_essential = if target != 0 && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        unsafe { is_essential_ped(base, shooter, target) }
    } else {
        let (_, targeting) = unsafe { local_player_targeting_10b0(base) };
        unsafe { targeting_aims_at_essential_ped(base, shooter, targeting) }
    };
    if target_is_essential {
        return res;
    }
    match case_id {
        0x04 | 0x05 | 0x06 | 0x07 | 0x0d => {
            let tid = if target != 0 { unsafe { rd::<u32>(target + ENTITY_ID_OFF) } } else { 0 };
            log_once(
                89,
                (case_id << 20) | (tid & 0x1ffff),
                format_args!("bypassed CanFireWeapon 0x1403497a0 case {case_id:#x} for player (target_id={tid:#x})"),
            );
            0
        }
        _ => {
            if target != 0 {
                let ttype = unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) };
                log_once(
                    89,
                    0x8000_0000 | (case_id << 8) | (ttype as u32),
                    format_args!(
                        "CanFireWeapon 0x1403497a0 preserved block case {case_id:#x} while aiming at entity (type={ttype})"
                    ),
                );
            }
            res
        }
    }
}

extern "C" fn hook_can_fire_at_vehicle(attacker: usize, vehicle: usize, weapon_info: usize) -> u8 {
    let orig: extern "C" fn(usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_CAN_FIRE_AT_VEHICLE.load(Ordering::Acquire)) };
    let res = orig(attacker, vehicle, weapon_info);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res != 0 || attacker == 0 || vehicle == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, rd::<u32>(attacker + ENTITY_ID_OFF)) } {
        return res;
    }
    let veh_id: u32 = unsafe { rd(vehicle + ENTITY_ID_OFF) };
    if KILL_ESSENTIAL.load(Ordering::Relaxed) || KILL_ALLIES.load(Ordering::Relaxed) {
        log_once(90, veh_id & 0x1ffff, format_args!("allowed CanFireAtVehicle 0x140d1cc80 for player (veh_id={veh_id:#x})"));
        return 1;
    }
    res
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 17] = [
        (
            "GetWeaponBlockReason",
            GET_WEAPON_BLOCK_REASON_RVA,
            &GET_WEAPON_BLOCK_REASON_ENTRY,
            hook_get_weapon_block_reason as *const (),
            &ORIG_WEAPON_BLOCK,
        ),
        (
            "CannotFireAtPed",
            CANNOT_FIRE_AT_PED_RVA,
            &CANNOT_FIRE_AT_PED_ENTRY,
            hook_cannot_fire_at_ped as *const (),
            &ORIG_CANNOT_FIRE,
        ),
        (
            "CanEquipWeapon",
            CAN_EQUIP_WEAPON_RVA,
            &CAN_EQUIP_WEAPON_ENTRY,
            hook_can_equip_weapon as *const (),
            &ORIG_CAN_EQUIP_WEAPON,
        ),
        (
            "GetWeaponBlockReasonInner",
            GET_WEAPON_BLOCK_INNER_RVA,
            &GET_WEAPON_BLOCK_INNER_ENTRY,
            hook_get_weapon_block_inner as *const (),
            &ORIG_WEAPON_BLOCK_INNER,
        ),
        (
            "CanFireWeaponAtTarget",
            CAN_FIRE_AT_TARGET_RVA,
            &CAN_FIRE_AT_TARGET_ENTRY,
            hook_can_fire_at_target as *const (),
            &ORIG_CAN_FIRE_AT_TARGET,
        ),
        (
            "CanAttackTarget",
            CAN_ATTACK_TARGET_RVA,
            &CAN_ATTACK_TARGET_ENTRY,
            hook_can_attack_target as *const (),
            &ORIG_CAN_ATTACK_TARGET,
        ),
        ("DefensiveTest", DEFENSIVE_TEST_RVA, &DEFENSIVE_TEST_ENTRY, hook_defensive_test as *const (), &ORIG_DEFENSIVE_TEST),
        ("ReticleState", RETICLE_STATE_RVA, &RETICLE_STATE_ENTRY, hook_reticle_state as *const (), &ORIG_RETICLE_STATE),
        (
            "CanFireAtEntity",
            CAN_FIRE_AT_ENTITY_RVA,
            &CAN_FIRE_AT_ENTITY_ENTRY,
            hook_can_fire_at_entity as *const (),
            &ORIG_CAN_FIRE_AT_ENTITY,
        ),
        (
            "GetWeaponUseCode",
            GET_WEAPON_USE_CODE_RVA,
            &GET_WEAPON_USE_CODE_ENTRY,
            hook_get_weapon_use_code as *const (),
            &ORIG_GET_WEAPON_USE_CODE,
        ),
        (
            "GunFsmBlockedEnter",
            GUN_FSM_BLOCKED_ENTER_RVA,
            &GUN_FSM_BLOCKED_ENTER_ENTRY,
            hook_gun_fsm_blocked_enter as *const (),
            &ORIG_GUN_FSM_BLOCKED_ENTER,
        ),
        (
            "IsTargetingBlocked",
            IS_TARGETING_BLOCKED_RVA,
            &IS_TARGETING_BLOCKED_ENTRY,
            hook_is_targeting_blocked as *const (),
            &ORIG_IS_TARGETING_BLOCKED,
        ),
        ("CanFireWeapon", CAN_FIRE_WEAPON_RVA, &CAN_FIRE_WEAPON_ENTRY, hook_can_fire_weapon as *const (), &ORIG_CAN_FIRE_WEAPON),
        (
            "CanFireAtVehicle",
            CAN_FIRE_AT_VEHICLE_RVA,
            &CAN_FIRE_AT_VEHICLE_ENTRY,
            hook_can_fire_at_vehicle as *const (),
            &ORIG_CAN_FIRE_AT_VEHICLE,
        ),
        ("HoldBack_f610", 0x0089_f610, &[0x53, 0x48, 0x83, 0xec, 0x20], hook_hold_back_0 as *const (), &ORIG_HOLD_BACK[0]),
        (
            "HoldBack_ea20",
            0x0089_ea20,
            &[0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20],
            hook_hold_back_1 as *const (),
            &ORIG_HOLD_BACK[1],
        ),
        (
            "HoldBack_fb720",
            0x040f_b720,
            &[0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20],
            hook_hold_back_2 as *const (),
            &ORIG_HOLD_BACK[2],
        ),
    ];
    place_all(base, &hooks)
}
