//! Finds the game in this process and starts the mods right before its first instruction.

use std::arch::asm;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use crate::memory::{patch, read, read_bytes, starts_with};
use crate::{modules, seams};

const ENTRY_RVA: usize = 0x056A_1EC8;
const ENTRY: [u8; 14] = [0x48, 0x83, 0xEC, 0x28, 0xE8, 0x0B, 0, 0, 0, 0x48, 0x83, 0xC4, 0x28, 0xE9];
/// Link time of game version 1.0.2.1.
const TIMESTAMP: u32 = 0x6AF7_83D4;
const SMALLEST_IMAGE: u32 = 0x0A00_0000;
const TLS_SLOTS: usize = 128;

/// The mapped game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Title {
    pub base: usize,
    /// Slot of the game's static thread data in each thread's TLS array.
    pub tls_index: u32,
}

impl Title {
    /// Some old starters have BBC Mods built in and must not get them twice.
    pub fn has_built_in_mods(&self) -> bool {
        const SETTINGS_TABS: usize = 0x023A_5590;
        const SLOTS: [(usize, usize); 3] = [(0x062F_6DA8, 0x057E_5680), (0x0658_E8D0, 0x0403_20F0), (0x061B_3240, 0x0235_0EC0)];
        starts_with(self.base + SETTINGS_TABS, &[0xE9])
            && SLOTS.iter().all(|(slot, stock)| read(self.base + slot).is_some_and(|now: usize| now != self.base + stock))
    }
}

/// The game with our jump at its entry point.
struct Armed {
    base: usize,
    entry: [u8; ENTRY.len()],
    /// What the system assigned, read before the starter can change it.
    tls_index: u32,
}

static START: OnceLock<fn(Title)> = OnceLock::new();
static ARMED: Mutex<Option<Armed>> = Mutex::new(None);

/// Calls `start` on the game's main thread, before the game runs. Works from `DllMain`, whether the
/// game is loaded later, is already loaded or is the program itself.
pub fn on_start(start: fn(Title)) {
    if START.set(start).is_err() {
        return;
    }
    modules::stay_loaded();
    if is_the_program() {
        seams::block();
    }
    if !modules::all().into_iter().any(|module| arm(module as usize)) {
        let mut cookie = std::ptr::null_mut();
        unsafe { LdrRegisterDllNotification(0, on_module, std::ptr::null_mut(), &mut cookie) };
    }
}

/// Whether the program of this process is the game itself, as in ports that have converted it.
pub fn is_the_program() -> bool {
    modules::all().first().and_then(|program| Image::at(*program as usize)).is_some_and(|image| image.is_title())
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn LdrRegisterDllNotification(
        flags: u32,
        callback: unsafe extern "system" fn(u32, *const LoadedModule, *mut c_void),
        context: *mut c_void,
        cookie: *mut *mut c_void,
    ) -> i32;
}

#[repr(C)]
struct LoadedModule {
    flags: u32,
    path: *const c_void,
    name: *const c_void,
    base: usize,
    size: u32,
}

unsafe extern "system" fn on_module(reason: u32, module: *const LoadedModule, _: *mut c_void) {
    const LOADED: u32 = 1;
    if reason == LOADED {
        arm(unsafe { (*module).base });
    }
}

/// Lets the game's entry point jump to [`at_entry`], which puts back whatever is there now.
fn arm(base: usize) -> bool {
    let Some(image) = Image::at(base).filter(Image::is_title) else { return false };
    let mut entry = ENTRY;
    let mut jump = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    jump[6..].copy_from_slice(&(at_entry as *const () as u64).to_le_bytes());
    if !read_bytes(base + ENTRY_RVA, &mut entry) || entry == jump {
        return false;
    }
    *ARMED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Armed { base, entry, tls_index: image.tls_index() });
    unsafe { patch(base + ENTRY_RVA, &jump) }.is_ok()
}

unsafe extern "system" fn at_entry(argument: *mut c_void) -> u32 {
    let Armed { base, entry, tls_index } = ARMED.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap();
    unsafe { patch(base + ENTRY_RVA, &entry) }.unwrap();
    let tls_index = match tls_index {
        0 => Image::at(base).and_then(|image| image.find_tls_index()).unwrap_or(0),
        index => index,
    };
    if let Some(start) = START.get() {
        start(Title { base, tls_index });
    }
    let entry: unsafe extern "system" fn(*mut c_void) -> u32 = unsafe { std::mem::transmute(base + ENTRY_RVA) };
    unsafe { entry(argument) }
}

struct Image {
    base: usize,
    size: u32,
    timestamp: u32,
    tls_directory: usize,
}

impl Image {
    fn at(base: usize) -> Option<Self> {
        const DOS: u16 = 0x5A4D;
        const PE: u32 = 0x4550;
        const PE64: u16 = 0x020B;
        let header = base + read::<u32>(base + 0x3C).filter(|offset| *offset < 0x1000)? as usize;
        let is_program = read(base) == Some(DOS) && read(header) == Some(PE) && read(header + 24) == Some(PE64);
        is_program.then_some(())?;
        Some(Self {
            base,
            timestamp: read(header + 8)?,
            size: read(header + 80)?,
            tls_directory: read::<u32>(header + 208)? as usize,
        })
    }

    fn is_title(&self) -> bool {
        let entry = self.base + ENTRY_RVA;
        let is_hooked = || starts_with(entry, &[0xE9]) || starts_with(entry, &[0xFF, 0x25]);
        self.size >= SMALLEST_IMAGE && (starts_with(entry, &ENTRY) || self.timestamp == TIMESTAMP && is_hooked())
    }

    fn tls_index(&self) -> u32 {
        read(self.base + self.tls_directory + 16).and_then(read).unwrap_or(0)
    }

    /// Some starters set the index in the image to 0 although the data is elsewhere. This looks for
    /// the slot whose data looks like the game's.
    fn find_tls_index(&self) -> Option<u32> {
        let start: usize = read(self.base + self.tls_directory)?;
        let end: usize = read(self.base + self.tls_directory + 8)?;
        let mut template = vec![0; end.checked_sub(start).filter(|length| *length < 0x10_0000)?];
        let array: usize;
        unsafe { asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
        let blocks = (0..TLS_SLOTS).map_while(|slot| read(array + slot * 8));
        read_bytes(start, &mut template).then(|| most_similar(&template, blocks))?
    }
}

fn most_similar(template: &[u8], blocks: impl Iterator<Item = usize>) -> Option<u32> {
    let wanted = template.iter().filter(|byte| **byte != 0).count();
    let mut block = vec![0; template.len()];
    let mut best = (0, None);
    for (index, address) in blocks.enumerate() {
        if !read_bytes(address, &mut block) {
            continue;
        }
        let same = template.iter().zip(&block).filter(|(a, b)| **a != 0 && a == b).count();
        if same > best.0 {
            best = (same, Some(index as u32));
        }
    }
    best.1.filter(|_| best.0 * 4 >= wanted * 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_program_is_not_the_game() {
        let base = modules::all()[0] as usize;
        let image = Image::at(base).unwrap();
        assert!(!image.is_title() && !arm(base) && !is_the_program());
        assert!(Image::at(base + 0x1000).is_none() && Image::at(0).is_none());
    }

    #[test]
    fn the_slot_with_the_games_data_is_found() {
        let template = [1, 0, 2, 0, 3, 0, 4, 0];
        let (other, used, short) = ([9u8, 0, 2, 0, 0, 0, 0, 0], [1u8, 7, 2, 7, 3, 7, 5, 7], [0u8; 8]);
        let blocks = [0, other.as_ptr() as usize, short.as_ptr() as usize, used.as_ptr() as usize];
        assert_eq!(most_similar(&template, blocks.into_iter()), Some(3));
        assert_eq!(most_similar(&template, blocks[..3].iter().copied()), None);
        assert_eq!(most_similar(&template, std::iter::empty()), None);
    }
}
