//! Reads text files that the player may have edited, however the editor saved them.

use std::path::Path;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;
use std::{fs, io, thread};

use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION};
use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};

/// For all files together, so that a file that stays locked does not stop the game.
static TRIES_LEFT: AtomicI32 = AtomicI32::new(20);
const PAUSE: Duration = Duration::from_millis(50);

/// `None` if there is no such file. Waits a moment for one that another program holds.
pub fn read(path: &Path) -> io::Result<Option<String>> {
    loop {
        match read_now(path) {
            Err(e) if is_locked(&e) && may_try_again() => thread::sleep(PAUSE),
            result => return result,
        }
    }
}

/// The same without waiting, for reading in the middle of the game.
pub fn read_now(path: &Path) -> io::Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(decode(&bytes))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Virus scanners and editors hold a file for a moment.
fn is_locked(error: &io::Error) -> bool {
    let code = error.raw_os_error().map(|code| code as u32);
    matches!(code, Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION))
}

fn may_try_again() -> bool {
    TRIES_LEFT.fetch_sub(1, Ordering::Relaxed) > 0
}

fn decode(bytes: &[u8]) -> String {
    match bytes {
        [0xff, 0xfe, rest @ ..] => from_utf16(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => from_utf16(rest, u16::from_be_bytes),
        _ => {
            let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
            str::from_utf8(bytes).map_or_else(|_| from_code_page(bytes), str::to_owned)
        }
    }
}

fn from_utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> String {
    let units: Vec<u16> = bytes.chunks_exact(2).map(|pair| unit([pair[0], pair[1]])).collect();
    String::from_utf16_lossy(&units)
}

/// Old editors save in the code page of the system.
fn from_code_page(bytes: &[u8]) -> String {
    let length = bytes.len() as i32;
    let mut units = vec![0; bytes.len()];
    let written = unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), length, units.as_mut_ptr(), length) };
    String::from_utf16_lossy(&units[..written.max(0) as usize])
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::Instant;

    use super::*;

    const TEXT: &str = "; für 你\r\nmod.on = 1\r\n";

    #[test]
    fn reads_what_editors_save() {
        let with_mark = |unit: fn(u16) -> [u8; 2]| [0xfeff].into_iter().chain(TEXT.encode_utf16()).flat_map(unit).collect();
        let files: [Vec<u8>; 4] =
            [TEXT.into(), format!("\u{feff}{TEXT}").into(), with_mark(u16::to_le_bytes), with_mark(u16::to_be_bytes)];
        for bytes in files {
            assert_eq!(decode(&bytes), TEXT);
        }
    }

    #[test]
    fn the_code_page_keeps_every_setting() {
        let text = decode(b"; f\xfcr mich\r\nmod.on = 1\r\nmod.off = 0\r\n");
        assert_eq!(text.lines().skip(1).collect::<Vec<_>>(), ["mod.on = 1", "mod.off = 0"]);
        assert_eq!(decode(b""), "");
    }

    #[test]
    fn waits_for_a_locked_file_but_not_forever() {
        let path = std::env::temp_dir().join(format!("locked-{}.ini", std::process::id()));
        fs::write(&path, TEXT).unwrap();
        let lock = || fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        let held = lock();
        assert!(read_now(&path).is_err());
        let freed = thread::spawn(move || {
            thread::sleep(PAUSE * 3);
            drop(held);
        });
        assert_eq!(read(&path).unwrap().as_deref(), Some(TEXT));
        freed.join().unwrap();

        let held = lock();
        assert!(read(&path).is_err());
        let start = Instant::now();
        assert!(read(&path).is_err());
        assert!(start.elapsed() < PAUSE);
        drop(held);
        assert_eq!(read(&path).unwrap().as_deref(), Some(TEXT));
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_missing_file_is_no_error() {
        assert_eq!(read(Path::new("no/such/file.ini")).unwrap(), None);
        assert!(read(Path::new(".")).is_err());
    }
}
