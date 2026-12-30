//! One log file per DLL in `logs`.

use std::fs::{self, File};
use std::sync::Mutex;

use tracing::Level;

use crate::folders;

/// Sends everything logged through `tracing` to `logs\<name>`, details only with `BBC_LOG=debug`.
pub fn to_file(name: &str) {
    let Some(file) = create(name) else { return };
    let level = std::env::var("BBC_LOG").ok().and_then(|level| level.parse().ok()).unwrap_or(Level::INFO);
    let log = tracing_subscriber::fmt().with_max_level(level).with_ansi(false).with_target(false);
    let _ = log.with_writer(Mutex::new(file)).try_init();
}

pub fn create(name: &str) -> Option<File> {
    let folder = folders::root().join("logs");
    fs::create_dir_all(&folder).ok()?;
    File::create(folder.join(name)).ok()
}
