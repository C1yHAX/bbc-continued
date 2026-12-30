//! Keeps the weapon wheel open where the game closes it.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::FREE_COMBAT_ON;
use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, wr};
use crate::people::{ENTITY_ID_OFF, local_player_ped};

const SET_SELECTION_RVA: usize = 0x04ab_6100;
const SET_SELECTION_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x58];
const PED_FROM_HANDLE_RVA: usize = 0x0526_e340;
const GET_INVENTORY_COMP_RVA: usize = 0x04ed_a820;
const SELECTION_OFF: (usize, u8) = (0x13, 0x02);

static SET_SELECTION: AtomicUsize = AtomicUsize::new(0);
static LIFTED: AtomicBool = AtomicBool::new(false);

type SetSelection = extern "C" fn(u8, *const [usize; 2], u32, usize) -> usize;

unsafe fn write_lock(base: usize, player: u32, locked: bool) -> bool {
    let get: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_INVENTORY_COMP_RVA) };
    let comp = get(player);
    if comp == 0 {
        return false;
    }
    let (off, bit) = SELECTION_OFF;
    let old: u8 = unsafe { rd(comp + off) };
    let new = if locked { old | bit } else { old & !bit };
    if new != old {
        unsafe { wr(comp + off, new) };
    }
    new != old
}

pub unsafe fn unlock(base: usize, player: u32) {
    if unsafe { write_lock(base, player, false) } {
        LIFTED.store(true, Ordering::Release);
        log_once(33, 1, format_args!("weapon selection is open again"));
    }
}

pub unsafe fn restore(base: usize, player: u32) {
    if LIFTED.swap(false, Ordering::AcqRel) {
        unsafe { write_lock(base, player, true) };
    }
}

unsafe fn is_player_handle(base: usize, handle: *const [usize; 2]) -> bool {
    if handle.is_null() || unsafe { (*handle)[0] } == 0 {
        return false;
    }
    let resolve: extern "C" fn(*const [usize; 2]) -> usize = unsafe { std::mem::transmute(base + PED_FROM_HANDLE_RVA) };
    let copy = unsafe { *handle };
    let ped = resolve(&copy);
    ped != 0 && ped == unsafe { local_player_ped(base) }
}

extern "C" fn set_selection(enable: u8, handle: *const [usize; 2], instant: u32, allowed: usize) -> usize {
    let original: SetSelection = unsafe { std::mem::transmute(SET_SELECTION.load(Ordering::Acquire)) };
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_player_handle(base, handle) } {
        return original(enable, handle, instant, allowed);
    }
    if enable != 0 {
        LIFTED.store(false, Ordering::Release);
        return original(enable, handle, instant, allowed);
    }
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        return original(enable, handle, instant, allowed);
    }
    if LIFTED.load(Ordering::Acquire) {
        return 0;
    }
    let result = original(enable, handle, instant, allowed);
    unsafe { unlock(base, rd(local_player_ped(base) + ENTITY_ID_OFF)) };
    result
}

pub fn install(base: usize) -> Placed {
    let hook: Hook = ("SetWeaponSelection", SET_SELECTION_RVA, &SET_SELECTION_ENTRY, set_selection as *const (), &SET_SELECTION);
    place_all(base, &[hook])
}
