//! Hooks that hand the registers of a call to a function before the call goes on.

use std::sync::atomic::{AtomicUsize, Ordering};

use bbc_runtime::{detour, memory};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Regs {
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub flags: u64,
    pub ret: u64,
}

pub type Before = unsafe extern "C" fn(*mut Regs);

/// Runs `before` and goes on at `next`, which are the last eight bytes. With `skippable` it returns
/// to the caller instead if `before` leaves something in `rax`.
fn thunk(before: Before, skippable: bool, next: usize) -> Vec<u8> {
    let mut code = vec![0x9C, 0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53];
    code.extend([0x48, 0x81, 0xEC, 0x88, 0, 0, 0]);
    for x in 0..6u8 {
        code.extend([0xF3, 0x0F, 0x7F, 0x44 | x << 3, 0x24, 0x20 + 0x10 * x]);
    }
    code.extend([0x48, 0x8D, 0x8C, 0x24, 0x88, 0, 0, 0]);
    code.extend([0x48, 0xB8]);
    code.extend((before as usize).to_le_bytes());
    code.extend([0xFF, 0xD0]);
    for x in 0..6u8 {
        code.extend([0xF3, 0x0F, 0x6F, 0x44 | x << 3, 0x24, 0x20 + 0x10 * x]);
    }
    code.extend([0x48, 0x81, 0xC4, 0x88, 0, 0, 0]);
    code.extend([0x41, 0x5B, 0x41, 0x5A, 0x41, 0x59, 0x41, 0x58, 0x5A, 0x59, 0x58, 0x9D]);
    if skippable {
        code.extend([0x48, 0x85, 0xC0, 0x74, 0x01, 0xC3]);
    }
    code.extend([0xFF, 0x25, 0, 0, 0, 0]);
    code.extend(next.to_le_bytes());
    code
}

/// # Safety
/// As for [`detour::detour`].
pub unsafe fn before_function(function: usize, entry: &[u8], before: Before, skippable: bool) -> Result<(), String> {
    let code = thunk(before, skippable, 0);
    let original = AtomicUsize::new(0);
    unsafe {
        let thunk = detour::place(function, &code)?;
        detour::detour(function, entry, thunk, &original)?;
        memory::patch(thunk + code.len() - 8, &original.load(Ordering::Acquire).to_le_bytes())
    }
}

/// # Safety
/// As for [`detour::detour`].
pub unsafe fn before_call(site: usize, function: usize, before: Before, skippable: bool) -> Result<(), String> {
    unsafe { detour::call_near(site, detour::place(site, &thunk(before, skippable, function))?) }
}

pub fn is_call(site: usize, function: usize) -> bool {
    memory::starts_with(site, &[0xE8])
        && memory::read::<i32>(site + 1).is_some_and(|far| (site + 5).wrapping_add_signed(far as isize) == function)
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn before(regs: *mut Regs) {
        let regs = unsafe { &mut *regs };
        regs.rax = u64::from(regs.rcx > 100);
        regs.rcx += 1;
    }

    #[test]
    fn a_call_is_changed_or_skipped() {
        /// `lea eax, [rcx+rcx]; nop; nop; ret`
        static DOUBLE: [u8; 6] = [0x8D, 0x04, 0x09, 0x90, 0x90, 0xC3];
        let near = a_call_is_changed_or_skipped as *const () as usize;
        let function = unsafe { detour::place(near, &DOUBLE) }.unwrap();
        let call: extern "C" fn(u32) -> u32 = unsafe { std::mem::transmute(function) };
        assert_eq!(call(4), 8);
        unsafe { before_function(function, &DOUBLE[..5], before, true) }.unwrap();
        assert_eq!((call(4), call(200)), (10, 1));
    }
}
