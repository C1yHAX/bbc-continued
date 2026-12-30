use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use crate::catalog::{Asset, Catalog, is_newer};
use crate::files;

pub struct Mirror {
    pub page: &'static str,
    files: &'static str,
}

pub const MIRRORS: [Mirror; 2] = [
    Mirror {
        page: "https://github.com/C1yHAX/bbc-continued",
        files: "https://github.com/C1yHAX/bbc-continued/releases/latest/download/",
    },
    Mirror {
        page: "https://gitlab.com/c0d1ngf1eber/bbc-continued",
        files: "https://gitlab.com/c0d1ngf1eber/bbc-continued/-/releases/permalink/latest/downloads/",
    },
];

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("bbc-continued/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// The newest catalog of all mirrors.
pub fn catalog() -> Result<Catalog, String> {
    let mut newest: Option<Catalog> = None;
    for mirror in &MIRRORS {
        let text = agent().get(&format!("{}catalog.json", mirror.files)).call().ok().and_then(|r| r.into_string().ok());
        let Some(catalog) = text.and_then(|text| serde_json::from_str::<Catalog>(&text).ok()) else { continue };
        if newest.as_ref().is_none_or(|known| is_newer(&catalog.version, &known.version)) {
            newest = Some(catalog);
        }
    }
    newest.ok_or_else(|| "error.offline".into())
}

/// Tries one mirror after the other and only keeps a file whose checksum is right.
pub fn asset(asset: &Asset, target: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let mut error = "error.offline".to_owned();
    for mirror in &MIRRORS {
        match fetch(&format!("{}{}", mirror.files, asset.file), target, asset.size, progress) {
            Ok(()) if files::sha256(target)?.eq_ignore_ascii_case(&asset.sha256) => return Ok(()),
            Ok(()) => error = "error.checksum".into(),
            Err(e) => error = e,
        }
        let _ = fs::remove_file(target);
    }
    Err(error)
}

fn fetch(url: &str, target: &Path, size: u64, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let response = agent().get(url).call().map_err(|_| "error.offline")?;
    let total = response.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(size);
    let mut reader = response.into_reader();
    let mut out = fs::File::create(target).map_err(|e| e.to_string())?;
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done = 0;
    loop {
        let read = reader.read(&mut buffer).map_err(|_| "error.offline")?;
        if read == 0 {
            return Ok(());
        }
        out.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
        done += read as u64;
        progress(done, total);
    }
}
