use std::ffi::{CStr, c_char, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};

pub use bbc_runtime::clock::ms;
pub use bbc_runtime::hash::joaat;
pub use bbc_runtime::memory::{is_pointer, read};

pub static BASE: AtomicUsize = AtomicUsize::new(0);

pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

pub const RVA_CATALOG_TREE: usize = 0x0ABB_8E50;
pub const RVA_CAT_SUBCATS: usize = 0x03E9_B500;
pub const ENTRY_CAT_SUBCATS: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];

pub const RVA_UI_PUSH_EVENT: usize = 0x01B9_6760;
pub const ENTRY_UI_PUSH_EVENT: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];

pub const RVA_UNLOCK: usize = 0x04D9_DAB0;
pub const ENTRY_UNLOCK: &[u8] = &[0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10];
pub const RVA_NATIVES_LOCK: usize = 0x0AAD_44E0;

pub const RVA_REGISTER_PROMPT: usize = 0x0375_8B00;
pub const ENTRY_REGISTER_PROMPT: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xD8, 0x00, 0x00, 0x00];

pub const RVA_TEXT_LOOKUP: usize = 0x0375_D280;
pub const RVA_TEXT_DEFAULT_HANDLE: usize = 0x0AB4_44D8;

pub const RVA_UIAPP_MGR_PTR: usize = 0x0999_ABD8;
pub const RVA_UIAPP_IS_ACTIVE: usize = 0x0006_E5D0;
pub const SHOP_MENU_APP_HASH: u32 = 0x4CE0_2008;

pub const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
pub const RVA_PED_POOL: usize = 0x0ABB_6918;
pub const RVA_COMP_MUL: usize = 0x0ABB_EECC;
pub const RVA_COMP_TABLE: usize = 0x0ABB_EED8;
pub const RVA_COMP_POOL: usize = 0x0ABB_EEE8;

pub const RVA_ITEM_DEF: usize = 0x0006_5FB0;
pub const RVA_GET_PED_COMP: usize = 0x00FE_83B0;
pub const RVA_GET_PED_FLAGS: usize = 0x04EF_6280;
pub const RVA_GET_REQ_INFO: usize = 0x04E5_9150;
pub const RVA_REQ_ALLOC: usize = 0x01AD_8D40;
pub const RVA_REQ_INIT: usize = 0x01AA_B2B0;
pub const RVA_REQ_ATTACH: usize = 0x01AD_8A60;
pub const RVA_REQ_REMOVE: usize = 0x0277_7040;
pub const RVA_REQ_ADD: usize = 0x01D8_E120;
pub const RVA_REQ_SUBMIT: usize = 0x0279_93D0;
pub const RVA_CB1_INVOKE: usize = 0x0279_9230;
pub const RVA_CB1_COPY: usize = 0x0236_C450;
pub const RVA_CB2_INVOKE: usize = 0x0279_9220;
pub const RVA_CB2_COPY: usize = 0x013B_41F0;
pub const RVA_CB_NOOP: usize = 0x0000_4380;

pub const ENT_MODEL_INFO_OFF: usize = 0x20;
pub const ENT_KIND_OFF: usize = 0x30;
pub const ENT_POS_OFF: usize = 0x70;
pub const ENT_HANDLE_OFF: usize = 0x9C;
pub const MI_KEY64_OFF: usize = 0x60;

pub const LUCIA_MODEL_KEY: u64 = 0x6B13_B6B4_3F95_9856;
pub const MANDY_MODEL_KEY: u64 = 0x9546_0BFD_B390_7738;
pub const VICKI_MODEL_KEY: u64 = 0x6307_3D1E_E4A0_783A;
pub const JASON_MODEL_KEY: u64 = 0xFBF1_DAE4_1545_B75D;

pub const MANDY_BODYUPPERS: u32 = 0x806B_7D17;
pub const MANDY_BODYLOWERS: u32 = 0x2D33_8191;
pub const VICKI_BODYUPPERS: u32 = 0x0E90_6361;
pub const VICKI_BODYLOWERS: u32 = 0x322B_75C7;

pub const CAT_WARDROBE_LUCIA: u32 = 0xD1F7_F979;
pub const CAT_WARDROBE_JASON: u32 = 0x5843_69CB;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProtagSlot {
    Lucia = 0,
    Mandy = 1,
    Vicky = 2,
    Jason = 3,
}

impl ProtagSlot {
    pub const ALL: [ProtagSlot; 4] = [ProtagSlot::Lucia, ProtagSlot::Mandy, ProtagSlot::Vicky, ProtagSlot::Jason];

    #[inline]
    pub const fn key_name(self) -> &'static str {
        match self {
            ProtagSlot::Lucia => "lucia",
            ProtagSlot::Mandy => "mandy",
            ProtagSlot::Vicky => "vicky",
            ProtagSlot::Jason => "jason",
        }
    }
}

pub fn player_ped() -> Option<usize> {
    let b = base();
    if b == 0 {
        return None;
    }
    let p = read::<usize>(b + RVA_PLAYER_PED)?;
    if is_pointer(p) { Some(p) } else { None }
}

pub fn ped_model_key(ped: usize) -> Option<u64> {
    let mi = read::<usize>(ped + ENT_MODEL_INFO_OFF)?;
    read::<u64>(mi + MI_KEY64_OFF)
}

pub fn identify_protagonist(ped: usize, worn_items: &[u32]) -> Option<ProtagSlot> {
    let key = ped_model_key(ped)?;
    match key {
        JASON_MODEL_KEY => Some(ProtagSlot::Jason),
        MANDY_MODEL_KEY => Some(ProtagSlot::Mandy),
        VICKI_MODEL_KEY => Some(ProtagSlot::Vicky),
        LUCIA_MODEL_KEY => {
            if worn_items.iter().any(|&it| it == MANDY_BODYUPPERS || it == MANDY_BODYLOWERS) {
                Some(ProtagSlot::Mandy)
            } else if worn_items.iter().any(|&it| it == VICKI_BODYUPPERS || it == VICKI_BODYLOWERS) {
                Some(ProtagSlot::Vicky)
            } else {
                Some(ProtagSlot::Lucia)
            }
        }
        _ => None,
    }
}

pub fn is_shop_menu_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(mgr) = read::<usize>(b + RVA_UIAPP_MGR_PTR) else {
        return false;
    };
    if !is_pointer(mgr) {
        return false;
    }
    let entries = read::<usize>(mgr + 0x20).unwrap_or(0);
    let count = read::<u16>(mgr + 0x28).unwrap_or(0);
    if !is_pointer(entries) || count == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, u16, u32) -> u8 = unsafe { std::mem::transmute(b + RVA_UIAPP_IS_ACTIVE) };
    unsafe { f(entries, count, SHOP_MENU_APP_HASH) != 0 }
}

pub fn lookup_text(hash: u32) -> Option<String> {
    if hash == 0 {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    if read::<u32>(b + RVA_TEXT_DEFAULT_HANDLE).unwrap_or(0) == 0 {
        return None;
    }
    let mut handle: [u32; 2] = [0, u32::MAX];
    let f: unsafe extern "system" fn(*mut c_void, u32, u32) -> *const c_char =
        unsafe { std::mem::transmute(b + RVA_TEXT_LOOKUP) };
    let ptr = unsafe { f(handle.as_mut_ptr() as *mut c_void, hash, 0) };
    if !is_pointer(ptr as usize) {
        return None;
    }
    let s = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().trim().to_string();
    if s.is_empty() || s == "NULL" { None } else { Some(s) }
}
