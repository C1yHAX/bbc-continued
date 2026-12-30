//! Lets the crosshair lock on to characters the game counts as friends.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::damage::IS_DEAD_OR_DYING_RVA;
use crate::game::{BASE, Call, Hook, Placed, log_once, place_all, rd, redirect_all, wr};
use crate::people::{
    ENTITY_ID_OFF, ENTITY_TYPE_OFF, ENTITY_TYPE_PED, ENTITY_TYPE_VEHICLE, is_essential_ped, is_in_player_group,
    is_local_player_id, is_protagonist_ped, local_player_ped,
};
use crate::zones::{Aligned16, GET_PED_FLAGS_COMP_RVA, GET_PLAYER_INFO_RVA, VOLUMELOCK_CHECK_BIT_RVA};
use crate::{FREE_COMBAT_ON, KILL_ESSENTIAL};

const TARGETING_UPDATE_LOCKS_RVA: usize = 0x0103_cd40;

const TARGETING_UPDATE_LOCKS_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x18, 0x02, 0x00, 0x00];
const LOCK_ON_SCORE_RVA: usize = 0x027f_e580;
const LOCK_ON_SCORE_POOL_RVA: usize = 0x0280_2490;
const LOCK_ON_SCORE_SEC_RVA: usize = 0x0280_16a0;

const LOCK_ON_SCORE_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xa8, 0x00, 0x00, 0x00];
const LOCK_ON_IS_THREAT_RVA: usize = 0x027f_ea40;
const LOCK_ON_IS_THREAT_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38];
const GRADER_IS_FRIENDLY_CALLSITE_RVA: usize = 0x016b_23b3;
const GRADER_IS_FRIENDLY_CALLSITE_OLD: [u8; 5] = [0xe8, 0x68, 0xdd, 0x92, 0x03];
const IS_FRIENDLY_REL_RVA: usize = 0x04fe_0120;
const GRADER_SAME_GROUP_RVA: usize = 0x00c6_0f00;
const FIND_WEAPON_SAFETY_BLOCKED_TARGET_RVA: usize = 0x0103_b570;
const FIND_WEAPON_SAFETY_BLOCKED_TARGET_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xce];
const LOCK_ON_FRIENDLY_FILTER_RVA: usize = 0x0281_3110;
const LOCK_ON_FRIENDLY_FILTER_ENTRY: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x38];
const GUN_TASK_FRIENDLY_GATE_RVA: usize = 0x036f_9a80;
const GUN_TASK_FRIENDLY_GATE_ENTRY: [u8; 9] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x38];
const CAN_FIRE_FRIENDLY_GATE_RVA: usize = 0x00d1_b470;
const CAN_FIRE_FRIENDLY_GATE_ENTRY: [u8; 10] = [0x56, 0x48, 0x83, 0xec, 0x40, 0xc5, 0xf8, 0x28, 0x41, 0x70];
const IS_TARGETING_BLOCKED_WRAPPER_RVA: usize = 0x00d1_b500;
const FIRE_AIM_ASSIST_IS_FRIENDLY_CALLSITE_RVA: usize = 0x0252_8432;
const FIRE_AIM_ASSIST_IS_FRIENDLY_CALLSITE_OLD: [u8; 5] = [0xe8, 0xe9, 0x7c, 0xab, 0x02];

static ORIG_TARGETING_UPDATE_LOCKS: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCK_ON_SCORE: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCK_ON_SCORE_POOL: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCK_ON_SCORE_SEC: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCK_ON_IS_THREAT: AtomicUsize = AtomicUsize::new(0);
static ORIG_FIND_WEAPON_SAFETY_BLOCKED_TARGET: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCK_ON_FRIENDLY_FILTER: AtomicUsize = AtomicUsize::new(0);
static ORIG_GUN_TASK_FRIENDLY_GATE: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_FIRE_FRIENDLY_GATE: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static IN_LOCK_GRADE: Cell<bool> = const { Cell::new(false) };
}

struct LockGradeGuard(bool);

impl LockGradeGuard {
    fn enter() -> Self {
        let prev = IN_LOCK_GRADE.with(|f| f.replace(true));
        Self(prev)
    }
}

impl Drop for LockGradeGuard {
    fn drop(&mut self) {
        IN_LOCK_GRADE.with(|f| f.set(self.0));
    }
}

pub unsafe fn local_player_targeting_10b0(base: usize) -> (usize, usize) {
    let player = unsafe { local_player_ped(base) };
    if player == 0 {
        return (0, 0);
    }
    let ped_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
    let get_pi: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PLAYER_INFO_RVA) };
    let pi = get_pi(ped_id);
    if pi == 0 {
        return (player, 0);
    }
    (player, unsafe { rd(pi + 0x10b0) })
}

pub unsafe fn targeting_aims_at_essential_ped(base: usize, player: usize, targeting: usize) -> bool {
    if targeting == 0 || KILL_ESSENTIAL.load(Ordering::Relaxed) {
        return false;
    }
    for off in [0xf70usize, 0xf80usize, 0x4e0usize] {
        let target: usize = unsafe { rd(targeting + off) };
        if target != 0
            && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
            && unsafe { is_essential_ped(base, player, target) }
        {
            return true;
        }
    }
    false
}

extern "C" fn hook_targeting_update_locks(this: usize, pos_a: usize, pos_b: usize) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize) =
            unsafe { std::mem::transmute(ORIG_TARGETING_UPDATE_LOCKS.load(Ordering::Acquire)) };
        return o(this, pos_a, pos_b);
    }
    let orig: extern "C" fn(usize, usize, usize) =
        unsafe { std::mem::transmute(ORIG_TARGETING_UPDATE_LOCKS.load(Ordering::Acquire)) };
    let base = BASE.load(Ordering::Acquire);
    let (player, player_tgt) = unsafe { local_player_targeting_10b0(base) };
    if this == 0 || player_tgt == 0 || this != player_tgt {
        orig(this, pos_a, pos_b);
        return;
    }
    unsafe { wr::<u8>(this + 0x15f0, 1) };
    orig(this, pos_a, pos_b);
    unsafe {
        let f0: u8 = rd(this + 0x15f0);
        let f1: u8 = rd(this + 0x15f1);
        let f2: u8 = rd(this + 0x15f2);
        let f3: u8 = rd(this + 0x15f3);
        let keep_essential = (f2 | f3) != 0 && targeting_aims_at_essential_ped(base, player, this);
        if (f0 | f1 | f2 | f3) != 0 {
            let key = (f0 as u32)
                | ((f1 as u32) << 8)
                | ((f2 as u32) << 16)
                | ((f3 as u32) << 24)
                | if keep_essential { 0x8000_0000 } else { 0 };
            log_once(
                58,
                key,
                format_args!(
                    "cleared player targeting zone/safety locks (+0x15f0..+0x15f3 = [{f0}, {f1}, {f2}, {f3}], keep_essential={keep_essential})"
                ),
            );
        }
        wr::<u8>(this + 0x15f0, 0);
        wr::<u8>(this + 0x15f1, 0);
        if !keep_essential {
            wr::<u8>(this + 0x15f2, 0);
            wr::<u8>(this + 0x15f3, 0);
        }
    }
}

fn lock_on_score_impl(orig_slot: &AtomicUsize, copy_idx: u8, targeting: usize, target: usize, rec: usize) -> f32 {
    let orig: extern "C" fn(usize, usize, usize) -> f32 = unsafe { std::mem::transmute(orig_slot.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return orig(targeting, target, rec);
    }
    if target != 0 && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let base = BASE.load(Ordering::Acquire);
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let get_pf: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PED_FLAGS_COMP_RVA) };
        let pf = get_pf(target_id);
        if pf != 0 {
            let b79: u8 = unsafe { rd(pf + 0x79) };
            let b105: u8 = unsafe { rd(pf + 0x105) };
            if ((b79 | b105) & 0x10) != 0 {
                let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
                let player = if targeting != 0 { unsafe { rd::<usize>(targeting + 0x108) } } else { 0 };
                if is_dead(target_id) == 0 && !unsafe { is_essential_ped(base, player, target) } {
                    unsafe {
                        wr::<u8>(pf + 0x79, b79 & !0x10);
                        wr::<u8>(pf + 0x105, b105 & !0x10);
                    }
                    log_once(
                        68,
                        target_id & 0x1ffff,
                        format_args!(
                            "cleared untargetable CPedFlags bit 0x34c on NPC (copy={copy_idx}, entity_id={target_id:#x})"
                        ),
                    );
                }
            }
        }
    }
    orig(targeting, target, rec)
}

extern "C" fn hook_lock_on_score(targeting: usize, target: usize, rec: usize) -> f32 {
    lock_on_score_impl(&ORIG_LOCK_ON_SCORE, 1, targeting, target, rec)
}

extern "C" fn hook_lock_on_score_pool(targeting: usize, target: usize, rec: usize) -> f32 {
    lock_on_score_impl(&ORIG_LOCK_ON_SCORE_POOL, 2, targeting, target, rec)
}

extern "C" fn hook_lock_on_score_sec(targeting: usize, target: usize, rec: usize) -> f32 {
    lock_on_score_impl(&ORIG_LOCK_ON_SCORE_SEC, 3, targeting, target, rec)
}

extern "C" fn hook_lock_on_is_threat(consider: u8, target: usize, player: usize) -> u8 {
    let orig: extern "C" fn(u8, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_LOCK_ON_IS_THREAT.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return orig(consider, target, player);
    }
    let _guard = LockGradeGuard::enter();
    orig(consider, target, player)
}

extern "C" fn hook_grader_is_friendly_site(target: usize, viewer: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    let base = BASE.load(Ordering::Acquire);
    let real_fn: extern "C" fn(usize, usize, u8, u8, u8, u8) -> u8 = unsafe { std::mem::transmute(base + IS_FRIENDLY_REL_RVA) };
    let res = real_fn(target, viewer, a3, a4, a5, a6);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return res;
    }
    if res != 0
        && IN_LOCK_GRADE.with(Cell::get)
        && viewer != 0
        && target != 0
        && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
    {
        let viewer_id: u32 = unsafe { rd(viewer + ENTITY_ID_OFF) };
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if unsafe { is_local_player_id(base, viewer_id) }
            && is_dead(target_id) == 0
            && !unsafe { is_essential_ped(base, viewer, target) }
        {
            let same_grp_fn: extern "C" fn(u32, u32) -> u8 = unsafe { std::mem::transmute(base + GRADER_SAME_GROUP_RVA) };
            let same_grp = same_grp_fn(viewer_id, target_id);
            log_once(
                74,
                target_id & 0x1ffff,
                format_args!(
                    "overrode threat-grader IsFriendly(1 -> 0) during lock-on (entity_id={target_id:#x}, same_group_0c60f00={same_grp})"
                ),
            );
            return 0;
        }
    }
    res
}

extern "C" fn hook_find_weapon_safety_blocked_target(targeting: usize) -> usize {
    let orig: extern "C" fn(usize) -> usize =
        unsafe { std::mem::transmute(ORIG_FIND_WEAPON_SAFETY_BLOCKED_TARGET.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return orig(targeting);
    }
    let target = orig(targeting);
    if target == 0 || targeting == 0 {
        return target;
    }
    let base = BASE.load(Ordering::Acquire);
    let player: usize = unsafe { rd(targeting + 8) };
    if player == 0 || !unsafe { is_local_player_id(base, rd::<u32>(player + ENTITY_ID_OFF)) } {
        return target;
    }
    let target_type = unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) };
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    if target_type != ENTITY_TYPE_PED {
        if KILL_ESSENTIAL.load(Ordering::Relaxed) || target_type != ENTITY_TYPE_VEHICLE {
            log_once(
                75,
                (target_type as u32) << 24 | (target_id & 0x1ffff),
                format_args!(
                    "bypassed weapon safety lock 0x14103b570 on non-ped entity (type={target_type}, entity_id={target_id:#x})"
                ),
            );
            return 0;
        }
        return target;
    }
    if !unsafe { is_essential_ped(base, player, target) } {
        let protag = unsafe { is_protagonist_ped(base, target) };
        let in_grp = unsafe { is_in_player_group(base, player, target) };
        log_once(
            75,
            target_id & 0x1ffff,
            format_args!(
                "bypassed weapon safety lock 0x14103b570 on NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
            ),
        );
        return 0;
    }
    target
}

extern "C" fn hook_lock_on_friendly_filter(target: usize) -> u8 {
    let orig: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_LOCK_ON_FRIENDLY_FILTER.load(Ordering::Acquire)) };
    let res = orig(target);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res != 0 || target == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } != ENTITY_TYPE_PED {
        return res;
    }
    let player = unsafe { local_player_ped(base) };
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
    if target != player && is_dead(target_id) == 0 && !unsafe { is_essential_ped(base, player, target) } {
        let protag = unsafe { is_protagonist_ped(base, target) };
        let in_grp = unsafe { is_in_player_group(base, player, target) };
        log_once(
            76,
            target_id & 0x1ffff,
            format_args!(
                "unblocked lock-on friendly/group filter 0x142813110 for NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
            ),
        );
        return 1;
    }
    res
}

extern "C" fn hook_gun_task_friendly_gate(task: usize, ped: usize) -> u8 {
    let orig: extern "C" fn(usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_GUN_TASK_FRIENDLY_GATE.load(Ordering::Acquire)) };
    let res = orig(task, ped);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, rd::<u32>(ped + ENTITY_ID_OFF)) } {
        return res;
    }
    let (_, targeting) = unsafe { local_player_targeting_10b0(base) };
    if targeting == 0 || unsafe { rd::<u8>(targeting + 0x15f0) } != 0 {
        return res;
    }
    let t_f80: usize = unsafe { rd(targeting + 0xf80) };
    let target = if t_f80 != 0 { t_f80 } else { unsafe { rd(targeting + 0x4e0) } };
    if target != 0 && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(target_id) == 0 && !unsafe { is_essential_ped(base, ped, target) } {
            let protag = unsafe { is_protagonist_ped(base, target) };
            let in_grp = unsafe { is_in_player_group(base, ped, target) };
            log_once(
                77,
                target_id & 0x1ffff,
                format_args!(
                    "bypassed gun-task IsFriendly gate 0x1436f9a80 for NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
                ),
            );
            return 0;
        }
    }
    res
}

extern "C" fn hook_can_fire_friendly_gate(ped: usize) -> u8 {
    let orig: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_CAN_FIRE_FRIENDLY_GATE.load(Ordering::Acquire)) };
    let res = orig(ped);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res != 0 || ped == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let ped_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, ped_id) } {
        return res;
    }
    let (_, targeting) = unsafe { local_player_targeting_10b0(base) };
    if targeting == 0 {
        return res;
    }
    let target: usize = unsafe { rd(targeting + 0x4e0) };
    if target != 0 && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(target_id) == 0 && !unsafe { is_essential_ped(base, ped, target) } {
            let pos = Aligned16(unsafe { rd::<[u8; 16]>(ped + 0x70) });
            let check_vl: extern "C" fn(*const [u8; 16], u32, u32) -> u8 =
                unsafe { std::mem::transmute(base + VOLUMELOCK_CHECK_BIT_RVA) };
            let is_tgt_blocked: extern "C" fn(usize) -> u8 =
                unsafe { std::mem::transmute(base + IS_TARGETING_BLOCKED_WRAPPER_RVA) };
            if check_vl(&pos.0, ped_id, 5) == 0 && is_tgt_blocked(ped) == 0 {
                let protag = unsafe { is_protagonist_ped(base, target) };
                let in_grp = unsafe { is_in_player_group(base, ped, target) };
                log_once(
                    78,
                    target_id & 0x1ffff,
                    format_args!(
                        "bypassed CanFireFriendlyGate 0x140d1b470 for NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
                    ),
                );
                return 1;
            }
        }
    }
    res
}

extern "C" fn hook_fire_aim_assist_is_friendly_site(player: usize, target: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    let base = BASE.load(Ordering::Acquire);
    let real_fn: extern "C" fn(usize, usize, u8, u8, u8, u8) -> u8 = unsafe { std::mem::transmute(base + IS_FRIENDLY_REL_RVA) };
    let res = real_fn(player, target, a3, a4, a5, a6);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || player == 0 || target == 0 {
        return res;
    }
    if unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if unsafe { is_local_player_id(base, player_id) }
            && is_dead(target_id) == 0
            && !unsafe { is_essential_ped(base, player, target) }
        {
            let protag = unsafe { is_protagonist_ped(base, target) };
            let in_grp = unsafe { is_in_player_group(base, player, target) };
            log_once(
                79,
                target_id & 0x1ffff,
                format_args!(
                    "overrode FireBullet aim-assist IsFriendly(1 -> 0) for NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
                ),
            );
            return 0;
        }
    }
    res
}

fn player_aim_is_friendly_impl(site_idx: usize, player: usize, target: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    let base = BASE.load(Ordering::Acquire);
    let real_fn: extern "C" fn(usize, usize, u8, u8, u8, u8) -> u8 = unsafe { std::mem::transmute(base + IS_FRIENDLY_REL_RVA) };
    let res = real_fn(player, target, a3, a4, a5, a6);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res == 0 || player == 0 || target == 0 || target == player {
        return res;
    }
    if unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
        if unsafe { is_local_player_id(base, player_id) } && !unsafe { is_essential_ped(base, player, target) } {
            let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
            let protag = unsafe { is_protagonist_ped(base, target) };
            let in_grp = unsafe { is_in_player_group(base, player, target) };
            log_once(
                94,
                ((site_idx as u32) << 20) | (target_id & 0x1ffff),
                format_args!(
                    "overrode friendly check {site_idx} IsFriendly(1 -> 0) for NPC (entity_id={target_id:#x}, protag={protag}, in_grp={in_grp})"
                ),
            );
            return 0;
        }
    }
    res
}

extern "C" fn hook_aim_friendly_site_0(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(0, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_1(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(1, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_2(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(2, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_3(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(3, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_4(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(4, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_5(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(5, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_6(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(6, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_7(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(7, p, t, a3, a4, a5, a6)
}

extern "C" fn hook_aim_friendly_site_8(p: usize, t: usize, a3: u8, a4: u8, a5: u8, a6: u8) -> u8 {
    player_aim_is_friendly_impl(8, p, t, a3, a4, a5, a6)
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 9] = [
        (
            "TargetingUpdateLocks",
            TARGETING_UPDATE_LOCKS_RVA,
            &TARGETING_UPDATE_LOCKS_ENTRY,
            hook_targeting_update_locks as *const (),
            &ORIG_TARGETING_UPDATE_LOCKS,
        ),
        ("LockOnScore", LOCK_ON_SCORE_RVA, &LOCK_ON_SCORE_ENTRY, hook_lock_on_score as *const (), &ORIG_LOCK_ON_SCORE),
        (
            "LockOnScore_Pool",
            LOCK_ON_SCORE_POOL_RVA,
            &LOCK_ON_SCORE_ENTRY,
            hook_lock_on_score_pool as *const (),
            &ORIG_LOCK_ON_SCORE_POOL,
        ),
        (
            "LockOnScore_Sec",
            LOCK_ON_SCORE_SEC_RVA,
            &LOCK_ON_SCORE_ENTRY,
            hook_lock_on_score_sec as *const (),
            &ORIG_LOCK_ON_SCORE_SEC,
        ),
        (
            "LockOnIsThreat",
            LOCK_ON_IS_THREAT_RVA,
            &LOCK_ON_IS_THREAT_ENTRY,
            hook_lock_on_is_threat as *const (),
            &ORIG_LOCK_ON_IS_THREAT,
        ),
        (
            "FindWeaponSafetyBlockedTarget",
            FIND_WEAPON_SAFETY_BLOCKED_TARGET_RVA,
            &FIND_WEAPON_SAFETY_BLOCKED_TARGET_ENTRY,
            hook_find_weapon_safety_blocked_target as *const (),
            &ORIG_FIND_WEAPON_SAFETY_BLOCKED_TARGET,
        ),
        (
            "LockOnFriendlyFilter",
            LOCK_ON_FRIENDLY_FILTER_RVA,
            &LOCK_ON_FRIENDLY_FILTER_ENTRY,
            hook_lock_on_friendly_filter as *const (),
            &ORIG_LOCK_ON_FRIENDLY_FILTER,
        ),
        (
            "GunTaskFriendlyGate",
            GUN_TASK_FRIENDLY_GATE_RVA,
            &GUN_TASK_FRIENDLY_GATE_ENTRY,
            hook_gun_task_friendly_gate as *const (),
            &ORIG_GUN_TASK_FRIENDLY_GATE,
        ),
        (
            "CanFireFriendlyGate",
            CAN_FIRE_FRIENDLY_GATE_RVA,
            &CAN_FIRE_FRIENDLY_GATE_ENTRY,
            hook_can_fire_friendly_gate as *const (),
            &ORIG_CAN_FIRE_FRIENDLY_GATE,
        ),
    ];
    let calls: [Call; 11] = [
        (
            "GraderIsFriendly",
            GRADER_IS_FRIENDLY_CALLSITE_RVA,
            GRADER_IS_FRIENDLY_CALLSITE_OLD,
            hook_grader_is_friendly_site as *const (),
        ),
        (
            "FireAimAssistIsFriendly",
            FIRE_AIM_ASSIST_IS_FRIENDLY_CALLSITE_RVA,
            FIRE_AIM_ASSIST_IS_FRIENDLY_CALLSITE_OLD,
            hook_fire_aim_assist_is_friendly_site as *const (),
        ),
        ("AimFriendlyCheck_04e952a", 0x004e_952a, [0xe8, 0xf1, 0x6b, 0xaf, 0x04], hook_aim_friendly_site_0 as *const ()),
        ("AimTaskFriendly_1240ff1", 0x0124_0ff1, [0xe8, 0x2a, 0xf1, 0xd9, 0x03], hook_aim_friendly_site_1 as *const ()),
        ("AimTargetPick_351f331", 0x0351_f331, [0xe8, 0xea, 0x0d, 0xac, 0x01], hook_aim_friendly_site_2 as *const ()),
        ("ReticleAimFriendly_0dd5e68", 0x00dd_5e68, [0xe8, 0xb3, 0xa2, 0x20, 0x04], hook_aim_friendly_site_3 as *const ()),
        ("AnimCondFriendly_43ffd80", 0x043f_fd80, [0xe8, 0x9b, 0x03, 0xbe, 0x00], hook_aim_friendly_site_4 as *const ()),
        ("GunActionFriendly_36edcf4", 0x036e_dcf4, [0xe8, 0x27, 0x24, 0x8f, 0x01], hook_aim_friendly_site_5 as *const ()),
        ("TgtLocksFriendly1_103d139", 0x0103_d139, [0xe8, 0xe2, 0x2f, 0xfa, 0x03], hook_aim_friendly_site_6 as *const ()),
        ("TgtLocksFriendly2_103d32f", 0x0103_d32f, [0xe8, 0xec, 0x2d, 0xfa, 0x03], hook_aim_friendly_site_7 as *const ()),
        ("LockOnVehFriendly_28054e0", 0x0280_54e0, [0xe8, 0x3b, 0xac, 0x7d, 0x02], hook_aim_friendly_site_8 as *const ()),
    ];
    place_all(base, &hooks) + redirect_all(base, &calls)
}
