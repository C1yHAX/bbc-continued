use std::collections::{HashMap, HashSet};
use std::mem::{offset_of, size_of};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::detour;

use crate::rva::{
    CAT_WARDROBE_JASON, CAT_WARDROBE_LUCIA, ENTRY_CAT_SUBCATS, ENTRY_UI_PUSH_EVENT, RVA_CAT_SUBCATS, RVA_CATALOG_TREE,
    RVA_UI_PUSH_EVENT, SHOP_MENU_APP_HASH, base, is_pointer, ms, read,
};

pub const SHOP_BARBERSHOP_MALE: u32 = 0x50D3_744E;
pub const SHOP_SALON_FEMALE: u32 = 0x1546_FB62;
pub const SHOP_MANICURE_FEMALE: u32 = 0x817A_7937;
pub const SHOP_MIRROR_MALE: u32 = 0xE993_EC0D;
pub const SHOP_MIRROR_FEMALE: u32 = 0xF524_4559;

const UNLOCKABLE_SALON_TYPES: &[u32] = &[SHOP_BARBERSHOP_MALE, SHOP_SALON_FEMALE, SHOP_MANICURE_FEMALE];

const KNOWN_SALON_ROOTS: &[u32] =
    &[SHOP_BARBERSHOP_MALE, SHOP_SALON_FEMALE, SHOP_MANICURE_FEMALE, SHOP_MIRROR_MALE, SHOP_MIRROR_FEMALE];

pub const NODE_HAIRSTYLE: u32 = 0x30EB_82C6;
pub const NODE_HAIR_COLOR: u32 = 0x692E_CC91;
pub const NODE_CREATIVE_STYLES: u32 = 0xCDD0_2A5D;
pub const NODE_MAKEUP: u32 = 0x114C_7BD5;
pub const NODE_MANICURE: u32 = 0x02BC_56B7;
pub const NODE_FACIAL_HAIR: u32 = 0x509D_E9C8;
pub const NODE_FACIAL_HAIR_COLOR: u32 = 0x3F76_EDD7;
pub const NODE_SHAVES: u32 = 0x6683_B22B;

const GROOMING_NODE_HASHES: &[u32] = &[
    NODE_HAIRSTYLE,
    NODE_HAIR_COLOR,
    NODE_CREATIVE_STYLES,
    NODE_MAKEUP,
    NODE_MANICURE,
    NODE_FACIAL_HAIR,
    NODE_FACIAL_HAIR_COLOR,
    NODE_SHAVES,
];

const EV_ITEM_SELECTED: u32 = 0xB841_988C;
const EV_HOTKEY_ACTION: u32 = 0x3710_4AFD;
const EV_SCREEN_HOTKEY: u32 = 0x7344_6E9B;
const HK_EXIT_LO: u32 = 0x728E_4B44;
const HK_EXIT_KEPT: u32 = 0x7D8F_BFBA;

const MAX_STOCK_PAIRS: usize = 16_384;

#[repr(C)]
struct CatalogRoot {
    hash: u32,
    _pad0: u32,
    kids: *mut *mut CatalogNode,
    num_kids: u16,
    cap_kids: u16,
    _pad1: u32,
    items: *mut [u8; 0x18],
    num_items: u16,
    cap_items: u16,
    _pad2: u32,
}

const _: () = assert!(size_of::<CatalogRoot>() == 0x28);

#[repr(C)]
struct CatalogNode {
    hash: u32,
    meta: [u8; 13],
    _pad0: [u8; 7],
    kids: *mut *mut CatalogNode,
    num_kids: u16,
    cap_kids: u16,
    _pad1: u32,
    items: *mut [u8; 0x18],
    num_items: u16,
    cap_items: u16,
    _pad2: u32,
}

const _: () = assert!(size_of::<CatalogNode>() == 0x38);

#[repr(C)]
struct ShopGlobalStock {
    shop_type_hash: u32,
    _pad0: u32,
    items: *mut [u32; 2],
    num_items: u16,
    cap_items: u16,
    _pad1: u32,
}

const _: () = assert!(size_of::<ShopGlobalStock>() == 0x18);
const _: () = assert!(offset_of!(ShopGlobalStock, shop_type_hash) == 0x00);
const _: () = assert!(offset_of!(ShopGlobalStock, items) == 0x08);
const _: () = assert!(offset_of!(ShopGlobalStock, num_items) == 0x10);
const _: () = assert!(offset_of!(ShopGlobalStock, cap_items) == 0x12);

#[repr(C)]
struct ShopStoreOverride {
    store_hash: u32,
    shop_type_hash: u32,
    added_items: *mut [u32; 2],
    num_added: u16,
    cap_added: u16,
    _pad1: u32,
    excluded_items: *mut [u32; 2],
    num_excluded: u16,
    cap_excluded: u16,
    _pad2: u32,
}

const _: () = assert!(size_of::<ShopStoreOverride>() == 0x28);
const _: () = assert!(offset_of!(ShopStoreOverride, store_hash) == 0x00);
const _: () = assert!(offset_of!(ShopStoreOverride, shop_type_hash) == 0x04);
const _: () = assert!(offset_of!(ShopStoreOverride, added_items) == 0x08);
const _: () = assert!(offset_of!(ShopStoreOverride, num_added) == 0x10);
const _: () = assert!(offset_of!(ShopStoreOverride, excluded_items) == 0x18);
const _: () = assert!(offset_of!(ShopStoreOverride, num_excluded) == 0x20);

#[derive(Clone, Copy)]
struct OrigGlobalStock {
    items: *mut [u32; 2],
    num_items: u16,
    cap_items: u16,
}

unsafe impl Send for OrigGlobalStock {}
unsafe impl Sync for OrigGlobalStock {}

struct SalonCatalogState {
    dumped_sig: u64,
    synced_sig: u64,
    applied: bool,
    salon_root_hashes: HashSet<u32>,
    orig_global_stocks: HashMap<usize, OrigGlobalStock>,
    orig_store_excluded: HashMap<usize, u16>,
    merged_buffers: HashMap<u32, (Box<[[u32; 2]]>, bool)>,
    retired_buffers: Vec<Box<[[u32; 2]]>>,
}

impl SalonCatalogState {
    fn new() -> Self {
        let mut salon_root_hashes = HashSet::new();
        for &h in KNOWN_SALON_ROOTS {
            salon_root_hashes.insert(h);
        }
        Self {
            dumped_sig: 0,
            synced_sig: 0,
            applied: false,
            salon_root_hashes,
            orig_global_stocks: HashMap::new(),
            orig_store_excluded: HashMap::new(),
            merged_buffers: HashMap::new(),
            retired_buffers: Vec::new(),
        }
    }
}

static STATE_BOX: Mutex<Option<SalonCatalogState>> = Mutex::new(None);

fn with_state<R>(f: impl FnOnce(&mut SalonCatalogState) -> R) -> R {
    let mut g = STATE_BOX.lock().unwrap_or_else(|e| e.into_inner());
    let st = g.get_or_insert_with(SalonCatalogState::new);
    f(st)
}

static ALL_SALONS_ON: AtomicBool = AtomicBool::new(true);
static SYNC_DIRTY: AtomicBool = AtomicBool::new(true);
static ORIG_CAT_SUBCATS: AtomicUsize = AtomicUsize::new(0);
static ORIG_UI_PUSH_EVENT: AtomicUsize = AtomicUsize::new(0);
static IN_SHOP_MENU: AtomicBool = AtomicBool::new(false);
static LAST_SALON_CAT_MS: AtomicU64 = AtomicU64::new(0);
static LAST_SALON_CAT_HASH: AtomicU32 = AtomicU32::new(0);
static LAST_SHOP_EXIT_MS: AtomicU64 = AtomicU64::new(0);
static SALON_VISIT: AtomicBool = AtomicBool::new(false);
static LAST_ANY_SHOP_CAT_HASH: AtomicU32 = AtomicU32::new(0);

pub fn is_shop_menu_open() -> bool {
    IN_SHOP_MENU.load(Ordering::Acquire)
}

pub fn clear_shop_menu_open(reason: &str) {
    if IN_SHOP_MENU.swap(false, Ordering::AcqRel) {
        LAST_SHOP_EXIT_MS.store(ms(), Ordering::Release);
        tracing::info!("shop: SHOP_MENU closed ({reason})");
    }
}

fn shop_kind(active: bool, was_salon: bool, catalog: u32, salon: u32, age_ms: u64) -> (bool, bool) {
    let in_salon = active && (was_salon || (salon != 0 && catalog == salon && age_ms <= 2000));
    let wardrobe = active && !in_salon && matches!(catalog, CAT_WARDROBE_LUCIA | CAT_WARDROBE_JASON);
    (in_salon, wardrobe)
}

pub fn track_shop(active: bool, now: u64) -> (bool, bool) {
    let was_salon = SALON_VISIT.load(Ordering::Acquire);
    let kind = shop_kind(
        active,
        was_salon,
        LAST_ANY_SHOP_CAT_HASH.load(Ordering::Acquire),
        LAST_SALON_CAT_HASH.load(Ordering::Acquire),
        now.saturating_sub(last_salon_activity_ms()),
    );
    if kind.0 != was_salon {
        SALON_VISIT.store(kind.0, Ordering::Release);
        tracing::info!("{}", if kind.0 { "salon: native previews active" } else { "salon: waiting for player look" });
    }
    kind
}

pub fn set_all_salons_enabled(on: bool) {
    ALL_SALONS_ON.store(on, Ordering::Release);
    SYNC_DIRTY.store(true, Ordering::Release);
}

pub fn is_all_salons_enabled() -> bool {
    ALL_SALONS_ON.load(Ordering::Acquire)
}

pub fn take_sync_dirty() -> bool {
    SYNC_DIRTY.swap(false, Ordering::AcqRel)
}

pub fn last_salon_activity_ms() -> u64 {
    LAST_SALON_CAT_MS.load(Ordering::Acquire)
}

pub fn last_shop_exit_ms() -> u64 {
    LAST_SHOP_EXIT_MS.load(Ordering::Acquire)
}

pub fn install_hooks(game_base: usize) {
    let subcats = hook_cat_subcats as *const () as usize;
    let push_event = hook_ui_push_event as *const () as usize;
    unsafe {
        detour::install("catalog", game_base + RVA_CAT_SUBCATS, ENTRY_CAT_SUBCATS, subcats, &ORIG_CAT_SUBCATS);
        detour::install("menu events", game_base + RVA_UI_PUSH_EVENT, ENTRY_UI_PUSH_EVENT, push_event, &ORIG_UI_PUSH_EVENT);
    }
}

fn shop_type_label(h: u32) -> &'static str {
    match h {
        SHOP_BARBERSHOP_MALE => "Barbershop(Male)",
        SHOP_SALON_FEMALE => "Salon(Female)",
        SHOP_MANICURE_FEMALE => "NailSalon(Female)",
        SHOP_MIRROR_MALE => "Mirror(Male)",
        SHOP_MIRROR_FEMALE => "Mirror(Female)",
        _ => "Salon",
    }
}

fn subtree_has_grooming_node(node_ptr: usize, depth: usize) -> bool {
    if !is_pointer(node_ptr) || depth > 5 {
        return false;
    }
    let Some(h) = read::<u32>(node_ptr) else {
        return false;
    };
    if (h & 0xFFFF_F000) == 0xBEBE_6000 || h == 0xBEBE_3000 {
        return false;
    }
    if GROOMING_NODE_HASHES.contains(&h) {
        return true;
    }
    let kids_ptr = read::<usize>(node_ptr + 0x18).unwrap_or(0);
    let num_kids = read::<u16>(node_ptr + 0x20).unwrap_or(0) as usize;
    if is_pointer(kids_ptr) {
        for i in 0..num_kids.min(64) {
            if let Some(child) = read::<usize>(kids_ptr + i * 8) {
                if subtree_has_grooming_node(child, depth + 1) {
                    return true;
                }
            }
        }
    }
    false
}

fn merge_stock_pairs(base_pairs: &[[u32; 2]], store_added_lists: &[&[[u32; 2]]]) -> (Vec<[u32; 2]>, bool) {
    let mut out = Vec::with_capacity(base_pairs.len());
    let mut seen: HashSet<[u32; 2]> = HashSet::with_capacity(base_pairs.len());
    for &pair in base_pairs {
        if pair[0] == 0 {
            continue;
        }
        if seen.insert(pair) {
            out.push(pair);
        }
    }
    let mut added_any = false;
    for list in store_added_lists {
        for &pair in *list {
            if pair[0] == 0 {
                continue;
            }
            if seen.insert(pair) {
                out.push(pair);
                added_any = true;
            }
        }
    }
    (out, added_any)
}

fn read_pairs_safe(ptr: usize, count: usize) -> Vec<[u32; 2]> {
    if !is_pointer(ptr) || count == 0 {
        return Vec::new();
    }
    let n = count.min(MAX_STOCK_PAIRS);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        if let Some(pair) = read::<[u32; 2]>(ptr + i * size_of::<[u32; 2]>()) {
            out.push(pair);
        }
    }
    out
}

fn restore_all_stock(st: &mut SalonCatalogState) -> (usize, usize) {
    let mut restored_global = 0usize;
    for (&entry_ptr, orig) in &st.orig_global_stocks {
        if !is_pointer(entry_ptr) {
            continue;
        }
        unsafe {
            let entry = &mut *(entry_ptr as *mut ShopGlobalStock);
            entry.items = orig.items;
            entry.num_items = orig.num_items;
            entry.cap_items = orig.cap_items;
        }
        restored_global += 1;
    }

    let mut restored_exclusions = 0usize;
    for (&store_ptr, &orig_num_excluded) in &st.orig_store_excluded {
        if !is_pointer(store_ptr) {
            continue;
        }
        unsafe {
            let store = &mut *(store_ptr as *mut ShopStoreOverride);
            store.num_excluded = orig_num_excluded;
        }
        restored_exclusions += 1;
    }

    st.applied = false;
    (restored_global, restored_exclusions)
}

fn sync_tables_in_state(
    st: &mut SalonCatalogState,
    sig: u64,
    global_ptr: usize,
    global_cnt: usize,
    store_ptr: usize,
    store_cnt: usize,
    want_unlock: bool,
) -> Option<String> {
    if st.synced_sig != 0 && st.synced_sig != sig {
        st.orig_global_stocks.clear();
        st.orig_store_excluded.clear();
        for (_, (buf, _)) in st.merged_buffers.drain() {
            st.retired_buffers.push(buf);
        }
        st.applied = false;
        st.dumped_sig = 0;
    }

    if st.synced_sig == sig && st.applied == want_unlock {
        return None;
    }

    if !want_unlock {
        let msg = if st.applied {
            let (rg, re) = restore_all_stock(st);
            Some(format!(
                "catalog: All Styles at Every Salon OFF -> restored stock ({rg} shop_types, {re} store exclusions); CShopDef untouched"
            ))
        } else {
            None
        };
        st.synced_sig = sig;
        return msg;
    }

    let mut stores_by_type: HashMap<u32, Vec<usize>> = HashMap::new();
    if is_pointer(store_ptr) && store_cnt > 0 {
        for i in 0..store_cnt.min(4096) {
            let entry_ptr = store_ptr + i * size_of::<ShopStoreOverride>();
            let Some(stype) = read::<u32>(entry_ptr + offset_of!(ShopStoreOverride, shop_type_hash)) else {
                continue;
            };
            if UNLOCKABLE_SALON_TYPES.contains(&stype) {
                stores_by_type.entry(stype).or_default().push(entry_ptr);
            }
        }
    }

    let mut summaries = Vec::new();
    let mut cleared_exclusions = 0usize;

    for i in 0..global_cnt.min(1024) {
        let g_ptr = global_ptr + i * size_of::<ShopGlobalStock>();
        let Some(stype) = read::<u32>(g_ptr + offset_of!(ShopGlobalStock, shop_type_hash)) else {
            continue;
        };
        if !UNLOCKABLE_SALON_TYPES.contains(&stype) {
            continue;
        }

        let orig = *st.orig_global_stocks.entry(g_ptr).or_insert_with(|| unsafe {
            let g = &*(g_ptr as *const ShopGlobalStock);
            OrigGlobalStock { items: g.items, num_items: g.num_items, cap_items: g.cap_items }
        });

        let matching_stores = stores_by_type.get(&stype).map(Vec::as_slice).unwrap_or(&[]);

        for &s_ptr in matching_stores {
            let orig_excl = *st
                .orig_store_excluded
                .entry(s_ptr)
                .or_insert_with(|| read::<u16>(s_ptr + offset_of!(ShopStoreOverride, num_excluded)).unwrap_or(0));
            if orig_excl > 0 {
                unsafe {
                    let s = &mut *(s_ptr as *mut ShopStoreOverride);
                    s.num_excluded = 0;
                }
                cleared_exclusions += 1;
            }
        }

        let (merged_slice, added_any) = st.merged_buffers.entry(stype).or_insert_with(|| {
            let base_pairs = read_pairs_safe(orig.items as usize, orig.num_items as usize);
            let mut store_lists: Vec<Vec<[u32; 2]>> = Vec::with_capacity(matching_stores.len());
            for &s_ptr in matching_stores {
                let added_ptr = read::<usize>(s_ptr + offset_of!(ShopStoreOverride, added_items)).unwrap_or(0);
                let num_added = read::<u16>(s_ptr + offset_of!(ShopStoreOverride, num_added)).unwrap_or(0) as usize;
                if is_pointer(added_ptr) && num_added > 0 {
                    store_lists.push(read_pairs_safe(added_ptr, num_added));
                }
            }
            let refs: Vec<&[[u32; 2]]> = store_lists.iter().map(Vec::as_slice).collect();
            let (merged, added_any) = merge_stock_pairs(&base_pairs, &refs);
            (merged.into_boxed_slice(), added_any)
        });

        let new_len = merged_slice.len().min(u16::MAX as usize) as u16;
        if *added_any && new_len > 0 {
            unsafe {
                let g = &mut *(g_ptr as *mut ShopGlobalStock);
                g.items = merged_slice.as_mut_ptr();
                g.num_items = new_len;
                g.cap_items = new_len;
            }
        }

        summaries.push(format!(
            "{}({stype:#010x}: base={}, stores={}, unlocked={})",
            shop_type_label(stype),
            orig.num_items,
            matching_stores.len(),
            new_len
        ));
    }

    st.synced_sig = sig;
    st.applied = true;
    Some(format!(
        "catalog: All Styles at Every Salon ON -> {} (cleared_exclusions={cleared_exclusions}; CShopDef untouched)",
        summaries.join(", ")
    ))
}

pub fn sync_catalog_tree() {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(tree) = read::<usize>(b + RVA_CATALOG_TREE) else {
        return;
    };
    if !is_pointer(tree) {
        return;
    }

    let roots_ptr = read::<usize>(tree + 0x10).unwrap_or(0);
    let num_roots = read::<u16>(tree + 0x18).unwrap_or(0) as usize;
    let global_ptr = read::<usize>(tree + 0x20).unwrap_or(0);
    let global_cnt = read::<u16>(tree + 0x28).unwrap_or(0) as usize;
    let store_ptr = read::<usize>(tree + 0x30).unwrap_or(0);
    let store_cnt = read::<u16>(tree + 0x38).unwrap_or(0) as usize;

    if !is_pointer(roots_ptr)
        || num_roots == 0
        || num_roots > 4096
        || !is_pointer(global_ptr)
        || global_cnt == 0
        || global_cnt > 1024
    {
        return;
    }

    let want_unlock = ALL_SALONS_ON.load(Ordering::Acquire);
    let sig = (tree as u64).rotate_left(7)
        ^ ((global_ptr as u64) << 16)
        ^ (global_cnt as u64)
        ^ ((store_ptr as u64).rotate_left(23))
        ^ ((store_cnt as u64) << 32);

    let log_lines: Vec<String> = with_state(|st| {
        let mut lines = Vec::new();

        if st.dumped_sig != sig {
            st.dumped_sig = sig;
            let mut discovered = Vec::new();
            for i in 0..num_roots {
                let r_ptr = roots_ptr + i * size_of::<CatalogRoot>();
                let Some(root_hash) = read::<u32>(r_ptr) else {
                    continue;
                };
                if root_hash == CAT_WARDROBE_LUCIA || root_hash == CAT_WARDROBE_JASON {
                    continue;
                }
                let kids_ptr = read::<usize>(r_ptr + 0x08).unwrap_or(0);
                let num_kids = read::<u16>(r_ptr + 0x10).unwrap_or(0) as usize;
                if !is_pointer(kids_ptr) || num_kids == 0 {
                    continue;
                }
                let mut is_grooming = false;
                for k in 0..num_kids.min(64) {
                    if let Some(child) = read::<usize>(kids_ptr + k * 8) {
                        if subtree_has_grooming_node(child, 0) {
                            is_grooming = true;
                            break;
                        }
                    }
                }
                if is_grooming {
                    st.salon_root_hashes.insert(root_hash);
                    discovered.push(root_hash);
                }
            }
            lines.push(format!(
                "catalog: scanned CShopCatalog roots={num_roots}, global_stock={global_cnt}, store_overrides={store_cnt}, grooming_roots={} (all_salons={})",
                discovered.len(),
                if want_unlock { "On" } else { "Off" }
            ));
        }

        if let Some(msg) = sync_tables_in_state(st, sig, global_ptr, global_cnt, store_ptr, store_cnt, want_unlock) {
            lines.push(msg);
        }
        lines
    });

    for line in log_lines {
        tracing::info!("{}", line);
    }
}

unsafe extern "win64" fn hook_cat_subcats(catalog: u32, path_arr: usize, flags: u32) -> usize {
    let now = ms();
    if catalog != 0 && !SALON_VISIT.load(Ordering::Acquire) {
        LAST_ANY_SHOP_CAT_HASH.store(catalog, Ordering::Release);
    }

    sync_catalog_tree();

    let is_salon = with_state(|st| st.salon_root_hashes.contains(&catalog));
    if is_salon {
        let prev = LAST_SALON_CAT_HASH.swap(catalog, Ordering::AcqRel);
        if prev != catalog || now.saturating_sub(LAST_SALON_CAT_MS.load(Ordering::Relaxed)) > 5000 {
            tracing::info!(
                "salon: entered/queried salon catalog {catalog:#010x} (all_salons={})",
                if is_all_salons_enabled() { "On" } else { "Off" }
            );
        }
        LAST_SALON_CAT_MS.store(now, Ordering::Release);
    }

    let orig = ORIG_CAT_SUBCATS.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(u32, usize, u32) -> usize = unsafe { std::mem::transmute(orig) };
        unsafe { f(catalog, path_arr, flags) }
    } else {
        0
    }
}

unsafe extern "win64" fn hook_ui_push_event(mgr: usize, channel: u32, ev: usize) {
    if channel == SHOP_MENU_APP_HASH && is_pointer(ev) {
        if let Some(words) = read::<[u32; 6]>(ev) {
            let ev_id = words[0];
            let p1 = words[1];
            let p2 = words[2];
            let is_exit = (ev_id == EV_ITEM_SELECTED && (p2 == HK_EXIT_LO || p2 == HK_EXIT_KEPT))
                || ((ev_id == EV_HOTKEY_ACTION || ev_id == EV_SCREEN_HOTKEY)
                    && (p1 == HK_EXIT_LO || p1 == HK_EXIT_KEPT || p2 == HK_EXIT_LO || p2 == HK_EXIT_KEPT));
            if is_exit {
                if IN_SHOP_MENU.swap(false, Ordering::AcqRel) {
                    tracing::info!("shop: SHOP_MENU closed");
                }
                LAST_SHOP_EXIT_MS.store(ms(), Ordering::Release);
            } else if !IN_SHOP_MENU.swap(true, Ordering::AcqRel) {
                tracing::info!("shop: SHOP_MENU active (ev={ev_id:#010x})");
            }
        }
    }
    let orig = ORIG_UI_PUSH_EVENT.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize, u32, usize) = unsafe { std::mem::transmute(orig) };
        unsafe { f(mgr, channel, ev) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salon_visit_ignores_background_wardrobe_queries_until_actual_exit() {
        let salon = SHOP_SALON_FEMALE;
        assert_eq!(shop_kind(true, false, salon, salon, 614), (true, false));
        assert_eq!(shop_kind(true, true, CAT_WARDROBE_LUCIA, salon, 13000), (true, false));
        assert_eq!(shop_kind(false, true, CAT_WARDROBE_LUCIA, salon, 30000), (false, false));
        assert_eq!(shop_kind(true, false, CAT_WARDROBE_LUCIA, salon, 31000), (false, true));
        assert_eq!(shop_kind(true, false, CAT_WARDROBE_JASON, salon, 100), (false, true));
        assert_eq!(shop_kind(true, false, salon, salon, 9000), (false, false));
    }

    #[test]
    fn merge_stock_pairs_preserves_order_and_deduplicates() {
        let tab = 0xD3B3_60C4;
        let base = [[0x1111, tab], [0x2222, tab], [0, tab]];
        let store1 = [[0x2222, tab], [0x3333, tab], [0x3333, 0x9999]];
        let store2 = [[0x3333, tab], [0x4444, tab], [0, 0]];
        let (merged, added_any) = merge_stock_pairs(&base, &[&store1, &store2]);
        assert!(added_any);
        assert_eq!(merged, vec![[0x1111, tab], [0x2222, tab], [0x3333, tab], [0x3333, 0x9999], [0x4444, tab],]);
        let (same, added_same) = merge_stock_pairs(&base, &[&[[0x1111, tab]]]);
        assert!(!added_same);
        assert_eq!(same, vec![[0x1111, tab], [0x2222, tab]]);
    }

    #[test]
    fn sync_tables_unlocks_salons_only_and_restores_bit_for_bit() {
        let tab = 0xD3B3_60C4;
        let mut barber_base = vec![[0x1001, tab], [0x1002, tab]];
        let mut salon_base = vec![[0x2001, tab]];
        let mut cloth_base = vec![[0x9001, tab]];
        let mut mirror_base = vec![[0x8001, tab]];

        let mut barber_store1_add = vec![[0x1010, tab], [0x1011, tab]];
        let mut barber_store1_excl = vec![[0x1002, tab]];
        let mut barber_store2_add = vec![[0x1011, tab], [0x1020, tab]];
        let mut salon_store1_add = vec![[0x2010, tab]];
        let mut cloth_store1_add = vec![[0x9099, tab]];
        let mut cloth_store1_excl = vec![[0x9001, tab]];

        let orig_barber_ptr = barber_base.as_mut_ptr();
        let orig_salon_ptr = salon_base.as_mut_ptr();
        let orig_cloth_ptr = cloth_base.as_mut_ptr();
        let orig_mirror_ptr = mirror_base.as_mut_ptr();

        let mut globals = vec![
            ShopGlobalStock {
                shop_type_hash: SHOP_BARBERSHOP_MALE,
                _pad0: 0,
                items: orig_barber_ptr,
                num_items: barber_base.len() as u16,
                cap_items: barber_base.len() as u16,
                _pad1: 0,
            },
            ShopGlobalStock {
                shop_type_hash: SHOP_SALON_FEMALE,
                _pad0: 0,
                items: orig_salon_ptr,
                num_items: salon_base.len() as u16,
                cap_items: salon_base.len() as u16,
                _pad1: 0,
            },
            ShopGlobalStock {
                shop_type_hash: 0x9D28_EA9C,
                _pad0: 0,
                items: orig_cloth_ptr,
                num_items: cloth_base.len() as u16,
                cap_items: cloth_base.len() as u16,
                _pad1: 0,
            },
            ShopGlobalStock {
                shop_type_hash: SHOP_MIRROR_MALE,
                _pad0: 0,
                items: orig_mirror_ptr,
                num_items: mirror_base.len() as u16,
                cap_items: mirror_base.len() as u16,
                _pad1: 0,
            },
        ];

        let mut stores = vec![
            ShopStoreOverride {
                store_hash: 0x9A09_7AB9,
                shop_type_hash: SHOP_BARBERSHOP_MALE,
                added_items: barber_store1_add.as_mut_ptr(),
                num_added: barber_store1_add.len() as u16,
                cap_added: barber_store1_add.len() as u16,
                _pad1: 0,
                excluded_items: barber_store1_excl.as_mut_ptr(),
                num_excluded: barber_store1_excl.len() as u16,
                cap_excluded: barber_store1_excl.len() as u16,
                _pad2: 0,
            },
            ShopStoreOverride {
                store_hash: 0xBB62_3326,
                shop_type_hash: SHOP_BARBERSHOP_MALE,
                added_items: barber_store2_add.as_mut_ptr(),
                num_added: barber_store2_add.len() as u16,
                cap_added: barber_store2_add.len() as u16,
                _pad1: 0,
                excluded_items: std::ptr::null_mut(),
                num_excluded: 0,
                cap_excluded: 0,
                _pad2: 0,
            },
            ShopStoreOverride {
                store_hash: 0xEA39_64AC,
                shop_type_hash: SHOP_SALON_FEMALE,
                added_items: salon_store1_add.as_mut_ptr(),
                num_added: salon_store1_add.len() as u16,
                cap_added: salon_store1_add.len() as u16,
                _pad1: 0,
                excluded_items: std::ptr::null_mut(),
                num_excluded: 0,
                cap_excluded: 0,
                _pad2: 0,
            },
            ShopStoreOverride {
                store_hash: 0x64C9_E6B1,
                shop_type_hash: 0x9D28_EA9C,
                added_items: cloth_store1_add.as_mut_ptr(),
                num_added: cloth_store1_add.len() as u16,
                cap_added: cloth_store1_add.len() as u16,
                _pad1: 0,
                excluded_items: cloth_store1_excl.as_mut_ptr(),
                num_excluded: cloth_store1_excl.len() as u16,
                cap_excluded: cloth_store1_excl.len() as u16,
                _pad2: 0,
            },
        ];

        let mut st = SalonCatalogState::new();
        let sig = 0x1234_5678_9ABC_DEF0u64;

        assert!(
            sync_tables_in_state(
                &mut st,
                sig,
                globals.as_mut_ptr() as usize,
                globals.len(),
                stores.as_mut_ptr() as usize,
                stores.len(),
                false,
            )
            .is_none()
        );
        assert_eq!(globals[0].items, orig_barber_ptr);
        assert_eq!(globals[0].num_items, 2);
        assert_eq!(stores[0].num_excluded, 1);
        assert!(st.orig_global_stocks.is_empty());

        let msg_on = sync_tables_in_state(
            &mut st,
            sig,
            globals.as_mut_ptr() as usize,
            globals.len(),
            stores.as_mut_ptr() as usize,
            stores.len(),
            true,
        );
        assert!(msg_on.is_some());
        assert_eq!(globals[0].num_items, 5);
        let barber_merged = unsafe { std::slice::from_raw_parts(globals[0].items, globals[0].num_items as usize) };
        assert_eq!(barber_merged, &[[0x1001, tab], [0x1002, tab], [0x1010, tab], [0x1011, tab], [0x1020, tab],]);
        assert_eq!(globals[1].num_items, 2);
        assert_eq!(stores[0].num_excluded, 0);
        assert_eq!(stores[0].num_added, 2);
        assert_eq!(globals[2].items, orig_cloth_ptr);
        assert_eq!(globals[2].num_items, 1);
        assert_eq!(stores[3].num_excluded, 1);
        assert_eq!(globals[3].items, orig_mirror_ptr);
        assert_eq!(globals[3].num_items, 1);

        let first_merged_ptr = globals[0].items;

        let msg_off = sync_tables_in_state(
            &mut st,
            sig,
            globals.as_mut_ptr() as usize,
            globals.len(),
            stores.as_mut_ptr() as usize,
            stores.len(),
            false,
        );
        assert!(msg_off.is_some());
        assert_eq!(globals[0].items, orig_barber_ptr);
        assert_eq!(globals[0].num_items, 2);
        assert_eq!(globals[0].cap_items, 2);
        assert_eq!(globals[1].items, orig_salon_ptr);
        assert_eq!(globals[1].num_items, 1);
        assert_eq!(stores[0].num_excluded, 1);
        assert_eq!(stores[0].num_added, 2);

        assert!(
            sync_tables_in_state(
                &mut st,
                sig,
                globals.as_mut_ptr() as usize,
                globals.len(),
                stores.as_mut_ptr() as usize,
                stores.len(),
                true,
            )
            .is_some()
        );
        assert_eq!(globals[0].items, first_merged_ptr);
        assert_eq!(globals[0].num_items, 5);
        assert_eq!(stores[0].num_excluded, 0);

        let sig2 = sig ^ 0xFF;
        assert!(
            sync_tables_in_state(
                &mut st,
                sig2,
                globals.as_mut_ptr() as usize,
                globals.len(),
                stores.as_mut_ptr() as usize,
                stores.len(),
                false,
            )
            .is_none()
        );
        assert!(st.orig_global_stocks.is_empty());
        assert!(!st.applied);
    }
}
