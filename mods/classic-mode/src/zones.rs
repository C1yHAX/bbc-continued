//! Areas in which the game forbids weapons, fights or theft.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, swap_code, wr};
use crate::karma::{KARMA_RESET_APPLIED, reset_relationship_and_reputation_to_max};
use crate::people::{ENTITY_ID_OFF, ENTITY_TYPE_OFF, ENTITY_TYPE_PED, is_essential_ped, is_local_player_id, local_player_ped};
use crate::vehicles::FlagGuard;
use crate::weapon_select;
use crate::{FREE_COMBAT_ON, RESET_KARMA_POSITIVE_ON, STEAL_ANY_CAR_ON};

const VOLUMELOCK_CHECK_MASK_RVA: usize = 0x0057_78d0;
const VOLUMELOCK_CHECK_MASK_ENTRY: [u8; 12] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xb8, 0x02, 0x00, 0x00];
pub const VOLUMELOCK_CHECK_BIT_RVA: usize = 0x04f6_8bd0;
const VOLUMELOCK_CHECK_BIT_ENTRY: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x58];
const VOLUMELOCK_ACCUMULATE_RVA: usize = 0x040f_3260;
const VOLUMELOCK_ACCUMULATE_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x48, 0x89, 0xce];
const VOLUMELOCK_SPATIAL_RVA: usize = 0x0528_9370;
const VOLUMELOCK_SPATIAL_ENTRY: [u8; 13] = [0x48, 0x83, 0xec, 0x38, 0xc5, 0xf8, 0x28, 0x01, 0x48, 0x8d, 0x4c, 0x24, 0x20];
const ZONE_COMBAT_BLOCK_RVA: usize = 0x008e_c540;
const ZONE_COMBAT_BLOCK_ENTRY: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x80, 0x00, 0x00, 0x00];
const NO_COMBAT_TAG_CHECK_RVA: usize = 0x0012_ac20;
const NO_COMBAT_TAG_CHECK_OLD: [u8; 7] = [0x48, 0x8b, 0x05, 0xb1, 0xff, 0x86, 0x09];
const NO_COMBAT_TAG_CHECK_NEW: [u8; 7] = [0x31, 0xc0, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc];
const IS_TARGET_IN_NO_COMBAT_ZONE_RVA: usize = 0x00fb_9530;
const IS_TARGET_IN_NO_COMBAT_ZONE_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30];
pub const GET_PLAYER_INFO_RVA: usize = 0x04da_6540;
const GET_SAFEZONE_STATE_RVA: usize = 0x0506_9eb0;
pub const GET_PED_FLAGS_COMP_RVA: usize = 0x04ef_6280;
const UNPACK_ENTITY_POS_RVA: usize = 0x04dc_3790;

const VEHICLE_THEFT_VOLUMELOCK_MASK: [u32; 3] =
    [(1 << 0x11) | (1 << 0x12) | (1 << 0x13) | (1 << 0x14) | (1 << 0x15) | (1 << 0x18), (1 << (0x3e - 32)), (1 << (0x53 - 64))];
const CLUB_STAGE_VOLUMELOCK_MASK: [u32; 3] = [0, 0x0021_586e, 0x0024_0080];

const COMBAT_VOLUMELOCK_MASK: [u32; 3] = [
    (1 << 0x05)
        | (1 << 0x07)
        | (1 << 0x09)
        | (1 << 0x0c)
        | (1 << 0x0f)
        | (1 << 0x10)
        | (1 << 0x11)
        | (1 << 0x12)
        | (1 << 0x13)
        | (1 << 0x14)
        | (1 << 0x15)
        | (1 << 0x16)
        | (1 << 0x17)
        | (1 << 0x18)
        | (1 << 0x1b),
    (1 << (0x2f - 32))
        | (1 << (0x37 - 32))
        | (1 << (0x38 - 32))
        | (1 << (0x39 - 32))
        | (1 << (0x3a - 32))
        | (1 << (0x3b - 32))
        | (1 << (0x3e - 32))
        | (1 << (0x3f - 32)),
    (1 << (0x40 - 64)) | (1 << (0x41 - 64)) | (1 << (0x49 - 64)) | (1 << (0x4a - 64)) | (1 << (0x51 - 64)) | (1 << (0x53 - 64)),
];

const CALM_ZONE_MASK: [u32; 3] = [
    (1 << 0x05)
        | (1 << 0x07)
        | (1 << 0x09)
        | (1 << 0x0f)
        | (1 << 0x10)
        | (1 << 0x11)
        | (1 << 0x12)
        | (1 << 0x13)
        | (1 << 0x16)
        | (1 << 0x17)
        | (1 << 0x18)
        | (1 << 0x1b),
    (1 << (0x2f - 32)) | (1 << (0x38 - 32)) | (1 << (0x39 - 32)) | (1 << (0x3a - 32)) | (1 << (0x3b - 32)) | (1 << (0x3e - 32)),
    (1 << (0x49 - 64)) | (1 << (0x51 - 64)),
];
const CALM_ZONE_BITS: [u32; 3] = [0x09, 0x11, 0x05];
const UPDATE_ZONE_LOCKS_RVA: usize = 0x040f_2e00;

const UPDATE_ZONE_LOCKS_ENTRY: [u8; 18] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xe0, 0x03, 0x00, 0x00];
const ZONE_LOCKS_OFF: usize = 0x1080;
const NO_THEFT_BIT: u32 = 1 << 0x11;

static ORIG_VOLUMELOCK_MASK: AtomicUsize = AtomicUsize::new(0);
static ORIG_VOLUMELOCK_BIT: AtomicUsize = AtomicUsize::new(0);
static ORIG_VOLUMELOCK_ACCUM: AtomicUsize = AtomicUsize::new(0);
static ORIG_VOLUMELOCK_SPATIAL: AtomicUsize = AtomicUsize::new(0);
static ORIG_ZONE_COMBAT_BLOCK: AtomicUsize = AtomicUsize::new(0);
static ORIG_IS_TARGET_IN_NO_COMBAT_ZONE: AtomicUsize = AtomicUsize::new(0);
static PATCHES_READY: AtomicBool = AtomicBool::new(false);
static PATCH_LOCK: Mutex<()> = Mutex::new(());
pub static LIFT_CALM_ZONES: AtomicBool = AtomicBool::new(true);
static ORIG_UPDATE_ZONE_LOCKS: AtomicUsize = AtomicUsize::new(0);
static ZONE_THEFT_BAN: AtomicBool = AtomicBool::new(false);

#[repr(C, align(16))]
pub struct Aligned16<T>(pub T);

/// Brings the game code in line with the switches.
pub fn apply_patches() {
    if !PATCHES_READY.load(Ordering::Acquire) {
        return;
    }
    let _alone = PATCH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let address = BASE.load(Ordering::Acquire) + NO_COMBAT_TAG_CHECK_RVA;
    let (from, to) = if FREE_COMBAT_ON.load(Ordering::Acquire) {
        (NO_COMBAT_TAG_CHECK_OLD, NO_COMBAT_TAG_CHECK_NEW)
    } else {
        (NO_COMBAT_TAG_CHECK_NEW, NO_COMBAT_TAG_CHECK_OLD)
    };
    if let Err(e) = unsafe { swap_code(address, from, to) } {
        tracing::warn!("classic-mode: no-combat areas stay as they are: {e}");
    }
}

#[inline]
fn lock_mask(word: usize) -> u32 {
    COMBAT_VOLUMELOCK_MASK[word]
}

#[inline]
fn is_calm_zone_mask(m: [u32; 3]) -> bool {
    (0..3).any(|i| m[i] & CALM_ZONE_MASK[i] != 0)
}

fn calm_zone_for(pos: usize, entity_id: u32) -> bool {
    if !LIFT_CALM_ZONES.load(Ordering::Relaxed) {
        return false;
    }
    let orig: extern "C" fn(usize, u32, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_BIT.load(Ordering::Acquire)) };
    CALM_ZONE_BITS.iter().any(|&b| orig(pos, entity_id, b) != 0)
}

fn calm_zone_at(pos: usize) -> bool {
    if !LIFT_CALM_ZONES.load(Ordering::Relaxed) {
        return false;
    }
    let orig: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_SPATIAL.load(Ordering::Acquire)) };
    CALM_ZONE_BITS.iter().any(|&b| orig(pos, b) != 0)
}

#[inline]
fn is_combat_volumelock_bit(bit: u32) -> bool {
    let word = (bit >> 5) as usize;
    word < COMBAT_VOLUMELOCK_MASK.len() && (lock_mask(word) & (1u32 << (bit & 31))) != 0
}

#[inline]
fn is_vehicle_theft_volumelock_bit(bit: u32) -> bool {
    let word = (bit >> 5) as usize;
    word < VEHICLE_THEFT_VOLUMELOCK_MASK.len() && (VEHICLE_THEFT_VOLUMELOCK_MASK[word] & (1u32 << (bit & 31))) != 0
}

#[inline]
fn is_club_stage_volumelock_bit(bit: u32) -> bool {
    let word = (bit >> 5) as usize;
    word < CLUB_STAGE_VOLUMELOCK_MASK.len() && (CLUB_STAGE_VOLUMELOCK_MASK[word] & (1u32 << (bit & 31))) != 0
}

extern "C" fn hook_volumelock_check_mask(pos: usize, entity_id: u32, mask_ptr: *const [u32; 3], item: usize) -> u8 {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let steal_on = STEAL_ANY_CAR_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !steal_on && !stage_on {
        let o: extern "C" fn(usize, u32, *const [u32; 3], usize) -> u8 =
            unsafe { std::mem::transmute(ORIG_VOLUMELOCK_MASK.load(Ordering::Acquire)) };
        return o(pos, entity_id, mask_ptr, item);
    }
    let orig: extern "C" fn(usize, u32, *const [u32; 3], usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_VOLUMELOCK_MASK.load(Ordering::Acquire)) };
    let res = orig(pos, entity_id, mask_ptr, item);
    if res == 0 || mask_ptr.is_null() {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, entity_id) } {
        return res;
    }
    if combat_on && calm_zone_for(pos, entity_id) {
        log_once(21, 0xca1a, format_args!("lifted a calm zone's item/weapon locks for player"));
        return 0;
    }
    let mask = unsafe { *mask_ptr };
    let mut strip = if combat_on {
        [lock_mask(0), lock_mask(1), lock_mask(2)]
    } else if steal_on {
        VEHICLE_THEFT_VOLUMELOCK_MASK
    } else {
        [0, 0, 0]
    };
    if stage_on {
        strip[0] |= CLUB_STAGE_VOLUMELOCK_MASK[0];
        strip[1] |= CLUB_STAGE_VOLUMELOCK_MASK[1];
        strip[2] |= CLUB_STAGE_VOLUMELOCK_MASK[2];
    }
    let filtered = [mask[0] & !strip[0], mask[1] & !strip[1], mask[2] & !strip[2]];
    if filtered != mask {
        let key = mask[0] ^ mask[1].rotate_left(7) ^ mask[2].rotate_left(13);
        log_once(
            21,
            key,
            format_args!(
                "bypassed VolumeLock item/weapon/vehicle/stage mask [{:#x}, {:#x}, {:#x}] for player",
                mask[0], mask[1], mask[2]
            ),
        );
        if filtered == [0, 0, 0] {
            return 0;
        }
        return orig(pos, entity_id, &filtered, item);
    }
    let key = mask[0] ^ mask[1].rotate_left(7) ^ mask[2].rotate_left(13);
    log_once(
        22,
        key,
        format_args!("preserved non-combat VolumeLock mask [{:#x}, {:#x}, {:#x}] for player", mask[0], mask[1], mask[2]),
    );
    res
}

extern "C" fn hook_volumelock_check_bit(pos: usize, entity_id: u32, bit: u32) -> u8 {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let steal_on = STEAL_ANY_CAR_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !steal_on && !stage_on {
        let o: extern "C" fn(usize, u32, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_BIT.load(Ordering::Acquire)) };
        return o(pos, entity_id, bit);
    }
    let orig: extern "C" fn(usize, u32, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_BIT.load(Ordering::Acquire)) };
    let res = orig(pos, entity_id, bit);
    if res == 0 {
        return 0;
    }
    let base = BASE.load(Ordering::Acquire);
    if !unsafe { is_local_player_id(base, entity_id) } {
        return res;
    }
    if (combat_on && is_combat_volumelock_bit(bit))
        || (steal_on && is_vehicle_theft_volumelock_bit(bit))
        || (stage_on && is_club_stage_volumelock_bit(bit))
    {
        log_once(23, bit, format_args!("bypassed VolumeLock bit {bit:#x} for player"));
        return 0;
    }
    if combat_on && calm_zone_for(pos, entity_id) {
        log_once(24, bit, format_args!("lifted calm-zone VolumeLock bit {bit:#x} for player"));
        return 0;
    }
    log_once(24, bit | 0x1000, format_args!("preserved VolumeLock bit {bit:#x} for player (not a calm zone)"));
    res
}

unsafe fn pos_near_local_player(base: usize, pos_ptr: usize) -> bool {
    if pos_ptr == 0 {
        return false;
    }
    let player = unsafe { local_player_ped(base) };
    if player == 0 {
        return false;
    }
    let packed = Aligned16(unsafe { rd::<[u8; 16]>(player + 0x70) });
    let mut player_xyz = Aligned16([0.0f32; 4]);
    let unpack: extern "C" fn(*const [u8; 16], *mut [f32; 4]) = unsafe { std::mem::transmute(base + UNPACK_ENTITY_POS_RVA) };
    unpack(&packed.0, &mut player_xyz.0);

    let qx: f32 = unsafe { rd(pos_ptr) };
    let qy: f32 = unsafe { rd(pos_ptr + 4) };
    let qz: f32 = unsafe { rd(pos_ptr + 8) };
    let dx = qx - player_xyz.0[0];
    let dy = qy - player_xyz.0[1];
    let dz = qz - player_xyz.0[2];
    (dx * dx + dy * dy + dz * dz) <= 900.0
}

unsafe fn clear_player_combat_restrictions(base: usize) {
    let player = unsafe { local_player_ped(base) };
    if player == 0 {
        return;
    }
    let ped_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
    unsafe { weapon_select::unlock(base, ped_id) };
    let get_flags: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PED_FLAGS_COMP_RVA) };
    let flags = get_flags(ped_id);
    if flags != 0 {
        unsafe {
            let pairs: [(usize, u8, u32, &str); 6] = [
                (0x13, 0x02, 0x13, "CPedFlags +0x13 bit 1 (no weapon use)"),
                (0x9f, 0x02, 0x9f, "CPedFlags +0x9f bit 1 (no weapon use reset)"),
                (0x58, 0x10, 0x58, "CPedFlags +0x58 bit 4 (weapon-equip ban)"),
                (0xe4, 0x10, 0xe4, "CPedFlags +0xe4 bit 4 (weapon-equip reset ban)"),
                (0x61, 0x04, 0x61, "CPedFlags +0x61 bit 2 (DisableWeaponUse)"),
                (0xed, 0x04, 0xed, "CPedFlags +0xed bit 2 (DisableWeaponUse reset)"),
            ];
            for (off, bit, key, label) in pairs {
                let v: u8 = rd(flags + off);
                if (v & bit) != 0 {
                    wr(flags + off, v & !bit);
                    log_once(32, key, format_args!("cleared {label} for player"));
                }
            }
        }
    }
    let get_pi: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PLAYER_INFO_RVA) };
    let pi = get_pi(ped_id);
    if pi != 0 {
        unsafe {
            let f: u8 = rd(pi + 0x100a);
            if (f & 0x40) != 0 {
                wr(pi + 0x100a, f & !0x40);
                log_once(32, 0x100a, format_args!("cleared CPlayerInfo +0x100a bit 6 (DISABLE_PLAYER_FIRING)"));
            }
        }
    }
    if pi != 0 {
        let tgt: usize = unsafe { rd(pi + 0x10a8) };
        if tgt != 0 {
            let f: u8 = unsafe { rd(tgt + 0xcb3) };
            if f & 0xa0 != 0 {
                unsafe { wr(tgt + 0xcb3, f & !0xa0) };
                log_once(32, 0xcb3, format_args!("cleared defensive bits {:#x} in the player's targeting state", f & 0xa0));
            }
        }
    }
    let get_sz: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_SAFEZONE_STATE_RVA) };
    let sz = get_sz(ped_id);
    if sz != 0 && unsafe { rd::<u8>(sz + 0xd7) } == 0 {
        let sub: usize = unsafe { rd(sz + 0xb0) };
        if sub != 0 && unsafe { rd::<u8>(sub + 0x7e) } != 0 {
            unsafe { wr::<u8>(sub + 0x7e, 0) };
            log_once(32, 0x10c0, format_args!("cleared safe-zone weapon ban ([CPlayerInfo+0x10c0] sub+0x7e)"));
        }
    }
}

unsafe fn zone_locks_of(base: usize, player_id: u32) -> usize {
    let get_info: extern "C" fn(u32) -> usize = unsafe { std::mem::transmute(base + GET_PLAYER_INFO_RVA) };
    match get_info(player_id) {
        0 => 0,
        info => unsafe { rd(info + ZONE_LOCKS_OFF) },
    }
}

pub unsafe fn zone_theft_ban(player_id: u32) -> Option<FlagGuard> {
    const NO_THEFT_BYTE: (usize, u8) = (0x1a, 0x02);
    let base = BASE.load(Ordering::Acquire);
    if !ZONE_THEFT_BAN.load(Ordering::Acquire) || !unsafe { is_local_player_id(base, player_id) } {
        return None;
    }
    let locks = unsafe { zone_locks_of(base, player_id) };
    (locks != 0).then(|| unsafe { FlagGuard::hold(locks + NO_THEFT_BYTE.0, NO_THEFT_BYTE.1, true) })
}

extern "C" fn hook_update_zone_locks(locks: usize) {
    let base = BASE.load(Ordering::Acquire);
    let player = unsafe { local_player_ped(base) };
    if player != 0 {
        let player_id: u32 = unsafe { rd(player + ENTITY_ID_OFF) };
        if unsafe { zone_locks_of(base, player_id) } == locks {
            ZONE_THEFT_BAN.store(false, Ordering::Release);
            if FREE_COMBAT_ON.load(Ordering::Relaxed) {
                unsafe { clear_player_combat_restrictions(base) };
            } else {
                unsafe { weapon_select::restore(base, player_id) };
            }
            if RESET_KARMA_POSITIVE_ON.load(Ordering::Relaxed) && !KARMA_RESET_APPLIED.load(Ordering::Acquire) {
                let _ = reset_relationship_and_reputation_to_max();
            }
        }
    }
    let original: extern "C" fn(usize) = unsafe { std::mem::transmute(ORIG_UPDATE_ZONE_LOCKS.load(Ordering::Acquire)) };
    original(locks);
}

extern "C" fn hook_volumelock_accumulate(ctx: usize, volume: usize) -> u8 {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let steal_on = STEAL_ANY_CAR_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !steal_on && !stage_on {
        let o: extern "C" fn(usize, usize) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_ACCUM.load(Ordering::Acquire)) };
        return o(ctx, volume);
    }
    let orig: extern "C" fn(usize, usize) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_ACCUM.load(Ordering::Acquire)) };
    let ret = orig(ctx, volume);
    if ctx == 0 {
        return ret;
    }
    unsafe {
        let mask_ptr: usize = rd(ctx + 0x10);
        if mask_ptr != 0 {
            let raw = [rd::<u32>(mask_ptr), rd::<u32>(mask_ptr + 4), rd::<u32>(mask_ptr + 8)];
            if raw[0] & NO_THEFT_BIT != 0 {
                ZONE_THEFT_BAN.store(true, Ordering::Release);
            }
            if raw != [0, 0, 0] {
                let mut cleaned = if combat_on && LIFT_CALM_ZONES.load(Ordering::Relaxed) && is_calm_zone_mask(raw) {
                    [0, 0, 0]
                } else if combat_on {
                    [raw[0] & !lock_mask(0), raw[1] & !lock_mask(1), raw[2] & !lock_mask(2)]
                } else if steal_on {
                    [
                        raw[0] & !VEHICLE_THEFT_VOLUMELOCK_MASK[0],
                        raw[1] & !VEHICLE_THEFT_VOLUMELOCK_MASK[1],
                        raw[2] & !VEHICLE_THEFT_VOLUMELOCK_MASK[2],
                    ]
                } else {
                    raw
                };
                if stage_on {
                    cleaned[0] &= !CLUB_STAGE_VOLUMELOCK_MASK[0];
                    cleaned[1] &= !CLUB_STAGE_VOLUMELOCK_MASK[1];
                    cleaned[2] &= !CLUB_STAGE_VOLUMELOCK_MASK[2];
                }
                let key = raw[0] ^ raw[1].rotate_left(7) ^ raw[2].rotate_left(13);
                if cleaned != raw {
                    wr(mask_ptr, cleaned[0]);
                    wr(mask_ptr + 4, cleaned[1]);
                    wr(mask_ptr + 8, cleaned[2]);
                    log_once(
                        27,
                        key,
                        format_args!(
                            "stripped player VolumeLock mask [{:#010x}, {:#010x}, {:#010x}] -> [{:#010x}, {:#010x}, {:#010x}]",
                            raw[0], raw[1], raw[2], cleaned[0], cleaned[1], cleaned[2]
                        ),
                    );
                } else {
                    log_once(
                        28,
                        key,
                        format_args!(
                            "active non-combat player VolumeLock mask [{:#010x}, {:#010x}, {:#010x}]",
                            raw[0], raw[1], raw[2]
                        ),
                    );
                }
            }
        }
    }
    ret
}

extern "C" fn hook_volumelock_spatial(pos: usize, bit: u32) -> u8 {
    let combat_on = FREE_COMBAT_ON.load(Ordering::Relaxed);
    let steal_on = STEAL_ANY_CAR_ON.load(Ordering::Relaxed);
    let stage_on = mod_settings::club_stage_unlock_active();
    if !combat_on && !steal_on && !stage_on {
        let o: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_SPATIAL.load(Ordering::Acquire)) };
        return o(pos, bit);
    }
    let orig: extern "C" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(ORIG_VOLUMELOCK_SPATIAL.load(Ordering::Acquire)) };
    let res = orig(pos, bit);
    if res == 0 {
        return 0;
    }
    let base = BASE.load(Ordering::Acquire);
    if unsafe { pos_near_local_player(base, pos) } {
        if (combat_on && is_combat_volumelock_bit(bit))
            || (steal_on && is_vehicle_theft_volumelock_bit(bit))
            || (stage_on && is_club_stage_volumelock_bit(bit))
        {
            log_once(29, bit, format_args!("bypassed spatial VolumeLock bit {bit:#x} near player"));
            return 0;
        }
        if combat_on && calm_zone_at(pos) {
            log_once(29, bit | 0x1000, format_args!("lifted calm-zone spatial VolumeLock bit {bit:#x} near player"));
            return 0;
        }
    }
    res
}

extern "C" fn hook_zone_combat_block(player: usize, target: usize) -> u32 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize) -> u32 =
            unsafe { std::mem::transmute(ORIG_ZONE_COMBAT_BLOCK.load(Ordering::Acquire)) };
        return o(player, target);
    }
    let orig: extern "C" fn(usize, usize) -> u32 = unsafe { std::mem::transmute(ORIG_ZONE_COMBAT_BLOCK.load(Ordering::Acquire)) };
    let reason = orig(player, target);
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
        && unsafe { is_essential_ped(base, player, target) }
    {
        return reason;
    }
    log_once(35, reason, format_args!("bypassed ZoneCombatBlock reason {reason:#x} (no-violence / zone boundary) for player"));
    0
}

extern "C" fn hook_is_target_in_no_combat_zone(attacker: usize, target: usize, pos: usize) -> u8 {
    if !FREE_COMBAT_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, usize, usize) -> u8 =
            unsafe { std::mem::transmute(ORIG_IS_TARGET_IN_NO_COMBAT_ZONE.load(Ordering::Acquire)) };
        return o(attacker, target, pos);
    }
    let orig: extern "C" fn(usize, usize, usize) -> u8 =
        unsafe { std::mem::transmute(ORIG_IS_TARGET_IN_NO_COMBAT_ZONE.load(Ordering::Acquire)) };
    let res = orig(attacker, target, pos);
    if res == 0 || attacker == 0 {
        return res;
    }
    let base = BASE.load(Ordering::Acquire);
    let attacker_id: u32 = unsafe { rd(attacker + ENTITY_ID_OFF) };
    if !unsafe { is_local_player_id(base, attacker_id) } {
        return res;
    }
    if target != 0
        && unsafe { rd::<u8>(target + ENTITY_TYPE_OFF) } == ENTITY_TYPE_PED
        && unsafe { is_essential_ped(base, attacker, target) }
    {
        return res;
    }
    let key = if target != 0 { unsafe { rd::<u32>(target + ENTITY_ID_OFF) & 0x1ffff } } else { 0 };
    log_once(59, key, format_args!("bypassed IsTargetInNoCombatZone for player (target_key={key:#x})"));
    0
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 7] = [
        (
            "VolumeLock_CheckMaskAtPos",
            VOLUMELOCK_CHECK_MASK_RVA,
            &VOLUMELOCK_CHECK_MASK_ENTRY,
            hook_volumelock_check_mask as *const (),
            &ORIG_VOLUMELOCK_MASK,
        ),
        (
            "VolumeLock_CheckBitAtPos",
            VOLUMELOCK_CHECK_BIT_RVA,
            &VOLUMELOCK_CHECK_BIT_ENTRY,
            hook_volumelock_check_bit as *const (),
            &ORIG_VOLUMELOCK_BIT,
        ),
        (
            "VolumeLock_AccumulateForPlayer",
            VOLUMELOCK_ACCUMULATE_RVA,
            &VOLUMELOCK_ACCUMULATE_ENTRY,
            hook_volumelock_accumulate as *const (),
            &ORIG_VOLUMELOCK_ACCUM,
        ),
        (
            "UpdateZoneLocks",
            UPDATE_ZONE_LOCKS_RVA,
            &UPDATE_ZONE_LOCKS_ENTRY,
            hook_update_zone_locks as *const (),
            &ORIG_UPDATE_ZONE_LOCKS,
        ),
        (
            "VolumeLock_Spatial",
            VOLUMELOCK_SPATIAL_RVA,
            &VOLUMELOCK_SPATIAL_ENTRY,
            hook_volumelock_spatial as *const (),
            &ORIG_VOLUMELOCK_SPATIAL,
        ),
        (
            "ZoneCombatBlock",
            ZONE_COMBAT_BLOCK_RVA,
            &ZONE_COMBAT_BLOCK_ENTRY,
            hook_zone_combat_block as *const (),
            &ORIG_ZONE_COMBAT_BLOCK,
        ),
        (
            "IsTargetInNoCombatZone",
            IS_TARGET_IN_NO_COMBAT_ZONE_RVA,
            &IS_TARGET_IN_NO_COMBAT_ZONE_ENTRY,
            hook_is_target_in_no_combat_zone as *const (),
            &ORIG_IS_TARGET_IN_NO_COMBAT_ZONE,
        ),
    ];
    let placed = place_all(base, &hooks);
    PATCHES_READY.store(true, Ordering::Release);
    apply_patches();
    placed
}
