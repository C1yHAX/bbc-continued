//! What the starter's own files tell: where the game is and which keys it uses.

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use bbc_runtime::{folders, modules};

const GAME: &str = "game_scarlett_master.exe";

/// A file beside the starter, above its `bin` or in the current folder.
pub fn file(name: &str) -> Option<PathBuf> {
    homes().into_iter().map(|home| home.join(name)).find(|file| file.is_file())
}

/// The keyboard layout for the emulated controller.
pub fn bindings() -> Option<PathBuf> {
    let named = homes().into_iter().flat_map(|home| starter_settings::paths(&home, "bindings"));
    let in_game = games(0).into_iter().map(|game| game.join("bindings.ini"));
    variables("MNK_BINDINGS").chain(named).chain(in_game).find(|file| file.is_file()).or_else(|| file("bindings.ini"))
}

/// Folders that may hold the game: from the command line, the environment, the loaded game and the settings.
pub fn games(title: usize) -> Vec<PathBuf> {
    let mut games: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).chain(variables("GAME_DIR")).collect();
    games.extend(modules::path(title as _));
    games.extend(homes().iter().flat_map(|home| starter_settings::games(home)));
    games.extend(homes());
    games.into_iter().map(without_program).collect()
}

/// The paths in the environment variables of the starter. Each port has its own word in front of their names.
fn variables(name: &str) -> impl Iterator<Item = PathBuf> + use<'_> {
    let is_wanted = move |own: &OsString| own.to_string_lossy().to_ascii_uppercase().ends_with(name);
    env::vars_os().filter(move |(own, _)| is_wanted(own)).map(|(_, value)| value.into())
}

fn without_program(path: PathBuf) -> PathBuf {
    path.parent().filter(|_| folders::is_named(&path, GAME)).map(Path::to_path_buf).unwrap_or(path)
}

fn homes() -> Vec<PathBuf> {
    let program = folders::program();
    let above = program.as_deref().filter(|folder| folders::is_named(folder, "bin")).and_then(Path::parent);
    let above = above.map(Path::to_path_buf);
    [program.clone(), above, Some(folders::root().into()), env::current_dir().ok()].into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_program_itself_names_its_folder() {
        assert_eq!(without_program(r"D:\Мои игры\Game\GAME_SCARLETT_MASTER.EXE".into()), Path::new(r"D:\Мои игры\Game"));
        assert_eq!(without_program(r"D:\Game".into()), Path::new(r"D:\Game"));
    }
}
