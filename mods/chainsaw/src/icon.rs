use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::detour;
use bbc_runtime::memory::is_pointer;
use bbc_runtime::tile_store::{self, Icons};

use crate::rva::{RVA_ITEM_DEF_DB_PTR, rd};

pub const ICON_SIZE: u32 = 256;

pub const CHAINSAW_ICON_ID: u64 = 0xC4A1_5A00_0000_0001;

const FALLBACK_TEMPLATE_ICON_ID: u64 = 0x0C11_7225_2AB5_9C12;

const CHAINSAW_ICON_RGBA: &[u8; (ICON_SIZE * ICON_SIZE * 4) as usize] = include_bytes!("../assets/chainsaw_icon_256.rgba");
const STORE_NAME: u32 = 0xC4A1_5A01;

const RVA_FIND_TILED_TEX: usize = 0x04F6_6960;
const ENTRY_FIND_TILED_TEX: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];

const RVA_LOAD_TILED_IMAGE: usize = 0x0403_7A10;
const ENTRY_LOAD_TILED_IMAGE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x48, 0x89, 0xCF, 0x4C, 0x89, 0xC1];

const RVA_RAW_IMAGE_CREATE: usize = 0x0455_94F0;
const ENTRY_RAW_IMAGE_CREATE: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x48];

const SF_IMAGE_R8G8B8A8: u32 = 1;

static BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_FIND_TILED_TEX: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOAD_TILED_IMAGE: AtomicUsize = AtomicUsize::new(0);
static HOOKS_INSTALLED: AtomicBool = AtomicBool::new(false);
static TEMPLATE_ICON_ID: AtomicU64 = AtomicU64::new(FALLBACK_TEMPLATE_ICON_ID);
static SERVED_LOG_COUNT: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy)]
struct PatchedIconSlot {
    entry_addr: usize,
    orig_primary: u64,
    orig_secondary: u64,
}

static PATCHED_SLOTS: Mutex<Vec<PatchedIconSlot>> = Mutex::new(Vec::new());

pub fn install(base: usize) -> bool {
    BASE.store(base, Ordering::Release);

    if !detour::is_function(base + RVA_RAW_IMAGE_CREATE, ENTRY_RAW_IMAGE_CREATE) {
        tracing::warn!("no icon in the weapon wheel: image function not found");
        return false;
    }
    let (find, load) = (hook_find_tiled_tex as *const () as usize, hook_load_tiled_image as *const () as usize);
    let installed = unsafe {
        detour::install("icon lookup", base + RVA_FIND_TILED_TEX, ENTRY_FIND_TILED_TEX, find, &ORIG_FIND_TILED_TEX)
            && detour::install("icon images", base + RVA_LOAD_TILED_IMAGE, ENTRY_LOAD_TILED_IMAGE, load, &ORIG_LOAD_TILED_IMAGE)
    } && tile_store::install(base, STORE_NAME);
    HOOKS_INSTALLED.store(installed, Ordering::Release);
    installed
}

fn find_item_ui_metadata_entry(db: usize, target_hash: u32) -> Option<usize> {
    if !is_pointer(db) || target_hash == 0 {
        return None;
    }
    let arr = rd::<usize>(db + 0x110)?;
    let count = rd::<u16>(db + 0x118)? as usize;
    if !is_pointer(arr) || count == 0 || count > 65_535 {
        return None;
    }

    let mut lo = 0usize;
    let mut hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let entry = arr + mid * 0x30;
        let key = rd::<u32>(entry)?;
        if key < target_hash {
            lo = mid + 1;
        } else if key > target_hash {
            hi = mid;
        } else {
            return Some(entry);
        }
    }
    None
}

pub fn restore_all_icons() {
    let Ok(mut patched) = PATCHED_SLOTS.lock() else { return };
    for slot in patched.drain(..) {
        if is_pointer(slot.entry_addr) {
            unsafe {
                std::ptr::write_unaligned(slot.entry_addr as *mut u64, slot.orig_primary);
                std::ptr::write_unaligned((slot.entry_addr + 0x08) as *mut u64, slot.orig_secondary);
            }
        }
    }
}

pub fn sync_weapon_icon(enabled: bool, candidate_hashes: &[u32]) -> bool {
    restore_all_icons();
    if !enabled {
        return true;
    }
    if !HOOKS_INSTALLED.load(Ordering::Acquire) {
        return false;
    }
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return false;
    }
    let Some(db) = rd::<usize>(base + RVA_ITEM_DEF_DB_PTR).filter(|&p| is_pointer(p)) else {
        return false;
    };
    let count = rd::<u16>(db + 0x118).unwrap_or(0);
    if count == 0 {
        return false;
    }

    let Ok(mut patched) = PATCHED_SLOTS.lock() else { return false };
    let mut patched_any = false;

    for &item_hash in candidate_hashes {
        if item_hash == 0 {
            continue;
        }
        let Some(entry) = find_item_ui_metadata_entry(db, item_hash) else {
            continue;
        };
        let Some(tex_ptr) = rd::<usize>(entry + 0x20).filter(|&p| is_pointer(p)) else {
            continue;
        };
        let tex_cnt = rd::<u16>(entry + 0x28).unwrap_or(0) as usize;
        if tex_cnt == 0 || tex_cnt > 64 {
            continue;
        }

        for i in 0..tex_cnt {
            let e = tex_ptr + i * 0x18;
            if !is_pointer(e) {
                continue;
            }
            let Some(orig_primary) = rd::<u64>(e) else { continue };
            let Some(orig_secondary) = rd::<u64>(e + 0x08) else { continue };
            if orig_primary == 0 && orig_secondary == 0 {
                continue;
            }
            if orig_primary == CHAINSAW_ICON_ID {
                patched_any = true;
                continue;
            }

            if orig_primary != 0 {
                TEMPLATE_ICON_ID.store(orig_primary, Ordering::Release);
            } else if orig_secondary != 0 {
                TEMPLATE_ICON_ID.store(orig_secondary, Ordering::Release);
            }

            patched.push(PatchedIconSlot { entry_addr: e, orig_primary, orig_secondary });
            unsafe {
                if orig_primary != 0 {
                    std::ptr::write_unaligned(e as *mut u64, CHAINSAW_ICON_ID);
                }
                if orig_secondary != 0 {
                    std::ptr::write_unaligned((e + 0x08) as *mut u64, CHAINSAW_ICON_ID);
                }
            }
            patched_any = true;
            tracing::info!(
                "chainsaw[icon]: bound custom 256x256 icon to item=0x{item_hash:08X} tex[{i}/{tex_cnt}] (orig=0x{orig_primary:016X}/0x{orig_secondary:016X} -> 0x{CHAINSAW_ICON_ID:016X})"
            );
        }
    }

    if !patched_any {
        tracing::warn!(
            "chainsaw[icon]: no g_ItemDefDb+0x110 UI metadata hit for hashes={candidate_hashes:X?} (db_count={count})"
        );
    }
    patched_any
}

unsafe extern "win64" fn hook_find_tiled_tex(tiled_id: u64) -> usize {
    type Orig = unsafe extern "win64" fn(u64) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_FIND_TILED_TEX.load(Ordering::Acquire)) };
    if tiled_id != CHAINSAW_ICON_ID {
        return unsafe { orig(tiled_id) };
    }
    let tpl = TEMPLATE_ICON_ID.load(Ordering::Acquire);
    let tpl_id = if tpl != 0 { tpl } else { FALLBACK_TEMPLATE_ICON_ID };
    let template = unsafe { orig(tpl_id) };
    tile_store::record_for(&Icons { ids: &[CHAINSAW_ICON_ID], template, special: None }, 0)
}

unsafe fn create_scaleform_raw_image(tex_mgr: usize, rgba: &[u8]) -> usize {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return 0;
    }
    type RawImageCreate = unsafe extern "win64" fn(
        format: u32,
        mip_levels: u32,
        size: *const [u32; 2],
        use_flags: u32,
        pheap: usize,
        pupdate_sync: usize,
    ) -> usize;

    let create: RawImageCreate = unsafe { std::mem::transmute(base + RVA_RAW_IMAGE_CREATE) };
    let size = [ICON_SIZE, ICON_SIZE];
    let raw_img = unsafe { create(SF_IMAGE_R8G8B8A8, 1, &size, 0, 0, tex_mgr) };
    if !is_pointer(raw_img) {
        return 0;
    }

    let Some(planes) = rd::<usize>(raw_img + 0x38).filter(|&p| is_pointer(p)) else {
        return 0;
    };
    let w = rd::<u32>(planes).unwrap_or(0);
    let h = rd::<u32>(planes + 4).unwrap_or(0);
    let pitch = rd::<usize>(planes + 8).unwrap_or(0);
    let data_size = rd::<usize>(planes + 0x10).unwrap_or(0);
    let dst_ptr = rd::<usize>(planes + 0x18).unwrap_or(0);

    let row_bytes = (ICON_SIZE as usize) * 4;
    if w != ICON_SIZE || h != ICON_SIZE || pitch < row_bytes || data_size < pitch * (ICON_SIZE as usize) || !is_pointer(dst_ptr) {
        tracing::warn!(
            "chainsaw[icon]: unexpected RawImage plane (w={w}, h={h}, pitch={pitch}, sz={data_size}, ptr={dst_ptr:#x})"
        );
        return 0;
    }

    for y in 0..(ICON_SIZE as usize) {
        let src = unsafe { rgba.as_ptr().add(y * row_bytes) };
        let dst = (dst_ptr + y * pitch) as *mut u8;
        unsafe { std::ptr::copy_nonoverlapping(src, dst, row_bytes) };
    }
    raw_img
}

unsafe extern "win64" fn hook_load_tiled_image(image_creator: usize, info: usize, tiled_id: u64, rect: *const [f32; 4]) -> usize {
    if tiled_id == CHAINSAW_ICON_ID && is_pointer(image_creator) {
        let tex_mgr = rd::<usize>(image_creator + 0x18).unwrap_or(0);
        if is_pointer(tex_mgr) {
            let img = unsafe { create_scaleform_raw_image(tex_mgr, CHAINSAW_ICON_RGBA) };
            if img != 0 {
                if SERVED_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 10 {
                    tracing::info!("chainsaw[icon]: served native 256x256 Chainsaw Scaleform RawImage ({img:#x})");
                }
                return img;
            }
        }
        let tpl = TEMPLATE_ICON_ID.load(Ordering::Acquire);
        if tpl != 0 {
            type Orig = unsafe extern "win64" fn(usize, usize, u64, *const [f32; 4]) -> usize;
            let orig: Orig = unsafe { std::mem::transmute(ORIG_LOAD_TILED_IMAGE.load(Ordering::Acquire)) };
            return unsafe { orig(image_creator, info, tpl, rect) };
        }
    }

    type Orig = unsafe extern "win64" fn(usize, usize, u64, *const [f32; 4]) -> usize;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_LOAD_TILED_IMAGE.load(Ordering::Acquire)) };
    unsafe { orig(image_creator, info, tiled_id, rect) }
}
