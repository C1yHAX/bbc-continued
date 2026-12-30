//! Where the pack keeps its files.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::modules;

/// The folder with `mods.ini`, `logs` and `mods`.
pub fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let beside_program = std::env::current_exe().ok().and_then(|program| program.parent().map(above_bin));
        let own = modules::own_path().and_then(|dll| home_of(&dll));
        choose(own, beside_program)
    })
}

/// The folder `name` with the data of a mod, in `mods` or beside the DLL.
pub fn data(name: &str) -> PathBuf {
    let usual = root().join("mods").join(name);
    let beside_dll = modules::own_path().and_then(|dll| Some(dll.parent()?.join(name)));
    beside_dll.filter(|folder| folder.is_dir() && !usual.is_dir()).unwrap_or(usual)
}

/// The program's own folder.
pub fn program() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

pub fn is_named(path: &Path, name: &str) -> bool {
    path.file_name().is_some_and(|own| own.eq_ignore_ascii_case(name))
}

fn choose(own: Option<PathBuf>, beside_program: Option<PathBuf>) -> PathBuf {
    let has_settings = |folder: &PathBuf| folder.join("mods.ini").is_file();
    match (own, beside_program) {
        (Some(own), Some(program)) if !has_settings(&own) && has_settings(&program) => program,
        (own, program) => own.or(program).unwrap_or_default(),
    }
}

fn home_of(dll: &Path) -> Option<PathBuf> {
    let folder = dll.parent()?;
    let folder = if is_named(folder, "mods") { folder.parent()? } else { folder };
    Some(above_bin(folder))
}

fn above_bin(folder: &Path) -> PathBuf {
    folder.parent().filter(|_| is_named(folder, "bin")).unwrap_or(folder).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_above_mods_and_bin() {
        for dll in ["C:/Game/mods/a.dll", "C:/Game/bin/mods/a.dll", "C:/Game/bin/a.dll", "C:/Game/a.dll", "C:/Game/Mods/a.dll"] {
            assert_eq!(home_of(Path::new(dll)).unwrap(), Path::new("C:/Game"), "{dll}");
        }
    }

    #[test]
    fn existing_settings_win() {
        let folder = std::env::temp_dir().join(format!("bbc-folders-{}", std::process::id()));
        let (own, program) = (folder.join("own"), folder.join("program"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(&program).unwrap();
        let chosen = || choose(Some(own.clone()), Some(program.clone()));
        assert_eq!(chosen(), own);
        std::fs::write(program.join("mods.ini"), "").unwrap();
        assert_eq!(chosen(), program);
        std::fs::write(own.join("mods.ini"), "").unwrap();
        assert_eq!(chosen(), own);
        std::fs::remove_dir_all(folder).unwrap();
        assert_eq!(choose(None, Some(program.clone())), program);
    }
}
