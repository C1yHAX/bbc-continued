//! Lifts the protection of characters and vehicles against damage.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, wr};
use crate::people::{
    ENTITY_ID_OFF, ENTITY_TYPE_OFF, ENTITY_TYPE_PED, is_essential_ped, is_in_player_group, is_local_player_id,
    is_protagonist_ped, local_player_ped,
};
use crate::zones::GET_PED_FLAGS_COMP_RVA;
use crate::{FREE_COMBAT_ON, KILL_ALLIES, KILL_ESSENTIAL};

const IS_ENTITY_IMMUNE_RVA: usize = 0x0462_6d50;
const IS_ENTITY_IMMUNE_ENTRY: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x40];
const SET_ENTITY_INVINCIBLE_RVA: usize = 0x02b8_3ac0;
const SET_ENTITY_INVINCIBLE_ENTRY: [u8; 6] = [0x56, 0x53, 0x48, 0x83, 0xec, 0x48];
const SET_RESERVE_LOCKED_RVA: usize = 0x04be_0ed0;
const SET_RESERVE_LOCKED_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x50];
const CAN_BE_DAMAGED_RVA: usize = 0x0195_ac80;
const CAN_BE_DAMAGED_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x38, 0x48, 0x89, 0xce];
const SHOULD_IGNORE_BULLET_HIT_RVA: usize = 0x01f8_6400;

const SHOULD_IGNORE_BULLET_HIT_ENTRY: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38];
const HEALTH_DATA_SET_INVINCIBLE_RVA: usize = 0x0151_a710;
const HEALTH_DATA_SET_INVINCIBLE_ENTRY: [u8; 6] = [0x38, 0x91, 0x89, 0x00, 0x00, 0x00];
const HEALTH_SET_COMPANION_INVINCIBLE_RVA: usize = 0x04bb_c750;
const HEALTH_SET_COMPANION_INVINCIBLE_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20];
const SET_COMPANION_INVINCIBLE_RVA: usize = 0x04bd_fc80;
const SET_COMPANION_INVINCIBLE_ENTRY: [u8; 9] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, 0x89, 0xd3];
const COMPANION_STATE_LOOKUP_RVA: usize = 0x04fc_d1c0;
const COMPANION_SLOT_LOOKUP_RVA: usize = 0x0516_8730;
const COMPANION_ENTRY_TO_PED_RVA: usize = 0x04fd_ec90;
const SET_COMPANION_PROOFS_ENTRY: [u8; 8] = [0x56, 0x53, 0x48, 0x83, 0xec, 0x28, 0x89, 0xd3];
const CAN_BULLET_COLLIDE_RVA: usize = 0x01ba_2310;
const CAN_BULLET_COLLIDE_ENTRY: [u8; 8] = [0x56, 0x48, 0x83, 0xec, 0x20, 0x40, 0xb6, 0x01];
const BULLET_HIT_PREDICATE1_RVA: usize = 0x0256_68c0;

const BULLET_HIT_PREDICATE1_ENTRY: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x68];
const CAN_BULLET_DAMAGE_ENTITY_RVA: usize = 0x0589_3c80;
const CAN_BULLET_DAMAGE_ENTITY_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28];
const CAN_ENTITY_TAKE_DAMAGE_RVA: usize = 0x0054_0b00;
const CAN_ENTITY_TAKE_DAMAGE_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38];
const WEAPON_DAMAGE_EVENT_APPLY_RVA: usize = 0x0140_46b0;

const WEAPON_DAMAGE_EVENT_APPLY_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x68, 0x05, 0x00, 0x00];
const APPLY_HEALTH_CONFIG_RVA: usize = 0x0151_a630;
const APPLY_HEALTH_CONFIG_ENTRY: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x30, 0x48, 0x89, 0xcf];
const SET_ENTITY_PROOF_BIT_RVA: usize = 0x003d_d960;
const SET_ENTITY_PROOF_BIT_ENTRY: [u8; 14] = [0x44, 0x8b, 0x51, 0x10, 0x41, 0x0f, 0xb6, 0xc0, 0x41, 0xb9, 0x01, 0x00, 0x00, 0x00];
const RESOLVE_ENTITY_HANDLE_RVA: usize = 0x0041_e240;
const ENTITY_HAS_FLAG_BIT_RVA: usize = 0x04fa_4c80;
const GET_SHOOTER_BALLISTICS_COMP_RVA: usize = 0x0171_f960;
const IN_ENTITY_PTR_ARRAY_RVA: usize = 0x01ba_22d0;
const CLEARABLE_PROOF_BITS: u32 = 0x0f3f;
pub const IS_DEAD_OR_DYING_RVA: usize = 0x04e2_3920;
const GET_HEALTH_COMP_RVA: usize = 0x0504_9640;
const HEALTH_DATA_UNLOCK_RESERVES_RVA: usize = 0x0597_ffa0;
const GET_DAMAGE_PROOFS_COMP_RVA: usize = 0x003d_db40;
const SET_COMPANION_PROOFS_RVA: usize = 0x0576_38a0;
const SET_PED_CONFIG_FLAG_RVA: usize = 0x0126_7370;

static ORIG_IS_IMMUNE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_INVINCIBLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_RESERVE_LOCK: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_BE_DAMAGED: AtomicUsize = AtomicUsize::new(0);
static ORIG_SHOULD_IGNORE_BULLET_HIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_HEALTH_DATA_SET_INVINCIBLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_HEALTH_SET_COMPANION_INVINCIBLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_COMPANION_INVINCIBLE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_COMPANION_PROOFS: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_BULLET_COLLIDE: AtomicUsize = AtomicUsize::new(0);
static ORIG_BULLET_HIT_PREDICATE1: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_BULLET_DAMAGE_ENTITY: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_ENTITY_TAKE_DAMAGE: AtomicUsize = AtomicUsize::new(0);
static ORIG_WEAPON_DAMAGE_EVENT_APPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_APPLY_HEALTH_CONFIG: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_ENTITY_PROOF_BIT: AtomicUsize = AtomicUsize::new(0);
static UNLOCKED_RESERVE_IDS: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

unsafe fn clear_ped_proofs_and_bullet_flags(base: usize, entity_id: u32) -> (u32, u32, u32) {
    if unsafe { is_local_player_id(base, entity_id) } {
        return (0, 0, 0);
    }
    let get_proofs: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_DAMAGE_PROOFS_COMP_RVA) };
    let dmg_comp = get_proofs(entity_id);
    let mut old_f10 = 0u32;
    let mut old_f14 = 0u32;
    let mut old_f18 = 0u32;
    if dmg_comp != 0 {
        unsafe {
            old_f10 = rd::<u32>(dmg_comp + 0x10);
            old_f14 = rd::<u32>(dmg_comp + 0x14);
            old_f18 = rd::<u32>(dmg_comp + 0x18);
            if (old_f10 & CLEARABLE_PROOF_BITS) != 0 {
                wr::<u32>(dmg_comp + 0x10, old_f10 & !CLEARABLE_PROOF_BITS);
            }
            if (old_f14 & CLEARABLE_PROOF_BITS) != 0 {
                wr::<u32>(dmg_comp + 0x14, old_f14 & !CLEARABLE_PROOF_BITS);
            }
            if old_f18 == 1 || old_f18 == 2 {
                wr::<u32>(dmg_comp + 0x18, 0);
            }
            if ((old_f10 | old_f14) & CLEARABLE_PROOF_BITS) != 0 || old_f18 == 1 || old_f18 == 2 {
                log_once(
                    81,
                    entity_id & 0x1ffff,
                    format_args!(
                        "cleared comp_0x4f proofs on NPC (entity_id={entity_id:#x}, f10={old_f10:#x}, f14={old_f14:#x}, f18={old_f18})"
                    ),
                );
            }
        }
    }
    let get_pf: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PED_FLAGS_COMP_RVA) };
    let pf = get_pf(entity_id);
    if pf != 0 {
        unsafe {
            let b4a: u8 = rd(pf + 0x4a);
            let bd6: u8 = rd(pf + 0xd6);
            let b6a: u8 = rd(pf + 0x6a);
            let bf6: u8 = rd(pf + 0xf6);
            if ((b4a | bd6) & 2) != 0 || ((b6a | bf6) & 4) != 0 {
                if (b4a & 2) != 0 {
                    wr::<u8>(pf + 0x4a, b4a & !2);
                }
                if (bd6 & 2) != 0 {
                    wr::<u8>(pf + 0xd6, bd6 & !2);
                }
                if (b6a & 4) != 0 {
                    wr::<u8>(pf + 0x6a, b6a & !4);
                }
                if (bf6 & 4) != 0 {
                    wr::<u8>(pf + 0xf6, bf6 & !4);
                }
                log_once(
                    82,
                    entity_id & 0x1ffff,
                    format_args!(
                        "cleared bullet-ignore CPedFlags on NPC (entity_id={entity_id:#x}, b4a={b4a:#x}, bd6={bd6:#x}, b6a={b6a:#x}, bf6={bf6:#x})"
                    ),
                );
            }
        }
    }
    (old_f10, old_f14, old_f18)
}

pub unsafe fn clear_npc_invincibility(base: usize, entity: usize) -> (u32, u32, u32) {
    let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
    if unsafe { is_local_player_id(base, entity_id) } {
        return (0, 0, 0);
    }
    let old_proofs @ (old_f10, _, _) = unsafe { clear_ped_proofs_and_bullet_flags(base, entity_id) };
    let get_health: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_HEALTH_COMP_RVA) };
    let hc = get_health(entity_id);
    if hc == 0 {
        return old_proofs;
    }
    unsafe {
        let f17: u8 = rd(hc + 0x17);
        if (f17 & 2) != 0 {
            wr(hc + 0x17, f17 & !2);
        }
        let hdata: usize = rd(hc + 0x20);
        if hdata != 0 {
            let was_invinc = rd::<u8>(hdata + 0x89) != 0 || rd::<u8>(hdata + 0x88) != 0;
            if was_invinc {
                wr::<u8>(hdata + 0x89, 0);
                log_once(10, entity_id & 0x1ffff, format_args!("cleared invincibility on NPC (entity_id={entity_id:#x})"));
            }
            let strip_companion_locks = KILL_ESSENTIAL.load(Ordering::Relaxed) || KILL_ALLIES.load(Ordering::Relaxed);
            let first_unlock = if strip_companion_locks {
                let mut g = UNLOCKED_RESERVE_IDS.lock().unwrap_or_else(|e| e.into_inner());
                let set = g.get_or_insert_with(HashSet::new);
                if set.len() >= 4096 {
                    set.clear();
                }
                set.insert(entity_id)
            } else {
                false
            };
            let has_owner = rd::<usize>(hdata + 0xd20) != 0;
            let mut had_death_lock = false;
            if has_owner {
                let has_companion_proofs = (old_f10 & 0x702) != 0;
                if strip_companion_locks {
                    let hc14: u32 = rd(hc + 0x14);
                    let can_die: u8 = rd(hdata + 0x124);
                    let h_b0: i32 = rd(hdata + 0xb0);
                    let h_b4: i32 = rd(hdata + 0xb4);
                    had_death_lock = (hc14 & 0x0200_0000) != 0 || can_die == 0 || h_b4 < 6;
                    if had_death_lock || has_companion_proofs || first_unlock {
                        let orig_addr = ORIG_HEALTH_SET_COMPANION_INVINCIBLE.load(Ordering::Acquire);
                        let set_comp_inv: extern "C" fn(usize, usize, u8) = std::mem::transmute(if orig_addr != 0 {
                            orig_addr
                        } else {
                            base + HEALTH_SET_COMPANION_INVINCIBLE_RVA
                        });
                        set_comp_inv(hdata, hc, 0);
                        let forced_can_die = if rd::<u8>(hdata + 0x124) == 0 && !is_local_player_id(base, entity_id) {
                            wr::<u8>(hdata + 0x124, 1);
                            true
                        } else {
                            false
                        };
                        let set_ped_flag: extern "C" fn(usize, u32, u8) = std::mem::transmute(base + SET_PED_CONFIG_FLAG_RVA);
                        set_ped_flag(entity, 0x1cf, 0);
                        if had_death_lock || has_companion_proofs || forced_can_die {
                            log_once(
                                72,
                                entity_id & 0x1ffff,
                                format_args!(
                                    "cleared companion anti-death locks on NPC (entity_id={entity_id:#x}, hc14_bit25={}, can_die={can_die}, forced_can_die={forced_can_die}, h_b0={h_b0}, h_b4={h_b4}, dmg_flags={old_f10:#x})",
                                    (hc14 & 0x0200_0000) != 0,
                                ),
                            );
                        }
                    }
                } else if has_companion_proofs {
                    log_once(
                        72,
                        entity_id & 0x1ffff,
                        format_args!("cleared companion damage proofs on NPC (entity_id={entity_id:#x}, dmg_flags={old_f10:#x})"),
                    );
                }
            }
            if (was_invinc || had_death_lock || first_unlock) && has_owner {
                let unlock_reserves: extern "C" fn(usize) = std::mem::transmute(base + HEALTH_DATA_UNLOCK_RESERVES_RVA);
                unlock_reserves(hdata);
            }
        }
    }
    old_proofs
}

extern "C" fn hook_is_entity_immune(entity: usize, dmg_event: usize) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize) -> u8 = unsafe { std::mem::transmute(ORIG_IS_IMMUNE.load(Ordering::Acquire)) };
        return o(entity, dmg_event);
    }
    let base = BASE.load(Ordering::Acquire);
    if entity != 0 && unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(entity_id) == 0 && !unsafe { is_essential_ped(base, 0, entity) } {
            if KILL_ESSENTIAL.load(Ordering::Relaxed) {
                let protag = unsafe { is_protagonist_ped(base, entity) };
                let player = unsafe { local_player_ped(base) };
                let in_grp = unsafe { is_in_player_group(base, player, entity) };
                if protag || in_grp {
                    log_once(
                        66,
                        entity_id & 0x1ffff,
                        format_args!(
                            "IsEntityImmune reached for essential NPC (entity_id={entity_id:#x}, protag={protag}, in_grp={in_grp})"
                        ),
                    );
                }
            }
            unsafe { clear_npc_invincibility(base, entity) };
            return 0;
        }
    }
    let orig: extern "C" fn(usize, usize) -> u8 = unsafe { std::mem::transmute(ORIG_IS_IMMUNE.load(Ordering::Acquire)) };
    orig(entity, dmg_event)
}

extern "C" fn hook_set_entity_invincible(entity: usize, invincible: u8) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u8) = unsafe { std::mem::transmute(ORIG_SET_INVINCIBLE.load(Ordering::Acquire)) };
        return o(entity, invincible);
    }
    if invincible != 0 && entity != 0 {
        let base = BASE.load(Ordering::Acquire);
        if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED && !unsafe { is_essential_ped(base, 0, entity) } {
            log_once(
                18,
                unsafe { rd::<u32>(entity + ENTITY_ID_OFF) } & 0x1ffff,
                format_args!("blocked SetEntityInvincible(true) on non-essential NPC"),
            );
            return;
        }
    }
    let orig: extern "C" fn(usize, u8) = unsafe { std::mem::transmute(ORIG_SET_INVINCIBLE.load(Ordering::Acquire)) };
    orig(entity, invincible);
}

extern "C" fn hook_set_reserve_locked(entity: usize, reserve_id: u32, locked: u8) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u32, u8) = unsafe { std::mem::transmute(ORIG_SET_RESERVE_LOCK.load(Ordering::Acquire)) };
        return o(entity, reserve_id, locked);
    }
    if locked != 0 && entity != 0 {
        let base = BASE.load(Ordering::Acquire);
        if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED && !unsafe { is_essential_ped(base, 0, entity) } {
            log_once(19, reserve_id, format_args!("blocked health-reserve lock (reserve={reserve_id:#x}) on non-essential NPC"));
            return;
        }
    }
    let orig: extern "C" fn(usize, u32, u8) = unsafe { std::mem::transmute(ORIG_SET_RESERVE_LOCK.load(Ordering::Acquire)) };
    orig(entity, reserve_id, locked);
}

extern "C" fn hook_can_be_damaged(entity: usize) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_CAN_BE_DAMAGED.load(Ordering::Acquire)) };
        return o(entity);
    }
    let orig: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_CAN_BE_DAMAGED.load(Ordering::Acquire)) };
    let res = orig(entity);
    if res != 0 || entity == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(entity_id) == 0 && !unsafe { is_essential_ped(base, 0, entity) } {
            unsafe { clear_npc_invincibility(base, entity) };
            log_once(
                20,
                entity_id & 0x1ffff,
                format_args!("overrode CanBeDamaged=false for alive NPC (entity_id={entity_id:#x})"),
            );
            return 1;
        }
    }
    res
}

extern "C" fn hook_should_ignore_bullet_hit(target: usize, attacker: usize, hit_type: u32, out_skip: *mut u8) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, u32, *mut u8) -> u8 =
            unsafe { std::mem::transmute(ORIG_SHOULD_IGNORE_BULLET_HIT.load(Ordering::Acquire)) };
        return o(target, attacker, hit_type, out_skip);
    }
    let orig: extern "C" fn(usize, usize, u32, *mut u8) -> u8 =
        unsafe { std::mem::transmute(ORIG_SHOULD_IGNORE_BULLET_HIT.load(Ordering::Acquire)) };
    let res = orig(target, attacker, hit_type, out_skip);
    if target == 0 || attacker == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let attacker_id: u32 = unsafe { rd(attacker + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, attacker_id) } {
        return res;
    }
    if unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } != ENTITY_TYPE_PED {
        return res;
    }
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    let out_val = if out_skip.is_null() { 0 } else { unsafe { *out_skip } };
    let essential = unsafe { is_essential_ped(base, attacker, target) };
    let protag = unsafe { is_protagonist_ped(base, target) };
    let in_grp = unsafe { is_in_player_group(base, attacker, target) };
    let key = (target_id & 0x1ffff) | ((res as u32) << 20) | ((out_val as u32) << 22);
    if (res != 0 || out_val != 0) && !essential {
        if !out_skip.is_null() {
            unsafe { *out_skip = 0 };
        }
        log_once(
            64,
            key,
            format_args!(
                "unignored bullet hit 0x141f86400 for player (entity_id={target_id:#x}, orig_res={res}, orig_out={out_val}, hit_type={hit_type:#x}, protag={protag}, in_grp={in_grp})"
            ),
        );
        return 0;
    }
    log_once(
        64,
        key,
        format_args!(
            "bullet hit 0x141f86400 reached ped (entity_id={target_id:#x}, res={res}, out={out_val}, hit_type={hit_type:#x}, protag={protag}, in_grp={in_grp}, essential={essential})"
        ),
    );
    res
}

extern "C" fn hook_health_data_set_invincible(hdata: usize, invincible: u8) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u8) = unsafe { std::mem::transmute(ORIG_HEALTH_DATA_SET_INVINCIBLE.load(Ordering::Acquire)) };
        return o(hdata, invincible);
    }
    let orig: extern "C" fn(usize, u8) = unsafe { std::mem::transmute(ORIG_HEALTH_DATA_SET_INVINCIBLE.load(Ordering::Acquire)) };
    if invincible != 0 && hdata != 0 {
        let base = BASE.load(Ordering::Acquire);
        let owner: usize = unsafe { rd(hdata + 0xd20) };
        if owner != 0
            && unsafe { rd::<u8>(owner + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
            && !unsafe { is_essential_ped(base, 0, owner) }
        {
            let entity_id: u32 = unsafe { rd(owner + ENTITY_ID_OFF) };
            log_once(
                67,
                entity_id & 0x1ffff,
                format_args!("blocked CHealthData::SetInvincible(true) on NPC (entity_id={entity_id:#x})"),
            );
            orig(hdata, 0);
            if unsafe { rd::<u8>(hdata + 0x88) } != 0 {
                let unlock_reserves: extern "C" fn(usize) =
                    unsafe { std::mem::transmute(base + HEALTH_DATA_UNLOCK_RESERVES_RVA) };
                unlock_reserves(hdata);
            }
            return;
        }
    }
    orig(hdata, invincible);
}

extern "C" fn hook_health_set_companion_invincible(hdata: usize, hc: usize, invincible: u8) {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, u8) =
            unsafe { std::mem::transmute(ORIG_HEALTH_SET_COMPANION_INVINCIBLE.load(Ordering::Acquire)) };
        return o(hdata, hc, invincible);
    }
    let orig: extern "C" fn(usize, usize, u8) =
        unsafe { std::mem::transmute(ORIG_HEALTH_SET_COMPANION_INVINCIBLE.load(Ordering::Acquire)) };
    if invincible != 0 && hdata != 0 && hc != 0 {
        let base = BASE.load(Ordering::Acquire);
        let owner: usize = unsafe { rd(hdata + 0xd20) };
        if owner != 0
            && unsafe { rd::<u8>(owner + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
            && !unsafe { is_essential_ped(base, 0, owner) }
        {
            let entity_id: u32 = unsafe { rd(owner + ENTITY_ID_OFF) };
            log_once(
                69,
                entity_id & 0x1ffff,
                format_args!("redirected companion anti-death lock 0x144bbc750(true -> false) on NPC (entity_id={entity_id:#x})"),
            );
            orig(hdata, hc, 0);
            if unsafe { rd::<u8>(hdata + 0x124) } == 0 && !unsafe { is_local_player_id(base, entity_id) } {
                unsafe { wr::<u8>(hdata + 0x124, 1) };
            }
            return;
        }
    }
    orig(hdata, hc, invincible);
}

extern "C" fn hook_set_companion_invincible(slot: u32, vulnerable: u8) {
    let orig: extern "C" fn(u32, u8) = unsafe { std::mem::transmute(ORIG_SET_COMPANION_INVINCIBLE.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return orig(slot, vulnerable);
    }
    if (vulnerable & 1) == 0 {
        let base = BASE.load(Ordering::Acquire);
        let state_lookup: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + COMPANION_STATE_LOOKUP_RVA) };
        let state = state_lookup(slot);
        if state != 0 && unsafe { rd::<u8>(state + 0xcb) } == 1 {
            let slot_lookup: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + COMPANION_SLOT_LOOKUP_RVA) };
            let entry = slot_lookup(slot);
            if entry != 0 {
                let ped_ref: usize = unsafe { rd(entry + 0x38) };
                let to_ped: extern "C" fn(usize) -> usize = unsafe { std::mem::transmute(base + COMPANION_ENTRY_TO_PED_RVA) };
                let ped = to_ped(ped_ref);
                if ped != 0
                    && unsafe { rd::<u8>(ped + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
                    && !unsafe { is_essential_ped(base, 0, ped) }
                {
                    let entity_id: u32 = unsafe { rd(ped + ENTITY_ID_OFF) };
                    log_once(
                        73,
                        entity_id & 0x1ffff,
                        format_args!(
                            "redirected SetCompanionInvincible 0x144bdfc80(slot={slot}, 0 -> 1) on NPC (entity_id={entity_id:#x})"
                        ),
                    );
                    return orig(slot, 1);
                }
            }
        }
    }
    orig(slot, vulnerable);
}

extern "C" fn hook_set_companion_proofs(dmg_comp: usize, enable: u8) {
    let orig: extern "C" fn(usize, u8) = unsafe { std::mem::transmute(ORIG_SET_COMPANION_PROOFS.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return orig(dmg_comp, enable);
    }
    if enable != 0 && dmg_comp != 0 {
        let base = BASE.load(Ordering::Acquire);
        let owner: usize = unsafe { rd::<usize>(dmg_comp + 0x8) & !0xf };
        if owner != 0
            && unsafe { rd::<u8>(owner + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
            && !unsafe { is_essential_ped(base, 0, owner) }
        {
            let entity_id: u32 = unsafe { rd(owner + ENTITY_ID_OFF) };
            log_once(
                80,
                entity_id & 0x1ffff,
                format_args!("redirected SetCompanionProofs 0x1457638a0(1 -> 0) on NPC (entity_id={entity_id:#x})"),
            );
            return orig(dmg_comp, 0);
        }
    }
    orig(dmg_comp, enable);
}

extern "C" fn hook_can_bullet_collide(entity: usize) -> u8 {
    let orig: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(ORIG_CAN_BULLET_COLLIDE.load(Ordering::Acquire)) };
    let res = orig(entity);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res != 0 || entity == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(entity_id) == 0 && !unsafe { is_essential_ped(base, 0, entity) } {
            let (f10, f14, f18) = unsafe { clear_ped_proofs_and_bullet_flags(base, entity_id) };
            log_once(
                83,
                entity_id & 0x1ffff,
                format_args!(
                    "overrode CanBulletCollideWithEntity 0x141ba2310(0 -> 1) on NPC (entity_id={entity_id:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
                ),
            );
            return 1;
        }
    }
    res
}

extern "C" fn hook_bullet_hit_predicate1(
    target: usize,
    shooter: usize,
    bullet_info: usize,
    radius: f32,
    pos_ptr: usize,
    bound_handle: usize,
    material: usize,
    ammo_info: usize,
) -> u8 {
    let orig: extern "C" fn(usize, usize, usize, f32, usize, usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_BULLET_HIT_PREDICATE1.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || target == 0 || shooter == 0 {
        return orig(target, shooter, bullet_info, radius, pos_ptr, bound_handle, material, ammo_info);
    }
    let base = BASE.load(Ordering::Acquire);
    let shooter_id: u32 = unsafe { rd(shooter + ENTITY_ID_OFF) };
    if unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED && unsafe { is_local_player_id(base, shooter_id) } {
        let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
        let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
        if is_dead(target_id) == 0 && !unsafe { is_essential_ped(base, shooter, target) } {
            let (f10, f14, f18) = unsafe { clear_ped_proofs_and_bullet_flags(base, target_id) };
            let res = orig(target, shooter, bullet_info, radius, pos_ptr, bound_handle, material, ammo_info);
            let has_bit: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(base + ENTITY_HAS_FLAG_BIT_RVA) };
            let bit28 = has_bit(target, 0x28);
            log_once(
                84,
                (target_id & 0x1ffff) | ((res as u32) << 20) | ((bit28 as u32) << 21),
                format_args!(
                    "BulletHitPredicate1 0x1425668c0 on NPC (entity_id={target_id:#x}, res={res}, bit28={bit28}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
                ),
            );
            return res;
        }
    }
    orig(target, shooter, bullet_info, radius, pos_ptr, bound_handle, material, ammo_info)
}

extern "C" fn hook_can_bullet_damage_entity(bullet: usize, hit: usize, check_ignore: u8) -> u8 {
    let orig: extern "C" fn(usize, usize, u8) -> u8 =
        unsafe { std::mem::transmute(ORIG_CAN_BULLET_DAMAGE_ENTITY.load(Ordering::Acquire)) };
    let res = orig(bullet, hit, check_ignore);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || bullet == 0 || hit == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let resolve: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + RESOLVE_ENTITY_HANDLE_RVA) };
    let target = resolve(unsafe { rd::<u32>(hit + 0x10) });
    if target == 0 || unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } != ENTITY_TYPE_PED {
        return res;
    }
    let shooter = resolve(unsafe { rd::<u32>(bullet + 0x2c) });
    if shooter == 0 || !unsafe { is_local_player_id(base, rd::<u32>(shooter + ENTITY_ID_OFF)) } {
        return res;
    }
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
    if is_dead(target_id) != 0 || unsafe { is_essential_ped(base, shooter, target) } {
        return res;
    }
    let dmg: f32 = unsafe { rd(bullet + 0x210) };
    let flags20: u32 = unsafe { rd(bullet + 0x20) };
    let (f10, f14, f18) = unsafe { clear_ped_proofs_and_bullet_flags(base, target_id) };
    if res == 0 && dmg > 0.0 {
        let mut in_ignore: u8 = 0;
        let mut comp1e_280: u8 = 0xff;
        let owner: usize = unsafe { rd::<usize>(bullet + 0x8) & !0xf };
        if owner != 0 {
            let get_c1e: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_SHOOTER_BALLISTICS_COMP_RVA) };
            let c1e = get_c1e(unsafe { rd(owner + ENTITY_ID_OFF) });
            if c1e != 0 {
                comp1e_280 = unsafe { rd(c1e + 0x280) };
                let arr: usize = unsafe { rd(c1e + 0xb8) };
                let cnt: u16 = unsafe { rd(c1e + 0xc0) };
                if arr != 0 && cnt != 0 {
                    let in_arr: extern "C" fn(usize, u16, usize) -> u8 =
                        unsafe { std::mem::transmute(base + IN_ENTITY_PTR_ARRAY_RVA) };
                    in_ignore = in_arr(arr, cnt, target);
                }
            }
        }
        log_once(
            85,
            (target_id & 0x1ffff) | (1 << 20),
            format_args!(
                "overrode CanBulletDamageEntity 0x145893c80(0 -> 1) on NPC (entity_id={target_id:#x}, dmg={dmg:.1}, flags20={flags20:#x}, in_ignore={in_ignore}, c1e_280={comp1e_280:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
            ),
        );
        return 1;
    }
    log_once(
        85,
        target_id & 0x1ffff,
        format_args!(
            "CanBulletDamageEntity 0x145893c80 on NPC (entity_id={target_id:#x}, res={res}, dmg={dmg:.1}, flags20={flags20:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
        ),
    );
    res
}

extern "C" fn hook_can_entity_take_damage(entity: usize, attacker: usize, dmg_id: usize, a4: u8, a5: u8, a6: usize) -> u8 {
    let orig: extern "C" fn(usize, usize, usize, u8, u8, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_CAN_ENTITY_TAKE_DAMAGE.load(Ordering::Acquire)) };
    let res = orig(entity, attacker, dmg_id, a4, a5, a6);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || res != 0 || entity == 0 || attacker == entity {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let attacker_ok = attacker == 0 || unsafe { is_local_player_id(base, rd::<u32>(attacker + ENTITY_ID_OFF)) };
        if attacker_ok {
            let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
            let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
            if is_dead(entity_id) == 0 && !unsafe { is_essential_ped(base, attacker, entity) } {
                let (f10, f14, f18) = unsafe { clear_npc_invincibility(base, entity) };
                log_once(
                    86,
                    entity_id & 0x1ffff,
                    format_args!(
                        "overrode CanEntityTakeDamage 0x140540b00(0 -> 1) on NPC (entity_id={entity_id:#x}, attacker={attacker:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
                    ),
                );
                return 1;
            }
        }
    }
    res
}

extern "C" fn hook_weapon_damage_event_apply(dmg_info: usize, a2: usize, a3: usize) {
    let orig: extern "C" fn(usize, usize, usize) =
        unsafe { std::mem::transmute(ORIG_WEAPON_DAMAGE_EVENT_APPLY.load(Ordering::Acquire)) };
    let mut tracked: Option<(usize, usize, u32)> = None;
    if FREE_COMBAT_ON.load(Ordering::Relaxed) && dmg_info != 0 {
        let target: usize = unsafe { rd(dmg_info + 0x228) };
        let att_48: usize = unsafe { rd(dmg_info + 0x48) };
        let attacker: usize = if att_48 != 0 { att_48 } else { unsafe { rd(dmg_info + 0x40) } };
        if target != 0 && attacker != 0 && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
            let base = BASE.load(Ordering::Acquire);
            let attacker_id: u32 = unsafe { rd(attacker + ENTITY_ID_OFF) };
            let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
            let is_dead: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_DEAD_OR_DYING_RVA) };
            if unsafe { is_local_player_id(base, attacker_id) }
                && is_dead(target_id) == 0
                && !unsafe { is_essential_ped(base, attacker, target) }
            {
                let (f10, f14, f18) = unsafe { clear_npc_invincibility(base, target) };
                log_once(
                    87,
                    target_id & 0x1ffff,
                    format_args!(
                        "CWeaponDamageEvent::Apply 0x1414046b0 reached NPC (entity_id={target_id:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
                    ),
                );
                tracked = Some((base, target, target_id));
            }
        }
    }
    orig(dmg_info, a2, a3);
    if let Some((base, target, target_id)) = tracked {
        let get_health: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_HEALTH_COMP_RVA) };
        let hc = get_health(target_id);
        let (hc14, invinc89, invinc88, can_die) = if hc != 0 {
            let hc14: u32 = unsafe { rd(hc + 0x14) };
            let hdata: usize = unsafe { rd(hc + 0x20) };
            if hdata != 0 {
                unsafe { (hc14, rd::<u8>(hdata + 0x89), rd::<u8>(hdata + 0x88), rd::<u8>(hdata + 0x124)) }
            } else {
                (hc14, 0xff, 0xff, 0xff)
            }
        } else {
            (0, 0xff, 0xff, 0xff)
        };
        let get_dmg: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_DAMAGE_PROOFS_COMP_RVA) };
        let dmg_comp = get_dmg(target_id);
        let post_f10: u32 = if dmg_comp != 0 { unsafe { rd(dmg_comp + 0x10) } } else { 0 };
        if (post_f10 & CLEARABLE_PROOF_BITS) != 0 || invinc89 == 1 || invinc88 == 1 || can_die == 0 {
            unsafe { clear_npc_invincibility(base, target) };
            log_once(
                92,
                target_id & 0x1ffff,
                format_args!(
                    "post-CWeaponDamageEvent::Apply re-cleared NPC locks (entity_id={target_id:#x}, post_f10={post_f10:#x}, hc14={hc14:#x}, inv89={invinc89}, inv88={invinc88}, can_die={can_die})"
                ),
            );
        }
    }
}

extern "C" fn hook_apply_health_config(entity: usize, health_cfg: usize, reset: u8) {
    let orig: extern "C" fn(usize, usize, u8) = unsafe { std::mem::transmute(ORIG_APPLY_HEALTH_CONFIG.load(Ordering::Acquire)) };
    orig(entity, health_cfg, reset);
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) || entity == 0 {
        return;
    }
    if unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } != ENTITY_TYPE_PED {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    let entity_id: u32 = unsafe { rd(entity + ENTITY_ID_OFF) };
    if unsafe { is_local_player_id(base, entity_id) } || unsafe { is_essential_ped(base, 0, entity) } {
        return;
    }
    let (f10, f14, f18) = unsafe { clear_npc_invincibility(base, entity) };
    if ((f10 | f14) & CLEARABLE_PROOF_BITS) != 0 || f18 == 1 || f18 == 2 {
        log_once(
            91,
            entity_id & 0x1ffff,
            format_args!(
                "stripped proofs after ApplyHealthConfig 0x14151a630 on NPC (entity_id={entity_id:#x}, f10={f10:#x}, f14={f14:#x}, f18={f18})"
            ),
        );
    }
}

extern "C" fn hook_set_entity_proof_bit(dmg_comp: usize, bit_index: u32, enable: u8) {
    let orig: extern "C" fn(usize, u32, u8) = unsafe { std::mem::transmute(ORIG_SET_ENTITY_PROOF_BIT.load(Ordering::Acquire)) };
    if !FREE_COMBAT_ON.load(Ordering::Relaxed)
        || enable == 0
        || dmg_comp == 0
        || bit_index >= 32
        || ((1u32 << bit_index) & CLEARABLE_PROOF_BITS) == 0
    {
        return orig(dmg_comp, bit_index, enable);
    }
    let owner: usize = unsafe { rd::<usize>(dmg_comp + 0x8) & !0xf };
    if owner != 0 && unsafe { rd::<u8>(owner + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED {
        let base = BASE.load(Ordering::Acquire);
        let entity_id: u32 = unsafe { rd(owner + ENTITY_ID_OFF) };
        if !unsafe { is_local_player_id(base, entity_id) } && !unsafe { is_essential_ped(base, 0, owner) } {
            log_once(
                93,
                (bit_index << 20) | (entity_id & 0x1ffff),
                format_args!("blocked SetEntityProofBit 0x1403dd960(bit={bit_index}, 1 -> 0) on NPC (entity_id={entity_id:#x})"),
            );
            return orig(dmg_comp, bit_index, 0);
        }
    }
    orig(dmg_comp, bit_index, enable);
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 16] = [
        (
            "IsEntityImmuneToDamageEvent",
            IS_ENTITY_IMMUNE_RVA,
            &IS_ENTITY_IMMUNE_ENTRY,
            hook_is_entity_immune as *const (),
            &ORIG_IS_IMMUNE,
        ),
        (
            "SetEntityInvincible",
            SET_ENTITY_INVINCIBLE_RVA,
            &SET_ENTITY_INVINCIBLE_ENTRY,
            hook_set_entity_invincible as *const (),
            &ORIG_SET_INVINCIBLE,
        ),
        (
            "Native_SetReserveLocked",
            SET_RESERVE_LOCKED_RVA,
            &SET_RESERVE_LOCKED_ENTRY,
            hook_set_reserve_locked as *const (),
            &ORIG_SET_RESERVE_LOCK,
        ),
        ("CanBeDamaged", CAN_BE_DAMAGED_RVA, &CAN_BE_DAMAGED_ENTRY, hook_can_be_damaged as *const (), &ORIG_CAN_BE_DAMAGED),
        (
            "ShouldIgnoreBulletHit",
            SHOULD_IGNORE_BULLET_HIT_RVA,
            &SHOULD_IGNORE_BULLET_HIT_ENTRY,
            hook_should_ignore_bullet_hit as *const (),
            &ORIG_SHOULD_IGNORE_BULLET_HIT,
        ),
        (
            "HealthDataSetInvincible",
            HEALTH_DATA_SET_INVINCIBLE_RVA,
            &HEALTH_DATA_SET_INVINCIBLE_ENTRY,
            hook_health_data_set_invincible as *const (),
            &ORIG_HEALTH_DATA_SET_INVINCIBLE,
        ),
        (
            "HealthSetCompanionInvincible",
            HEALTH_SET_COMPANION_INVINCIBLE_RVA,
            &HEALTH_SET_COMPANION_INVINCIBLE_ENTRY,
            hook_health_set_companion_invincible as *const (),
            &ORIG_HEALTH_SET_COMPANION_INVINCIBLE,
        ),
        (
            "SetCompanionInvincible",
            SET_COMPANION_INVINCIBLE_RVA,
            &SET_COMPANION_INVINCIBLE_ENTRY,
            hook_set_companion_invincible as *const (),
            &ORIG_SET_COMPANION_INVINCIBLE,
        ),
        (
            "SetCompanionProofs",
            SET_COMPANION_PROOFS_RVA,
            &SET_COMPANION_PROOFS_ENTRY,
            hook_set_companion_proofs as *const (),
            &ORIG_SET_COMPANION_PROOFS,
        ),
        (
            "CanBulletCollideWithEntity",
            CAN_BULLET_COLLIDE_RVA,
            &CAN_BULLET_COLLIDE_ENTRY,
            hook_can_bullet_collide as *const (),
            &ORIG_CAN_BULLET_COLLIDE,
        ),
        (
            "BulletHitPredicate1",
            BULLET_HIT_PREDICATE1_RVA,
            &BULLET_HIT_PREDICATE1_ENTRY,
            hook_bullet_hit_predicate1 as *const (),
            &ORIG_BULLET_HIT_PREDICATE1,
        ),
        (
            "CanBulletDamageEntity",
            CAN_BULLET_DAMAGE_ENTITY_RVA,
            &CAN_BULLET_DAMAGE_ENTITY_ENTRY,
            hook_can_bullet_damage_entity as *const (),
            &ORIG_CAN_BULLET_DAMAGE_ENTITY,
        ),
        (
            "CanEntityTakeDamage",
            CAN_ENTITY_TAKE_DAMAGE_RVA,
            &CAN_ENTITY_TAKE_DAMAGE_ENTRY,
            hook_can_entity_take_damage as *const (),
            &ORIG_CAN_ENTITY_TAKE_DAMAGE,
        ),
        (
            "CWeaponDamageEvent::Apply",
            WEAPON_DAMAGE_EVENT_APPLY_RVA,
            &WEAPON_DAMAGE_EVENT_APPLY_ENTRY,
            hook_weapon_damage_event_apply as *const (),
            &ORIG_WEAPON_DAMAGE_EVENT_APPLY,
        ),
        (
            "ApplyHealthConfig",
            APPLY_HEALTH_CONFIG_RVA,
            &APPLY_HEALTH_CONFIG_ENTRY,
            hook_apply_health_config as *const (),
            &ORIG_APPLY_HEALTH_CONFIG,
        ),
        (
            "SetEntityProofBit",
            SET_ENTITY_PROOF_BIT_RVA,
            &SET_ENTITY_PROOF_BIT_ENTRY,
            hook_set_entity_proof_bit as *const (),
            &ORIG_SET_ENTITY_PROOF_BIT,
        ),
    ];
    place_all(base, &hooks)
}
