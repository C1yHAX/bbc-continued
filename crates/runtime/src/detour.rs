//! Inline hooks for game functions, also for ones that somebody else has hooked already.

use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, VirtualAlloc};

use crate::memory::{is_executable, patch, read, starts_with};

/// `jmp [rip+0]`, followed by the address.
const JUMP: [u8; 6] = [0xFF, 0x25, 0, 0, 0, 0];
const JUMP_LEN: usize = JUMP.len() + 8;
const NEAR_LEN: usize = 5;
const MAX_ENTRY: usize = 20;
const PAGE: usize = 0x1000;
const REACH: usize = 0x6000_0000;

struct Placed {
    target: usize,
    entry: Vec<u8>,
    /// Where the address of the current hook is stored.
    slot: usize,
    hook: usize,
}

static PLACED: Mutex<Vec<Placed>> = Mutex::new(Vec::new());
static PAGES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

/// Lets the function at `target`, which starts with `entry`, run `hook` instead. `original` receives
/// what the hook has to call to go on.
///
/// # Safety
/// No thread may execute `target` meanwhile, and `hook` must have the same signature.
pub unsafe fn detour(target: usize, entry: &[u8], hook: usize, original: &AtomicUsize) -> Result<(), String> {
    unsafe { detour_rip(target, entry, &[], hook, original) }
}

/// As [`detour`]. False if it failed, which the log then says.
///
/// # Safety
/// As for [`detour`].
pub unsafe fn install(name: &str, target: usize, entry: &[u8], hook: usize, original: &AtomicUsize) -> bool {
    let placed = unsafe { detour(target, entry, hook, original) };
    if let Err(e) = &placed {
        tracing::warn!("{name} not hooked: {e}");
    }
    placed.is_ok()
}

/// As [`detour`]. `rip_relative` lists the offsets of relative addresses in `entry`.
///
/// # Safety
/// As for [`detour`].
pub unsafe fn detour_rip(
    target: usize,
    entry: &[u8],
    rip_relative: &[usize],
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String> {
    if !(NEAR_LEN..=MAX_ENTRY).contains(&entry.len()) || rip_relative.iter().any(|at| at + 4 > entry.len()) {
        return Err(format!("wrong entry description for {target:#x}"));
    }
    let mut placed = PLACED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(ours) = placed.iter_mut().find(|ours| ours.target == target) {
        let known = ours.entry.len().min(entry.len());
        if ours.entry[..known] != entry[..known] {
            return Err(format!("entry bytes differ at {target:#x}"));
        }
        original.store(ours.hook, Ordering::Release);
        unsafe { patch(ours.slot, &hook.to_le_bytes()) }?;
        ours.hook = hook;
        return Ok(());
    }
    let slot = if starts_with(target, entry) {
        unsafe { replace(target, entry, rip_relative, hook, original) }?
    } else {
        let jump = foreign_jump(target).ok_or_else(|| format!("entry bytes differ at {target:#x}"))?;
        unsafe { go_first(jump, hook, original) }?
    };
    placed.push(Placed { target, entry: entry.into(), slot, hook });
    Ok(())
}

/// Whether the function that starts with `entry` is at `target`, hooked or not.
pub fn is_function(target: usize, entry: &[u8]) -> bool {
    starts_with(target, entry) || foreign_jump(target).is_some()
}

/// Lets the `call` at `target`, whose bytes are `old`, call `hook`.
///
/// # Safety
/// As for [`detour`].
pub unsafe fn call_site(target: usize, old: &[u8; 5], hook: usize) -> Result<(), String> {
    if old[0] != 0xE8 || !starts_with(target, old) {
        return Err(format!("call bytes differ at {target:#x}"));
    }
    unsafe { call_near(target, place(target, &absolute_jump(hook))?) }
}

/// Points the `call` at `target` to `function`, which must be in reach as from [`place`].
///
/// # Safety
/// As for [`detour`].
pub unsafe fn call_near(target: usize, function: usize) -> Result<(), String> {
    unsafe { patch(target, &near(0xE8, target, function)?) }
}

/// Copies code to where a near jump from `target` reaches it.
///
/// # Safety
/// `code` must not depend on its address.
pub unsafe fn place(target: usize, code: &[u8]) -> Result<usize, String> {
    let block = reserve(target, code.len())?;
    unsafe { patch(block, code) }?;
    Ok(block)
}

unsafe fn replace(
    target: usize,
    entry: &[u8],
    rip_relative: &[usize],
    hook: usize,
    original: &AtomicUsize,
) -> Result<usize, String> {
    let block = reserve(target, JUMP_LEN + entry.len() + JUMP_LEN)?;
    let copy = block + JUMP_LEN;
    let mut moved = entry.to_vec();
    for &at in rip_relative {
        let field = at..at + 4;
        let old = i32::from_le_bytes(entry[field.clone()].try_into().unwrap());
        let aimed = (target + field.end).wrapping_add_signed(old as isize);
        moved[field.clone()].copy_from_slice(&distance(copy + field.end, aimed)?.to_le_bytes());
    }
    let code = [&absolute_jump(hook)[..], &moved, &absolute_jump(target + entry.len())].concat();
    let mut start = vec![0xCC; entry.len()];
    start[..NEAR_LEN].copy_from_slice(&near(0xE9, target, block)?);
    unsafe {
        patch(block, &code)?;
        original.store(copy, Ordering::Release);
        patch(target, &start)?;
    }
    Ok(block + JUMP.len())
}

/// A jump that somebody else has placed, and where it goes.
#[derive(Debug, PartialEq)]
enum Jump {
    /// The address is stored at `slot`.
    Absolute { slot: usize, next: usize },
    /// `length` bytes at `site` are free for a near jump.
    Near { site: usize, length: usize, next: usize },
}

fn foreign_jump(target: usize) -> Option<Jump> {
    let near_from = |site: usize| read::<i32>(site + 1).map(|far| (site + NEAR_LEN).wrapping_add_signed(far as isize));
    let (jump, next) = match read::<[u8; 2]>(target)? {
        [0xE9, _] => near_from(target).map(|next| (Jump::Near { site: target, length: NEAR_LEN, next }, next))?,
        [0xFF, 0x25] => {
            let far = read::<i32>(target + 2)?;
            let slot = (target + JUMP.len()).wrapping_add_signed(far as isize);
            let next = read(slot)?;
            let jump =
                if far == 0 { Jump::Absolute { slot, next } } else { Jump::Near { site: target, length: JUMP.len(), next } };
            (jump, next)
        }
        [0x48, 0xB8] if starts_with(target + 10, &[0xFF, 0xE0]) => {
            let next = read(target + 2)?;
            (Jump::Absolute { slot: target + 2, next }, next)
        }
        [0xEB, 0xF9] if starts_with(target - NEAR_LEN, &[0xE9]) => {
            let site = target - NEAR_LEN;
            near_from(site).map(|next| (Jump::Near { site, length: NEAR_LEN, next }, next))?
        }
        _ => return None,
    };
    (next != target && is_executable(next)).then_some(jump)
}

unsafe fn go_first(jump: Jump, hook: usize, original: &AtomicUsize) -> Result<usize, String> {
    match jump {
        Jump::Absolute { slot, next } => {
            original.store(next, Ordering::Release);
            unsafe { patch(slot, &hook.to_le_bytes()) }?;
            Ok(slot)
        }
        Jump::Near { site, length, next } => {
            let relay = unsafe { place(site, &absolute_jump(hook)) }?;
            let mut code = vec![0x90; length];
            code[..NEAR_LEN].copy_from_slice(&near(0xE9, site, relay)?);
            original.store(next, Ordering::Release);
            unsafe { patch(site, &code) }?;
            Ok(relay + JUMP.len())
        }
    }
}

fn absolute_jump(to: usize) -> [u8; JUMP_LEN] {
    let mut code = [0; JUMP_LEN];
    code[..JUMP.len()].copy_from_slice(&JUMP);
    code[JUMP.len()..].copy_from_slice(&to.to_le_bytes());
    code
}

fn near(opcode: u8, from: usize, to: usize) -> Result<[u8; NEAR_LEN], String> {
    let [a, b, c, d] = distance(from + NEAR_LEN, to)?.to_le_bytes();
    Ok([opcode, a, b, c, d])
}

fn distance(from: usize, to: usize) -> Result<i32, String> {
    i32::try_from(to as i64 - from as i64).map_err(|_| format!("{to:#x} is too far from {from:#x}"))
}

/// Executable memory in reach of a near jump from `target`.
fn reserve(target: usize, length: usize) -> Result<usize, String> {
    let length = length.next_multiple_of(16);
    let mut pages = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((page, used)) = pages.iter_mut().find(|(page, used)| page.abs_diff(target) <= REACH && used + length <= PAGE) {
        *used += length;
        return Ok(*page + *used - length);
    }
    let page = allocate(target).ok_or_else(|| format!("no free memory near {target:#x}"))?;
    pages.push((page, length));
    Ok(page)
}

fn allocate(target: usize) -> Option<usize> {
    const STEP: usize = 0x1_0000;
    let above = target.next_multiple_of(STEP);
    (0..REACH / STEP)
        .flat_map(|n| [target.checked_sub((n + 1) * STEP), above.checked_add(n * STEP)])
        .flatten()
        .map(|address| unsafe { VirtualAlloc(address as *const c_void, PAGE, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READ) })
        .find(|page| *page != ptr::null_mut())
        .map(|page| page as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::PAGE_EXECUTE_READWRITE;

    type Function = extern "win64" fn(u32) -> u32;

    static ORIGINAL: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

    /// `lea eax, [rcx+1]; nop; nop; ret`
    const PLUS_ONE: [u8; 6] = [0x8D, 0x41, 0x01, 0x90, 0x90, 0xC3];

    fn code(bytes: &[u8]) -> usize {
        let page = unsafe { VirtualAlloc(ptr::null(), PAGE, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as usize;
        assert_ne!(page, 0);
        let start = page + 64;
        unsafe { patch(start, bytes) }.unwrap();
        start
    }

    fn call(address: usize, value: u32) -> u32 {
        let function: Function = unsafe { std::mem::transmute(address) };
        function(value)
    }

    fn next<const N: usize>(value: u32) -> u32 {
        call(ORIGINAL[N].load(Ordering::Acquire), value)
    }

    extern "win64" fn times_ten<const N: usize>(value: u32) -> u32 {
        next::<N>(value) * 10
    }

    extern "win64" fn plus_hundred<const N: usize>(value: u32) -> u32 {
        next::<N>(value) + 100
    }

    extern "win64" fn ninety(_: u32) -> u32 {
        90
    }

    fn address(function: Function) -> usize {
        function as usize
    }

    #[test]
    fn two_hooks_on_one_function_run_in_order() {
        let target = code(&PLUS_ONE);
        static SECOND: AtomicUsize = AtomicUsize::new(0);
        extern "win64" fn second(value: u32) -> u32 {
            call(SECOND.load(Ordering::Acquire), value) + 5
        }
        unsafe {
            detour(target, &PLUS_ONE[..5], address(times_ten::<0>), &ORIGINAL[0]).unwrap();
            assert_eq!(call(target, 1), 20);
            detour(target, &PLUS_ONE[..5], address(second), &SECOND).unwrap();
        }
        assert_eq!(call(target, 1), 25);
        assert!(unsafe { detour(target, &[0x90; 5], address(second), &SECOND) }.is_err());
    }

    #[test]
    fn hooks_of_others_stay_active() {
        let other = code(&[0x8D, 0x41, 0x07, 0xC3]);
        let far = other.to_le_bytes();
        let near_jump = [&[0xE9][..], &(64i32 - 5).to_le_bytes(), &[0; 59], &[0xFF, 0x25, 0, 0, 0, 0], &far].concat();
        let stored = [&[0xFF, 0x25, 0, 0, 0, 0][..], &far].concat();
        let elsewhere = [&[0xFF, 0x25, 10, 0, 0, 0][..], &[0; 10], &far].concat();
        let register = [&[0x48, 0xB8][..], &far, &[0xFF, 0xE0]].concat();
        for jump in [near_jump, stored, elsewhere, register] {
            let target = code(&jump);
            assert_eq!(call(target, 1), 8);
            unsafe { detour(target, &PLUS_ONE[..5], address(plus_hundred::<1>), &ORIGINAL[1]) }.unwrap();
            assert_eq!(call(target, 1), 108, "{jump:02x?}");
            assert!(is_function(target, &PLUS_ONE));
        }
    }

    #[test]
    fn hot_patched_functions_are_followed() {
        let other = code(&[0x8D, 0x41, 0x07, 0xC3]);
        let page = code(&[0; 32]);
        let target = page + 5;
        let relay = page + 16;
        unsafe {
            patch(relay, &absolute_jump(other)).unwrap();
            patch(page, &near(0xE9, page, relay).unwrap()).unwrap();
            patch(target, &[0xEB, 0xF9]).unwrap();
            detour(target, &PLUS_ONE[..5], address(plus_hundred::<2>), &ORIGINAL[2]).unwrap();
        }
        assert_eq!(call(target, 1), 108);
    }

    #[test]
    fn relative_addresses_are_moved_along() {
        // mov eax, [rip+4]; add eax, ecx; ret; the number
        let target = code(&[0x8B, 0x05, 0x03, 0, 0, 0, 0x01, 0xC8, 0xC3, 30, 0, 0, 0]);
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        extern "win64" fn doubled(value: u32) -> u32 {
            call(NEXT.load(Ordering::Acquire), value) * 2
        }
        assert_eq!(call(target, 2), 32);
        unsafe { detour_rip(target, &[0x8B, 0x05, 0x03, 0, 0, 0], &[2], address(doubled), &NEXT) }.unwrap();
        assert_eq!(call(target, 2), 64);
    }

    #[test]
    fn unknown_code_is_left_alone() {
        let garbage = [0x31, 0xC0, 0x40, 0x90, 0x90, 0xC3];
        let target = code(&garbage);
        let original = AtomicUsize::new(0);
        assert!(unsafe { detour(target, &PLUS_ONE[..5], address(ninety), &original) }.is_err());
        assert!(unsafe { detour(target, &garbage[..3], address(ninety), &original) }.is_err());
        assert!(starts_with(target, &garbage) && original.load(Ordering::Acquire) == 0);
        assert!(is_function(target, &garbage) && !is_function(target, &PLUS_ONE));
        let nowhere = code(&[0xFF, 0x25, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        assert!(unsafe { detour(nowhere, &PLUS_ONE[..5], address(ninety), &original) }.is_err());
    }

    #[test]
    fn calls_are_redirected() {
        // sub rsp, 28h; call +5; add rsp, 28h; ret; lea eax, [rcx+1]; ret
        let target = code(&[0x48, 0x83, 0xEC, 0x28, 0xE8, 5, 0, 0, 0, 0x48, 0x83, 0xC4, 0x28, 0xC3, 0x8D, 0x41, 1, 0xC3]);
        assert_eq!(call(target, 4), 5);
        unsafe {
            assert!(call_site(target + 4, &[0xE8, 6, 0, 0, 0], address(ninety)).is_err());
            call_site(target + 4, &[0xE8, 5, 0, 0, 0], address(ninety)).unwrap();
        }
        assert_eq!(call(target, 4), 90);
    }
}
