use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

use bbc_runtime::clock::ms;
use bbc_runtime::detour;
use bbc_runtime::sdk;
use bbc_runtime::thread::script;
use body_core::CharacterSlot;

use crate::rva::{self, base, is_pointer, rd, read};
use crate::wardrobe_studio::{self, SHOP_ROOT, resolve_live_shop_root};

pub const TXT_OUTFIT_NAKED: u32 = 0xBEBE_90A0;
pub const TXT_OUTFIT_NAKED_EQ: u32 = 0xBEBE_90A1;

const RVA_GET_PED_COMP: usize = 0x00FE_83B0;
const RVA_GET_PED_FLAGS: usize = 0x04EF_6280;
const RVA_GET_REQ_INFO: usize = 0x04E5_9150;
const RVA_REQ_ALLOC: usize = 0x01AD_8D40;
const RVA_REQ_INIT: usize = 0x01AA_B2B0;
const RVA_REQ_ATTACH: usize = 0x01AD_8A60;
pub(crate) const RVA_REQ_REMOVE: usize = 0x0277_7040;
pub(crate) const RVA_REQ_ADD: usize = 0x01D8_E120;
pub(crate) const RVA_REQ_SUBMIT: usize = 0x0279_93D0;
pub(crate) const RVA_CB1_INVOKE: usize = 0x0279_9230;
const RVA_CB1_COPY: usize = 0x0236_C450;
pub(crate) const RVA_CB2_INVOKE: usize = 0x0279_9220;
const RVA_CB2_COPY: usize = 0x013B_41F0;
const RVA_CB_NOOP: usize = 0x0000_4380;
const RVA_ITEM_DEF: usize = 0x0006_5FB0;
const RVA_IS_BODY_SLOT: usize = 0x011D_6060;
const RVA_CLOTH_LOCK: usize = 0x0789_5AB8;
const RVA_GET_NUDE_TOKEN: usize = 0x03E4_9960;
const RVA_WHITELIST_ADD: usize = 0x0277_6A40;
const GET_NUDE_TOKEN_ENTRY: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD6, 0x89, 0xCA, 0x44];
const WHITELIST_ADD_ENTRY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];

const RVA_UI_REFRESH_FIELD: usize = 0x044D_1200;
const RVA_UI_REFRESH_OBJECT: usize = 0x044D_11D0;
const RVA_UI_LIST_CHANGED: usize = 0x044D_1230;

pub(crate) const BASE_VARIANT: u32 = 0x44E2_1C90;

const SLOT_BODYNIPPLES: u32 = 0x560B_FB65;
const SLOT_AREOLAS: u32 = 0x0458_B227;
const SLOT_FEMALE_GENITALS: u32 = 0xC8BC_4E01;
const SLOT_BODYHAIR_GENITALS: u32 = 0xA228_CC57;

const ITEM_LUCIA_NIPPLES: u32 = 0xC4A5_0FF5;
const ITEM_MANDY_NIPPLES: u32 = 0x768F_20FB;
const ITEM_VICKI_NIPPLES: u32 = 0xC4F3_ABEA;
const ITEM_VICKI_AREOLAS: u32 = 0xB6EB_5CA8;
const ITEM_VICKI_STAGE_SKIN: u32 = 0xCE4D_EE0E;
const ITEM_FR1_GENITALS: u32 = 0x5BA5_864B;
const ITEM_MANDY_GENITALS: u32 = 0x1EE1_EFB2;
const ITEM_VICKI_GENITALS: u32 = 0x0D0F_4C0D;
const ITEM_FR1_PUBIC_HAIR: u32 = 0x1058_A252;

#[inline]
fn is_non_protag_genitals_item(item: u32) -> bool {
    matches!(item, ITEM_MANDY_GENITALS | ITEM_VICKI_GENITALS | 0xCDA1_A082 | 0x2B55_A578 | 0xF4E0_C036)
}

const CORE_GARMENT_SLOTS: &[u32] = &[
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
];

#[inline]
pub(crate) fn has_any_garment_piece(worn: &[WornPiece]) -> bool {
    worn.iter().any(|p| p.item != 0 && CORE_GARMENT_SLOTS.contains(&p.slot))
}

#[inline]
pub(crate) fn permits_preview_pins() -> bool {
    STATE
        .try_lock()
        .is_ok_and(|st| !st.previewing_naked && !st.committed_naked && !st.hovering_native_outfit && st.queue.is_empty())
}

pub(crate) fn is_committed_naked() -> bool {
    STATE.try_lock().ok().is_some_and(|st| st.committed_naked)
}

pub(crate) const FULL_NAKED_STRIP: &[u32] = &[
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WornPiece {
    pub(crate) item: u32,
    pub(crate) variant: u32,
    pub(crate) slot: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Step {
    pub(crate) item: u32,
    pub(crate) variant: u32,
    pub(crate) add: bool,
}

#[derive(Clone, Copy, Debug)]
struct LiveNakedRow {
    row_idx: usize,
    total_rows: usize,
    addr: usize,
    expected_hdr: u64,
    word_mask: u64,
    list_obj: usize,
    list_field: usize,
}

#[derive(Clone, Copy, Debug)]
enum PendingOp {
    StripAll { retries: u8, run_after_ms: u64, label: &'static str },
    RestoreSnapshot { retries: u8, run_after_ms: u64 },
}

struct NakedState {
    outfits_session_marked: bool,
    outfits_visible_at_ms: u64,
    user_navigated_outfits: bool,
    hovering_native_outfit: bool,
    focused_idx: usize,
    last_select_ms: u64,
    last_watchdog_ms: u64,
    last_correction: Option<u64>,
    clothing_revision: u32,
    previewing_naked: bool,
    committed_naked: bool,
    live_row: Option<LiveNakedRow>,
    pre_preview_worn: Vec<WornPiece>,
    queue: VecDeque<PendingOp>,
    post_exit_checks: Vec<u64>,
    need_label_refresh: bool,
}

static STATE: Mutex<NakedState> = Mutex::new(NakedState {
    outfits_session_marked: false,
    outfits_visible_at_ms: 0,
    user_navigated_outfits: false,
    hovering_native_outfit: false,
    focused_idx: 0,
    last_select_ms: 0,
    last_watchdog_ms: 0,
    last_correction: None,
    clothing_revision: 0,
    previewing_naked: false,
    committed_naked: false,
    live_row: None,
    pre_preview_worn: Vec::new(),
    queue: VecDeque::new(),
    post_exit_checks: Vec::new(),
    need_label_refresh: false,
});

static NEED_DISCOVER: AtomicBool = AtomicBool::new(false);
static LAST_DISCOVER_MS: AtomicU64 = AtomicU64::new(0);
static DESIRED_HASH: AtomicU32 = AtomicU32::new(TXT_OUTFIT_NAKED);
static TAB_BAR_VISIBLE: AtomicBool = AtomicBool::new(true);

static ORIG_EVERY_FRAME_STREAM: AtomicUsize = AtomicUsize::new(0);
static PRELOAD_PENDING: AtomicBool = AtomicBool::new(false);
static PRELOAD_JOB: Mutex<Option<(usize, CharacterSlot)>> = Mutex::new(None);
static LAST_PRELOADED_KEY: AtomicU64 = AtomicU64::new(u64::MAX);
static LAST_PRELOADED_MS: AtomicU64 = AtomicU64::new(0);
static MAIN_GAME_TID: AtomicU32 = AtomicU32::new(0);

#[inline]
pub(crate) fn main_game_tid() -> u32 {
    MAIN_GAME_TID.load(Ordering::Acquire)
}

#[inline]
fn slot_tag(slot: CharacterSlot) -> u64 {
    match slot {
        CharacterSlot::Lucia => 1,
        CharacterSlot::Mandy => 2,
        CharacterSlot::Vicky => 3,
        CharacterSlot::Jason => 4,
    }
}

thread_local! {
    static IN_STREAM_HOOK: Cell<bool> = const { Cell::new(false) };
}

fn naked_revision(commit: bool) -> u32 {
    type Revision = unsafe extern "C" fn(u32) -> u32;
    static REVISION: LazyLock<Option<Revision>> = LazyLock::new(|| unsafe { sdk::export(c"bbc_wardrobe_naked_v1") });
    REVISION.map_or(0, |revision| unsafe { revision(commit as u32) })
}

pub fn install_stream_hook(base: usize) {
    if let Err(e) = unsafe {
        detour::detour_rip(
            base + rva::RVA_EVERY_FRAME_STREAM,
            rva::ENTRY_EVERY_FRAME_STREAM,
            rva::RIP_REL_EVERY_FRAME_STREAM,
            hook_every_frame_stream as *const () as usize,
            &ORIG_EVERY_FRAME_STREAM,
        )
    } {
        tracing::warn!("streaming tick: {e}");
    }
}

extern "win64" fn hook_every_frame_stream() {
    if MAIN_GAME_TID.load(Ordering::Relaxed) == 0 {
        let tid = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        if tid != 0 {
            MAIN_GAME_TID.store(tid, Ordering::Release);
        }
    }
    if PRELOAD_PENDING.load(Ordering::Acquire) {
        let entered = IN_STREAM_HOOK.with(|f| {
            if f.get() {
                false
            } else {
                f.set(true);
                true
            }
        });
        if entered {
            if PRELOAD_PENDING.swap(false, Ordering::AcqRel) {
                let job = PRELOAD_JOB.lock().ok().and_then(|mut g| g.take());
                if let Some((ped, slot)) = job {
                    if is_pointer(ped) && !matches!(slot, CharacterSlot::Jason) {
                        let model_num = rva::ped_model_number(ped).unwrap_or(u32::MAX);
                        let key = ((model_num as u64) << 8) | slot_tag(slot);
                        let now = ms();
                        let prev_key = LAST_PRELOADED_KEY.load(Ordering::Acquire);
                        let prev_ms = LAST_PRELOADED_MS.load(Ordering::Acquire);
                        let recently_done = model_num != u32::MAX && prev_key == key && now.saturating_sub(prev_ms) < 10_000;
                        if !recently_done {
                            LAST_PRELOADED_KEY.store(key, Ordering::Release);
                            LAST_PRELOADED_MS.store(now, Ordering::Release);
                            rva::preload_female_nude_packs(ped, slot);
                        }
                    }
                }
            }
            IN_STREAM_HOOK.with(|f| f.set(false));
        }
    }
    crate::obody_naked::on_every_frame_stream();
    crate::char_mix::on_every_frame_stream();

    let orig_addr = ORIG_EVERY_FRAME_STREAM.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn() = unsafe { std::mem::transmute(orig_addr) };
        orig();
    }
}

fn request_preload_for_ped(ped: usize, slot: CharacterSlot) {
    if !is_pointer(ped) || matches!(slot, CharacterSlot::Jason) {
        return;
    }
    if let Ok(mut g) = PRELOAD_JOB.lock() {
        *g = Some((ped, slot));
        PRELOAD_PENDING.store(true, Ordering::Release);
    }
}

fn request_preload_for_player() {
    if let Some(pp) = rva::local_player_ped() {
        if let Some(slot) = rva::identify_ped(pp) {
            request_preload_for_ped(pp, slot);
        }
    }
}

unsafe fn whitelist_nude_token_locked(b: usize, item: u32, variant: u32) {
    unsafe {
        if std::slice::from_raw_parts((b + RVA_GET_NUDE_TOKEN) as *const u8, GET_NUDE_TOKEN_ENTRY.len()) != GET_NUDE_TOKEN_ENTRY
            || std::slice::from_raw_parts((b + RVA_WHITELIST_ADD) as *const u8, WHITELIST_ADD_ENTRY.len()) != WHITELIST_ADD_ENTRY
        {
            return;
        }
        let item_def: extern "win64" fn(u32, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        let get_token: extern "win64" fn(u32, u32, u32) -> usize = std::mem::transmute(b + RVA_GET_NUDE_TOKEN);
        let whitelist_add: extern "win64" fn(u64) = std::mem::transmute(b + RVA_WHITELIST_ADD);
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_UNLOCK);

        let def = item_def(0, item);
        if def < 0x1_0000 {
            return;
        }
        let id = rd::<u32>(def).unwrap_or(item);
        let tag = get_token(id, variant, 0);
        if tag < 0x1_0000 {
            return;
        }
        let token = rd::<u64>(tag + 8).unwrap_or(0);
        if token == 0 {
            return;
        }
        lock(b + RVA_CLOTH_LOCK);
        whitelist_add(token);
        unlock(b + RVA_CLOTH_LOCK);
        tracing::info!("vi_body [naked]: whitelisted nude token {token:#018x} for item {item:#010x}/{variant:#010x}");
    }
}

pub fn set_tab_bar_visible(vis: bool) {
    TAB_BAR_VISIBLE.store(vis, Ordering::Release);
}

pub fn init_labels() {
    wardrobe_studio::set_local_label(TXT_OUTFIT_NAKED, "Naked");
    wardrobe_studio::set_local_label(TXT_OUTFIT_NAKED_EQ, "Naked [Equipped]");
}

#[inline]
fn is_naked_hash(h: u32) -> bool {
    h == TXT_OUTFIT_NAKED || h == TXT_OUTFIT_NAKED_EQ
}

pub(crate) fn item_def_exists(item: u32) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let def = unsafe {
        let f: extern "win64" fn(u8, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        f(0, item)
    };
    def != 0
}

pub(crate) fn worn_item_hashes(ped: usize) -> Vec<u32> {
    worn(ped).into_iter().map(|p| p.item).collect()
}

pub(crate) fn worn_pieces(ped: usize) -> Vec<WornPiece> {
    worn(ped)
}

pub(crate) fn apply_pieces_locked(ped: usize, steps: &[Step]) -> Result<(), u8> {
    apply_locked(ped, steps, RequestSource::Edit).map(|_| ())
}

enum RequestSource<'a> {
    Edit,
    Background(Option<CharacterSlot>),
    OBody(&'a [WornPiece]),
}

pub(crate) const INCOMPLETE_OUTFIT: u8 = 8;

pub(crate) fn apply_obody_locked(ped: usize, before: &[WornPiece], steps: &[Step]) -> Result<u32, u8> {
    if before.is_empty() || steps.is_empty() {
        return Err(INCOMPLETE_OUTFIT);
    }
    apply_locked(ped, steps, RequestSource::OBody(before))
}

fn apply_locked(ped: usize, steps: &[Step], source: RequestSource<'_>) -> Result<u32, u8> {
    if steps.is_empty() {
        return Ok(u32::MAX);
    }
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return Err(1);
    }
    if script() == 0 || !wardrobe_studio::have_natives_unlock() {
        return Err(0);
    }
    unsafe {
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_UNLOCK);
        lock(b + rva::RVA_NATIVES_LOCK);
        let r = submit_pieces(ped, steps, source);
        unlock(b + rva::RVA_NATIVES_LOCK);
        r
    }
}

fn worn(ped: usize) -> Vec<WornPiece> {
    read_worn(ped, false)
}

pub(crate) fn complete_worn_pieces(ped: usize) -> Vec<WornPiece> {
    read_worn(ped, true)
}

fn read_worn(ped: usize, require_complete: bool) -> Vec<WornPiece> {
    let b = base();
    let mut out = Vec::new();
    if b == 0 || !is_pointer(ped) {
        return out;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + rva::ENT_HANDLE_OFF) }) else {
        return out;
    };
    if (handle & 0x3E_0000) != 0x6_0000 {
        return out;
    }
    let (Some(mul), Some(table), Some(pool)) =
        (unsafe { rd::<u32>(b + rva::RVA_COMP_MUL) }, unsafe { rd::<usize>(b + rva::RVA_COMP_TABLE) }, unsafe {
            rd::<usize>(b + rva::RVA_COMP_POOL)
        })
    else {
        return out;
    };
    let idx = ((handle & 0x1_FFFF).wrapping_mul(mul)).wrapping_add(7) as usize;
    let Some(e) = (unsafe { rd::<u16>(table + idx * 2) }).filter(|&e| e != 0xFFFF) else {
        return out;
    };
    let (Some(stride), Some(first)) = (unsafe { rd::<u64>(pool + 0x78) }, unsafe { rd::<u64>(pool + 0x70) }) else {
        return out;
    };
    let v = (e as u64).wrapping_mul(stride).wrapping_add(first) as usize;
    if !is_pointer(v) {
        return out;
    }
    let count = unsafe { rd::<u32>(v + 0x160) }.unwrap_or(0) as usize;
    for i in 0..count.min(400) {
        let Some(page) = (unsafe { rd::<usize>(v + 0x168 + (i / 3) * 8) }) else {
            break;
        };
        let Some(item) = (unsafe { rd::<usize>(page + (i % 3) * 0x28 + 8) }) else {
            continue;
        };
        if let Some(w) = unsafe { rd::<[u32; 4]>(item) } {
            out.push(WornPiece { item: w[0], variant: w[1], slot: w[3] });
        }
    }
    if require_complete && (out.len() != count || out.iter().any(|w| w.item == 0)) {
        out.clear();
    }
    out
}

pub(crate) fn is_body_slot(slot: u32) -> bool {
    let b = base();
    if b == 0 || slot == 0 {
        return false;
    }
    let f: extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_BODY_SLOT) };
    f(slot) != 0
}

fn put_pieces_atomic(ped: usize, steps: &[Step]) -> Result<(), u8> {
    submit_pieces(ped, steps, RequestSource::Edit).map(|_| ())
}

pub(crate) fn swatch(variant: u32) -> u32 {
    if variant == 0 { BASE_VARIANT } else { variant }
}

fn obody_request_complete(before: &[WornPiece], steps: &[Step], pairs: &[[u32; 2]]) -> bool {
    let contains = |item, variant| pairs.iter().any(|&[i, v]| i == item && swatch(v) == swatch(variant));
    before.iter().all(|w| steps.iter().any(|s| s.item == w.item) || contains(w.item, w.variant))
        && steps.iter().all(|s| {
            if s.add {
                contains(s.item, s.variant)
            } else {
                steps.iter().any(|a| a.add && a.item == s.item) || !pairs.iter().any(|p| p[0] == s.item)
            }
        })
}

fn submit_pieces(ped: usize, steps: &[Step], source: RequestSource<'_>) -> Result<u32, u8> {
    if steps.is_empty() {
        return Ok(u32::MAX);
    }
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return Err(1);
    }
    let Some(ped_handle) = (unsafe { rd::<u32>(ped + rva::ENT_HANDLE_OFF) }) else {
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
            let b94 = rd::<u8>(fl + 0x94).unwrap_or(0);
            let b120 = rd::<u8>(fl + 0x120).unwrap_or(0);
            if (b94 & 0x80) != 0 || (b120 & 0x80) != 0 {
                return Err(3);
            }
        }
        let get_info: extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_REQ_INFO);
        let info = get_info(ped_handle);
        if info < 0x1_0000 {
            return Err(5);
        }
        let req_flags = rd::<u8>(info + 0x2A).unwrap_or(0);

        let pool = rd::<usize>(b + rva::RVA_PED_POOL).unwrap_or(0);
        if pool < 0x1_0000 {
            return Err(6);
        }
        let (Some(pool_base), Some(pool_stride), Some(pool_flags)) =
            (rd::<usize>(pool), rd::<u32>(pool + 0x08), rd::<usize>(pool + 0x28))
        else {
            return Err(6);
        };
        if pool_stride == 0 || ped < pool_base || pool_flags < 0x1_0000 {
            return Err(6);
        }
        let idx = (ped - pool_base) / (pool_stride as usize);
        let Some(slot_word) = rd::<u32>(pool_flags + idx * 4) else {
            return Err(6);
        };
        let guid = (slot_word & 0x07FE_0000) | ((idx as u32) & 0x1_FFFF);

        let req_alloc: extern "win64" fn(*mut u32, *mut [u8; 24], u8) = std::mem::transmute(b + RVA_REQ_ALLOC);
        let req_init: extern "win64" fn(u32) = std::mem::transmute(b + RVA_REQ_INIT);
        let req_attach: extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_REQ_ATTACH);
        let req_remove: extern "win64" fn(u32, u32) = std::mem::transmute(b + RVA_REQ_REMOVE);
        let req_add: extern "win64" fn(*const [u32; 2], u32, u32, u32) -> u8 = std::mem::transmute(b + RVA_REQ_ADD);
        let req_submit: extern "win64" fn(u32, u8, *const [usize; 4], *const [usize; 4]) -> u32 =
            std::mem::transmute(b + RVA_REQ_SUBMIT);

        let pre_worn = read_worn(ped, matches!(source, RequestSource::OBody(_)));
        if let RequestSource::OBody(expected) = source {
            if pre_worn != expected || steps.iter().any(|s| s.add && !item_def_exists(s.item)) {
                return Err(INCOMPLETE_OUTFIT);
            }
        }
        let mut req_id = 0xFFFF_FFFFu32;
        let mut tmp = [0u8; 24];
        req_alloc(&mut req_id, &mut tmp, req_flags);
        if (req_id as u16) == 0xFFFF {
            return Err(7);
        }
        req_init(req_id);
        req_attach(ped, req_id);
        let removed_in_batch: Vec<u32> = steps.iter().filter(|s| !s.add).map(|s| s.item).collect();
        for s in steps.iter().filter(|s| !s.add) {
            req_remove(s.item, req_id);
        }
        for s in steps.iter().filter(|s| s.add) {
            if is_non_protag_genitals_item(s.item) || crate::body_details::is_body_hair_item(s.item) {
                whitelist_nude_token_locked(b, s.item, s.variant);
            }
            let pair = [s.item, s.variant];
            let mut ok = req_add(&pair, req_id, 0, 0);
            if ok == 0 {
                let already_same = !removed_in_batch.contains(&s.item)
                    && pre_worn.iter().any(|w| w.item == s.item && (w.variant == s.variant || w.variant == 0));
                if !already_same {
                    whitelist_nude_token_locked(b, s.item, s.variant);
                    ok = req_add(&pair, req_id, 0, 0);
                    if ok == 0 {
                        if matches!(source, RequestSource::OBody(_)) {
                            tracing::warn!(
                                "vi_body [obody]: rejected item={:#010x} variant={:#010x} ped={ped:#x}",
                                s.item,
                                s.variant
                            );
                            break;
                        }
                        tracing::warn!("vi_body [composer]: req_add rejected item={:#010x} var={:#010x}", s.item, s.variant);
                    }
                }
            }
        }

        if let RequestSource::OBody(before) = source {
            if !crate::live_preview::validate_or_discard(req_id, |pairs| obody_request_complete(before, steps, pairs)) {
                return Err(INCOMPLETE_OUTFIT);
            }
        }
        let ctx1: [u32; 2] = [guid, req_id];
        let ctx2: u32 = req_id;
        let cb1: [usize; 4] = [ctx1.as_ptr() as usize, b + RVA_CB1_INVOKE, b + RVA_CB1_COPY, b + RVA_CB_NOOP];
        let cb2: [usize; 4] = [(&ctx2 as *const u32) as usize, b + RVA_CB2_INVOKE, b + RVA_CB2_COPY, b + RVA_CB_NOOP];
        crate::obody_naked::register_our_cloth_req(ped, req_id, ms());
        crate::live_preview::own_request(req_id, matches!(source, RequestSource::Background(_)));
        if let RequestSource::Background(Some(slot)) = source {
            crate::live_preview::restore_player_face(ped, ped_handle, slot, req_id);
        }
        let accepted = req_submit(req_id, 1, &cb1, &cb2) as u8 != 0;
        if !accepted && matches!(source, RequestSource::OBody(_)) {
            crate::obody_naked::take_our_cloth_req(ped, req_id);
            return Err(INCOMPLETE_OUTFIT);
        }
        Ok(req_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyDetailsSync {
    Applied,
    UpToDate,
    PendingStream,
}

#[inline]
fn is_pubic_worn_piece(slot: CharacterSlot, p: &WornPiece) -> bool {
    p.slot == crate::body_details::SLOT_GENITALHAIR
        || (!slot.is_male() && p.slot == crate::body_details::SLOT_BODYHAIR)
        || matches!(
            p.item,
            crate::body_details::ITEM_FR1_PUBIC_LIGHT
                | crate::body_details::ITEM_FR1_PUBIC_NATURAL
                | crate::body_details::ITEM_FR1_PUBIC_ALT_NAT
                | crate::body_details::ITEM_FR1_PUBIC_FULL
                | crate::body_details::ITEM_MR1_PUBIC_STOCK
                | crate::body_details::ITEM_MR1_PUBIC_LIGHT
                | crate::body_details::ITEM_MR1_PUBIC_FULL
        )
}

#[inline]
fn is_armpit_worn_piece(p: &WornPiece) -> bool {
    p.slot == crate::body_details::SLOT_ARMPITHAIR
        || matches!(
            p.item,
            crate::body_details::ITEM_FR1_ARMPIT
                | crate::body_details::ITEM_MR1_ARMPIT_LIGHT
                | crate::body_details::ITEM_MR1_ARMPIT_REG
                | crate::body_details::ITEM_MR1_ARMPIT_THICK
        )
}

fn resolve_loaded_pubic_item(slot: CharacterSlot, style: body_core::PubicHairStyle) -> Option<u32> {
    let want = crate::body_details::target_pubic_hair_item(slot, style)?;
    if item_def_exists(want) {
        return Some(want);
    }
    let fallback =
        if slot.is_male() { crate::body_details::ITEM_MR1_PUBIC_STOCK } else { crate::body_details::ITEM_FR1_PUBIC_NATURAL };
    if want != fallback && item_def_exists(fallback) { Some(fallback) } else { None }
}

fn resolve_loaded_armpit_item(slot: CharacterSlot, style: body_core::ArmpitHairStyle) -> Option<u32> {
    let want = crate::body_details::target_armpit_hair_item(slot, style)?;
    if item_def_exists(want) {
        return Some(want);
    }
    if slot.is_male() {
        for fb in [crate::body_details::ITEM_MR1_ARMPIT_REG, crate::body_details::ITEM_MR1_ARMPIT_LIGHT] {
            if fb != want && item_def_exists(fb) {
                return Some(fb);
            }
        }
    }
    None
}

pub fn body_hair_drift_check(ped: usize, slot: CharacterSlot, details: body_core::BodyDetails) -> Option<(bool, u64)> {
    use body_core::{ArmpitHairStyle, PubicHairStyle};

    if matches!(details.pubic_hair_style, PubicHairStyle::Default)
        && matches!(details.armpit_hair_style, ArmpitHairStyle::Default)
    {
        return Some((false, 0));
    }
    let cur = worn(ped);
    if cur.is_empty() {
        return None;
    }

    let mut outfit_sig: u64 = 0xCBF2_9CE4_8422_2325;
    for p in &cur {
        if !is_pubic_worn_piece(slot, p) && !is_armpit_worn_piece(p) {
            outfit_sig ^= ((p.item as u64) << 32) | (p.slot as u64);
            outfit_sig = outfit_sig.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }

    let pubic_drift = match details.pubic_hair_style {
        PubicHairStyle::Default => false,
        PubicHairStyle::Shaved => cur.iter().any(|p| is_pubic_worn_piece(slot, p)),
        style => match resolve_loaded_pubic_item(slot, style) {
            Some(want) => !cur.iter().any(|p| p.item == want),
            None => true,
        },
    };
    let armpit_drift = match details.armpit_hair_style {
        ArmpitHairStyle::Default => false,
        ArmpitHairStyle::Shaved => cur.iter().any(is_armpit_worn_piece),
        style => match resolve_loaded_armpit_item(slot, style) {
            Some(want) => !cur.iter().any(|p| p.item == want),
            None => true,
        },
    };
    Some((pubic_drift || armpit_drift, outfit_sig))
}

pub fn sync_body_details_on_ped(
    ped: usize,
    slot: CharacterSlot,
    details: body_core::BodyDetails,
    refresh_skin: bool,
    refresh_hair: bool,
    refresh_appearance: bool,
    want_skintone: Option<(u32, u32)>,
    extra_steps: &[Step],
    restore_player_face: bool,
) -> Result<BodyDetailsSync, u8> {
    use crate::body_details::{target_armpit_hair_item, target_pubic_hair_item};
    use body_core::{ArmpitHairStyle, PubicHairStyle};

    let b = base();
    if b == 0 || !is_pointer(ped) {
        return Err(1);
    }
    if script() == 0 || !wardrobe_studio::have_natives_unlock() {
        return Err(0);
    }
    let cur = worn(ped);
    if cur.is_empty() {
        return Err(4);
    }

    let mut steps: Vec<Step> = Vec::with_capacity(10);
    let mut missing_hair_def = false;

    match details.pubic_hair_style {
        PubicHairStyle::Default => {
            if refresh_hair {
                for p in cur.iter().filter(|p| is_pubic_worn_piece(slot, p)) {
                    if !steps.iter().any(|s| s.item == p.item && s.add) {
                        steps.push(Step { item: p.item, variant: p.variant, add: false });
                        steps.push(Step {
                            item: p.item,
                            variant: if p.variant != 0 { p.variant } else { BASE_VARIANT },
                            add: true,
                        });
                    }
                }
            }
        }
        PubicHairStyle::Shaved => {
            for p in cur.iter().filter(|p| is_pubic_worn_piece(slot, p)) {
                steps.push(Step { item: p.item, variant: p.variant, add: false });
            }
        }
        style => {
            if let Some(primary) = target_pubic_hair_item(slot, style) {
                if let Some(want) = resolve_loaded_pubic_item(slot, style) {
                    let existing = cur.iter().find(|p| p.item == want).copied();
                    for p in cur.iter().filter(|p| is_pubic_worn_piece(slot, p) && p.item != want) {
                        steps.push(Step { item: p.item, variant: p.variant, add: false });
                    }
                    if let Some(worn_p) = existing {
                        if refresh_hair {
                            steps.push(Step { item: worn_p.item, variant: worn_p.variant, add: false });
                            steps.push(Step { item: want, variant: BASE_VARIANT, add: true });
                        }
                    } else {
                        steps.push(Step { item: want, variant: BASE_VARIANT, add: true });
                    }
                } else {
                    missing_hair_def = true;
                    if !slot.is_male() {
                        request_preload_for_ped(ped, slot);
                    }
                    tracing::warn!("vi_body [bodyhair]: pubic item {primary:#010x} (style={style:?}) not loaded in item_def yet");
                }
            }
        }
    }

    match details.armpit_hair_style {
        ArmpitHairStyle::Default => {
            if refresh_hair {
                if !slot.is_male() {
                    for p in cur.iter().filter(|p| is_armpit_worn_piece(p)) {
                        steps.push(Step { item: p.item, variant: p.variant, add: false });
                    }
                } else {
                    for p in cur.iter().filter(|p| is_armpit_worn_piece(p)) {
                        if !steps.iter().any(|s| s.item == p.item && s.add) {
                            steps.push(Step { item: p.item, variant: p.variant, add: false });
                            steps.push(Step {
                                item: p.item,
                                variant: if p.variant != 0 { p.variant } else { BASE_VARIANT },
                                add: true,
                            });
                        }
                    }
                }
            }
        }
        ArmpitHairStyle::Shaved => {
            for p in cur.iter().filter(|p| is_armpit_worn_piece(p)) {
                steps.push(Step { item: p.item, variant: p.variant, add: false });
            }
        }
        style => {
            if let Some(primary) = target_armpit_hair_item(slot, style) {
                if let Some(want) = resolve_loaded_armpit_item(slot, style) {
                    let existing = cur.iter().find(|p| p.item == want).copied();
                    for p in cur.iter().filter(|p| is_armpit_worn_piece(p) && p.item != want) {
                        steps.push(Step { item: p.item, variant: p.variant, add: false });
                    }
                    if let Some(worn_p) = existing {
                        if refresh_hair {
                            steps.push(Step { item: worn_p.item, variant: worn_p.variant, add: false });
                            steps.push(Step { item: want, variant: BASE_VARIANT, add: true });
                        }
                    } else {
                        steps.push(Step { item: want, variant: BASE_VARIANT, add: true });
                    }
                } else {
                    missing_hair_def = true;
                    if !slot.is_male() {
                        request_preload_for_ped(ped, slot);
                    }
                    tracing::warn!(
                        "vi_body [bodyhair]: armpit item {primary:#010x} (style={style:?}) not loaded in item_def yet"
                    );
                }
            }
        }
    }

    if slot.is_male() {
        let strip_upper_hair = details.chest_hair_removed && details.arm_hair_removed;
        let need_arm_carrier = details.chest_hair_removed && !details.arm_hair_removed;
        for p in &cur {
            let strip = (strip_upper_hair
                && matches!(p.slot, crate::body_details::SLOT_CHEST_HAIR | crate::body_details::SLOT_CHEST_HAIR_COLOR))
                || (need_arm_carrier
                    && p.slot == crate::body_details::SLOT_CHEST_HAIR
                    && p.item != crate::body_details::ITEM_MR1_CHEST_HAIR_STOCK)
                || (details.leg_hair_removed
                    && matches!(p.slot, crate::body_details::SLOT_LEG_HAIR | crate::body_details::SLOT_LEG_HAIR_COLOR))
                || (details.full_body_hair_removed && p.slot == crate::body_details::SLOT_FULL_BODY_HAIR);
            if strip && !steps.iter().any(|s| s.item == p.item && !s.add) {
                steps.push(Step { item: p.item, variant: p.variant, add: false });
            }
        }
        if need_arm_carrier {
            let carrier = crate::body_details::ITEM_MR1_CHEST_HAIR_STOCK;
            let already = cur.iter().any(|p| p.slot == crate::body_details::SLOT_CHEST_HAIR && p.item == carrier);
            if !already && item_def_exists(carrier) {
                steps.push(Step { item: carrier, variant: BASE_VARIANT, add: true });
            }
        }
    }

    if refresh_hair {
        const SLOT_BROWS: u32 = 0x7C50_AD43;
        for p in cur.iter().filter(|p| p.slot == SLOT_BROWS) {
            if !steps.iter().any(|s| s.item == p.item && s.add) {
                steps.push(Step { item: p.item, variant: if p.variant != 0 { p.variant } else { BASE_VARIANT }, add: true });
            }
        }
    }

    if refresh_skin {
        let is_body_piece = |item: u32| -> bool {
            match slot {
                CharacterSlot::Lucia => rva::LUCIA_BODYUPPERS.contains(&item) || rva::LUCIA_BODYLOWERS.contains(&item),
                CharacterSlot::Mandy => item == rva::MANDY_BODYUPPERS || item == rva::MANDY_BODYLOWERS,
                CharacterSlot::Vicky => item == rva::VICKI_BODYUPPERS || item == rva::VICKI_BODYLOWERS,
                CharacterSlot::Jason => rva::JASON_BODYUPPERS.contains(&item) || rva::JASON_BODYLOWERS.contains(&item),
            }
        };
        for p in &cur {
            let is_skin = is_body_piece(p.item)
                || p.slot == crate::body_details::SLOT_BODYUPPERS
                || p.slot == crate::body_details::SLOT_BODYLOWERS;
            if is_skin && !steps.iter().any(|s| s.item == p.item && s.add) {
                steps.push(Step { item: p.item, variant: if p.variant != 0 { p.variant } else { BASE_VARIANT }, add: true });
            }
        }
    }

    if refresh_appearance {
        for p in cur.iter().filter(|p| {
            p.slot == crate::body_details::SLOT_HEADS
                || p.slot == crate::body_details::SLOT_EYES
                || p.slot == crate::body_details::SLOT_BODYUPPERS
                || p.slot == crate::body_details::SLOT_BODYLOWERS
                || p.slot == crate::body_details::SLOT_BODYNIPPLES
                || p.slot == crate::body_details::SLOT_FEMALE_GENITALS
                || p.slot == crate::body_details::SLOT_MALE_GENITALS
        }) {
            if !steps.iter().any(|s| s.item == p.item && s.add) {
                steps.push(Step { item: p.item, variant: if p.variant != 0 { p.variant } else { BASE_VARIANT }, add: true });
            }
        }
    }

    if let Some((want_item, want_var)) = want_skintone {
        if want_item != 0 && item_def_exists(want_item) {
            let already = cur.iter().any(|p| p.slot == crate::body_details::SLOT_SKINTONE && p.item == want_item);
            if !already {
                for p in cur.iter().filter(|p| p.slot == crate::body_details::SLOT_SKINTONE && p.item != want_item) {
                    steps.push(Step { item: p.item, variant: p.variant, add: false });
                }
                let var = if want_var != 0 { want_var } else { BASE_VARIANT };
                if !steps.iter().any(|s| s.item == want_item && s.add) {
                    steps.push(Step { item: want_item, variant: var, add: true });
                }
            }
        }
    }

    for &es in extra_steps {
        if !steps.iter().any(|s| s.item == es.item && s.add == es.add) {
            steps.push(es);
        }
    }

    if steps.is_empty() {
        return Ok(if missing_hair_def { BodyDetailsSync::PendingStream } else { BodyDetailsSync::UpToDate });
    }

    let res = unsafe {
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_UNLOCK);
        lock(b + rva::RVA_NATIVES_LOCK);
        let r = submit_pieces(ped, &steps, RequestSource::Background(restore_player_face.then_some(slot))).map(|_| ());
        unlock(b + rva::RVA_NATIVES_LOCK);
        r
    };
    res.map(|()| if missing_hair_def { BodyDetailsSync::PendingStream } else { BodyDetailsSync::Applied })
}

pub(crate) fn target_peds_for_player() -> Vec<(usize, CharacterSlot)> {
    let mut out = Vec::new();
    let Some(pp) = rva::local_player_ped() else {
        return out;
    };
    let Some(player_slot) = rva::identify_ped(pp) else {
        return out;
    };
    let player_pos = rva::entity_world_pos(pp);
    out.push((pp, player_slot));

    rva::for_each_tracked_ped(|ped, pos, slot| {
        if ped == pp || slot != player_slot {
            return;
        }
        let near = player_pos.is_none_or(|p0| p0.dist(pos) <= 100.0);
        if near && !out.iter().any(|&(p, _)| p == ped) {
            out.push((ped, slot));
        }
    });
    out
}

pub(crate) fn wardrobe_preview_ped() -> Option<usize> {
    let pp = rva::local_player_ped()?;
    target_peds_for_player().into_iter().find(|&(ped, _)| ped != pp).map(|(ped, _)| ped)
}

pub(crate) fn target_peds_for_wardrobe_edit() -> Vec<(usize, CharacterSlot)> {
    let all = target_peds_for_player();
    if !wardrobe_studio::in_wardrobe() {
        return all;
    }
    let pp = rva::local_player_ped().unwrap_or(0);
    all.into_iter().filter(|&(ped, _)| ped != pp).collect()
}

fn build_strip_steps(ped: usize, slot: CharacterSlot) -> (Vec<Step>, bool) {
    let cur = worn(ped);
    let mut steps = Vec::new();
    let mut waiting_for_stream = false;
    for p in &cur {
        if FULL_NAKED_STRIP.contains(&p.slot) {
            steps.push(Step { item: p.item, variant: p.variant, add: false });
        }
    }

    let mut ensure = |slot_h: u32, primary: u32, fallback: Option<u32>| {
        if item_def_exists(primary) {
            if cur.iter().any(|p| p.slot == slot_h && p.item == primary) {
                return;
            }
            for p in cur.iter().filter(|p| p.slot == slot_h && p.item != primary) {
                steps.push(Step { item: p.item, variant: p.variant, add: false });
            }
            steps.push(Step { item: primary, variant: BASE_VARIANT, add: true });
        } else {
            waiting_for_stream = true;
            if cur.iter().any(|p| p.slot == slot_h) {
                return;
            }
            if let Some(fb) = fallback {
                if item_def_exists(fb) {
                    steps.push(Step { item: fb, variant: BASE_VARIANT, add: true });
                }
            }
        }
    };

    let pubic_pref = crate::body_details::desired_details(slot).pubic_hair_style;
    let allow_default_pubic = !matches!(pubic_pref, body_core::PubicHairStyle::Shaved);
    match slot {
        CharacterSlot::Lucia => {
            ensure(SLOT_BODYNIPPLES, ITEM_LUCIA_NIPPLES, None);
            ensure(SLOT_FEMALE_GENITALS, ITEM_FR1_GENITALS, None);
            if allow_default_pubic {
                ensure(SLOT_BODYHAIR_GENITALS, ITEM_FR1_PUBIC_HAIR, None);
            }
        }
        CharacterSlot::Mandy => {
            ensure(SLOT_BODYNIPPLES, ITEM_MANDY_NIPPLES, Some(ITEM_LUCIA_NIPPLES));
            ensure(SLOT_FEMALE_GENITALS, ITEM_MANDY_GENITALS, Some(ITEM_FR1_GENITALS));
            if allow_default_pubic {
                ensure(SLOT_BODYHAIR_GENITALS, ITEM_FR1_PUBIC_HAIR, None);
            }
        }
        CharacterSlot::Vicky => {
            ensure(SLOT_BODYNIPPLES, ITEM_VICKI_NIPPLES, Some(ITEM_LUCIA_NIPPLES));
            ensure(SLOT_AREOLAS, ITEM_VICKI_AREOLAS, None);
            ensure(SLOT_FEMALE_GENITALS, ITEM_VICKI_GENITALS, Some(ITEM_FR1_GENITALS));
            if allow_default_pubic {
                ensure(SLOT_BODYHAIR_GENITALS, ITEM_FR1_PUBIC_HAIR, None);
            }
            drop(ensure);
            if !cur.iter().any(|p| p.item == ITEM_VICKI_STAGE_SKIN) {
                if item_def_exists(ITEM_VICKI_STAGE_SKIN) {
                    steps.push(Step { item: ITEM_VICKI_STAGE_SKIN, variant: BASE_VARIANT, add: true });
                } else {
                    waiting_for_stream = true;
                }
            }
        }
        CharacterSlot::Jason => {}
    }

    (steps, waiting_for_stream)
}

fn match_naked_elem(elem: usize) -> Option<(u64, u64)> {
    if !is_pointer(elem) {
        return None;
    }
    let mut words = [0u32; 64];
    let n_words = if let Some(w64) = read::<[u32; 64]>(elem) {
        words = w64;
        64
    } else if let Some(w16) = read::<[u32; 16]>(elem) {
        words[..16].copy_from_slice(&w16);
        16
    } else {
        return None;
    };
    let mut mask = 0u64;
    for wi in 0..n_words {
        if is_naked_hash(words[wi]) {
            mask |= 1u64 << wi;
        }
    }
    if mask == 0 {
        return None;
    }
    let hdr = read::<u64>(elem)?;
    Some((hdr, mask))
}

fn find_naked_in_list(list_ptr: usize, list_field: usize, depth: u8, budget: &mut usize) -> Option<LiveNakedRow> {
    if depth > 3 || *budget == 0 || !(0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&list_ptr) {
        return None;
    }
    *budget -= 1;

    if let (Some(ep), Some(cnt), Some(cap)) =
        (read::<usize>(list_ptr + 0x08), read::<u32>(list_ptr + 0x10), read::<u32>(list_ptr + 0x14))
    {
        if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&ep) && cnt >= 1 && cnt <= 128 && cap >= cnt && cap <= 256 {
            let n = (cnt as usize).min(128);
            let has_arr_hdr = read::<u32>(ep + 0x08).is_some_and(|x| x >= cnt && x <= 256)
                && read::<u32>(ep + 0x0C).is_some_and(|c| c >= cnt && c <= 256);
            let candidates: &[usize] = if has_arr_hdr { &[ep + 0x28, ep] } else { &[ep, ep + 0x28] };
            for &data_base in candidates {
                for k in 0..n {
                    if let Some(elem) = read::<usize>(data_base + k * 8) {
                        if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&elem) {
                            if let Some((hdr, mask)) = match_naked_elem(elem) {
                                return Some(LiveNakedRow {
                                    row_idx: k,
                                    total_rows: n,
                                    addr: elem,
                                    expected_hdr: hdr,
                                    word_mask: mask,
                                    list_obj: list_ptr,
                                    list_field,
                                });
                            }
                        }
                    }
                }
                if depth < 2 {
                    for k in 0..n {
                        if *budget == 0 {
                            break;
                        }
                        if let Some(elem) = read::<usize>(data_base + k * 8) {
                            if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&elem) {
                                if let Some(qs) = read::<[usize; 12]>(elem) {
                                    for qi in 1..qs.len() {
                                        if *budget == 0 {
                                            break;
                                        }
                                        let q = qs[qi];
                                        if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&q) {
                                            if let Some(hit) = find_naked_in_list(q, elem + qi * 8, depth + 1, budget) {
                                                return Some(hit);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if let (Some(cnt), Some(cap)) = (read::<u32>(list_ptr + 0x08), read::<u32>(list_ptr + 0x0C)) {
        if cnt >= 1 && cnt <= 128 && cap >= cnt && cap <= 256 {
            let n = (cnt as usize).min(128);
            for k in 0..n {
                if let Some(elem) = read::<usize>(list_ptr + 0x28 + k * 8) {
                    if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&elem) {
                        if let Some((hdr, mask)) = match_naked_elem(elem) {
                            return Some(LiveNakedRow {
                                row_idx: k,
                                total_rows: n,
                                addr: elem,
                                expected_hdr: hdr,
                                word_mask: mask,
                                list_obj: list_ptr,
                                list_field,
                            });
                        }
                    }
                }
            }
        }
    }

    if depth < 2 {
        if let Some(qs) = read::<[usize; 8]>(list_ptr) {
            for qi in 1..qs.len() {
                if *budget == 0 {
                    break;
                }
                let q = qs[qi];
                if (0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&q) {
                    if let Some(hit) = find_naked_in_list(q, list_ptr + qi * 8, depth + 1, budget) {
                        return Some(hit);
                    }
                }
            }
        }
    }

    None
}

fn scan_shop_root_for_naked(ctx_hint: usize) -> Option<LiveNakedRow> {
    let (_, live_root, _) = resolve_live_shop_root(ctx_hint)?;
    if !(0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&live_root) {
        return None;
    }
    let mut budget = 4096usize;
    for off in (0..0xC00).step_by(8) {
        if budget == 0 {
            break;
        }
        let field_addr = live_root + off;
        let Some(p) = read::<usize>(field_addr) else { continue };
        if !(0x1_0000_0000..0x7FFF_FFFF_FFFF).contains(&p) {
            continue;
        }
        if let Some(hit) = find_naked_in_list(p, field_addr, 0, &mut budget) {
            return Some(hit);
        }
    }
    None
}

fn verify_or_rediscover_live_row(cached: Option<LiveNakedRow>) -> Option<LiveNakedRow> {
    if let Some(row) = cached {
        if read::<u64>(row.addr) == Some(row.expected_hdr) {
            let hash_ok = (0..64)
                .any(|wi| (row.word_mask & (1u64 << wi)) != 0 && read::<u32>(row.addr + wi * 4).is_some_and(is_naked_hash));
            if hash_ok {
                if read::<usize>(row.list_field) == Some(row.list_obj) {
                    if let (Some(ep), Some(cnt)) = (read::<usize>(row.list_obj + 0x08), read::<u32>(row.list_obj + 0x10)) {
                        if (row.row_idx as u32) < cnt {
                            let has_hdr = read::<u32>(ep + 0x08).is_some_and(|x| x >= cnt && x <= 256)
                                && read::<u32>(ep + 0x0C).is_some_and(|c| c >= cnt && c <= 256);
                            let base_p = if has_hdr { ep + 0x28 } else { ep };
                            if read::<usize>(base_p + row.row_idx * 8) == Some(row.addr) {
                                return Some(row);
                            }
                        }
                    }
                }
            }
        }
    }
    let fresh = scan_shop_root_for_naked(script());
    if let Ok(mut st) = STATE.lock() {
        let changed = fresh.is_some() && st.live_row.map(|r| r.row_idx) != fresh.map(|r| r.row_idx);
        st.live_row = fresh;
        if changed {
            if let Some(hit) = fresh {
                tracing::info!(
                    "vi_body [naked]: located 'Naked' row in Outfits at index {}/{} (elem={:#x}, list={:#x})",
                    hit.row_idx,
                    hit.total_rows,
                    hit.addr,
                    hit.list_obj,
                );
            }
        }
    }
    fresh
}

pub fn on_wardrobe_preloaded() {
    TAB_BAR_VISIBLE.store(true, Ordering::Release);
    if let Ok(mut st) = STATE.lock() {
        st.outfits_session_marked = false;
        st.live_row = None;
        st.previewing_naked = false;
        st.user_navigated_outfits = false;
        st.hovering_native_outfit = false;
        st.focused_idx = 0;
        st.pre_preview_worn.clear();
    }
    NEED_DISCOVER.store(true, Ordering::Release);
}

pub fn on_outfits_visible(now_ms: u64) {
    let still_clothed =
        rva::local_player_ped().map(|pp| worn(pp).iter().any(|p| FULL_NAKED_STRIP.contains(&p.slot))).unwrap_or(false);
    let mut should_discover = false;
    if let Ok(mut st) = STATE.lock() {
        if !st.outfits_session_marked {
            st.outfits_session_marked = true;
            st.outfits_visible_at_ms = now_ms;
            st.user_navigated_outfits = false;
            st.hovering_native_outfit = false;
            st.live_row = None;
            if st.committed_naked && still_clothed {
                st.committed_naked = false;
                DESIRED_HASH.store(TXT_OUTFIT_NAKED, Ordering::Release);
            }
            should_discover = true;
        }
    }
    if should_discover {
        NEED_DISCOVER.store(true, Ordering::Release);
        request_preload_for_player();
    }
}

pub fn on_body_tab_entered(now_ms: u64) {
    if let Ok(mut st) = STATE.lock() {
        st.hovering_native_outfit = false;
        if st.committed_naked {
            st.queue.retain(|op| !matches!(op, PendingOp::StripAll { .. }));
            st.queue.push_back(PendingOp::StripAll {
                retries: 0,
                run_after_ms: now_ms.saturating_add(50),
                label: "body-tab-keep",
            });
            st.queue.push_back(PendingOp::StripAll {
                retries: 0,
                run_after_ms: now_ms.saturating_add(280),
                label: "body-tab-verify",
            });
            st.queue.push_back(PendingOp::StripAll {
                retries: 0,
                run_after_ms: now_ms.saturating_add(650),
                label: "body-tab-verify2",
            });
        }
    }
}

pub fn on_tab_changed(new_tab: u32, now_ms: u64) {
    TAB_BAR_VISIBLE.store(true, Ordering::Release);
    let mut restore_needed = false;
    if let Ok(mut st) = STATE.lock() {
        st.hovering_native_outfit = false;
        if new_tab == 0 {
            st.outfits_session_marked = true;
            st.outfits_visible_at_ms = now_ms;
            st.user_navigated_outfits = false;
            st.live_row = None;
            if st.committed_naked {
                st.queue.push_back(PendingOp::StripAll {
                    retries: 0,
                    run_after_ms: now_ms.saturating_add(120),
                    label: "outfits-tab-keep",
                });
            }
            NEED_DISCOVER.store(true, Ordering::Release);
        } else {
            st.outfits_session_marked = false;
            st.live_row = None;
            if st.previewing_naked && !st.committed_naked {
                st.previewing_naked = false;
                restore_needed = !st.pre_preview_worn.is_empty();
            }
            if restore_needed {
                st.queue.clear();
                st.queue.push_back(PendingOp::RestoreSnapshot { retries: 0, run_after_ms: now_ms });
            }
        }
    }
}

pub fn on_other_clothing_selected() {
    let was_committed = if let Ok(mut st) = STATE.lock() {
        let prev = st.committed_naked;
        st.committed_naked = false;
        st.previewing_naked = false;
        st.pre_preview_worn.clear();
        st.post_exit_checks.clear();
        st.queue.retain(|op| !matches!(op, PendingOp::StripAll { .. }));
        if prev {
            st.need_label_refresh = true;
        }
        prev
    } else {
        false
    };
    if was_committed {
        DESIRED_HASH.store(TXT_OUTFIT_NAKED, Ordering::Release);
        tracing::info!("vi_body [naked]: cleared committed Naked state (other clothing equipped)");
    }
}

pub fn on_non_wardrobe_catalog() {
    TAB_BAR_VISIBLE.store(false, Ordering::Release);
    NEED_DISCOVER.store(false, Ordering::Release);
    if let Ok(mut st) = STATE.lock() {
        st.outfits_session_marked = false;
        st.live_row = None;
        st.user_navigated_outfits = false;
        st.hovering_native_outfit = false;
        st.previewing_naked = false;
        st.pre_preview_worn.clear();
        st.post_exit_checks.clear();
        st.queue.retain(|op| !matches!(op, PendingOp::StripAll { .. }));
    }
}

pub fn on_wardrobe_exit(now_ms: u64) {
    if let Ok(mut st) = STATE.lock() {
        st.outfits_session_marked = false;
        st.live_row = None;
        st.user_navigated_outfits = false;
        if st.committed_naked {
            st.previewing_naked = false;
            st.pre_preview_worn.clear();
            st.post_exit_checks = vec![
                now_ms.saturating_add(150),
                now_ms.saturating_add(450),
                now_ms.saturating_add(900),
                now_ms.saturating_add(1600),
                now_ms.saturating_add(2600),
                now_ms.saturating_add(3800),
            ];
            tracing::info!("vi_body [naked]: Wardrobe exited while Naked equipped; post-exit keep-naked guard armed");
        } else if st.previewing_naked {
            st.previewing_naked = false;
            if !st.pre_preview_worn.is_empty() {
                st.queue.clear();
                st.queue.push_back(PendingOp::RestoreSnapshot { retries: 0, run_after_ms: now_ms.saturating_add(80) });
            }
        }
    }
    NEED_DISCOVER.store(false, Ordering::Release);
}

pub fn on_outfits_back_or_exit(is_exit: bool, now_ms: u64) {
    if is_exit {
        on_wardrobe_exit(now_ms);
        return;
    }
    if let Ok(mut st) = STATE.lock() {
        if st.committed_naked {
            st.post_exit_checks = vec![
                now_ms.saturating_add(150),
                now_ms.saturating_add(450),
                now_ms.saturating_add(900),
                now_ms.saturating_add(1600),
                now_ms.saturating_add(2600),
                now_ms.saturating_add(3800),
            ];
        } else if st.previewing_naked {
            st.previewing_naked = false;
            if !st.pre_preview_worn.is_empty() {
                st.queue.clear();
                st.queue.push_back(PendingOp::RestoreSnapshot { retries: 0, run_after_ms: now_ms.saturating_add(80) });
            }
        }
    }
}

pub fn on_outfits_focus(idx: usize, now_ms: u64) {
    if !TAB_BAR_VISIBLE.load(Ordering::Acquire) {
        return;
    }
    let cached = STATE.lock().ok().and_then(|s| s.live_row);
    let live = verify_or_rediscover_live_row(cached);

    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.focused_idx = idx;

    let Some(row) = live else {
        return;
    };

    let initial_open_grace = idx == 0 && !st.user_navigated_outfits && now_ms.saturating_sub(st.outfits_visible_at_ms) < 400;
    if idx != 0 || now_ms.saturating_sub(st.outfits_visible_at_ms) >= 400 {
        st.user_navigated_outfits = true;
    }

    if idx == row.row_idx {
        st.hovering_native_outfit = false;
        if initial_open_grace {
            return;
        }
        if !st.previewing_naked && !st.committed_naked {
            if let Some(pp) = rva::local_player_ped() {
                st.pre_preview_worn = worn(pp).into_iter().filter(|p| FULL_NAKED_STRIP.contains(&p.slot)).collect();
            }
        }
        st.previewing_naked = true;
        st.queue.clear();
        st.queue.push_back(PendingOp::StripAll { retries: 0, run_after_ms: now_ms, label: "preview" });
    } else {
        st.hovering_native_outfit = true;
        if st.previewing_naked {
            st.previewing_naked = false;
            st.queue.retain(|op| !matches!(op, PendingOp::StripAll { .. }));
        }
    }
}

pub fn on_outfits_select(ev_idx: Option<usize>, now_ms: u64) -> bool {
    if !TAB_BAR_VISIBLE.load(Ordering::Acquire) {
        on_other_clothing_selected();
        return false;
    }
    let cached = STATE.lock().ok().and_then(|s| s.live_row);
    let live = verify_or_rediscover_live_row(cached);

    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let idx = ev_idx.filter(|&i| i < 128).unwrap_or(st.focused_idx);

    let is_naked = live.is_some_and(|r| idx == r.row_idx);
    if !is_naked {
        if st.committed_naked {
            st.committed_naked = false;
            st.need_label_refresh = true;
            DESIRED_HASH.store(TXT_OUTFIT_NAKED, Ordering::Release);
        }
        st.previewing_naked = false;
        st.pre_preview_worn.clear();
        st.post_exit_checks.clear();
        st.queue.retain(|op| !matches!(op, PendingOp::StripAll { .. }));
        return false;
    }

    if now_ms.saturating_sub(st.last_select_ms) < 180 {
        return true;
    }
    drop(st);
    let revision = naked_revision(true);
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    st.clothing_revision = revision;
    st.last_correction = None;
    st.last_select_ms = now_ms;
    st.committed_naked = true;
    st.hovering_native_outfit = false;
    st.previewing_naked = false;
    st.pre_preview_worn.clear();
    st.post_exit_checks.clear();
    st.queue.clear();
    st.queue.push_back(PendingOp::StripAll { retries: 0, run_after_ms: now_ms, label: "equip" });
    st.queue.push_back(PendingOp::StripAll { retries: 0, run_after_ms: now_ms.saturating_add(350), label: "equip-verify" });
    DESIRED_HASH.store(TXT_OUTFIT_NAKED_EQ, Ordering::Release);
    st.need_label_refresh = true;
    tracing::info!("vi_body [naked]: player equipped 'Naked' from Wardrobe -> OUTFITS (idx={idx})");
    true
}

fn refresh_naked_row_label_locked(b: usize, row: LiveNakedRow) {
    let want_h = DESIRED_HASH.load(Ordering::Acquire);
    if read::<u64>(row.addr) != Some(row.expected_hdr) {
        return;
    }
    let mut wrote = false;
    for wi in 0..64 {
        if (row.word_mask & (1u64 << wi)) == 0 {
            continue;
        }
        let field_addr = row.addr + wi * 4;
        if let Some(cur) = read::<u32>(field_addr) {
            if is_naked_hash(cur) && cur != want_h {
                unsafe { (field_addr as *mut u32).write_unaligned(want_h) };
                if wardrobe_studio::have_refresh_field() {
                    unsafe {
                        let f: extern "win64" fn(u32, usize) = std::mem::transmute(b + RVA_UI_REFRESH_FIELD);
                        f(SHOP_ROOT, field_addr);
                    }
                }
                wrote = true;
            }
        }
    }
    if wrote {
        if wardrobe_studio::have_refresh_object() {
            unsafe {
                let f: extern "win64" fn(u32, usize) = std::mem::transmute(b + RVA_UI_REFRESH_OBJECT);
                f(SHOP_ROOT, row.addr);
            }
        }
        if wardrobe_studio::have_list_changed() && is_pointer(row.list_obj) {
            unsafe {
                let f: extern "win64" fn(u32, usize, u32) = std::mem::transmute(b + RVA_UI_LIST_CHANGED);
                f(SHOP_ROOT, row.list_obj, row.row_idx as u32);
            }
        }
    }
}

pub fn tick(now_ms: u64, in_wardrobe: bool, cur_tab: u32, on_body_tab: bool) {
    let b = base();
    if b == 0 {
        return;
    }

    let rev = STATE.try_lock().ok().and_then(|s| s.committed_naked.then_some(s.clothing_revision));
    if rev.is_some_and(|r| r != naked_revision(false)) {
        on_other_clothing_selected();
    }

    if in_wardrobe && cur_tab == 0 {
        let need_scan = NEED_DISCOVER.load(Ordering::Acquire) || STATE.try_lock().is_ok_and(|s| s.live_row.is_none());
        if need_scan && now_ms.saturating_sub(LAST_DISCOVER_MS.load(Ordering::Relaxed)) >= 120 {
            LAST_DISCOVER_MS.store(now_ms, Ordering::Release);
            let ctx = script();
            if ctx != 0 {
                if let Some(hit) = scan_shop_root_for_naked(ctx) {
                    NEED_DISCOVER.store(false, Ordering::Release);
                    if let Ok(mut st) = STATE.lock() {
                        let first_time = st.live_row.map(|r| r.row_idx) != Some(hit.row_idx);
                        st.live_row = Some(hit);
                        if st.committed_naked {
                            DESIRED_HASH.store(TXT_OUTFIT_NAKED_EQ, Ordering::Release);
                            st.need_label_refresh = true;
                        }
                        if first_time {
                            tracing::info!(
                                "vi_body [naked]: located 'Naked' row in Outfits at index {}/{} (elem={:#x}, list={:#x})",
                                hit.row_idx,
                                hit.total_rows,
                                hit.addr,
                                hit.list_obj,
                            );
                        }
                    }
                }
            }
        }
    }

    let (due_op, label_row, snapshot_for_restore) = {
        let Ok(mut st) = STATE.lock() else { return };

        if st.committed_naked && !st.post_exit_checks.is_empty() {
            if let Some(pos) = st.post_exit_checks.iter().position(|&t| now_ms >= t) {
                st.post_exit_checks.remove(pos);
                st.queue.push_back(PendingOp::StripAll { retries: 0, run_after_ms: now_ms, label: "post-exit" });
            }
        }

        let enforce_in_wardrobe =
            st.committed_naked && in_wardrobe && (on_body_tab || (cur_tab == 0 && !st.hovering_native_outfit));
        if enforce_in_wardrobe && st.queue.is_empty() && now_ms.saturating_sub(st.last_watchdog_ms) >= 180 {
            st.last_watchdog_ms = now_ms;
            let targets = target_peds_for_player();
            let any_clothed = targets.iter().any(|&(ped, _)| worn(ped).iter().any(|p| FULL_NAKED_STRIP.contains(&p.slot)));
            if any_clothed {
                match correction_action(st.last_correction, now_ms) {
                    Correction::Wait => return,
                    Correction::Yield => {
                        drop(st);
                        tracing::warn!("vi_body [naked]: outfit returned after correction, stopping watchdog");
                        on_other_clothing_selected();
                        return;
                    }
                    Correction::Apply => st.last_correction = Some(now_ms),
                }
                st.queue.push_back(PendingOp::StripAll {
                    retries: 0,
                    run_after_ms: now_ms,
                    label: if on_body_tab { "body-tab-watchdog" } else { "outfits-watchdog" },
                });
            }
        }

        let op = match st.queue.front().copied() {
            Some(PendingOp::StripAll { run_after_ms, .. }) if now_ms >= run_after_ms => st.queue.pop_front(),
            Some(PendingOp::RestoreSnapshot { run_after_ms, .. }) if now_ms >= run_after_ms => st.queue.pop_front(),
            _ => None,
        };
        let snap = if matches!(op, Some(PendingOp::RestoreSnapshot { .. })) { Some(st.pre_preview_worn.clone()) } else { None };
        let lbl_row = if st.need_label_refresh && in_wardrobe && cur_tab == 0 {
            st.need_label_refresh = false;
            st.live_row
        } else {
            None
        };
        (op, lbl_row, snap)
    };

    if due_op.is_none() && label_row.is_none() {
        return;
    }
    if script() == 0 || !wardrobe_studio::have_natives_unlock() {
        if let Some(op) = due_op {
            if let Ok(mut st) = STATE.lock() {
                st.queue.push_front(op);
            }
        }
        return;
    }

    let mut requeue: Option<PendingOp> = None;
    let mut clear_snapshot = false;

    unsafe {
        let lock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_LOCK);
        let unlock: extern "win64" fn(usize) = std::mem::transmute(b + rva::RVA_UNLOCK);
        lock(b + rva::RVA_NATIVES_LOCK);

        if let Some(row) = label_row {
            wardrobe_studio::set_in_our_refresh(true);
            refresh_naked_row_label_locked(b, row);
            wardrobe_studio::set_in_our_refresh(false);
        }

        match due_op {
            Some(PendingOp::StripAll { retries, label, .. }) => {
                let mut targets = target_peds_for_player();
                if label == "preview" {
                    let player_ped = rva::local_player_ped();
                    if targets.iter().any(|&(p, _)| Some(p) != player_ped) {
                        targets.retain(|&(p, _)| Some(p) != player_ped);
                    }
                }
                let mut busy = false;
                let mut waiting_stream = false;
                let mut applied_peds = 0usize;
                let mut total_steps = 0usize;
                for (ped, slot) in targets {
                    let (steps, need_stream) = build_strip_steps(ped, slot);
                    if need_stream {
                        waiting_stream = true;
                        request_preload_for_ped(ped, slot);
                    }
                    if steps.is_empty() {
                        continue;
                    }
                    match put_pieces_atomic(ped, &steps) {
                        Ok(()) => {
                            applied_peds += 1;
                            total_steps += steps.len();
                        }
                        Err(3) => {
                            busy = true;
                        }
                        Err(code) => {
                            tracing::warn!(
                                "vi_body [naked]: put_pieces_atomic({label}) failed on ped={ped:#x} slot={:?} err={code}",
                                slot
                            );
                        }
                    }
                }
                if applied_peds > 0 {
                    tracing::info!("vi_body [naked]: {label} stripped {total_steps} piece step(s) across {applied_peds} ped(s)");
                }
                if (busy || waiting_stream) && retries < 16 {
                    requeue = Some(PendingOp::StripAll {
                        retries: retries + 1,
                        run_after_ms: now_ms.saturating_add(if busy { 75 } else { 180 }),
                        label,
                    });
                }
            }
            Some(PendingOp::RestoreSnapshot { retries, .. }) => {
                if let Some(ref snap) = snapshot_for_restore {
                    let targets = target_peds_for_player();
                    let mut busy = false;
                    let mut restored = 0usize;
                    for (ped, _) in targets {
                        let cur = worn(ped);
                        let mut steps = Vec::new();
                        for p in snap {
                            if !cur.iter().any(|c| c.item == p.item && c.slot == p.slot) && item_def_exists(p.item) {
                                steps.push(Step {
                                    item: p.item,
                                    variant: if p.variant != 0 { p.variant } else { BASE_VARIANT },
                                    add: true,
                                });
                            }
                        }
                        if steps.is_empty() {
                            continue;
                        }
                        match put_pieces_atomic(ped, &steps) {
                            Ok(()) => restored += 1,
                            Err(3) => busy = true,
                            Err(code) => {
                                tracing::warn!("vi_body [naked]: restore snapshot failed on ped={ped:#x} err={code}");
                            }
                        }
                    }
                    if restored > 0 {
                        tracing::info!(
                            "vi_body [naked]: restored pre-preview outfit ({} piece(s)) on {restored} ped(s)",
                            snap.len()
                        );
                    }
                    if busy && retries < 14 {
                        requeue =
                            Some(PendingOp::RestoreSnapshot { retries: retries + 1, run_after_ms: now_ms.saturating_add(75) });
                    } else {
                        clear_snapshot = true;
                    }
                }
            }
            None => {}
        }

        unlock(b + rva::RVA_NATIVES_LOCK);
    }

    if requeue.is_some() || clear_snapshot {
        if let Ok(mut st) = STATE.lock() {
            if clear_snapshot {
                st.pre_preview_worn.clear();
            }
            if let Some(op) = requeue {
                let allow = match op {
                    PendingOp::StripAll { .. } => st.previewing_naked || st.committed_naked,
                    PendingOp::RestoreSnapshot { .. } => true,
                };
                if allow {
                    st.queue.push_front(op);
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Correction {
    Apply,
    Wait,
    Yield,
}

fn correction_action(last: Option<u64>, now: u64) -> Correction {
    match last.map(|t| now.saturating_sub(t)) {
        Some(0..=449) => Correction::Wait,
        Some(450..=2000) => Correction::Yield,
        _ => Correction::Apply,
    }
}

#[test]
fn obody_rejects_a_partial_native_look_before_submission() {
    let head = WornPiece { item: 0xDA41_B1AE, variant: BASE_VARIANT, slot: crate::body_details::SLOT_HEADS };
    let top = WornPiece { item: 2, variant: 3, slot: 0xB717_4333 };
    let remove = Step { item: top.item, variant: top.variant, add: false };
    let add = Step { item: 4, variant: BASE_VARIANT, add: true };
    let before = [head, top];
    let steps = [remove, add];
    let kept = [head.item, 0];
    let added = [add.item, add.variant];
    assert!(obody_request_complete(&before, &steps, &[kept, added]));
    assert!(!obody_request_complete(&before, &steps, &[added]));
    assert!(!obody_request_complete(&before, &steps, &[kept]));
    assert!(!obody_request_complete(&before, &steps, &[kept, added, [2, 3]]));
    let restore = [Step { add: true, ..remove }];
    assert!(!obody_request_complete(&[head], &restore, &[kept, [2, 0]]));
    assert!(obody_request_complete(&[head], &restore, &[kept, [2, 3]]));
}

#[test]
fn repeated_outfit_restores_stop_the_watchdog() {
    assert_eq!(correction_action(None, 1000), Correction::Apply);
    assert_eq!(correction_action(Some(1000), 1180), Correction::Wait);
    assert_eq!(correction_action(Some(1000), 1550), Correction::Yield);
    assert_eq!(correction_action(Some(1000), 3500), Correction::Apply);
}
