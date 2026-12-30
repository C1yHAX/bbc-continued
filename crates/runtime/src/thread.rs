//! The game's static data of the current thread.

use std::arch::asm;

use crate::memory::read;
use crate::sdk;

const ID: usize = 0x1454;
const SCRIPT: usize = 0x1470;
const SCRIPT_STATE: usize = 0x1478;

/// Where the data is, or 0 if this thread has none.
pub fn block() -> usize {
    let Some(index) = sdk::title_tls_index() else { return 0 };
    let array: usize;
    unsafe { asm!("mov {}, gs:[0x58]", out(reg) array, options(nostack, readonly, preserves_flags)) };
    read(array + index as usize * 8).unwrap_or(0)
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
