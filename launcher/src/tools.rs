use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::null;

use serde::Deserialize;
use windows_sys::Win32::Foundation::WAIT_TIMEOUT;
use windows_sys::Win32::System::Threading::{CreateMutexW, WaitForSingleObject};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow};

use crate::download::MIRRORS;
use crate::files;
use crate::host::Host;

/// Tells a new launcher that the old one is about to end.
pub const UPDATED: &str = "--updated";
const CREATE_NEW_CONSOLE: u32 = 0x10;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PRESET_INSTALLER: &str = "VI-Body-Preset-Installer.exe";

const RADIO_EDITOR: &str = "tools/radio-editor.ps1";
const RADIO_FILES: [(&str, &[u8]); 3] = [
    ("Edit-Radio-Stations.cmd", include_bytes!("../../mods/custom-radio/tools/Edit-Radio-Stations.cmd")),
    ("HOW-TO-ADD-MUSIC.txt", include_bytes!("../../mods/custom-radio/tools/HOW-TO-ADD-MUSIC.txt")),
    (RADIO_EDITOR, include_bytes!("../../mods/custom-radio/tools/radio-editor.ps1")),
];

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Place {
    Folder,
    Radio,
    RadioEditor,
    Presets,
    PresetInstaller,
    Github,
    Gitlab,
}

impl Place {
    pub fn address(self) -> Option<String> {
        match self {
            Self::Github => Some(MIRRORS[0].page.into()),
            Self::Gitlab => Some(MIRRORS[1].page.into()),
            _ => None,
        }
    }
}

pub fn show(target: &Path) -> Result<(), String> {
    Command::new("explorer.exe").arg(target).spawn().map(drop).map_err(|e| e.to_string())
}

pub fn open(place: Place, host: &Host) -> Result<(), String> {
    match place {
        Place::Radio => show(&radio_folder(host)?),
        Place::RadioEditor => edit_radio(&radio_folder(host)?),
        Place::Presets => {
            let folder = host.home.join("mods").join("body_studio").join("presets");
            fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            show(&folder)
        }
        Place::PresetInstaller => {
            let installer = host.home.join(PRESET_INSTALLER);
            if !installer.is_file() {
                return Err("error.nothing_installed".into());
            }
            run(Command::new(installer).current_dir(&host.home))
        }
        _ => show(&host.home),
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    command.spawn().map(drop).map_err(|e| e.to_string())
}

/// `cmd` takes away the outer quotes, and without the inner ones it fails at folders like `LARP (1)`.
fn script(path: &Path) -> Command {
    let mut command = Command::new("cmd.exe");
    command.raw_arg(format!("/S /C \"\"{}\"\"", path.display()));
    command
}

pub fn start(host: &Host, name: &str) -> Result<(), String> {
    let path = host.start_path(name);
    let folder = path.parent().unwrap_or(&host.folder);
    if !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) {
        return run(script(&path).current_dir(folder).creation_flags(CREATE_NEW_CONSOLE));
    }
    let mut command = Command::new(&path);
    if host.launcher().as_ref() == Some(&path) {
        command.args(host.plays().then_some("--play"));
    }
    run(command.current_dir(folder))
}

pub fn open_host_launcher(host: &Host) -> Result<(), String> {
    let launcher = host.launcher().ok_or("error.no_start")?;
    run(Command::new(launcher).current_dir(&host.folder))
}

fn radio_folder(host: &Host) -> Result<PathBuf, String> {
    let folder = host.home.join("custom-radios");
    for (name, content) in RADIO_FILES {
        let path = folder.join(name);
        if fs::read(&path).ok().as_deref() != Some(content) {
            files::write_atomic(&path, content)?;
        }
    }
    Ok(folder)
}

fn edit_radio(folder: &Path) -> Result<(), String> {
    let system = std::env::var_os("SystemRoot").map_or_else(|| "C:\\Windows".into(), PathBuf::from);
    run(Command::new(system.join("System32\\WindowsPowerShell\\v1.0\\powershell.exe"))
        .args(["-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass", "-STA", "-File"])
        .arg(folder.join(RADIO_EDITOR))
        .arg("-RadioDir")
        .arg(folder)
        .current_dir(folder)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null()))
}

/// Windows lets a running program be renamed but not overwritten.
pub fn replace_running(current: &Path, fresh: &Path) -> Result<(), String> {
    let old = files::sibling(current, ".old");
    let _ = fs::remove_file(&old);
    files::rename(current, &old).map_err(|_| "error.launcher_folder")?;
    files::rename(fresh, current).map_err(|_| {
        let _ = files::rename(&old, current);
        "error.launcher_folder".into()
    })
}

pub fn remove_old_version() {
    if let Ok(current) = std::env::current_exe() {
        let _ = fs::remove_file(files::sibling(&current, ".old"));
    }
}

/// Whether another launcher is open, whose window then comes to the front. Two would change the same files.
pub fn is_second() -> bool {
    const LONGEST_EXIT: u32 = 10_000;
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let user = std::env::var("LOCALAPPDATA").unwrap_or_default().replace('\\', "/");
    let wait = if std::env::args().any(|arg| arg == UPDATED) { LONGEST_EXIT } else { 0 };
    unsafe {
        let mutex = CreateMutexW(null(), 0, wide(&format!("BBC Continued {user}")).as_ptr());
        if mutex.is_null() || WaitForSingleObject(mutex, wait) != WAIT_TIMEOUT {
            return false;
        }
        let window = FindWindowW(null(), wide("BBC Continued").as_ptr());
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts_start_from_any_folder() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["plain", "LARP (1)", "a & b", "A&B", "it's ^ 100"] {
            let folder = dir.path().join(name);
            fs::create_dir(&folder).unwrap();
            fs::write(folder.join("start.cmd"), "@echo started> \"%~dp0out.txt\"\r\n").unwrap();
            let status = script(&folder.join("start.cmd")).creation_flags(CREATE_NO_WINDOW).status().unwrap();
            assert!(status.success() && folder.join("out.txt").is_file(), "{name}");
        }
    }
}
