use std::cell::{Cell, UnsafeCell};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::detour;
use body_core::{
    ArmpitHairStyle, BodyDetails, BodySkinShade, CharacterSlot, EyeColor, FacepaintMaskChannel, FacepaintStyle, HeadEthnicity,
    PubicHairStyle, StretchmarksStyle, TanlinesStyle,
};

use crate::rva::{self, base, is_pointer, rd};
use crate::state;

const OV_CELLULITE_BUTT: u32 = 0x5D25_6538;
const OV_CELLULITE_HIPS_THIGHS: u32 = 0x40AA_AC43;

const OV_STRETCH_HIPS_THIGHS: u32 = 0x3275_0FD8;
const OV_STRETCH_UPPER_HIPS: u32 = 0x891E_BD2A;
const OV_STRETCH_UPPER_TORSO: u32 = 0xAD9C_3CA0;

const OV_TAN_BIKINI_UP: u32 = 0x0C03_6957;
const OV_TAN_HALTER_UP: u32 = 0xE78D_A06C;
const OV_TAN_TANK_UP: u32 = 0x6BD1_22BE;
const OV_TAN_CROP_UP: u32 = 0x232E_8B0E;
const OV_TAN_SUNBURN_UP: u32 = 0x067A_92B8;

const OV_TAN_BIKINI_LO: u32 = 0x033A_DABF;
const OV_TAN_SHORTS_LO: u32 = 0xEFBF_598B;
const OV_TAN_SUNBURN_LO: u32 = 0x0858_D3DA;

const OV_TAN_MALE_SHIRTLESS_UP: u32 = 0x3281_29B3;
const OV_TAN_MALE_TSHIRT_UP: u32 = 0x6A80_19C0;
const OV_TAN_MALE_TRUNKS_LO: u32 = 0x55F8_A600;
const OV_TAN_MALE_BOARDSHORTS_LO: u32 = 0xB08D_DB41;
const OV_TAN_MALE_SUNBURN_UP: u32 = 0x3D0D_BA36;
const OV_TAN_MALE_SUNBURN_LO: u32 = 0x468E_68D7;

const OV_OIL_HEAD: u32 = 0x33C3_BE42;
const OV_OIL_UPPER: u32 = 0x9E0C_FF2E;
const OV_OIL_LOWER: u32 = 0x8542_9D5C;

const OV_GENITAL_LUCIA_STOCK: u32 = 0x5AC3_7A5F;
const OV_GENITAL_MANDY_STOCK: u32 = 0x187E_3975;
const OV_GENITAL_RICH_BROWN: u32 = 0xDDD2_3F50;
const OV_GENITAL_DEEP_EBONY: u32 = 0x775F_AC07;
const OV_AREOLA_FR1_NATIVE: u32 = 0x961F_56BD;
const OV_MANDY_UPPER_PEACH: u32 = 0x98E8_CD3B;

const DECO_CAT_HEADS: u32 = 0x378A_D10C;
const DECO_TAG_HASH: u32 = 0xD9F1_087B;
const RETAIL_HEAD_TEMPLATE_HASH: u32 = 0x3625_C4AC;
const FACEPAINT_CH_MASK: u32 = 0x05;
const FACEPAINT_DEC_HASH: [u32; 4] = [0xFA5E_0001, 0xFA5E_0002, 0xFA5E_0003, 0xFA5E_0004];
const FACEPAINT_GPU_MAGIC_RED: u32 = 0xFA5E_C0DE;
const FACEPAINT_GPU_MAGIC_ALPHA: u32 = 0xFA5E_C0DA;
const FACEPAINT_FLAT_NORMAL: u32 = 0x00FF_7F7F;
const FACEPAINT_FLAG_CONST_MATERIAL: u32 = 0x0040_0000;
const DECO_STRUCT_SIZE: usize = 0xE0;
const DECO_LAYER_SIZE: usize = 0x140;
const DECO_MAX_LAYERS: usize = 4;
const DECO_RING_PER_SLOT: usize = 16;

pub const SLOT_GENITALHAIR: u32 = 0x8C8F_5410;
pub const SLOT_BODYHAIR: u32 = 0xA228_CC57;
pub const SLOT_ARMPITHAIR: u32 = 0x13CF_4B00;
pub const SLOT_BROWS: u32 = 0x7C50_AD43;
pub const SLOT_HEADS: u32 = 0x378A_D10C;
pub const SLOT_BODYUPPERS: u32 = 0x3817_131D;
pub const SLOT_BODYLOWERS: u32 = 0x4492_5BFD;
pub const SLOT_BODYNIPPLES: u32 = 0x560B_FB65;
pub const SLOT_FEMALE_GENITALS: u32 = 0xC8BC_4E01;
pub const SLOT_MALE_GENITALS: u32 = 0x2A7A_13A4;
pub const SLOT_EYES: u32 = 0xEA24_B45E;
pub const SLOT_SKINTONE: u32 = 0x2B7F_9BC8;
pub const SLOT_CHEST_HAIR: u32 = 0x7751_84B7;
pub const SLOT_CHEST_HAIR_COLOR: u32 = 0xC551_E613;
pub const SLOT_LEG_HAIR: u32 = 0x904B_B7CE;
pub const SLOT_LEG_HAIR_COLOR: u32 = 0x926F_8865;
pub const SLOT_FULL_BODY_HAIR: u32 = SLOT_BODYHAIR;

pub const ITEM_FR1_PUBIC_LIGHT: u32 = 0x7E84_3F4D;
pub const ITEM_FR1_PUBIC_NATURAL: u32 = 0x1058_A252;
pub const ITEM_FR1_PUBIC_ALT_NAT: u32 = 0x87F5_8D72;
pub const ITEM_FR1_PUBIC_FULL: u32 = 0x3ABE_D547;
pub const ITEM_FR1_ARMPIT: u32 = 0x86E0_5E94;

pub const ITEM_MR1_PUBIC_STOCK: u32 = 0x7697_8833;
pub const ITEM_MR1_PUBIC_LIGHT: u32 = 0xAB81_1A72;
pub const ITEM_MR1_PUBIC_FULL: u32 = 0x5A0A_328B;
pub const ITEM_MR1_ARMPIT_LIGHT: u32 = 0xE63D_C4EA;
pub const ITEM_MR1_ARMPIT_REG: u32 = 0xC248_9EF6;
pub const ITEM_MR1_ARMPIT_THICK: u32 = 0x1AD1_D11A;
pub const ITEM_MR1_CHEST_HAIR_STOCK: u32 = 0xB202_4167;

const fn build_hair_region_mask(bits: &[u8]) -> [u32; 8] {
    let mut mask = [0u32; 8];
    let mut i = 0;
    while i < bits.len() {
        let b = bits[i] as usize;
        mask[b >> 5] |= 1u32 << (b & 31);
        i += 1;
    }
    mask
}

const UPPER_CHEST_HAIR_MASK: [u32; 8] = build_hair_region_mask(&[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33,
    34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 81, 184, 224,
]);

const UPPER_ARM_HAIR_MASK: [u32; 8] = build_hair_region_mask(&[
    149, 150, 152, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 178, 189, 190, 192, 204, 205, 206, 207, 208, 209,
    210, 211, 212, 213, 214, 215, 218,
]);

const LEN_SHAVE_BODYHAIR_001: u32 = 0xF65A_C7C8;
const LEN_SHAVE_BODYHAIR_002: u32 = 0xA79C_2A4C;

const LOD_BODYHAIR: u32 = 0xA228_CC57;
const LOD_BEARD: u32 = 0x44D2_709F;
const LOD_BEARD_LONG: u32 = 0xA317_71EE;
const LOD_DEFAULT: u32 = 0xE4DF_46D5;
const MATMAP_SHORT_LOWGLOSS: u32 = 0x5DA7_7A20;
const MATMAP_FUR_THICK_LOWGLOSS: u32 = 0xBE6D_B3C1;
const MATMAP_FULL_THICK: u32 = 0xD371_527C;
const FALLBACK_HAIR_COLOR: u32 = 0xCBD4_7BDB;

const SKIN_TONE_MANDY: u32 = 0xC957_5610;
const SKIN_TONE_VICKY: u32 = 0xEFA5_445E;
const SKIN_TONE_DEFAULT: u32 = 0xAC23_15DA;

static DESIRED_PACKED: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
static DESIRED_FACEPAINT: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static DESIRED_APPEARANCE: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static USER_SKIN_TONE: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static LAST_SKIN_TONE: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static HEAD_HAIR_COLOR: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static HEAD_HAIR_MATMAP: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

static ORIG_STREAM_SKIN_OV_BATCH: AtomicUsize = AtomicUsize::new(0);
static ORIG_COLLECT_SKIN_OVERLAYS: AtomicUsize = AtomicUsize::new(0);
static ORIG_BUILD_SKIN_OVERLAYS: AtomicUsize = AtomicUsize::new(0);
static ORIG_COLLECT_SKIN_OVERLAYS_ALT: AtomicUsize = AtomicUsize::new(0);
static ORIG_BUILD_SKIN_OVERLAYS_ALT: AtomicUsize = AtomicUsize::new(0);
static ORIG_CALC_OVERLAY_BUF_LAYOUT: AtomicUsize = AtomicUsize::new(0);
static ORIG_PACK_MODE4_OVERLAYS: AtomicUsize = AtomicUsize::new(0);
static ORIG_PACK_MODE5_OVERLAYS: AtomicUsize = AtomicUsize::new(0);
static ORIG_PACK_MODE7_OVERLAYS: AtomicUsize = AtomicUsize::new(0);
static ORIG_COLLECT_PED_DECORATIONS: AtomicUsize = AtomicUsize::new(0);
static ORIG_FIND_PED_DECORATION: AtomicUsize = AtomicUsize::new(0);
static ORIG_CAN_SKIP_DECO_BAKE: AtomicUsize = AtomicUsize::new(0);
static ORIG_PED_DECO_COMPOSE: AtomicUsize = AtomicUsize::new(0);
static ORIG_APPLY_PED_DECORATIONS: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_ITEM_TAG_HASHES: AtomicUsize = AtomicUsize::new(0);
static ORIG_ENQUEUE_DECO_BAKE: AtomicUsize = AtomicUsize::new(0);
static ORIG_UPDATE_DECO_JOBS: AtomicUsize = AtomicUsize::new(0);
static ORIG_RENDER_DECORATION_BLEND: AtomicUsize = AtomicUsize::new(0);
static ORIG_UPDATE_PED_SHADER_INSTANCE: AtomicUsize = AtomicUsize::new(0);
static ORIG_RESOLVE_STRAND_HAIR: AtomicUsize = AtomicUsize::new(0);
static ORIG_COMPOSE_VARIATION: AtomicUsize = AtomicUsize::new(0);
static ORIG_RESOLVE_PIECE_ASSETS: AtomicUsize = AtomicUsize::new(0);
static ORIG_MAYBE_CLONE_SG: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_HAIR_CUT_MASK: AtomicUsize = AtomicUsize::new(0);
static ORIG_HASH_VARIATION_ITEMS: AtomicUsize = AtomicUsize::new(0);
static ORIG_SUBMIT_PED_EYES: AtomicUsize = AtomicUsize::new(0);

static EYE_TRACKED_HANDLERS: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];
static VAR_KEY_APP_RING: [AtomicU64; 32] = [const { AtomicU64::new(0) }; 32];
static VAR_KEY_APP_CURSOR: AtomicU32 = AtomicU32::new(0);
static LAST_VAR_CACHE_LOG: [AtomicU64; 4] = [const { AtomicU64::new(u64::MAX) }; 4];
static LAST_EYE_APP_LOG: [AtomicU64; 4] = [const { AtomicU64::new(u64::MAX) }; 4];
static LAST_EYE_SG_LOG: [AtomicU64; 4] = [const { AtomicU64::new(u64::MAX) }; 4];
static LAST_EYE_PROC_LOG: [AtomicU64; 4] = [const { AtomicU64::new(u64::MAX) }; 4];
static HAIR_TRACKED_COMP_DATA: [AtomicU64; 8] = [const { AtomicU64::new(0) }; 8];

static LOG_SKINOV_STREAM_BUDGET: AtomicU32 = AtomicU32::new(12);
static LOG_SKINOV_BUILD_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_FACEPAINT_LIVE_HEAD_BUDGET: AtomicU32 = AtomicU32::new(6);
static LOG_FACEPAINT_COLLECT_BUDGET: AtomicU32 = AtomicU32::new(12);
static LOG_FACEPAINT_APPLY_BUDGET: AtomicU32 = AtomicU32::new(12);
static LOG_FACEPAINT_TAG_BUDGET: AtomicU32 = AtomicU32::new(12);
static LOG_FACEPAINT_DECO_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_FACEPAINT_COMPOSE_BUDGET: AtomicU32 = AtomicU32::new(12);
static LOG_FACEPAINT_ENQUEUE_BUDGET: AtomicU32 = AtomicU32::new(16);
static LOG_FACEPAINT_UPDATE_BUDGET: AtomicU32 = AtomicU32::new(16);
static LOG_FACEPAINT_GPU_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_SKINOV_TONE_BUDGET: [AtomicU32; 4] = [AtomicU32::new(4), AtomicU32::new(4), AtomicU32::new(4), AtomicU32::new(4)];
static LOG_SKINOV_FACE_TINT_BUDGET: [AtomicU32; 4] = [AtomicU32::new(8), AtomicU32::new(8), AtomicU32::new(8), AtomicU32::new(8)];
static LOG_SKINOV_TAN_BUDGET: [AtomicU32; 4] = [AtomicU32::new(6), AtomicU32::new(6), AtomicU32::new(6), AtomicU32::new(6)];
static LOG_SKINOV_MODE5_BUDGET: [AtomicU32; 4] = [AtomicU32::new(8), AtomicU32::new(8), AtomicU32::new(8), AtomicU32::new(8)];
static LOG_SKINOV_OIL_BUDGET: [AtomicU32; 4] = [AtomicU32::new(6), AtomicU32::new(6), AtomicU32::new(6), AtomicU32::new(6)];
static LOG_SWEAT_BUDGET: [AtomicU32; 4] = [AtomicU32::new(4), AtomicU32::new(4), AtomicU32::new(4), AtomicU32::new(4)];
static LOG_PUBIC_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_ARMPIT_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_BROWS_BUDGET: AtomicU32 = AtomicU32::new(24);
static LOG_APPEARANCE_BUDGET: AtomicU32 = AtomicU32::new(48);
static LOG_HAIR_CUT_MASK_BUDGET: AtomicU32 = AtomicU32::new(16);

thread_local! {
    static CURRENT_SKINOV_SLOT: Cell<u8> = const { Cell::new(u8::MAX) };
    static CURRENT_GLOSS_OIL_HANDLE: Cell<u32> = const { Cell::new(0) };
    static CURRENT_DECO_APPLY_SLOT: Cell<u8> = const { Cell::new(u8::MAX) };
    static CURRENT_DECO_APPLY_INJECTED: Cell<bool> = const { Cell::new(false) };
    static CURRENT_RESOLVE_SLOT: Cell<u8> = const { Cell::new(u8::MAX) };
    static CURRENT_RESOLVE_APP_OVERRIDE: Cell<u32> = const { Cell::new(u32::MAX) };
}

#[repr(C)]
struct SliceU32 {
    ptr: *const u32,
    len: u32,
    _pad: u32,
}

#[repr(C)]
struct AtArrU32 {
    cap: u32,
    count: u32,
    data: *const u32,
}

#[repr(C)]
struct AtArrI32 {
    cap: u32,
    count: u32,
    data: *const i32,
}

#[repr(C)]
struct AtArrMutU32 {
    cap: u32,
    count: u32,
    data: *mut u32,
}

#[repr(C)]
struct AtArrMutF32 {
    cap: u32,
    count: u32,
    data: *mut f32,
}

#[repr(C)]
struct SlicePtr {
    ptr: *const usize,
    len: u32,
    _pad: u32,
}

#[repr(C)]
struct SliceF32 {
    ptr: *const f32,
    len: u32,
    _pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DecoEntry16 {
    dec: usize,
    opacity: f32,
    pad: u32,
}

#[repr(C)]
struct DecoEntrySpan {
    ptr: *const DecoEntry16,
    count: u32,
    _pad: u32,
}

#[repr(C)]
struct AtArrSharedPtr {
    cap: u32,
    count: u32,
    data: *mut [usize; 2],
}

const _: () = assert!(std::mem::size_of::<DecoEntry16>() == 16);
const _: () = assert!(std::mem::size_of::<DecoEntrySpan>() == 16);

#[repr(C, align(16))]
struct FacepaintDecoSlot {
    dec: [u8; DECO_STRUCT_SIZE],
    layers: [[u8; DECO_LAYER_SIZE]; DECO_MAX_LAYERS],
}

const _: () = assert!(std::mem::size_of::<FacepaintDecoSlot>() == DECO_STRUCT_SIZE + DECO_MAX_LAYERS * DECO_LAYER_SIZE);
const _: () = assert!(std::mem::align_of::<FacepaintDecoSlot>() >= 16);
const _: () = assert!(std::mem::offset_of!(FacepaintDecoSlot, dec) == 0);
const _: () = assert!(std::mem::offset_of!(FacepaintDecoSlot, layers) == DECO_STRUCT_SIZE);

struct FacepaintDecoPool(UnsafeCell<[[FacepaintDecoSlot; DECO_RING_PER_SLOT]; 4]>);
unsafe impl Sync for FacepaintDecoPool {}

static FACEPAINT_DECO_POOL: FacepaintDecoPool = FacepaintDecoPool(UnsafeCell::new(
    [const {
        [const { FacepaintDecoSlot { dec: [0u8; DECO_STRUCT_SIZE], layers: [[0u8; DECO_LAYER_SIZE]; DECO_MAX_LAYERS] } };
            DECO_RING_PER_SLOT]
    }; 4],
));

struct FacepaintPoolMeta {
    template_ready: bool,
    template_dec: [u8; DECO_STRUCT_SIZE],
    template_layer: [u8; DECO_LAYER_SIZE],
    next_ring: [usize; 4],
    active_packed: [u32; 4],
    active_ch_mask: [u32; 4],
    active_f0c: [u32; 4],
    active_ptr: [usize; 4],
}

static FACEPAINT_POOL_META: Mutex<FacepaintPoolMeta> = Mutex::new(FacepaintPoolMeta {
    template_ready: false,
    template_dec: [0u8; DECO_STRUCT_SIZE],
    template_layer: [0u8; DECO_LAYER_SIZE],
    next_ring: [0; 4],
    active_packed: [0; 4],
    active_ch_mask: [0; 4],
    active_f0c: [0; 4],
    active_ptr: [0; 4],
});

#[repr(C)]
struct HairResolveOut {
    color_set_hash: u32,
    matmap_hash: u32,
    cat_hash: u32,
    length_preset_hash: u32,
    parent_idx: u8,
    flag_11: u8,
    pad_12: u8,
    flags_13: u8,
}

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
fn slot_from_idx(idx: u8) -> Option<CharacterSlot> {
    match idx {
        0 => Some(CharacterSlot::Mandy),
        1 => Some(CharacterSlot::Vicky),
        2 => Some(CharacterSlot::Lucia),
        3 => Some(CharacterSlot::Jason),
        _ => None,
    }
}

pub fn update_desired_details() {
    let enabled = state::is_enabled();
    for slot in CharacterSlot::ALL {
        let (bits, fp_bits, app_bits) = if enabled {
            state::render_preset(slot)
                .map(|p| (p.details.pack_u64(), p.details.pack_facepaint_u32(), p.details.pack_appearance_u32()))
                .unwrap_or((0, 0, 0))
        } else {
            (0, 0, 0)
        };
        let si = slot_idx(slot);
        DESIRED_PACKED[si].store(bits, Ordering::Release);
        DESIRED_FACEPAINT[si].store(fp_bits, Ordering::Release);
        DESIRED_APPEARANCE[si].store(app_bits, Ordering::Release);
    }
}

#[inline]
pub(crate) fn apply_face_mix_appearance_override(
    mut details: BodyDetails,
    face_mixed: bool,
    manual_skin_override: bool,
    auto_body_shade: BodySkinShade,
) -> BodyDetails {
    if face_mixed {
        details.head_ethnicity = HeadEthnicity::Default;
        if !manual_skin_override {
            details.body_skin_shade = auto_body_shade;
        }
    }
    details
}

#[inline]
pub(crate) fn effective_appearance_details(slot: CharacterSlot, details: BodyDetails) -> BodyDetails {
    if !crate::char_mix::is_face_mixed(slot) {
        return details;
    }
    apply_face_mix_appearance_override(
        details,
        true,
        crate::char_mix::has_manual_skin_override(slot),
        crate::char_mix::auto_body_skin_shade(slot),
    )
}

#[inline]
pub fn desired_details(slot: CharacterSlot) -> BodyDetails {
    let si = slot_idx(slot);
    BodyDetails::unpack_all(
        DESIRED_PACKED[si].load(Ordering::Acquire),
        DESIRED_FACEPAINT[si].load(Ordering::Acquire),
        DESIRED_APPEARANCE[si].load(Ordering::Acquire),
    )
}

pub fn refresh_eye_tracked_handlers(entries: &[(CharacterSlot, usize)]) {
    for (i, atom) in EYE_TRACKED_HANDLERS.iter().enumerate() {
        let val = entries
            .get(i)
            .filter(|&(_, dh)| is_pointer(*dh))
            .map(|&(slot, dh)| (((slot_idx(slot) as u64) + 1) << 56) | ((dh as u64) & 0x00FF_FFFF_FFFF_FFFF))
            .unwrap_or(0);
        atom.store(val, Ordering::Release);
    }
}

#[inline]
fn lookup_eye_tracked_slot(draw_handler: usize) -> Option<CharacterSlot> {
    if !is_pointer(draw_handler) {
        return None;
    }
    let dh_masked = (draw_handler as u64) & 0x00FF_FFFF_FFFF_FFFF;
    for atom in &EYE_TRACKED_HANDLERS {
        let v = atom.load(Ordering::Acquire);
        if v != 0 && (v & 0x00FF_FFFF_FFFF_FFFF) == dh_masked {
            let tag = ((v >> 56) as u8).saturating_sub(1);
            return slot_from_idx(tag);
        }
    }
    None
}

pub fn refresh_hair_tracked_comp_data(entries: &[(CharacterSlot, usize)]) {
    for (i, atom) in HAIR_TRACKED_COMP_DATA.iter().enumerate() {
        let val = entries
            .get(i)
            .filter(|&(_, ptr)| is_pointer(*ptr))
            .map(|&(slot, ptr)| (((slot_idx(slot) as u64) + 1) << 56) | ((ptr as u64) & 0x00FF_FFFF_FFFF_FFFF))
            .unwrap_or(0);
        atom.store(val, Ordering::Release);
    }
}

#[inline]
fn lookup_hair_tracked_slot(var_comp_data: usize) -> Option<CharacterSlot> {
    if !is_pointer(var_comp_data) {
        return None;
    }
    let ptr_masked = (var_comp_data as u64) & 0x00FF_FFFF_FFFF_FFFF;
    for atom in &HAIR_TRACKED_COMP_DATA {
        let v = atom.load(Ordering::Acquire);
        if v != 0 && (v & 0x00FF_FFFF_FFFF_FFFF) == ptr_masked {
            let tag = ((v >> 56) as u8).saturating_sub(1);
            return slot_from_idx(tag);
        }
    }
    None
}

#[inline]
fn mix_variation_hash(orig_h: u32, salt: u64) -> u32 {
    if salt == 0 {
        return orig_h;
    }
    let lo = salt as u32;
    let hi = (salt >> 32) as u32;
    let mix = (lo ^ hi.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B);
    let mut h = orig_h ^ mix ^ (mix >> 16);
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    if h == orig_h {
        h ^= 0x5A5A_A5A5;
    }
    if h == 0 {
        h = 1;
    }
    h
}

fn record_var_key_app(slot: CharacterSlot, items_hash: u32, app_bits: u32) {
    if items_hash == 0 {
        return;
    }
    let tag = ((slot_idx(slot) as u32) & 0x3) << 30;
    let payload = tag | (app_bits & 0x3FFF_FFFF);
    let packed = ((items_hash as u64) << 32) | (payload as u64);
    for atom in &VAR_KEY_APP_RING {
        let v = atom.load(Ordering::Acquire);
        if (v >> 32) as u32 == items_hash && ((v as u32) >> 30) == (slot_idx(slot) as u32 & 0x3) {
            atom.store(packed, Ordering::Release);
            return;
        }
    }
    let idx = (VAR_KEY_APP_CURSOR.fetch_add(1, Ordering::Relaxed) as usize) % VAR_KEY_APP_RING.len();
    VAR_KEY_APP_RING[idx].store(packed, Ordering::Release);
}

fn lookup_var_key_app(slot: CharacterSlot, items_hash: u32) -> Option<u32> {
    if items_hash == 0 {
        return None;
    }
    let want_tag = (slot_idx(slot) as u32) & 0x3;
    for atom in &VAR_KEY_APP_RING {
        let v = atom.load(Ordering::Acquire);
        if v != 0 && (v >> 32) as u32 == items_hash && ((v as u32) >> 30) == want_tag {
            return Some((v as u32) & 0x3FFF_FFFF);
        }
    }
    None
}

pub fn set_user_skin_tone(slot: CharacterSlot, tone_hash: u32) {
    USER_SKIN_TONE[slot_idx(slot)].store(tone_hash, Ordering::Release);
}

#[inline]
pub fn is_body_hair_item(item: u32) -> bool {
    matches!(
        item,
        ITEM_FR1_PUBIC_LIGHT
            | ITEM_FR1_PUBIC_NATURAL
            | ITEM_FR1_PUBIC_ALT_NAT
            | ITEM_FR1_PUBIC_FULL
            | ITEM_FR1_ARMPIT
            | ITEM_MR1_PUBIC_STOCK
            | ITEM_MR1_PUBIC_LIGHT
            | ITEM_MR1_PUBIC_FULL
            | ITEM_MR1_ARMPIT_LIGHT
            | ITEM_MR1_ARMPIT_REG
            | ITEM_MR1_ARMPIT_THICK
    )
}

#[inline]
fn is_pubic_hair_item(item: u32) -> bool {
    matches!(
        item,
        ITEM_FR1_PUBIC_LIGHT
            | ITEM_FR1_PUBIC_NATURAL
            | ITEM_FR1_PUBIC_ALT_NAT
            | ITEM_FR1_PUBIC_FULL
            | ITEM_MR1_PUBIC_STOCK
            | ITEM_MR1_PUBIC_LIGHT
            | ITEM_MR1_PUBIC_FULL
    )
}

#[inline]
fn is_armpit_hair_item(item: u32) -> bool {
    matches!(item, ITEM_FR1_ARMPIT | ITEM_MR1_ARMPIT_LIGHT | ITEM_MR1_ARMPIT_REG | ITEM_MR1_ARMPIT_THICK)
}

pub fn target_pubic_hair_item(slot: CharacterSlot, style: PubicHairStyle) -> Option<u32> {
    if slot.is_male() {
        match style {
            PubicHairStyle::Default | PubicHairStyle::Shaved => None,
            PubicHairStyle::Light => Some(ITEM_MR1_PUBIC_LIGHT),
            PubicHairStyle::Natural => Some(ITEM_MR1_PUBIC_STOCK),
            PubicHairStyle::FullBush => Some(ITEM_MR1_PUBIC_FULL),
        }
    } else {
        match style {
            PubicHairStyle::Default | PubicHairStyle::Shaved => None,
            PubicHairStyle::Light => Some(ITEM_FR1_PUBIC_LIGHT),
            PubicHairStyle::Natural => Some(ITEM_FR1_PUBIC_NATURAL),
            PubicHairStyle::FullBush => Some(ITEM_FR1_PUBIC_FULL),
        }
    }
}

pub fn target_armpit_hair_item(slot: CharacterSlot, style: ArmpitHairStyle) -> Option<u32> {
    if slot.is_male() {
        match style {
            ArmpitHairStyle::Default | ArmpitHairStyle::Shaved => None,
            ArmpitHairStyle::Stubble | ArmpitHairStyle::Light => Some(ITEM_MR1_ARMPIT_LIGHT),
            ArmpitHairStyle::Regular => Some(ITEM_MR1_ARMPIT_REG),
            ArmpitHairStyle::Thick => Some(ITEM_MR1_ARMPIT_THICK),
        }
    } else {
        match style {
            ArmpitHairStyle::Default | ArmpitHairStyle::Shaved => None,
            ArmpitHairStyle::Stubble | ArmpitHairStyle::Light | ArmpitHairStyle::Regular | ArmpitHairStyle::Thick => {
                Some(ITEM_FR1_ARMPIT)
            }
        }
    }
}

fn target_armpit_length_hash(slot: CharacterSlot, style: ArmpitHairStyle) -> u32 {
    if slot.is_male() {
        match style {
            ArmpitHairStyle::Stubble => LEN_SHAVE_BODYHAIR_001,
            _ => 0,
        }
    } else {
        match style {
            ArmpitHairStyle::Stubble => LEN_SHAVE_BODYHAIR_001,
            ArmpitHairStyle::Light => LEN_SHAVE_BODYHAIR_002,
            ArmpitHairStyle::Regular | ArmpitHairStyle::Thick => 0,
            _ => 0,
        }
    }
}

fn target_armpit_lod_hash(style: ArmpitHairStyle) -> u32 {
    match style {
        ArmpitHairStyle::Default | ArmpitHairStyle::Shaved => 0,
        ArmpitHairStyle::Stubble => LOD_BODYHAIR,
        ArmpitHairStyle::Light => LOD_BEARD,
        ArmpitHairStyle::Regular => LOD_BEARD_LONG,
        ArmpitHairStyle::Thick => LOD_DEFAULT,
    }
}

fn target_armpit_matmap_hash(style: ArmpitHairStyle) -> u32 {
    match style {
        ArmpitHairStyle::Default | ArmpitHairStyle::Shaved => 0,
        ArmpitHairStyle::Stubble | ArmpitHairStyle::Light => MATMAP_SHORT_LOWGLOSS,
        ArmpitHairStyle::Regular => MATMAP_FUR_THICK_LOWGLOSS,
        ArmpitHairStyle::Thick => MATMAP_FULL_THICK,
    }
}

fn target_pubic_matmap_hash(style: PubicHairStyle) -> u32 {
    match style {
        PubicHairStyle::Default | PubicHairStyle::Shaved => 0,
        PubicHairStyle::Light | PubicHairStyle::Natural => MATMAP_SHORT_LOWGLOSS,
        PubicHairStyle::FullBush => MATMAP_FUR_THICK_LOWGLOSS,
    }
}

fn target_pubic_lod_hash(style: PubicHairStyle) -> u32 {
    match style {
        PubicHairStyle::Default | PubicHairStyle::Shaved => 0,
        PubicHairStyle::Light | PubicHairStyle::Natural => LOD_BODYHAIR,
        PubicHairStyle::FullBush => LOD_DEFAULT,
    }
}

fn target_pubic_length_hash(style: PubicHairStyle) -> u32 {
    match style {
        PubicHairStyle::Light => LEN_SHAVE_BODYHAIR_002,
        _ => 0,
    }
}

pub(crate) fn read_live_skin_chromo(tone_hash: u32) -> Option<[f32; 3]> {
    let b = base();
    if b == 0 || tone_hash == 0 {
        return None;
    }
    let lookup_tone: unsafe extern "system" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + rva::RVA_LOOKUP_SKIN_TONE_RECORD) };
    let lookup_base: unsafe extern "system" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + rva::RVA_LOOKUP_SKIN_BASE_RECORD) };
    let tone_ptr = unsafe { lookup_tone(tone_hash) };
    if !is_pointer(tone_ptr) {
        return None;
    }
    let base_id = unsafe { rd::<u32>(tone_ptr + 0x20) }?;
    let base_ptr = unsafe { lookup_base(base_id) };
    if !is_pointer(base_ptr) {
        return None;
    }
    let b_mel = unsafe { rd::<f32>(base_ptr + 0x28) }?;
    let b_blend = unsafe { rd::<f32>(base_ptr + 0x2C) }?;
    let b_hemo = unsafe { rd::<f32>(base_ptr + 0x30) }?;
    let d_mel = unsafe { rd::<f32>(tone_ptr + 0x24) }?;
    let d_blend = unsafe { rd::<f32>(tone_ptr + 0x28) }?;
    let d_hemo = unsafe { rd::<f32>(tone_ptr + 0x2C) }?;
    if !b_mel.is_finite()
        || !b_blend.is_finite()
        || !b_hemo.is_finite()
        || !d_mel.is_finite()
        || !d_blend.is_finite()
        || !d_hemo.is_finite()
    {
        return None;
    }
    Some([(b_mel + d_mel).clamp(0.0, 1.0), (b_blend + d_blend).clamp(0.0, 1.0), (b_hemo + d_hemo).clamp(0.0, 1.0)])
}

fn skin_base_chromo_for_slot(slot: CharacterSlot) -> (u32, [f32; 3]) {
    let user_tone = USER_SKIN_TONE[slot_idx(slot)].load(Ordering::Acquire);
    let tone_hash = if user_tone != 0 {
        user_tone
    } else {
        match slot {
            CharacterSlot::Mandy => SKIN_TONE_MANDY,
            CharacterSlot::Vicky => SKIN_TONE_VICKY,
            CharacterSlot::Lucia | CharacterSlot::Jason => {
                let captured = LAST_SKIN_TONE[slot_idx(slot)].load(Ordering::Relaxed);
                if captured != 0 { captured } else { SKIN_TONE_DEFAULT }
            }
        }
    };
    let fallback = match slot {
        CharacterSlot::Mandy => [0.115, 0.000, 0.130],
        CharacterSlot::Vicky => [0.169, 1.000, 0.002],
        CharacterSlot::Lucia | CharacterSlot::Jason => [0.080, 0.000, 0.130],
    };
    (tone_hash, read_live_skin_chromo(tone_hash).unwrap_or(fallback))
}

fn tanline_delta_for_base(base: [f32; 3]) -> [f32; 3] {
    let [mel, blend, hemo] = base;
    let base_d_mel = (0.070 + 0.012 * blend - ((mel - 0.20).max(0.0) * 0.12)).clamp(0.045, 0.085);
    let d_hemo = (0.082 - hemo).clamp(0.015, 0.080);
    if mel <= 0.22 {
        return [base_d_mel, -blend, d_hemo];
    }
    let dark_t = ((mel - 0.22) / 0.18).clamp(0.0, 1.0);
    let d_blend = -blend * (1.0 - dark_t);
    let target_dark_mel = 0.18_f32.min((0.95 - mel).max(0.06));
    let d_mel = (base_d_mel * (1.0 - dark_t) + target_dark_mel * dark_t).clamp(0.06, 0.20);
    [d_mel, d_blend, d_hemo]
}

fn sunburn_delta_for_base(base: [f32; 3]) -> [f32; 3] {
    let [mel, blend, hemo] = base;
    let dark_t = ((mel - 0.22) / 0.18).clamp(0.0, 1.0);
    let d_blend = -0.80 * blend * (1.0 - 0.75 * dark_t);
    let d_mel = 0.030 * blend;
    let d_hemo = (0.30 + 0.15 * blend + (0.10 - hemo).max(0.0) * 0.5).clamp(0.28, 0.48);
    [d_mel, d_blend, d_hemo]
}

static CUSTOM_BODY_UPPERS: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static CUSTOM_BODY_LOWERS: [AtomicU32; 4] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

pub fn set_custom_body_items(slot: CharacterSlot, upper: u32, lower: u32) {
    let si = slot_idx(slot);
    CUSTOM_BODY_UPPERS[si].store(upper, Ordering::Release);
    CUSTOM_BODY_LOWERS[si].store(lower, Ordering::Release);
}

fn classify_body_item(item: u32) -> Option<(CharacterSlot, u8)> {
    if item != 0 {
        for slot in CharacterSlot::ALL {
            let si = slot_idx(slot);
            if CUSTOM_BODY_UPPERS[si].load(Ordering::Acquire) == item {
                return Some((slot, 1));
            }
            if CUSTOM_BODY_LOWERS[si].load(Ordering::Acquire) == item {
                return Some((slot, 2));
            }
        }
    }
    if item == rva::MANDY_BODYUPPERS {
        return Some((CharacterSlot::Mandy, 1));
    }
    if item == rva::MANDY_BODYLOWERS {
        return Some((CharacterSlot::Mandy, 2));
    }
    if item == rva::VICKI_BODYUPPERS {
        return Some((CharacterSlot::Vicky, 1));
    }
    if item == rva::VICKI_BODYLOWERS {
        return Some((CharacterSlot::Vicky, 2));
    }
    if rva::LUCIA_BODYUPPERS.contains(&item) || item == 0xC4A5_0FF5 {
        return Some((CharacterSlot::Lucia, 1));
    }
    if rva::LUCIA_BODYLOWERS.contains(&item) || item == 0x5BA5_864B {
        return Some((CharacterSlot::Lucia, 2));
    }
    if item == 0x768F_20FB {
        return Some((CharacterSlot::Mandy, 1));
    }
    if item == 0x1EE1_EFB2 {
        return Some((CharacterSlot::Mandy, 2));
    }
    if item == 0xC4F3_ABEA {
        return Some((CharacterSlot::Vicky, 1));
    }
    if item == 0x0D0F_4C0D {
        return Some((CharacterSlot::Vicky, 2));
    }
    if rva::JASON_BODYUPPERS.contains(&item) {
        return Some((CharacterSlot::Jason, 1));
    }
    if rva::JASON_BODYLOWERS.contains(&item) {
        return Some((CharacterSlot::Jason, 2));
    }
    None
}

fn identify_slot_from_ped_var(ped_var: usize) -> Option<CharacterSlot> {
    if !is_pointer(ped_var) {
        return None;
    }
    let mut fallback: Option<CharacterSlot> = None;

    if let Some(count) = unsafe { rd::<u32>(ped_var + 0x98) } {
        let n = count.min(400) as usize;
        for i in 0..n {
            let Some(page) = (unsafe { rd::<usize>(ped_var + 0xA0 + (i / 3) * 8) }) else { break };
            let Some(entry_ptr) = (unsafe { rd::<usize>(page + (i % 3) * 0x28 + 8) }) else { continue };
            let Some(item_hash) = (unsafe { rd::<u32>(entry_ptr) }) else { continue };
            if let Some((slot, _)) = classify_body_item(item_hash) {
                if matches!(slot, CharacterSlot::Mandy | CharacterSlot::Vicky) {
                    return Some(slot);
                }
                fallback = Some(slot);
            }
        }
    }
    if fallback.is_some() {
        return fallback;
    }

    if let Some(count) = unsafe { rd::<u32>(ped_var + 0x1FC) } {
        let n = count.min(256) as usize;
        if n > 0 {
            if let Some(arr) = unsafe { rd::<usize>(ped_var + 0x200) } {
                if is_pointer(arr) {
                    for i in 0..n {
                        let Some(entry_ptr) = (unsafe { rd::<usize>(arr + i * 8) }) else { continue };
                        let Some(item_hash) = (unsafe { rd::<u32>(entry_ptr) }) else { continue };
                        if let Some((slot, _)) = classify_body_item(item_hash) {
                            if matches!(slot, CharacterSlot::Mandy | CharacterSlot::Vicky) {
                                return Some(slot);
                            }
                            fallback = Some(slot);
                        }
                    }
                }
            }
        }
    }
    fallback
}

fn collect_active_overlays(details: BodyDetails, is_male: bool, zone_filter: u8, out: &mut [(u32, i32); 12]) -> usize {
    let mut n = 0usize;
    let mut push = |hash: u32, pct: i32| {
        if pct > 0 && n < out.len() {
            out[n] = (hash, pct.clamp(1, 100));
            n += 1;
        }
    };

    let cell_pct = (details.cellulite.clamp(0.0, 1.0) * 100.0).round() as i32;
    let sm_pct = (details.stretchmarks.clamp(0.0, 1.0) * 100.0).round() as i32;
    let sm_zone2_layers = if sm_pct > 0 {
        match details.stretchmarks_style {
            StretchmarksStyle::Off => 0,
            StretchmarksStyle::HipsThighs => 1,
            StretchmarksStyle::HipsButt | StretchmarksStyle::FullBody => 2,
        }
    } else {
        0
    };
    if cell_pct > 0 && (zone_filter == 0 || zone_filter == 2) {
        push(OV_CELLULITE_BUTT, cell_pct);
        if is_male || sm_zone2_layers < 2 {
            push(OV_CELLULITE_HIPS_THIGHS, cell_pct);
        }
    }

    if sm_pct > 0 {
        match details.stretchmarks_style {
            StretchmarksStyle::Off => {}
            StretchmarksStyle::HipsThighs => {
                if zone_filter == 0 || zone_filter == 2 {
                    push(OV_STRETCH_HIPS_THIGHS, sm_pct);
                }
            }
            StretchmarksStyle::HipsButt => {
                if zone_filter == 0 || zone_filter == 2 {
                    push(OV_STRETCH_HIPS_THIGHS, sm_pct);
                    push(OV_STRETCH_UPPER_HIPS, sm_pct);
                }
            }
            StretchmarksStyle::FullBody => {
                if zone_filter == 0 || zone_filter == 2 {
                    push(OV_STRETCH_HIPS_THIGHS, sm_pct);
                    push(OV_STRETCH_UPPER_HIPS, sm_pct);
                }
                if zone_filter == 0 || zone_filter == 1 {
                    push(OV_STRETCH_UPPER_TORSO, sm_pct);
                }
            }
        }
    }

    let tan_pct = (details.tanlines.clamp(0.0, 1.0) * 100.0).round() as i32;
    if tan_pct > 0 {
        let pair = if is_male {
            match details.tanlines_style {
                TanlinesStyle::Off => None,
                TanlinesStyle::Bikini => Some((OV_TAN_MALE_SHIRTLESS_UP, OV_TAN_MALE_TRUNKS_LO)),
                TanlinesStyle::HalterBikini => Some((OV_TAN_MALE_SHIRTLESS_UP, OV_TAN_MALE_BOARDSHORTS_LO)),
                TanlinesStyle::TankShorts => Some((OV_TAN_TANK_UP, OV_TAN_SHORTS_LO)),
                TanlinesStyle::CropBikini => Some((OV_TAN_MALE_TSHIRT_UP, OV_TAN_SHORTS_LO)),
                TanlinesStyle::SunburnBikini => Some((OV_TAN_MALE_SUNBURN_UP, OV_TAN_MALE_SUNBURN_LO)),
            }
        } else {
            match details.tanlines_style {
                TanlinesStyle::Off => None,
                TanlinesStyle::Bikini => Some((OV_TAN_BIKINI_UP, OV_TAN_BIKINI_LO)),
                TanlinesStyle::HalterBikini => Some((OV_TAN_HALTER_UP, OV_TAN_BIKINI_LO)),
                TanlinesStyle::TankShorts => Some((OV_TAN_TANK_UP, OV_TAN_SHORTS_LO)),
                TanlinesStyle::CropBikini => Some((OV_TAN_CROP_UP, OV_TAN_BIKINI_LO)),
                TanlinesStyle::SunburnBikini => Some((OV_TAN_SUNBURN_UP, OV_TAN_SUNBURN_LO)),
            }
        };
        if let Some((up, lo)) = pair {
            if zone_filter == 0 || zone_filter == 1 {
                push(up, tan_pct);
            }
            if zone_filter == 0 || zone_filter == 2 {
                push(lo, tan_pct);
            }
        }
    }

    let oil_pct = (details.body_oil.clamp(0.0, 1.0) * 100.0).round() as i32;
    if oil_pct > 0 {
        let head_oil_pct = ((oil_pct * 55) / 100).max(1);
        if zone_filter == 0 || zone_filter == 1 {
            push(OV_OIL_UPPER, oil_pct);
            push(OV_OIL_HEAD, head_oil_pct);
        }
        if zone_filter == 0 || zone_filter == 2 {
            push(OV_OIL_LOWER, oil_pct);
        }
    }

    n
}

#[derive(Clone, Copy, Debug)]
struct SwappedFaceTint {
    src_tone_hash: u32,
    target_tone_hash: u32,
    delta: [f32; 3],
    apply_to_body: bool,
}

impl SwappedFaceTint {
    #[inline]
    fn applies_to_zone(self, zone: u8) -> bool {
        zone == 0 || (self.apply_to_body && (zone == 1 || zone == 2))
    }
}

#[inline]
fn compute_swapped_face_mode4_delta(src: [f32; 3], target: [f32; 3]) -> Option<[f32; 3]> {
    let d0 = target[0] - src[0];
    let d1 = target[1] - src[1];
    let d2 = target[2] - src[2];
    if !d0.is_finite() || !d1.is_finite() || !d2.is_finite() {
        return None;
    }
    if d0.abs() <= 0.005 && d1.abs() <= 0.005 && d2.abs() <= 0.005 {
        return None;
    }
    Some([d0, d1, d2])
}

#[inline]
fn shift_overlay_hdr_for_extra_mode4(hdr: &mut [u32; 10], total_size: u32) -> Option<u32> {
    if total_size < 0x28 || total_size > 0xFFFF - 32 {
        return None;
    }
    let cnt = hdr[3] >> 28;
    if cnt >= 15 {
        return None;
    }
    for &idx in &[4usize, 5, 6, 7, 9] {
        let off = hdr[idx] & 0xFFFF;
        if off > 0xFFFF - 32 {
            return None;
        }
    }
    let m7_off = hdr[8] >> 16;
    if m7_off > 0xFFFF - 32 {
        return None;
    }

    hdr[3] = hdr[3].wrapping_add(1u32 << 28);
    for &idx in &[4usize, 5, 6, 7, 9] {
        let off = (hdr[idx] & 0xFFFF) + 32;
        hdr[idx] = (hdr[idx] & 0xFFFF_0000) | off;
    }
    hdr[8] = (hdr[8] & 0x0000_FFFF) | ((m7_off + 32) << 16);
    Some(total_size + 32)
}

fn swapped_face_mode4_tint(slot: CharacterSlot) -> Option<SwappedFaceTint> {
    if !crate::char_mix::is_face_mixed(slot) || !crate::char_mix::has_manual_skin_override(slot) {
        return None;
    }
    let src_tone_hash = crate::char_mix::active_face_native_skin_tone_hash(slot)?;
    let target_tone_hash = USER_SKIN_TONE[slot_idx(slot)].load(Ordering::Acquire);
    if target_tone_hash == 0 || target_tone_hash == src_tone_hash {
        return None;
    }
    let src_chromo = read_live_skin_chromo(src_tone_hash)?;
    let target_chromo = read_live_skin_chromo(target_tone_hash)?;
    let delta = compute_swapped_face_mode4_delta(src_chromo, target_chromo)?;
    let apply_to_body = crate::char_mix::active_face_has_matched_body_base(slot);
    Some(SwappedFaceTint { src_tone_hash, target_tone_hash, delta, apply_to_body })
}

fn append_swapped_face_carrier_overlays(
    slot: CharacterSlot,
    details: BodyDetails,
    zone_filter: u8,
    extra: &mut [(u32, i32); 12],
    extra_n: &mut usize,
) {
    if details.body_oil >= 0.005 {
        return;
    }
    let Some(tint) = swapped_face_mode4_tint(slot) else {
        return;
    };
    let mut push_carrier = |h: u32| {
        if *extra_n < extra.len() && !extra[..*extra_n].iter().any(|&(x, _)| x == h) {
            extra[*extra_n] = (h, 1);
            *extra_n += 1;
        }
    };
    if zone_filter == 0 || zone_filter == 1 {
        push_carrier(OV_OIL_HEAD);
        if tint.apply_to_body {
            push_carrier(OV_OIL_UPPER);
        }
    }
    if tint.apply_to_body && (zone_filter == 0 || zone_filter == 2) {
        push_carrier(OV_OIL_LOWER);
    }
}

unsafe extern "system" fn hook_stream_skin_ov_batch(
    a1: usize,
    item_hash: u32,
    presets: *const SliceU32,
    groups: *const SliceU32,
    a5: usize,
    a6: usize,
    a7: usize,
) {
    let orig_addr = ORIG_STREAM_SKIN_OV_BATCH.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, u32, *const SliceU32, *const SliceU32, usize, usize, usize) =
        unsafe { std::mem::transmute(orig_addr) };

    if let Some((slot, zone)) = classify_body_item(item_hash) {
        let details = effective_appearance_details(slot, desired_details(slot));
        let shade = details.effective_body_skin_shade();
        let mut extra = [(0u32, 0i32); 12];
        let mut extra_n = collect_active_overlays(details, slot.is_male(), zone, &mut extra);
        append_swapped_face_carrier_overlays(slot, details, zone, &mut extra, &mut extra_n);
        if zone == 1 && needs_mandy_native_areola_overlay(slot, shade) && extra_n < extra.len() {
            extra[extra_n] = (OV_AREOLA_FR1_NATIVE, 100);
            extra_n += 1;
        }
        if zone == 2 && extra_n < extra.len() {
            match shade {
                Some(BodySkinShade::RichBrown) => {
                    extra[extra_n] = (OV_GENITAL_RICH_BROWN, 100);
                    extra_n += 1;
                }
                Some(BodySkinShade::DeepEbony) => {
                    extra[extra_n] = (OV_GENITAL_DEEP_EBONY, 100);
                    extra_n += 1;
                }
                _ => {}
            }
        }
        if extra_n > 0 {
            let mut buf = [0u32; 144];
            let mut len = 0usize;
            if !presets.is_null() {
                let s = unsafe { &*presets };
                if !s.ptr.is_null() && s.len > 0 {
                    let take = (s.len as usize).min(128);
                    let src = unsafe { std::slice::from_raw_parts(s.ptr, take) };
                    buf[..take].copy_from_slice(src);
                    len = take;
                }
            }
            for &(h, _) in &extra[..extra_n] {
                if len < buf.len() && !buf[..len].contains(&h) {
                    buf[len] = h;
                    len += 1;
                }
            }
            let new_slice = SliceU32 { ptr: buf.as_ptr(), len: len as u32, _pad: 0 };
            if LOG_SKINOV_STREAM_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!(
                    "vi_body [skinov-stream]: slot={} item={item_hash:#010x} zone={zone} added={extra_n} total={len}",
                    slot.display_name()
                );
            }
            unsafe { orig(a1, item_hash, &new_slice, groups, a5, a6, a7) };
            return;
        }
    }

    unsafe { orig(a1, item_hash, presets, groups, a5, a6, a7) };
}

unsafe extern "system" fn hook_collect_skin_overlays(out_ped_data: usize, rdx: usize, ped_var: usize) {
    let orig_addr = ORIG_COLLECT_SKIN_OVERLAYS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, usize, usize) = unsafe { std::mem::transmute(orig_addr) };

    let identified = identify_slot_from_ped_var(ped_var);
    let next_slot = identified.map(|s| slot_idx(s) as u8).unwrap_or(u8::MAX);
    let prev = CURRENT_SKINOV_SLOT.with(|c| {
        let p = c.get();
        c.set(next_slot);
        p
    });
    let prev_gloss = CURRENT_GLOSS_OIL_HANDLE.with(|c| {
        let p = c.get();
        c.set(0);
        p
    });
    unsafe { orig(out_ped_data, rdx, ped_var) };
    CURRENT_GLOSS_OIL_HANDLE.with(|c| c.set(prev_gloss));
    CURRENT_SKINOV_SLOT.with(|c| c.set(prev));
}

unsafe extern "system" fn hook_collect_skin_overlays_alt(out_obj: usize, ped_var: usize) {
    let orig_addr = ORIG_COLLECT_SKIN_OVERLAYS_ALT.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, usize) = unsafe { std::mem::transmute(orig_addr) };

    let identified = identify_slot_from_ped_var(ped_var);
    let next_slot = identified.map(|s| slot_idx(s) as u8).unwrap_or(u8::MAX);
    let prev = CURRENT_SKINOV_SLOT.with(|c| {
        let p = c.get();
        c.set(next_slot);
        p
    });
    let prev_gloss = CURRENT_GLOSS_OIL_HANDLE.with(|c| {
        let p = c.get();
        c.set(0);
        p
    });
    unsafe { orig(out_obj, ped_var) };

    if let Some(slot) = identified {
        if is_pointer(out_obj) {
            let cur_tone = unsafe { rd::<u32>(out_obj + 0x2D4) }.unwrap_or(0);
            let si = slot_idx(slot);
            if cur_tone != 0 {
                LAST_SKIN_TONE[si].store(cur_tone, Ordering::Relaxed);
            }
            if let Some(tint) = swapped_face_mode4_tint(slot) {
                unsafe {
                    ((out_obj + 0x2D4) as *mut u32).write_unaligned(tint.src_tone_hash);
                }
                if LOG_SKINOV_FACE_TINT_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok()
                {
                    tracing::info!(
                        "vi_body [skinov-face-tint]: slot={} base_tone={cur_tone:#010x}->{:#010x} target={:#010x} delta=[{:+.3},{:+.3},{:+.3}] body={}",
                        slot.display_name(),
                        tint.src_tone_hash,
                        tint.target_tone_hash,
                        tint.delta[0],
                        tint.delta[1],
                        tint.delta[2],
                        tint.apply_to_body
                    );
                }
            }
            let details = desired_details(slot);
            if details.tanlines > 0.0 && !matches!(details.tanlines_style, TanlinesStyle::Off) {
                if LOG_SKINOV_TONE_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let chromo = read_live_skin_chromo(cur_tone);
                    tracing::info!(
                        "vi_body [skinov-tone]: slot={} tone={cur_tone:#010x} (preserved) chromo={chromo:?}",
                        slot.display_name()
                    );
                }
            }
        }
    }

    CURRENT_GLOSS_OIL_HANDLE.with(|c| c.set(prev_gloss));
    CURRENT_SKINOV_SLOT.with(|c| c.set(prev));
}

#[inline]
fn needs_mandy_native_areola_overlay(slot: CharacterSlot, shade: Option<BodySkinShade>) -> bool {
    slot == CharacterSlot::Mandy
        && matches!(
            shade,
            Some(
                BodySkinShade::PorcelainFair
                    | BodySkinShade::WarmGolden
                    | BodySkinShade::OliveMedium
                    | BodySkinShade::RichBrown
                    | BodySkinShade::DeepEbony
            )
        )
}

#[inline]
fn should_suppress_overlay_for_shade(h: u32, shade: Option<BodySkinShade>) -> bool {
    h == OV_MANDY_UPPER_PEACH && matches!(shade, Some(BodySkinShade::RichBrown | BodySkinShade::DeepEbony))
}

#[inline]
fn remap_nude_overlay_hash(h: u32, shade: Option<BodySkinShade>) -> u32 {
    if matches!(h, OV_GENITAL_LUCIA_STOCK | OV_GENITAL_MANDY_STOCK) {
        match shade {
            Some(BodySkinShade::RichBrown) => return OV_GENITAL_RICH_BROWN,
            Some(BodySkinShade::DeepEbony) => return OV_GENITAL_DEEP_EBONY,
            _ => {}
        }
    }
    h
}

#[inline]
fn tune_mode5_delta_for_skin(delta: [f32; 3], base_chromo: [f32; 3]) -> Option<[f32; 3]> {
    if base_chromo[1] <= 0.05 || delta[1] >= -0.25 {
        return None;
    }
    let new_mel = delta[0].max(0.075);
    let new_hem = delta[2].min(0.20);
    Some([new_mel, 0.0, new_hem])
}

unsafe fn merge_overlay_arrays(
    presets: *const AtArrU32,
    preset_ops: *const AtArrI32,
    extra: &[(u32, i32)],
    shade: Option<BodySkinShade>,
    p_buf: &mut [u32; 144],
    o_buf: &mut [i32; 144],
) -> (usize, bool) {
    let mut len = 0usize;
    let mut remapped = false;
    if !presets.is_null() {
        let pa = unsafe { &*presets };
        if !pa.data.is_null() && pa.count > 0 {
            let take = (pa.count as usize).min(128);
            let p_src = unsafe { std::slice::from_raw_parts(pa.data, take) };
            let has_ops = if !preset_ops.is_null() {
                let oa = unsafe { &*preset_ops };
                !oa.data.is_null() && oa.count == pa.count
            } else {
                false
            };
            let o_src = if has_ops {
                let oa = unsafe { &*preset_ops };
                Some(unsafe { std::slice::from_raw_parts(oa.data, take) })
            } else {
                None
            };
            for i in 0..take {
                let orig_h = p_src[i];
                if should_suppress_overlay_for_shade(orig_h, shade) {
                    remapped = true;
                    continue;
                }
                let mapped = remap_nude_overlay_hash(orig_h, shade);
                if mapped != orig_h {
                    remapped = true;
                }
                p_buf[len] = mapped;
                o_buf[len] = o_src.map_or(100, |s| s[i]);
                len += 1;
            }
        }
    }
    for &(h, pct) in extra {
        if let Some(pos) = p_buf[..len].iter().position(|&x| x == h) {
            o_buf[pos] = pct;
        } else if len < p_buf.len() {
            p_buf[len] = h;
            o_buf[len] = pct;
            len += 1;
        }
    }
    (len, remapped)
}

unsafe extern "system" fn hook_build_skin_overlays(
    groups: *const AtArrU32,
    group_ops: *const AtArrI32,
    presets: *const AtArrU32,
    preset_ops: *const AtArrI32,
    a5: usize,
    a6: usize,
    out: usize,
) {
    let orig_addr = ORIG_BUILD_SKIN_OVERLAYS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(*const AtArrU32, *const AtArrI32, *const AtArrU32, *const AtArrI32, usize, usize, usize) =
        unsafe { std::mem::transmute(orig_addr) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    if let Some(slot) = slot_from_idx(cur_idx) {
        let details = effective_appearance_details(slot, desired_details(slot));
        let shade = details.effective_body_skin_shade();
        let mut extra = [(0u32, 0i32); 12];
        let mut extra_n = collect_active_overlays(details, slot.is_male(), 0, &mut extra);
        append_swapped_face_carrier_overlays(slot, details, 0, &mut extra, &mut extra_n);
        if needs_mandy_native_areola_overlay(slot, shade) && extra_n < extra.len() {
            extra[extra_n] = (OV_AREOLA_FR1_NATIVE, 100);
            extra_n += 1;
        }
        if extra_n > 0 || matches!(shade, Some(BodySkinShade::RichBrown | BodySkinShade::DeepEbony)) {
            let mut p_buf = [0u32; 144];
            let mut o_buf = [100i32; 144];
            let (len, remapped) =
                unsafe { merge_overlay_arrays(presets, preset_ops, &extra[..extra_n], shade, &mut p_buf, &mut o_buf) };
            if extra_n > 0 || remapped {
                let new_p = AtArrU32 { cap: p_buf.len() as u32, count: len as u32, data: p_buf.as_ptr() };
                let new_o = AtArrI32 { cap: o_buf.len() as u32, count: len as u32, data: o_buf.as_ptr() };
                if LOG_SKINOV_BUILD_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let first_h = if extra_n > 0 { extra[0].0 } else { 0 };
                    let first_op = if extra_n > 0 { extra[0].1 } else { 0 };
                    tracing::info!(
                        "vi_body [skinov-build]: slot={} injected={extra_n} remapped={remapped} total_presets={len} first={first_h:#010x}@{first_op}%",
                        slot.display_name(),
                    );
                }
                unsafe { orig(groups, group_ops, &new_p, &new_o, a5, a6, out) };
                return;
            }
        }
    }

    unsafe { orig(groups, group_ops, presets, preset_ops, a5, a6, out) };
}

unsafe extern "system" fn hook_build_skin_overlays_alt(
    groups: *const AtArrU32,
    group_ops: *const AtArrI32,
    presets: *const AtArrU32,
    preset_ops: *const AtArrI32,
    out: usize,
) {
    let orig_addr = ORIG_BUILD_SKIN_OVERLAYS_ALT.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(*const AtArrU32, *const AtArrI32, *const AtArrU32, *const AtArrI32, usize) =
        unsafe { std::mem::transmute(orig_addr) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    if let Some(slot) = slot_from_idx(cur_idx) {
        let details = effective_appearance_details(slot, desired_details(slot));
        let shade = details.effective_body_skin_shade();
        let mut extra = [(0u32, 0i32); 12];
        let mut extra_n = collect_active_overlays(details, slot.is_male(), 0, &mut extra);
        append_swapped_face_carrier_overlays(slot, details, 0, &mut extra, &mut extra_n);
        if needs_mandy_native_areola_overlay(slot, shade) && extra_n < extra.len() {
            extra[extra_n] = (OV_AREOLA_FR1_NATIVE, 100);
            extra_n += 1;
        }
        if extra_n > 0 || matches!(shade, Some(BodySkinShade::RichBrown | BodySkinShade::DeepEbony)) {
            let mut p_buf = [0u32; 144];
            let mut o_buf = [100i32; 144];
            let (len, remapped) =
                unsafe { merge_overlay_arrays(presets, preset_ops, &extra[..extra_n], shade, &mut p_buf, &mut o_buf) };
            if extra_n > 0 || remapped {
                let new_p = AtArrU32 { cap: p_buf.len() as u32, count: len as u32, data: p_buf.as_ptr() };
                let new_o = AtArrI32 { cap: o_buf.len() as u32, count: len as u32, data: o_buf.as_ptr() };
                if LOG_SKINOV_BUILD_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let first_h = if extra_n > 0 { extra[0].0 } else { 0 };
                    let first_op = if extra_n > 0 { extra[0].1 } else { 0 };
                    tracing::info!(
                        "vi_body [skinov-build-alt]: slot={} injected={extra_n} remapped={remapped} total_presets={len} first={first_h:#010x}@{first_op}%",
                        slot.display_name(),
                    );
                }
                unsafe { orig(groups, group_ops, &new_p, &new_o, out) };
                return;
            }
        }
    }

    unsafe { orig(groups, group_ops, presets, preset_ops, out) };
}

unsafe extern "system" fn hook_calc_overlay_layout(builder: usize, hdr_out: *mut [u32; 10]) -> u32 {
    let orig_addr = ORIG_CALC_OVERLAY_BUF_LAYOUT.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(usize, *mut [u32; 10]) -> u32 = unsafe { std::mem::transmute(orig_addr) };

    let total = unsafe { orig(builder, hdr_out) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return total;
    };
    let Some(tint) = swapped_face_mode4_tint(slot) else {
        return total;
    };
    if !is_pointer(builder) || hdr_out.is_null() {
        return total;
    }
    let zone = unsafe { rd::<u8>(builder + 0xF3C) }.unwrap_or(u8::MAX);
    if !tint.applies_to_zone(zone) {
        return total;
    }
    let mut hdr = unsafe { std::ptr::read_unaligned(hdr_out) };
    if let Some(new_total) = shift_overlay_hdr_for_extra_mode4(&mut hdr, total) {
        unsafe { std::ptr::write_unaligned(hdr_out, hdr) };
        return new_total;
    }
    total
}

unsafe extern "system" fn hook_pack_mode4_overlays(builder: usize, out_buf: *mut u8, offset_u16: u32, tex_table: usize) {
    let orig_addr = ORIG_PACK_MODE4_OVERLAYS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, *mut u8, u32, usize) = unsafe { std::mem::transmute(orig_addr) };

    unsafe { orig(builder, out_buf, offset_u16, tex_table) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return;
    };
    if !is_pointer(builder) || out_buf.is_null() {
        return;
    }

    let details = desired_details(slot);
    let want_tan = details.tanlines > 0.0 && !matches!(details.tanlines_style, TanlinesStyle::Off);
    let face_tint = swapped_face_mode4_tint(slot);
    if !want_tan && face_tint.is_none() {
        return;
    }

    let count = unsafe { rd::<i32>(builder + 0x7C0) }.unwrap_or(0);
    let mut written = 0usize;
    if count > 0 && count <= 16 {
        for i in 0..(count as usize) {
            let layer = builder + 0x640 + i * 0x80;
            let enabled = unsafe { rd::<u8>(layer + 0x75) }.unwrap_or(0);
            if enabled != 1 {
                continue;
            }
            let Some(mat_ref) = (unsafe { rd::<usize>(layer + 0x60) }) else {
                continue;
            };
            if !is_pointer(mat_ref) {
                continue;
            }
            let Some(tile_mat) = (unsafe { rd::<usize>(mat_ref + 0x40) }) else {
                continue;
            };
            if !is_pointer(tile_mat) {
                continue;
            }
            written += 1;
        }
    }

    let base_ptr = unsafe { out_buf.add((offset_u16 as u16) as usize) };
    let si = slot_idx(slot);

    if want_tan && written > 0 {
        let (tone_hash, base_chromo) = skin_base_chromo_for_slot(slot);
        let tan_d = tanline_delta_for_base(base_chromo);
        let burn_d = sunburn_delta_for_base(base_chromo);

        for e in 0..written {
            let entry = unsafe { base_ptr.add(e * 32) };
            let d0 = unsafe { (entry.add(0x04) as *const f32).read_unaligned() };
            let d1 = unsafe { (entry.add(0x08) as *const f32).read_unaligned() };
            let d2 = unsafe { (entry.add(0x0C) as *const f32).read_unaligned() };

            let replacement = if (d0 - 0.19).abs() < 0.025 && d1 < -1.0 {
                Some(("tan", tan_d))
            } else if d0.abs() < 0.01 && (d2 - 0.48).abs() < 0.03 {
                Some(("sunburn", burn_d))
            } else {
                None
            };

            if let Some((kind, rep)) = replacement {
                unsafe {
                    (entry.add(0x04) as *mut f32).write_unaligned(rep[0]);
                    (entry.add(0x08) as *mut f32).write_unaligned(rep[1]);
                    (entry.add(0x0C) as *mut f32).write_unaligned(rep[2]);
                }
                if LOG_SKINOV_TAN_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let mask_h = unsafe { (entry as *const u32).read_unaligned() };
                    let op = unsafe { (entry.add(0x10) as *const f32).read_unaligned() };
                    tracing::info!(
                        "vi_body [skinov-tan-tune]: slot={} tone={tone_hash:#010x} base=[{:.3},{:.3},{:.3}] kind={kind} mask_h={mask_h:#x} op={op:.2} delta=[{d0:.3},{d1:.3},{d2:.3}]->[{:.3},{:.3},{:.3}]",
                        slot.display_name(),
                        base_chromo[0],
                        base_chromo[1],
                        base_chromo[2],
                        rep[0],
                        rep[1],
                        rep[2]
                    );
                }
            }
        }
    }

    if let Some(tint) = face_tint {
        let zone = unsafe { rd::<u8>(builder + 0xF3C) }.unwrap_or(u8::MAX);
        let packed_cnt = (offset_u16 >> 28) as usize;
        if tint.applies_to_zone(zone) && packed_cnt == written + 1 {
            let entry = unsafe { base_ptr.add(written * 32) };
            unsafe {
                (entry.add(0x00) as *mut u32).write_unaligned(0);
                (entry.add(0x04) as *mut f32).write_unaligned(tint.delta[0]);
                (entry.add(0x08) as *mut f32).write_unaligned(tint.delta[1]);
                (entry.add(0x0C) as *mut f32).write_unaligned(tint.delta[2]);
                (entry.add(0x10) as *mut f32).write_unaligned(1.0f32);
                (entry.add(0x14) as *mut f32).write_unaligned(1.0f32);
                (entry.add(0x18) as *mut u32).write_unaligned(0);
                (entry.add(0x1C) as *mut u32).write_unaligned(0);
            }
            if LOG_SKINOV_FACE_TINT_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!(
                    "vi_body [skinov-face-tint-pack]: slot={} zone={zone} slot_idx={written}/{packed_cnt} off={:#x} delta=[{:+.3},{:+.3},{:+.3}]",
                    slot.display_name(),
                    (offset_u16 as u16) as usize + written * 32,
                    tint.delta[0],
                    tint.delta[1],
                    tint.delta[2]
                );
            }
        }
    }
}

unsafe extern "system" fn hook_pack_mode5_overlays(builder: usize, out_buf: *mut u8, offset_u16: u32, tex_table: usize) {
    let orig_addr = ORIG_PACK_MODE5_OVERLAYS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, *mut u8, u32, usize) = unsafe { std::mem::transmute(orig_addr) };

    unsafe { orig(builder, out_buf, offset_u16, tex_table) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return;
    };
    let si = slot_idx(slot);
    let details = effective_appearance_details(slot, desired_details(slot));
    let has_custom_tone = USER_SKIN_TONE[si].load(Ordering::Relaxed) != 0;
    if details.effective_body_skin_shade().is_none() && !has_custom_tone {
        return;
    }
    if !is_pointer(builder) || out_buf.is_null() {
        return;
    }
    let count = unsafe { rd::<i32>(builder + 0x9D0) }.unwrap_or(0);
    if count <= 0 || count > 16 {
        return;
    }

    let mut written = 0usize;
    for i in 0..(count as usize) {
        let layer = builder + 0x7D0 + i * 0x80;
        let enabled = unsafe { rd::<u8>(layer + 0x75) }.unwrap_or(0);
        if enabled != 1 {
            continue;
        }
        let Some(mat_ref) = (unsafe { rd::<usize>(layer + 0x60) }) else {
            continue;
        };
        if !is_pointer(mat_ref) {
            continue;
        }
        let Some(tile_mat) = (unsafe { rd::<usize>(mat_ref + 0x40) }) else {
            continue;
        };
        if !is_pointer(tile_mat) {
            continue;
        }
        written += 1;
    }
    if written == 0 {
        return;
    }

    let (tone_hash, base_chromo) = skin_base_chromo_for_slot(slot);
    if base_chromo[1] <= 0.05 {
        return;
    }

    let base_ptr = unsafe { out_buf.add((offset_u16 as u16) as usize) };
    for e in 0..written {
        let entry = unsafe { base_ptr.add(e * 0x5C) };
        let d0 = unsafe { (entry as *const f32).read_unaligned() };
        let d1 = unsafe { (entry.add(0x04) as *const f32).read_unaligned() };
        let d2 = unsafe { (entry.add(0x08) as *const f32).read_unaligned() };

        if let Some(rep) = tune_mode5_delta_for_skin([d0, d1, d2], base_chromo) {
            unsafe {
                (entry as *mut f32).write_unaligned(rep[0]);
                (entry.add(0x04) as *mut f32).write_unaligned(rep[1]);
                (entry.add(0x08) as *mut f32).write_unaligned(rep[2]);
            }
            if LOG_SKINOV_MODE5_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!(
                    "vi_body [skinov-mode5-tune]: slot={} tone={tone_hash:#010x} base=[{:.3},{:.3},{:.3}] delta=[{d0:.3},{d1:.3},{d2:.3}]->[{:.3},{:.3},{:.3}]",
                    slot.display_name(),
                    base_chromo[0],
                    base_chromo[1],
                    base_chromo[2],
                    rep[0],
                    rep[1],
                    rep[2]
                );
            }
        }
    }
}

unsafe extern "system" fn hook_pack_mode7_overlays(builder: usize, out_buf: *mut u8, offset_packed: u32, tex_table: usize) {
    let orig_addr = ORIG_PACK_MODE7_OVERLAYS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, *mut u8, u32, usize) = unsafe { std::mem::transmute(orig_addr) };

    unsafe { orig(builder, out_buf, offset_packed, tex_table) };

    let cur_idx = CURRENT_SKINOV_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return;
    };
    let details = desired_details(slot);
    if details.body_oil < 0.005 {
        if swapped_face_mode4_tint(slot).is_some() && is_pointer(builder) && !out_buf.is_null() {
            let count = unsafe { rd::<i32>(builder + 0xC70) }.unwrap_or(0);
            if count == 1 {
                let byte_off = (offset_packed >> 16) as usize;
                let entry = unsafe { out_buf.add(byte_off) };
                let op = unsafe { (entry.add(0x0C) as *const f32).read_unaligned() };
                if op.is_finite() && op > 0.0 && op <= 0.025 {
                    unsafe { (entry.add(0x0C) as *mut f32).write_unaligned(0.0f32) };
                }
            }
        }
        return;
    }
    if !is_pointer(builder) || out_buf.is_null() {
        return;
    }
    let count = unsafe { rd::<i32>(builder + 0xC70) }.unwrap_or(0);
    if count <= 0 || count > 1 {
        return;
    }

    let mut last_valid_op: Option<f32> = None;
    for i in 0..(count as usize) {
        let layer = builder + 0xBF0 + i * 0x80;
        let enabled = unsafe { rd::<u8>(layer + 0x75) }.unwrap_or(0);
        if enabled != 1 {
            continue;
        }
        let Some(mat_ref) = (unsafe { rd::<usize>(layer + 0x60) }) else {
            continue;
        };
        if !is_pointer(mat_ref) {
            continue;
        }
        let Some(tile_mat) = (unsafe { rd::<usize>(mat_ref + 0x40) }) else {
            continue;
        };
        if !is_pointer(tile_mat) {
            continue;
        }
        if let Some(op) = unsafe { rd::<f32>(layer + 0x6C) } {
            if op.is_finite() {
                last_valid_op = Some(op.clamp(0.0, 1.0));
            }
        }
    }
    let Some(layer_op) = last_valid_op else {
        return;
    };

    let byte_off = (offset_packed >> 16) as usize;
    let entry = unsafe { out_buf.add(byte_off) };
    let orig_tile_h = unsafe { (entry.add(0x04) as *const u32).read_unaligned() };
    let orig_rough_h = unsafe { (entry.add(0x08) as *const u32).read_unaligned() };

    if orig_tile_h != 0 && orig_rough_h != 0 {
        CURRENT_GLOSS_OIL_HANDLE.with(|c| c.set(orig_rough_h));
    }
    let cached_gloss = CURRENT_GLOSS_OIL_HANDLE.with(|c| c.get());
    let final_rough_h = if cached_gloss != 0 { cached_gloss } else { orig_rough_h };
    if final_rough_h == 0 {
        return;
    }

    let op = if layer_op > 0.0 { layer_op } else { details.body_oil.clamp(0.0, 1.0) };
    unsafe {
        (entry.add(0x00) as *mut u32).write_unaligned(0);
        (entry.add(0x04) as *mut u32).write_unaligned(0);
        (entry.add(0x08) as *mut u32).write_unaligned(final_rough_h);
        (entry.add(0x0C) as *mut f32).write_unaligned(op);
        if orig_tile_h == 0 && cached_gloss != 0 {
            (entry.add(0x10) as *mut f32).write_unaligned(12.0f32);
            (entry.add(0x14) as *mut f32).write_unaligned(12.0f32);
        }
        (entry.add(0x28) as *mut f32).write_unaligned(1.0f32);
        (entry.add(0x2C) as *mut f32).write_unaligned(1.0f32);
    }

    let si = slot_idx(slot);
    if LOG_SKINOV_OIL_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!(
            "vi_body [skinov-oil]: slot={} count={count} off={byte_off:#x} rough={orig_rough_h:#x}->{final_rough_h:#x} tile={orig_tile_h:#x}->0 op={op:.2}",
            slot.display_name()
        );
    }
}

#[inline]
fn srgb_to_linear_u8(c: u8) -> u8 {
    let s = (c as f32) / 255.0;
    let lin = if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) };
    (lin * 255.0).round().clamp(0.0, 255.0) as u8
}

#[inline]
fn pack_linear_rgb(srgb: [u8; 3]) -> u32 {
    let r = srgb_to_linear_u8(srgb[0]) as u32;
    let g = srgb_to_linear_u8(srgb[1]) as u32;
    let b = srgb_to_linear_u8(srgb[2]) as u32;
    (b << 16) | (g << 8) | r
}

#[inline]
fn facepaint_dec_hash_to_slot(hash: u32) -> Option<usize> {
    FACEPAINT_DEC_HASH.iter().position(|&h| h == hash)
}

#[inline]
fn is_our_facepaint_dec(ptr: usize) -> bool {
    let base_addr = FACEPAINT_DECO_POOL.0.get() as usize;
    let stride = std::mem::size_of::<FacepaintDecoSlot>();
    let total = stride * 4 * DECO_RING_PER_SLOT;
    ptr >= base_addr && ptr < base_addr + total && (ptr - base_addr) % stride == 0
}

#[inline]
fn read_le_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

#[inline]
fn write_le_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_le_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_le_u64(buf: &mut [u8], off: usize, v: u64) {
    buf[off..off + 8].copy_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_le_f32(buf: &mut [u8], off: usize, v: f32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn lookup_texture_by_hash(hash: u64) -> (usize, u32) {
    let b = base();
    if b == 0 || hash == 0 {
        return (0, 0);
    }
    let f: unsafe extern "system" fn(u64) -> usize = unsafe { std::mem::transmute(b + rva::RVA_LOOKUP_TEXTURE_BY_HASH) };
    let ptr = unsafe { f(hash) };
    if is_pointer(ptr) {
        let first = unsafe { rd::<u32>(ptr) }.unwrap_or(0);
        (ptr, first)
    } else {
        (ptr, 0)
    }
}

fn observe_retail_head_deco(dec: usize) {
    if !is_pointer(dec) || is_our_facepaint_dec(dec) {
        return;
    }
    if unsafe { rd::<u32>(dec + 0x6C) } != Some(DECO_CAT_HEADS) {
        return;
    }
    if LOG_FACEPAINT_LIVE_HEAD_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        let name = unsafe { rd::<u32>(dec + 0x04) }.unwrap_or(0);
        let ch_mask = unsafe { rd::<u32>(dec + 0x08) }.unwrap_or(0);
        let f0c = unsafe { rd::<u32>(dec + 0x0C) }.unwrap_or(0);
        let grp = unsafe { rd::<i32>(dec + 0x68) }.unwrap_or(-1);
        let r0 = unsafe { rd::<u16>(dec + 0x96) }.unwrap_or(0);
        let r1 = unsafe { rd::<u16>(dec + 0x98) }.unwrap_or(0);
        let r2 = unsafe { rd::<u16>(dec + 0x9A) }.unwrap_or(0);
        tracing::info!(
            "vi_body [facepaint-livehead]: retail heads dec={dec:#x} name={name:#010x} grp={grp} ch_mask={ch_mask:#x} f0c={f0c:#010x} res=[{r0},{r1},{r2}]"
        );
    }
}

fn ped_deco_store_arr_ptr() -> usize {
    let b = base();
    if b == 0 {
        return 0;
    }
    let store = unsafe { rd::<usize>(b + rva::RVA_PED_DECO_STORE_PTR) }.unwrap_or(0);
    if !is_pointer(store) {
        return 0;
    }
    unsafe { rd::<usize>(store + 0x10) }.unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DecoTattooZone {
    Head,
    LeftArm,
    RightArm,
    Hands,
    Chest,
    Back,
    LeftLeg,
    RightLeg,
}

const DECO_CAT_UPPER_VAL: u32 = 0x3817_131D;
const DECO_CAT_LOWER_VAL: u32 = 0x4492_5BFD;

#[inline]
pub fn classify_deco_zone_fields(
    cat: u32,
    record_uv: u32,
    layer0_mode: u32,
    z00: f32,
    z11: f32,
    z20: f32,
    z21: f32,
) -> Option<DecoTattooZone> {
    let cu = if z00.is_finite() && z00.abs() > 1e-6 && z20.is_finite() { (0.5 - z20) / z00 } else { 0.5 };
    let cv = if z11.is_finite() && z11.abs() > 1e-6 && z21.is_finite() { (0.5 - z21) / z11 } else { 0.5 };
    match cat {
        DECO_CAT_HEADS => Some(DecoTattooZone::Head),
        DECO_CAT_LOWER_VAL => Some(if cu >= 0.5 { DecoTattooZone::LeftLeg } else { DecoTattooZone::RightLeg }),
        DECO_CAT_UPPER_VAL => {
            if record_uv == 2 {
                return Some(DecoTattooZone::Hands);
            }
            match layer0_mode {
                2 => Some(DecoTattooZone::Chest),
                3 => Some(DecoTattooZone::Back),
                4 | 5 => Some(if cu >= 0.5 { DecoTattooZone::LeftArm } else { DecoTattooZone::RightArm }),
                _ => {
                    if cv < 0.44 {
                        Some(if cu >= 0.5 { DecoTattooZone::LeftArm } else { DecoTattooZone::RightArm })
                    } else if cu >= 0.5 {
                        Some(DecoTattooZone::Back)
                    } else {
                        Some(DecoTattooZone::Chest)
                    }
                }
            }
        }
        _ => None,
    }
}

unsafe fn read_deco_zone(dec: usize) -> Option<DecoTattooZone> {
    if !is_pointer(dec) {
        return None;
    }
    let cat = unsafe { rd::<u32>(dec + 0x6C) }?;
    let record_uv = unsafe { rd::<u32>(dec + 0x0C) }.unwrap_or(1);
    let z00 = unsafe { rd::<f32>(dec + 0x20) }.unwrap_or(1.0);
    let z11 = unsafe { rd::<f32>(dec + 0x34) }.unwrap_or(1.0);
    let z20 = unsafe { rd::<f32>(dec + 0x40) }.unwrap_or(0.0);
    let z21 = unsafe { rd::<f32>(dec + 0x44) }.unwrap_or(0.0);
    let lcnt = unsafe { rd::<u32>(dec + 0xA4) }.unwrap_or(0);
    let lptr = unsafe { rd::<usize>(dec + 0xA8) }.unwrap_or(0);
    let layer0_mode = if lcnt > 0 && is_pointer(lptr) { unsafe { rd::<u32>(lptr + 0xDC) }.unwrap_or(0) } else { 0 };
    classify_deco_zone_fields(cat, record_uv, layer0_mode, z00, z11, z20, z21)
}

pub fn lookup_retail_deco_zone(deco_hash: u32) -> Option<DecoTattooZone> {
    let b = base();
    if b == 0 || deco_hash == 0 {
        return None;
    }
    let store = unsafe { rd::<usize>(b + rva::RVA_PED_DECO_STORE_PTR) }.unwrap_or(0);
    if !is_pointer(store) {
        return None;
    }
    let orig_find = ORIG_FIND_PED_DECORATION.load(Ordering::Acquire);
    let find_fn: unsafe extern "system" fn(u32, usize, u32) -> usize = if orig_find != 0 {
        unsafe { std::mem::transmute(orig_find) }
    } else {
        unsafe { std::mem::transmute(b + rva::RVA_FIND_PED_DECORATION) }
    };
    let count = unsafe { rd::<u32>(store + 0x0C) }.unwrap_or(0);
    let arr = unsafe { rd::<usize>(store + 0x10) }.unwrap_or(0);
    if count > 0 && is_pointer(arr) {
        let dec = unsafe { find_fn(count, arr, deco_hash) };
        if let Some(z) = unsafe { read_deco_zone(dec) } {
            return Some(z);
        }
    }
    let set_count = unsafe { rd::<u32>(store + 0x1C) }.unwrap_or(0);
    let set_arr = unsafe { rd::<usize>(store + 0x20) }.unwrap_or(0);
    if set_count > 0 && is_pointer(set_arr) && count > 0 && is_pointer(arr) {
        let find_set: unsafe extern "system" fn(u32, usize, u32) -> usize = unsafe { std::mem::transmute(b + 0x025D_C970) };
        let set_ptr = unsafe { find_set(set_count, set_arr, deco_hash) };
        if is_pointer(set_ptr) {
            let m_cnt = unsafe { rd::<u32>(set_ptr + 0x0C) }.unwrap_or(0).min(16) as usize;
            let m_ptr = unsafe { rd::<usize>(set_ptr + 0x10) }.unwrap_or(0);
            if m_cnt > 0 && is_pointer(m_ptr) {
                let mut found_head = false;
                for i in 0..m_cnt {
                    let mh = unsafe { rd::<u32>(m_ptr + i * 4) }.unwrap_or(0);
                    if mh == 0 {
                        continue;
                    }
                    let dec = unsafe { find_fn(count, arr, mh) };
                    if let Some(z) = unsafe { read_deco_zone(dec) } {
                        if z != DecoTattooZone::Head {
                            return Some(z);
                        }
                        found_head = true;
                    }
                }
                if found_head {
                    return Some(DecoTattooZone::Head);
                }
            }
        }
    }
    None
}

fn find_retail_head_template(count: u32, arr: usize) -> Option<(usize, usize)> {
    if count == 0 || !is_pointer(arr) {
        return None;
    }
    let n = (count as usize).min(16384);
    let mut fallback: Option<(usize, usize)> = None;
    for i in 0..n {
        let dec = arr + i * DECO_STRUCT_SIZE;
        let name = unsafe { rd::<u32>(dec + 0x04) }.unwrap_or(0);
        let cat = unsafe { rd::<u32>(dec + 0x6C) }.unwrap_or(0);
        if cat != DECO_CAT_HEADS {
            continue;
        }
        let lcnt = unsafe { rd::<u32>(dec + 0xA4) }.unwrap_or(0);
        let lptr = unsafe { rd::<usize>(dec + 0xA8) }.unwrap_or(0);
        if lcnt == 0 || !is_pointer(lptr) {
            continue;
        }
        let extra_a = unsafe { rd::<u64>(dec + 0x70) }.unwrap_or(1);
        let extra_b = unsafe { rd::<u64>(dec + 0x78) }.unwrap_or(1);
        let extra_c = unsafe { rd::<u64>(dec + 0x80) }.unwrap_or(1);
        let extra_d = unsafe { rd::<u64>(dec + 0x88) }.unwrap_or(1);
        if extra_a != 0 || extra_b != 0 || extra_c != 0 || extra_d != 0 {
            continue;
        }
        if name == RETAIL_HEAD_TEMPLATE_HASH {
            return Some((dec, lptr));
        }
        if fallback.is_none() && unsafe { rd::<i32>(dec + 0x68) }.unwrap_or(-1) == 2 {
            fallback = Some((dec, lptr));
        }
    }
    fallback
}

#[inline]
fn non_identity_facepaint_uv(uv: [f32; 4]) -> [f32; 4] {
    let [su, sv, tu, tv] = uv;
    if su == 1.0 && sv == 1.0 && tu == 0.0 && tv == 0.0 { [1.00001, sv, tu, tv] } else { uv }
}

fn prepare_facepaint_dec(si: usize, store_count: u32, store_arr: usize) -> usize {
    let Some(slot) = slot_from_idx(si as u8) else {
        return 0;
    };
    let details = desired_details(slot);
    let fp_packed = details.pack_facepaint_u32();
    if fp_packed == 0 || details.facepaint_style == FacepaintStyle::Off {
        return 0;
    }
    let layer_specs = details.facepaint_style.layers();
    if layer_specs.is_empty() || layer_specs.len() > DECO_MAX_LAYERS {
        return 0;
    }

    let (dec_addr, built_info) = {
        let mut meta = FACEPAINT_POOL_META.lock().unwrap_or_else(|e| e.into_inner());

        if !meta.template_ready {
            let Some((tmpl_dec, tmpl_layer)) = find_retail_head_template(store_count, store_arr) else {
                return 0;
            };
            unsafe {
                std::ptr::copy_nonoverlapping(tmpl_dec as *const u8, meta.template_dec.as_mut_ptr(), DECO_STRUCT_SIZE);
                std::ptr::copy_nonoverlapping(tmpl_layer as *const u8, meta.template_layer.as_mut_ptr(), DECO_LAYER_SIZE);
            }
            meta.template_ready = true;
            let t_ch = read_le_u32(&meta.template_dec, 0x08);
            let t_0c = read_le_u32(&meta.template_dec, 0x0C);
            tracing::info!(
                "vi_body [facepaint-deco]: cloned retail heads template dec={tmpl_dec:#x} layer={tmpl_layer:#x} ch_mask={t_ch:#x} f0c={t_0c:#010x}"
            );
        }

        let eff_ch_mask = FACEPAINT_CH_MASK;
        let eff_f0c = read_le_u32(&meta.template_dec, 0x0C);

        if meta.active_packed[si] == fp_packed
            && meta.active_ch_mask[si] == eff_ch_mask
            && meta.active_f0c[si] == eff_f0c
            && meta.active_ptr[si] != 0
        {
            return meta.active_ptr[si];
        }

        let ring_idx = meta.next_ring[si];
        meta.next_ring[si] = (ring_idx + 1) % DECO_RING_PER_SLOT;

        let slot_ptr: *mut FacepaintDecoSlot =
            unsafe { &mut (*FACEPAINT_DECO_POOL.0.get())[si][ring_idx] as *mut FacepaintDecoSlot };
        let dec_addr = slot_ptr as usize;
        let layers_addr = unsafe { (&(*slot_ptr).layers) as *const _ as usize };
        let n_layers = layer_specs.len();
        let custom_rgb = details.facepaint_color.rgb();
        let ce1_finish = details.facepaint_finish.const_extra_1();
        let fp_op = details.facepaint_opacity.clamp(0.0, 1.0);
        let layer_flags = FACEPAINT_FLAG_CONST_MATERIAL;
        let res_arr: [u16; 5] = [1024, 0, 512, 0, 0];

        unsafe {
            let dst = &mut *slot_ptr;
            dst.dec.copy_from_slice(&meta.template_dec);
            write_le_u32(&mut dst.dec, 0x04, FACEPAINT_DEC_HASH[si]);
            write_le_u32(&mut dst.dec, 0x08, eff_ch_mask);
            write_le_u32(&mut dst.dec, 0x0C, eff_f0c);
            write_le_u32(&mut dst.dec, 0x54, 0.0f32.to_bits());
            write_le_u32(&mut dst.dec, 0x68, 2);
            write_le_u32(&mut dst.dec, 0x6C, DECO_CAT_HEADS);
            write_le_u64(&mut dst.dec, 0x70, 0);
            write_le_u64(&mut dst.dec, 0x78, 0);
            write_le_u64(&mut dst.dec, 0x80, 0);
            write_le_u64(&mut dst.dec, 0x88, 0);
            for c in 0..5 {
                write_le_u16(&mut dst.dec, 0x96 + c * 2, res_arr[c]);
            }
            write_le_u32(&mut dst.dec, 0xA0, n_layers as u32);
            write_le_u32(&mut dst.dec, 0xA4, n_layers as u32);
            write_le_u64(&mut dst.dec, 0xA8, layers_addr as u64);
            let base_uid =
                0xFA5E_0000_0000_0000u64 | ((si as u64) << 44) | (((eff_ch_mask & 0x1F) as u64) << 36) | (fp_packed as u64);
            let f0c_mix = ((eff_f0c as u64).wrapping_mul(0x9E37_79B9) & 0x000F_FFFF) << 28;
            let cache_uid = base_uid ^ f0c_mix;
            write_le_u64(&mut dst.dec, 0xC0, cache_uid);

            for (li, spec) in layer_specs.iter().enumerate() {
                let lbuf = &mut dst.layers[li];
                lbuf.copy_from_slice(&meta.template_layer);
                write_le_u64(lbuf, 0x00, 0);
                write_le_u64(lbuf, 0x08, spec.mask_hash);
                write_le_u64(lbuf, 0x10, 0);
                write_le_u64(lbuf, 0x18, 0);
                write_le_u64(lbuf, 0x20, 0);
                write_le_u64(lbuf, 0x28, 0);
                write_le_u32(lbuf, 0x30, 0);
                write_le_u32(lbuf, 0x34, FACEPAINT_FLAT_NORMAL);
                write_le_u32(lbuf, 0x38, ce1_finish);

                let srgb = match custom_rgb {
                    Some([r, g, b]) => [
                        ((r as f32) * spec.custom_scale).round().clamp(0.0, 255.0) as u8,
                        ((g as f32) * spec.custom_scale).round().clamp(0.0, 255.0) as u8,
                        ((b as f32) * spec.custom_scale).round().clamp(0.0, 255.0) as u8,
                    ],
                    None => spec.default_srgb,
                };
                let lin_rgb = pack_linear_rgb(srgb);
                let gpu_magic = match spec.mask_channel {
                    FacepaintMaskChannel::Alpha => FACEPAINT_GPU_MAGIC_ALPHA,
                    FacepaintMaskChannel::Red => FACEPAINT_GPU_MAGIC_RED,
                };
                write_le_u32(lbuf, 0x3C, lin_rgb);
                write_le_u32(lbuf, 0x40, gpu_magic);
                match spec.mask_channel {
                    FacepaintMaskChannel::Alpha => {
                        write_le_u32(lbuf, 0x44, 0xFF00_0000);
                        write_le_u32(lbuf, 0x48, 0);
                        write_le_u32(lbuf, 0x4C, 0);
                    }
                    FacepaintMaskChannel::Red => {
                        write_le_u32(lbuf, 0x44, 0);
                        write_le_u32(lbuf, 0x48, 0xFF00_0000);
                        write_le_u32(lbuf, 0x4C, 0);
                    }
                }

                write_le_u32(lbuf, 0xD0, layer_flags);
                write_le_f32(lbuf, 0xD4, fp_op);
                write_le_f32(lbuf, 0xD8, 1.0);

                let [su, sv, tu, tv] = non_identity_facepaint_uv(spec.uv_transform);
                let uv_mat: [f32; 12] = [su, 0.0, 0.0, 0.0, 0.0, sv, 0.0, 0.0, tu, tv, 1.0, 0.0];
                for (k, &v) in uv_mat.iter().enumerate() {
                    write_le_f32(lbuf, 0xE0 + k * 4, v);
                }
                for k in 0..5 {
                    write_le_u32(lbuf, 0x120 + k * 4, 0);
                }
            }
        }

        meta.active_packed[si] = fp_packed;
        meta.active_ch_mask[si] = eff_ch_mask;
        meta.active_f0c[si] = eff_f0c;
        meta.active_ptr[si] = dec_addr;

        (dec_addr, (n_layers, ring_idx, eff_ch_mask, eff_f0c, layer_flags, res_arr, fp_op))
    };

    if LOG_FACEPAINT_DECO_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        let (n_layers, ring_idx, eff_ch_mask, eff_f0c, layer_flags, res_arr, fp_op) = built_info;
        let tex0_hash = layer_specs[0].mask_hash;
        let (tex0_ptr, tex0_u32) = lookup_texture_by_hash(tex0_hash);
        tracing::info!(
            "vi_body [facepaint-deco]: built slot={} style={:?} color={:?} finish={:?} op={fp_op:.2} layers={n_layers} ring={ring_idx} ptr={dec_addr:#x} ch_mask={eff_ch_mask:#x} f0c={eff_f0c:#010x} lflags={layer_flags:#x} res=[{},{},{}] tex0={tex0_hash:#018x} lookup={tex0_ptr:#x}({tex0_u32:#x})",
            slot.display_name(),
            details.facepaint_style,
            details.facepaint_color,
            details.facepaint_finish,
            res_arr[0],
            res_arr[1],
            res_arr[2],
        );
    }

    dec_addr
}

unsafe extern "system" fn hook_collect_ped_decorations(
    dec_hashes: *mut AtArrMutU32,
    dec_opacities: *mut AtArrMutF32,
    flag: u32,
    item_hash: u32,
    variant: u32,
) {
    let orig_addr = ORIG_COLLECT_PED_DECORATIONS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(*mut AtArrMutU32, *mut AtArrMutF32, u32, u32, u32) =
        unsafe { std::mem::transmute(orig_addr) };

    unsafe { orig(dec_hashes, dec_opacities, flag, item_hash, variant) };

    let Some((slot, zone)) = classify_body_item(item_hash) else {
        return;
    };
    if zone != 1 {
        return;
    }
    let details = desired_details(slot);
    if details.facepaint_style == FacepaintStyle::Off || details.facepaint_opacity < 0.005 {
        return;
    }
    if dec_hashes.is_null() || dec_opacities.is_null() {
        return;
    }
    let fp_hash = FACEPAINT_DEC_HASH[slot_idx(slot)];

    unsafe {
        let h_cap = (*dec_hashes).cap as usize;
        let h_cnt = (*dec_hashes).count as usize;
        let h_data = (*dec_hashes).data;
        let o_cap = (*dec_opacities).cap as usize;
        let o_cnt = (*dec_opacities).count as usize;
        let o_data = (*dec_opacities).data;
        if h_cnt != o_cnt || !is_pointer(h_data as usize) || !is_pointer(o_data as usize) {
            return;
        }
        let existing = std::slice::from_raw_parts(h_data, h_cnt);
        if existing.contains(&fp_hash) {
            return;
        }
        if h_cnt < h_cap && o_cnt < o_cap {
            *h_data.add(h_cnt) = fp_hash;
            (*dec_hashes).count = (h_cnt + 1) as u32;
            *o_data.add(o_cnt) = 1.0f32;
            (*dec_opacities).count = (o_cnt + 1) as u32;
            if LOG_FACEPAINT_COLLECT_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!(
                    "vi_body [facepaint-collect]: slot={} injected={fp_hash:#010x} cnt={}->{}/cap={h_cap}",
                    slot.display_name(),
                    h_cnt,
                    h_cnt + 1
                );
            }
        }
    }
}

unsafe extern "system" fn hook_find_ped_decoration(count: u32, arr: usize, hash: u32) -> usize {
    if let Some(si) = facepaint_dec_hash_to_slot(hash) {
        let store_arr = ped_deco_store_arr_ptr();
        if store_arr == 0 || arr == store_arr {
            let ptr = prepare_facepaint_dec(si, count, arr);
            if ptr != 0 {
                return ptr;
            }
        }
    }
    let orig_addr = ORIG_FIND_PED_DECORATION.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(u32, usize, u32) -> usize = unsafe { std::mem::transmute(orig_addr) };
    let res = unsafe { orig(count, arr, hash) };
    if res != 0 {
        observe_retail_head_deco(res);
    }
    res
}

unsafe extern "system" fn hook_can_skip_deco_bake(dec: usize) -> u8 {
    if is_our_facepaint_dec(dec) {
        return 0;
    }
    let orig_addr = ORIG_CAN_SKIP_DECO_BAKE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(usize) -> u8 = unsafe { std::mem::transmute(orig_addr) };
    unsafe { orig(dec) }
}

unsafe extern "system" fn hook_ped_deco_compose(
    mgr: usize,
    out_list: usize,
    decs: *const SlicePtr,
    ops: *const SliceF32,
    a5: u32,
) {
    let orig_addr = ORIG_PED_DECO_COMPOSE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, usize, *const SlicePtr, *const SliceF32, u32) =
        unsafe { std::mem::transmute(orig_addr) };

    if !decs.is_null() && !ops.is_null() {
        let d_len = unsafe { (*decs).len as usize };
        let o_len = unsafe { (*ops).len as usize };
        let d_ptr = unsafe { (*decs).ptr };
        let o_ptr = unsafe { (*ops).ptr };
        if d_len >= 1 && d_len <= 32 && d_len == o_len && is_pointer(d_ptr as usize) && is_pointer(o_ptr as usize) {
            let d_slice = unsafe { std::slice::from_raw_parts(d_ptr, d_len) };
            if let Some(fp_idx) = d_slice.iter().position(|&p| is_our_facepaint_dec(p)) {
                let o_slice = unsafe { std::slice::from_raw_parts(o_ptr, o_len) };
                let mut local_decs = [0usize; 32];
                let mut local_ops = [0.0f32; 32];
                let mut out_n = 0usize;
                let fp_dec = d_slice[fp_idx];

                for i in 0..d_len {
                    if i == fp_idx {
                        continue;
                    }
                    if unsafe { rd::<u32>(d_slice[i] + 0x6C) } != Some(DECO_CAT_HEADS) {
                        local_decs[out_n] = d_slice[i];
                        local_ops[out_n] = o_slice[i];
                        out_n += 1;
                    }
                }
                for i in 0..d_len {
                    if i == fp_idx {
                        continue;
                    }
                    let cat = unsafe { rd::<u32>(d_slice[i] + 0x6C) };
                    let grp = unsafe { rd::<i32>(d_slice[i] + 0x68) };
                    if cat == Some(DECO_CAT_HEADS) && grp != Some(2) {
                        local_decs[out_n] = d_slice[i];
                        local_ops[out_n] = o_slice[i];
                        out_n += 1;
                    }
                }
                let fp_out_idx = out_n;
                local_decs[out_n] = fp_dec;
                local_ops[out_n] = 1.0f32;
                out_n += 1;
                for i in 0..d_len {
                    if i == fp_idx {
                        continue;
                    }
                    let cat = unsafe { rd::<u32>(d_slice[i] + 0x6C) };
                    let grp = unsafe { rd::<i32>(d_slice[i] + 0x68) };
                    if cat == Some(DECO_CAT_HEADS) && grp == Some(2) {
                        local_decs[out_n] = d_slice[i];
                        local_ops[out_n] = o_slice[i];
                        out_n += 1;
                    }
                }

                if LOG_FACEPAINT_COMPOSE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    tracing::info!(
                        "vi_body [facepaint-compose]: d_len={d_len} out_n={out_n} fp_idx={fp_idx}->fp_out={fp_out_idx} fp={fp_dec:#x}"
                    );
                }

                let new_decs = SlicePtr { ptr: local_decs.as_ptr(), len: out_n as u32, _pad: 0 };
                let new_ops = SliceF32 { ptr: local_ops.as_ptr(), len: out_n as u32, _pad: 0 };
                unsafe { orig(mgr, out_list, &new_decs, &new_ops, a5) };
                return;
            }
        }
    }

    unsafe { orig(mgr, out_list, decs, ops, a5) };
}

unsafe extern "system" fn hook_apply_ped_decorations(comp_ctx: usize, ped_var: usize, flag: u32) {
    let orig_addr = ORIG_APPLY_PED_DECORATIONS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, usize, u32) = unsafe { std::mem::transmute(orig_addr) };

    let prev_slot = CURRENT_DECO_APPLY_SLOT.with(|c| c.get());
    let prev_inj = CURRENT_DECO_APPLY_INJECTED.with(|c| c.get());

    if let Some(slot) = identify_slot_from_ped_var(ped_var) {
        let details = desired_details(slot);
        if details.facepaint_style != FacepaintStyle::Off && details.facepaint_opacity >= 0.005 {
            CURRENT_DECO_APPLY_SLOT.with(|c| c.set(slot_idx(slot) as u8));
            CURRENT_DECO_APPLY_INJECTED.with(|c| c.set(false));
            if LOG_FACEPAINT_APPLY_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                tracing::info!("vi_body [facepaint-apply]: slot={} ped_var={ped_var:#x} flag={flag}", slot.display_name());
            }
        } else {
            CURRENT_DECO_APPLY_SLOT.with(|c| c.set(u8::MAX));
            CURRENT_DECO_APPLY_INJECTED.with(|c| c.set(false));
        }
    } else {
        CURRENT_DECO_APPLY_SLOT.with(|c| c.set(u8::MAX));
        CURRENT_DECO_APPLY_INJECTED.with(|c| c.set(false));
    }

    unsafe { orig(comp_ctx, ped_var, flag) };

    CURRENT_DECO_APPLY_SLOT.with(|c| c.set(prev_slot));
    CURRENT_DECO_APPLY_INJECTED.with(|c| c.set(prev_inj));
}

unsafe extern "system" fn hook_get_item_tag_hashes(
    tbl_idx: u32,
    item_hash: u32,
    tag_hash: u32,
    out_hashes: *mut AtArrMutU32,
) -> u8 {
    let orig_addr = ORIG_GET_ITEM_TAG_HASHES.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(u32, u32, u32, *mut AtArrMutU32) -> u8 = unsafe { std::mem::transmute(orig_addr) };

    let ret = unsafe { orig(tbl_idx, item_hash, tag_hash, out_hashes) };

    if tag_hash != DECO_TAG_HASH || out_hashes.is_null() {
        return ret;
    }
    let cur_idx = CURRENT_DECO_APPLY_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return ret;
    };
    if CURRENT_DECO_APPLY_INJECTED.with(|c| c.get()) {
        return ret;
    }
    let Some((item_slot, _zone)) = classify_body_item(item_hash) else {
        return ret;
    };
    if item_slot != slot {
        return ret;
    }

    let fp_hash = FACEPAINT_DEC_HASH[cur_idx as usize];
    unsafe {
        let cap = (*out_hashes).cap as usize;
        let cnt = (*out_hashes).count as usize;
        let data = (*out_hashes).data;
        if !is_pointer(data as usize) || cnt >= cap {
            return ret;
        }
        let existing = std::slice::from_raw_parts(data, cnt);
        if !existing.contains(&fp_hash) {
            *data.add(cnt) = fp_hash;
            (*out_hashes).count = (cnt + 1) as u32;
        }
        CURRENT_DECO_APPLY_INJECTED.with(|c| c.set(true));
        if LOG_FACEPAINT_TAG_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
            tracing::info!(
                "vi_body [facepaint-tag]: slot={} item={item_hash:#010x} injected={fp_hash:#010x} cnt={}->{}/cap={cap} orig_ret={ret}",
                slot.display_name(),
                cnt,
                cnt + 1
            );
        }
    }
    1
}

fn reorder_bake_entries_layer0(entries: &mut [DecoEntry16]) -> Option<usize> {
    let fp_idx = entries.iter().position(|e| is_our_facepaint_dec(e.dec))?;
    if fp_idx > 0 {
        let fp = entries[fp_idx];
        for k in (0..fp_idx).rev() {
            entries[k + 1] = entries[k];
        }
        entries[0] = fp;
    }
    entries[0].opacity = 1.0f32;
    Some(fp_idx)
}

unsafe extern "system" fn hook_enqueue_deco_bake(
    mgr: usize,
    uid_ptr: usize,
    decs_span: *const DecoEntrySpan,
    target_sp: usize,
    a5: usize,
    a6: usize,
    a7: usize,
    a8: usize,
    a9: usize,
    a10: usize,
) {
    let orig_addr = ORIG_ENQUEUE_DECO_BAKE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, usize, *const DecoEntrySpan, usize, usize, usize, usize, usize, usize, usize) =
        unsafe { std::mem::transmute(orig_addr) };

    if !decs_span.is_null() {
        let count = unsafe { (*decs_span).count as usize };
        let ptr = unsafe { (*decs_span).ptr };
        if count >= 1 && count <= 32 && is_pointer(ptr as usize) {
            let slice = unsafe { std::slice::from_raw_parts(ptr, count) };
            if slice.iter().any(|e| is_our_facepaint_dec(e.dec)) {
                let mut local = [DecoEntry16 { dec: 0, opacity: 0.0, pad: 0 }; 32];
                local[..count].copy_from_slice(slice);
                let fp_idx = reorder_bake_entries_layer0(&mut local[..count]).unwrap_or(0);

                let mut stream_idx: isize = -1;
                if is_pointer(a10) {
                    let s_arr = a10 as *mut AtArrSharedPtr;
                    let s_cnt = unsafe { (*s_arr).count as usize };
                    let s_data = unsafe { (*s_arr).data };
                    if s_cnt >= 1 && s_cnt <= 32 && is_pointer(s_data as usize) {
                        let s_slice = unsafe { std::slice::from_raw_parts_mut(s_data, s_cnt) };
                        if let Some(si) = s_slice.iter().position(|e| is_our_facepaint_dec(e[0])) {
                            stream_idx = si as isize;
                            if si > 0 {
                                let fp_sp = s_slice[si];
                                for k in (0..si).rev() {
                                    s_slice[k + 1] = s_slice[k];
                                }
                                s_slice[0] = fp_sp;
                            }
                        }
                    }
                }

                if LOG_FACEPAINT_ENQUEUE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let fp_dec = local[0].dec;
                    let fp_ch = unsafe { rd::<u32>(fp_dec + 0x08) }.unwrap_or(0);
                    let fp_0c = unsafe { rd::<u32>(fp_dec + 0x0C) }.unwrap_or(0);
                    let (oth_ch, oth_0c) = if count >= 2 && is_pointer(local[1].dec) {
                        (
                            unsafe { rd::<u32>(local[1].dec + 0x08) }.unwrap_or(0),
                            unsafe { rd::<u32>(local[1].dec + 0x0C) }.unwrap_or(0),
                        )
                    } else {
                        (0, 0)
                    };
                    let target_ptr = if is_pointer(target_sp) { unsafe { rd::<usize>(target_sp) }.unwrap_or(0) } else { 0 };
                    tracing::info!(
                        "vi_body [facepaint-enqueue]: n={count} fp_idx={fp_idx}->0 stream_idx={stream_idx} fp_ch={fp_ch:#x} fp_0c={fp_0c:#010x} oth_ch={oth_ch:#x} oth_0c={oth_0c:#010x} target={target_ptr:#x}"
                    );
                }

                let new_span = DecoEntrySpan { ptr: local.as_ptr(), count: count as u32, _pad: 0 };
                unsafe { orig(mgr, uid_ptr, &new_span, target_sp, a5, a6, a7, a8, a9, a10) };
                return;
            }
        }
    }

    unsafe { orig(mgr, uid_ptr, decs_span, target_sp, a5, a6, a7, a8, a9, a10) };
}

fn find_fp_in_mgr_requests(mgr: usize) -> Option<(usize, u32, usize, bool, u32, u32, u16, usize)> {
    if !is_pointer(mgr) {
        return None;
    }
    let req_cnt = unsafe { rd::<u32>(mgr + 0x04) }.unwrap_or(0) as usize;
    if req_cnt == 0 || req_cnt > 128 {
        return None;
    }
    let req_arr = unsafe { rd::<usize>(mgr + 0x08) }.unwrap_or(0);
    if !is_pointer(req_arr) {
        return None;
    }
    for ri in 0..req_cnt {
        let req = req_arr + ri * 0x158;
        let n_decs = unsafe { rd::<u32>(req + 0x0C) }.unwrap_or(0);
        if n_decs == 0 || n_decs > 32 {
            continue;
        }
        let decs_ptr = unsafe { rd::<usize>(req + 0x10) }.unwrap_or(0);
        if !is_pointer(decs_ptr) {
            continue;
        }
        for di in 0..(n_decs as usize) {
            let dp = unsafe { rd::<usize>(decs_ptr + di * 16) }.unwrap_or(0);
            if is_our_facepaint_dec(dp) {
                let dec0 = unsafe { rd::<usize>(decs_ptr) }.unwrap_or(0);
                let dec0_is_fp = dec0 == dp;
                let dec0_ch = if is_pointer(dec0) { unsafe { rd::<u32>(dec0 + 0x08) }.unwrap_or(0) } else { 0 };
                let tex0_h = unsafe { rd::<u32>(dp + DECO_STRUCT_SIZE + 0x120) }.unwrap_or(0);
                let res0 = unsafe { rd::<u16>(req + 0x144) }.unwrap_or(0);
                let target = unsafe { rd::<usize>(req + 0x128) }.unwrap_or(0);
                return Some((ri, n_decs, dp, dec0_is_fp, dec0_ch, tex0_h, res0, target));
            }
        }
    }
    None
}

fn deco_mgr_bucket_counts(mgr: usize) -> [u32; 5] {
    const BUCKETS: [usize; 5] = [0x30, 0x40, 0x50, 0x60, 0x70];
    let mut out = [0u32; 5];
    if !is_pointer(mgr) {
        return out;
    }
    for (i, &off) in BUCKETS.iter().enumerate() {
        out[i] = unsafe { rd::<u32>(mgr + off + 0x04) }.unwrap_or(0);
    }
    out
}

unsafe extern "system" fn hook_update_deco_jobs(mgr: usize) {
    let orig_addr = ORIG_UPDATE_DECO_JOBS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize) = unsafe { std::mem::transmute(orig_addr) };

    let before = find_fp_in_mgr_requests(mgr);
    let b_before = if before.is_some() { deco_mgr_bucket_counts(mgr) } else { [0; 5] };

    unsafe { orig(mgr) };

    if let Some((ri, n_decs, fp_dec, dec0_is_fp, dec0_ch, tex0_before, res0, target)) = before {
        if LOG_FACEPAINT_UPDATE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
            let still_pending = find_fp_in_mgr_requests(mgr).is_some();
            let tex0_after = unsafe { rd::<u32>(fp_dec + DECO_STRUCT_SIZE + 0x120) }.unwrap_or(0);
            let b_after = deco_mgr_bucket_counts(mgr);
            tracing::info!(
                "vi_body [facepaint-update]: req={ri} n_decs={n_decs} dec0_fp={dec0_is_fp} dec0_ch={dec0_ch:#x} res0={res0} target={target:#x} tex0_h={tex0_before:#x}->{tex0_after:#x} still_pending={still_pending} buckets={b_before:?}->{b_after:?}"
            );
        }
    }
}

unsafe extern "system" fn hook_render_decoration_blend(mgr: usize) {
    let orig_addr = ORIG_RENDER_DECORATION_BLEND.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize) = unsafe { std::mem::transmute(orig_addr) };

    if is_pointer(mgr) {
        const BUCKET_OFFS: [usize; 5] = [0x30, 0x40, 0x50, 0x60, 0x70];
        for &boff in &BUCKET_OFFS {
            let job_count = unsafe { rd::<u32>(mgr + boff + 0x04) }.unwrap_or(0) as usize;
            if job_count == 0 || job_count > 512 {
                continue;
            }
            let jobs_ptr = unsafe { rd::<usize>(mgr + boff + 0x08) }.unwrap_or(0);
            if !is_pointer(jobs_ptr) {
                continue;
            }
            for ji in 0..job_count {
                let job = jobs_ptr + ji * 0x110;
                if unsafe { rd::<u8>(job + 0xD8) }.unwrap_or(1) != 0 {
                    continue;
                }
                let mut layer_count = unsafe { rd::<u32>(job + 0xA4) }.unwrap_or(0) as usize;
                if layer_count == 0 {
                    layer_count = unsafe { rd::<u32>(job + 0x10) }.unwrap_or(0) as usize;
                }
                if layer_count == 0 || layer_count > 64 {
                    continue;
                }
                let layers_ptr = unsafe { rd::<usize>(job + 0xA8) }.unwrap_or(0);
                if !is_pointer(layers_ptr) {
                    continue;
                }
                for li in 0..layer_count {
                    let gl = layers_ptr + li * 0x130;
                    let magic = unsafe { rd::<u32>(gl + 0x44) }.unwrap_or(0);
                    let is_alpha = match magic {
                        FACEPAINT_GPU_MAGIC_ALPHA => true,
                        FACEPAINT_GPU_MAGIC_RED => false,
                        _ => continue,
                    };
                    let lin_rgb = unsafe { rd::<u32>(gl + 0x34) }.unwrap_or(0) & 0x00FF_FFFF;
                    unsafe {
                        let p = gl as *mut u8;
                        (p.add(0x34) as *mut u32).write_unaligned(0);
                        (p.add(0x44) as *mut u32).write_unaligned(0);
                        if is_alpha {
                            (p.add(0x60) as *mut u32).write_unaligned(lin_rgb);
                            (p.add(0x64) as *mut u32).write_unaligned(lin_rgb | 0xFF00_0000);
                            (p.add(0x68) as *mut u32).write_unaligned(lin_rgb);
                            (p.add(0x6C) as *mut u32).write_unaligned(0);
                            (p.add(0x70) as *mut u32).write_unaligned(0);
                            (p.add(0x74) as *mut u32).write_unaligned(0);
                            (p.add(0x78) as *mut u32).write_unaligned(0);
                            (p.add(0x7C) as *mut u32).write_unaligned(0);
                        } else {
                            (p.add(0x60) as *mut u32).write_unaligned(0);
                            (p.add(0x64) as *mut u32).write_unaligned(0);
                            (p.add(0x68) as *mut u32).write_unaligned(0);
                            (p.add(0x6C) as *mut u32).write_unaligned(0);
                            (p.add(0x70) as *mut u32).write_unaligned(lin_rgb);
                            (p.add(0x74) as *mut u32).write_unaligned(lin_rgb | 0xFF00_0000);
                            (p.add(0x78) as *mut u32).write_unaligned(lin_rgb);
                            (p.add(0x7C) as *mut u32).write_unaligned(0);
                        }
                        (p.add(0x80) as *mut u32).write_unaligned(0);
                        (p.add(0x84) as *mut u32).write_unaligned(0);
                        (p.add(0x88) as *mut u32).write_unaligned(0);
                        (p.add(0x8C) as *mut u32).write_unaligned(0);
                    }
                    if LOG_FACEPAINT_GPU_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                        let ce1 = unsafe { rd::<u32>(gl + 0x24) }.unwrap_or(0);
                        let fl = unsafe { rd::<u32>(gl + 0x50) }.unwrap_or(0);
                        let ch = if is_alpha { 'A' } else { 'R' };
                        tracing::info!(
                            "vi_body [facepaint-gpu]: patched layer[{li}/{layer_count}] ch={ch} lin_rgb={lin_rgb:#08x} ce1={ce1:#010x} flags={fl:#010x}"
                        );
                    }
                }
            }
        }
    }

    unsafe { orig(mgr) };
}

unsafe extern "system" fn hook_update_ped_shader_instance(owner: usize, ped: usize) -> usize {
    let orig_addr = ORIG_UPDATE_PED_SHADER_INSTANCE.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "system" fn(usize, usize) -> usize = unsafe { std::mem::transmute(orig_addr) };

    let ret = unsafe { orig(owner, ped) };

    if !is_pointer(owner) || !is_pointer(ped) {
        return ret;
    }
    let Some(slot) = rva::identify_ped(ped) else {
        return ret;
    };
    let is_player = rva::local_player_ped() == Some(ped);
    if !is_player && !state::apply_to_npcs() {
        return ret;
    }

    let sweat = desired_details(slot).body_sweat.clamp(0.0, 1.0);
    if sweat < 0.005 {
        return ret;
    }

    let Some(cur) = (unsafe { rd::<f32>(owner + 0x8C) }) else {
        return ret;
    };
    let want = if cur.is_finite() { cur.max(sweat) } else { sweat };
    if (want - cur).abs() > 1e-4 {
        unsafe { ((owner + 0x8C) as *mut f32).write_unaligned(want) };
        let b = base();
        if b != 0 {
            let mark_dirty: unsafe extern "system" fn(usize) =
                unsafe { std::mem::transmute(b + rva::RVA_MARK_INSTANCE_BUF_DIRTY) };
            unsafe { mark_dirty(owner) };
        }
        let si = slot_idx(slot);
        if LOG_SWEAT_BUDGET[si].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
            tracing::info!(
                "vi_body [sweat]: slot={} player={is_player} owner={owner:#x} sweat={cur:.2}->{want:.2}",
                slot.display_name()
            );
        }
    }

    ret
}

unsafe extern "system" fn hook_resolve_strand_hair(
    strand_list: usize,
    idx: i32,
    ped: usize,
    var_data: usize,
    out_params: *mut HairResolveOut,
) {
    let orig_addr = ORIG_RESOLVE_STRAND_HAIR.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "system" fn(usize, i32, usize, usize, *mut HairResolveOut) =
        unsafe { std::mem::transmute(orig_addr) };

    unsafe { orig(strand_list, idx, ped, var_data, out_params) };

    if out_params.is_null() || idx < 0 || !is_pointer(strand_list) || !is_pointer(ped) {
        return;
    }
    let Some(slot) = rva::identify_ped(ped) else {
        return;
    };

    let count = unsafe { rd::<i32>(strand_list + 0x1C) }.unwrap_or(0);
    let entries = unsafe { rd::<usize>(strand_list + 0x20) }.unwrap_or(0);
    if idx >= count || !is_pointer(entries) {
        return;
    }
    let entry = entries + (idx as usize) * 0x110;
    let item_hash = unsafe { rd::<u32>(entry + 0x10) }.unwrap_or(0);
    let piece_cat = unsafe { rd::<u32>(entry + 0x1C) }.unwrap_or(0);
    let has_asset = unsafe { rd::<usize>(entry + 0x58) }.unwrap_or(0) != 0;

    let orig_color = unsafe { (*out_params).color_set_hash };
    let orig_matmap = unsafe { (*out_params).matmap_hash };
    let orig_cat = unsafe { (*out_params).cat_hash };
    let orig_len = unsafe { (*out_params).length_preset_hash };

    let is_armpit = piece_cat == SLOT_ARMPITHAIR || is_armpit_hair_item(item_hash);
    let is_brows = !is_armpit && (piece_cat == SLOT_BROWS || orig_cat == SLOT_BROWS);
    let is_pubic = !is_armpit
        && !is_brows
        && (piece_cat == SLOT_GENITALHAIR
            || is_pubic_hair_item(item_hash)
            || (!slot.is_male() && (piece_cat == SLOT_BODYHAIR || orig_cat == SLOT_BODYHAIR)));

    if !is_pubic && !is_armpit && !is_brows {
        let si = slot_idx(slot);
        if orig_color != 0 {
            HEAD_HAIR_COLOR[si].store(orig_color, Ordering::Relaxed);
        }
        if orig_matmap != 0 {
            HEAD_HAIR_MATMAP[si].store(orig_matmap, Ordering::Relaxed);
        }
        return;
    }

    let details = desired_details(slot);
    if details.body_hair_sig() == 0 {
        return;
    }

    let want_color = if is_brows {
        details.eyebrow_color.color_set_hash()
    } else if is_pubic {
        details.pubic_hair_color.color_set_hash()
    } else {
        details.armpit_hair_color.color_set_hash()
    };

    if is_brows && want_color == 0 {
        return;
    }

    let b = base();
    if b != 0 {
        let validate_color: unsafe extern "system" fn(u32) -> usize =
            unsafe { std::mem::transmute(b + rva::RVA_VALIDATE_HAIR_COLOR) };
        let validate_matmap: unsafe extern "system" fn(u32) -> usize =
            unsafe { std::mem::transmute(b + rva::RVA_VALIDATE_HAIR_MATMAP) };

        let force_match_head = (is_armpit
            && !matches!(details.armpit_hair_style, ArmpitHairStyle::Default | ArmpitHairStyle::Shaved))
            || (is_pubic && !matches!(details.pubic_hair_style, PubicHairStyle::Default | PubicHairStyle::Shaved));
        if want_color != 0 {
            if unsafe { validate_color(want_color) } != 0 {
                unsafe { (*out_params).color_set_hash = want_color };
            }
        } else if orig_color == 0 || force_match_head {
            let cached = HEAD_HAIR_COLOR[slot_idx(slot)].load(Ordering::Relaxed);
            let fallback = if cached != 0 { cached } else { FALLBACK_HAIR_COLOR };
            if unsafe { validate_color(fallback) } != 0 {
                unsafe { (*out_params).color_set_hash = fallback };
            }
        }

        let want_matmap = if is_armpit {
            target_armpit_matmap_hash(details.armpit_hair_style)
        } else if is_pubic {
            target_pubic_matmap_hash(details.pubic_hair_style)
        } else {
            0
        };
        if want_matmap != 0 {
            let chosen = [want_matmap, MATMAP_FUR_THICK_LOWGLOSS, MATMAP_SHORT_LOWGLOSS]
                .into_iter()
                .find(|&h| h != 0 && unsafe { validate_matmap(h) } != 0)
                .unwrap_or(0);
            if chosen != 0 {
                unsafe { (*out_params).matmap_hash = chosen };
            }
        } else if (is_armpit || is_pubic) && orig_matmap == 0 {
            let mm = if unsafe { validate_matmap(MATMAP_SHORT_LOWGLOSS) } != 0 {
                MATMAP_SHORT_LOWGLOSS
            } else {
                let cached = HEAD_HAIR_MATMAP[slot_idx(slot)].load(Ordering::Relaxed);
                if cached != 0 && unsafe { validate_matmap(cached) } != 0 { cached } else { 0 }
            };
            if mm != 0 {
                unsafe { (*out_params).matmap_hash = mm };
            }
        }
    }

    if is_armpit {
        let want_lod = target_armpit_lod_hash(details.armpit_hair_style);
        if want_lod != 0 {
            unsafe { (*out_params).cat_hash = want_lod };
        } else if orig_cat == 0 {
            unsafe { (*out_params).cat_hash = LOD_BODYHAIR };
        }
        let want_len = target_armpit_length_hash(slot, details.armpit_hair_style);
        match details.armpit_hair_style {
            ArmpitHairStyle::Stubble | ArmpitHairStyle::Light if want_len != 0 => {
                unsafe { (*out_params).length_preset_hash = want_len };
            }
            ArmpitHairStyle::Regular | ArmpitHairStyle::Thick => {
                unsafe { (*out_params).length_preset_hash = 0 };
            }
            _ => {}
        }
    } else if is_pubic {
        let want_lod = target_pubic_lod_hash(details.pubic_hair_style);
        if want_lod != 0 {
            unsafe { (*out_params).cat_hash = want_lod };
        }
        match details.pubic_hair_style {
            PubicHairStyle::Light => {
                let want_len = target_pubic_length_hash(details.pubic_hair_style);
                if want_len != 0 {
                    unsafe { (*out_params).length_preset_hash = want_len };
                }
            }
            PubicHairStyle::Natural | PubicHairStyle::FullBush => {
                unsafe { (*out_params).length_preset_hash = 0 };
            }
            PubicHairStyle::Default | PubicHairStyle::Shaved => {}
        }
    }

    let final_color = unsafe { (*out_params).color_set_hash };
    let final_matmap = unsafe { (*out_params).matmap_hash };
    let final_cat = unsafe { (*out_params).cat_hash };
    let final_len = unsafe { (*out_params).length_preset_hash };
    let f11 = unsafe { (*out_params).flag_11 };
    let f13 = unsafe { (*out_params).flags_13 };

    let budget = if is_brows {
        &LOG_BROWS_BUDGET
    } else if is_pubic {
        &LOG_PUBIC_BUDGET
    } else {
        &LOG_ARMPIT_BUDGET
    };
    if budget.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!(
            "vi_body [bodyhair]: slot={} kind={} item={item_hash:#010x} piece_cat={piece_cat:#010x} asset={has_asset} lod={orig_cat:#010x}->{final_cat:#010x} color={orig_color:#010x}->{final_color:#010x} matmap={orig_matmap:#010x}->{final_matmap:#010x} len={orig_len:#010x}->{final_len:#010x} f11={f11} f13={f13:#x}",
            slot.display_name(),
            if is_brows {
                "brows"
            } else if is_pubic {
                "pubic"
            } else {
                "armpit"
            }
        );
    }
}

fn identify_slot_from_compose_var(compose_var: usize) -> Option<CharacterSlot> {
    if !is_pointer(compose_var) {
        return None;
    }
    let count = unsafe { rd::<u32>(compose_var + 0x114) }?;
    let n = (count as usize).min(400);
    if n == 0 {
        return None;
    }
    let arr = unsafe { rd::<usize>(compose_var + 0x118) }?;
    if !is_pointer(arr) {
        return None;
    }
    let mut fallback: Option<CharacterSlot> = None;
    for i in 0..n {
        let Some(item_hash) = (unsafe { rd::<u32>(arr + i * 0x18) }) else {
            break;
        };
        if let Some((slot, _)) = classify_body_item(item_hash) {
            if matches!(slot, CharacterSlot::Mandy | CharacterSlot::Vicky) {
                return Some(slot);
            }
            fallback = Some(slot);
        }
    }
    fallback
}

fn item_slot_of(item_hash: u32) -> Option<u32> {
    if item_hash == 0 {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    let item_def: extern "win64" fn(u32, u32) -> usize = unsafe { std::mem::transmute(b + rva::RVA_ITEM_DEF_LOOKUP) };
    let def = item_def(0, item_hash);
    if !is_pointer(def) {
        return None;
    }
    unsafe { rd::<u32>(def + 0x18) }
}

fn identify_slot_from_req_items(item_count: u32, items: *const [u32; 2]) -> Option<CharacterSlot> {
    if item_count == 0 || !is_pointer(items as usize) {
        return None;
    }
    let n = (item_count as usize).min(400);
    let mut fallback: Option<CharacterSlot> = None;
    for i in 0..n {
        let Some(item_hash) = (unsafe { rd::<u32>(items as usize + i * 8) }) else {
            break;
        };
        if let Some((slot, _)) = classify_body_item(item_hash) {
            if matches!(slot, CharacterSlot::Mandy | CharacterSlot::Vicky) {
                return Some(slot);
            }
            fallback = Some(slot);
        }
    }
    fallback
}

unsafe extern "win64" fn hook_hash_variation_items(
    out_key: *mut [u32; 3],
    outfit_id: u32,
    item_count: u32,
    items: *const [u32; 2],
) -> *mut [u32; 3] {
    let orig_addr = ORIG_HASH_VARIATION_ITEMS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return out_key;
    }
    let orig: unsafe extern "win64" fn(*mut [u32; 3], u32, u32, *const [u32; 2]) -> *mut [u32; 3] =
        unsafe { std::mem::transmute(orig_addr) };
    let ret = unsafe { orig(out_key, outfit_id, item_count, items) };

    if out_key.is_null() {
        return ret;
    }
    let Some(slot) = identify_slot_from_req_items(item_count, items) else {
        return ret;
    };
    let details = effective_appearance_details(slot, desired_details(slot));
    let app_sig = details.appearance_sig();
    let hair_sig = details.body_hair_sig();
    let (face_up_alb, face_lo_alb, face_mg_alb) = crate::char_mix::auto_face_body_albedos(slot);
    let alb_mix = face_up_alb.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ face_lo_alb.rotate_left(17) ^ face_mg_alb.rotate_left(33);
    let si = slot_idx(slot);
    let tone_mix = if crate::char_mix::is_face_mixed(slot) && crate::char_mix::has_manual_skin_override(slot) {
        let u_tone = USER_SKIN_TONE[si].load(Ordering::Acquire) as u64;
        let s_tone = crate::char_mix::active_face_native_skin_tone_hash(slot).unwrap_or(0) as u64;
        (u_tone.wrapping_mul(0x9E37_79B1) ^ s_tone.rotate_left(13)) << 32
    } else {
        0
    };
    let salt: u64 = ((app_sig as u64) | ((hair_sig as u64) << 24)) ^ (alb_mix & 0xFFFF_FFFF_0000_0000) ^ tone_mix;
    let orig_h = unsafe { std::ptr::read_unaligned((out_key as usize + 4) as *const u32) };
    let final_h = mix_variation_hash(orig_h, salt);
    if final_h != orig_h {
        unsafe { std::ptr::write_unaligned((out_key as usize + 4) as *mut u32, final_h) };
    }
    record_var_key_app(slot, final_h, details.pack_appearance_u32());

    let prev = LAST_VAR_CACHE_LOG[si].swap(salt, Ordering::Relaxed);
    if prev != salt {
        tracing::info!(
            "vi_body [var_cache]: slot={} outfit={outfit_id:#010x} eye={} eth={} shade={} salt={salt:#x} hash={orig_h:#010x}->{final_h:#010x}",
            slot.display_name(),
            details.eye_color.label(),
            details.head_ethnicity.label(),
            details.body_skin_shade.label(),
        );
    }
    ret
}

unsafe extern "win64" fn hook_compose_variation(compose_var: usize) {
    let orig_addr = ORIG_COMPOSE_VARIATION.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(orig_addr) };
    let identified_slot = identify_slot_from_compose_var(compose_var);
    let slot_byte = identified_slot.map(|s| slot_idx(s) as u8).unwrap_or(u8::MAX);
    let app_override = if let Some(slot) = identified_slot.filter(|_| is_pointer(compose_var)) {
        let var_hash = unsafe { rd::<u32>(compose_var + 0x104) }.unwrap_or(0);
        lookup_var_key_app(slot, var_hash).unwrap_or(u32::MAX)
    } else {
        u32::MAX
    };
    let prev = CURRENT_RESOLVE_SLOT.with(|c| {
        let p = c.get();
        c.set(slot_byte);
        p
    });
    let prev_app = CURRENT_RESOLVE_APP_OVERRIDE.with(|c| {
        let p = c.get();
        c.set(app_override);
        p
    });
    unsafe { orig(compose_var) };
    CURRENT_RESOLVE_APP_OVERRIDE.with(|c| c.set(prev_app));
    CURRENT_RESOLVE_SLOT.with(|c| c.set(prev));
}

unsafe extern "win64" fn hook_resolve_piece_assets(
    piece_desc: usize,
    out_resolved: usize,
    out_flex: usize,
    tbl_idx: u32,
    bodytype_tag: u32,
) -> u8 {
    let orig_addr = ORIG_RESOLVE_PIECE_ASSETS.load(Ordering::Acquire);
    if orig_addr == 0 {
        return 0;
    }
    let orig: unsafe extern "win64" fn(usize, usize, usize, u32, u32) -> u8 = unsafe { std::mem::transmute(orig_addr) };

    let cur_idx = CURRENT_RESOLVE_SLOT.with(|c| c.get());
    let Some(slot) = slot_from_idx(cur_idx) else {
        return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
    };
    let app_override = CURRENT_RESOLVE_APP_OVERRIDE.with(|c| c.get());
    let details = if app_override != u32::MAX {
        let si = slot_idx(slot);
        let mut unpacked = BodyDetails::unpack_all(
            DESIRED_PACKED[si].load(Ordering::Acquire),
            DESIRED_FACEPAINT[si].load(Ordering::Acquire),
            app_override,
        );
        if crate::char_mix::is_face_mixed(slot) {
            unpacked.head_ethnicity = HeadEthnicity::Default;
        }
        unpacked
    } else {
        effective_appearance_details(slot, desired_details(slot))
    };
    let (face_up_alb, face_lo_alb, face_mg_alb) = crate::char_mix::auto_face_body_albedos(slot);
    if matches!(details.eye_color, EyeColor::Default)
        && matches!(details.head_ethnicity, HeadEthnicity::Default)
        && details.effective_body_skin_shade().is_none()
        && face_up_alb == 0
        && face_lo_alb == 0
        && face_mg_alb == 0
    {
        return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
    }
    if !is_pointer(piece_desc) || !is_pointer(out_resolved) {
        return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
    }

    let item_hash = unsafe { rd::<u32>(piece_desc + 0x50) }.unwrap_or(0);
    let raw_slot = unsafe { rd::<u32>(piece_desc + 0x54) }.unwrap_or(0);
    let item_slot = if raw_slot != 0 { Some(raw_slot) } else { item_slot_of(item_hash) };

    if item_slot == Some(SLOT_EYES) && !matches!(details.eye_color, EyeColor::Default) {
        let new_alb = details.eye_color.albedo_hash();
        if new_alb != 0 {
            let alb_ptr = (piece_desc + 0x18) as *mut u64;
            let orig_alb = unsafe { std::ptr::read_unaligned(alb_ptr) };
            unsafe { std::ptr::write_unaligned(alb_ptr, new_alb) };
            let ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
            unsafe { std::ptr::write_unaligned(alb_ptr, orig_alb) };
            if ok != 0 {
                let si = slot_idx(slot);
                let changed = LAST_EYE_APP_LOG[si].swap(new_alb, Ordering::Relaxed) != new_alb;
                if changed || LOG_APPEARANCE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok()
                {
                    let out_alb = unsafe { rd::<usize>(out_resolved + 0x10) }.unwrap_or(0);
                    tracing::info!(
                        "vi_body [appearance]: slot={} kind=eyes eye={} item={item_hash:#010x} alb={orig_alb:#018x}->{new_alb:#018x} out_alb={out_alb:#x}",
                        slot.display_name(),
                        details.eye_color.label()
                    );
                }
                return ok;
            }
            tracing::warn!(
                "vi_body [appearance]: slot={} eyes override {} ({new_alb:#018x}) returned 0 on item={item_hash:#010x}; falling back to orig {orig_alb:#018x}",
                slot.display_name(),
                details.eye_color.label()
            );
            return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
        }
    }

    if item_slot == Some(SLOT_HEADS) && !matches!(details.head_ethnicity, HeadEthnicity::Default) {
        if let Some((new_alb, new_nrm)) = details.head_ethnicity.textures(slot.is_male()) {
            let alb_ptr = (piece_desc + 0x18) as *mut u64;
            let nrm_ptr = (piece_desc + 0x20) as *mut u64;
            let orig_alb = unsafe { std::ptr::read_unaligned(alb_ptr) };
            let orig_nrm = unsafe { std::ptr::read_unaligned(nrm_ptr) };
            unsafe {
                std::ptr::write_unaligned(alb_ptr, new_alb);
                if new_nrm != 0 {
                    std::ptr::write_unaligned(nrm_ptr, new_nrm);
                }
            }
            let mut ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
            let mut out_nrm = unsafe { rd::<usize>(out_resolved + 0x18) }.unwrap_or(0);
            if ok != 0 && orig_nrm != 0 && out_nrm == 0 {
                unsafe { std::ptr::write_unaligned(nrm_ptr, orig_nrm) };
                ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
                out_nrm = unsafe { rd::<usize>(out_resolved + 0x18) }.unwrap_or(0);
            }
            unsafe {
                std::ptr::write_unaligned(alb_ptr, orig_alb);
                std::ptr::write_unaligned(nrm_ptr, orig_nrm);
            }
            if ok != 0 {
                if LOG_APPEARANCE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                    let out_alb = unsafe { rd::<usize>(out_resolved + 0x10) }.unwrap_or(0);
                    tracing::info!(
                        "vi_body [appearance]: slot={} kind=head eth={} item={item_hash:#010x} alb={orig_alb:#018x}->{new_alb:#018x} nrm={orig_nrm:#018x}->{new_nrm:#018x} out=({out_alb:#x},{out_nrm:#x})",
                        slot.display_name(),
                        details.head_ethnicity.label()
                    );
                }
                return ok;
            }
            tracing::warn!(
                "vi_body [appearance]: slot={} head ethnicity {} ({new_alb:#018x}) returned 0 on item={item_hash:#010x}; falling back to orig {orig_alb:#018x}",
                slot.display_name(),
                details.head_ethnicity.label()
            );
            return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
        }
    }

    if matches!(
        item_slot,
        Some(SLOT_BODYUPPERS)
            | Some(SLOT_BODYLOWERS)
            | Some(SLOT_BODYNIPPLES)
            | Some(SLOT_FEMALE_GENITALS)
            | Some(SLOT_MALE_GENITALS)
    ) {
        let (exact_kind, exact_alb) = match item_slot {
            Some(SLOT_BODYUPPERS) => ("body_upper_char", face_up_alb),
            Some(SLOT_BODYNIPPLES) => ("body_nipples_char", face_up_alb),
            Some(SLOT_BODYLOWERS) => ("body_lower_char", face_lo_alb),
            Some(SLOT_FEMALE_GENITALS) => ("female_genitals_char", face_lo_alb),
            Some(SLOT_MALE_GENITALS) if slot.is_male() => ("male_genitals_char", face_mg_alb),
            _ => ("body_char", 0),
        };
        if exact_alb != 0 {
            let alb_ptr = (piece_desc + 0x18) as *mut u64;
            let orig_alb = unsafe { std::ptr::read_unaligned(alb_ptr) };
            if orig_alb != 0 {
                unsafe { std::ptr::write_unaligned(alb_ptr, exact_alb) };
                let ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
                let out_alb = unsafe { rd::<usize>(out_resolved + 0x10) }.unwrap_or(0);
                unsafe { std::ptr::write_unaligned(alb_ptr, orig_alb) };
                if ok != 0 && out_alb != 0 {
                    if LOG_APPEARANCE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                        tracing::info!(
                            "vi_body [appearance]: slot={} kind={exact_kind} item={item_hash:#010x} alb={orig_alb:#018x}->{exact_alb:#018x} out_alb={out_alb:#x}",
                            slot.display_name(),
                        );
                    }
                    return ok;
                }
                tracing::warn!(
                    "vi_body [appearance]: slot={} {exact_kind} exact albedo {exact_alb:#018x} failed (ok={ok}, out_alb={out_alb:#x}) on item={item_hash:#010x}; falling back",
                    slot.display_name(),
                );
            }
        }

        if let Some(shade) = details.effective_body_skin_shade() {
            let mandy_keep_patched_light = slot == CharacterSlot::Mandy && shade == BodySkinShade::Light;
            let (kind, pair) = match item_slot {
                Some(SLOT_BODYUPPERS) => {
                    ("body_upper", if mandy_keep_patched_light { None } else { shade.upper_albedo(slot.is_male()) })
                }
                Some(SLOT_BODYNIPPLES) => {
                    ("body_nipples", if mandy_keep_patched_light { None } else { shade.upper_albedo(slot.is_male()) })
                }
                Some(SLOT_BODYLOWERS) => ("body_lower", shade.lower_albedo(slot.is_male())),
                Some(SLOT_FEMALE_GENITALS) => ("female_genitals", shade.lower_albedo(slot.is_male())),
                Some(SLOT_MALE_GENITALS) if slot.is_male() => ("male_genitals", shade.male_genitals_albedo().map(|h| (h, h))),
                _ => ("body", None),
            };
            if let Some((alias_alb, canon_alb)) = pair {
                let alb_ptr = (piece_desc + 0x18) as *mut u64;
                let orig_alb = unsafe { std::ptr::read_unaligned(alb_ptr) };
                if orig_alb != 0 {
                    let mut chosen = alias_alb;
                    unsafe { std::ptr::write_unaligned(alb_ptr, chosen) };
                    let mut ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
                    let mut out_alb = unsafe { rd::<usize>(out_resolved + 0x10) }.unwrap_or(0);
                    if (ok == 0 || out_alb == 0) && canon_alb != alias_alb {
                        chosen = canon_alb;
                        unsafe { std::ptr::write_unaligned(alb_ptr, chosen) };
                        ok = unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
                        out_alb = unsafe { rd::<usize>(out_resolved + 0x10) }.unwrap_or(0);
                    }
                    unsafe { std::ptr::write_unaligned(alb_ptr, orig_alb) };
                    if ok != 0 && out_alb != 0 {
                        if LOG_APPEARANCE_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
                            tracing::info!(
                                "vi_body [appearance]: slot={} kind={kind} shade={} item={item_hash:#010x} alb={orig_alb:#018x}->{chosen:#018x} out_alb={out_alb:#x}",
                                slot.display_name(),
                                shade.label()
                            );
                        }
                        return ok;
                    }
                    tracing::warn!(
                        "vi_body [appearance]: slot={} {kind} shade {} ({alias_alb:#018x}/{canon_alb:#018x}) failed (ok={ok}, out_alb={out_alb:#x}) on item={item_hash:#010x}; falling back to orig {orig_alb:#018x}",
                        slot.display_name(),
                        shade.label()
                    );
                    return unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) };
                }
            }
        }
    }

    unsafe { orig(piece_desc, out_resolved, out_flex, tbl_idx, bodytype_tag) }
}

#[repr(C)]
struct SGClonePair {
    sg: usize,
    owned: u8,
    _pad: [u8; 7],
}

unsafe extern "win64" fn hook_maybe_clone_sg(
    draw_handler: usize,
    out_pair: *mut SGClonePair,
    drawable: usize,
    comp_tex_data: usize,
    comp_idx: u32,
) -> *mut SGClonePair {
    let orig_addr = ORIG_MAYBE_CLONE_SG.load(Ordering::Acquire);
    if orig_addr == 0 {
        return out_pair;
    }
    let orig: unsafe extern "win64" fn(usize, *mut SGClonePair, usize, usize, u32) -> *mut SGClonePair =
        unsafe { std::mem::transmute(orig_addr) };
    let ret = unsafe { orig(draw_handler, out_pair, drawable, comp_tex_data, comp_idx) };

    let Some(slot) = lookup_eye_tracked_slot(draw_handler) else {
        return ret;
    };
    if out_pair.is_null() || !is_pointer(drawable) || !is_pointer(comp_tex_data) {
        return ret;
    }
    let details = desired_details(slot);
    let want_alb = details.eye_color.albedo_hash();

    let Some(var_comp_data) = (unsafe { rd::<usize>(draw_handler + rva::DRAW_HANDLER_VAR_COMP_OFF) }) else {
        return ret;
    };
    if !is_pointer(var_comp_data) {
        return ret;
    }
    let comp_count = unsafe { rd::<u32>(var_comp_data + 0x1C) }.unwrap_or(0);
    if comp_idx >= comp_count {
        return ret;
    }
    let Some(comp_arr) = (unsafe { rd::<usize>(var_comp_data + 0x20) }) else {
        return ret;
    };
    if !is_pointer(comp_arr) {
        return ret;
    }
    if comp_idx < 512 && !slot.is_male() {
        let entry = comp_arr + comp_idx as usize * 0x110;
        if let Some(cat @ (SLOT_HEADS | SLOT_BODYUPPERS | SLOT_BODYLOWERS)) = unsafe { rd::<u32>(entry + 0x1c) } {
            if let Some(item) = unsafe { rd::<u32>(entry + 0x10) } {
                forward_contact(draw_handler, cat, item, drawable);
            }
        }
    }
    let Some(alb_hash_ptr) = (unsafe { rd::<usize>(comp_arr + (comp_idx as usize) * 0x110 + 0x60) }) else {
        return ret;
    };
    if !is_pointer(alb_hash_ptr) {
        return ret;
    }
    let Some(alb_hash) = (unsafe { rd::<u64>(alb_hash_ptr) }) else {
        return ret;
    };
    let is_eye_comp = if want_alb != 0 {
        alb_hash == want_alb
    } else {
        alb_hash != 0 && EyeColor::ALL.iter().any(|e| e.albedo_hash() == alb_hash)
    };
    if !is_eye_comp {
        return ret;
    }

    let cur_sg = unsafe { (*out_pair).sg };
    let cur_owned = unsafe { (*out_pair).owned };
    let mut final_sg = cur_sg;
    let mut cloned_now = false;
    let b = base();
    if b == 0 {
        return ret;
    }

    if want_alb != 0 && (cur_sg == 0 || cur_owned == 0) {
        if let Some(drawable_sg) = (unsafe { rd::<usize>(drawable + 0x10) }).filter(|&p| is_pointer(p)) {
            let engine_alloc: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + rva::RVA_ENGINE_ALLOC) };
            let clone_sg: unsafe extern "win64" fn(usize, usize) =
                unsafe { std::mem::transmute(b + rva::RVA_CLONE_SHADER_GROUP) };
            let new_sg = unsafe { engine_alloc(0x38) };
            if is_pointer(new_sg) {
                unsafe {
                    clone_sg(new_sg, drawable_sg);
                    (*out_pair).sg = new_sg;
                    (*out_pair).owned = 1;
                }
                final_sg = new_sg;
                cloned_now = true;
            }
        }
    }

    unsafe {
        let prep_flag = (draw_handler + 0x8E0) as *mut u8;
        let f = std::ptr::read_unaligned(prep_flag);
        if (f & 1) != 0 {
            std::ptr::write_unaligned(prep_flag, f & !1);
        }
    }

    let si = slot_idx(slot);
    if LAST_EYE_SG_LOG[si].swap(alb_hash, Ordering::Relaxed) != alb_hash {
        let tex_entry = (unsafe { rd::<usize>(comp_tex_data + 0x10) })
            .filter(|&p| is_pointer(p))
            .and_then(|arr| unsafe { rd::<u64>(arr + (comp_idx as usize) * 0x80) })
            .unwrap_or(0);
        let is_streamed = (tex_entry >> 63) != 0;
        let is_tex_resident: unsafe extern "win64" fn(u64) -> usize =
            unsafe { std::mem::transmute(b + rva::RVA_IS_TEX_RESIDENT) };
        let resident_ptr = if is_streamed { unsafe { is_tex_resident(tex_entry) } } else { 0 };
        let ov_flag =
            if comp_idx < 64 { unsafe { rd::<u32>(comp_tex_data + (comp_idx as usize) * 4 + 0x28) }.unwrap_or(0) } else { 0 };
        let ov_key =
            if comp_idx < 64 { unsafe { rd::<u32>(comp_tex_data + (comp_idx as usize) * 4 + 0x128) }.unwrap_or(0) } else { 0 };
        let sg_shaders = if is_pointer(final_sg) { unsafe { rd::<u16>(final_sg + 0x18) }.unwrap_or(0) } else { 0 };
        tracing::info!(
            "vi_body [eye_sg]: slot={} comp={comp_idx} eye={} alb={alb_hash:#018x} cloned={cloned_now} owned={cur_owned} sg={final_sg:#x} shaders={sg_shaders} ov=({ov_flag:#x},{ov_key:#x}) streamed={is_streamed} tex={resident_ptr:#x}",
            slot.display_name(),
            details.eye_color.label(),
        );
    }

    ret
}

unsafe extern "win64" fn hook_get_hair_cut_mask(var_comp_data: usize, out_mask: *mut [u32; 8], lod_level: u32, comp_idx: u32) {
    let orig_addr = ORIG_GET_HAIR_CUT_MASK.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "win64" fn(usize, *mut [u32; 8], u32, u32) = unsafe { std::mem::transmute(orig_addr) };
    unsafe { orig(var_comp_data, out_mask, lod_level, comp_idx) };

    if out_mask.is_null() {
        return;
    }
    let Some(slot) = lookup_hair_tracked_slot(var_comp_data) else {
        return;
    };
    if !slot.is_male() {
        return;
    }
    let details = desired_details(slot);
    let hide_chest = details.chest_hair_removed;
    let hide_arm = details.arm_hair_removed;
    if !hide_chest && !hide_arm {
        return;
    }

    let comp_count = unsafe { rd::<u32>(var_comp_data + 0x1C) }.unwrap_or(0);
    if comp_idx >= comp_count {
        return;
    }
    let Some(comp_arr) = (unsafe { rd::<usize>(var_comp_data + 0x20) }) else {
        return;
    };
    if !is_pointer(comp_arr) {
        return;
    }
    let entry = comp_arr + (comp_idx as usize) * 0x110;
    let item_hash = unsafe { rd::<u32>(entry + 0x10) }.unwrap_or(0);
    let piece_cat = unsafe { rd::<u32>(entry + 0x1C) }.unwrap_or(0);
    let is_upper = piece_cat == SLOT_BODYUPPERS
        || piece_cat == SLOT_CHEST_HAIR
        || piece_cat == SLOT_FULL_BODY_HAIR
        || rva::JASON_BODYUPPERS.contains(&item_hash);
    if !is_upper {
        return;
    }

    unsafe {
        let m = &mut *out_mask;
        apply_upper_hair_region_masks(m, hide_chest, hide_arm);
    }

    if LOG_HAIR_CUT_MASK_BUDGET.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok() {
        tracing::info!(
            "vi_body [hair_cut_mask]: slot={} comp={comp_idx} cat={piece_cat:#010x} item={item_hash:#010x} hide_chest={hide_chest} hide_arm={hide_arm}",
            slot.display_name(),
        );
    }
}

#[inline]
fn apply_upper_hair_region_masks(mask: &mut [u32; 8], hide_chest: bool, hide_arm: bool) {
    if hide_chest {
        for i in 0..8 {
            mask[i] |= UPPER_CHEST_HAIR_MASK[i];
        }
    }
    if hide_arm {
        for i in 0..8 {
            mask[i] |= UPPER_ARM_HAIR_MASK[i];
        }
    }
}

unsafe extern "win64" fn hook_submit_ped_eyes(draw_sub: usize, ped: usize, var_comp_data: usize) {
    let orig_addr = ORIG_SUBMIT_PED_EYES.load(Ordering::Acquire);
    if orig_addr == 0 {
        return;
    }
    let orig: unsafe extern "win64" fn(usize, usize, usize) = unsafe { std::mem::transmute(orig_addr) };
    unsafe { orig(draw_sub, ped, var_comp_data) };

    if !is_pointer(draw_sub) || !is_pointer(ped) || !is_pointer(var_comp_data) {
        return;
    }
    if unsafe { rd::<i8>(draw_sub + 0x2BC) }.unwrap_or(-1) < 0 {
        return;
    }

    let draw_handler = draw_sub.wrapping_sub(0x2F0);
    let Some(slot) = lookup_eye_tracked_slot(draw_handler).or_else(|| lookup_hair_tracked_slot(var_comp_data)) else {
        return;
    };
    let details = desired_details(slot);
    if matches!(details.eye_color, EyeColor::Default) {
        return;
    }

    let b = base();
    if b == 0 {
        return;
    }
    let cap = unsafe { rd::<u32>(b + rva::RVA_EYE_T136_CAPACITY) }.unwrap_or(0);
    let count = unsafe { rd::<u32>(b + rva::RVA_EYE_T136_COUNT) }.unwrap_or(0);
    let limit = cap.min(count);
    if limit == 0 {
        return;
    }

    let slot_l = unsafe { rd::<u32>(draw_sub + 0x2A8) }.unwrap_or(rva::EYE_T136_INVALID_SLOT);
    let slot_r = unsafe { rd::<u32>(draw_sub + 0x2AC) }.unwrap_or(rva::EYE_T136_INVALID_SLOT);
    let orig_l_v49 = unsafe { rd::<i32>(var_comp_data + 0x2E8) }.unwrap_or(-1);
    let orig_r_v49 = unsafe { rd::<i32>(var_comp_data + 0x2EC) }.unwrap_or(-1);

    let staging_base = b + rva::RVA_EYE_T136_STAGING;
    let mut cleared_l = false;
    let mut cleared_r = false;

    if slot_l != rva::EYE_T136_INVALID_SLOT && slot_l < limit && orig_l_v49 != -1 {
        let p = (staging_base + (slot_l as usize) * rva::EYE_T136_STRIDE + rva::EYE_T136_V49_OFF) as *mut i32;
        if unsafe { std::ptr::read_unaligned(p) } == orig_l_v49 {
            unsafe { std::ptr::write_unaligned(p, -1) };
            cleared_l = true;
        }
    }
    if slot_r != rva::EYE_T136_INVALID_SLOT && slot_r < limit && orig_r_v49 != -1 {
        let p = (staging_base + (slot_r as usize) * rva::EYE_T136_STRIDE + rva::EYE_T136_V49_OFF) as *mut i32;
        if unsafe { std::ptr::read_unaligned(p) } == orig_r_v49 {
            unsafe { std::ptr::write_unaligned(p, -1) };
            cleared_r = true;
        }
    }

    let si = slot_idx(slot);
    let log_sig = ((details.eye_color as u64) << 48)
        | (((orig_l_v49 as u32 & 0xFFFF) as u64) << 16)
        | ((orig_r_v49 as u32 & 0xFFFF) as u64)
        | (if cleared_l { 1u64 << 40 } else { 0 })
        | (if cleared_r { 1u64 << 41 } else { 0 });
    if LAST_EYE_PROC_LOG[si].swap(log_sig, Ordering::Relaxed) != log_sig {
        let hash_l = unsafe { rd::<u32>(var_comp_data + 0x2E0) }.unwrap_or(0);
        let hash_r = unsafe { rd::<u32>(var_comp_data + 0x2E4) }.unwrap_or(0);
        tracing::info!(
            "vi_body [eye_proc]: slot={} eye={} preset=({hash_l:#010x},{hash_r:#010x}) v49=({orig_l_v49},{orig_r_v49}) slots=({slot_l},{slot_r}) cleared=({cleared_l},{cleared_r})",
            slot.display_name(),
            details.eye_color.label(),
        );
    }
}

pub fn install(base: usize) {
    let hooks: &[(usize, &[u8], usize, &AtomicUsize, &str)] = &[
        (
            rva::RVA_STREAM_SKIN_OV_BATCH,
            rva::ENTRY_STREAM_SKIN_OV_BATCH,
            hook_stream_skin_ov_batch as *const () as usize,
            &ORIG_STREAM_SKIN_OV_BATCH,
            "StreamSkinOvBatch",
        ),
        (
            rva::RVA_COLLECT_SKIN_OVERLAYS,
            rva::ENTRY_COLLECT_SKIN_OVERLAYS,
            hook_collect_skin_overlays as *const () as usize,
            &ORIG_COLLECT_SKIN_OVERLAYS,
            "CollectSkinOverlays",
        ),
        (
            rva::RVA_BUILD_SKIN_OVERLAYS,
            rva::ENTRY_BUILD_SKIN_OVERLAYS,
            hook_build_skin_overlays as *const () as usize,
            &ORIG_BUILD_SKIN_OVERLAYS,
            "BuildSkinOverlays",
        ),
        (
            rva::RVA_COLLECT_SKIN_OVERLAYS_ALT,
            rva::ENTRY_COLLECT_SKIN_OVERLAYS_ALT,
            hook_collect_skin_overlays_alt as *const () as usize,
            &ORIG_COLLECT_SKIN_OVERLAYS_ALT,
            "CollectSkinOverlaysAlt",
        ),
        (
            rva::RVA_BUILD_SKIN_OVERLAYS_ALT,
            rva::ENTRY_BUILD_SKIN_OVERLAYS_ALT,
            hook_build_skin_overlays_alt as *const () as usize,
            &ORIG_BUILD_SKIN_OVERLAYS_ALT,
            "BuildSkinOverlaysAlt",
        ),
        (
            rva::RVA_CALC_OVERLAY_BUF_LAYOUT,
            rva::ENTRY_CALC_OVERLAY_BUF_LAYOUT,
            hook_calc_overlay_layout as *const () as usize,
            &ORIG_CALC_OVERLAY_BUF_LAYOUT,
            "CalcOverlayBufLayout",
        ),
        (
            rva::RVA_PACK_MODE4_OVERLAYS,
            rva::ENTRY_PACK_MODE4_OVERLAYS,
            hook_pack_mode4_overlays as *const () as usize,
            &ORIG_PACK_MODE4_OVERLAYS,
            "PackMode4Overlays",
        ),
        (
            rva::RVA_PACK_MODE5_OVERLAYS,
            rva::ENTRY_PACK_MODE5_OVERLAYS,
            hook_pack_mode5_overlays as *const () as usize,
            &ORIG_PACK_MODE5_OVERLAYS,
            "PackMode5Overlays",
        ),
        (
            rva::RVA_PACK_MODE7_OVERLAYS,
            rva::ENTRY_PACK_MODE7_OVERLAYS,
            hook_pack_mode7_overlays as *const () as usize,
            &ORIG_PACK_MODE7_OVERLAYS,
            "PackMode7Overlays",
        ),
        (
            rva::RVA_COLLECT_PED_DECORATIONS,
            rva::ENTRY_COLLECT_PED_DECORATIONS,
            hook_collect_ped_decorations as *const () as usize,
            &ORIG_COLLECT_PED_DECORATIONS,
            "CollectPedDecorations",
        ),
        (
            rva::RVA_FIND_PED_DECORATION,
            rva::ENTRY_FIND_PED_DECORATION,
            hook_find_ped_decoration as *const () as usize,
            &ORIG_FIND_PED_DECORATION,
            "FindPedDecoration",
        ),
        (
            rva::RVA_CAN_SKIP_DECO_BAKE,
            rva::ENTRY_CAN_SKIP_DECO_BAKE,
            hook_can_skip_deco_bake as *const () as usize,
            &ORIG_CAN_SKIP_DECO_BAKE,
            "CanSkipDecoBake",
        ),
        (
            rva::RVA_PED_DECO_COMPOSE,
            rva::ENTRY_PED_DECO_COMPOSE,
            hook_ped_deco_compose as *const () as usize,
            &ORIG_PED_DECO_COMPOSE,
            "PedDecoCompose",
        ),
        (
            rva::RVA_APPLY_PED_DECORATIONS,
            rva::ENTRY_APPLY_PED_DECORATIONS,
            hook_apply_ped_decorations as *const () as usize,
            &ORIG_APPLY_PED_DECORATIONS,
            "ApplyPedDecorations",
        ),
        (
            rva::RVA_GET_ITEM_TAG_HASHES,
            rva::ENTRY_GET_ITEM_TAG_HASHES,
            hook_get_item_tag_hashes as *const () as usize,
            &ORIG_GET_ITEM_TAG_HASHES,
            "GetItemTagHashes",
        ),
        (
            rva::RVA_ENQUEUE_DECO_BAKE,
            rva::ENTRY_ENQUEUE_DECO_BAKE,
            hook_enqueue_deco_bake as *const () as usize,
            &ORIG_ENQUEUE_DECO_BAKE,
            "EnqueueDecoBake",
        ),
        (
            rva::RVA_UPDATE_DECO_JOBS,
            rva::ENTRY_UPDATE_DECO_JOBS,
            hook_update_deco_jobs as *const () as usize,
            &ORIG_UPDATE_DECO_JOBS,
            "UpdateDecoJobs",
        ),
        (
            rva::RVA_RENDER_DECORATION_BLEND,
            rva::ENTRY_RENDER_DECORATION_BLEND,
            hook_render_decoration_blend as *const () as usize,
            &ORIG_RENDER_DECORATION_BLEND,
            "RenderDecorationBlend",
        ),
        (
            rva::RVA_UPDATE_PED_SHADER_INSTANCE,
            rva::ENTRY_UPDATE_PED_SHADER_INSTANCE,
            hook_update_ped_shader_instance as *const () as usize,
            &ORIG_UPDATE_PED_SHADER_INSTANCE,
            "UpdatePedShaderInstance",
        ),
        (
            rva::RVA_RESOLVE_STRAND_HAIR,
            rva::ENTRY_RESOLVE_STRAND_HAIR,
            hook_resolve_strand_hair as *const () as usize,
            &ORIG_RESOLVE_STRAND_HAIR,
            "ResolveStrandHair",
        ),
        (
            rva::RVA_COMPOSE_VARIATION,
            rva::ENTRY_COMPOSE_VARIATION,
            hook_compose_variation as *const () as usize,
            &ORIG_COMPOSE_VARIATION,
            "ComposeVariation",
        ),
        (
            rva::RVA_RESOLVE_PIECE_ASSETS,
            rva::ENTRY_RESOLVE_PIECE_ASSETS,
            hook_resolve_piece_assets as *const () as usize,
            &ORIG_RESOLVE_PIECE_ASSETS,
            "ResolvePieceAssets",
        ),
        (
            rva::RVA_MAYBE_CLONE_SG,
            rva::ENTRY_MAYBE_CLONE_SG,
            hook_maybe_clone_sg as *const () as usize,
            &ORIG_MAYBE_CLONE_SG,
            "MaybeCloneSG",
        ),
        (
            rva::RVA_GET_HAIR_CUT_MASK,
            rva::ENTRY_GET_HAIR_CUT_MASK,
            hook_get_hair_cut_mask as *const () as usize,
            &ORIG_GET_HAIR_CUT_MASK,
            "GetHairCutMask",
        ),
        (
            rva::RVA_HASH_VARIATION_ITEMS,
            rva::ENTRY_HASH_VARIATION_ITEMS,
            hook_hash_variation_items as *const () as usize,
            &ORIG_HASH_VARIATION_ITEMS,
            "HashVariationItems",
        ),
        (
            rva::RVA_SUBMIT_PED_EYES,
            rva::ENTRY_SUBMIT_PED_EYES,
            hook_submit_ped_eyes as *const () as usize,
            &ORIG_SUBMIT_PED_EYES,
            "SubmitPedEyes",
        ),
    ];

    for &(off, entry, target, slot, name) in hooks {
        unsafe { detour::install(name, base + off, entry, target, slot) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facepaint_deco_pool_alignment_and_bounds() {
        let base_addr = FACEPAINT_DECO_POOL.0.get() as usize;
        assert_eq!(base_addr % 16, 0, "pool base must be 16-byte aligned");
        assert!(!is_our_facepaint_dec(0));
        assert!(!is_our_facepaint_dec(base_addr.saturating_sub(16)));
        assert!(!is_our_facepaint_dec(base_addr + 8));

        for si in 0..4 {
            for ri in 0..DECO_RING_PER_SLOT {
                let slot_ptr = unsafe { &(*FACEPAINT_DECO_POOL.0.get())[si][ri] as *const _ as usize };
                assert_eq!(slot_ptr % 16, 0, "dec[{si}][{ri}] must be 16-byte aligned");
                assert!(is_our_facepaint_dec(slot_ptr));
                for li in 0..DECO_MAX_LAYERS {
                    let l_ptr = unsafe { &(*FACEPAINT_DECO_POOL.0.get())[si][ri].layers[li] as *const _ as usize };
                    assert_eq!(l_ptr % 16, 0, "layer[{si}][{ri}][{li}] must be 16-byte aligned");
                    assert!(!is_our_facepaint_dec(l_ptr));
                }
            }
        }
        let end_addr = base_addr + 4 * DECO_RING_PER_SLOT * std::mem::size_of::<FacepaintDecoSlot>();
        assert!(!is_our_facepaint_dec(end_addr));
    }

    #[test]
    fn facepaint_srgb_to_linear_conversion() {
        assert_eq!(srgb_to_linear_u8(0), 0);
        assert_eq!(srgb_to_linear_u8(255), 255);
        let mid = srgb_to_linear_u8(128);
        assert!((53..=57).contains(&mid), "unexpected linear mid={mid}");
        let white = pack_linear_rgb([250, 250, 250]);
        assert_eq!(white & 0xFF, (white >> 8) & 0xFF);
        assert_eq!(white & 0xFF, (white >> 16) & 0xFF);
        assert!((white & 0xFF) >= 240);
        let pure_red = pack_linear_rgb([255, 0, 0]);
        assert_eq!(pure_red, 0x0000_00FF);
        let pure_green = pack_linear_rgb([0, 255, 0]);
        assert_eq!(pure_green, 0x0000_FF00);
        let pure_blue = pack_linear_rgb([0, 0, 255]);
        assert_eq!(pure_blue, 0x00FF_0000);
    }

    #[test]
    fn facepaint_enqueue_reorder_moves_to_layer0_and_forces_weight_one() {
        let fp = unsafe { &(*FACEPAINT_DECO_POOL.0.get())[2][0] as *const _ as usize };
        let mut entries = [
            DecoEntry16 { dec: 0x1000, opacity: 0.75, pad: 0 },
            DecoEntry16 { dec: 0x2000, opacity: 0.50, pad: 0 },
            DecoEntry16 { dec: fp, opacity: 0.0, pad: 0 },
            DecoEntry16 { dec: 0x3000, opacity: 1.0, pad: 0 },
        ];
        assert_eq!(reorder_bake_entries_layer0(&mut entries), Some(2));
        assert_eq!(entries[0].dec, fp);
        assert!((entries[0].opacity - 1.0).abs() < 1e-6);
        assert_eq!(entries[1].dec, 0x1000);
        assert!((entries[1].opacity - 0.75).abs() < 1e-6);
        assert_eq!(entries[2].dec, 0x2000);
        assert!((entries[2].opacity - 0.50).abs() < 1e-6);
        assert_eq!(entries[3].dec, 0x3000);
        assert!((entries[3].opacity - 1.0).abs() < 1e-6);
    }

    #[test]
    fn facepaint_styles_have_valid_uv_transforms_and_channels() {
        for style in FacepaintStyle::ALL {
            let layers = style.layers();
            if style == FacepaintStyle::Off {
                assert!(layers.is_empty());
                continue;
            }
            assert!(!layers.is_empty() && layers.len() <= DECO_MAX_LAYERS);
            for l in layers {
                assert_ne!(l.mask_hash, 0);
                let [su, sv, tu, tv] = l.uv_transform;
                assert!(su.is_finite() && su > 0.5 && su < 2.0, "{style:?}: su={su}");
                assert!(sv.is_finite() && sv > 0.5 && sv < 2.0, "{style:?}: sv={sv}");
                assert!(tu.is_finite() && tv.is_finite());
                let u_mid = su * 0.5 + tu;
                let v_mid = sv * 0.42 + tv;
                assert!((0.40..=0.60).contains(&u_mid), "{style:?}: u_mid={u_mid}");
                assert!((0.35..=0.60).contains(&v_mid), "{style:?}: v_mid={v_mid}");
            }
        }
        assert_eq!(FacepaintStyle::FullFaceLipSafe.layers()[0].mask_channel, FacepaintMaskChannel::Alpha);
        assert_eq!(FacepaintStyle::FullFaceSmeared.layers()[0].mask_channel, FacepaintMaskChannel::Alpha);
        assert_eq!(FacepaintStyle::FullFaceMask.layers()[0].mask_channel, FacepaintMaskChannel::Alpha);
        assert_eq!(FacepaintStyle::WarPaint.layers()[0].mask_channel, FacepaintMaskChannel::Red);
        assert_ne!(FACEPAINT_GPU_MAGIC_RED, FACEPAINT_GPU_MAGIC_ALPHA);
        let id = non_identity_facepaint_uv([1.0, 1.0, 0.0, 0.0]);
        assert_ne!(id[0], 1.0);
        assert!((id[0] - 1.0).abs() < 1e-4);
        assert_eq!(non_identity_facepaint_uv([1.15, 1.15, -0.075, -0.05]), [1.15, 1.15, -0.075, -0.05]);
    }

    #[test]
    fn deco_zone_classifier_matches_verified_pso_records() {
        assert_eq!(
            classify_deco_zone_fields(DECO_CAT_UPPER_VAL, 1, 4, 25.0679, 16.9363, -20.8046, 0.0967),
            Some(DecoTattooZone::LeftArm)
        );
        assert_eq!(classify_deco_zone_fields(DECO_CAT_UPPER_VAL, 1, 4, 10.0, 10.0, -2.0, -1.5), Some(DecoTattooZone::RightArm));
        assert_eq!(
            classify_deco_zone_fields(DECO_CAT_UPPER_VAL, 2, 2, 3.9527, 3.9527, -1.474, -0.0832),
            Some(DecoTattooZone::Hands)
        );
        assert_eq!(classify_deco_zone_fields(DECO_CAT_UPPER_VAL, 1, 2, 4.0, 4.0, -0.8, -2.1), Some(DecoTattooZone::Chest));
        assert_eq!(
            classify_deco_zone_fields(DECO_CAT_UPPER_VAL, 1, 3, 2.3991, 2.0622, -1.3801, -0.8742),
            Some(DecoTattooZone::Back)
        );
        assert_eq!(classify_deco_zone_fields(DECO_CAT_LOWER_VAL, 1, 4, 4.0, 4.0, -2.5, -1.0), Some(DecoTattooZone::LeftLeg));
        assert_eq!(classify_deco_zone_fields(DECO_CAT_LOWER_VAL, 1, 4, 4.0, 4.0, -0.5, -1.0), Some(DecoTattooZone::RightLeg));
        assert_eq!(classify_deco_zone_fields(DECO_CAT_HEADS, 1, 2, 1.0, 1.0, 0.0, 0.0), Some(DecoTattooZone::Head));
    }

    #[test]
    fn nude_overlay_remap_and_mode5_areola_clamp() {
        assert_eq!(remap_nude_overlay_hash(OV_GENITAL_LUCIA_STOCK, None), OV_GENITAL_LUCIA_STOCK);
        assert_eq!(remap_nude_overlay_hash(OV_GENITAL_LUCIA_STOCK, Some(BodySkinShade::OliveMedium)), OV_GENITAL_LUCIA_STOCK);
        assert_eq!(remap_nude_overlay_hash(OV_GENITAL_LUCIA_STOCK, Some(BodySkinShade::RichBrown)), OV_GENITAL_RICH_BROWN);
        assert_eq!(remap_nude_overlay_hash(OV_GENITAL_LUCIA_STOCK, Some(BodySkinShade::DeepEbony)), OV_GENITAL_DEEP_EBONY);
        assert_eq!(remap_nude_overlay_hash(0x961F_56BD, Some(BodySkinShade::RichBrown)), 0x961F_56BD);

        assert_ne!(BodySkinShade::Light.upper_albedo(false), Some((0xD707_1F8B_A24E_3738, 0x27D8_5C83_D558_37F1)));
        assert_eq!(BodySkinShade::Light.upper_albedo(false), Some((0xD226_1FF5_75ED_0C50, 0xD226_1FF5_75ED_0C50)));

        assert!(!needs_mandy_native_areola_overlay(CharacterSlot::Mandy, None));
        assert!(!needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::Light)));
        assert!(needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::PorcelainFair)));
        assert!(needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::WarmGolden)));
        assert!(needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::OliveMedium)));
        assert!(needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::RichBrown)));
        assert!(needs_mandy_native_areola_overlay(CharacterSlot::Mandy, Some(BodySkinShade::DeepEbony)));
        assert!(!needs_mandy_native_areola_overlay(CharacterSlot::Lucia, Some(BodySkinShade::RichBrown)));
        assert!(!needs_mandy_native_areola_overlay(CharacterSlot::Vicky, Some(BodySkinShade::RichBrown)));
        assert!(!needs_mandy_native_areola_overlay(CharacterSlot::Jason, Some(BodySkinShade::RichBrown)));

        assert!(!should_suppress_overlay_for_shade(OV_MANDY_UPPER_PEACH, None));
        assert!(!should_suppress_overlay_for_shade(OV_MANDY_UPPER_PEACH, Some(BodySkinShade::Light)));
        assert!(should_suppress_overlay_for_shade(OV_MANDY_UPPER_PEACH, Some(BodySkinShade::RichBrown)));
        assert!(should_suppress_overlay_for_shade(OV_MANDY_UPPER_PEACH, Some(BodySkinShade::DeepEbony)));
        assert!(!should_suppress_overlay_for_shade(OV_AREOLA_FR1_NATIVE, Some(BodySkinShade::DeepEbony)));

        assert_eq!(tune_mode5_delta_for_skin([0.025, -2.0, 0.3], [0.080, 0.0, 0.130]), None);
        assert_eq!(tune_mode5_delta_for_skin([0.157, 0.0, 0.0], [0.431, 1.0, 0.100]), None);
        assert_eq!(tune_mode5_delta_for_skin([0.025, -2.0, 0.3], [0.431, 1.0, 0.100]), Some([0.075, 0.0, 0.20]));
        assert_eq!(tune_mode5_delta_for_skin([0.132, -2.0, 0.5], [0.312, 0.486, 0.100]), Some([0.132, 0.0, 0.20]));
    }

    #[test]
    fn cellulite_and_stretchmarks_are_strictly_independent_and_respect_mode6_cap() {
        let mut out = [(0u32, 0i32); 12];

        let mut d = BodyDetails::default();
        d.stretchmarks_style = StretchmarksStyle::HipsButt;
        d.stretchmarks = 0.8;
        let n = collect_active_overlays(d, true, 2, &mut out);
        let hashes: Vec<u32> = out[..n].iter().map(|&(h, _)| h).collect();
        assert_eq!(hashes, vec![OV_STRETCH_HIPS_THIGHS, OV_STRETCH_UPPER_HIPS]);
        assert!(!hashes.contains(&0x4AEC_C0C7));
        assert!(!hashes.contains(&OV_CELLULITE_BUTT));
        assert!(!hashes.contains(&OV_CELLULITE_HIPS_THIGHS));

        let mut d_cell = BodyDetails::default();
        d_cell.cellulite = 0.6;
        let n_cell = collect_active_overlays(d_cell, false, 2, &mut out);
        let cell_hashes: Vec<u32> = out[..n_cell].iter().map(|&(h, _)| h).collect();
        assert_eq!(cell_hashes, vec![OV_CELLULITE_BUTT, OV_CELLULITE_HIPS_THIGHS]);
        assert!(!cell_hashes.contains(&0xA4C3_F474));
        assert_eq!(out[0].1, 60);

        let mut d_both = BodyDetails::default();
        d_both.cellulite = 1.0;
        d_both.stretchmarks_style = StretchmarksStyle::FullBody;
        d_both.stretchmarks = 1.0;
        let n_fem_z2 = collect_active_overlays(d_both, false, 2, &mut out);
        assert_eq!(n_fem_z2, 3, "female Zone-2 Mode-6 must stay <= 3 (+1 vulva = 4)");
        assert_eq!(out[0].0, OV_CELLULITE_BUTT);
        assert_eq!(out[1].0, OV_STRETCH_HIPS_THIGHS);
        assert_eq!(out[2].0, OV_STRETCH_UPPER_HIPS);

        let n_male_z2 = collect_active_overlays(d_both, true, 2, &mut out);
        assert_eq!(n_male_z2, 4);
    }

    #[test]
    fn swapped_character_face_bypasses_head_ethnicity_and_auto_matches_body_shade() {
        let mut d = BodyDetails::default();
        d.head_ethnicity = HeadEthnicity::African;
        d.body_skin_shade = BodySkinShade::MatchEthnicity;

        let stock = apply_face_mix_appearance_override(d, false, false, BodySkinShade::Light);
        assert_eq!(stock.head_ethnicity, HeadEthnicity::African);
        assert_eq!(stock.effective_body_skin_shade(), Some(BodySkinShade::RichBrown));

        let cal = apply_face_mix_appearance_override(d, true, false, BodySkinShade::Light);
        assert_eq!(cal.head_ethnicity, HeadEthnicity::Default);
        assert_eq!(cal.effective_body_skin_shade(), Some(BodySkinShade::Light));

        let same_body = apply_face_mix_appearance_override(d, true, false, BodySkinShade::MatchEthnicity);
        assert_eq!(same_body.head_ethnicity, HeadEthnicity::Default);
        assert_eq!(same_body.effective_body_skin_shade(), None);

        let mut manual = d;
        manual.body_skin_shade = BodySkinShade::DeepEbony;
        let after_manual = apply_face_mix_appearance_override(manual, true, true, BodySkinShade::Light);
        assert_eq!(after_manual.head_ethnicity, HeadEthnicity::Default);
        assert_eq!(after_manual.effective_body_skin_shade(), Some(BodySkinShade::DeepEbony));
    }

    #[test]
    fn male_tanlines_use_verified_male_overlays_never_female_bikini() {
        let mut out = [(0u32, 0i32); 12];
        let female_only_tops = [OV_TAN_BIKINI_UP, OV_TAN_HALTER_UP, OV_TAN_CROP_UP, OV_TAN_SUNBURN_UP, 0x9FF7_9141];

        for style in TanlinesStyle::ALL {
            if style == TanlinesStyle::Off {
                continue;
            }
            let mut d = BodyDetails::default();
            d.tanlines_style = style;
            d.tanlines = 1.0;

            let nm = collect_active_overlays(d, true, 0, &mut out);
            assert_eq!(nm, 2, "male {style:?} must emit upper + lower pair");
            for &(h, pct) in &out[..nm] {
                assert_eq!(pct, 100);
                assert!(!female_only_tops.contains(&h), "male {style:?} must never emit female/head overlay {h:#010x}");
            }

            let nf = collect_active_overlays(d, false, 0, &mut out);
            assert_eq!(nf, 2, "female {style:?} must emit upper + lower pair");
            assert!(
                !out[..nf].iter().any(|&(h, _)| h == 0x9FF7_9141),
                "female {style:?} must never emit mis-tagged head mask 0x9FF7_9141"
            );
        }

        let mut d = BodyDetails::default();
        d.tanlines = 0.75;
        d.tanlines_style = TanlinesStyle::Bikini;
        let n = collect_active_overlays(d, true, 0, &mut out);
        assert_eq!(&out[..n], &[(OV_TAN_MALE_SHIRTLESS_UP, 75), (OV_TAN_MALE_TRUNKS_LO, 75)]);

        d.tanlines_style = TanlinesStyle::HalterBikini;
        let n = collect_active_overlays(d, true, 0, &mut out);
        assert_eq!(&out[..n], &[(OV_TAN_MALE_SHIRTLESS_UP, 75), (OV_TAN_MALE_BOARDSHORTS_LO, 75)]);

        d.tanlines_style = TanlinesStyle::TankShorts;
        let n = collect_active_overlays(d, true, 0, &mut out);
        assert_eq!(&out[..n], &[(OV_TAN_TANK_UP, 75), (OV_TAN_SHORTS_LO, 75)]);

        d.tanlines_style = TanlinesStyle::CropBikini;
        let n = collect_active_overlays(d, true, 0, &mut out);
        assert_eq!(&out[..n], &[(OV_TAN_MALE_TSHIRT_UP, 75), (OV_TAN_SHORTS_LO, 75)]);
        assert!(!out[..n].iter().any(|&(h, _)| h == OV_TAN_BIKINI_LO));

        d.tanlines_style = TanlinesStyle::SunburnBikini;
        let n = collect_active_overlays(d, true, 0, &mut out);
        assert_eq!(&out[..n], &[(OV_TAN_MALE_SUNBURN_UP, 75), (OV_TAN_MALE_SUNBURN_LO, 75)]);
    }

    #[test]
    fn dark_skin_tanline_delta_preserves_eumelanin_and_boosts_melanin_contrast() {
        let mandy = tanline_delta_for_base([0.115, 0.000, 0.130]);
        assert!((mandy[0] - 0.070).abs() < 1e-4);
        assert!(mandy[1].abs() < 1e-4);
        assert!((mandy[2] - 0.015).abs() < 1e-4);

        let vicky = tanline_delta_for_base([0.169, 1.000, 0.002]);
        assert!((vicky[0] - 0.082).abs() < 1e-4);
        assert!((vicky[1] - (-1.000)).abs() < 1e-4);
        assert!((vicky[2] - 0.080).abs() < 1e-4);

        let rich_brown = tanline_delta_for_base([0.391, 0.350, 0.000]);
        assert!(rich_brown[0] >= 0.15, "rich brown d_mel too weak: {:?}", rich_brown);
        assert!(rich_brown[1] >= -0.05, "rich brown d_blend must not lighten dark skin: {:?}", rich_brown);
        assert!(0.391 + rich_brown[0] <= 0.95);
    }

    #[test]
    fn chest_and_arm_hair_region_masks_are_disjoint_and_preserve_armpits() {
        for i in 0..8 {
            assert_eq!(
                UPPER_CHEST_HAIR_MASK[i] & UPPER_ARM_HAIR_MASK[i],
                0,
                "word {i} overlaps between chest and arm hair masks"
            );
        }
        let armpit_mask = build_hair_region_mask(&[188, 228, 229, 230]);
        for i in 0..8 {
            assert_eq!(UPPER_CHEST_HAIR_MASK[i] & armpit_mask[i], 0);
            assert_eq!(UPPER_ARM_HAIR_MASK[i] & armpit_mask[i], 0);
        }
        let mut only_arms_hidden = [0u32; 8];
        apply_upper_hair_region_masks(&mut only_arms_hidden, false, true);
        for &b in &[149u8, 150, 152, 164, 165, 166, 167, 168, 169, 178, 189, 190, 192, 204, 205, 206, 207, 208, 209, 218] {
            assert_ne!(only_arms_hidden[(b >> 5) as usize] & (1u32 << (b & 31)), 0);
        }
        for &b in &[2u8, 10, 20, 35, 57] {
            assert_eq!(only_arms_hidden[(b >> 5) as usize] & (1u32 << (b & 31)), 0);
        }

        let mut only_chest_hidden = [0u32; 8];
        apply_upper_hair_region_masks(&mut only_chest_hidden, true, false);
        for &b in &[2u8, 10, 20, 35, 57] {
            assert_ne!(only_chest_hidden[(b >> 5) as usize] & (1u32 << (b & 31)), 0);
        }
        for &b in &[149u8, 166, 189, 206] {
            assert_eq!(only_chest_hidden[(b >> 5) as usize] & (1u32 << (b & 31)), 0);
        }
    }

    #[test]
    fn variation_cache_hash_salt_distinguishes_all_eye_colors() {
        let base_h = 0xDEAD_BEEFu32;
        assert_eq!(mix_variation_hash(base_h, 0), base_h);
        let mut seen = std::collections::HashSet::new();
        seen.insert(base_h);
        for &eye in &EyeColor::ALL {
            let mut d = BodyDetails::default();
            d.eye_color = eye;
            let salt = d.appearance_sig() as u64;
            let h = mix_variation_hash(base_h, salt);
            if eye == EyeColor::Default {
                assert_eq!(h, base_h);
            } else {
                assert_ne!(h, 0);
                assert_ne!(h, base_h);
                assert!(seen.insert(h), "duplicate salted hash for {:?}", eye);
            }
            assert_eq!(mix_variation_hash(base_h, salt), h);
        }

        record_var_key_app(CharacterSlot::Jason, 0x1122_3344, 0x0000_000D);
        record_var_key_app(CharacterSlot::Lucia, 0x1122_3344, 0x0000_0002);
        assert_eq!(lookup_var_key_app(CharacterSlot::Jason, 0x1122_3344), Some(0x0000_000D));
        assert_eq!(lookup_var_key_app(CharacterSlot::Lucia, 0x1122_3344), Some(0x0000_0002));
        record_var_key_app(CharacterSlot::Jason, 0x1122_3344, 0x0000_0005);
        assert_eq!(lookup_var_key_app(CharacterSlot::Jason, 0x1122_3344), Some(0x0000_0005));
    }

    #[test]
    fn pubic_and_armpit_lod_ladders_are_strictly_distinct() {
        assert_eq!(target_pubic_lod_hash(PubicHairStyle::Default), 0);
        assert_eq!(target_pubic_lod_hash(PubicHairStyle::Shaved), 0);
        assert_eq!(target_pubic_lod_hash(PubicHairStyle::Light), LOD_BODYHAIR);
        assert_eq!(target_pubic_length_hash(PubicHairStyle::Light), LEN_SHAVE_BODYHAIR_002);
        assert_eq!(target_pubic_lod_hash(PubicHairStyle::Natural), LOD_BODYHAIR);
        assert_eq!(target_pubic_length_hash(PubicHairStyle::Natural), 0);
        assert_eq!(target_pubic_lod_hash(PubicHairStyle::FullBush), LOD_DEFAULT);
        assert_eq!(target_pubic_length_hash(PubicHairStyle::FullBush), 0);
        assert_ne!(target_pubic_lod_hash(PubicHairStyle::Natural), target_pubic_lod_hash(PubicHairStyle::FullBush));

        assert_eq!(target_armpit_lod_hash(ArmpitHairStyle::Stubble), LOD_BODYHAIR);
        assert_eq!(target_armpit_lod_hash(ArmpitHairStyle::Light), LOD_BEARD);
        assert_eq!(target_armpit_lod_hash(ArmpitHairStyle::Regular), LOD_BEARD_LONG);
        assert_eq!(target_armpit_lod_hash(ArmpitHairStyle::Thick), LOD_DEFAULT);
        assert_eq!(target_armpit_matmap_hash(ArmpitHairStyle::Light), MATMAP_SHORT_LOWGLOSS);
        assert_eq!(target_armpit_matmap_hash(ArmpitHairStyle::Regular), MATMAP_FUR_THICK_LOWGLOSS);
        assert_eq!(target_armpit_matmap_hash(ArmpitHairStyle::Thick), MATMAP_FULL_THICK);
        assert_eq!(target_pubic_matmap_hash(PubicHairStyle::Natural), MATMAP_SHORT_LOWGLOSS);
        assert_eq!(target_pubic_matmap_hash(PubicHairStyle::FullBush), MATMAP_FUR_THICK_LOWGLOSS);
    }

    #[test]
    fn swapped_face_mode4_header_shift_and_delta_math() {
        let mut hdr = [
            0x0000_0000,
            0x0000_0000,
            0x0000_0028,
            0x0020_0028,
            0x005C_0028,
            0x0040_0028,
            0x0044_0028,
            0x0030_0028,
            (0x0028 << 16) | 1,
            0x0038_0058,
        ];
        let new_sz = shift_overlay_hdr_for_extra_mode4(&mut hdr, 0x58).expect("shift cnt=0");
        assert_eq!(new_sz, 0x78);
        assert_eq!(hdr[3], 0x1020_0028);
        assert_eq!(hdr[4], 0x005C_0048);
        assert_eq!(hdr[5], 0x0040_0048);
        assert_eq!(hdr[6], 0x0044_0048);
        assert_eq!(hdr[7], 0x0030_0048);
        assert_eq!(hdr[8], (0x0048 << 16) | 1);
        assert_eq!(hdr[9], 0x0038_0078);

        hdr[3] = 0x2020_0028;
        let new_sz2 = shift_overlay_hdr_for_extra_mode4(&mut hdr, 0xB8).expect("shift cnt=2");
        assert_eq!(new_sz2, 0xD8);
        assert_eq!(hdr[3] >> 28, 3);
        assert_eq!(hdr[3] & 0xFFFF, 0x28);

        let mut full = hdr;
        full[3] = 0xF020_0028;
        assert_eq!(shift_overlay_hdr_for_extra_mode4(&mut full, 0x200), None);
        assert_eq!(shift_overlay_hdr_for_extra_mode4(&mut hdr, 0xFFF0), None);

        let lighten = compute_swapped_face_mode4_delta([0.431, 1.000, 0.100], [0.080, 0.000, 0.130]).expect("lighten");
        assert!((lighten[0] - (-0.351)).abs() < 1e-4);
        assert!((lighten[1] - (-1.000)).abs() < 1e-4);
        assert!((lighten[2] - 0.030).abs() < 1e-4);

        let darken = compute_swapped_face_mode4_delta([0.080, 0.000, 0.130], [0.431, 1.000, 0.100]).expect("darken");
        assert!((darken[0] - 0.351).abs() < 1e-4);
        assert!((darken[1] - 1.000).abs() < 1e-4);

        assert_eq!(compute_swapped_face_mode4_delta([0.431, 1.000, 0.100], [0.433, 0.998, 0.101]), None);
    }
}

fn forward_contact(handler: usize, cat: u32, item: u32, drawable: usize) {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    type Publish = unsafe extern "C" fn(usize, u32, u32, usize);
    static PUBLISH: std::sync::OnceLock<Option<Publish>> = std::sync::OnceLock::new();
    let callback = PUBLISH.get_or_init(|| unsafe {
        let name: Vec<u16> = "bbc_mods.dll".encode_utf16().chain([0]).collect();
        let module = GetModuleHandleW(name.as_ptr());
        let symbol = if module.is_null() { None } else { GetProcAddress(module, c"bbc_contact_drawable_v1".as_ptr().cast()) };
        tracing::info!("vi_body [contact_mesh] Intimacy bridge={}", symbol.is_some());
        symbol.map(|p| std::mem::transmute::<_, Publish>(p))
    });
    if let Some(f) = callback {
        unsafe { f(handler, cat, item, drawable) }
    }
}
