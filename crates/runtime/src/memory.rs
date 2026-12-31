//! Reading and patching memory of this process without faulting.

use std::io;
use std::mem::MaybeUninit;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

use windows_sys::Win32::System::Diagnostics::Debug::{FlushInstructionCache, ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
    PAGE_GUARD, VirtualProtect, VirtualQuery,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

pub fn is_pointer(address: usize) -> bool {
    (0x1_0000..0x7FFF_FFFF_0000).contains(&address)
}

pub fn read_bytes(address: usize, bytes: &mut [u8]) -> bool {
    let mut count = 0;
    is_pointer(address)
        && unsafe { ReadProcessMemory(GetCurrentProcess(), address as _, bytes.as_mut_ptr().cast(), bytes.len(), &mut count) }
            != 0
        && count == bytes.len()
}

/// `T` must be valid for every bit pattern.
pub fn read<T: Copy>(address: usize) -> Option<T> {
    let mut value = MaybeUninit::<T>::zeroed();
    let bytes = unsafe { std::slice::from_raw_parts_mut(value.as_mut_ptr().cast::<u8>(), size_of::<T>()) };
    read_bytes(address, bytes).then(|| unsafe { value.assume_init() })
}

/// Faster than [`read`], for memory that is known to exist.
///
/// # Safety
/// `address` must be readable if [`is_pointer`] accepts it.
pub unsafe fn peek<T: Copy>(address: usize) -> Option<T> {
    is_pointer(address).then(|| unsafe { (address as *const T).read_unaligned() })
}

/// # Safety
/// `address` must be writable if [`is_pointer`] accepts it.
pub unsafe fn poke<T: Copy>(address: usize, value: T) {
    if is_pointer(address) {
        unsafe { (address as *mut T).write_unaligned(value) };
    }
}

pub fn starts_with(address: usize, expected: &[u8]) -> bool {
    let mut bytes = vec![0; expected.len()];
    !expected.is_empty() && read_bytes(address, &mut bytes) && bytes == expected
}

pub fn is_executable(address: usize) -> bool {
    const CODE: u32 = PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    let mut page: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    is_pointer(address)
        && unsafe { VirtualQuery(address as _, &mut page, size_of_val(&page)) } != 0
        && page.State == MEM_COMMIT
        && page.Protect & CODE != 0
        && page.Protect & PAGE_GUARD == 0
}

/// Writes to code or read-only data and restores the page protection. Other mods may change the
/// protection of the same page at the same time, so the system writes and a failure is tried again.
///
/// # Safety
/// Nothing may execute or read the bytes meanwhile.
pub unsafe fn patch(address: usize, bytes: &[u8]) -> Result<(), String> {
    const TRIES: usize = 1000;
    static WRITING: Mutex<()> = Mutex::new(());
    let _alone = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    for _ in 1..TRIES {
        if unsafe { write(address, bytes) }.is_ok() {
            return Ok(());
        }
        std::thread::yield_now();
    }
    unsafe { write(address, bytes) }.map_err(|e| format!("{address:#x} is not writable: {e}"))
}

/// As [`patch`], but in a single write: running code sees the old or the new word.
///
/// # Safety
/// The code must be valid with either word.
pub unsafe fn patch_word(address: usize, word: u64) -> Result<(), String> {
    if !address.is_multiple_of(align_of::<AtomicU64>()) {
        return Err(format!("{address:#x} is not aligned"));
    }
    unsafe { patch(address, &word.to_le_bytes()) }
}

unsafe fn write(address: usize, bytes: &[u8]) -> io::Result<()> {
    let (process, length, mut protection) = (unsafe { GetCurrentProcess() }, bytes.len(), 0);
    unsafe {
        if VirtualProtect(address as _, length, PAGE_EXECUTE_READWRITE, &mut protection) == 0 {
            return Err(io::Error::last_os_error());
        }
        let written = WriteProcessMemory(process, address as _, bytes.as_ptr().cast(), length, std::ptr::null_mut());
        let result = if written == 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
        VirtualProtect(address as _, length, protection, &mut protection);
        FlushInstructionCache(process, address as _, length);
        result
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use windows_sys::Win32::System::Memory::{MEM_RESERVE, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc};

    use super::*;

    #[test]
    fn unreadable_memory_is_no_crash() {
        let value = 0x1122_3344u32;
        let address = &raw const value as usize;
        assert_eq!(read::<u32>(address), Some(value));
        assert!(starts_with(address, &[0x44, 0x33]) && !starts_with(address, &[0x33]));
        assert_eq!(read::<u32>(8), None);
        assert_eq!(read::<u32>(0x7FFE_FFFF_0000), None);
    }

    #[test]
    fn a_word_is_exchanged_at_once() {
        let word = AtomicU64::new(1);
        let address = word.as_ptr() as usize;
        assert!(unsafe { patch_word(address, 2) }.is_ok());
        assert_eq!(word.load(Ordering::Acquire), 2);
        assert!(unsafe { patch_word(address + 1, 3) }.is_err());
    }

    #[test]
    fn a_page_can_be_changed_by_several_mods_at_once() {
        const PAGE: usize = 0x1000;
        let page = unsafe { VirtualAlloc(std::ptr::null(), PAGE, MEM_COMMIT | MEM_RESERVE, PAGE_READONLY) } as usize;
        assert_ne!(page, 0);
        std::thread::scope(|scope| {
            for part in 0..4 {
                scope.spawn(move || {
                    for value in 1..=500u64 {
                        unsafe { patch(page + part * 8, &value.to_le_bytes()) }.unwrap();
                    }
                });
            }
            scope.spawn(|| {
                let mut before = 0;
                for protection in [PAGE_READWRITE, PAGE_READONLY].repeat(2000) {
                    assert_ne!(unsafe { VirtualProtect(page as _, PAGE, protection, &mut before) }, 0);
                }
            });
        });
        assert!((0..4).all(|part| read::<u64>(page + part * 8) == Some(500)));
    }
}
