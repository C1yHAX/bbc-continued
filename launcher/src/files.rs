use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

pub fn sha256(path: &Path) -> Result<String, String> {
    let fail = |e: io::Error| format!("Could not read {}: {e}", path.display());
    let mut file = fs::File::open(path).map_err(fail)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer).map_err(fail)?;
        if read == 0 {
            return Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect());
        }
        hasher.update(&buffer[..read]);
    }
}

pub fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}

/// Where a file lies that was switched off, here or in the starter.
pub fn switched_off(path: &Path) -> Option<PathBuf> {
    let inside = |folder: &str| path.with_file_name(folder).join(path.file_name().unwrap_or_default());
    let places = [sibling(path, ".disabled"), sibling(path, ".off"), inside("disabled"), inside(".disabled")];
    places.into_iter().find(|place| place.is_file())
}

/// Virus scanners hold freshly written files for a moment, so a failed rename is tried again.
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..5 {
        if fs::rename(from, to).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    fs::rename(from, to)
}

pub fn write_atomic(path: &Path, content: &[u8]) -> Result<(), String> {
    let fail = |e: io::Error| format!("Could not write {}: {e}", path.display());
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(fail)?;
    }
    let temp = sibling(path, ".tmp");
    fs::write(&temp, content).map_err(fail)?;
    rename(&temp, path).map_err(|e| {
        let _ = fs::remove_file(&temp);
        fail(e)
    })
}

pub fn read_text(path: &Path) -> Result<Option<String>, String> {
    text_file::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))
}

/// Rejects names that would leave the folder they are unpacked into.
pub fn safe_relative(name: &str) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for part in Path::new(name).components() {
        match part {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

pub fn key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
