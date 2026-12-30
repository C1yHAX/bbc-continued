use std::collections::BTreeMap;

use crate::rva::{
    ENT_HANDLE_OFF, ENT_KIND_OFF, ENT_POS_OFF, JASON_MODEL_KEY, LUCIA_MODEL_KEY, MANDY_MODEL_KEY, ProtagSlot, RVA_CB_NOOP,
    RVA_CB1_COPY, RVA_CB1_INVOKE, RVA_CB2_COPY, RVA_CB2_INVOKE, RVA_COMP_MUL, RVA_COMP_POOL, RVA_COMP_TABLE, RVA_GET_PED_COMP,
    RVA_GET_PED_FLAGS, RVA_GET_REQ_INFO, RVA_ITEM_DEF, RVA_PED_POOL, RVA_REQ_ADD, RVA_REQ_ALLOC, RVA_REQ_ATTACH, RVA_REQ_INIT,
    RVA_REQ_REMOVE, RVA_REQ_SUBMIT, VICKI_MODEL_KEY, base, is_pointer, joaat, ped_model_key, read,
};

pub const BASE_VARIANT: u32 = 0x44E2_1C90;

pub const SLOT_HAIR: u32 = 0x864B_03AE;
pub const SLOT_HAIRCOLOR: u32 = 0x83BC_550A;
pub const SLOT_BEARD: u32 = 0x44D2_709F;
pub const SLOT_BEARDCOLOR: u32 = 0x435C_1AA9;
pub const SLOT_MAKEUP_EYES: u32 = 0xD45C_C3CE;
pub const SLOT_MAKEUP_LIPS: u32 = 0xA9B1_6C2E;
pub const SLOT_MAKEUP_LIP_LINER: u32 = 0xA755_7DF9;
pub const SLOT_MAKEUP: u32 = 0x53A1_EC2C;
pub const SLOT_MAKEUP_FACE: u32 = 0xDE33_F3D3;
pub const SLOT_MAKEUP_FULL: u32 = 0xAD3E_B62B;
pub const SLOT_MAKEUP_BLUSH: u32 = 0x8397_3CBA;
pub const SLOT_MAKEUP_EYELINER: u32 = 0x424F_80A0;
pub const SLOT_MAKEUP_EYESHADOW: u32 = 0x8CBF_FD53;
pub const SLOT_MAKEUP_LIPSTICK: u32 = 0x9F7C_E58F;
pub const SLOT_MAKEUP_BROWS: u32 = 0x0242_A48F;
pub const SLOT_BROWS: u32 = joaat("brows");
pub const SLOT_BROWSCOLOR: u32 = 0xBC5D_1108;
pub const SLOT_MAKEUP_LASHES: u32 = 0x637B_C818;
pub const SLOT_LASHES: u32 = joaat("lashes");
pub const SLOT_LASHESCOLOR: u32 = 0xBB5A_1E47;
pub const SLOT_MAKEUP_LASHES_COLOR: u32 = 0xB451_C220;
pub const SLOT_FINGERNAILS: u32 = joaat("fingernails");
pub const SLOT_TOENAILS: u32 = joaat("toenails");

pub const GROOMING_SLOTS: &[u32] = &[
    SLOT_HAIR,
    SLOT_HAIRCOLOR,
    SLOT_BEARD,
    SLOT_BEARDCOLOR,
    SLOT_MAKEUP_EYES,
    SLOT_MAKEUP_LIPS,
    SLOT_MAKEUP_LIP_LINER,
    SLOT_MAKEUP,
    SLOT_MAKEUP_FACE,
    SLOT_MAKEUP_FULL,
    SLOT_MAKEUP_BLUSH,
    SLOT_MAKEUP_EYELINER,
    SLOT_MAKEUP_EYESHADOW,
    SLOT_MAKEUP_LIPSTICK,
    SLOT_MAKEUP_BROWS,
    SLOT_BROWS,
    SLOT_BROWSCOLOR,
    SLOT_MAKEUP_LASHES,
    SLOT_LASHES,
    SLOT_LASHESCOLOR,
    SLOT_MAKEUP_LASHES_COLOR,
    SLOT_FINGERNAILS,
    SLOT_TOENAILS,
];

pub const MAKEUP_SLOTS: &[u32] = &[
    SLOT_MAKEUP_EYES,
    SLOT_MAKEUP_LIPS,
    SLOT_MAKEUP_LIP_LINER,
    SLOT_MAKEUP,
    SLOT_MAKEUP_FACE,
    SLOT_MAKEUP_FULL,
    SLOT_MAKEUP_BLUSH,
    SLOT_MAKEUP_EYELINER,
    SLOT_MAKEUP_EYESHADOW,
    SLOT_MAKEUP_LIPSTICK,
    SLOT_MAKEUP_BROWS,
    SLOT_MAKEUP_LASHES,
    SLOT_MAKEUP_LASHES_COLOR,
];

pub const NAIL_SLOTS: &[u32] = &[SLOT_FINGERNAILS, SLOT_TOENAILS];

const CLOTHING_CHECK_SLOTS: &[u32] = &[
    0xB717_4333,
    0x3F50_F104,
    0x1B3E_549C,
    0x70D4_BE6A,
    0xB82D_0DBA,
    0xE067_789F,
    0xA292_6F9B,
    0x8024_7D56,
    0xF2A8_5059,
    0x1D4C_528A,
    0x9173_11A8,
    0xA0E3_AB7F,
    0x1FA3_2872,
    0xA997_270C,
    0x768B_C00A,
    0xD7C6_BADD,
    0x777E_C6EF,
];

#[inline]
pub fn is_grooming_slot(slot: u32) -> bool {
    GROOMING_SLOTS.contains(&slot)
}

#[inline]
pub fn is_makeup_slot(slot: u32) -> bool {
    MAKEUP_SLOTS.contains(&slot)
}

#[inline]
pub fn is_nail_slot(slot: u32) -> bool {
    NAIL_SLOTS.contains(&slot)
}

pub fn slot_label(slot: u32) -> &'static str {
    match slot {
        SLOT_HAIR => "Hair",
        SLOT_HAIRCOLOR => "HairColor",
        SLOT_BEARD => "Beard",
        SLOT_BEARDCOLOR => "BeardColor",
        SLOT_MAKEUP_EYES | SLOT_MAKEUP | SLOT_MAKEUP_FACE | SLOT_MAKEUP_FULL => "MakeupFace",
        SLOT_MAKEUP_LIPS => "LipGloss",
        SLOT_MAKEUP_LIP_LINER => "LipLiner",
        SLOT_MAKEUP_BLUSH => "MakeupBlush",
        SLOT_MAKEUP_EYELINER => "MakeupEyeliner",
        SLOT_MAKEUP_EYESHADOW => "MakeupEyeshadow",
        SLOT_MAKEUP_LIPSTICK => "Lips",
        SLOT_MAKEUP_BROWS | SLOT_BROWS => "Brows",
        SLOT_BROWSCOLOR => "BrowsColor",
        SLOT_MAKEUP_LASHES | SLOT_LASHES => "Lashes",
        SLOT_LASHESCOLOR | SLOT_MAKEUP_LASHES_COLOR => "LashesColor",
        SLOT_FINGERNAILS => "Fingernails",
        SLOT_TOENAILS => "Toenails",
        _ => "Other",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WornPiece {
    pub item: u32,
    pub variant: u32,
    pub slot: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub item: u32,
    pub variant: u32,
    pub add: bool,
}

const BODY_HAIR_SLOTS: &[u32] = &[0x8C8F_5410, 0xA228_CC57, 0x13CF_4B00];

const ALL_CLOTHING_SLOTS: &[u32] = &[
    0xB717_4333,
    0x3F50_F104,
    0x1B3E_549C,
    0x70D4_BE6A,
    0xB82D_0DBA,
    0xAC64_1C9A,
    0x690F_FEE0,
    0x96B7_9275,
    0xE067_789F,
    0xAC82_AD6B,
    0xA292_6F9B,
    0x8024_7D56,
    0xA90A_E93C,
    0xBCFE_AD6C,
    0xF2A8_5059,
    0xE06D_30CE,
    0x485E_E834,
    0x1F46_FAEE,
    0x1B2A_E76C,
    0x1D4C_528A,
    0x9173_11A8,
    0xA0E3_AB7F,
    0xD7C6_BADD,
    0x777E_C6EF,
    0x7B42_0F92,
    0xA997_270C,
    0x3459_6CE1,
    0xB26E_035D,
    0x1FA3_2872,
    0x768B_C00A,
    0x4E34_7DC1,
    0x284F_1925,
    0xE42F_A6F7,
    0x7FE8_4E9E,
    0xD49A_5421,
    0xB8F8_D0AE,
    0x7939_AA29,
    0xB448_9362,
    0x9925_C067,
    0x2A22_B906,
    0xA6D1_34C6,
    0xEABE_0032,
    0xBCC9_A791,
    0x45A9_7776,
    0xB2AD_C02D,
    0xA6AD_4665,
    0xAA76_2282,
    0x05CB_9F45,
    0x7505_EF42,
    0x6BC9_3976,
    0xC612_EE21,
    0x5FC2_9285,
];

pub fn count_clothing_pieces(worn_list: &[WornPiece]) -> usize {
    worn_list.iter().filter(|w| CLOTHING_CHECK_SLOTS.contains(&w.slot)).count()
}

pub fn extract_clothing_map(worn_list: &[WornPiece]) -> BTreeMap<u32, (u32, u32)> {
    let mut map = BTreeMap::new();
    for w in worn_list {
        if ALL_CLOTHING_SLOTS.contains(&w.slot) && !BODY_HAIR_SLOTS.contains(&w.slot) {
            map.insert(w.slot, (w.item, w.variant));
        }
    }
    map
}

fn unpack_world_pos(ped: usize) -> Option<[f32; 3]> {
    let raw = read::<[u32; 4]>(ped + ENT_POS_OFF)?;
    let lx = f32::from_bits(raw[0]);
    let ly = f32::from_bits(raw[1]);
    let z = f32::from_bits(raw[2]);
    let sx = (raw[3] & 0xFFFF) as i16 as f32;
    let sy = (raw[3] >> 16) as i16 as f32;
    Some([lx + sx * 32.0, ly + sy * 32.0, z])
}

pub fn target_peds_for_protag(player_ped: usize, protag: ProtagSlot) -> Vec<usize> {
    let mut out = vec![player_ped];
    let b = base();
    if b == 0 {
        return out;
    }
    let Some(pool) = read::<usize>(b + RVA_PED_POOL) else {
        return out;
    };
    let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) = (
        read::<usize>(pool),
        read::<u32>(pool + 8),
        read::<u32>(pool + 0x0C),
        read::<usize>(pool + 0x28),
        read::<u32>(pool + 0x30),
    ) else {
        return out;
    };
    if !is_pointer(items) || !is_pointer(gen_ptr) || stride == 0 {
        return out;
    }
    let p0 = unpack_world_pos(player_ped);
    let n = (count as usize).min(2048);
    for idx in 0..n {
        let Some(g) = read::<u32>(gen_ptr + idx * 4) else { continue };
        if (mask & !g) != 0 {
            continue;
        }
        let ped = items + idx * (stride as usize);
        if ped == player_ped || read::<u8>(ped + ENT_KIND_OFF) != Some(3) {
            continue;
        }
        let Some(k) = ped_model_key(ped) else { continue };
        let same_rig = match protag {
            ProtagSlot::Jason => k == JASON_MODEL_KEY,
            ProtagSlot::Lucia | ProtagSlot::Mandy | ProtagSlot::Vicky => {
                matches!(k, LUCIA_MODEL_KEY | MANDY_MODEL_KEY | VICKI_MODEL_KEY)
            }
        };
        if !same_rig {
            continue;
        }
        let near = match (p0, unpack_world_pos(ped)) {
            (Some(a), Some(b)) => {
                let dx = a[0] - b[0];
                let dy = a[1] - b[1];
                let dz = a[2] - b[2];
                (dx * dx + dy * dy + dz * dz) <= 25.0 * 25.0
            }
            _ => true,
        };
        if near {
            out.push(ped);
        }
    }
    out
}

pub fn item_def_ptr(item: u32) -> Option<usize> {
    if item == 0 {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    let f: extern "win64" fn(u8, u32) -> usize = unsafe { std::mem::transmute(b + RVA_ITEM_DEF) };
    let def = f(0, item);
    if is_pointer(def) { Some(def) } else { None }
}

pub fn item_def_exists(item: u32) -> bool {
    item_def_ptr(item).is_some()
}

pub fn worn(ped: usize) -> Vec<WornPiece> {
    let b = base();
    let mut out = Vec::new();
    if b == 0 || !is_pointer(ped) {
        return out;
    }
    let Some(handle) = read::<u32>(ped + ENT_HANDLE_OFF) else {
        return out;
    };
    if (handle & 0x3E_0000) != 0x6_0000 {
        return out;
    }
    let (Some(mul), Some(table), Some(pool)) =
        (read::<u32>(b + RVA_COMP_MUL), read::<usize>(b + RVA_COMP_TABLE), read::<usize>(b + RVA_COMP_POOL))
    else {
        return out;
    };
    let idx = ((handle & 0x1_FFFF).wrapping_mul(mul)).wrapping_add(7) as usize;
    let Some(e) = read::<u16>(table + idx * 2).filter(|&e| e != 0xFFFF) else {
        return out;
    };
    let (Some(stride), Some(first)) = (read::<u64>(pool + 0x78), read::<u64>(pool + 0x70)) else {
        return out;
    };
    let v = (e as u64).wrapping_mul(stride).wrapping_add(first) as usize;
    if !is_pointer(v) {
        return out;
    }
    let count = read::<u32>(v + 0x160).unwrap_or(0).min(400) as usize;
    for i in 0..count {
        let Some(page) = read::<usize>(v + 0x168 + (i / 3) * 8) else {
            break;
        };
        let Some(item) = read::<usize>(page + (i % 3) * 0x28 + 8) else {
            continue;
        };
        if let Some(w) = read::<[u32; 4]>(item) {
            out.push(WornPiece { item: w[0], variant: w[1], slot: w[3] });
        }
    }
    out
}

pub fn put_pieces_atomic(ped: usize, steps: &[Step]) -> Result<(), u8> {
    if steps.is_empty() {
        return Ok(());
    }
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return Err(1);
    }
    let Some(ped_handle) = read::<u32>(ped + ENT_HANDLE_OFF) else {
        return Err(1);
    };
    unsafe {
        let get_comp: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_COMP);
        let comp = get_comp(ped_handle);
        if comp < 0x1_0000 {
            return Err(2);
        }
        let get_flags: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_FLAGS);
        let fl = get_flags(ped_handle);
        if fl >= 0x1_0000 {
            let b94 = read::<u8>(fl + 0x94).unwrap_or(0);
            let b120 = read::<u8>(fl + 0x120).unwrap_or(0);
            if (b94 & 0x80) != 0 || (b120 & 0x80) != 0 {
                return Err(3);
            }
        }
        let get_info: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_REQ_INFO);
        let info = get_info(ped_handle);
        if info < 0x1_0000 {
            return Err(5);
        }
        let req_flags = read::<u8>(info + 0x2A).unwrap_or(0);

        let pool = read::<usize>(b + RVA_PED_POOL).unwrap_or(0);
        if pool < 0x1_0000 {
            return Err(6);
        }
        let (Some(pool_base), Some(pool_stride), Some(pool_flags)) =
            (read::<usize>(pool), read::<u32>(pool + 0x08), read::<usize>(pool + 0x28))
        else {
            return Err(6);
        };
        if pool_stride == 0 || ped < pool_base || pool_flags < 0x1_0000 {
            return Err(6);
        }
        let idx = (ped - pool_base) / (pool_stride as usize);
        let Some(slot_word) = read::<u32>(pool_flags + idx * 4) else {
            return Err(6);
        };
        let guid = (slot_word & 0x07FE_0000) | ((idx as u32) & 0x1_FFFF);

        let req_alloc: extern "win64" fn(*mut u32, *mut [u8; 24], u8) = std::mem::transmute(b + RVA_REQ_ALLOC);
        let req_init: extern "win64" fn(u32) = std::mem::transmute(b + RVA_REQ_INIT);
        let req_attach: extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_REQ_ATTACH);
        let req_remove: extern "win64" fn(u32, u32) = std::mem::transmute(b + RVA_REQ_REMOVE);
        let req_add: extern "win64" fn(*const [u32; 2], u32, u32, u32) = std::mem::transmute(b + RVA_REQ_ADD);
        let req_submit: extern "win64" fn(u32, u8, *const [usize; 4], *const [usize; 4]) =
            std::mem::transmute(b + RVA_REQ_SUBMIT);

        let mut req_id = 0xFFFF_FFFFu32;
        let mut tmp = [0u8; 24];
        req_alloc(&mut req_id, &mut tmp, req_flags);
        if (req_id as u16) == 0xFFFF {
            return Err(7);
        }
        req_init(req_id);
        req_attach(ped, req_id);
        for s in steps.iter().filter(|s| !s.add) {
            req_remove(s.item, req_id);
        }
        for s in steps.iter().filter(|s| s.add) {
            let var = if s.variant == 0 { BASE_VARIANT } else { s.variant };
            let pair = [s.item, var];
            req_add(&pair, req_id, 0, 0);
        }

        let ctx1: [u32; 2] = [guid, req_id];
        let ctx2: u32 = req_id;
        let cb1: [usize; 4] = [ctx1.as_ptr() as usize, b + RVA_CB1_INVOKE, b + RVA_CB1_COPY, b + RVA_CB_NOOP];
        let cb2: [usize; 4] = [(&ctx2 as *const u32) as usize, b + RVA_CB2_INVOKE, b + RVA_CB2_COPY, b + RVA_CB_NOOP];
        req_submit(req_id, 1, &cb1, &cb2);
        Ok(())
    }
}
