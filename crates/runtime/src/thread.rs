//! The game's static data of the current thread.

use std::arch::asm;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use crate::memory::{read, starts_with};

const ID: usize = 0x1454;
const SCRIPT: usize = 0x1470;
const SCRIPT_STATE: usize = 0x1478;

/// Where Windows keeps the list with the static data of a thread, seen from `gs`, and how far that block goes.
const LIST: usize = 0x58;
const BLOCK_END: usize = 0x1800;

static INDEX: AtomicU32 = AtomicU32::new(u32::MAX);
static OWN_LIST: AtomicUsize = AtomicUsize::new(0);

/// `index` is the place of the game in the list of Windows. WingVIn gives the game a list of its own instead.
pub fn init(base: usize, index: u32) {
    INDEX.store(index, Ordering::Release);
    OWN_LIST.store(own_list(base).unwrap_or(0), Ordering::Release);
}

/// The game's code says where it looks: `mov rax, gs:[list]`, `mov rsi, rcx`, `mov rax, [rax]`.
fn own_list(base: usize) -> Option<usize> {
    const CODE: usize = 0x4B52;
    const READ_LIST: [u8; 5] = [0x65, 0x48, 0x8B, 0x04, 0x25];
    const TAKE_FIRST: [u8; 6] = [0x48, 0x89, 0xCE, 0x48, 0x8B, 0x00];
    let (start, end) = (base + CODE, base + CODE + READ_LIST.len() + size_of::<u32>());
    let list = read::<u32>(start + READ_LIST.len())? as usize;
    (list != LIST && list < BLOCK_END && starts_with(start, &READ_LIST) && starts_with(end, &TAKE_FIRST)).then_some(list)
}

fn from_gs(offset: usize) -> usize {
    let value: usize;
    unsafe { asm!("mov {}, gs:[{}]", out(reg) value, in(reg) offset, options(nostack, readonly, preserves_flags)) };
    value
}

/// Where the data is, or 0 if this thread has none.
pub fn block() -> usize {
    let (list, place) = match (OWN_LIST.load(Ordering::Acquire), INDEX.load(Ordering::Acquire)) {
        (0, u32::MAX) => return 0,
        (0, index) => (LIST, index as usize),
        (own, _) => (own, 0),
    };
    read(from_gs(list) + place * 8).unwrap_or(0)
}

/// The script that is running on this thread, or 0.
pub fn script() -> usize {
    read(block() + SCRIPT).unwrap_or(0)
}

/// Its virtual machine, or 0.
pub fn script_state() -> usize {
    read(block() + SCRIPT_STATE).unwrap_or(0)
}

/// Whether this thread owns the game's lock at `lock`.
pub fn holds(lock: usize) -> bool {
    let owner = read::<u64>(lock).map(|state| (state >> 32) as u32);
    owner.is_some_and(|owner| owner != u32::MAX && read(block() + ID) == Some(owner))
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Threading::{TlsAlloc, TlsSetValue};

    use super::*;

    #[test]
    fn the_list_of_the_game_can_be_somewhere_else() {
        let script = 0x1234_5678usize;
        let mut data = vec![0usize; 0x300];
        data[SCRIPT / 8] = script;
        let list = [data.as_ptr() as usize];
        let slot = unsafe { TlsAlloc() };
        let offset = 0x1480 + slot as usize * 8;
        let mut game = vec![0u8; 0x5000];
        let mut code = [0x65, 0x48, 0x8B, 0x04, 0x25, 0x58, 0, 0, 0, 0x48, 0x89, 0xCE, 0x48, 0x8B, 0x00];
        game[0x4B52..][..code.len()].copy_from_slice(&code);
        assert_eq!(own_list(game.as_ptr() as usize), None);
        code[5..9].copy_from_slice(&(offset as u32).to_le_bytes());
        game[0x4B52..][..code.len()].copy_from_slice(&code);
        init(game.as_ptr() as usize, 0);
        assert_eq!(block(), 0);
        assert_ne!(unsafe { TlsSetValue(slot, list.as_ptr().cast()) }, 0);
        assert_eq!((block(), super::script(), script_state()), (list[0], script, 0));
    }
}
