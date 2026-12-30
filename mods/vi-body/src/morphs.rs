use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use bbc_runtime::detour;
use body_core::{BodyPreset, CharacterSlot, NATIVE_MORPH_CHANNELS, NormalTier};

use crate::rva::{
    self, ENTRY_APPLY_BODYSHAPE, ENTRY_LOOKUP_FLEX31266, JASON_BODYLOWERS, JASON_BODYUPPERS, LUCIA_BODYLOWERS, LUCIA_BODYUPPERS,
    MANDY_BODYLOWERS, MANDY_BODYUPPERS, RVA_APPLY_BODYSHAPE, RVA_APPLY_BODYSHAPE_FLOATS, RVA_EXPR_COMP_IDX, RVA_GET_ENT_TBL,
    RVA_LOOKUP_FLEX31266, RVA_RIG_COMP_IDX, RVA_RIG_PARENT_IDX, RVA_SET_EXPR_FLOAT, RVA_SET_RIG_FLOAT, VICKI_BODYLOWERS,
    VICKI_BODYUPPERS, base, is_pointer, rd,
};
use crate::state;

const NS_BODY_EXPR: u64 = 0x8332_88FB;

const TAG_SMOOTH: u32 = 0x0EDC_2FE7;
const TAG_ATHLETIC: u32 = 0xAD22_B2C5;
const TAG_MAX_MUSCLE: u32 = 0xB81F_A1E0;
const TAG_RIPPED: u32 = 0x0B4D_677A;
const TAG_BODYBUILDER: u32 = 0x88B3_7D85;
const TAG_HEAVY: u32 = 0x4527_95E0;

#[repr(C)]
struct FlexTex31266 {
    vtable: u64,
    b4932687: u64,
    cca891ec: u64,
    d5d6bb54: u64,
    d677df1b8: u64,
}

static FEM_UPPER_ATHLETIC: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x3639_210E_AB79_1B13,
    cca891ec: 0x8A91_A429_84FC_FC70,
    d5d6bb54: 0xEE17_934D_D460_4B17,
    d677df1b8: 0x9D6B_09AC_E2D8_6289,
};
static FEM_UPPER_MAX_MUSCLE: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x3639_210E_AB79_1B13,
    cca891ec: 0xC52E_C15A_883B_DFC3,
    d5d6bb54: 0x5135_FFD9_A126_C9A8,
    d677df1b8: 0x9D6B_09AC_E2D8_6289,
};
static FEM_UPPER_RIPPED: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x3639_210E_AB79_1B13,
    cca891ec: 0xAC63_3D56_D218_8403,
    d5d6bb54: 0xFC3D_E588_EEBD_29E9,
    d677df1b8: 0x9D6B_09AC_E2D8_6289,
};
static FEM_UPPER_BODYBUILDER: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x3639_210E_AB79_1B13,
    cca891ec: 0x4F9F_6B2C_FD78_8560,
    d5d6bb54: 0xC263_298E_F1DF_0854,
    d677df1b8: 0x9D6B_09AC_E2D8_6289,
};
static FEM_UPPER_HEAVY: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x3639_210E_AB79_1B13,
    cca891ec: 0x567B_4B5E_7D3D_356A,
    d5d6bb54: 0x3447_79A1_D243_14FD,
    d677df1b8: 0x9D6B_09AC_E2D8_6289,
};
static FEM_LOWER_ATHLETIC: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x36B1_9C78_29A1_5CFD,
    cca891ec: 0xACF8_EA52_F8C9_2050,
    d5d6bb54: 0xE8AE_2703_0C87_2FF3,
    d677df1b8: 0xB7A8_92D9_4937_FDF0,
};
static FEM_LOWER_MAX_MUSCLE: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x36B1_9C78_29A1_5CFD,
    cca891ec: 0x8286_C5E8_E51B_7F6A,
    d5d6bb54: 0x1F70_802F_69D9_CDB3,
    d677df1b8: 0xB7A8_92D9_4937_FDF0,
};
static FEM_LOWER_RIPPED: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x36B1_9C78_29A1_5CFD,
    cca891ec: 0xD779_4FA6_43D9_C79E,
    d5d6bb54: 0xE839_FAA9_9FBA_B170,
    d677df1b8: 0xB7A8_92D9_4937_FDF0,
};
static FEM_LOWER_BODYBUILDER: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x36B1_9C78_29A1_5CFD,
    cca891ec: 0x1313_A9FE_EFA7_C765,
    d5d6bb54: 0x64D0_C188_5FB7_32C8,
    d677df1b8: 0xB7A8_92D9_4937_FDF0,
};
static FEM_LOWER_HEAVY: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0x36B1_9C78_29A1_5CFD,
    cca891ec: 0x7D26_0222_9C5E_A1F3,
    d5d6bb54: 0x6AD9_3594_BC3B_8F3A,
    d677df1b8: 0xB7A8_92D9_4937_FDF0,
};

static MALE_UPPER_RIPPED: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0xAE1C_1168_88BE_974A,
    cca891ec: 0x94D9_0DC0_3961_CA40,
    d5d6bb54: 0x80F4_B425_234A_D127,
    d677df1b8: 0xDAFE_12AA_AEA8_B2A9,
};
static MALE_LOWER_RIPPED: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0xE7EB_D80F_9E39_11BD,
    cca891ec: 0x1D04_B1EC_0777_3CF4,
    d5d6bb54: 0x08FF_1131_FC21_16E2,
    d677df1b8: 0xFA80_965C_1D0B_A1E0,
};
static MALE_UPPER_BODYBUILDER: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0xAE1C_1168_88BE_974A,
    cca891ec: 0x5D6E_B683_EDFD_7B41,
    d5d6bb54: 0x4C01_ECD4_2DB8_A298,
    d677df1b8: 0xDAFE_12AA_AEA8_B2A9,
};
static MALE_LOWER_BODYBUILDER: FlexTex31266 = FlexTex31266 {
    vtable: 0,
    b4932687: 0xE7EB_D80F_9E39_11BD,
    cca891ec: 0xE331_A3D8_CB86_6964,
    d5d6bb54: 0x7030_8359_1300_8F3F,
    d677df1b8: 0xFA80_965C_1D0B_A1E0,
};

static ORIG_APPLY_BODYSHAPE: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOOKUP_FLEX31266: AtomicUsize = AtomicUsize::new(0);
static LOG_BUDGET: AtomicU32 = AtomicU32::new(60);
static FLEX_LOG_BUDGET: AtomicU32 = AtomicU32::new(60);

pub const TIER_PASSTHROUGH: u32 = 0;
pub const TIER_ATHLETIC: u32 = 1;
pub const TIER_MAX_MUSCLE: u32 = 2;
pub const TIER_HEAVY: u32 = 3;
pub const TIER_SMOOTH: u32 = 4;
pub const TIER_RIPPED: u32 = 5;
pub const TIER_BODYBUILDER: u32 = 6;

static DESIRED_TIER: [AtomicU32; 4] = [
    AtomicU32::new(TIER_PASSTHROUGH),
    AtomicU32::new(TIER_PASSTHROUGH),
    AtomicU32::new(TIER_PASSTHROUGH),
    AtomicU32::new(TIER_PASSTHROUGH),
];

#[inline]
fn slot_idx(slot: CharacterSlot) -> usize {
    match slot {
        CharacterSlot::Mandy => 0,
        CharacterSlot::Vicky => 1,
        CharacterSlot::Lucia => 2,
        CharacterSlot::Jason => 3,
    }
}

#[inline]
fn tier_to_u32(tier: NormalTier) -> u32 {
    match tier {
        NormalTier::Auto | NormalTier::Smooth => TIER_SMOOTH,
        NormalTier::Athletic => TIER_ATHLETIC,
        NormalTier::SixPackAbs => TIER_MAX_MUSCLE,
        NormalTier::Ripped => TIER_RIPPED,
        NormalTier::Bodybuilder => TIER_BODYBUILDER,
        NormalTier::Heavy => TIER_HEAVY,
    }
}

#[inline]
pub fn desired_tier(slot: CharacterSlot) -> u32 {
    DESIRED_TIER[slot_idx(slot)].load(Ordering::Acquire)
}

pub fn has_shape_morphs(preset: &BodyPreset, is_male: bool) -> bool {
    preset.morphs.iter().any(|(id, &value)| {
        value.is_finite()
            && value != 0.0
            && body_core::find_morph_channel(id).is_some_and(|ch| if is_male { ch.male } else { ch.female })
    })
}

fn preset_tier(preset: &BodyPreset, is_male: bool) -> u32 {
    if preset.normal_tier == NormalTier::Auto && !has_shape_morphs(preset, is_male) {
        TIER_PASSTHROUGH
    } else {
        tier_to_u32(preset.resolved_normal_tier())
    }
}

pub fn update_desired_tiers() {
    for slot in CharacterSlot::ALL {
        let t = state::render_preset(slot).map(|p| preset_tier(&p, slot.is_male())).unwrap_or(TIER_PASSTHROUGH);
        DESIRED_TIER[slot_idx(slot)].store(t, Ordering::Release);
    }
}

fn lookup_ent_component(ent_tbl: usize, comp_idx_byte: u8) -> Option<usize> {
    let base_off = 0x18 + (comp_idx_byte as usize) * 6;
    for k in 0..6 {
        let slot = unsafe { rd::<u8>(ent_tbl + base_off + k)? };
        if slot != 0x1E {
            return unsafe { rd::<usize>(ent_tbl + 0xA0 + (slot as usize) * 8) }.filter(|&p| is_pointer(p));
        }
    }
    None
}

fn rig_component(ent_tbl: usize) -> Option<usize> {
    let b = base();
    let parent_idx = unsafe { rd::<u8>(b + RVA_RIG_PARENT_IDX)? };
    let rig_idx = unsafe { rd::<u8>(b + RVA_RIG_COMP_IDX)? };
    let parent = lookup_ent_component(ent_tbl, parent_idx)?;
    let holder = unsafe { rd::<usize>(parent + 0x18) }.filter(|&p| is_pointer(p))?;
    let index = unsafe { rd::<u8>(holder + 0xC0 + rig_idx as usize) }.filter(|&i| i != 0xFF)?;
    unsafe { rd::<usize>(holder + 0x10 + index as usize * 8) }.filter(|&p| is_pointer(p))
}

pub fn apply_morphs_to_ped_by_gender(ped: usize, is_male: bool, preset: &BodyPreset) -> (bool, bool) {
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return (false, false);
    }
    let Some(ped_handle) = (unsafe { rd::<u32>(ped + rva::ENT_HANDLE_OFF) }) else {
        return (false, false);
    };
    let get_ent_tbl: unsafe extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_ENT_TBL) };
    let ent_tbl = unsafe { get_ent_tbl(ped_handle) };
    if !is_pointer(ent_tbl) {
        return (false, false);
    }

    let mut expr_ok = false;
    let mut rig_ok = false;

    if let Some(idx) = unsafe { rd::<u8>(b + RVA_EXPR_COMP_IDX) } {
        if let Some(expr_comp) = lookup_ent_component(ent_tbl, idx) {
            let set_expr: unsafe extern "system" fn(usize, u64, f32, u32) =
                unsafe { std::mem::transmute(b + RVA_SET_EXPR_FLOAT) };
            let store = expr_comp + 0xA8;
            for ch in NATIVE_MORPH_CHANNELS {
                if (is_male && !ch.male) || (!is_male && !ch.female) {
                    continue;
                }
                let raw = preset.get_morph(ch.id);
                let (lo, hi) = if preset.uncapped { (ch.ext_min, ch.ext_max) } else { (ch.std_min, ch.std_max) };
                let val = raw.clamp(lo, hi);
                let key64 = (NS_BODY_EXPR << 32) | u64::from(ch.expr_hash);
                unsafe { set_expr(store, key64, val, 2) };
            }
            expr_ok = true;
        }
    }

    if let Some(rig_comp) = rig_component(ent_tbl) {
        let set_rig: unsafe extern "system" fn(usize, u32, f32) = unsafe { std::mem::transmute(b + RVA_SET_RIG_FLOAT) };
        for ch in NATIVE_MORPH_CHANNELS {
            if (is_male && !ch.male) || (!is_male && !ch.female) {
                continue;
            }
            let raw = preset.get_morph(ch.id);
            let (lo, hi) = if preset.uncapped { (ch.ext_min, ch.ext_max) } else { (ch.std_min, ch.std_max) };
            let val = raw.clamp(lo, hi);
            if val >= 0.0 {
                unsafe { set_rig(rig_comp, ch.pos_rig_hash, val) };
                if let Some(neg) = ch.neg_rig_hash {
                    unsafe { set_rig(rig_comp, neg, 0.0) };
                }
            } else {
                unsafe { set_rig(rig_comp, ch.pos_rig_hash, 0.0) };
                if let Some(neg) = ch.neg_rig_hash {
                    unsafe { set_rig(rig_comp, neg, -val) };
                }
            }
        }
        rig_ok = true;
    }

    (expr_ok, rig_ok)
}

pub fn restore_vanilla_bodyshape(ped: usize, handle: u32) -> bool {
    let b = base();
    if b == 0 || !rva::is_ped_handle_live(ped, handle) {
        return false;
    }
    let Some(cloth) = rva::get_ped_cloth_comp(ped) else { return false };
    if unsafe { rd::<usize>(cloth + 8) }.map(|p| p & !0xF) != Some(ped) || unsafe { rd::<u32>(cloth + 0x160) }.unwrap_or(0) == 0 {
        return false;
    }
    let get_table: unsafe extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_ENT_TBL) };
    let table = unsafe { get_table(handle) };
    if !is_pointer(table)
        || unsafe { rd::<u8>(b + RVA_EXPR_COMP_IDX) }.and_then(|idx| lookup_ent_component(table, idx)).is_none()
        || rig_component(table).is_none()
    {
        return false;
    }
    let write_stock_floats: unsafe extern "system" fn(usize) = unsafe { std::mem::transmute(b + RVA_APPLY_BODYSHAPE_FLOATS) };
    unsafe { write_stock_floats(cloth) };
    true
}

pub fn is_shop_preview(
    shop_active: bool,
    player_slot: Option<CharacterSlot>,
    player_model: Option<u64>,
    slot: Option<CharacterSlot>,
    model: u64,
) -> bool {
    shop_active && slot.is_some() && slot == player_slot && model != 0 && Some(model) == player_model
}

unsafe extern "system" fn hook_apply_bodyshape(ped_cloth_comp: usize, apply_shapes: u32) {
    type Orig = unsafe extern "system" fn(usize, u32);
    let orig: Orig = unsafe { std::mem::transmute(ORIG_APPLY_BODYSHAPE.load(Ordering::Acquire)) };
    unsafe { orig(ped_cloth_comp, apply_shapes) };

    if !state::is_enabled() || (apply_shapes & 0xFF) == 0 || !is_pointer(ped_cloth_comp) {
        return;
    }
    if unsafe { rd::<u32>(ped_cloth_comp + 0x160) }.unwrap_or(0) == 0 {
        return;
    }
    let Some(raw_ped) = (unsafe { rd::<u64>(ped_cloth_comp + 8) }) else {
        return;
    };
    let ped = (raw_ped & !0xF) as usize;
    if !is_pointer(ped) {
        return;
    }
    let gender = rva::ped_gender(ped);
    if matches!(gender, rva::PedGender::NonHumanoid) {
        return;
    }
    let handle = unsafe { rd::<u32>(ped + rva::ENT_HANDLE_OFF) }.unwrap_or(0);
    let model_key = rva::ped_model_key64(ped).unwrap_or(0);
    let player = rva::local_player_ped();
    let is_player = player == Some(ped);
    let story_slot = rva::identify_ped(ped);
    let is_male = story_slot.map_or(gender.is_male(), CharacterSlot::is_male);

    let is_preview = !is_player
        && story_slot.is_some()
        && is_shop_preview(
            rva::is_uiapp_active(rva::SHOP_MENU_APP_HASH),
            player.and_then(rva::identify_ped),
            player.and_then(rva::ped_model_key64),
            story_slot,
            model_key,
        );
    let Some(preset) = state::effective_preset_for_ped(ped, handle, model_key, is_male, is_player || is_preview, story_slot)
    else {
        return;
    };
    if !has_shape_morphs(&preset, is_male) {
        return;
    }

    let (e_ok, r_ok) = apply_morphs_to_ped_by_gender(ped, is_male, &preset);
    if LOG_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!(
            "vi_body [rebuild]: slot={:?} model={model_key:#018x} ped={ped:#x} player={is_player} preset={:?} expr={e_ok} rig={r_ok}",
            story_slot.map(|s| s.display_name()),
            preset.name
        );
    }
}

unsafe extern "system" fn hook_lookup_flex31266(variant: u32, piece_id: u32, bodytype_tag: u32, store: u32) -> usize {
    type Orig = unsafe extern "system" fn(u32, u32, u32, u32) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_LOOKUP_FLEX31266.load(Ordering::Acquire)) };

    if !state::is_enabled() {
        return unsafe { orig(variant, piece_id, bodytype_tag, store) };
    }

    let native_slot = if LUCIA_BODYUPPERS.contains(&piece_id) || LUCIA_BODYLOWERS.contains(&piece_id) {
        Some(CharacterSlot::Lucia)
    } else if JASON_BODYUPPERS.contains(&piece_id) || JASON_BODYLOWERS.contains(&piece_id) {
        Some(CharacterSlot::Jason)
    } else {
        None
    };

    if let Some(slot) = native_slot {
        let tier = DESIRED_TIER[slot_idx(slot)].load(Ordering::Acquire);
        if tier == TIER_PASSTHROUGH {
            return unsafe { orig(variant, piece_id, bodytype_tag, store) };
        }
        if slot == CharacterSlot::Jason && matches!(tier, TIER_RIPPED | TIER_BODYBUILDER) {
            let orig_res = unsafe { orig(variant, piece_id, bodytype_tag, store) };
            if orig_res == 0 {
                return 0;
            }
            let is_upper = JASON_BODYUPPERS.contains(&piece_id);
            let out: *const FlexTex31266 = match (is_upper, tier) {
                (true, TIER_RIPPED) => &MALE_UPPER_RIPPED,
                (false, TIER_RIPPED) => &MALE_LOWER_RIPPED,
                (true, TIER_BODYBUILDER) => &MALE_UPPER_BODYBUILDER,
                (false, TIER_BODYBUILDER) => &MALE_LOWER_BODYBUILDER,
                _ => return orig_res,
            };
            if FLEX_LOG_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!("vi_body [flex31266]: slot=Jason piece={piece_id:#010x} upper={is_upper} -> male_mr1 tier={tier}");
            }
            return out as usize;
        }

        let new_tag = match (slot, tier) {
            (_, TIER_ATHLETIC) => TAG_ATHLETIC,
            (_, TIER_MAX_MUSCLE) => TAG_MAX_MUSCLE,
            (CharacterSlot::Lucia, TIER_RIPPED) => TAG_RIPPED,
            (CharacterSlot::Lucia, TIER_BODYBUILDER) => TAG_BODYBUILDER,
            (_, TIER_HEAVY) => TAG_HEAVY,
            (_, TIER_SMOOTH) => TAG_SMOOTH,
            _ => bodytype_tag,
        };
        let res = unsafe { orig(variant, piece_id, new_tag, store) };
        if res != 0 {
            if new_tag != bodytype_tag
                && FLEX_LOG_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok()
            {
                tracing::info!(
                    "vi_body [flex31266]: slot={} piece={piece_id:#010x} tag={bodytype_tag:#010x} -> {new_tag:#010x} (tier={tier})",
                    slot.display_name(),
                );
            }
            return res;
        }
        if matches!(new_tag, TAG_RIPPED | TAG_BODYBUILDER) {
            let fb = unsafe { orig(variant, piece_id, TAG_MAX_MUSCLE, store) };
            if fb != 0 {
                return fb;
            }
        }
        return unsafe { orig(variant, piece_id, bodytype_tag, store) };
    }

    let res = unsafe { orig(variant, piece_id, bodytype_tag, store) };
    if res == 0 {
        return 0;
    }
    let (slot, is_upper) = if piece_id == MANDY_BODYUPPERS {
        (CharacterSlot::Mandy, true)
    } else if piece_id == MANDY_BODYLOWERS {
        (CharacterSlot::Mandy, false)
    } else if piece_id == VICKI_BODYUPPERS {
        (CharacterSlot::Vicky, true)
    } else if piece_id == VICKI_BODYLOWERS {
        (CharacterSlot::Vicky, false)
    } else {
        return res;
    };

    let tier = DESIRED_TIER[slot_idx(slot)].load(Ordering::Acquire);
    let out: *const FlexTex31266 = match (is_upper, tier) {
        (true, TIER_ATHLETIC) => &FEM_UPPER_ATHLETIC,
        (true, TIER_MAX_MUSCLE) => &FEM_UPPER_MAX_MUSCLE,
        (true, TIER_RIPPED) => &FEM_UPPER_RIPPED,
        (true, TIER_BODYBUILDER) => &FEM_UPPER_BODYBUILDER,
        (true, TIER_HEAVY) => &FEM_UPPER_HEAVY,
        (false, TIER_ATHLETIC) => &FEM_LOWER_ATHLETIC,
        (false, TIER_MAX_MUSCLE) => &FEM_LOWER_MAX_MUSCLE,
        (false, TIER_RIPPED) => &FEM_LOWER_RIPPED,
        (false, TIER_BODYBUILDER) => &FEM_LOWER_BODYBUILDER,
        (false, TIER_HEAVY) => &FEM_LOWER_HEAVY,
        _ => return res,
    };
    if FLEX_LOG_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!(
            "vi_body [flex31266]: slot={} piece={piece_id:#010x} upper={is_upper} -> tier={tier}",
            slot.display_name(),
        );
    }
    out as usize
}

pub fn install(base_addr: usize) {
    unsafe {
        detour::install(
            "body shape",
            base_addr + RVA_APPLY_BODYSHAPE,
            ENTRY_APPLY_BODYSHAPE,
            hook_apply_bodyshape as *const () as usize,
            &ORIG_APPLY_BODYSHAPE,
        )
    };

    unsafe {
        detour::install(
            "muscle normals",
            base_addr + RVA_LOOKUP_FLEX31266,
            ENTRY_LOOKUP_FLEX31266,
            hook_lookup_flex31266 as *const () as usize,
            &ORIG_LOOKUP_FLEX31266,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use body_core::BodyGender;

    #[test]
    fn face_or_bone_edits_leave_native_muscle_and_auto_normals_alone() {
        let mut p = BodyPreset::stock("Vanilla Stock", BodyGender::Male);
        p.lips.fullness = 0.45;
        p.bones.calf_bone_scale = 1.1;
        p.morphs.insert("gcmusclechest".into(), 0.0);
        p.set_morph("gcbreasts", 0.9);
        assert!(!p.is_vanilla_passthrough());
        assert!(!has_shape_morphs(&p, true));
        assert_eq!(preset_tier(&p, true), TIER_PASSTHROUGH);
        p.normal_tier = NormalTier::Smooth;
        assert_eq!(preset_tier(&p, true), TIER_SMOOTH);
        assert!(!has_shape_morphs(&p, true));
        p.normal_tier = NormalTier::Auto;
        p.set_morph("gcmusclechest", 0.9);
        assert!(has_shape_morphs(&p, true));
        assert_eq!(preset_tier(&p, true), TIER_MAX_MUSCLE);
        p.clear_body_to_stock();
        assert!(!has_shape_morphs(&p, true));
        assert_eq!(preset_tier(&p, true), TIER_PASSTHROUGH);
        assert_eq!(p.lips.fullness, 0.45);
    }

    #[test]
    fn shop_preview_requires_the_active_character() {
        let lucia = Some(CharacterSlot::Lucia);
        let jason = Some(CharacterSlot::Jason);
        assert!(is_shop_preview(true, lucia, Some(1), lucia, 1));
        assert!(is_shop_preview(true, jason, Some(2), jason, 2));
        assert!(!is_shop_preview(false, lucia, Some(1), lucia, 1));
        assert!(!is_shop_preview(true, lucia, Some(1), jason, 1));
        assert!(!is_shop_preview(true, lucia, Some(1), lucia, 2));
        assert!(!is_shop_preview(true, None, None, None, 0));
    }
}
