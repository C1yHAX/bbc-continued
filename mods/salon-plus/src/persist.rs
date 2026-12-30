use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::{detour, folders};

use crate::clothing::{
    BASE_VARIANT, SLOT_BEARD, SLOT_BEARDCOLOR, SLOT_BROWS, SLOT_BROWSCOLOR, SLOT_HAIR, SLOT_HAIRCOLOR, SLOT_LASHES,
    SLOT_LASHESCOLOR, SLOT_MAKEUP_LASHES_COLOR, Step, WornPiece, count_clothing_pieces, extract_clothing_map, is_grooming_slot,
    is_makeup_slot, is_nail_slot, item_def_exists, put_pieces_atomic, slot_label, target_peds_for_protag, worn,
};
use crate::rva::{
    ENTRY_REGISTER_PROMPT, ProtagSlot, RVA_REGISTER_PROMPT, identify_protagonist, is_shop_menu_active, lookup_text, ms,
};
use crate::salon_catalog;

const TXT_REMOVE_MAKEUP: u32 = 0xF8C0_D865;
const TXT_REMOVE_POLISH: u32 = 0xEF36_4213;
const TXT_GET_DRESSED_1: u32 = 0x5975_8D8D;
const TXT_GET_DRESSED_2: u32 = 0x4C69_8EA3;
const TXT_SLEEP_1: u32 = 0x0778_2097;
const TXT_SLEEP_2: u32 = 0xFF0D_FD7B;
const TXT_SHOWER_1: u32 = 0x0964_EB17;
const TXT_SHOWER_2: u32 = 0x5181_EBCA;
const TXT_FRESHEN_UP: u32 = 0x1E15_1D3C;
const TXT_MIRROR: u32 = 0x2DF5_DFCD;

static RETAIN_ON: AtomicBool = AtomicBool::new(true);
static ORIG_REGISTER_PROMPT: AtomicUsize = AtomicUsize::new(0);
static LAST_REMOVE_MAKEUP_PROMPT_MS: AtomicU64 = AtomicU64::new(0);
static LAST_REMOVE_POLISH_PROMPT_MS: AtomicU64 = AtomicU64::new(0);
static LAST_GET_DRESSED_PROMPT_MS: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct ProtagPersist {
    saved_grooming: BTreeMap<u32, (u32, u32)>,
    last_worn: Vec<WornPiece>,
    last_cloth_map: BTreeMap<u32, (u32, u32)>,
    last_grooming_map: BTreeMap<u32, (u32, u32)>,
    last_cloth_count: usize,
    waiting_for_dressed: bool,
    next_restore_ms: u64,
    restore_attempts: u8,
    last_drift_sig: u64,
    pre_shop_grooming: BTreeMap<u32, (u32, u32)>,
    cloth_wiped_in_shop: bool,
    pending_in_shop_restore_ms: u64,
    ignore_save_until_ms: u64,
    capture_after_shop_until_ms: u64,
    was_in_shop_menu: bool,
    salon_visit: bool,
    last_in_shop_menu_ms: u64,
    last_preview_alive_ms: u64,
    last_preview_ped: usize,
    last_preview_cloth_map: BTreeMap<u32, (u32, u32)>,
    last_preview_grooming_map: BTreeMap<u32, (u32, u32)>,
    last_player_ped: usize,
}

struct PersistState {
    per_protag: [ProtagPersist; 4],
    seen_prompts: HashSet<(u32, u32)>,
    loaded_ini: bool,
}

static STATE: Mutex<Option<PersistState>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut PersistState) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(|| PersistState {
        per_protag: [ProtagPersist::default(), ProtagPersist::default(), ProtagPersist::default(), ProtagPersist::default()],
        seen_prompts: HashSet::new(),
        loaded_ini: false,
    });
    f(st)
}

pub fn set_retain_enabled(on: bool) {
    RETAIN_ON.store(on, Ordering::Release);
    save_ini();
}

pub fn is_retain_enabled() -> bool {
    RETAIN_ON.load(Ordering::Acquire)
}

fn ini_path() -> PathBuf {
    folders::root().join("salon-plus.ini")
}

pub fn load_ini() {
    let Ok(content) = fs::read_to_string(ini_path()) else {
        with_state(|st| st.loaded_ini = true);
        return;
    };
    with_state(|st| {
        st.loaded_ini = true;
        let mut cur_section = String::new();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                cur_section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if cur_section == "settings" {
                let on = matches!(val.to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes");
                if key == "retain" {
                    RETAIN_ON.store(on, Ordering::Release);
                } else if key == "all_salons" {
                    salon_catalog::set_all_salons_enabled(on);
                }
                continue;
            }
            let protag = match cur_section.as_str() {
                "lucia" => Some(ProtagSlot::Lucia),
                "mandy" => Some(ProtagSlot::Mandy),
                "vicky" => Some(ProtagSlot::Vicky),
                "jason" => Some(ProtagSlot::Jason),
                _ => None,
            };
            let Some(slot_id) = protag else { continue };
            let Ok(slot_hash) = u32::from_str_radix(key.trim_start_matches("0x"), 16) else {
                continue;
            };
            if !is_grooming_slot(slot_hash) {
                continue;
            }
            let (item_s, var_s) = val.split_once(':').unwrap_or((val, "44e21c90"));
            let Ok(item) = u32::from_str_radix(item_s.trim().trim_start_matches("0x"), 16) else {
                continue;
            };
            let var = u32::from_str_radix(var_s.trim().trim_start_matches("0x"), 16).unwrap_or(BASE_VARIANT);
            if item != 0 {
                st.per_protag[slot_id as usize].saved_grooming.insert(slot_hash, (item, var));
            }
        }
        let summary: Vec<String> = ProtagSlot::ALL
            .iter()
            .map(|&p| format!("{}={}", p.key_name(), st.per_protag[p as usize].saved_grooming.len()))
            .collect();
        tracing::info!(
            "ini: loaded salon-plus.ini (retain={}, all_salons={}, saved: {})",
            RETAIN_ON.load(Ordering::Relaxed),
            salon_catalog::is_all_salons_enabled(),
            summary.join(", ")
        );
    });
}

pub fn save_ini() {
    let text = with_state(|st| {
        let mut out = String::new();
        out.push_str("; Salon Plus configuration and saved salon hairstyle/makeup looks\n");
        out.push_str("[settings]\n");
        out.push_str(&format!("retain={}\n", if RETAIN_ON.load(Ordering::Acquire) { 1 } else { 0 }));
        out.push_str(&format!("all_salons={}\n", if salon_catalog::is_all_salons_enabled() { 1 } else { 0 }));
        for p in ProtagSlot::ALL {
            let map = &st.per_protag[p as usize].saved_grooming;
            if map.is_empty() {
                continue;
            }
            out.push_str(&format!("\n[{}]\n", p.key_name()));
            for (&slot_hash, &(item, var)) in map {
                out.push_str(&format!("0x{slot_hash:08x}=0x{item:08x}:0x{var:08x} ; {}\n", slot_label(slot_hash)));
            }
        }
        out
    });
    let _ = fs::write(ini_path(), text);
}

pub fn install_hooks(game_base: usize) {
    let hook = hook_register_prompt as *const () as usize;
    unsafe { detour::install("prompts", game_base + RVA_REGISTER_PROMPT, ENTRY_REGISTER_PROMPT, hook, &ORIG_REGISTER_PROMPT) };
}

unsafe extern "win64" fn hook_register_prompt(
    out_handle: usize,
    action_hash: u32,
    text_hash: u32,
    arg4: u64,
    flags: u64,
) -> usize {
    let now = ms();
    for h in [action_hash, text_hash] {
        match h {
            TXT_REMOVE_MAKEUP => LAST_REMOVE_MAKEUP_PROMPT_MS.store(now, Ordering::Release),
            TXT_REMOVE_POLISH => LAST_REMOVE_POLISH_PROMPT_MS.store(now, Ordering::Release),
            TXT_GET_DRESSED_1 | TXT_GET_DRESSED_2 => {
                LAST_GET_DRESSED_PROMPT_MS.store(now, Ordering::Release);
            }
            _ => {}
        }
    }

    let is_interesting_hash = [action_hash, text_hash].iter().any(|&h| {
        matches!(
            h,
            TXT_REMOVE_MAKEUP
                | TXT_REMOVE_POLISH
                | TXT_GET_DRESSED_1
                | TXT_GET_DRESSED_2
                | TXT_SLEEP_1
                | TXT_SLEEP_2
                | TXT_SHOWER_1
                | TXT_SHOWER_2
                | TXT_FRESHEN_UP
                | TXT_MIRROR
        )
    });
    let need_log = with_state(|st| st.seen_prompts.insert((action_hash, text_hash)));
    if need_log {
        let resolved = lookup_text(text_hash).or_else(|| lookup_text(action_hash)).unwrap_or_default();
        let low = resolved.to_ascii_lowercase();
        let interesting_text = low.contains("mirror")
            || low.contains("shower")
            || low.contains("freshen")
            || low.contains("dress")
            || low.contains("sleep")
            || low.contains("makeup")
            || low.contains("polish")
            || low.contains("hair")
            || low.contains("salon")
            || low.contains("barber")
            || low.contains("wardrobe");
        if is_interesting_hash || interesting_text {
            tracing::info!("prompt: action={action_hash:#010x} text={text_hash:#010x} '{resolved}' flags={flags:#x}");
        }
    }

    let orig = ORIG_REGISTER_PROMPT.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize, u32, u32, u64, u64) -> usize = unsafe { std::mem::transmute(orig) };
        unsafe { f(out_handle, action_hash, text_hash, arg4, flags) }
    } else {
        0
    }
}

fn extract_grooming_map(worn_list: &[WornPiece]) -> BTreeMap<u32, (u32, u32)> {
    let mut map = BTreeMap::new();
    for w in worn_list {
        if is_grooming_slot(w.slot) {
            map.insert(w.slot, (w.item, w.variant));
        }
    }
    map
}

fn compute_drift_sig(cur: &BTreeMap<u32, (u32, u32)>, saved: &BTreeMap<u32, (u32, u32)>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for (&slot, &(item, var)) in saved {
        let c = cur.get(&slot).copied().unwrap_or((0, 0));
        if c != (item, var) {
            h ^= (slot as u64) << 32 | (item as u64);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
            h ^= (c.0 as u64) << 32 | (c.1 as u64);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

fn build_restore_steps(
    cur_grooming: &BTreeMap<u32, (u32, u32)>,
    saved_grooming: &BTreeMap<u32, (u32, u32)>,
) -> (Vec<Step>, Vec<String>) {
    let mut steps = Vec::new();
    let mut changed_labels = Vec::new();
    let mut touched_slots = HashSet::new();

    for (&slot, &(saved_item, saved_var)) in saved_grooming {
        let cur = cur_grooming.get(&slot).copied();
        if cur == Some((saved_item, saved_var)) {
            continue;
        }
        if !item_def_exists(saved_item) {
            continue;
        }
        if let Some((cur_item, cur_var)) = cur {
            steps.push(Step { item: cur_item, variant: cur_var, add: false });
        }
        steps.push(Step { item: saved_item, variant: saved_var, add: true });
        touched_slots.insert(slot);
        changed_labels.push(format!("{}({:#010x}->{:#010x})", slot_label(slot), cur.map(|x| x.0).unwrap_or(0), saved_item));
    }

    for &(color_slot, strand_slot) in &[
        (SLOT_HAIRCOLOR, SLOT_HAIR),
        (SLOT_BROWSCOLOR, SLOT_BROWS),
        (SLOT_LASHESCOLOR, SLOT_LASHES),
        (SLOT_MAKEUP_LASHES_COLOR, SLOT_LASHES),
        (SLOT_BEARDCOLOR, SLOT_BEARD),
    ] {
        if touched_slots.contains(&color_slot) && !touched_slots.contains(&strand_slot) {
            if let Some(&(s_item, s_var)) = saved_grooming.get(&strand_slot).or_else(|| cur_grooming.get(&strand_slot)) {
                if s_item != 0 && item_def_exists(s_item) {
                    steps.push(Step { item: s_item, variant: s_var, add: true });
                    touched_slots.insert(strand_slot);
                }
            }
        }
    }

    (steps, changed_labels)
}

fn settled_salon_look(elapsed: u64, has_head: bool, repeated: bool) -> bool {
    elapsed >= 450 && has_head && repeated
}

pub fn tick_locked(ped: usize) {
    let now = ms();
    let in_shop_menu = is_shop_menu_active();
    let (in_salon, in_wardrobe) = salon_catalog::track_shop(in_shop_menu, now);
    let cur_worn = worn(ped);
    if cur_worn.is_empty() {
        return;
    }
    let item_ids: Vec<u32> = cur_worn.iter().map(|w| w.item).collect();
    let Some(protag) = identify_protagonist(ped, &item_ids) else {
        return;
    };

    if !in_shop_menu && salon_catalog::is_shop_menu_open() {
        salon_catalog::clear_shop_menu_open("UIApp inactive");
    }
    let cur_grooming = extract_grooming_map(&cur_worn);
    let cur_cloth_map = extract_clothing_map(&cur_worn);
    let cur_cloth_count = count_clothing_pieces(&cur_worn);

    let all_protag_peds = target_peds_for_protag(ped, protag);
    let any_preview_alive = all_protag_peds.len() > 1;
    let preview_targets: Vec<usize> =
        if in_wardrobe { all_protag_peds.into_iter().filter(|&tped| tped != ped).collect() } else { Vec::new() };
    let preview_ped = preview_targets.first().copied().unwrap_or(0);
    let preview_worn = if preview_ped != 0 { worn(preview_ped) } else { Vec::new() };
    let preview_grooming = extract_grooming_map(&preview_worn);
    let preview_cloth_map = extract_clothing_map(&preview_worn);

    let mut need_save_ini = false;
    let mut pending_steps: Vec<Step> = Vec::new();
    let mut pending_reason: Option<String> = None;
    let mut apply_to_preview_only = false;

    with_state(|st| {
        let pp = &mut st.per_protag[protag as usize];
        let ped_respawned = pp.last_player_ped != 0 && pp.last_player_ped != ped;
        if ped_respawned {
            salon_catalog::clear_shop_menu_open("player ped changed");
            pp.cloth_wiped_in_shop = false;
            pp.waiting_for_dressed = false;
            pp.capture_after_shop_until_ms = 0;
            pp.pending_in_shop_restore_ms = 0;
            pp.last_preview_ped = 0;
            pp.last_preview_alive_ms = 0;
            pp.last_preview_cloth_map.clear();
            pp.last_preview_grooming_map.clear();
            pp.restore_attempts = 0;
            pp.last_drift_sig = 0;
            pp.next_restore_ms = now.saturating_add(450);
            pp.was_in_shop_menu = false;
            pp.salon_visit = false;
            tracing::info!(
                "state [{}]: player ped changed ({:#x} -> {:#x}, save/load or respawn) -> preserving {} saved grooming piece(s)",
                protag.key_name(),
                pp.last_player_ped,
                ped,
                pp.saved_grooming.len()
            );
        }
        let cloth_changed = !ped_respawned && !pp.last_worn.is_empty() && cur_cloth_map != pp.last_cloth_map;
        let grooming_changed = !ped_respawned && !pp.last_worn.is_empty() && cur_grooming != pp.last_grooming_map;

        if !pp.last_worn.is_empty() && pp.last_worn != cur_worn {
            let mut added = Vec::new();
            let mut removed = Vec::new();
            for w in &cur_worn {
                if !pp.last_worn.contains(w) && is_grooming_slot(w.slot) {
                    added.push(format!("+{}({:#010x}:{:#010x})", slot_label(w.slot), w.item, w.variant));
                }
            }
            for w in &pp.last_worn {
                if !cur_worn.contains(w) && is_grooming_slot(w.slot) {
                    removed.push(format!("-{}({:#010x}:{:#010x})", slot_label(w.slot), w.item, w.variant));
                }
            }
            for (&sl, &(it, vr)) in &cur_cloth_map {
                if pp.last_cloth_map.get(&sl) != Some(&(it, vr)) {
                    added.push(format!("+Cloth({sl:#010x}:{it:#010x})"));
                }
            }
            for (&sl, &(it, vr)) in &pp.last_cloth_map {
                if cur_cloth_map.get(&sl) != Some(&(it, vr)) {
                    removed.push(format!("-Cloth({sl:#010x}:{it:#010x})"));
                }
            }
            if !added.is_empty() || !removed.is_empty() || cloth_changed || pp.last_cloth_count != cur_cloth_count {
                tracing::info!(
                    "diff [{}] shop={in_shop_menu} wardrobe={in_wardrobe} cloth={}->{}(chg={cloth_changed}) {} {}",
                    protag.key_name(),
                    pp.last_cloth_count,
                    cur_cloth_count,
                    removed.join(" "),
                    added.join(" ")
                );
            }
        }

        if in_shop_menu {
            pp.salon_visit = in_salon;
            if !pp.was_in_shop_menu {
                pp.pre_shop_grooming = cur_grooming.clone();
                pp.cloth_wiped_in_shop = false;
                pp.pending_in_shop_restore_ms = 0;
            }
            pp.last_in_shop_menu_ms = now;
        }
        let just_left_shop = pp.was_in_shop_menu && !in_shop_menu;
        if just_left_shop {
            pp.pending_in_shop_restore_ms = 0;
            pp.last_preview_ped = 0;
            pp.last_preview_alive_ms = now;
            pp.last_preview_cloth_map.clear();
            pp.last_preview_grooming_map.clear();
            if pp.cloth_wiped_in_shop {
                pp.capture_after_shop_until_ms = 0;
                pp.restore_attempts = 0;
                pp.next_restore_ms = now.saturating_add(1800);
            } else {
                pp.capture_after_shop_until_ms = now.saturating_add(5000);
            }
        }
        if any_preview_alive {
            pp.last_preview_alive_ms = now;
        }
        let preview_exit_settling = !in_shop_menu
            && (any_preview_alive || (pp.last_preview_alive_ms != 0 && now.saturating_sub(pp.last_preview_alive_ms) < 1800));
        let in_capture_window = !in_shop_menu && now <= pp.capture_after_shop_until_ms;
        let recently_in_shop = in_shop_menu
            || preview_exit_settling
            || in_capture_window
            || (!pp.cloth_wiped_in_shop && now.saturating_sub(pp.last_in_shop_menu_ms) < 2500)
            || now.saturating_sub(salon_catalog::last_salon_activity_ms()) < 4000
            || (!pp.cloth_wiped_in_shop && now.saturating_sub(salon_catalog::last_shop_exit_ms()) < 2500);
        pp.was_in_shop_menu = in_shop_menu;

        if in_wardrobe && !ped_respawned {
            let same_preview = preview_ped != 0 && preview_ped == pp.last_preview_ped && !pp.last_preview_grooming_map.is_empty();
            let preview_cloth_changed = same_preview && preview_cloth_map != pp.last_preview_cloth_map;
            let preview_grooming_changed = same_preview && preview_grooming != pp.last_preview_grooming_map;

            if (cloth_changed || preview_cloth_changed) && RETAIN_ON.load(Ordering::Acquire) && !pp.saved_grooming.is_empty() {
                pp.cloth_wiped_in_shop = true;
                pp.pending_in_shop_restore_ms = now.saturating_add(220);
                pp.restore_attempts = 0;
                if cloth_changed {
                    tracing::info!(
                        "wardrobe [{}]: clothing changed -> protecting {} saved grooming piece(s) (preview-only)",
                        protag.key_name(),
                        pp.saved_grooming.len()
                    );
                }
            } else if preview_grooming_changed
                && !preview_cloth_changed
                && !cloth_changed
                && pp.pending_in_shop_restore_ms == 0
                && now >= pp.ignore_save_until_ms
                && !preview_grooming.is_empty()
            {
                pp.saved_grooming = preview_grooming.clone();
                pp.cloth_wiped_in_shop = true;
                pp.waiting_for_dressed = false;
                pp.restore_attempts = 0;
                need_save_ini = true;
                tracing::info!(
                    "save [{}]: instant Body Studio save from preview ({} grooming piece(s))",
                    protag.key_name(),
                    pp.saved_grooming.len()
                );
            } else if preview_ped == 0
                && grooming_changed
                && !cloth_changed
                && pp.pending_in_shop_restore_ms == 0
                && now >= pp.ignore_save_until_ms
                && !cur_grooming.is_empty()
            {
                pp.saved_grooming = cur_grooming.clone();
                pp.cloth_wiped_in_shop = false;
                pp.waiting_for_dressed = false;
                pp.restore_attempts = 0;
                need_save_ini = true;
                tracing::info!(
                    "save [{}]: instant Body Studio save ({} grooming piece(s))",
                    protag.key_name(),
                    pp.saved_grooming.len()
                );
            } else if preview_ped != 0 && grooming_changed && RETAIN_ON.load(Ordering::Acquire) && !pp.saved_grooming.is_empty() {
                pp.cloth_wiped_in_shop = true;
            }

            if pp.pending_in_shop_restore_ms != 0
                && now >= pp.pending_in_shop_restore_ms
                && RETAIN_ON.load(Ordering::Acquire)
                && !pp.saved_grooming.is_empty()
                && !preview_targets.is_empty()
            {
                let (steps, changed_labels) = build_restore_steps(&preview_grooming, &pp.saved_grooming);
                if steps.is_empty() {
                    pp.pending_in_shop_restore_ms = 0;
                    pp.restore_attempts = 0;
                } else if pp.restore_attempts < 3 {
                    pp.restore_attempts += 1;
                    pp.pending_in_shop_restore_ms = now.saturating_add(500);
                    pp.ignore_save_until_ms = now.saturating_add(900);
                    pending_steps = steps;
                    apply_to_preview_only = true;
                    pending_reason = Some(format!(
                        "wardrobe-restore [{}] attempt {}: {}",
                        protag.key_name(),
                        pp.restore_attempts,
                        changed_labels.join(", ")
                    ));
                } else {
                    pp.pending_in_shop_restore_ms = 0;
                }
            }

            if preview_ped != 0 && !preview_worn.is_empty() {
                pp.last_preview_ped = preview_ped;
                pp.last_preview_cloth_map = preview_cloth_map;
                pp.last_preview_grooming_map = preview_grooming;
            }
        }

        if in_capture_window && !pp.cloth_wiped_in_shop {
            let changed_in_shop = cur_grooming != pp.pre_shop_grooming;
            let settled = !pp.salon_visit
                || settled_salon_look(
                    now.saturating_sub(pp.last_in_shop_menu_ms),
                    cur_worn.iter().any(|w| w.slot == 0x378A_D10C && w.item != 0),
                    cur_grooming == pp.last_grooming_map,
                );
            if settled
                && !cur_grooming.is_empty()
                && cur_grooming != pp.saved_grooming
                && (changed_in_shop || pp.saved_grooming.is_empty())
            {
                pp.saved_grooming = cur_grooming.clone();
                pp.waiting_for_dressed = false;
                pp.restore_attempts = 0;
                need_save_ini = true;
                tracing::info!(
                    "save [{}]: captured {} grooming piece(s) after salon/wardrobe session",
                    protag.key_name(),
                    pp.saved_grooming.len()
                );
            }
        } else if !in_shop_menu {
            if now.saturating_sub(LAST_REMOVE_MAKEUP_PROMPT_MS.load(Ordering::Acquire)) < 4000 {
                let had_saved_makeup = pp.saved_grooming.keys().any(|&s| is_makeup_slot(s));
                let has_cur_makeup = cur_grooming.keys().any(|&s| is_makeup_slot(s));
                if had_saved_makeup && !has_cur_makeup {
                    pp.saved_grooming.retain(|&s, _| !is_makeup_slot(s));
                    need_save_ini = true;
                    tracing::info!("save [{}]: cleared saved makeup after Remove Makeup prompt", protag.key_name());
                }
            }
            if now.saturating_sub(LAST_REMOVE_POLISH_PROMPT_MS.load(Ordering::Acquire)) < 4000 {
                let had_saved_nails = pp.saved_grooming.keys().any(|&s| is_nail_slot(s));
                let has_cur_nails = cur_grooming.keys().any(|&s| is_nail_slot(s));
                if had_saved_nails && !has_cur_nails {
                    pp.saved_grooming.retain(|&s, _| !is_nail_slot(s));
                    need_save_ini = true;
                    tracing::info!("save [{}]: cleared saved nails after Remove Polish prompt", protag.key_name());
                }
            }

            if pp.saved_grooming.is_empty() && !cur_grooming.is_empty() && cur_cloth_count > 0 {
                pp.saved_grooming = cur_grooming.clone();
                need_save_ini = true;
                tracing::info!(
                    "seed [{}]: initialized baseline look ({} grooming pieces)",
                    protag.key_name(),
                    pp.saved_grooming.len()
                );
            }
        }

        if !recently_in_shop {
            if pp.last_cloth_count > 0 && cur_cloth_count == 0 {
                pp.waiting_for_dressed = true;
                tracing::info!("state [{}]: clothes stripped (shower/bed) -> holding restore until dressed", protag.key_name());
            } else if pp.waiting_for_dressed && cur_cloth_count > 0 {
                pp.waiting_for_dressed = false;
                pp.restore_attempts = 0;
                pp.next_restore_ms = now.saturating_add(450);
                tracing::info!(
                    "state [{}]: player dressed again (cloth={cur_cloth_count}) -> scheduling salon look restore",
                    protag.key_name()
                );
            }
        }

        if RETAIN_ON.load(Ordering::Acquire)
            && !recently_in_shop
            && !pp.waiting_for_dressed
            && !pp.saved_grooming.is_empty()
            && now >= pp.next_restore_ms
        {
            let (steps, changed_labels) = build_restore_steps(&cur_grooming, &pp.saved_grooming);
            if !steps.is_empty() {
                let sig = compute_drift_sig(&cur_grooming, &pp.saved_grooming);
                if sig != pp.last_drift_sig {
                    pp.last_drift_sig = sig;
                    pp.restore_attempts = 0;
                    let delay = if pp.cloth_wiped_in_shop { 250 } else { 650 };
                    pp.next_restore_ms = now.saturating_add(delay);
                } else if pp.restore_attempts < 3 {
                    pp.restore_attempts += 1;
                    pp.next_restore_ms = now.saturating_add(1500);
                    pp.ignore_save_until_ms = now.saturating_add(900);
                    pending_steps = steps;
                    pending_reason = Some(format!(
                        "restore [{}] attempt {}: {}",
                        protag.key_name(),
                        pp.restore_attempts,
                        changed_labels.join(", ")
                    ));
                }
            } else {
                pp.restore_attempts = 0;
                pp.last_drift_sig = 0;
                pp.cloth_wiped_in_shop = false;
            }
        }

        pp.last_worn = cur_worn;
        pp.last_cloth_map = cur_cloth_map;
        pp.last_grooming_map = cur_grooming;
        pp.last_cloth_count = cur_cloth_count;
        pp.last_player_ped = ped;
    });

    if need_save_ini {
        save_ini();
    }

    if !pending_steps.is_empty() {
        if apply_to_preview_only {
            let mut results = Vec::with_capacity(preview_targets.len());
            for &tped in &preview_targets {
                results.push(put_pieces_atomic(tped, &pending_steps));
            }
            if let Some(reason) = pending_reason {
                tracing::info!("{reason} on {} preview ped(s) -> {results:?}", results.len());
            }
        } else {
            let res = put_pieces_atomic(ped, &pending_steps);
            if let Some(reason) = pending_reason {
                tracing::info!("{reason} -> {res:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chair_exit_requires_a_stable_player_snapshot() {
        assert!(!settled_salon_look(150, true, true));
        assert!(!settled_salon_look(600, false, true));
        assert!(!settled_salon_look(600, true, false));
        assert!(settled_salon_look(750, true, true));
    }
}
