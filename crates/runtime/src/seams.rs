//! Keeps the game's memory off addresses where Vodka's native mode cannot show it to the graphics card.

use std::ops::RangeInclusive;

use windows_sys::Win32::System::Memory::{MEM_RESERVE, PAGE_NOACCESS, VirtualAlloc};

const WINDOW: usize = 2 << 30;
const GAME_MEMORY: RangeInclusive<usize> = 4 << 30..=64 << 30;
const SMALLEST_RANGE: usize = 64 << 10;

/// Streets and buildings stay invisible if the data of the frames lies across a multiple of
/// [`WINDOW`]. This takes the address at each of them, without any memory behind it.
pub fn block() {
    for seam in GAME_MEMORY.step_by(WINDOW) {
        unsafe { VirtualAlloc(seam as _, SMALLEST_RANGE, MEM_RESERVE, PAGE_NOACCESS) };
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Memory::{MEM_FREE, MEMORY_BASIC_INFORMATION, VirtualQuery};

    use super::*;

    #[test]
    fn nothing_new_can_lie_across_a_seam() {
        block();
        for seam in GAME_MEMORY.step_by(WINDOW) {
            let mut range: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
            assert_ne!(unsafe { VirtualQuery(seam as _, &mut range, size_of_val(&range)) }, 0);
            assert_ne!(range.State, MEM_FREE);
            assert!(
                unsafe { VirtualAlloc((seam - SMALLEST_RANGE) as _, 2 * SMALLEST_RANGE, MEM_RESERVE, PAGE_NOACCESS) }.is_null()
            );
        }
    }
}
