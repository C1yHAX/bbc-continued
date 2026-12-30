//! Who a character is.

use std::sync::atomic::Ordering;

use crate::game::rd;
use crate::{KILL_ALLIES, KILL_ESSENTIAL};

const PLAYER_PED_RVA: usize = 0x0ab5_6e38;
const IS_PROTAGONIST_PED_RVA: usize = 0x00e8_d610;
const IS_LOCAL_PLAYER_PED_RVA: usize = 0x04da_28f0;
const GET_PLAYER_GROUP_COMP_RVA: usize = 0x0522_6dc0;
const IS_PED_IN_GROUP_RVA: usize = 0x039a_4d80;
const GET_REL_GROUP_RVA: usize = 0x04fc_0450;
pub const ENTITY_TYPE_VEHICLE: u8 = 2;
pub const ENTITY_TYPE_OFF: usize = 0x30;
pub const ENTITY_TYPE_PED: u8 = 3;
pub const ENTITY_ID_OFF: usize = 0x9c;
const REL_PLAYER_ALLY_HASH: u32 = 0xa448_ef1c;

#[inline]
pub unsafe fn local_player_ped(base: usize) -> usize {
    unsafe { rd(base + PLAYER_PED_RVA) }
}

#[inline]
pub unsafe fn is_local_player_id(base: usize, entity_id: u32) -> bool {
    let f: extern "C" fn(u32) -> u8 = unsafe { std::mem::transmute(base + IS_LOCAL_PLAYER_PED_RVA) };
    f(entity_id) != 0
}

#[inline]
pub unsafe fn is_protagonist_ped(base: usize, entity: usize) -> bool {
    let f: extern "C" fn(usize) -> u8 = unsafe { std::mem::transmute(base + IS_PROTAGONIST_PED_RVA) };
    f(entity) != 0
}

pub unsafe fn is_in_player_group(base: usize, player: usize, target: usize) -> bool {
    if player == 0 || target == 0 {
        return false;
    }
    let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
    let get_grp: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PLAYER_GROUP_COMP_RVA) };
    let grp_comp = get_grp(player_id);
    if grp_comp == 0 {
        return false;
    }
    let grp_mgr: usize = unsafe { rd(grp_comp + 8) };
    let grp_id: u32 = unsafe { rd(grp_comp + 0x680) };
    let is_member: extern "C" fn(usize, u32, usize) -> u8 = unsafe { std::mem::transmute(base + IS_PED_IN_GROUP_RVA) };
    is_member(grp_mgr, grp_id, target) != 0
}

unsafe fn is_rel_player_ally(base: usize, target: usize) -> bool {
    if target == 0 {
        return false;
    }
    let get_rel: extern "C" fn(usize) -> usize = unsafe { std::mem::transmute(base + GET_REL_GROUP_RVA) };
    let rel = get_rel(target);
    rel != 0 && unsafe { rd::<u32>(rel + 0x10) } == REL_PLAYER_ALLY_HASH
}

pub unsafe fn is_essential_ped(base: usize, player_hint: usize, target: usize) -> bool {
    if target == 0 {
        return true;
    }
    let player = if player_hint != 0 { player_hint } else { unsafe { local_player_ped(base) } };
    if target == player {
        return true;
    }
    let target_id: u32 = unsafe { rd(target + ENTITY_ID_OFF) };
    if unsafe { is_local_player_id(base, target_id) } {
        return true;
    }
    if KILL_ESSENTIAL.load(Ordering::Relaxed) {
        return false;
    }
    if unsafe { is_protagonist_ped(base, target) } {
        return true;
    }
    if unsafe { is_in_player_group(base, player, target) } {
        return true;
    }
    if !KILL_ALLIES.load(Ordering::Relaxed) && unsafe { is_rel_player_ally(base, target) } {
        return true;
    }
    false
}
