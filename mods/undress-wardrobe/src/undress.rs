use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::memory::{poke, read};
use bbc_runtime::{detour, thread};

const RVA_PUT_PIECE: usize = 0x0385_0C10;
const RVA_LOCK: usize = 0x0000_4B40;
const RVA_UNLOCK: usize = 0x04D9_DAB0;
const RVA_NATIVES_LOCK: usize = 0x0AAD_44E0;
const RVA_CLOTH_LOCK: usize = 0x0789_5AB8;
const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
const RVA_ITEM_DEF: usize = 0x0006_5FB0;
const RVA_GET_NUDE_TOKEN: usize = 0x03E4_9960;
const RVA_WHITELIST_ADD: usize = 0x0277_6A40;
const RVA_COMP_MUL: usize = 0x0ABB_EECC;
const RVA_COMP_TABLE: usize = 0x0ABB_EED8;
const RVA_COMP_POOL: usize = 0x0ABB_EEE8;
const RVA_UI_REFRESH_FIELD: usize = 0x044D_1200;
const RVA_UI_REFRESH_OBJECT: usize = 0x044D_11D0;
const RVA_IS_WHEEL_UP: usize = 0x0012_AC20;
const RVA_UI_SCREENS: usize = 0x0999_ABD8;
const RVA_QUICK_SELECT_STATE: usize = 0x09DC_62D0;
const RVA_PAD_SET_BUTTON: usize = 0x0439_EEB0;
const IS_WHEEL_UP_ENTRY: &[u8] = &[0x48, 0x8B, 0x05, 0xB1, 0xFF, 0x86, 0x09, 0x0F, 0xB7, 0x50, 0x28];
const PAD_SET_BUTTON_ENTRY: &[u8] = &[0xB8, 0x01, 0x00, 0x00, 0x00, 0xC4, 0xE2, 0x69, 0xF7, 0xC0];
const GET_NUDE_TOKEN_ENTRY: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD6, 0x89, 0xCA, 0x44];
const WHITELIST_ADD_ENTRY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];

const ENTRIES: &[(usize, &[u8])] = &[
    (RVA_PUT_PIECE, &[0x41, 0x57, 0x41, 0x56, 0x56]),
    (RVA_UI_REFRESH_FIELD, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89]),
    (RVA_UI_REFRESH_OBJECT, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89]),
    (RVA_IS_WHEEL_UP, IS_WHEEL_UP_ENTRY),
    (RVA_PAD_SET_BUTTON, PAD_SET_BUTTON_ENTRY),
    (RVA_GET_NUDE_TOKEN, GET_NUDE_TOKEN_ENTRY),
    (RVA_WHITELIST_ADD, WHITELIST_ADD_ENTRY),
];

pub(crate) const WHEEL_ROOT: u32 = 0xaae9_639c;
const TILE_TYPE: u64 = 0x1D_1AA6_6940;

const R_ITEMSLOTS: usize = 0x18;
const R_CATEGORY: usize = 0x6C;
const R_ITEM_NAME: usize = 0x70;
const R_CENTRAL_NAME: usize = 0x78;
const R_FOCUS: usize = 0xFC;
const R_TAB_INDEX: usize = 0x104;
const R_TAB_WEAPONS: usize = 0x108;
const R_TAB_VEH_VIS: usize = 0x109;
const R_TAB_VEHICLE: usize = 0x10A;
const R_TAB_ITEMS: usize = 0x10B;
const R_ITEM_N: usize = 0x110;
const R_ITEM_OF: usize = 0x114;
const R_ITEM_COUNTER: usize = 0x118;
const R_USE_VISIBLE: usize = 0x13E;
const R_USE_ENABLED: usize = 0x13F;
const R_USE_LABEL: usize = 0x148;
const R_WEAR_VISIBLE: usize = 0x150;
const R_WEAR_ENABLED: usize = 0x151;
const R_WEAPONSLOTS: usize = 0x20;
const R_QUICK_LEFT: usize = 0x190;
const R_QUICK_RIGHT: usize = 0x1A0;
const ROOT_SIZE: usize = 0x1B0;
const OUR_ROOT_FIELDS: &[usize] =
    &[R_CATEGORY, R_ITEM_NAME, R_ITEM_N, R_ITEM_OF, R_ITEM_COUNTER, R_USE_VISIBLE, R_USE_ENABLED, R_WEAR_VISIBLE, R_WEAR_ENABLED];

const WW_TAB_VEHICLE_LO: u32 = 0x155a_962c;
const WW_TAB_VEHICLE_UP: u32 = 0x8f4c_1e6f;
const WW_TAB_ITEMS_LO: u32 = 0xbdc3_1176;
const WW_TAB_ITEMS_UP: u32 = 0xf522_df79;
const TXT_CLOTHING: u32 = 0x73dd_5ef9;
const TXT_PROMPT_FALLBACK: u32 = 0xdd55_35f5;
const TXT_BRA: u32 = 0xBEBE_1001;
const TXT_UNDERWEAR: u32 = 0xBEBE_1002;
const TXT_ACCESSORIES: u32 = 0xBEBE_1003;

const TAB_WEAPONS: u8 = 0;
const TAB_ITEMS: u8 = 1;
const TAB_CLOTHES: u8 = 2;

const PAD_BTN_LB: u32 = 2;
const PAD_BTN_RB: u32 = 3;
const PAD_BTN_B: u32 = 5;
const PAD_BTN_A: u32 = 6;
const PAD_BTN_DPAD_DOWN: u32 = 14;

const ITEMS: &[(&str, u32, &[u32])] = &[
    (
        "Top",
        0x3975_384e,
        &[
            0xb717_4333,
            0x3f50_f104,
            0x1b3e_549c,
            0x70d4_be6a,
            0xb82d_0dba,
            0xac64_1c9a,
            0x690f_fee0,
            0x96b7_9275,
            0xe067_789f,
            0xac82_ad6b,
        ],
    ),
    ("Bra / Pasties", TXT_BRA, &[0xa997_270c, 0x3459_6ce1, 0xb26e_035d, 0x1fa3_2872, 0xb448_9362]),
    ("Bottoms", 0xe16f_0df6, &[0x1d4c_528a, 0x9173_11a8, 0xa0e3_ab7f]),
    ("Underwear", TXT_UNDERWEAR, &[0x768b_c00a, 0x4e34_7dc1]),
    ("Shoes", 0xb2e0_e00e, &[0xd7c6_badd, 0x777e_c6ef, 0x7b42_0f92]),
    ("Accessories", TXT_ACCESSORIES, &[0xd49a_5421, 0x284f_1925, 0xe42f_a6f7, 0x7fe8_4e9e, 0xb8f8_d0ae, 0x7939_aa29]),
];

static ON: AtomicBool = AtomicBool::new(true);
static BASE: AtomicUsize = AtomicUsize::new(0);
static LAST_TICK: AtomicU64 = AtomicU64::new(0);
static LAST_STEP: AtomicU64 = AtomicU64::new(0);
static LAST_KEEP: AtomicU64 = AtomicU64::new(0);

static ROOT: AtomicUsize = AtomicUsize::new(0);
static SLOT_TILE: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
static TAB_STATE: AtomicU8 = AtomicU8::new(TAB_WEAPONS);
static CLOTHING_SWALLOW_UNTIL: AtomicU64 = AtomicU64::new(0);
static WHEEL_CLOSED_AT: AtomicU64 = AtomicU64::new(0);
static ORIG_PAD_SET_BUTTON: AtomicUsize = AtomicUsize::new(0);
static WHEEL_PAD: AtomicUsize = AtomicUsize::new(0);
static SWALLOW_RB: AtomicBool = AtomicBool::new(false);
static SWALLOW_A: AtomicBool = AtomicBool::new(false);
static SWALLOW_DOWN: AtomicBool = AtomicBool::new(false);
static WAS_RB: AtomicBool = AtomicBool::new(false);
static WAS_A: AtomicBool = AtomicBool::new(false);
static WAS_DOWN: AtomicBool = AtomicBool::new(false);
static WAS_B: AtomicBool = AtomicBool::new(false);
static USED_IN_FOCUS: AtomicBool = AtomicBool::new(false);
static WHEEL_CANCELLED: AtomicBool = AtomicBool::new(false);
static PENDING: [AtomicUsize; 8] = [const { AtomicUsize::new(0) }; 8];
static PENDING_AT: AtomicU64 = AtomicU64::new(0);
static WHEEL_CTX: AtomicUsize = AtomicUsize::new(0);
static WHEEL_TID: AtomicU32 = AtomicU32::new(0);
static FOCUSED_SLOT: AtomicU8 = AtomicU8::new(255);
static FOCUS_SEEN: AtomicU32 = AtomicU32::new(u32::MAX);
const FOCUS_NONE: u32 = 0xA;
static SELECT: AtomicU8 = AtomicU8::new(255);
static NEED_REDRAW: AtomicBool = AtomicBool::new(false);
static NEED_FULL_REDRAW: AtomicBool = AtomicBool::new(false);
static INPUT: AtomicU8 = AtomicU8::new(0);
static WHEEL_HELD: AtomicBool = AtomicBool::new(false);
static ICON: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Default)]
struct NativeTileSnap {
    valid: bool,
    icon: u64,
    visible: u8,
    enabled: u8,
    active: u8,
    badge_1c: u8,
    equipped_1d: u8,
    empty: u8,
    ammo_type: u32,
    cur: u32,
    total: u32,
    counter_vis: u8,
    checked_88: u8,
}

#[derive(Clone, Copy, Default)]
struct NativeRootSnap {
    valid: bool,
    category: u32,
    item_name: u32,
    item_n: u32,
    item_of: u32,
    item_counter: u8,
    use_vis: u8,
    use_en: u8,
    wear_vis: u8,
    wear_en: u8,
}

static NATIVE_SNAP: Mutex<[NativeTileSnap; 8]> = Mutex::new(
    [NativeTileSnap {
        valid: false,
        icon: 0,
        visible: 1,
        enabled: 0,
        active: 0,
        badge_1c: 0,
        equipped_1d: 0,
        empty: 1,
        ammo_type: 0,
        cur: 1,
        total: 1,
        counter_vis: 0,
        checked_88: 0,
    }; 8],
);

static NATIVE_ROOT_SNAP: Mutex<NativeRootSnap> = Mutex::new(NativeRootSnap {
    valid: false,
    category: 0,
    item_name: 0,
    item_n: 0,
    item_of: 0,
    item_counter: 0,
    use_vis: 0,
    use_en: 0,
    wear_vis: 0,
    wear_en: 0,
});

thread_local! {
    static IN_TICK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static IN_OURS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PREV_FIELDS: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0; 2]) };
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    item: u32,
    variant: u32,
    slot: u32,
}

struct Step {
    piece: Piece,
    add: bool,
}

struct State {
    queue: VecDeque<Vec<Step>>,
    taken: [Vec<Piece>; 6],
    model: u32,
    who: u64,
    was_in_shop: bool,
    added: Vec<Piece>,
    readds: u32,
    rebase: Option<(Vec<Piece>, u64)>,
    base_for: u64,
}

static STATE: Mutex<State> = Mutex::new(State {
    queue: VecDeque::new(),
    taken: [const { Vec::new() }; 6],
    model: 0,
    who: u64::MAX,
    was_in_shop: false,
    added: Vec::new(),
    readds: 0,
    rebase: None,
    base_for: 0,
});

const MANDY_MODEL: u64 = 0x9546_0bfd_b390_7738;
const MANDY_TOP: &[(u32, u32)] = &[(0x768f_20fb, 0x560b_fb65)];

const LUCIA_MODEL: u64 = 0x6b13_b6b4_3f95_9856;
const BASE_VARIANT: u32 = 0x44e2_1c90;
const NUDE_TOP: &[(u32, u32)] = &[(0xc4a5_0ff5, 0x560b_fb65)];
const VICKI_TOP: &[(u32, u32)] = &[(0xc4f3_abea, 0x560b_fb65), (0xb6eb_5ca8, 0x0458_b227), (0xce4d_ee0e, 0x8f42_dc14)];
const VICKI_MODEL: u64 = 0x6307_3d1e_e4a0_783a;
const NUDE_BOTTOM: &[(u32, u32)] = &[(0x5ba5_864b, 0xc8bc_4e01), (0x1058_a252, 0xa228_cc57)];
const MANDY_BOTTOM: &[(u32, u32)] = &[(0x1ee1_efb2, 0xc8bc_4e01), (0x1058_a252, 0xa228_cc57)];
const VICKI_BOTTOM: &[(u32, u32)] = &[(0x0d0f_4c0d, 0xc8bc_4e01), (0x1058_a252, 0xa228_cc57)];
const PACK_3A60010_ITEMS: &[u32] = &[0x768f_20fb, 0x1ee1_efb2];
const PACK_42A1010_ITEMS: &[u32] = &[0x0d0f_4c0d];

fn on_lucias_model(ped: usize) -> bool {
    read::<usize>(ped + 0x20).and_then(|a| read::<u64>(a + 0x60)) == Some(LUCIA_MODEL)
}

fn nude_for(i: usize) -> &'static [(u32, u32)] {
    let who = crate::swap::lucia_plays_as();
    match i {
        0 | 1 if who == VICKI_MODEL => VICKI_TOP,
        0 | 1 if who == MANDY_MODEL => MANDY_TOP,
        0 | 1 => NUDE_TOP,
        2 | 3 if who == MANDY_MODEL => MANDY_BOTTOM,
        2 | 3 if who == VICKI_MODEL => VICKI_BOTTOM,
        2 | 3 => NUDE_BOTTOM,
        _ => &[],
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
}

fn base() -> usize {
    BASE.load(Ordering::Relaxed)
}

fn write<T: Copy>(at: usize, value: T) {
    unsafe { poke(at, value) }
}

fn player_ped() -> Option<usize> {
    read::<usize>(base() + RVA_PLAYER_PED).filter(|&p| p != 0)
}

fn player_model(ped: usize) -> u32 {
    read::<usize>(ped + 0x20).and_then(|mi| read::<u32>(mi + 0x21C)).unwrap_or(0)
}

fn worn(ped: usize) -> Vec<Piece> {
    let b = base();
    let mut out = Vec::new();
    let Some(handle) = read::<u32>(ped + 0x9C) else { return out };
    if handle & 0x3E_0000 != 0x6_0000 {
        return out;
    }
    let (Some(mul), Some(table), Some(pool)) =
        (read::<u32>(b + RVA_COMP_MUL), read::<usize>(b + RVA_COMP_TABLE), read::<usize>(b + RVA_COMP_POOL))
    else {
        return out;
    };
    let idx = ((handle & 0x1_FFFF).wrapping_mul(mul)).wrapping_add(7) as usize;
    let Some(e) = read::<u16>(table + idx * 2).filter(|&e| e != 0xFFFF) else { return out };
    let (Some(stride), Some(first)) = (read::<u64>(pool + 0x78), read::<u64>(pool + 0x70)) else { return out };
    let v = (e as u64).wrapping_mul(stride).wrapping_add(first) as usize;
    let count = read::<u32>(v + 0x160).unwrap_or(0).min(400) as usize;
    for i in 0..count {
        let Some(page) = read::<usize>(v + 0x168 + (i / 3) * 8) else { break };
        let Some(item) = read::<usize>(page + (i % 3) * 0x28 + 8) else { continue };
        if let Some(w) = read::<[u32; 4]>(item) {
            out.push(Piece { item: w[0], variant: w[1], slot: w[3] });
        }
    }
    out
}

fn item_of(slot: u32) -> Option<usize> {
    ITEMS.iter().position(|(_, _, slots)| slots.contains(&slot))
}

fn type_of(object: usize) -> Option<u64> {
    read::<usize>(object).filter(|&p| p > 0x10000).and_then(|p| read::<u64>(p))
}

fn script_type(t: u64) -> bool {
    (0x1..0x80).contains(&(t >> 32)) && t & 0x7 == 0
}

fn is_root(r: usize) -> bool {
    r > 0x10000
        && type_of(r + R_QUICK_LEFT).is_some_and(|t| {
            script_type(t) && t != TILE_TYPE_LIVE.load(Ordering::Relaxed) && type_of(r + R_QUICK_RIGHT) == Some(t)
        })
        && read::<usize>(r + R_ITEMSLOTS).is_some_and(|p| p > 0x10000)
        && read::<usize>(r + R_WEAPONSLOTS).is_some_and(|p| p > 0x10000)
}

static TILE_TYPE_LIVE: AtomicU64 = AtomicU64::new(TILE_TYPE);

fn tile_slot(t: usize) -> Option<u32> {
    let ty = read::<u64>(t)?;
    let (slot, item) = (read::<u32>(t + 8)?, read::<u32>(t + 0xC)?);
    if slot != item || slot >= 8 {
        return None;
    }
    if ty != TILE_TYPE_LIVE.load(Ordering::Relaxed) {
        if !script_type(ty) || slot == 0 {
            return None;
        }
        let was = TILE_TYPE_LIVE.swap(ty, Ordering::Relaxed);
        tracing::debug!("tile type {ty:#x} (was {was:#x})");
    }
    Some(slot)
}

pub(crate) fn swallow_quick_select() -> bool {
    ON.load(Ordering::Relaxed)
        && (TAB_STATE.load(Ordering::Relaxed) == TAB_CLOTHES || ms() < CLOTHING_SWALLOW_UNTIL.load(Ordering::Relaxed))
}

fn on_clothes_tab() -> bool {
    TAB_STATE.load(Ordering::Relaxed) == TAB_CLOTHES
}

fn wheel_screen_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    if read::<usize>(b + RVA_QUICK_SELECT_STATE).filter(|&p| p != 0).and_then(|p| read::<u8>(p + 0xC)).is_some_and(|v| v != 0) {
        return true;
    }
    let Some(mgr) = read::<usize>(b + RVA_UI_SCREENS) else { return false };
    if mgr == 0 {
        return false;
    }
    unsafe {
        let f: extern "win64" fn() -> u8 = std::mem::transmute(b + RVA_IS_WHEEL_UP);
        f() != 0
    }
}

fn root_wheel_open() -> bool {
    let r = ROOT.load(Ordering::Relaxed);
    r != 0 && is_root(r) && read::<u32>(r + R_FOCUS).is_some_and(|f| f < FOCUS_NONE)
}

fn wheel_is_open() -> bool {
    WHEEL_HELD.load(Ordering::Relaxed) || root_wheel_open() || wheel_screen_active()
}

fn game_confirmed_weapons() -> bool {
    let r = ROOT.load(Ordering::Relaxed);
    r != 0 && is_root(r) && read::<u32>(r + R_TAB_INDEX) == Some(0)
}

fn desired_tab_flags(tab: u8) -> [u8; 4] {
    match tab {
        TAB_ITEMS => [0, 1, 1, 0],
        TAB_CLOTHES => [0, 1, 0, 1],
        _ => [1, 1, 0, 0],
    }
}

fn sync_tab_bar(r: usize) {
    let want = desired_tab_flags(TAB_STATE.load(Ordering::Relaxed));
    let offs = [R_TAB_WEAPONS, R_TAB_VEH_VIS, R_TAB_VEHICLE, R_TAB_ITEMS];
    let mut any = false;
    for k in 0..4 {
        if read::<u8>(r + offs[k]) != Some(want[k]) {
            any = true;
            break;
        }
    }
    if !any {
        return;
    }
    IN_OURS.with(|flag| flag.set(true));
    for k in 0..4 {
        if read::<u8>(r + offs[k]) != Some(want[k]) {
            write(r + offs[k], want[k]);
            refresh_field(r + offs[k]);
        }
    }
    IN_OURS.with(|flag| flag.set(false));
}

fn leave_clothes_tab(new_tab: u8, grace_swallow: bool) {
    let was = TAB_STATE.swap(new_tab, Ordering::Relaxed);
    WHEEL_CLOSED_AT.store(0, Ordering::Relaxed);
    USED_IN_FOCUS.store(false, Ordering::Relaxed);
    WHEEL_CANCELLED.store(false, Ordering::Relaxed);
    if grace_swallow {
        CLOTHING_SWALLOW_UNTIL.store(ms().saturating_add(250), Ordering::Relaxed);
    }
    if was == TAB_CLOTHES {
        mod_settings::pause_entries::set_label(TXT_PROMPT_FALLBACK, None);
        FOCUSED_SLOT.store(255, Ordering::Relaxed);
        tracing::debug!("left CLOTHES tab -> {new_tab} (grace={grace_swallow})");
    }
}

fn apply_tab_labels(on: bool) {
    mod_settings::pause_entries::set_label(WW_TAB_VEHICLE_LO, on.then_some(c"ITEMS"));
    mod_settings::pause_entries::set_label(WW_TAB_VEHICLE_UP, on.then_some(c"ITEMS"));
    mod_settings::pause_entries::set_label(WW_TAB_ITEMS_LO, on.then_some(c"CLOTHES"));
    mod_settings::pause_entries::set_label(WW_TAB_ITEMS_UP, on.then_some(c"CLOTHES"));
}

fn worn_mask() -> u8 {
    let Some(ped) = player_ped() else { return 0 };
    let mut mask = 0u8;
    for p in worn(ped) {
        if let Some(i) = item_of(p.slot) {
            mask |= 1 << i;
        }
    }
    mask
}

fn snapshot_native_tile(tile: usize, slot: usize) {
    let snap = NativeTileSnap {
        valid: true,
        icon: read::<u64>(tile + 0x10).unwrap_or(0),
        visible: read::<u8>(tile + 0x18).unwrap_or(1),
        enabled: read::<u8>(tile + 0x19).unwrap_or(0),
        active: read::<u8>(tile + 0x1A).unwrap_or(0),
        badge_1c: read::<u8>(tile + 0x1C).unwrap_or(0),
        equipped_1d: read::<u8>(tile + 0x1D).unwrap_or(0),
        empty: read::<u8>(tile + 0x1F).unwrap_or(1),
        ammo_type: read::<u32>(tile + 0x20).unwrap_or(0),
        cur: read::<u32>(tile + 0x70).unwrap_or(1),
        total: read::<u32>(tile + 0x74).unwrap_or(1),
        counter_vis: read::<u8>(tile + 0x78).unwrap_or(0),
        checked_88: read::<u8>(tile + 0x88).unwrap_or(0),
    };
    NATIVE_SNAP.lock().unwrap_or_else(|e| e.into_inner())[slot] = snap;
}

fn restore_native_tile(tile: usize, snap: NativeTileSnap) {
    write(tile + 0x10, snap.icon);
    write(tile + 0x18, snap.visible);
    write(tile + 0x19, snap.enabled);
    write(tile + 0x1A, snap.active);
    write(tile + 0x1C, snap.badge_1c);
    write(tile + 0x1D, snap.equipped_1d);
    write(tile + 0x1F, snap.empty);
    write(tile + 0x20, snap.ammo_type);
    write(tile + 0x70, snap.cur);
    write(tile + 0x74, snap.total);
    write(tile + 0x78, snap.counter_vis);
    write(tile + 0x88, snap.checked_88);
}

fn snapshot_native_root(r: usize) {
    let snap = NativeRootSnap {
        valid: true,
        category: read::<u32>(r + R_CATEGORY).unwrap_or(0),
        item_name: read::<u32>(r + R_ITEM_NAME).unwrap_or(0),
        item_n: read::<u32>(r + R_ITEM_N).unwrap_or(1),
        item_of: read::<u32>(r + R_ITEM_OF).unwrap_or(1),
        item_counter: read::<u8>(r + R_ITEM_COUNTER).unwrap_or(0),
        use_vis: read::<u8>(r + R_USE_VISIBLE).unwrap_or(0),
        use_en: read::<u8>(r + R_USE_ENABLED).unwrap_or(0),
        wear_vis: read::<u8>(r + R_WEAR_VISIBLE).unwrap_or(0),
        wear_en: read::<u8>(r + R_WEAR_ENABLED).unwrap_or(0),
    };
    *NATIVE_ROOT_SNAP.lock().unwrap_or_else(|e| e.into_inner()) = snap;
}

fn restore_native_root(r: usize) {
    let snap = *NATIVE_ROOT_SNAP.lock().unwrap_or_else(|e| e.into_inner());
    if !snap.valid {
        return;
    }
    write(r + R_CATEGORY, snap.category);
    write(r + R_ITEM_NAME, snap.item_name);
    write(r + R_ITEM_N, snap.item_n);
    write(r + R_ITEM_OF, snap.item_of);
    write(r + R_ITEM_COUNTER, snap.item_counter);
    write(r + R_USE_VISIBLE, snap.use_vis);
    write(r + R_USE_ENABLED, snap.use_en);
    write(r + R_WEAR_VISIBLE, snap.wear_vis);
    write(r + R_WEAR_ENABLED, snap.wear_en);
    for &o in OUR_ROOT_FIELDS {
        refresh_field(r + o);
    }
}

fn set_focused(slot: u8) {
    let was = FOCUSED_SLOT.swap(slot, Ordering::Relaxed);
    if was != slot {
        USED_IN_FOCUS.store(false, Ordering::Relaxed);
        WHEEL_CANCELLED.store(false, Ordering::Relaxed);
        if slot == 255 {
            mod_settings::pause_entries::set_label(TXT_PROMPT_FALLBACK, None);
        } else if (slot as usize) < ITEMS.len() {
            tracing::debug!("clothing slot {slot} focused ({})", ITEMS[slot as usize].0);
        }
    }
}

pub(crate) fn on_wheel_refresh(object_refresh: bool, address: usize) {
    if !ON.load(Ordering::Relaxed) || IN_OURS.with(|f| f.get()) || !thread::holds(base() + RVA_NATIVES_LOCK) {
        return;
    }
    let ctx = thread::script();
    if ctx != 0 {
        WHEEL_CTX.store(ctx, Ordering::Relaxed);
        WHEEL_TID.store(unsafe { GetCurrentThreadId() }, Ordering::Relaxed);
    }
    if object_refresh {
        if let Some(slot) = tile_slot(address) {
            on_tile(address, slot as usize);
        }
    } else {
        on_field(address);
    }
}

fn update_game_tab(r: usize) -> bool {
    let game_items = read::<u32>(r + R_TAB_INDEX).unwrap_or(0) != 0;
    if !game_items {
        if TAB_STATE.load(Ordering::Relaxed) != TAB_WEAPONS {
            leave_clothes_tab(TAB_WEAPONS, false);
        }
    } else if TAB_STATE.load(Ordering::Relaxed) == TAB_WEAPONS {
        TAB_STATE.store(TAB_ITEMS, Ordering::Relaxed);
    }
    sync_tab_bar(r);
    game_items
}

fn on_tile(tile: usize, slot: usize) {
    let r = ROOT.load(Ordering::Relaxed);
    if r == 0 || !is_root(r) {
        PENDING[slot].store(tile, Ordering::Relaxed);
        PENDING_AT.store(ms(), Ordering::Relaxed);
        if slot == 7 {
            tracing::debug!("walk: root not confirmed yet: tiles kept for this burst");
        }
        return;
    }
    PENDING[slot].store(0, Ordering::Relaxed);
    let game_items = update_game_tab(r);
    if !game_items {
        return;
    }
    SLOT_TILE[slot].store(tile, Ordering::Relaxed);
    if !on_clothes_tab() {
        if ICON.load(Ordering::Relaxed) == 0
            && read::<u8>(tile + 0x1F) == Some(0)
            && let Some(icon) = read::<u64>(tile + 0x10).filter(|&i| i != 0)
        {
            ICON.store(icon, Ordering::Relaxed);
        }
        snapshot_native_tile(tile, slot);
        return;
    }
    if slot < ITEMS.len() {
        let mask = worn_mask();
        write_clothing_tile(tile, (mask >> slot) & 1 != 0);
    } else {
        write_empty_tile(tile);
    }
}

fn fill_pending() {
    if PENDING.iter().all(|p| p.load(Ordering::Relaxed) == 0) {
        return;
    }
    let fresh = ms().saturating_sub(PENDING_AT.load(Ordering::Relaxed)) <= 250;
    let tiles: Vec<(usize, usize)> =
        (0..8).map(|k| (k, PENDING[k].swap(0, Ordering::Relaxed))).filter(|&(_, t)| t != 0).collect();
    if !fresh {
        return;
    }
    let clothes = on_clothes_tab();
    for (k, t) in tiles {
        if tile_slot(t) != Some(k as u32) {
            continue;
        }
        on_tile(t, k);
        if clothes {
            IN_OURS.with(|f| f.set(true));
            refresh_object(t);
            IN_OURS.with(|f| f.set(false));
        }
    }
}

fn write_clothing_tile(tile: usize, is_worn: bool) {
    let icon = ICON.load(Ordering::Relaxed);
    write(tile + 0x10, icon);
    write(tile + 0x18, 1u8);
    write(tile + 0x19, 1u8);
    write(tile + 0x1A, 1u8);
    write(tile + 0x1C, 0u8);
    write(tile + 0x1D, 0u8);
    write(tile + 0x1F, 0u8);
    write(tile + 0x20, 0u32);
    write(tile + 0x70, 1u32);
    write(tile + 0x74, 1u32);
    write(tile + 0x78, 0u8);
    write(tile + 0x88, is_worn as u8);
}

fn write_empty_tile(tile: usize) {
    write(tile + 0x10, 0u64);
    write(tile + 0x18, 1u8);
    write(tile + 0x19, 0u8);
    write(tile + 0x1A, 0u8);
    write(tile + 0x1C, 0u8);
    write(tile + 0x1D, 0u8);
    write(tile + 0x1F, 1u8);
    write(tile + 0x20, 0u32);
    write(tile + 0x70, 1u32);
    write(tile + 0x74, 1u32);
    write(tile + 0x78, 0u8);
    write(tile + 0x88, 0u8);
}

fn paint_clothes_focus(r: usize, f: usize) {
    IN_OURS.with(|flag| flag.set(true));
    write(r + R_CENTRAL_NAME, 0u64);
    refresh_field(r + R_CENTRAL_NAME);
    write(r + R_USE_LABEL, 0u64);
    refresh_field(r + R_USE_LABEL);
    if f < ITEMS.len() {
        set_focused(f as u8);
        let state = layer_state(f);
        let tile = SLOT_TILE[f].load(Ordering::Relaxed);
        if tile_slot(tile) == Some(f as u32) {
            write_clothing_tile(tile, state.0);
            refresh_object(tile);
        }
        for &o in OUR_ROOT_FIELDS {
            write_root_field(r, o, f, state);
            refresh_field(r + o);
        }
    } else {
        set_focused(255);
        if f < 8 {
            let tile = SLOT_TILE[f].load(Ordering::Relaxed);
            if tile_slot(tile) == Some(f as u32) {
                write_empty_tile(tile);
                refresh_object(tile);
            }
        }
        for &o in OUR_ROOT_FIELDS {
            write_empty_root_field(r, o);
            refresh_field(r + o);
        }
    }
    IN_OURS.with(|flag| flag.set(false));
}

fn on_field(addr: usize) {
    let [p1, p2] = PREV_FIELDS.with(|p| {
        let v = p.get();
        p.set([addr, v[0]]);
        v
    });
    if addr.wrapping_sub(p1) == 4 && p1.wrapping_sub(p2) == 4 {
        let r = addr.wrapping_sub(R_ITEM_COUNTER);
        if r != ROOT.load(Ordering::Relaxed) && is_root(r) {
            ROOT.store(r, Ordering::Relaxed);
            tracing::debug!("root at {r:#x}");
        }
    }
    let r = ROOT.load(Ordering::Relaxed);
    if r == 0 || addr < r || addr >= r + ROOT_SIZE || !is_root(r) {
        return;
    }
    let off = addr - r;
    if matches!(off, R_TAB_WEAPONS | R_TAB_VEH_VIS | R_TAB_VEHICLE | R_TAB_ITEMS) {
        let _ = update_game_tab(r);
        let want = desired_tab_flags(TAB_STATE.load(Ordering::Relaxed));
        write(addr, want[off - R_TAB_WEAPONS]);
        return;
    }
    let game_items = update_game_tab(r);
    fill_pending();
    if !game_items || !on_clothes_tab() {
        return;
    }
    if off == R_FOCUS {
        let f = read::<u32>(addr).unwrap_or(u32::MAX);
        if FOCUS_SEEN.swap(f, Ordering::Relaxed) != f {
            tracing::debug!("CLOTHES focus {f}");
        }
        if f == FOCUS_NONE {
            let was = FOCUSED_SLOT.load(Ordering::Relaxed) as usize;
            let already_used = USED_IN_FOCUS.swap(false, Ordering::Relaxed);
            let cancelled = WHEEL_CANCELLED.swap(false, Ordering::Relaxed);
            if was < ITEMS.len() && !already_used && !cancelled {
                SELECT.store(was as u8, Ordering::Relaxed);
                tracing::debug!("picked {} (wheel closed on slot {was})", ITEMS[was].0);
            }
            leave_clothes_tab(TAB_ITEMS, true);
            sync_tab_bar(r);
            return;
        }
        paint_clothes_focus(r, f as usize);
        return;
    }
    let f = read::<u32>(r + R_FOCUS).unwrap_or(FOCUS_NONE) as usize;
    if f == FOCUS_NONE as usize {
        return;
    }
    if off == R_CENTRAL_NAME || off == R_USE_LABEL {
        write(r + off, 0u64);
        return;
    }
    if OUR_ROOT_FIELDS.contains(&off) {
        if f < ITEMS.len() {
            set_focused(f as u8);
            let state = if matches!(off, R_USE_VISIBLE | R_USE_ENABLED) { layer_state(f) } else { (false, false) };
            write_root_field(r, off, f, state);
        } else {
            set_focused(255);
            write_empty_root_field(r, off);
        }
    }
}

fn write_root_field(r: usize, off: usize, i: usize, (worn_here, taken_here): (bool, bool)) {
    let usable = (worn_here || taken_here) as u8;
    match off {
        R_CATEGORY => write(r + off, TXT_CLOTHING),
        R_ITEM_NAME => write(r + off, ITEMS[i].1),
        R_ITEM_N => write(r + off, 1u32),
        R_ITEM_OF => write(r + off, 1u32),
        R_ITEM_COUNTER => write(r + off, 0u8),
        R_USE_VISIBLE | R_USE_ENABLED => write(r + off, usable),
        R_WEAR_VISIBLE | R_WEAR_ENABLED => write(r + off, 0u8),
        _ => return,
    }
    if off == R_USE_VISIBLE {
        mod_settings::pause_entries::set_label(TXT_PROMPT_FALLBACK, Some(if worn_here { c"Take Off" } else { c"Put On" }));
    }
}

fn write_empty_root_field(r: usize, off: usize) {
    match off {
        R_CATEGORY => write(r + off, TXT_CLOTHING),
        R_ITEM_NAME => write(r + off, 0u32),
        R_ITEM_N => write(r + off, 1u32),
        R_ITEM_OF => write(r + off, 1u32),
        R_ITEM_COUNTER => write(r + off, 0u8),
        R_USE_VISIBLE | R_USE_ENABLED | R_WEAR_VISIBLE | R_WEAR_ENABLED => write(r + off, 0u8),
        _ => return,
    }
    if off == R_USE_VISIBLE {
        mod_settings::pause_entries::set_label(TXT_PROMPT_FALLBACK, None);
    }
}

fn refresh_field(addr: usize) {
    unsafe {
        let f: extern "win64" fn(u32, usize) = std::mem::transmute(base() + RVA_UI_REFRESH_FIELD);
        f(WHEEL_ROOT, addr);
    }
}

fn refresh_object(addr: usize) {
    unsafe {
        let f: extern "win64" fn(u32, usize) = std::mem::transmute(base() + RVA_UI_REFRESH_OBJECT);
        f(WHEEL_ROOT, addr);
    }
}

fn redraw() {
    let full = NEED_FULL_REDRAW.load(Ordering::Relaxed);
    let partial = NEED_REDRAW.load(Ordering::Relaxed);
    if !full && !partial {
        return;
    }
    let ctx = WHEEL_CTX.load(Ordering::Relaxed);
    if ctx == 0 || thread::script() != ctx || !thread::holds(base() + RVA_NATIVES_LOCK) {
        return;
    }
    NEED_FULL_REDRAW.store(false, Ordering::Relaxed);
    NEED_REDRAW.store(false, Ordering::Relaxed);
    let r = ROOT.load(Ordering::Relaxed);
    if !is_root(r) || read::<u32>(r + R_TAB_INDEX).unwrap_or(0) == 0 {
        return;
    }
    let clothes = on_clothes_tab();
    sync_tab_bar(r);
    if full {
        if clothes {
            WHEEL_CLOSED_AT.store(0, Ordering::Relaxed);
            USED_IN_FOCUS.store(false, Ordering::Relaxed);
            WHEEL_CANCELLED.store(false, Ordering::Relaxed);
            snapshot_native_root(r);
            let mask = worn_mask();
            IN_OURS.with(|flag| flag.set(true));
            for slot in 0..8 {
                let tile = SLOT_TILE[slot].load(Ordering::Relaxed);
                if tile_slot(tile) == Some(slot as u32) {
                    if slot < ITEMS.len() {
                        write_clothing_tile(tile, (mask >> slot) & 1 != 0);
                    } else {
                        write_empty_tile(tile);
                    }
                    refresh_object(tile);
                }
            }
            let f = read::<u32>(r + R_FOCUS).unwrap_or(FOCUS_NONE) as usize;
            IN_OURS.with(|flag| flag.set(false));
            paint_clothes_focus(r, f);
            tracing::debug!("entered CLOTHES tab via RB (focus={f}, mask={mask:06b})");
        } else {
            mod_settings::pause_entries::set_label(TXT_PROMPT_FALLBACK, None);
            FOCUSED_SLOT.store(255, Ordering::Relaxed);
            let snaps = *NATIVE_SNAP.lock().unwrap_or_else(|e| e.into_inner());
            IN_OURS.with(|flag| flag.set(true));
            for slot in 0..8 {
                let tile = SLOT_TILE[slot].load(Ordering::Relaxed);
                if snaps[slot].valid && tile_slot(tile) == Some(slot as u32) {
                    restore_native_tile(tile, snaps[slot]);
                    refresh_object(tile);
                }
            }
            restore_native_root(r);
            IN_OURS.with(|flag| flag.set(false));
            tracing::debug!("restored stock ITEMS tab");
        }
        return;
    }
    if !clothes || !wheel_is_open() {
        return;
    }
    let f = read::<u32>(r + R_FOCUS).unwrap_or(FOCUS_NONE) as usize;
    if f < 8 {
        paint_clothes_focus(r, f);
    }
}

fn layer_state(i: usize) -> (bool, bool) {
    let Some(ped) = player_ped() else { return (false, false) };
    let w = worn(ped).iter().any(|p| item_of(p.slot) == Some(i));
    let t = !STATE.lock().unwrap_or_else(|e| e.into_inner()).taken[i].is_empty();
    (w, t)
}

pub(crate) fn tick() {
    if !ON.load(Ordering::Relaxed) || IN_TICK.with(|f| f.get()) {
        return;
    }
    let now = ms();
    let want_redraw = NEED_REDRAW.load(Ordering::Relaxed) || NEED_FULL_REDRAW.load(Ordering::Relaxed);
    let redraw_due = want_redraw && {
        let ctx = WHEEL_CTX.load(Ordering::Relaxed);
        ctx != 0 && (WHEEL_TID.load(Ordering::Relaxed) == unsafe { GetCurrentThreadId() } || thread::script() == ctx)
    };
    let work_due = now.saturating_sub(LAST_TICK.load(Ordering::Relaxed)) >= 30;
    if !redraw_due && !work_due {
        return;
    }
    if work_due {
        LAST_TICK.store(now, Ordering::Relaxed);
    }
    IN_TICK.with(|f| f.set(true));
    let b = base();
    unsafe {
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_UNLOCK);
        lock(b + RVA_NATIVES_LOCK);
        if redraw_due {
            redraw();
        }
        if work_due {
            work(now);
        }
        unlock(b + RVA_NATIVES_LOCK);
    }
    IN_TICK.with(|f| f.set(false));
}

fn work(now: u64) {
    let Some(player) = player_ped() else { return };

    if on_clothes_tab() {
        if wheel_is_open() {
            WHEEL_CLOSED_AT.store(0, Ordering::Relaxed);
        } else {
            let closed_at = WHEEL_CLOSED_AT.load(Ordering::Relaxed);
            if closed_at == 0 {
                WHEEL_CLOSED_AT.store(now, Ordering::Relaxed);
            } else if now.saturating_sub(closed_at) > 250 {
                leave_clothes_tab(TAB_ITEMS, false);
            }
        }
    }

    let picked = SELECT.swap(255, Ordering::Relaxed);
    if (picked as usize) < ITEMS.len() {
        use_item(player, picked as usize);
        NEED_REDRAW.store(true, Ordering::Relaxed);
    }

    if INPUT.swap(0, Ordering::Relaxed) == 1 && on_clothes_tab() {
        let r = ROOT.load(Ordering::Relaxed);
        let live_f = if is_root(r) { read::<u32>(r + R_FOCUS).unwrap_or(FOCUS_NONE) as usize } else { usize::MAX };
        let slot = if live_f < ITEMS.len() { live_f } else { FOCUSED_SLOT.load(Ordering::Relaxed) as usize };
        if slot < ITEMS.len() {
            set_focused(slot as u8);
            USED_IN_FOCUS.store(true, Ordering::Relaxed);
            use_item(player, slot);
            NEED_REDRAW.store(true, Ordering::Relaxed);
        }
    }

    let in_shop = crate::wardrobe::in_shop_or_wardrobe(now);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let model = player_model(player);
    let who = if on_lucias_model(player) { crate::swap::lucia_plays_as() } else { 0 };
    if st.model != model || st.who != who {
        st.taken = Default::default();
        st.queue.clear();
        st.added.clear();
        st.readds = 0;
        st.rebase = None;
        st.base_for = 0;
        st.model = model;
        st.who = who;
        if who == MANDY_MODEL {
            crate::swap::load_mandy_nipple_files();
            crate::swap::load_own_look_files(0);
        } else if who == VICKI_MODEL {
            crate::swap::load_wardrobe_pack(2);
            crate::swap::load_vicki_genital_files();
            crate::swap::load_own_look_files(0);
        }
    }
    if let Some((keep, since)) = st.rebase.clone() {
        let w = worn(player);
        if w.iter().any(|p| p.item == 0xc4f3_abea) || now.saturating_sub(since) > 8000 {
            let off: Vec<Piece> =
                w.iter().copied().filter(|p| item_of(p.slot).is_some() && !keep.iter().any(|k| k.item == p.item)).collect();
            let on: Vec<Piece> = keep.iter().copied().filter(|k| !w.iter().any(|p| p.item == k.item)).collect();
            tracing::debug!("Vicki: nude base on; {} of its clothing pieces off, {} of hers back on", off.len(), on.len());
            let mut batch = Vec::with_capacity(off.len() + on.len() + 4);
            for p in off {
                batch.push(Step { piece: p, add: false });
            }
            for p in on {
                batch.push(Step { piece: p, add: true });
            }
            if !st.taken[2].is_empty() || !st.taken[3].is_empty() {
                crate::swap::load_vicki_genital_files();
                crate::swap::load_own_look_files(0);
                st.readds = 0;
                for &(item, slot) in VICKI_BOTTOM {
                    if !w.iter().any(|p| p.item == item) {
                        for p in &w {
                            if p.slot == slot && p.item != item {
                                batch.push(Step { piece: *p, add: false });
                            }
                        }
                        let piece = Piece { item, variant: BASE_VARIANT, slot };
                        if !st.added.iter().any(|p| p.item == item) {
                            st.added.push(piece);
                        }
                        if crate::wardrobe::item_def_exists(item) {
                            batch.push(Step { piece, add: true });
                            tracing::debug!("Vicki rebase: adding nude piece {item:08x} in slot {slot:08x}");
                        } else {
                            tracing::debug!("Vicki rebase: deferring nude piece {item:08x} in slot {slot:08x} until streamed");
                        }
                    }
                }
            }
            if !batch.is_empty() {
                st.queue.push_back(batch);
            }
            st.rebase = None;
            st.base_for = VICKI_MODEL;
        }
    }
    if now.saturating_sub(LAST_STEP.load(Ordering::Relaxed)) >= 200
        && let Some(batch) = st.queue.pop_front()
    {
        LAST_STEP.store(now, Ordering::Relaxed);
        drop(st);
        apply_batch(player, &batch);
        if on_clothes_tab() && (FOCUSED_SLOT.load(Ordering::Relaxed) as usize) < ITEMS.len() {
            NEED_REDRAW.store(true, Ordering::Relaxed);
        }
        return;
    }
    if in_shop {
        st.was_in_shop = true;
        return;
    }
    if st.was_in_shop {
        st.was_in_shop = false;
        let now_worn = worn(player);
        let mut cleared = 0usize;
        for (idx, group) in st.taken.iter_mut().enumerate() {
            if !group.is_empty() && now_worn.iter().any(|w| item_of(w.slot) == Some(idx)) {
                group.clear();
                cleared += 1;
            }
        }
        if cleared > 0 {
            tracing::debug!("synced after wardrobe/shop: cleared {} now-worn category(s)", cleared);
        }
    }
    if st.queue.is_empty() && now.saturating_sub(LAST_KEEP.load(Ordering::Relaxed)) >= 1000 {
        LAST_KEEP.store(now, Ordering::Relaxed);
        let now_worn = worn(player);
        let again: Vec<Step> = st
            .taken
            .iter()
            .flatten()
            .filter(|p| now_worn.iter().any(|w| w.item == p.item))
            .map(|p| Step { piece: *p, add: false })
            .collect();
        if !again.is_empty() {
            tracing::debug!("the game put {} piece(s) back on: taking them off again", again.len());
            st.queue.push_back(again);
        }
        if st.taken.iter().any(|t| !t.is_empty()) && st.readds < 5 {
            let mut lost = Vec::new();
            for p in &st.added {
                if !now_worn.iter().any(|w| w.item == p.item) && crate::wardrobe::item_def_exists(p.item) {
                    for w in &now_worn {
                        if w.slot == p.slot && w.item != p.item {
                            lost.push(Step { piece: *w, add: false });
                        }
                    }
                    lost.push(Step { piece: *p, add: true });
                }
            }
            if !lost.is_empty() {
                st.readds += 1;
                tracing::debug!("{} added nude step(s) needed: putting them on again ({} of 5)", lost.len(), st.readds);
                if st.readds == 5 {
                    tracing::debug!("the game keeps dropping the added nude pieces: given up");
                }
                st.queue.push_back(lost);
            }
        }
    }
}

fn use_item(player: usize, i: usize) {
    let list = worn(player);
    let pieces: Vec<Piece> = list.iter().copied().filter(|p| item_of(p.slot) == Some(i)).collect();
    if !pieces.is_empty() {
        crate::wardrobe::clear_pins_for_slots(ITEMS[i].2);
    }
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !pieces.is_empty() {
        let who = crate::swap::lucia_plays_as();
        if who == VICKI_MODEL && st.base_for != who && st.rebase.is_none() && on_lucias_model(player) {
            let keep: Vec<Piece> = list.iter().copied().filter(|p| item_of(p.slot).is_some() && !pieces.contains(p)).collect();
            tracing::debug!(
                "Vicki: {} off; putting her on her nude base 0x738ab724, {} clothing piece(s) go back over it",
                ITEMS[i].0,
                keep.len()
            );
            st.taken[i].extend(pieces);
            st.rebase = Some((keep, ms()));
            drop(st);
            crate::swap::wear_vicki_nude_base();
            return;
        }
        if who == MANDY_MODEL && on_lucias_model(player) {
            crate::swap::load_mandy_nipple_files();
        }
        tracing::debug!(
            "{}: taking off {}",
            ITEMS[i].0,
            pieces.iter().map(|p| format!("{:08x}/{:08x} slot {:08x}", p.item, p.variant, p.slot)).collect::<Vec<_>>().join(", ")
        );
        let mut batch: Vec<Step> = pieces.iter().copied().map(|piece| Step { piece, add: false }).collect();
        st.taken[i].extend(pieces);
        if on_lucias_model(player) {
            let need_mandy =
                nude_for(i).iter().any(|&(item, _)| !list.iter().any(|p| p.item == item) && PACK_3A60010_ITEMS.contains(&item));
            if need_mandy {
                crate::swap::load_mandy_nipple_files();
                st.readds = 0;
            }
            let need_vicki_gen =
                nude_for(i).iter().any(|&(item, _)| !list.iter().any(|p| p.item == item) && PACK_42A1010_ITEMS.contains(&item));
            if need_vicki_gen {
                crate::swap::load_vicki_genital_files();
                st.readds = 0;
            }
            let need_vicki = nude_for(i)
                .iter()
                .any(|&(item, _)| !list.iter().any(|p| p.item == item) && VICKI_TOP.iter().any(|v| v.0 == item));
            if need_vicki {
                crate::swap::load_wardrobe_pack(2);
                st.readds = 0;
            }
            let needed = nude_for(i).iter().any(|&(item, _)| {
                !list.iter().any(|p| p.item == item)
                    && !VICKI_TOP.iter().any(|v| v.0 == item)
                    && !PACK_3A60010_ITEMS.contains(&item)
                    && !PACK_42A1010_ITEMS.contains(&item)
            });
            if needed {
                crate::swap::load_own_look_files(0);
                st.readds = 0;
            }
            for &(item, slot) in nude_for(i) {
                if !list.iter().any(|p| p.item == item) {
                    for p in &list {
                        if p.slot == slot && p.item != item {
                            batch.push(Step { piece: *p, add: false });
                        }
                    }
                    let piece = Piece { item, variant: BASE_VARIANT, slot };
                    if !st.added.iter().any(|p| p.item == item) {
                        st.added.push(piece);
                    }
                    if crate::wardrobe::item_def_exists(item) {
                        batch.push(Step { piece, add: true });
                        tracing::warn!("missing nude piece {item:08x} in slot {slot:08x}: adding");
                    } else {
                        tracing::warn!("missing nude piece {item:08x} in slot {slot:08x}: deferring until streamed");
                    }
                }
            }
        }
        if !batch.is_empty() {
            st.queue.push_back(batch);
        }
    } else if !st.taken[i].is_empty() {
        let back = std::mem::take(&mut st.taken[i]);
        tracing::debug!("{}: putting {} piece(s) back on", ITEMS[i].0, back.len());
        if on_lucias_model(player) && back.iter().any(|p| !crate::wardrobe::item_def_exists(p.item)) {
            crate::swap::load_own_look_files(0);
            crate::swap::load_wardrobe_pack(1);
            crate::swap::load_wardrobe_pack(2);
            crate::swap::load_wardrobe_pack(3);
            tracing::warn!("{}: one or more put-back defs missing; requested packs", ITEMS[i].0);
        }
        let batch: Vec<Step> = back.into_iter().map(|piece| Step { piece, add: true }).collect();
        st.queue.push_back(batch);
    } else {
        tracing::debug!(
            "{}: nothing worn, nothing to put back; worn now (item/variant slot): {}",
            ITEMS[i].0,
            list.iter().map(|p| format!("{:08x}/{:08x} {:08x}", p.item, p.variant, p.slot)).collect::<Vec<_>>().join(", ")
        );
    }
}

fn whitelist_nude_token(item: u32, variant: u32) {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let item_def: extern "win64" fn(u32, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        let get_token: extern "win64" fn(u32, u32, u32) -> usize = std::mem::transmute(b + RVA_GET_NUDE_TOKEN);
        let whitelist_add: extern "win64" fn(u64) = std::mem::transmute(b + RVA_WHITELIST_ADD);
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + RVA_UNLOCK);

        let def = item_def(0, item);
        if def < 0x1_0000 {
            return;
        }
        let id = read::<u32>(def).unwrap_or(item);
        let tag = get_token(id, variant, 0);
        if tag < 0x1_0000 {
            return;
        }
        let token = read::<u64>(tag + 8).unwrap_or(0);
        if token == 0 {
            return;
        }
        lock(b + RVA_CLOTH_LOCK);
        whitelist_add(token);
        unlock(b + RVA_CLOTH_LOCK);
        tracing::debug!("whitelisted nude token {token:016x} for item {item:08x}/{variant:08x}");
    }
}

fn apply_batch(ped: usize, batch: &[Step]) {
    if batch.is_empty() {
        return;
    }
    for s in batch {
        if s.add && (PACK_3A60010_ITEMS.contains(&s.piece.item) || PACK_42A1010_ITEMS.contains(&s.piece.item)) {
            whitelist_nude_token(s.piece.item, s.piece.variant);
        }
    }
    let raw: Vec<(u32, u32, bool)> = batch.iter().map(|s| (s.piece.item, s.piece.variant, s.add)).collect();
    let res = crate::wardrobe::apply_pieces_atomic(ped, &raw);
    let desc: Vec<String> = batch
        .iter()
        .map(|s| {
            format!("{} {:08x}/{:08x} ({:08x})", if s.add { "on" } else { "off" }, s.piece.item, s.piece.variant, s.piece.slot)
        })
        .collect();
    tracing::debug!("atomic [{}] -> {res:?}", desc.join(", "));
}

unsafe extern "win64" fn hook_pad_set_button(pad: usize, btn: u32, mut pressed: u32) {
    if ON.load(Ordering::Relaxed) {
        let down = pressed != 0;
        if btn == PAD_BTN_LB {
            if down {
                WHEEL_PAD.store(pad, Ordering::Relaxed);
                WHEEL_HELD.store(true, Ordering::Relaxed);
            } else if WHEEL_PAD.load(Ordering::Relaxed) == pad {
                WHEEL_HELD.store(false, Ordering::Relaxed);
            }
        } else {
            let mut active_pad = WHEEL_PAD.load(Ordering::Relaxed);
            if active_pad != pad
                && down
                && matches!(btn, PAD_BTN_RB | PAD_BTN_A | PAD_BTN_DPAD_DOWN | PAD_BTN_B)
                && wheel_is_open()
            {
                WHEEL_PAD.store(pad, Ordering::Relaxed);
                active_pad = pad;
            }
            if active_pad == pad {
                if btn == PAD_BTN_RB {
                    let was = WAS_RB.swap(down, Ordering::Relaxed);
                    if down && !was {
                        let tab = TAB_STATE.load(Ordering::Relaxed);
                        let open = wheel_is_open();
                        if tab == TAB_ITEMS && open && !game_confirmed_weapons() {
                            TAB_STATE.store(TAB_CLOTHES, Ordering::Relaxed);
                            SWALLOW_RB.store(true, Ordering::Relaxed);
                            NEED_FULL_REDRAW.store(true, Ordering::Relaxed);
                        } else if tab == TAB_CLOTHES && open {
                            leave_clothes_tab(TAB_ITEMS, false);
                        }
                    }
                    if SWALLOW_RB.load(Ordering::Relaxed) {
                        if !down {
                            SWALLOW_RB.store(false, Ordering::Relaxed);
                        }
                        pressed = 0;
                    }
                } else if btn == PAD_BTN_A {
                    let was = WAS_A.swap(down, Ordering::Relaxed);
                    if down && !was && on_clothes_tab() && wheel_is_open() {
                        INPUT.store(1, Ordering::Relaxed);
                        SWALLOW_A.store(true, Ordering::Relaxed);
                    }
                    if SWALLOW_A.load(Ordering::Relaxed) {
                        if !down {
                            SWALLOW_A.store(false, Ordering::Relaxed);
                        }
                        pressed = 0;
                    }
                } else if btn == PAD_BTN_DPAD_DOWN {
                    let was = WAS_DOWN.swap(down, Ordering::Relaxed);
                    if down && !was && on_clothes_tab() && wheel_is_open() {
                        INPUT.store(1, Ordering::Relaxed);
                        SWALLOW_DOWN.store(true, Ordering::Relaxed);
                    }
                    if SWALLOW_DOWN.load(Ordering::Relaxed) {
                        if !down {
                            SWALLOW_DOWN.store(false, Ordering::Relaxed);
                        }
                        pressed = 0;
                    }
                } else if btn == PAD_BTN_B {
                    let was = WAS_B.swap(down, Ordering::Relaxed);
                    if down && !was && on_clothes_tab() && wheel_is_open() {
                        WHEEL_CANCELLED.store(true, Ordering::Relaxed);
                    }
                }
            }
        }
    }
    let orig: unsafe extern "win64" fn(usize, u32, u32) =
        unsafe { std::mem::transmute(ORIG_PAD_SET_BUTTON.load(Ordering::Acquire)) };
    unsafe { orig(pad, btn, pressed) };
}

fn get_on() -> bool {
    ON.load(Ordering::Relaxed)
}

fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
    apply_tab_labels(on);
    if !on {
        leave_clothes_tab(TAB_WEAPONS, false);
        SWALLOW_RB.store(false, Ordering::Relaxed);
        SWALLOW_A.store(false, Ordering::Relaxed);
        SWALLOW_DOWN.store(false, Ordering::Relaxed);
    }
}

pub(crate) fn clear_taken_for_slots(slots: &[u32]) {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    for group in &mut st.taken {
        group.retain(|p| !slots.contains(&p.slot));
    }
    for batch in &mut st.queue {
        batch.retain(|step| step.add || !slots.contains(&step.piece.slot));
    }
    st.queue.retain(|batch| !batch.is_empty());
}

pub fn install(base: usize) {
    BASE.store(base, Ordering::Release);
    if let Some((rva, _)) = ENTRIES.iter().find(|(rva, entry)| !detour::is_function(base + rva, entry)) {
        tracing::warn!("undress is off: no known function at {rva:#x}");
        return;
    }
    let hook = hook_pad_set_button as *const () as usize;
    if !unsafe { detour::install("pad buttons", base + RVA_PAD_SET_BUTTON, PAD_SET_BUTTON_ENTRY, hook, &ORIG_PAD_SET_BUTTON) } {
        return;
    }
    mod_settings::pause_entries::set_label(TXT_BRA, Some(c"Bra / Pasties"));
    mod_settings::pause_entries::set_label(TXT_UNDERWEAR, Some(c"Underwear"));
    mod_settings::pause_entries::set_label(TXT_ACCESSORIES, Some(c"Accessories"));
    mod_settings::switches::register(mod_settings::switches::Switch {
        group: "Undress",
        key: "undress.on",
        label: "Undress",
        help: "Adds a dedicated CLOTHES tab at the top of the loadout wheel (WEAPONS | ITEMS | CLOTHES, cycled with RB / Q) with fixed slots for Top, Bra / Pasties, Bottoms, Underwear, Shoes, and Accessories.",
        get: get_on,
        set: set_on,
    });
    apply_tab_labels(get_on());
    crate::menu_events::install(base);
}
