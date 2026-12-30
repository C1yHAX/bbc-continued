use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::wardrobe_naked::{self, Step, WornPiece};
use crate::wardrobe_studio;
use crate::{rva, state};
use bbc_runtime::clock::ms;
use bbc_runtime::detour;

const GAME_TEXT_START_RVA: usize = 0x0000_1000;
const GAME_TEXT_END_RVA: usize = 0x05F4_1000;

const RVA_SAVE_LOAD_REQ_APPLY_RET: usize = 0x0277_2214;

const RVA_REQ_ATTACH: usize = 0x01AD_8E10;
const ENTRY_REQ_ATTACH: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];

const RVA_REQ_APPLY: usize = 0x0277_82F0;
const ENTRY_REQ_APPLY: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55];

const RVA_REMOVE_ITEM_PED_INV: usize = 0x02F7_FB70;
const ENTRY_REMOVE_ITEM_PED_INV: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38];

const RVA_TAKE_OFF_SLOT_SAFE: usize = 0x02F7_BDC0;
const ENTRY_TAKE_OFF_SLOT_SAFE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30];

const RVA_RM_HEADPHONES: usize = 0x01CF_4740;
const ENTRY_RM_HEADPHONES: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56];

const RVA_REQ_REMOVE: usize = 0x0277_7040;
const ENTRY_REQ_REMOVE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

const RVA_ITEM_DEF: usize = 0x0006_5FB0;

const SHOP_EXIT_GRACE_MS: u64 = 1_500;
const WHEEL_ACTION_GRACE_MS: u64 = 4_500;
const SAVE_CAPTURE_DELAY_MS: u64 = 100;
const SAVE_RESTORE_WINDOW_MS: u64 = 12_000;
const SAVE_RESTORE_MAX_ATTEMPTS: u8 = 3;

#[unsafe(no_mangle)]
static VI_ACC_GUARD_ORIG_REQ_ATTACH: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
static VI_ACC_GUARD_ORIG_REQ_APPLY: AtomicUsize = AtomicUsize::new(0);
static ORIG_REMOVE_ITEM_PED_INV: AtomicUsize = AtomicUsize::new(0);
static ORIG_TAKE_OFF_SLOT_SAFE: AtomicUsize = AtomicUsize::new(0);
static ORIG_RM_HEADPHONES: AtomicUsize = AtomicUsize::new(0);
static ORIG_REQ_REMOVE: AtomicUsize = AtomicUsize::new(0);

static PLAYER_REQS: [AtomicU32; 32] = [const { AtomicU32::new(0) }; 32];
static PLAYER_REQ_CURSOR: AtomicU32 = AtomicU32::new(0);

static LAST_SHOP_UI_MS: AtomicU64 = AtomicU64::new(0);
static LAST_WHEEL_UI_MS: AtomicU64 = AtomicU64::new(0);

static PENDING_SAVE_PED: AtomicUsize = AtomicUsize::new(0);
static PENDING_SAVE_AT_MS: AtomicU64 = AtomicU64::new(0);
static PENDING_SAVE_CAPTURED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, Default)]
struct SaveLoadAccessoryState {
    ped: usize,
    captured_at_ms: u64,
    attempts: u8,
    last_attempt_ms: u64,
    pieces: Vec<WornPiece>,
}

static SAVE_LOAD_STATE: Mutex<SaveLoadAccessoryState> =
    Mutex::new(SaveLoadAccessoryState { ped: 0, captured_at_ms: 0, attempts: 0, last_attempt_ms: 0, pieces: Vec::new() });

unsafe extern "C" {
    fn vi_acc_guard_req_attach_stub();
    fn vi_acc_guard_req_apply_stub();
    fn vi_acc_guard_req_remove_shim();
}

std::arch::global_asm!(
    ".p2align 4",
    ".globl vi_acc_guard_req_attach_stub",
    "vi_acc_guard_req_attach_stub:",
    "push rcx",
    "push rdx",
    "push r8",
    "push r9",
    "push rax",
    "push r10",
    "push r11",
    "sub rsp, 0x60",
    "movups [rsp + 0x20], xmm0",
    "movups [rsp + 0x30], xmm1",
    "movups [rsp + 0x40], xmm2",
    "movups [rsp + 0x50], xmm3",
    "call {on_req_attach}",
    "movups xmm0, [rsp + 0x20]",
    "movups xmm1, [rsp + 0x30]",
    "movups xmm2, [rsp + 0x40]",
    "movups xmm3, [rsp + 0x50]",
    "add rsp, 0x60",
    "pop r11",
    "pop r10",
    "pop rax",
    "pop r9",
    "pop r8",
    "pop rdx",
    "pop rcx",
    "jmp qword ptr [rip + VI_ACC_GUARD_ORIG_REQ_ATTACH]",

    ".p2align 4",
    ".globl vi_acc_guard_req_apply_stub",
    "vi_acc_guard_req_apply_stub:",
    "push rcx",
    "push rdx",
    "push r8",
    "push r9",
    "push rax",
    "push r10",
    "push r11",
    "sub rsp, 0x60",
    "movups [rsp + 0x20], xmm0",
    "movups [rsp + 0x30], xmm1",
    "movups [rsp + 0x40], xmm2",
    "movups [rsp + 0x50], xmm3",
    "mov r8, [rsp + 0x98]",
    "call {on_req_apply}",
    "movups xmm0, [rsp + 0x20]",
    "movups xmm1, [rsp + 0x30]",
    "movups xmm2, [rsp + 0x40]",
    "movups xmm3, [rsp + 0x50]",
    "add rsp, 0x60",
    "pop r11",
    "pop r10",
    "pop rax",
    "pop r9",
    "pop r8",
    "pop rdx",
    "pop rcx",
    "jmp qword ptr [rip + VI_ACC_GUARD_ORIG_REQ_APPLY]",

    ".p2align 4",
    ".globl vi_acc_guard_req_remove_shim",
    "vi_acc_guard_req_remove_shim:",
    "mov r8, [rsp]",
    "jmp {hook_req_remove}",

    on_req_attach = sym on_req_attach_cb,
    on_req_apply = sym on_req_apply_cb,
    hook_req_remove = sym hook_req_remove,
);

#[inline]
pub(crate) fn is_protected_accessory_slot(slot: u32) -> bool {
    matches!(
        slot,
        0xBCC9_A791
            | 0x45A9_7776
            | 0xB2AD_C02D
            | 0xA6AD_4665
            | 0xD49A_5421
            | 0x05CB_9F45
            | 0xAA76_2282
            | 0x9925_C067
            | 0x7505_EF42
            | 0xB8F8_D0AE
            | 0x284F_1925
            | 0xE42F_A6F7
            | 0x7FE8_4E9E
            | 0x7939_AA29
            | 0x2A22_B906
            | 0xEABE_0032
            | 0xC612_EE21
            | 0x5FC2_9285
            | 0x6BC9_3976
            | 0xA6D1_34C6
    )
}

#[inline]
fn is_game_text_caller(ret_addr: usize, base: usize) -> bool {
    base != 0 && ret_addr >= base + GAME_TEXT_START_RVA && ret_addr < base + GAME_TEXT_END_RVA
}

#[inline]
fn is_player_menu_editing_at(
    in_wardrobe: bool,
    active_shop_cat: u32,
    last_shop_ui_ms: u64,
    last_wheel_ui_ms: u64,
    now_ms: u64,
) -> bool {
    if in_wardrobe || active_shop_cat != 0 {
        return true;
    }
    if last_shop_ui_ms != 0 && now_ms.saturating_sub(last_shop_ui_ms) <= SHOP_EXIT_GRACE_MS {
        return true;
    }
    if last_wheel_ui_ms != 0 && now_ms.saturating_sub(last_wheel_ui_ms) <= WHEEL_ACTION_GRACE_MS {
        return true;
    }
    false
}

fn is_player_menu_editing(now_ms: u64) -> bool {
    is_player_menu_editing_at(
        wardrobe_studio::in_wardrobe(),
        wardrobe_studio::active_shop_catalog(),
        LAST_SHOP_UI_MS.load(Ordering::Acquire),
        LAST_WHEEL_UI_MS.load(Ordering::Acquire),
        now_ms,
    )
}

pub(crate) fn note_shop_ui() {
    LAST_SHOP_UI_MS.store(ms(), Ordering::Release);
    clear_save_load_restore("shop_ui");
}

pub(crate) fn note_weapon_wheel_ui() {
    let now = ms();
    let save_at = PENDING_SAVE_AT_MS.load(Ordering::Acquire);
    if save_at != 0 && now.saturating_sub(save_at) < 2_500 {
        return;
    }
    LAST_WHEEL_UI_MS.store(now, Ordering::Release);
    clear_save_load_restore("weapon_wheel_ui");
}

fn clear_save_load_restore(reason: &str) {
    if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
        if !st.pieces.is_empty() {
            tracing::info!("vi_body [acc_guard]: cleared {} save-load accessory restore item(s) ({reason})", st.pieces.len());
            st.pieces.clear();
            st.ped = 0;
        }
    }
}

fn prune_save_load_item(item_hash: u32) {
    if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
        st.pieces.retain(|p| p.item != item_hash);
    }
}

fn record_player_req(req_id: u32) {
    if (req_id as u16) == 0xFFFF {
        return;
    }
    let idx = (PLAYER_REQ_CURSOR.fetch_add(1, Ordering::Relaxed) as usize) & 31;
    PLAYER_REQS[idx].store(req_id.wrapping_add(1), Ordering::Release);
}

fn is_player_req(req_id: u32) -> bool {
    if (req_id as u16) == 0xFFFF {
        return false;
    }
    let want = req_id.wrapping_add(1);
    PLAYER_REQS.iter().any(|a| a.load(Ordering::Acquire) == want)
}

fn resolve_item_slot(item_hash: u32, player_ped: usize) -> Option<u32> {
    if item_hash == 0 {
        return None;
    }
    if player_ped != 0 {
        for p in wardrobe_naked::worn_pieces(player_ped) {
            if p.item == item_hash && p.slot != 0 {
                return Some(p.slot);
            }
        }
    }
    let b = rva::base();
    if b != 0 {
        let f: extern "win64" fn(u32, u32) -> usize = unsafe { std::mem::transmute(b + RVA_ITEM_DEF) };
        let mut def = f(0, item_hash);
        if def == 0 {
            def = f(1, item_hash);
        }
        if rva::is_pointer(def) {
            if let Some(slot) = unsafe { rva::rd::<u32>(def + 0x18) } {
                if slot != 0 {
                    return Some(slot);
                }
            }
        }
    }
    None
}

fn capture_save_loaded_accessories(ped: usize, now_ms: u64, trigger: &str) {
    if PENDING_SAVE_CAPTURED.swap(true, Ordering::AcqRel) {
        return;
    }
    let pieces: Vec<WornPiece> =
        wardrobe_naked::worn_pieces(ped).into_iter().filter(|p| p.item != 0 && is_protected_accessory_slot(p.slot)).collect();
    if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
        st.ped = ped;
        st.captured_at_ms = now_ms;
        st.attempts = 0;
        st.last_attempt_ms = 0;
        st.pieces = pieces.clone();
    }
    if !pieces.is_empty() {
        let list: Vec<String> = pieces.iter().map(|p| format!("{:#010x}:{:#010x}", p.slot, p.item)).collect();
        tracing::info!(
            "vi_body [acc_guard]: captured {} save-loaded accessory piece(s) for ped={:#x} via {trigger}: [{}]",
            pieces.len(),
            ped,
            list.join(", ")
        );
    }
}

extern "win64" fn on_req_attach_cb(ped: usize, req_id: u32) {
    crate::live_preview::attached(ped, req_id);
    if state::is_enabled() && ped != 0 && rva::local_player_ped() == Some(ped) {
        record_player_req(req_id);
    }
}

extern "win64" fn on_req_apply_cb(ped: usize, req_id: u32, ret_addr: usize) {
    crate::live_preview::on_apply(ped, req_id, ret_addr);
    if !state::is_enabled() || ped == 0 || rva::local_player_ped() != Some(ped) {
        return;
    }
    let b = rva::base();
    if b == 0 {
        return;
    }
    let now = ms();
    if ret_addr == b + RVA_SAVE_LOAD_REQ_APPLY_RET {
        PENDING_SAVE_PED.store(ped, Ordering::Release);
        PENDING_SAVE_AT_MS.store(now, Ordering::Release);
        PENDING_SAVE_CAPTURED.store(false, Ordering::Release);
        if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
            st.pieces.clear();
            st.ped = ped;
            st.attempts = 0;
        }
    } else if PENDING_SAVE_PED.load(Ordering::Acquire) == ped
        && !PENDING_SAVE_CAPTURED.load(Ordering::Acquire)
        && is_game_text_caller(ret_addr, b)
    {
        capture_save_loaded_accessories(ped, now, "pre_post_load_script");
    }
}

fn guard_direct_takeoff(ped: usize) -> bool {
    state::is_enabled() && ped != 0 && rva::local_player_ped() == Some(ped) && !is_player_menu_editing(ms())
}

extern "win64" fn hook_remove_item_ped_inv(ped: usize, item_hash: u32, extra: usize) {
    if guard_direct_takeoff(ped) {
        if let Some(slot) = resolve_item_slot(item_hash, ped) {
            if is_protected_accessory_slot(slot) {
                tracing::info!(
                    "vi_body [acc_guard]: blocked auto-remove RemoveItemPedInv ped={ped:#x} item={item_hash:#010x} slot={slot:#010x}"
                );
                return;
            }
        }
    }
    let orig = ORIG_REMOVE_ITEM_PED_INV.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(usize, u32, usize) = unsafe { std::mem::transmute(orig) };
        f(ped, item_hash, extra);
    }
}

extern "win64" fn hook_take_off_slot_safe(ped: usize, slot_hash: u32) {
    if is_protected_accessory_slot(slot_hash) && guard_direct_takeoff(ped) {
        tracing::info!("vi_body [acc_guard]: blocked auto-remove TakeOffSlotSafe ped={ped:#x} slot={slot_hash:#010x}");
        return;
    }
    let orig = ORIG_TAKE_OFF_SLOT_SAFE.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(usize, u32) = unsafe { std::mem::transmute(orig) };
        f(ped, slot_hash);
    }
}

extern "win64" fn hook_rm_headphones(ped: usize, arg2: usize) {
    if guard_direct_takeoff(ped) {
        tracing::info!("vi_body [acc_guard]: blocked auto-remove RemoveHeadphones ped={ped:#x}");
        return;
    }
    let orig = ORIG_RM_HEADPHONES.load(Ordering::Acquire);
    if orig != 0 {
        let f: extern "win64" fn(usize, usize) = unsafe { std::mem::transmute(orig) };
        f(ped, arg2);
    }
}

fn observe_removal(result: u8, ret_addr: usize, base: usize, player_request: impl FnOnce() -> bool, prune: impl FnOnce()) -> u8 {
    if result != 0 && !is_game_text_caller(ret_addr, base) && player_request() {
        prune();
    }
    result
}

extern "win64" fn hook_req_remove(item_hash: u32, req_id: u32, ret_addr: usize) -> u8 {
    let orig = ORIG_REQ_REMOVE.load(Ordering::Acquire);
    if orig == 0 {
        return 0;
    }
    let remove: extern "win64" fn(u32, u32) -> u8 = unsafe { std::mem::transmute(orig) };
    observe_removal(
        remove(item_hash, req_id),
        ret_addr,
        rva::base(),
        || state::is_enabled() && is_player_req(req_id),
        || prune_save_load_item(item_hash),
    )
}

pub(crate) fn tick(now_ms: u64) {
    if !state::is_enabled() {
        PENDING_SAVE_PED.store(0, Ordering::Release);
        PENDING_SAVE_AT_MS.store(0, Ordering::Release);
        clear_save_load_restore("disabled");
        return;
    }
    if is_player_menu_editing(now_ms) {
        clear_save_load_restore("menu_editing");
        return;
    }
    let pend_ped = PENDING_SAVE_PED.load(Ordering::Acquire);
    if pend_ped != 0 && !PENDING_SAVE_CAPTURED.load(Ordering::Acquire) {
        let at = PENDING_SAVE_AT_MS.load(Ordering::Acquire);
        if now_ms.saturating_sub(at) >= SAVE_CAPTURE_DELAY_MS {
            if rva::local_player_ped() == Some(pend_ped) {
                capture_save_loaded_accessories(pend_ped, now_ms, "tick_after_save_load");
            } else {
                PENDING_SAVE_PED.store(0, Ordering::Release);
            }
        }
    }
    if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
        if !st.pieces.is_empty()
            && (now_ms.saturating_sub(st.captured_at_ms) > SAVE_RESTORE_WINDOW_MS || st.attempts >= SAVE_RESTORE_MAX_ATTEMPTS)
        {
            st.pieces.clear();
            st.ped = 0;
        }
    }
}

pub(crate) fn has_pending_post_reload_restore(ped: usize, now_ms: u64) -> bool {
    if !state::is_enabled() || ped == 0 || is_player_menu_editing(now_ms) {
        return false;
    }
    let Ok(st) = SAVE_LOAD_STATE.try_lock() else {
        return false;
    };
    st.ped == ped
        && !st.pieces.is_empty()
        && st.attempts < SAVE_RESTORE_MAX_ATTEMPTS
        && now_ms.saturating_sub(st.captured_at_ms) <= SAVE_RESTORE_WINDOW_MS
        && now_ms.saturating_sub(st.last_attempt_ms) >= 450
}

fn compute_post_reload_restore_steps(saved_pieces: &[WornPiece], cur_worn: &[WornPiece]) -> Vec<Step> {
    let mut out = Vec::new();
    for sp in saved_pieces {
        if sp.item == 0 || !is_protected_accessory_slot(sp.slot) {
            continue;
        }
        let slot_occupied = cur_worn.iter().any(|w| w.slot == sp.slot);
        if !slot_occupied {
            let variant = if sp.variant != 0 { sp.variant } else { wardrobe_naked::BASE_VARIANT };
            out.push(Step { item: sp.item, variant, add: true });
        }
    }
    out
}

pub(crate) fn build_post_reload_restore_steps(ped: usize, cur_worn: &[WornPiece], now_ms: u64) -> Vec<Step> {
    if !has_pending_post_reload_restore(ped, now_ms) {
        return Vec::new();
    }
    let Ok(st) = SAVE_LOAD_STATE.try_lock() else {
        return Vec::new();
    };
    if st.ped != ped || st.pieces.is_empty() {
        return Vec::new();
    }
    let steps = compute_post_reload_restore_steps(&st.pieces, cur_worn);
    if !steps.is_empty() {
        let items: Vec<String> = steps.iter().map(|s| format!("{:#010x}:{:#010x}", s.item, s.variant)).collect();
        tracing::info!(
            "vi_body [acc_guard]: restoring {} save-loaded accessory piece(s) dropped by post-load script: [{}]",
            steps.len(),
            items.join(", ")
        );
    }
    steps
}

pub(crate) fn mark_post_reload_restore_attempted(now_ms: u64) {
    if let Ok(mut st) = SAVE_LOAD_STATE.try_lock() {
        st.attempts = st.attempts.saturating_add(1);
        st.last_attempt_ms = now_ms;
    }
}

type Hook = (&'static str, usize, &'static [u8], usize, &'static AtomicUsize);

fn accessory_hooks() -> [Hook; 6] {
    [
        (
            "REQ_ATTACH",
            RVA_REQ_ATTACH,
            ENTRY_REQ_ATTACH,
            vi_acc_guard_req_attach_stub as *const () as usize,
            &VI_ACC_GUARD_ORIG_REQ_ATTACH,
        ),
        (
            "REQ_APPLY",
            RVA_REQ_APPLY,
            ENTRY_REQ_APPLY,
            vi_acc_guard_req_apply_stub as *const () as usize,
            &VI_ACC_GUARD_ORIG_REQ_APPLY,
        ),
        (
            "RemoveItemPedInv",
            RVA_REMOVE_ITEM_PED_INV,
            ENTRY_REMOVE_ITEM_PED_INV,
            hook_remove_item_ped_inv as *const () as usize,
            &ORIG_REMOVE_ITEM_PED_INV,
        ),
        (
            "TakeOffSlotSafe",
            RVA_TAKE_OFF_SLOT_SAFE,
            ENTRY_TAKE_OFF_SLOT_SAFE,
            hook_take_off_slot_safe as *const () as usize,
            &ORIG_TAKE_OFF_SLOT_SAFE,
        ),
        (
            "RemoveHeadphones",
            RVA_RM_HEADPHONES,
            ENTRY_RM_HEADPHONES,
            hook_rm_headphones as *const () as usize,
            &ORIG_RM_HEADPHONES,
        ),
        ("REQ_REMOVE", RVA_REQ_REMOVE, ENTRY_REQ_REMOVE, vi_acc_guard_req_remove_shim as *const () as usize, &ORIG_REQ_REMOVE),
    ]
}

pub fn install(base: usize) {
    for (name, rva_off, entry, target, orig) in accessory_hooks() {
        unsafe { detour::install(name, base + rva_off, entry, target, orig) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_owns_slot_and_tag_removals() {
        let hooks = accessory_hooks();
        for native in [0x01AD_8AB0, 0x027A_4A80] {
            assert!(!hooks.iter().any(|h| h.1 == native));
        }
        for required in [RVA_REQ_ATTACH, RVA_REQ_APPLY, RVA_REQ_REMOVE] {
            assert_eq!(hooks.iter().filter(|h| h.1 == required).count(), 1);
        }
    }

    #[test]
    fn script_removals_return_the_native_result_without_consulting_the_guard() {
        let base = 0x1_4000_0000;
        for result in [0, 1, 0xff] {
            let observed = observe_removal(
                result,
                base + 0x03E8_F0DB,
                base,
                || panic!("script entered accessory lookup"),
                || panic!("script altered pending restoration"),
            );
            assert_eq!(observed, result);
        }
    }

    #[test]
    fn only_successful_manual_player_removals_cancel_restore() {
        let base = 0x1_4000_0000;
        for (result, player, expected) in [(0, true, false), (1, false, false), (1, true, true)] {
            let mut pruned = false;
            let observed = observe_removal(result, base + 0x0B1A_2974, base, || player, || pruned = true);
            assert_eq!(observed, result);
            assert_eq!(pruned, expected);
        }
    }

    #[test]
    fn protected_accessory_slots_include_earbuds_and_glasses_only() {
        assert!(is_protected_accessory_slot(0xBCC9_A791));
        assert!(is_protected_accessory_slot(0x45A9_7776));
        assert!(is_protected_accessory_slot(0xD49A_5421));
        assert!(is_protected_accessory_slot(0x05CB_9F45));
        assert!(is_protected_accessory_slot(0xAA76_2282));
        assert!(is_protected_accessory_slot(0x284F_1925));
        assert!(is_protected_accessory_slot(0x9925_C067));
        assert!(!is_protected_accessory_slot(0xB717_4333));
        assert!(!is_protected_accessory_slot(0x1D4C_528A));
        assert!(!is_protected_accessory_slot(0xD7C6_BADD));
        assert!(!is_protected_accessory_slot(0x864B_03AE));
        assert!(!is_protected_accessory_slot(0x0F53_3482));
    }

    #[test]
    fn game_text_caller_excludes_mod_dlls() {
        let base = 0x7FF9_6876_0000usize;
        assert!(is_game_text_caller(base + 0x03E8_F0DB, base));
        assert!(is_game_text_caller(base + 0x02F7_BF0F, base));
        assert!(!is_game_text_caller(base + 0x0B1A_2974, base));
        assert!(!is_game_text_caller(0x7FFA_38A7_122F, base));
        assert!(!is_game_text_caller(base + 0x100, base));
    }

    #[test]
    fn menu_editing_respects_wardrobe_and_wheel_grace_windows() {
        assert!(is_player_menu_editing_at(true, 0, 0, 0, 10_000));
        assert!(is_player_menu_editing_at(false, 0x1234, 0, 0, 10_000));
        assert!(is_player_menu_editing_at(false, 0, 9_000, 0, 10_000));
        assert!(!is_player_menu_editing_at(false, 0, 8_000, 0, 10_000));
        assert!(is_player_menu_editing_at(false, 0, 0, 6_000, 10_000));
        assert!(!is_player_menu_editing_at(false, 0, 0, 5_000, 10_000));
        assert!(!is_player_menu_editing_at(false, 0, 0, 0, 10_000));
    }

    #[test]
    fn post_reload_restore_only_readds_missing_accessory_slots() {
        let saved = vec![
            WornPiece { item: 0x946E_C35D, variant: 0x44E2_1C90, slot: 0xBCC9_A791 },
            WornPiece { item: 0x5EEF_21E2, variant: 0x44E2_1C90, slot: 0xD49A_5421 },
            WornPiece { item: 0xF454_BFE1, variant: 0x44E2_1C90, slot: 0x284F_1925 },
        ];
        let cur = vec![
            WornPiece { item: 0xF454_BFE1, variant: 0x44E2_1C90, slot: 0x284F_1925 },
            WornPiece { item: 0x1111_2222, variant: 0x44E2_1C90, slot: 0xD49A_5421 },
        ];
        let steps = compute_post_reload_restore_steps(&saved, &cur);
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].item, 0x946E_C35D);
        assert_eq!(steps[0].variant, 0x44E2_1C90);
        assert!(steps[0].add);
    }
}
