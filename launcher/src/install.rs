use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::catalog::is_newer;
use crate::host::{Host, LOADER, version_in};
use crate::{files, switches};

const FOLDER: &str = "bbc-continued";
const VERSION_FILE: &str = "VERSION.txt";
const PRESET_INSTALLER: &str = "VI-Body-Preset-Installer.exe";
const PAYLOAD: &str = "bbc_mods.dll";
/// What stands before the version in the main DLL, in BBC Mods and in this pack.
const VERSION_MARKS: [&str; 2] = ["bbc_mods.dll v", "BBC Continued "];
/// Folders in which other versions of the pack keep their DLLs.
const OTHER_PLACES: [&str; 3] = ["", "bin/", "bin/mods/"];
/// The switch for the scenes, which some starters turn on by themselves.
const ADULT: &str = "intimacy.enabled";

/// What the last installation did, so that it can be checked and undone.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Record {
    version: String,
    added: BTreeSet<String>,
    /// Files that were there before and lie in the backup, by the name they had to make room for.
    replaced: BTreeMap<String, String>,
    libraries: BTreeMap<String, String>,
}

impl Record {
    fn path(host: &Host) -> PathBuf {
        host.home.join(FOLDER).join("installed.json")
    }

    fn load(host: &Host) -> Option<Self> {
        serde_json::from_str(&fs::read_to_string(Self::path(host)).ok()?).ok()
    }

    fn save(&self, host: &Host) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        files::write_atomic(&Self::path(host), text.as_bytes())
    }
}

fn backup_of(host: &Host, name: &str) -> PathBuf {
    host.home.join(FOLDER).join("backup").join(name)
}

/// The file itself or the place where it lies while it is switched off.
fn placed(host: &Host, name: &str) -> PathBuf {
    let path = host.home.join(name);
    if path.is_file() { path } else { files::switched_off(&path).unwrap_or(path) }
}

#[derive(Default)]
pub struct Hashes(Mutex<HashMap<PathBuf, (u64, SystemTime, String)>>);

impl Hashes {
    fn get(&self, path: &Path) -> Option<String> {
        let meta = path.metadata().ok()?;
        let (length, modified) = (meta.len(), meta.modified().ok()?);
        let mut known = self.0.lock().unwrap();
        if let Some((l, m, hash)) = known.get(path)
            && (*l, *m) == (length, modified)
        {
            return Some(hash.clone());
        }
        let hash = files::sha256(path).ok()?;
        known.insert(path.into(), (length, modified, hash.clone()));
        Some(hash)
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Missing,
    /// An older version that this launcher did not install.
    Older,
    /// Other files of the pack that this launcher did not install.
    Foreign,
    Damaged,
    Outdated,
    Ready,
}

#[derive(Serialize, Clone, Debug)]
pub struct Installed {
    pub state: State,
    pub version: Option<String>,
}

/// Reads the version of a pack without a record from its main DLL.
fn version_of(payload: &Path) -> Option<String> {
    let bytes = fs::read(payload).ok()?;
    VERSION_MARKS.iter().find_map(|mark| {
        let marked = bytes.windows(mark.len()).enumerate().filter(|(_, part)| *part == mark.as_bytes());
        let mut rests =
            marked.map(|(at, _)| &bytes[at + mark.len()..]).filter(|rest| rest.first().is_some_and(u8::is_ascii_digit));
        rests.find_map(|rest| version_in(&String::from_utf8_lossy(&rest[..rest.len().min(12)])))
    })
}

pub fn inspect(host: &Host, newest: &str, hashes: &Hashes) -> Installed {
    let Some(record) = Record::load(host) else {
        let mut places = ["mods/"].iter().chain(&OTHER_PLACES).map(|folder| host.home.join(folder).join(PAYLOAD));
        let Some(payload) = places.find(|path| path.is_file()) else {
            return Installed { state: State::Missing, version: None };
        };
        let version = version_of(&payload);
        let older = version.as_ref().is_some_and(|version| is_newer(newest, version));
        return Installed { state: if older { State::Older } else { State::Foreign }, version };
    };
    let intact = record.libraries.iter().all(|(name, hash)| hashes.get(&placed(host, name)).as_ref() == Some(hash));
    let state = match (intact, is_newer(newest, &record.version)) {
        (false, _) => State::Damaged,
        (true, true) => State::Outdated,
        (true, false) => State::Ready,
    };
    Installed { state, version: Some(record.version) }
}

struct Step {
    index: usize,
    name: String,
    /// The player's own files: written only if missing and never removed.
    personal: bool,
}

fn version(zip: &mut ZipArchive<fs::File>) -> Result<String, String> {
    let text = zip.by_name(VERSION_FILE).ok().and_then(|entry| io::read_to_string(entry).ok());
    text.map(|text| text.trim().to_owned()).ok_or_else(|| "error.package_wrong".into())
}

fn plan(zip: &mut ZipArchive<fs::File>, host: &Host) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    let mut has_payload = false;
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(|_| "error.package_damaged")?;
        if entry.is_dir() {
            continue;
        }
        let packed = files::key(&files::safe_relative(entry.name()).ok_or("error.package_unsafe")?);
        let Some(name) = host.place(&packed) else { continue };
        has_payload |= name == format!("mods/{PAYLOAD}");
        if !name.contains('/') && name != PRESET_INSTALLER && name != LOADER {
            continue;
        }
        let personal = ["custom-radios/", "mods/body_studio/", "mods/lucia_emotes/"].iter().any(|f| name.starts_with(f));
        if personal && host.home.join(&name).is_file() {
            continue;
        }
        steps.push(Step { index, name, personal });
    }
    if has_payload { Ok(steps) } else { Err("error.package_wrong".into()) }
}

fn is_own_loader(path: &Path) -> bool {
    fs::read(path).is_ok_and(|bytes| bytes.windows(PAYLOAD.len()).any(|w| w == PAYLOAD.as_bytes()))
}

/// Another program may have put its own file in the place of the loader.
fn is_foreign(host: &Host, name: &str) -> bool {
    name.ends_with(LOADER) && !is_own_loader(&host.home.join(name))
}

pub fn install(host: &Host, package: &Path, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let loader = host.bin.join(LOADER);
    if host.needs_loader && loader.is_file() && !is_own_loader(&loader) {
        return Err("error.loader_taken".into());
    }
    let file = fs::File::open(package).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(file).map_err(|_| "error.package_damaged")?;
    let version = version(&mut zip)?;
    let steps = plan(&mut zip, host)?;
    let mut work = Work { host, record: Record::load(host).unwrap_or_default(), written: Vec::new() };
    work.record.libraries.clear();
    let result = steps
        .iter()
        .enumerate()
        .try_for_each(|(n, step)| {
            progress(n as u64, steps.len() as u64);
            work.write(&mut zip, step)
        })
        .and_then(|()| work.clear_others(&steps));
    if let Err(error) = result {
        work.undo();
        return Err(error);
    }
    for (_, previous) in &work.written {
        previous.iter().for_each(|path| drop(fs::remove_file(path)));
    }
    work.record.version = version;
    work.record.save(host)?;
    if switches::read(&host.ini()).contains_key(ADULT) { Ok(()) } else { switches::write(&host.ini(), "Intimacy", ADULT, false) }
}

struct Work<'a> {
    host: &'a Host,
    record: Record,
    /// Each file that changed and where the previous one waits until all is done.
    written: Vec<(PathBuf, Option<PathBuf>)>,
}

impl Work<'_> {
    fn write(&mut self, zip: &mut ZipArchive<fs::File>, step: &Step) -> Result<(), String> {
        let fail = |e: io::Error| format!("{}: {e}", step.name);
        let target = placed(self.host, &step.name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(fail)?;
        }
        let fresh = files::sibling(&target, ".new");
        let mut entry = zip.by_index(step.index).map_err(|_| "error.package_damaged")?;
        fs::File::create(&fresh).and_then(|mut out| io::copy(&mut entry, &mut out)).map_err(fail)?;
        if !target.is_file() {
            self.written.push((target.clone(), None));
            if !step.personal {
                self.record.added.insert(step.name.clone());
            }
        } else if let Err(error) = self.take_away(&step.name, &target) {
            let _ = fs::remove_file(&fresh);
            return Err(error);
        }
        files::rename(&fresh, &target).map_err(fail)?;
        if step.name.ends_with(".dll") {
            self.record.libraries.insert(step.name.clone(), files::sha256(&target)?);
        }
        Ok(())
    }

    /// Moves a file out of the way, and into the backup if it does not come from this launcher.
    fn take_away(&mut self, name: &str, path: &Path) -> Result<(), String> {
        let fail = |e: io::Error| format!("{name}: {e}");
        if !self.record.added.contains(name) && !self.record.replaced.contains_key(name) {
            let old = files::key(path.strip_prefix(&self.host.home).unwrap_or(path));
            let backup = backup_of(self.host, &old);
            fs::create_dir_all(backup.parent().unwrap_or(&self.host.home)).map_err(fail)?;
            fs::copy(path, &backup).map_err(fail)?;
            self.record.replaced.insert(name.into(), old);
        }
        let waiting = files::sibling(path, ".old");
        files::rename(path, &waiting).map_err(|_| "error.file_in_use")?;
        self.written.push((path.into(), Some(waiting)));
        Ok(())
    }

    /// Removes what the new version no longer has, and DLLs of other versions that would be loaded twice.
    fn clear_others(&mut self, steps: &[Step]) -> Result<(), String> {
        let is_new = |name: &String| steps.iter().any(|step| step.name == *name);
        let libraries = steps.iter().filter_map(|step| step.name.strip_prefix("mods/")).filter(|file| file.ends_with(".dll"));
        let twice = libraries.chain([LOADER]).flat_map(|file| OTHER_PLACES.map(|folder| format!("{folder}{file}")));
        let mut names: BTreeSet<String> = twice.chain(self.record.added.iter().cloned()).collect();
        names.retain(|name| !is_new(name) && !is_foreign(self.host, name));
        for name in names {
            let path = placed(self.host, &name);
            if path.is_file() {
                self.take_away(&name, &path)?;
            }
            self.record.added.remove(&name);
        }
        Ok(())
    }

    fn undo(&self) {
        for (target, previous) in self.written.iter().rev() {
            let _ = fs::remove_file(target);
            if let Some(previous) = previous {
                let _ = files::rename(previous, target);
            }
        }
    }
}

/// Puts the folder back to how it was before the first installation. Settings and music stay.
pub fn remove(host: &Host) -> Result<(), String> {
    let record = Record::load(host).ok_or("error.nothing_installed")?;
    for name in record.added.iter().chain(record.replaced.keys()).filter(|name| !is_foreign(host, name)) {
        let name = files::safe_relative(name).ok_or("error.package_unsafe")?;
        let path = host.home.join(&name);
        for path in [Some(path.clone()).filter(|path| path.is_file()), files::switched_off(&path)].into_iter().flatten() {
            fs::remove_file(&path).map_err(|_| "error.file_in_use")?;
        }
        remove_empty_parents(host, &name);
    }
    for name in record.replaced.values() {
        let target = host.home.join(files::safe_relative(name).ok_or("error.package_unsafe")?);
        if target.exists() {
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(backup_of(host, name), target).map_err(|e| format!("{name}: {e}"))?;
    }
    fs::remove_dir_all(host.home.join(FOLDER)).map_err(|e| e.to_string())
}

fn remove_empty_parents(host: &Host, name: &Path) {
    for folder in name.ancestors().skip(1).filter(|f| f.components().count() > 1) {
        if fs::remove_dir(host.home.join(folder)).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use crate::host::tests::{fake, put};

    fn package(dir: &Path, version: &str, content: &str, extra: &[&str]) -> PathBuf {
        let path = dir.join(format!("{content}.zip"));
        let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let files = [
            (VERSION_FILE, version),
            ("older-ports/xinput1_4.dll", "loads bbc_mods.dll"),
            ("mods/bbc_mods.dll", content),
            ("mods/chainsaw.dll", content),
            ("custom-radios/stations.ini", "example"),
            ("README.txt", "notes"),
        ];
        for (name, content) in files.into_iter().chain(extra.iter().map(|name| (*name, content))) {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn text(host: &Host, name: &str) -> Option<String> {
        fs::read_to_string(host.home.join(name)).ok()
    }

    #[test]
    fn installs_updates_and_removes_beside_vise() {
        let dir = tempfile::tempdir().unwrap();
        let files = [
            "vodka-continued.exe",
            "vise_core.dll",
            "xinput1_4.dll",
            "custom-radios/stations.ini",
            "mods/bbc_mods.dll",
            "mods/chainsaw.dll.off",
        ];
        let host = fake(&dir.path().join("game"), &files);
        let hashes = Hashes::default();
        assert_eq!(inspect(&host, "1.0.0", &hashes).state, State::Foreign);

        install(&host, &package(dir.path(), "1.0.0", "one", &["mods/intimacy/packs/a/pack.json"]), &|_, _| {}).unwrap();
        assert_eq!(inspect(&host, "1.0.0", &hashes).state, State::Ready);
        assert_eq!(inspect(&host, "1.0.1", &hashes).state, State::Outdated);
        assert_eq!(text(&host, "mods/bbc_mods.dll").unwrap(), "one");
        assert_eq!(text(&host, "mods/chainsaw.dll.off").unwrap(), "one");
        assert_eq!(text(&host, "xinput1_4.dll").unwrap(), "x");
        assert_eq!(text(&host, "custom-radios/stations.ini").unwrap(), "x");
        assert_eq!(switches::read(&host.ini())[ADULT], false);
        for absent in ["mods/chainsaw.dll", "README.txt", "mods/bbc_mods.dll.old"] {
            assert_eq!(text(&host, absent), None, "{absent}");
        }

        switches::write(&host.ini(), "Intimacy", ADULT, true).unwrap();
        install(&host, &package(dir.path(), "1.1.0", "two", &["mods/new.dll"]), &|_, _| {}).unwrap();
        assert_eq!(
            (text(&host, "mods/bbc_mods.dll").unwrap(), text(&host, "mods/new.dll").unwrap()),
            ("two".into(), "two".into())
        );
        assert_eq!(text(&host, "mods/intimacy/packs/a/pack.json"), None);
        assert_eq!(switches::read(&host.ini())[ADULT], true);
        fs::write(host.home.join("mods/bbc_mods.dll"), "broken").unwrap();
        assert_eq!(inspect(&host, "1.1.0", &hashes).state, State::Damaged);

        fs::rename(host.home.join("mods/chainsaw.dll.off"), host.home.join("mods/chainsaw.dll")).unwrap();
        remove(&host).unwrap();
        assert_eq!(text(&host, "mods/bbc_mods.dll").unwrap(), "x");
        assert_eq!((text(&host, "mods/chainsaw.dll.off").as_deref(), text(&host, "mods/chainsaw.dll")), (Some("x"), None));
        assert!(!host.home.join("mods/new.dll").exists() && !host.home.join(FOLDER).exists());
        assert_eq!(inspect(&host, "1.1.0", &hashes).state, State::Foreign);
    }

    #[test]
    fn packs_of_others_show_their_version() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        let cases = [
            ("(bbc_mods.dll v0.7.87 initializing (base=", "1.0.0", State::Older, Some("0.7.87")),
            ("BBC Continued mods, BBC Continued 1.0.0 (base ", "1.0.1", State::Older, Some("1.0.0")),
            ("BBC Continued 1.0.0 (base ", "1.0.0", State::Foreign, Some("1.0.0")),
            ("bbc_mods.dll", "1.0.0", State::Foreign, None),
        ];
        for (content, newest, state, version) in cases {
            put(dir.path(), &[("mods/bbc_mods.dll", content)]);
            let found = inspect(&host, newest, &Hashes::default());
            assert_eq!((found.state, found.version.as_deref()), (state, version), "{content}");
        }
    }

    #[test]
    fn foreign_loader_is_never_touched() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(&dir.path().join("game"), &["bin/larp.exe", "bin/xinput1_4.dll"]);
        let package = package(dir.path(), "1.0.0", "one", &[]);
        assert_eq!(install(&host, &package, &|_, _| {}).unwrap_err(), "error.loader_taken");
        fs::remove_file(host.bin.join(LOADER)).unwrap();
        install(&host, &package, &|_, _| {}).unwrap();
        assert!(is_own_loader(&host.bin.join(LOADER)));
        fs::write(host.bin.join(LOADER), "from someone else").unwrap();
        remove(&host).unwrap();
        assert_eq!(text(&host, "bin/xinput1_4.dll").unwrap(), "from someone else");
        assert!(!host.home.join("mods/bbc_mods.dll").exists());
    }

    #[test]
    fn files_of_other_versions_are_not_loaded_twice() {
        let dir = tempfile::tempdir().unwrap();
        let old =
            [("bin/xinput1_4.dll", "old, loads bbc_mods.dll"), ("bin/bbc_mods.dll", "old"), ("bin/mods/chainsaw.dll", "old")];
        for (folder, program, loader) in [("old", "x", Some("loads bbc_mods.dll")), ("new", "with LARP_NO_MODS", None)] {
            let home = dir.path().join(folder);
            put(&home, &old);
            put(&home, &[("bin/larp.exe", program), ("bin/mods/other.dll", "x")]);
            let host = Host::find(&home).unwrap();
            assert_eq!(inspect(&host, "1.0.0", &Hashes::default()).state, State::Foreign);
            install(&host, &package(dir.path(), "1.0.0", "one", &[]), &|_, _| {}).unwrap();
            assert_eq!(text(&host, "bin/xinput1_4.dll").as_deref(), loader);
            assert_eq!((text(&host, "bin/bbc_mods.dll"), text(&host, "bin/mods/chainsaw.dll")), (None, None));
            assert_eq!(text(&host, "mods/chainsaw.dll").unwrap(), "one");
            assert_eq!(text(&host, "bin/mods/other.dll").unwrap(), "x");
            remove(&host).unwrap();
            for (name, content) in old {
                assert_eq!(text(&host, name).as_deref(), Some(content), "{name}");
            }
            assert_eq!(text(&host, "mods/chainsaw.dll"), None);
        }
    }
}
