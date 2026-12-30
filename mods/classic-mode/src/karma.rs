//! Reputation and the relationship between Jason and Lucia.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::game::{BASE, Hook, Placed, log_once, place_all, rd, wr};
use crate::{FREE_KARMA_ON, RESET_KARMA_POSITIVE_ON};

const G_TEMPERAMENT_MGR_RVA: usize = 0x0a94_b7a8;
const G_TUNABLE_CTX_RVA: usize = 0x0aae_3b70;
const TEMP_APPLY_EVENT_RVA: usize = 0x0284_8910;

const TEMP_APPLY_EVENT_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x58, 0x01, 0x00, 0x00];
const TEMP_LOOKUP_CFG_RVA: usize = 0x0284_8630;
const TEMP_GET_TIER_RVA: usize = 0x051c_cc70;
const TEMP_ADJUST_DELTA_RVA: usize = 0x0284_8cb0;
const TEMP_FIND_ENTRY_RVA: usize = 0x01b3_6c20;
const REL_APPLY_EVENT_RVA: usize = 0x0285_2070;

const REL_APPLY_EVENT_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00];
const REL_APPLY_EVENT2_RVA: usize = 0x0285_2360;

const REL_APPLY_EVENT2_ENTRY: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xe8, 0x00, 0x00, 0x00];
const REL_SET_SCORE_RVA: usize = 0x0285_1bd0;
const REL_SET_SCORE_ENTRY: [u8; 12] = [0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00];
const REL_BREAK_RVA: usize = 0x0285_1f70;
const REL_BREAK_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00];
const REL_LOCK_RVA: usize = 0x0285_2000;
const REL_LOCK_ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x81, 0xec, 0xd8, 0x00, 0x00, 0x00];
const REL_GET_PHASE2_THRESHOLD_RVA: usize = 0x0285_1ee0;
const TEMP_SAVE_LOAD_RVA: usize = 0x0285_2bc0;

const TEMP_SAVE_LOAD_ENTRY: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x58];
const TUNABLE_HASH_RVA: usize = 0x01db_e9c0;
const TUNABLE_SALT_RVA: usize = 0x0001_9da0;
const TUNABLE_GET_I32_RVA: usize = 0x051c_ce80;
const TUNABLE_GET_F32_RVA: usize = 0x019b_ce10;
const TEMP_TUNABLE_NS: u32 = 0xb3d8_d3f0;
const TEMP_MAX_VALUE_HASH: u32 = 0x8c3c_a0d0;
const REL_TUNABLE_NS: u32 = 0xab13_47a3;
const REL_DROP_TIER_HASH: u32 = 0x9745_2f44;
const REL_RAISE_TIER_HASH: u32 = 0x3946_5b8f;
const MGR_CONFIG_OFF: usize = 0x140;
const MGR_TEMP_BUCKETS_COUNT_OFF: usize = 0x148;
const MGR_TEMP_BUCKETS_PTR_OFF: usize = 0x150;
const MGR_REL_SCORE_OFF: usize = 0x17c;
const MGR_REL_JASON_METER_OFF: usize = 0x180;
const MGR_REL_LUCIA_METER_OFF: usize = 0x184;
const MGR_REL_MAX_OFF: usize = 0x188;
const MGR_REL_MIN_OFF: usize = 0x18c;
const MGR_REL_BROKEN_OFF: usize = 0x190;
const MGR_REL_LOCKED_OFF: usize = 0x191;
const CFG_TEMP_MAX_OFF: usize = 0x24;
const CFG_REL_BUCKETS_COUNT_OFF: usize = 0x78;
const CFG_REL_BUCKETS_PTR_OFF: usize = 0x80;
const TEMP_MODE_OFF: usize = 0x140;
const TEMP_VALUE_OFF: usize = 0x144;
const TEMP_STATE_OFF: usize = 0x148;
const TEMP_LOCKED_OFF: usize = 0x14d;
const TEMP_STATE_IRREDEEMABLE: i32 = 3;
const REL_SCORE_MAX: i32 = 100;

pub static KARMA_RESET_APPLIED: AtomicBool = AtomicBool::new(false);
static ORIG_TEMP_APPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_REL_APPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_REL_APPLY2: AtomicUsize = AtomicUsize::new(0);
static ORIG_REL_SET_SCORE: AtomicUsize = AtomicUsize::new(0);
static ORIG_REL_BREAK: AtomicUsize = AtomicUsize::new(0);
static ORIG_REL_LOCK: AtomicUsize = AtomicUsize::new(0);
static ORIG_TEMP_SAVE_LOAD: AtomicUsize = AtomicUsize::new(0);

unsafe fn temperament_signed_delta(base: usize, entry: usize, event_hash: u32, raw_delta: f32) -> Option<f32> {
    let mgr: usize = unsafe { rd(base + G_TEMPERAMENT_MGR_RVA) };
    if mgr == 0 {
        return None;
    }
    let cfg: usize = unsafe { rd(mgr + MGR_CONFIG_OFF) };
    if cfg == 0 {
        return None;
    }
    let count: u32 = unsafe { rd(cfg) };
    let table: usize = unsafe { rd(cfg + 8) };
    let mode: u32 = unsafe { rd(entry + TEMP_MODE_OFF) };

    let lookup_cfg: extern "C" fn(u32, usize, u32, u32) -> usize = unsafe { std::mem::transmute(base + TEMP_LOOKUP_CFG_RVA) };
    let ev_cfg = lookup_cfg(count, table, mode, event_hash);
    if ev_cfg == 0 {
        return None;
    }
    let cur_val: f32 = unsafe { rd(entry + TEMP_VALUE_OFF) };
    let get_tier: extern "C" fn(f32) -> i32 = unsafe { std::mem::transmute(base + TEMP_GET_TIER_RVA) };
    let tier = get_tier(cur_val);
    let flags: u32 = unsafe { rd(ev_cfg + 0x10) };

    let adjust_delta: extern "C" fn(usize, f32, u32, i32) -> f32 = unsafe { std::mem::transmute(base + TEMP_ADJUST_DELTA_RVA) };
    Some(adjust_delta(entry, raw_delta, flags, tier))
}

extern "C" fn hook_temp_apply_event(entry: usize, event_hash: u32, delta: f32) {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(usize, u32, f32) = unsafe { std::mem::transmute(ORIG_TEMP_APPLY.load(Ordering::Acquire)) };
        return o(entry, event_hash, delta);
    }
    let base = BASE.load(Ordering::Acquire);
    if entry != 0 {
        unsafe {
            if rd::<i32>(entry + TEMP_STATE_OFF) == TEMP_STATE_IRREDEEMABLE {
                wr::<i32>(entry + TEMP_STATE_OFF, 0);
            }
            let signed = temperament_signed_delta(base, entry, event_hash, delta).unwrap_or(delta);
            if signed < 0.0 {
                log_once(
                    1,
                    event_hash,
                    format_args!("blocked negative reputation event {event_hash:#010x} (raw={delta:.2}, adj={signed:.2})"),
                );
                return;
            }
        }
    }

    let before = if entry != 0 { unsafe { rd::<f32>(entry + TEMP_VALUE_OFF) } } else { 0.0 };
    let orig: extern "C" fn(usize, u32, f32) = unsafe { std::mem::transmute(ORIG_TEMP_APPLY.load(Ordering::Acquire)) };
    orig(entry, event_hash, delta);

    if entry != 0 {
        unsafe {
            let after = rd::<f32>(entry + TEMP_VALUE_OFF);
            if after < before {
                wr::<f32>(entry + TEMP_VALUE_OFF, before);
            }
            if rd::<i32>(entry + TEMP_STATE_OFF) == TEMP_STATE_IRREDEEMABLE {
                wr::<i32>(entry + TEMP_STATE_OFF, 0);
            }
        }
    }
}

unsafe fn relationship_event_delta(base: usize, event_hash: u32) -> Option<i32> {
    let mgr: usize = unsafe { rd(base + G_TEMPERAMENT_MGR_RVA) };
    if mgr == 0 {
        return None;
    }
    let cfg: usize = unsafe { rd(mgr + MGR_CONFIG_OFF) };
    if cfg == 0 {
        return None;
    }
    let bucket_count: u32 = unsafe { rd(cfg + CFG_REL_BUCKETS_COUNT_OFF) };
    let buckets_ptr: usize = unsafe { rd(cfg + CFG_REL_BUCKETS_PTR_OFF) };
    if bucket_count == 0 || buckets_ptr == 0 {
        return None;
    }
    let mask = bucket_count.wrapping_sub(1);
    let h_lo = (event_hash & 0x7f) as u8;
    let mut b = (event_hash >> 7) & mask;
    let mut default_delta: Option<i32> = None;

    for _ in 0..bucket_count.min(4096) {
        let bucket = buckets_ptr + (b as usize) * 0x150;
        let mut saw_empty = false;
        for slot in 0..16usize {
            let ctrl: u8 = unsafe { rd(bucket + slot) };
            if ctrl == h_lo {
                let entry = bucket + 0x10 + slot * 20;
                if unsafe { rd::<u32>(entry) } == event_hash {
                    default_delta = Some(unsafe { rd::<i32>(entry + 4) });
                    break;
                }
            }
            if (ctrl & 0x80) != 0 {
                saw_empty = true;
            }
        }
        if default_delta.is_some() || saw_empty {
            break;
        }
        b = b.wrapping_add(1) & mask;
    }

    let def = default_delta?;
    let tunable_ctx: usize = unsafe { rd(base + G_TUNABLE_CTX_RVA) };
    if tunable_ctx == 0 {
        return Some(def);
    }
    let hash_fn: extern "C" fn(u32, u32) -> u32 = unsafe { std::mem::transmute(base + TUNABLE_HASH_RVA) };
    let salt_fn: extern "C" fn(u32, *mut u32) = unsafe { std::mem::transmute(base + TUNABLE_SALT_RVA) };
    let get_i32: extern "C" fn(u32, i32) -> i32 = unsafe { std::mem::transmute(base + TUNABLE_GET_I32_RVA) };

    let key_base = hash_fn(REL_TUNABLE_NS, event_hash);
    let ctx_id: u32 = unsafe { rd(tunable_ctx + 0x40) };
    let mut salt: u32 = 0;
    salt_fn(ctx_id, &mut salt);
    Some(get_i32(key_base.wrapping_add(salt), def))
}

unsafe fn current_rel_score(base: usize) -> Option<(usize, i32)> {
    let mgr: usize = unsafe { rd(base + G_TEMPERAMENT_MGR_RVA) };
    if mgr == 0 { None } else { Some((mgr, unsafe { rd(mgr + MGR_REL_SCORE_OFF) })) }
}

extern "C" fn hook_rel_apply_event(event_hash: u32) {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(u32) = unsafe { std::mem::transmute(ORIG_REL_APPLY.load(Ordering::Acquire)) };
        return o(event_hash);
    }
    let base = BASE.load(Ordering::Acquire);
    if let Some(delta) = unsafe { relationship_event_delta(base, event_hash) } {
        if delta < 0 {
            log_once(2, event_hash, format_args!("blocked negative Relationship event {event_hash:#010x} (delta={delta})"));
            return;
        }
    }
    let before = unsafe { current_rel_score(base) };
    let orig: extern "C" fn(u32) = unsafe { std::mem::transmute(ORIG_REL_APPLY.load(Ordering::Acquire)) };
    orig(event_hash);
    if let Some((mgr, old_score)) = before {
        unsafe {
            let after: i32 = rd(mgr + MGR_REL_SCORE_OFF);
            if after < old_score {
                wr(mgr + MGR_REL_SCORE_OFF, old_score);
            }
        }
    }
}

extern "C" fn hook_rel_apply_event2(event_hash: u32, sub_hash: u32) {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(u32, u32) = unsafe { std::mem::transmute(ORIG_REL_APPLY2.load(Ordering::Acquire)) };
        return o(event_hash, sub_hash);
    }
    let base = BASE.load(Ordering::Acquire);
    if event_hash == REL_DROP_TIER_HASH {
        log_once(3, event_hash, format_args!("blocked Relationship tier drop ({event_hash:#010x}, sub={sub_hash:#010x})"));
        return;
    }
    if event_hash != REL_RAISE_TIER_HASH {
        if let Some(delta) = unsafe { relationship_event_delta(base, event_hash) } {
            if delta < 0 {
                log_once(
                    3,
                    event_hash,
                    format_args!("blocked negative Relationship event2 {event_hash:#010x} (sub={sub_hash:#010x}, delta={delta})"),
                );
                return;
            }
        }
    }
    let before = unsafe { current_rel_score(base) };
    let orig: extern "C" fn(u32, u32) = unsafe { std::mem::transmute(ORIG_REL_APPLY2.load(Ordering::Acquire)) };
    orig(event_hash, sub_hash);
    if let Some((mgr, old_score)) = before {
        unsafe {
            let after: i32 = rd(mgr + MGR_REL_SCORE_OFF);
            if after < old_score {
                wr(mgr + MGR_REL_SCORE_OFF, old_score);
            }
        }
    }
}

extern "C" fn hook_rel_set_score(score: i32, reason_hash: u32) {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn(i32, u32) = unsafe { std::mem::transmute(ORIG_REL_SET_SCORE.load(Ordering::Acquire)) };
        return o(score, reason_hash);
    }
    let base = BASE.load(Ordering::Acquire);
    if let Some((_, cur)) = unsafe { current_rel_score(base) } {
        if cur > 0 && score < cur {
            log_once(
                4,
                reason_hash,
                format_args!("blocked Relationship score drop {cur} -> {score} (reason={reason_hash:#010x})"),
            );
            return;
        }
    }
    let orig: extern "C" fn(i32, u32) = unsafe { std::mem::transmute(ORIG_REL_SET_SCORE.load(Ordering::Acquire)) };
    orig(score, reason_hash);
}

extern "C" fn hook_rel_break() {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn() = unsafe { std::mem::transmute(ORIG_REL_BREAK.load(Ordering::Acquire)) };
        return o();
    }
    log_once(5, 0, format_args!("blocked permanent Relationship breakdown"));
}

extern "C" fn hook_rel_lock() {
    if !FREE_KARMA_ON.load(Ordering::Relaxed) {
        let o: extern "C" fn() = unsafe { std::mem::transmute(ORIG_REL_LOCK.load(Ordering::Acquire)) };
        return o();
    }
    log_once(5, 1, format_args!("blocked permanent Relationship lock"));
}

unsafe fn resolve_max_temperament(base: usize, mgr: usize) -> f32 {
    let cfg: usize = unsafe { rd(mgr + MGR_CONFIG_OFF) };
    let default_max = if cfg != 0 { unsafe { rd::<f32>(cfg + CFG_TEMP_MAX_OFF) } } else { 100.0 };
    let mut max_val = default_max;
    let tunable_ctx: usize = unsafe { rd(base + G_TUNABLE_CTX_RVA) };
    if tunable_ctx != 0 {
        let hash_fn: extern "C" fn(u32, u32) -> u32 = unsafe { std::mem::transmute(base + TUNABLE_HASH_RVA) };
        let salt_fn: extern "C" fn(u32, *mut u32) = unsafe { std::mem::transmute(base + TUNABLE_SALT_RVA) };
        let get_f32: extern "C" fn(u32, f32) -> f32 = unsafe { std::mem::transmute(base + TUNABLE_GET_F32_RVA) };
        let key_base = hash_fn(TEMP_TUNABLE_NS, TEMP_MAX_VALUE_HASH);
        let ctx_id: u32 = unsafe { rd(tunable_ctx + 0x40) };
        let mut salt: u32 = 0;
        salt_fn(ctx_id, &mut salt);
        max_val = get_f32(key_base.wrapping_add(salt), default_max);
    }
    if !max_val.is_finite() || max_val <= 0.0 { 100.0 } else { max_val }
}

pub fn reset_relationship_and_reputation_to_max() -> Option<(i32, usize, f32)> {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return None;
    }
    unsafe {
        let mgr: usize = rd(base + G_TEMPERAMENT_MGR_RVA);
        if mgr == 0 {
            return None;
        }
        let old_score: i32 = rd(mgr + MGR_REL_SCORE_OFF);
        let old_broken: u8 = rd(mgr + MGR_REL_BROKEN_OFF);
        let old_locked: u8 = rd(mgr + MGR_REL_LOCKED_OFF);
        wr::<u8>(mgr + MGR_REL_BROKEN_OFF, 0);
        wr::<u8>(mgr + MGR_REL_LOCKED_OFF, 0);
        if rd::<i32>(mgr + MGR_REL_MAX_OFF) < REL_SCORE_MAX {
            wr::<i32>(mgr + MGR_REL_MAX_OFF, REL_SCORE_MAX);
        }
        if rd::<i32>(mgr + MGR_REL_MIN_OFF) > 0 {
            wr::<i32>(mgr + MGR_REL_MIN_OFF, 0);
        }
        let orig_set = ORIG_REL_SET_SCORE.load(Ordering::Acquire);
        if orig_set != 0 {
            let set_fn: extern "C" fn(i32, u32) = std::mem::transmute(orig_set);
            set_fn(REL_SCORE_MAX, 0);
        } else {
            wr::<i32>(mgr + MGR_REL_SCORE_OFF, REL_SCORE_MAX);
        }
        let get_thresh: extern "C" fn() -> i32 = std::mem::transmute(base + REL_GET_PHASE2_THRESHOLD_RVA);
        let thresh = get_thresh();
        if thresh > 0 {
            if rd::<i32>(mgr + MGR_REL_JASON_METER_OFF) < thresh {
                wr::<i32>(mgr + MGR_REL_JASON_METER_OFF, thresh);
            }
            if rd::<i32>(mgr + MGR_REL_LUCIA_METER_OFF) < thresh {
                wr::<i32>(mgr + MGR_REL_LUCIA_METER_OFF, thresh);
            }
        }

        let max_temp = resolve_max_temperament(base, mgr);
        let bucket_count: u32 = rd(mgr + MGR_TEMP_BUCKETS_COUNT_OFF);
        let buckets_ptr: usize = rd(mgr + MGR_TEMP_BUCKETS_PTR_OFF);
        let mut updated = 0usize;
        if buckets_ptr != 0 && bucket_count > 0 {
            for b in 0..bucket_count.min(4096) as usize {
                let bucket = buckets_ptr + b * 0x1710;
                for slot in 0..16usize {
                    let ctrl: u8 = rd(bucket + slot);
                    if (ctrl & 0x80) == 0 {
                        let slot_ptr = bucket + 0x10 + slot * 0x170;
                        let char_hash: u32 = rd(slot_ptr);
                        let entry = slot_ptr + 0x08;
                        let old_val: f32 = rd(entry + TEMP_VALUE_OFF);
                        let old_state: i32 = rd(entry + TEMP_STATE_OFF);
                        wr::<f32>(entry + TEMP_VALUE_OFF, max_temp);
                        wr::<i32>(entry + TEMP_STATE_OFF, 0);
                        wr::<u8>(entry + TEMP_LOCKED_OFF, 0);
                        updated += 1;
                        tracing::info!(
                            "classic-mode: reset reputation for {char_hash:#010x}: {old_val:.1} -> {max_temp:.1} (state {old_state} -> 0)"
                        );
                    }
                }
            }
        }
        KARMA_RESET_APPLIED.store(true, Ordering::Release);
        let new_score: i32 = rd(mgr + MGR_REL_SCORE_OFF);
        tracing::info!(
            "classic-mode: reset Relationship & Reputation to positive max (rel {old_score} -> {new_score}, broken {old_broken}->0, locked {old_locked}->0, chars={updated}, max_temp={max_temp:.1})"
        );
        Some((old_score, updated, max_temp))
    }
}

extern "C" fn hook_temp_save_load(save_data: usize) {
    let free_karma = FREE_KARMA_ON.load(Ordering::Relaxed);
    let reset_pos = RESET_KARMA_POSITIVE_ON.load(Ordering::Relaxed);
    if !free_karma && !reset_pos {
        let o: extern "C" fn(usize) = unsafe { std::mem::transmute(ORIG_TEMP_SAVE_LOAD.load(Ordering::Acquire)) };
        return o(save_data);
    }
    let orig: extern "C" fn(usize) = unsafe { std::mem::transmute(ORIG_TEMP_SAVE_LOAD.load(Ordering::Acquire)) };
    orig(save_data);

    if reset_pos {
        let _ = reset_relationship_and_reputation_to_max();
        return;
    }

    let base = BASE.load(Ordering::Acquire);
    unsafe {
        let mgr: usize = rd(base + G_TEMPERAMENT_MGR_RVA);
        if mgr != 0 {
            let broken = rd::<u8>(mgr + MGR_REL_BROKEN_OFF) != 0;
            let locked = rd::<u8>(mgr + MGR_REL_LOCKED_OFF) != 0;
            if broken || locked {
                wr::<u8>(mgr + MGR_REL_BROKEN_OFF, 0);
                wr::<u8>(mgr + MGR_REL_LOCKED_OFF, 0);
                if rd::<i32>(mgr + MGR_REL_MAX_OFF) < REL_SCORE_MAX {
                    wr::<i32>(mgr + MGR_REL_MAX_OFF, REL_SCORE_MAX);
                }
                let cur: i32 = rd(mgr + MGR_REL_SCORE_OFF);
                if cur < 36 {
                    wr::<i32>(mgr + MGR_REL_SCORE_OFF, 36);
                }
                tracing::info!("classic-mode: cleared broken/locked Relationship flags on save load");
            }
        }
        if save_data != 0 {
            let count: u32 = rd(save_data + 0x0c);
            let entries: usize = rd(save_data + 0x10);
            if entries != 0 && count > 0 {
                let find_entry: extern "C" fn(u32) -> usize = std::mem::transmute(base + TEMP_FIND_ENTRY_RVA);
                for i in 0..count.min(16) as usize {
                    let char_hash: u32 = rd(entries + i * 0x20);
                    let entry = find_entry(char_hash);
                    if entry != 0 {
                        let old_val: f32 = rd(entry + TEMP_VALUE_OFF);
                        let old_state: i32 = rd(entry + TEMP_STATE_OFF);
                        let mut changed = false;
                        if old_state == TEMP_STATE_IRREDEEMABLE {
                            wr::<i32>(entry + TEMP_STATE_OFF, 0);
                            wr::<u8>(entry + TEMP_LOCKED_OFF, 0);
                            changed = true;
                        }
                        if old_val < 0.0 {
                            wr::<f32>(entry + TEMP_VALUE_OFF, 0.0);
                            changed = true;
                        }
                        if changed {
                            tracing::info!(
                                "classic-mode: healed loaded reputation for {char_hash:#010x} (val {old_val:.1} -> >=0.0, state {old_state} -> 0)"
                            );
                        }
                    }
                }
            }
        }
    }
}

pub fn install(base: usize) -> Placed {
    let hooks: [Hook; 7] = [
        ("Temp_ApplyEvent", TEMP_APPLY_EVENT_RVA, &TEMP_APPLY_EVENT_ENTRY, hook_temp_apply_event as *const (), &ORIG_TEMP_APPLY),
        ("Rel_ApplyEvent", REL_APPLY_EVENT_RVA, &REL_APPLY_EVENT_ENTRY, hook_rel_apply_event as *const (), &ORIG_REL_APPLY),
        ("Rel_ApplyEvent2", REL_APPLY_EVENT2_RVA, &REL_APPLY_EVENT2_ENTRY, hook_rel_apply_event2 as *const (), &ORIG_REL_APPLY2),
        ("Rel_SetScore", REL_SET_SCORE_RVA, &REL_SET_SCORE_ENTRY, hook_rel_set_score as *const (), &ORIG_REL_SET_SCORE),
        ("Rel_Break", REL_BREAK_RVA, &REL_BREAK_ENTRY, hook_rel_break as *const (), &ORIG_REL_BREAK),
        ("Rel_Lock", REL_LOCK_RVA, &REL_LOCK_ENTRY, hook_rel_lock as *const (), &ORIG_REL_LOCK),
        ("Temp_SaveLoad", TEMP_SAVE_LOAD_RVA, &TEMP_SAVE_LOAD_ENTRY, hook_temp_save_load as *const (), &ORIG_TEMP_SAVE_LOAD),
    ];
    place_all(base, &hooks)
}
