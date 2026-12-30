//! Starts the DLLs in `mods`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::folders::{is_named, root};
use crate::sdk;
use crate::title::Title;
use crate::{modules, sdk::HOST};

type Init = unsafe extern "C" fn(usize, u32);
type IsEnabled = extern "C" fn() -> bool;

const SCRIPT_HOST: [&str; 2] = ["BBCVIHook.dll", "zz_BBCVIFrame.dll"];

/// The DLLs for a starter that loads none itself.
pub fn installed() -> Vec<PathBuf> {
    in_folders(&[root().join("mods"), root().join("bin").join("mods")])
}

/// The DLLs in these folders, sorted by name within each. Of two with the same name the first one counts.
fn in_folders(folders: &[PathBuf]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for folder in folders {
        let mut files: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        files.retain(|file| file.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("dll")) && file.is_file());
        files.sort();
        for file in files {
            if !found.iter().any(|other| same_name(other, &file)) {
                found.push(file);
            }
        }
    }
    found
}

/// The DLLs that the starter itself has loaded from this folder.
pub fn loaded_from(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = modules::all().into_iter().filter_map(modules::path).collect();
    files.retain(|file| file.parent() == Some(folder));
    files.sort();
    files
}

/// Loads the DLLs and calls their `bbc_mod_init`.
pub fn start(files: Vec<PathBuf>, title: Title) {
    let scripts_on = unsafe { sdk::export::<IsEnabled>(c"bbc_sdk_hook_enabled_v1") }.is_some_and(|enabled| enabled());
    for file in files {
        if is_host(&file) || !scripts_on && is_script_host(&file) {
            continue;
        }
        let Some(module) = modules::load(&file) else {
            tracing::warn!("{} not loaded: {}", file.display(), std::io::Error::last_os_error());
            continue;
        };
        if let Some(init) = unsafe { modules::export::<Init>(module, c"bbc_mod_init") } {
            tracing::info!("starting {}", file.display());
            unsafe { init(title.base, title.tls_index) };
        }
    }
}

pub fn is_script_host(file: &Path) -> bool {
    SCRIPT_HOST.iter().any(|name| is_named(file, name))
}

fn is_host(file: &Path) -> bool {
    HOST.to_str().is_ok_and(|name| is_named(file, name))
}

fn same_name(a: &Path, b: &Path) -> bool {
    a.file_name().zip(b.file_name()).is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dlls_are_listed_once_and_in_order() {
        let root = std::env::temp_dir().join(format!("bbc-plugins-{}", std::process::id()));
        let (first, second) = (root.join("mods"), root.join("bin/mods"));
        for (folder, names) in [(&first, ["b.dll", "A.DLL", "note.txt"]), (&second, ["a.dll", "c.dll", "c.dll.disabled"])] {
            fs::create_dir_all(folder).unwrap();
            names.iter().for_each(|name| fs::write(folder.join(name), "").unwrap());
        }
        let found = in_folders(&[first.clone(), second.clone(), root.join("missing")]);
        assert_eq!(found, [first.join("A.DLL"), first.join("b.dll"), second.join("c.dll")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn loaded_dlls_are_found_by_folder() {
        let kernel = modules::path(modules::find(c"kernel32.dll").unwrap()).unwrap();
        assert!(loaded_from(kernel.parent().unwrap()).contains(&kernel));
        assert!(loaded_from(Path::new("C:/nowhere")).is_empty());
        assert!(is_script_host(Path::new("mods/bbcvihook.DLL")) && !is_script_host(&kernel));
        assert!(is_host(Path::new("mods/BBC_mods.dll")));
    }
}
