use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use phone_art as phone;
use serde::{Deserialize, Serialize};
use skin_patch as skin;

use crate::host::Host;

/// Optional artwork that goes into the game's own archives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Patch {
    Skin,
    Phone,
}

#[derive(Serialize, Clone, Debug)]
pub struct PatchState {
    pub state: &'static str,
    pub backup: bool,
}

macro_rules! state_name {
    ($patcher:ident, $state:expr) => {
        match $state {
            $patcher::PatchState::NotFound => "missing",
            $patcher::PatchState::Stock => "stock",
            $patcher::PatchState::Patched => "patched",
            $patcher::PatchState::Unknown => "unknown",
        }
    };
}

impl Patch {
    fn archive(self, game: &Path) -> PathBuf {
        match self {
            Self::Skin => skin::resolve_ttpf(game),
            Self::Phone => phone::resolve_ttpf(game),
        }
    }

    fn inspect(self, game: &Path) -> PatchState {
        match self {
            Self::Skin => {
                let found = skin::inspect(game);
                PatchState { state: state_name!(skin, found.state), backup: found.backup_exists }
            }
            Self::Phone => {
                let found = phone::inspect(game);
                PatchState { state: state_name!(phone, found.state), backup: found.backup_exists }
            }
        }
    }

    pub fn apply(self, game: &Path, progress: impl FnMut(&str)) -> Result<(), String> {
        match self {
            Self::Skin => skin::apply_patch_in_place(game, progress).map(drop),
            Self::Phone => phone::apply_patch_in_place(game, progress).map(drop),
        }
    }

    pub fn undo(self, game: &Path, progress: impl FnMut(&str)) -> Result<(), String> {
        match self {
            Self::Skin => skin::restore_original(game, progress).map(drop),
            Self::Phone => phone::restore_original(game, progress).map(drop),
        }
    }
}

type Seen = Option<(PathBuf, u64, SystemTime, PatchState)>;

/// Reading the archives takes a moment, so a result counts until the file changes.
#[derive(Default)]
pub struct PatchCache {
    skin: Mutex<Seen>,
    phone: Mutex<Seen>,
}

impl PatchCache {
    pub fn get(&self, patch: Patch, game: Option<&Path>) -> PatchState {
        let missing = PatchState { state: "missing", backup: false };
        let Some(game) = game else { return missing };
        let archive = patch.archive(game);
        let Some((length, modified)) = fs::metadata(&archive).ok().and_then(|m| Some((m.len(), m.modified().ok()?))) else {
            return missing;
        };
        let mut seen = match patch {
            Patch::Skin => self.skin.lock().unwrap(),
            Patch::Phone => self.phone.lock().unwrap(),
        };
        if let Some((path, l, m, state)) = &*seen
            && (path, *l, *m) == (&archive, length, modified)
        {
            return state.clone();
        }
        let state = patch.inspect(game);
        *seen = Some((archive, length, modified, state.clone()));
        state
    }
}

pub fn is_game_folder(folder: &Path) -> bool {
    skin::resolve_ttpf(folder).is_file()
}

/// The folder chosen here, else the one that the starter knows.
pub fn game_folder(chosen: Option<PathBuf>, host: Option<&Host>) -> Option<PathBuf> {
    let known = host.into_iter().flat_map(Host::games);
    chosen.into_iter().chain(known).find(|folder| is_game_folder(folder))
}
