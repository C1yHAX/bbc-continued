use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::files;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Config {
    pub folder: Option<PathBuf>,
    pub known: Vec<PathBuf>,
    pub start: Option<String>,
    pub game: Option<PathBuf>,
    pub update_on_start: bool,
}

fn path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join("bbc-continued").join("config.json")
}

impl Config {
    pub fn load() -> Self {
        fs::read_to_string(path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        files::write_atomic(&path(), text.as_bytes())
    }

    pub fn use_folder(&mut self, folder: PathBuf) {
        if self.folder.as_ref() != Some(&folder) {
            self.start = None;
        }
        self.known.retain(|known| known != &folder);
        self.known.insert(0, folder.clone());
        self.known.truncate(8);
        self.folder = Some(folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_default_does_not_start_updates() {
        let saved: Config = serde_json::from_str(r#"{"folder": "C:\\Games", "auto_update": true}"#).unwrap();
        assert!(saved.folder.is_some() && !saved.update_on_start);
    }
}
