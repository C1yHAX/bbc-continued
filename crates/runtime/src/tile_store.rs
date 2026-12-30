//! Own entries in the game's list of tiled textures, from which its menus take their icons.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering, fence};

use crate::detour;
use crate::memory::{is_pointer, read, starts_with};

const STORE_COUNT: usize = 0x0929_CF18;
const STORES: usize = 0x0929_CF20;
const STORE_RECORDS: usize = 0x098D_4B40;
const FORMATS: usize = 0x09C3_E1C8;
const LOCK: usize = 0x001B_2B80;
const UNLOCK: usize = 0x001B_2B90;
const ALLOCATE: usize = 0x04F9_7130;
const DESTROY_STORE: usize = 0x03BD_DC10;
const ENTRY_DESTROY_STORE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];
const NEXT_DESTROY_STORE: &[u8] = &[0x48, 0x8B, 0x51, 0x08];
const MAX_STORES: u32 = 0xFF;
const STORE_SIZE: usize = 0x38;
const PAGE_BITS: usize = 21;

static BASE: AtomicUsize = AtomicUsize::new(0);
static NAME: AtomicU32 = AtomicU32::new(0);
static STORE: AtomicUsize = AtomicUsize::new(0);
static REGISTERING: Mutex<()> = Mutex::new(());
static ORIG_DESTROY_STORE: AtomicUsize = AtomicUsize::new(0);

pub struct Icons<'a> {
    pub ids: &'a [u64],
    /// A record of the game with the same size and format.
    pub template: usize,
    /// Another template for some of the ids.
    pub special: Option<(usize, &'a [u64])>,
}

/// `name` must be different in every DLL.
pub fn install(base: usize, name: u32) -> bool {
    let target = base + DESTROY_STORE;
    let hook = hook_destroy_store as *const () as usize;
    let installed = starts_with(target + ENTRY_DESTROY_STORE.len(), NEXT_DESTROY_STORE)
        && unsafe { detour::install("tile stores", target, ENTRY_DESTROY_STORE, hook, &ORIG_DESTROY_STORE) };
    if installed {
        NAME.store(name, Ordering::Release);
        BASE.store(base, Ordering::Release);
    }
    installed
}

/// The record of `icons.ids[index]`, or 0. Creates the records when they are needed for the first time.
pub fn record_for(icons: &Icons, index: usize) -> usize {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 || index >= icons.ids.len() {
        return 0;
    }
    let is_registered = |store| (0..store_count(base)).rev().any(|at| store_at(base, at) == store);
    let mut store = STORE.load(Ordering::Acquire);
    if store == 0 || !is_registered(store) {
        let _guard = REGISTERING.lock().unwrap_or_else(|e| e.into_inner());
        store = STORE.load(Ordering::Acquire);
        if store == 0 || !is_registered(store) {
            STORE.store(0, Ordering::Release);
            store = match unsafe { register(base, icons) } {
                Ok(store) => store,
                Err(e) => {
                    tracing::warn!("icons not registered: {e}");
                    return 0;
                }
            };
        }
    }
    let records = pointer(store).filter(|_| STORE.load(Ordering::Acquire) == store);
    records.map_or(0, |records| records + index * 8)
}

/// Width and height.
pub fn size_of_record(record: usize) -> Option<(u32, u32)> {
    let base = BASE.load(Ordering::Acquire);
    let format = read::<u64>(record).filter(|_| base != 0)? as usize & 0xFFF;
    let size = read::<u32>(base + FORMATS + format * 0x38 + 0x10)?;
    Some((size & 0xFFFF, size >> 16))
}

unsafe extern "win64" fn hook_destroy_store(store: usize) {
    if store != 0 && STORE.compare_exchange(store, 0, Ordering::AcqRel, Ordering::Acquire).is_ok() {
        // The file belongs to the game's own store.
        unsafe { ((store + 8) as *mut u64).write_volatile(u64::MAX) };
    }
    let original = ORIG_DESTROY_STORE.load(Ordering::Acquire);
    let original: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(original) };
    unsafe { original(store) }
}

fn pointer(at: usize) -> Option<usize> {
    read(at).filter(|address| is_pointer(*address))
}

fn store_count(base: usize) -> u32 {
    read(base + STORE_COUNT).unwrap_or(0).min(MAX_STORES)
}

fn store_at(base: usize, index: u32) -> usize {
    read(base + STORES + index as usize * 8).unwrap_or(0)
}

struct Template {
    record: u64,
    store: u32,
    file: u64,
    page: u64,
}

impl Template {
    fn at(base: usize, address: usize) -> Option<Self> {
        let record = read::<u64>(address)?;
        let store = (record >> 32) as u32 & 0xFF;
        let data = store_at(base, store);
        let offset = address.checked_sub(pointer(data)?).filter(|offset| offset.is_multiple_of(8))?;
        let (word, shift) = page_place(offset / 8);
        let pages = pointer(data + 0x18)?;
        let page = read::<u64>(pages + word * 8).map_or(0, |word| word >> shift & ((1 << PAGE_BITS) - 1));
        Some(Self { record, store, file: read(data + 8)?, page })
    }
}

/// Three pages share a word.
fn page_place(index: usize) -> (usize, usize) {
    (index / 3, index % 3 * PAGE_BITS)
}

/// The same record in our store, without the texture slot that the template has at the moment.
fn unbound(record: u64, store: u32) -> u64 {
    record & 0x0000_FF00_FFFF_FFFF | u64::from(store) << 32
}

unsafe fn register(base: usize, icons: &Icons) -> Result<usize, String> {
    let template = Template::at(base, icons.template).ok_or("unknown template")?;
    let special = icons.special.and_then(|(address, ids)| Some((Template::at(base, address)?, ids)));
    let special = special.filter(|(special, _)| special.store == template.store);

    let allocate: unsafe extern "win64" fn(usize) -> usize = unsafe { std::mem::transmute(base + ALLOCATE) };
    let lock: unsafe extern "win64" fn() = unsafe { std::mem::transmute(base + LOCK) };
    let unlock: unsafe extern "win64" fn() = unsafe { std::mem::transmute(base + UNLOCK) };
    let count = icons.ids.len();
    let page_words = count.div_ceil(3);
    let blocks = [STORE_SIZE, count * 8, count * 8, page_words * 8].map(|size| unsafe { allocate(size) });
    if !blocks.into_iter().all(is_pointer) {
        return Err("the game has no memory left".into());
    }
    let [store, records, ids, pages] = blocks;

    unsafe {
        std::ptr::write_bytes(store as *mut u8, 0, STORE_SIZE);
        std::ptr::write_bytes(pages as *mut u64, 0, page_words);
        lock();
        let index = read(base + STORE_COUNT).unwrap_or(MAX_STORES);
        if index >= MAX_STORES {
            unlock();
            return Err(format!("the game has {index} stores already"));
        }
        for (at, &id) in icons.ids.iter().enumerate() {
            let special = special.as_ref().filter(|(_, ids)| ids.contains(&id));
            let template = special.map_or(&template, |(special, _)| special);
            let (word, shift) = page_place(at);
            ((records + at * 8) as *mut u64).write(unbound(template.record, index));
            ((ids + at * 8) as *mut u64).write(id);
            *((pages + word * 8) as *mut u64) |= template.page << shift;
        }
        (store as *mut usize).write(records);
        ((store + 0x08) as *mut u64).write(template.file);
        ((store + 0x10) as *mut usize).write(ids);
        ((store + 0x18) as *mut usize).write(pages);
        ((store + 0x20) as *mut u32).write(count as u32);
        ((store + 0x24) as *mut u32).write(NAME.load(Ordering::Acquire));
        ((store + 0x30) as *mut u8).write(1);

        ((base + STORE_RECORDS + (index as usize + 1) * 8) as *mut usize).write(records);
        ((base + STORES + index as usize * 8) as *mut usize).write(store);
        fence(Ordering::Release);
        ((base + STORE_COUNT) as *mut u32).write_volatile(index + 1);
        STORE.store(store, Ordering::Release);
        unlock();
        tracing::info!("{count} icons registered as store {index}");
    }
    Ok(store)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_start_without_a_texture_slot() {
        let template = 0xCDEF_AB04_1234_5678;
        let first = unbound(template, 57);
        assert_eq!(first, 0x0000_AB39_1234_5678);
        assert_eq!(unbound(first | 0x4321 << 48, 58), 0x0000_AB3A_1234_5678);
    }

    #[test]
    fn only_our_own_store_loses_its_file() {
        unsafe extern "win64" fn destroy(store: usize) {
            unsafe { (store as *mut u64).write(((store + 8) as *const u64).read()) };
        }
        ORIG_DESTROY_STORE.store(destroy as *const () as usize, Ordering::Release);
        let (mut theirs, mut ours) = ([0u64, 42], [0u64, 42]);
        let store = ours.as_mut_ptr() as usize;
        STORE.store(store, Ordering::Release);
        unsafe { hook_destroy_store(theirs.as_mut_ptr() as usize) };
        assert_eq!((theirs, STORE.load(Ordering::Acquire)), ([42, 42], store));
        unsafe { hook_destroy_store(store) };
        assert_eq!((ours[0], STORE.load(Ordering::Acquire)), (u64::MAX, 0));
    }
}
