//! The programs and DLLs loaded into this process.

use std::ffi::{CStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr;

use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleA, GetModuleHandleExW, GetProcAddress, LoadLibraryW,
};
use windows_sys::Win32::System::ProcessStatus::K32EnumProcessModules;
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::memory::{read, starts_with};

/// The main program first, then in load order.
pub fn all() -> Vec<HMODULE> {
    let mut modules = vec![ptr::null_mut(); 2048];
    let mut needed = 0;
    let room = size_of_val(modules.as_slice()) as u32;
    if unsafe { K32EnumProcessModules(GetCurrentProcess(), modules.as_mut_ptr(), room, &mut needed) } == 0 {
        return Vec::new();
    }
    modules.truncate(needed as usize / size_of::<HMODULE>());
    modules
}

pub fn find(name: &CStr) -> Option<HMODULE> {
    let module = unsafe { GetModuleHandleA(name.as_ptr().cast()) };
    (!module.is_null()).then_some(module)
}

pub fn load(path: &Path) -> Option<HMODULE> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let module = unsafe { LoadLibraryW(path.as_ptr()) };
    (!module.is_null()).then_some(module)
}

/// Loads a DLL of Windows, even if another one with the same name is in this process.
pub fn load_from_windows(name: &str) -> Option<HMODULE> {
    let mut folder = [0u16; 260];
    let length = unsafe { GetSystemDirectoryW(folder.as_mut_ptr(), folder.len() as u32) } as usize;
    let folder = folder.get(..length).filter(|folder| !folder.is_empty())?;
    load(&PathBuf::from(OsString::from_wide(folder)).join(name))
}

pub fn path(module: HMODULE) -> Option<PathBuf> {
    let mut name = [0u16; 1024];
    let length = unsafe { GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) } as usize;
    (1..name.len()).contains(&length).then(|| OsString::from_wide(&name[..length]).into())
}

/// The file this code is linked into.
pub fn own_path() -> Option<PathBuf> {
    own(GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT).and_then(path)
}

/// Keeps this DLL loaded until the process ends.
pub fn stay_loaded() {
    own(GET_MODULE_HANDLE_EX_FLAG_PIN);
}

fn own(flags: u32) -> Option<HMODULE> {
    let mut module = ptr::null_mut();
    let address = own as *const () as *const u16;
    let found = unsafe { GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | flags, address, &mut module) };
    (found != 0).then_some(module)
}

/// # Safety
/// `T` must be the function pointer type of that export.
pub unsafe fn export<T: Copy>(module: HMODULE, name: &CStr) -> Option<T> {
    const { assert!(size_of::<T>() == size_of::<usize>()) };
    let function = unsafe { GetProcAddress(module, name.as_ptr().cast()) }?;
    Some(unsafe { std::mem::transmute_copy(&function) })
}

/// The slots of `module` with the address of this imported function.
pub fn imports(module: HMODULE, name: &CStr) -> Vec<usize> {
    const NAMED_BY_NUMBER: u64 = 1 << 63;
    let base = module as usize;
    let mut slots = Vec::new();
    let Some(header) = read::<u32>(base + 0x3C) else { return slots };
    let Some(mut library) = read::<u32>(base + header as usize + 144).filter(|table| *table != 0) else { return slots };
    while let Some([names, _, _, _, addresses]) = read::<[u32; 5]>(base + library as usize).filter(|row| row[4] != 0) {
        let functions = (0..).map_while(|at| read::<u64>(base + names as usize + at * 8).filter(|function| *function != 0));
        for (at, function) in functions.enumerate().filter(|_| names != 0) {
            if function & NAMED_BY_NUMBER == 0 && starts_with(base + function as usize + 2, name.to_bytes_with_nul()) {
                slots.push(base + addresses as usize + at * 8);
            }
        }
        library += 20;
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folders;

    #[test]
    fn imports_lead_to_the_function() {
        let kernel = find(c"kernel32.dll").unwrap();
        let function = unsafe { export::<usize>(kernel, c"GetCurrentProcessId") };
        assert!(unsafe { windows_sys::Win32::System::Threading::GetCurrentProcessId() } != 0);
        let slots = imports(all()[0], c"GetCurrentProcessId");
        assert!(!slots.is_empty() && slots.iter().all(|slot| read(*slot) == function));
        assert!(imports(all()[0], c"NoSuchImport").is_empty() && imports(ptr::null_mut(), c"a").is_empty());
    }

    #[test]
    fn modules_are_found_by_name_and_address() {
        let kernel = find(c"kernel32.dll").unwrap();
        assert!(all().contains(&kernel));
        assert!(folders::is_named(&path(kernel).unwrap(), "kernel32.dll"));
        assert!(unsafe { export::<usize>(kernel, c"GetTickCount") }.is_some());
        assert!(unsafe { export::<usize>(kernel, c"NoSuchExport") }.is_none());
        assert_eq!(own_path(), std::env::current_exe().ok());
        assert_eq!(all().first().copied().and_then(path), own_path());
        assert_eq!(find(c"not-loaded.dll"), None);
        assert_eq!(load_from_windows("kernel32.dll"), Some(kernel));
        assert_eq!(load_from_windows("not-there.dll"), None);
    }
}
