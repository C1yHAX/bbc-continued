//! Which vehicles the player may take.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, redirect_all, wr};
use crate::people::{ENTITY_ID_OFF, ENTITY_TYPE_OFF, ENTITY_TYPE_VEHICLE, is_local_player_id};
use crate::zones::{GET_PED_FLAGS_COMP_RVA, zone_theft_ban};
use crate::{FREE_COMBAT_ON, steal_any_car_active};

const SET_LOCK_STATE_RVA: usize = 0x00fc_5030;
const SET_LOCK_STATE_ENTRY: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28];
const CAN_STEAL_RVA: usize = 0x040f_a440;
const CAN_STEAL_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30];
const CAN_ENTER_RVA: usize = 0x00d6_6160;
const CAN_ENTER_ENTRY: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20];
const ZONE_BIT_RVA: usize = 0x00d6_6390;
const ZONE_BIT_ENTRY: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0x90, 0x02, 0x00, 0x00];
const DOOR_UNLOCKED_RVA: usize = 0x00d6_6510;
const DOOR_UNLOCKED_ENTRY: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
const LOCKED_OUT_RVA: usize = 0x0129_3330;
const LOCKED_OUT_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20];
const CAN_OPEN_DOOR_RVA: usize = 0x0195_1b30;
const CAN_OPEN_DOOR_ENTRY: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x20];
const ENTRY_REASON_RVA: usize = 0x0096_cbe0;
const ENTRY_REASON_ENTRY: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x48];
const SCRIPT_REASON_RVA: usize = 0x0096_cf80;
const SCRIPT_REASON_ENTRY: [u8; 13] = [0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28, 0xbe, 0x01, 0x00, 0x00, 0x00];
const VEHICLE_REASON_RVA: usize = 0x0097_16d0;
const VEHICLE_REASON_ENTRY: [u8; 15] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xa8, 0x00, 0x00, 0x00];
const IS_AVAILABLE_RVA: usize = 0x0384_a9f0;
const IS_AVAILABLE_CALLS: [(usize, [u8; 5]); 2] =
    [(0x01aa_18bf, [0xe8, 0x2c, 0x91, 0xda, 0x01]), (0x038c_e5c2, [0xe8, 0x29, 0xc4, 0xf7, 0xff])];
const GET_VEHICLE_COMP_RVA: usize = 0x04eb_3780;
const GET_DOORS_COMP_RVA: usize = 0x04f1_bf10;
const GET_ENGINE_COMP_RVA: usize = 0x008a_1820;
const SET_UNDRIVABLE_RVA: usize = 0x00db_01a0;

const MODEL_INFO_OFF: usize = 0x20;
const MODEL_HASH_OFF: usize = 0x60;
const COMP_ENTITY_OFF: usize = 0x08;
const COMP_LOCK_STATE_OFF: usize = 0xf4c;
const COMP_UNDRIVABLE_OFF: usize = 0xf74;
const ENTRY_CONTEXT_PED_OFF: usize = 0xa8;

const NOT_CONSIDERED: (usize, u8) = (0x13, 0x08);
const HIDE_STEAL_PROMPT: (usize, u8) = (0x16, 0x40);

const CANNOT_ENTER: (usize, u8) = (0x51, 0x40);
const CANNOT_STEAL: (usize, u8) = (0x6f, 0x80);
const CANNOT_BREAK_IN: (usize, u8) = (0x8d, 0x10);
const FRAME_COPY_OFF: usize = 0x8c;

const CANNOT_START: (usize, u8) = (0x10, 0x01);

const DISPLAY_ONLY: [u32; 2] = [1, 10];

const LOCK_BREAKABLE: u32 = 7;
const LOCK_PER_DOOR: u32 = 11;

const REASON_ALLOWED: u32 = 0x01;
const REASON_SCRIPT_LOCKED: u32 = 0x43;
const REASON_SCRIPT_RESERVED: u32 = 0x44;
const REASON_NOT_CONSIDERED: u32 = 0x45;
const REASON_SCRIPT_TIMED: u32 = 0xa0;
const REASON_NO_ENTRY_AREA: u32 = 0xb7;

const ARMORED_MODELS: [u64; 6] = [
    0xbd61_21ad_5672_9dc4,
    0x0bb9_fdef_c4bd_e3db,
    0x813b_4b53_0e46_3889,
    0x4f0a_932d_e35a_0e73,
    0x3e44_c05a_19e2_ebbd,
    0x833f_7939_ecb6_a4e3,
];

pub static STEAL_ARMORED_ON: AtomicBool = AtomicBool::new(false);

static SET_LOCK_STATE: AtomicUsize = AtomicUsize::new(0);
static CAN_STEAL: AtomicUsize = AtomicUsize::new(0);
static CAN_ENTER: AtomicUsize = AtomicUsize::new(0);
static ZONE_BIT: AtomicUsize = AtomicUsize::new(0);
static DOOR_UNLOCKED: AtomicUsize = AtomicUsize::new(0);
static LOCKED_OUT: AtomicUsize = AtomicUsize::new(0);
static CAN_OPEN_DOOR: AtomicUsize = AtomicUsize::new(0);
static ENTRY_REASON: AtomicUsize = AtomicUsize::new(0);
static SCRIPT_REASON: AtomicUsize = AtomicUsize::new(0);
static VEHICLE_REASON: AtomicUsize = AtomicUsize::new(0);

type SetLockState = extern "C" fn(usize, u32, u8, u8);
type CanSteal = extern "C" fn(usize, usize) -> u8;
type CanEnter = extern "C" fn(usize, usize, u8, u8) -> u8;
type ZoneBit = extern "C" fn(usize, u32, usize) -> u8;
type DoorUnlocked = extern "C" fn(usize, usize, u32) -> u8;
type LockedOut = extern "C" fn(usize, usize) -> u8;
type CanOpenDoor = extern "C" fn(usize, usize, u32, u8) -> u8;
type EntryReason = extern "C" fn(usize, usize, u8, u8) -> u32;
type ScriptReason = extern "C" fn(u32, u32, u32, u8) -> u32;
type IsAvailable = extern "C" fn(u32) -> u8;
type GetComp = extern "C" fn(u32) -> usize;

macro_rules! original {
    ($slot:ident as $sig:ty) => {
        unsafe { std::mem::transmute::<usize, $sig>($slot.load(Ordering::Acquire)) }
    };
}

pub struct FlagGuard(Option<(&'static AtomicU8, u8, bool)>);

impl FlagGuard {
    pub unsafe fn hold(addr: usize, bit: u8, value: bool) -> Self {
        let byte: &'static AtomicU8 = unsafe { AtomicU8::from_ptr(addr as *mut u8) };
        let was = byte.load(Ordering::Acquire) & bit != 0;
        if was == value {
            return Self(None);
        }
        Self::write(byte, bit, value);
        Self(Some((byte, bit, was)))
    }

    fn write(byte: &AtomicU8, bit: u8, value: bool) {
        if value {
            byte.fetch_or(bit, Ordering::AcqRel);
        } else {
            byte.fetch_and(!bit, Ordering::AcqRel);
        }
    }
}

impl Drop for FlagGuard {
    fn drop(&mut self) {
        if let Some((byte, bit, was)) = self.0 {
            Self::write(byte, bit, was);
        }
    }
}

#[inline]
fn game_base() -> usize {
    BASE.load(Ordering::Acquire)
}

#[inline]
unsafe fn is_vehicle(entity: usize) -> bool {
    entity != 0 && unsafe { rd::<u8>(entity + ENTITY_TYPE_OFF) } == ENTITY_TYPE_VEHICLE
}

#[inline]
fn is_hard_lock(state: u32) -> bool {
    matches!(state, 2 | 3 | 10)
}

unsafe fn vehicle_comp(entity_id: u32) -> usize {
    let get: GetComp = unsafe { std::mem::transmute(game_base() + GET_VEHICLE_COMP_RVA) };
    get(entity_id)
}

unsafe fn vehicle_of(comp: usize) -> usize {
    if comp == 0 { 0 } else { unsafe { rd::<usize>(comp + COMP_ENTITY_OFF) & !0xf } }
}

pub unsafe fn ped_id(ped: usize) -> Option<u32> {
    (ped != 0).then(|| unsafe { rd(ped + ENTITY_ID_OFF) })
}

unsafe fn keeps_vanilla_locks(veh: usize) -> bool {
    if STEAL_ARMORED_ON.load(Ordering::Relaxed) {
        return false;
    }
    let model: usize = unsafe { rd(veh + MODEL_INFO_OFF) };
    model != 0 && ARMORED_MODELS.contains(&unsafe { rd(model + MODEL_HASH_OFF) })
}

unsafe fn may_lift(player: u32, veh: usize) -> bool {
    steal_any_car_active() && unsafe { is_vehicle(veh) && !keeps_vanilla_locks(veh) && is_local_player_id(game_base(), player) }
}

unsafe fn may_lift_for(ped: usize, veh: usize) -> bool {
    unsafe { ped_id(ped).is_some_and(|id| may_lift(id, veh)) }
}

unsafe fn lift_ban(player: u32, (off, bit): (usize, u8)) -> Option<[FlagGuard; 2]> {
    let get: GetComp = unsafe { std::mem::transmute(game_base() + GET_PED_FLAGS_COMP_RVA) };
    let flags = get(player);
    (flags != 0)
        .then(|| unsafe { [FlagGuard::hold(flags + off, bit, false), FlagGuard::hold(flags + off + FRAME_COPY_OFF, bit, false)] })
}

unsafe fn open_hard_lock(veh: usize) {
    let id: u32 = unsafe { rd(veh + ENTITY_ID_OFF) };
    let comp = unsafe { vehicle_comp(id) };
    if comp == 0 {
        return;
    }
    let state: u32 = unsafe { rd(comp + COMP_LOCK_STATE_OFF) };
    if is_hard_lock(state) {
        original!(SET_LOCK_STATE as SetLockState)(comp, LOCK_BREAKABLE, 1, 0);
        log_once(38, id & 0x1ffff, format_args!("vehicle {id:#x}: lock {state} is now breakable"));
    } else if state == LOCK_PER_DOOR {
        unsafe { open_hard_door_locks(id) };
    }
}

unsafe fn open_hard_door_locks(veh_id: u32) {
    const COUNT_OFF: usize = 0x24;
    const LIST_OFF: usize = 0x30;
    const DOOR_SIZE: usize = 0xc0;
    const DOOR_LOCK_OFF: usize = 0x40;

    let get: GetComp = unsafe { std::mem::transmute(game_base() + GET_DOORS_COMP_RVA) };
    let doors = get(veh_id);
    if doors == 0 {
        return;
    }
    let (count, list) = unsafe { (rd::<i32>(doors + COUNT_OFF), rd::<usize>(doors + LIST_OFF)) };
    if list == 0 {
        return;
    }
    for door in 0..count.clamp(0, 32) as usize {
        let lock = list + door * DOOR_SIZE + DOOR_LOCK_OFF;
        if is_hard_lock(unsafe { rd(lock) }) {
            unsafe { wr(lock, LOCK_BREAKABLE) };
        }
    }
}

unsafe fn make_drivable(comp: usize) {
    let set: extern "C" fn(usize, u32, u8) = unsafe { std::mem::transmute(game_base() + SET_UNDRIVABLE_RVA) };
    let reasons: u32 = unsafe { rd(comp + COMP_UNDRIVABLE_OFF) };
    for reason in DISPLAY_ONLY {
        if reasons & (1 << reason) != 0 {
            set(comp, reason, 0);
        }
    }
    let veh = unsafe { vehicle_of(comp) };
    let get: GetComp = unsafe { std::mem::transmute(game_base() + GET_ENGINE_COMP_RVA) };
    let engine = get(unsafe { rd(veh + ENTITY_ID_OFF) });
    if engine != 0 {
        let (off, bit) = CANNOT_START;
        let flags: u8 = unsafe { rd(engine + off) };
        if flags & bit != 0 {
            unsafe { wr(engine + off, flags & !bit) };
        }
    }
}

extern "C" fn set_lock_state(comp: usize, state: u32, flag: u8, skip_doors: u8) {
    let mut state = state;
    if steal_any_car_active() && is_hard_lock(state) {
        let veh = unsafe { vehicle_of(comp) };
        if unsafe { is_vehicle(veh) && !keeps_vanilla_locks(veh) } {
            state = LOCK_BREAKABLE;
        }
    }
    original!(SET_LOCK_STATE as SetLockState)(comp, state, flag, skip_doors);
}

extern "C" fn can_steal(ped: usize, veh: usize) -> u8 {
    let original = original!(CAN_STEAL as CanSteal);
    if !steal_any_car_active() || !unsafe { is_vehicle(veh) } {
        return original(ped, veh);
    }
    let Some(player) = (unsafe { ped_id(ped) }) else {
        return original(ped, veh);
    };
    if !unsafe { may_lift(player, veh) } {
        let _ban = unsafe { zone_theft_ban(player) };
        return original(ped, veh);
    }
    unsafe {
        open_hard_lock(veh);
        let _ban = lift_ban(player, CANNOT_STEAL);
        let comp = vehicle_comp(rd(veh + ENTITY_ID_OFF));
        let _hidden = (comp != 0).then(|| FlagGuard::hold(comp + HIDE_STEAL_PROMPT.0, HIDE_STEAL_PROMPT.1, false));
        original(ped, veh)
    }
}

extern "C" fn can_enter(comp: usize, ped: usize, allow_hard_lock: u8, allow_break_in: u8) -> u8 {
    unsafe {
        let veh = vehicle_of(comp);
        if may_lift_for(ped, veh) {
            open_hard_lock(veh);
        }
    }
    original!(CAN_ENTER as CanEnter)(comp, ped, allow_hard_lock, allow_break_in)
}

extern "C" fn zone_bit(entity: usize, bit: u32, ped: usize) -> u8 {
    const NO_VIOLENCE: u32 = 0x09;

    let blocked = original!(ZONE_BIT as ZoneBit)(entity, bit, ped);
    if blocked == 0 {
        return 0;
    }
    let lifted = unsafe {
        match bit {
            0x12..=0x15 | 0x53 => may_lift_for(ped, entity),
            NO_VIOLENCE => {
                FREE_COMBAT_ON.load(Ordering::Relaxed) && ped_id(ped).is_some_and(|id| is_local_player_id(game_base(), id))
            }
            _ => false,
        }
    };
    if lifted { 0 } else { blocked }
}

extern "C" fn door_unlocked(comp: usize, ped: usize, state: u32) -> u8 {
    let mut state = state;
    if is_hard_lock(state) || state == LOCK_PER_DOOR {
        unsafe {
            let veh = vehicle_of(comp);
            if may_lift_for(ped, veh) {
                open_hard_lock(veh);
                if is_hard_lock(state) {
                    state = LOCK_BREAKABLE;
                }
            }
        }
    }
    original!(DOOR_UNLOCKED as DoorUnlocked)(comp, ped, state)
}

extern "C" fn locked_out(veh: usize, ped: usize) -> u8 {
    unsafe {
        if may_lift_for(ped, veh) {
            open_hard_lock(veh);
            return 0;
        }
    }
    original!(LOCKED_OUT as LockedOut)(veh, ped)
}

extern "C" fn can_open_door(ped: usize, veh: usize, seat: u32, flag: u8) -> u8 {
    let _ban = unsafe {
        match ped_id(ped) {
            Some(player) if may_lift(player, veh) => lift_ban(player, CANNOT_BREAK_IN),
            _ => None,
        }
    };
    original!(CAN_OPEN_DOOR as CanOpenDoor)(ped, veh, seat, flag)
}

extern "C" fn entry_reason(ctx: usize, entity: usize, scripted: u8, short: u8) -> u32 {
    let _ban = unsafe {
        match ped_id(rd(ctx + ENTRY_CONTEXT_PED_OFF)) {
            Some(player) if may_lift(player, entity) => lift_ban(player, CANNOT_ENTER),
            _ => None,
        }
    };
    original!(ENTRY_REASON as EntryReason)(ctx, entity, scripted, short)
}

extern "C" fn script_reason(player: u32, handle: u32, veh_id: u32, short: u8) -> u32 {
    let reason = original!(SCRIPT_REASON as ScriptReason)(player, handle, veh_id, short);
    if !matches!(reason, REASON_SCRIPT_LOCKED | REASON_SCRIPT_RESERVED | REASON_SCRIPT_TIMED) {
        return reason;
    }
    unsafe {
        let comp = vehicle_comp(veh_id);
        if !may_lift(player, vehicle_of(comp)) {
            return reason;
        }
        make_drivable(comp);
    }
    log_once(39, reason, format_args!("lifted script lock {reason:#x} on vehicle {veh_id:#x}"));
    REASON_ALLOWED
}

extern "C" fn vehicle_reason(ctx: usize, veh: usize, scripted: u8, short: u8) -> u32 {
    let original = original!(VEHICLE_REASON as EntryReason);
    let reason = original(ctx, veh, scripted, short);
    if !matches!(reason, REASON_NOT_CONSIDERED | REASON_NO_ENTRY_AREA) {
        return reason;
    }
    unsafe {
        if !may_lift_for(rd(ctx + ENTRY_CONTEXT_PED_OFF), veh) {
            return reason;
        }
        log_once(39, reason, format_args!("lifted entry reason {reason:#x}"));
        let comp = vehicle_comp(rd(veh + ENTITY_ID_OFF));
        if comp == 0 {
            return reason;
        }
        make_drivable(comp);
        let _considered = FlagGuard::hold(comp + NOT_CONSIDERED.0, NOT_CONSIDERED.1, false);
        match original(ctx, veh, scripted, short) {
            REASON_NO_ENTRY_AREA => original(ctx, veh, scripted, 1),
            other => other,
        }
    }
}

extern "C" fn is_available(veh_id: u32) -> u8 {
    let game: IsAvailable = unsafe { std::mem::transmute(game_base() + IS_AVAILABLE_RVA) };
    let free = game(veh_id);
    if free != 0 || !steal_any_car_active() {
        return free;
    }
    let veh = unsafe { vehicle_of(vehicle_comp(veh_id)) };
    u8::from(unsafe { is_vehicle(veh) && !keeps_vanilla_locks(veh) })
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 10] = [
        ("SetVehicleLockState", SET_LOCK_STATE_RVA, &SET_LOCK_STATE_ENTRY, set_lock_state as *const (), &SET_LOCK_STATE),
        ("CanStealVehicle", CAN_STEAL_RVA, &CAN_STEAL_ENTRY, can_steal as *const (), &CAN_STEAL),
        ("CanEnterVehicle", CAN_ENTER_RVA, &CAN_ENTER_ENTRY, can_enter as *const (), &CAN_ENTER),
        ("VehicleZoneBit", ZONE_BIT_RVA, &ZONE_BIT_ENTRY, zone_bit as *const (), &ZONE_BIT),
        ("IsDoorUnlocked", DOOR_UNLOCKED_RVA, &DOOR_UNLOCKED_ENTRY, door_unlocked as *const (), &DOOR_UNLOCKED),
        ("IsLockedOut", LOCKED_OUT_RVA, &LOCKED_OUT_ENTRY, locked_out as *const (), &LOCKED_OUT),
        ("CanOpenDoor", CAN_OPEN_DOOR_RVA, &CAN_OPEN_DOOR_ENTRY, can_open_door as *const (), &CAN_OPEN_DOOR),
        ("EntryReason", ENTRY_REASON_RVA, &ENTRY_REASON_ENTRY, entry_reason as *const (), &ENTRY_REASON),
        ("ScriptEntryReason", SCRIPT_REASON_RVA, &SCRIPT_REASON_ENTRY, script_reason as *const (), &SCRIPT_REASON),
        ("VehicleEntryReason", VEHICLE_REASON_RVA, &VEHICLE_REASON_ENTRY, vehicle_reason as *const (), &VEHICLE_REASON),
    ];
    let calls = IS_AVAILABLE_CALLS.map(|(rva, call)| ("IsVehicleAvailable", rva, call, is_available as *const ()));
    place_all(base, &hooks) + redirect_all(base, &calls)
}
