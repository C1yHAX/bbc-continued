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
pub const PAYLOAD: &str = "bbc_mods.dll";
/// Endings of files that only exist during an installation.
const FRESH: &str = ".bbc-new";
const PREVIOUS: &str = ".bbc-previous";
/// What stands before the version in the main DLL, in BBC Mods and in this pack.
const VERSION_MARKS: [&str; 2] = ["bbc_mods.dll v", "BBC Continued "];
/// Folders in which other versions of the pack keep their DLLs.
const OTHER_PLACES: [&str; 3] = ["", "bin/", "bin/mods/"];
/// The switch for the scenes, which some starters turn on by themselves.
const ADULT: &str = "intimacy.enabled";

/// What the last installation did, so that it can be checked and undone.
#[derive(Serialize, Deserialize, Default, Clone)]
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
        let Some(payload) = places.find_map(|path| if path.is_file() { Some(path) } else { files::switched_off(&path) }) else {
            return Installed { state: State::Missing, version: None };
        };
        let version = version_of(&payload);
        let older = version.as_ref().is_some_and(|version| is_newer(newest, version));
        return Installed { state: if older { State::Older } else { State::Foreign }, version };
    };
    let is_awake = host.home.join("mods").join(PAYLOAD).is_file();
    let intact = is_awake && record.libraries.iter().all(|(name, hash)| hashes.get(&placed(host, name)).as_ref() == Some(hash));
    let state = match (is_newer(newest, &record.version), intact) {
        (true, _) => State::Outdated,
        (false, true) => State::Ready,
        (false, false) => State::Damaged,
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
    let mut work = Work::new(host);
    let others = work.others(&steps);
    let result = work
        .prepare(&version, &steps, &others)
        .and_then(|()| {
            steps.iter().enumerate().try_for_each(|(n, step)| {
                progress(n as u64, steps.len() as u64);
                work.write(&mut zip, step)
            })
        })
        .and_then(|()| work.clear(&others));
    if let Err(error) = result {
        work.undo();
        return Err(error);
    }
    work.record.save(host)?;
    for (path, _) in &work.written {
        let _ = fs::remove_file(files::sibling(path, PREVIOUS));
    }
    if switches::read(&host.ini()).contains_key(ADULT) { Ok(()) } else { switches::write(&host.ini(), "Intimacy", ADULT, false) }
}

struct Work<'a> {
    host: &'a Host,
    before: Option<Record>,
    record: Record,
    /// Each file that changed and where the previous one waits until all is done.
    written: Vec<(PathBuf, Option<PathBuf>)>,
}

impl<'a> Work<'a> {
    fn new(host: &'a Host) -> Self {
        let before = Record::load(host);
        Self { host, record: before.clone().unwrap_or_default(), before, written: Vec::new() }
    }

    /// What the new version no longer has, and DLLs of other versions that would be loaded twice.
    fn others(&self, steps: &[Step]) -> BTreeSet<String> {
        let libraries = steps.iter().filter_map(|step| step.name.strip_prefix("mods/")).filter(|file| file.ends_with(".dll"));
        let twice = libraries.chain([LOADER]).flat_map(|file| OTHER_PLACES.map(|folder| format!("{folder}{file}")));
        let is_ours = |(name, hash): &(&String, &String)| files::sha256(&placed(self.host, name)).as_ref() == Ok(*hash);
        let own = self.record.libraries.iter().filter(is_ours).map(|(name, _)| name);
        let mut names: BTreeSet<String> = twice.chain(self.record.added.iter().chain(own).cloned()).collect();
        names.retain(|name| steps.iter().all(|step| step.name != *name) && !is_foreign(self.host, name));
        names
    }

    /// Saves the player's files and notes all changes first, so that even an interrupted installation can be undone.
    fn prepare(&mut self, version: &str, steps: &[Step], others: &BTreeSet<String>) -> Result<(), String> {
        let new = steps.iter().filter(|step| !step.personal).map(|step| &step.name);
        for name in new.clone().chain(others) {
            if self.record.added.contains(name) || self.record.replaced.contains_key(name) {
                continue;
            }
            let path = placed(self.host, name);
            if path.is_file() {
                let old = files::key(path.strip_prefix(&self.host.home).unwrap_or(&path));
                let backup = backup_of(self.host, &old);
                let folder = backup.parent().unwrap_or(&self.host.home);
                fs::create_dir_all(folder).and_then(|()| fs::copy(&path, &backup)).map_err(|e| format!("{name}: {e}"))?;
                self.record.replaced.insert(name.clone(), old);
            } else if !others.contains(name) {
                self.record.added.insert(name.clone());
            }
        }
        self.record.version = version.into();
        self.record.libraries = new.filter(|name| name.ends_with(".dll")).map(|name| (name.clone(), String::new())).collect();
        self.record.save(self.host)
    }

    fn write(&mut self, zip: &mut ZipArchive<fs::File>, step: &Step) -> Result<(), String> {
        let fail = |e: io::Error| format!("{}: {e}", step.name);
        let old = placed(self.host, &step.name);
        // The main DLL has no switch in the launcher, so it is always installed switched on.
        let target = if step.name.ends_with(PAYLOAD) { self.host.home.join(&step.name) } else { old.clone() };
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(fail)?;
        }
        let fresh = files::sibling(&target, FRESH);
        let mut entry = zip.by_index(step.index).map_err(|_| "error.package_damaged")?;
        let copied = fs::File::create(&fresh).and_then(|mut out| io::copy(&mut entry, &mut out)).map_err(fail);
        if let Err(error) = copied.and_then(|_| self.set_aside(&old)) {
            let _ = fs::remove_file(&fresh);
            return Err(error);
        }
        if target != old {
            self.written.push((target.clone(), None));
        }
        files::rename(&fresh, &target).map_err(fail)?;
        if step.name.ends_with(".dll") {
            self.record.libraries.insert(step.name.clone(), files::sha256(&target)?);
        }
        Ok(())
    }

    fn set_aside(&mut self, path: &Path) -> Result<(), String> {
        let previous = path.is_file().then(|| files::sibling(path, PREVIOUS));
        if let Some(previous) = &previous {
            files::rename(path, previous).map_err(|_| "error.file_in_use")?;
        }
        self.written.push((path.into(), previous));
        Ok(())
    }

    fn clear(&mut self, others: &BTreeSet<String>) -> Result<(), String> {
        for name in others {
            let path = placed(self.host, name);
            if path.is_file() {
                self.set_aside(&path)?;
            }
            self.record.added.remove(name);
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
        let _ = match &self.before {
            Some(record) => record.save(self.host),
            None => fs::remove_file(Record::path(self.host)).map_err(|e| e.to_string()),
        };
    }
}

/// Puts the folder back to how it was before the first installation. Settings and music stay.
pub fn remove(host: &Host) -> Result<(), String> {
    let record = Record::load(host).ok_or("error.nothing_installed")?;
    let ours = record.added.iter().chain(record.replaced.keys()).filter(|name| !is_foreign(host, name));
    let names: Vec<PathBuf> = ours.map(|name| files::safe_relative(name)).collect::<Option<_>>().ok_or("error.package_unsafe")?;
    for path in names.iter().map(|name| host.home.join(name)) {
        for path in [files::switched_off(&path), Some(path)].into_iter().flatten().filter(|path| path.is_file()) {
            fs::remove_file(&path).map_err(|_| "error.file_in_use")?;
        }
    }
    let folders: BTreeSet<&Path> = names.iter().filter_map(|name| name.parent()).collect();
    folders.into_iter().for_each(|folder| remove_leftovers(&host.home.join(folder)));
    names.iter().for_each(|name| remove_empty_parents(host, name));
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

/// What an interrupted installation did not finish.
fn remove_leftovers(folder: &Path) {
    let places = [folder.to_owned(), folder.join("disabled"), folder.join(".disabled")];
    for entry in places.iter().filter_map(|place| fs::read_dir(place).ok()).flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(FRESH) || name.ends_with(PREVIOUS) {
            let _ = fs::remove_file(entry.path());
        }
    }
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
    fn an_interrupted_installation_keeps_the_players_files() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe", "mods/bbc_mods.dll", "mods/bbc_mods.dll.old"]);
        let package = package(dir.path(), "1.0.0", "one", &["mods/new.dll"]);
        let mut zip = ZipArchive::new(fs::File::open(&package).unwrap()).unwrap();
        let steps = plan(&mut zip, &host).unwrap();
        let mut work = Work::new(&host);
        work.prepare("1.0.0", &steps, &BTreeSet::new()).unwrap();
        for step in &steps[..steps.len() - 1] {
            work.write(&mut zip, step).unwrap();
        }
        assert_eq!(text(&host, "mods/bbc_mods.dll").unwrap(), "one");
        assert_eq!(inspect(&host, "1.0.0", &Hashes::default()).state, State::Damaged);

        install(&host, &package, &|_, _| {}).unwrap();
        assert_eq!(inspect(&host, "1.0.0", &Hashes::default()).state, State::Ready);
        remove(&host).unwrap();
        let mods = fs::read_dir(host.home.join("mods")).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap());
        assert_eq!(mods.collect::<BTreeSet<_>>(), ["bbc_mods.dll", "bbc_mods.dll.old"].map(String::from).into());
        assert_eq!(
            (text(&host, "mods/bbc_mods.dll").unwrap(), text(&host, "mods/bbc_mods.dll.old").unwrap()),
            ("x".into(), "x".into())
        );
    }

    #[test]
    fn a_failed_update_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        install(&host, &package(dir.path(), "1.0.0", "one", &[]), &|_, _| {}).unwrap();
        fs::create_dir(host.home.join("mods/new.dll")).unwrap();
        install(&host, &package(dir.path(), "1.1.0", "two", &["mods/new.dll"]), &|_, _| {}).unwrap_err();
        assert_eq!(text(&host, "mods/bbc_mods.dll").unwrap(), "one");
        let found = inspect(&host, "1.0.0", &Hashes::default());
        assert_eq!((found.state, found.version.as_deref()), (State::Ready, Some("1.0.0")));
    }

    #[test]
    fn dropped_files_go_and_come_back_with_the_old_pack() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe", "mods/bbc_mods.dll", "mods/radio.dll", "mods/other.dll"]);
        install(&host, &package(dir.path(), "1.0.0", "one", &["mods/radio.dll"]), &|_, _| {}).unwrap();
        install(&host, &package(dir.path(), "1.1.0", "two", &[]), &|_, _| {}).unwrap();
        assert_eq!((text(&host, "mods/radio.dll"), text(&host, "mods/other.dll").as_deref()), (None, Some("x")));
        put(&host.home, &[("mods/radio.dll", "the player's own")]);
        install(&host, &package(dir.path(), "1.2.0", "three", &[]), &|_, _| {}).unwrap();
        assert_eq!(text(&host, "mods/radio.dll").unwrap(), "the player's own");
        fs::remove_file(host.home.join("mods/radio.dll")).unwrap();
        remove(&host).unwrap();
        assert_eq!(text(&host, "mods/radio.dll").unwrap(), "x");
    }

    #[test]
    fn the_main_library_is_switched_on_again() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        let package = package(dir.path(), "1.0.0", "one", &[]);
        install(&host, &package, &|_, _| {}).unwrap();
        fs::rename(host.home.join("mods/bbc_mods.dll"), host.home.join("mods/bbc_mods.dll.disabled")).unwrap();
        assert_eq!(inspect(&host, "1.0.0", &Hashes::default()).state, State::Damaged);
        install(&host, &package, &|_, _| {}).unwrap();
        assert_eq!(inspect(&host, "1.0.0", &Hashes::default()).state, State::Ready);
        assert_eq!((text(&host, "mods/bbc_mods.dll").as_deref(), text(&host, "mods/bbc_mods.dll.disabled")), (Some("one"), None));
    }

    #[test]
    fn a_pack_that_the_player_switched_off_stays_off() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe", "mods/bbc_mods.dll.off"]);
        let files = |host: &Host| (text(host, "mods/bbc_mods.dll"), text(host, "mods/bbc_mods.dll.off"));
        fs::create_dir_all(host.home.join("mods/new.dll")).unwrap();
        install(&host, &package(dir.path(), "1.0.0", "bad", &["mods/new.dll"]), &|_, _| {}).unwrap_err();
        assert_eq!(files(&host), (None, Some("x".into())));
        install(&host, &package(dir.path(), "1.0.0", "one", &[]), &|_, _| {}).unwrap();
        assert_eq!(files(&host), (Some("one".into()), None));
        remove(&host).unwrap();
        assert_eq!(files(&host), (None, Some("x".into())));
    }

    #[test]
    fn removing_leaves_nothing_of_an_interrupted_installation() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        install(&host, &package(dir.path(), "1.0.0", "one", &[]), &|_, _| {}).unwrap();
        fs::rename(host.home.join("mods/chainsaw.dll"), host.home.join("mods/chainsaw.dll.disabled")).unwrap();
        put(&host.home, &[("mods/chainsaw.dll.disabled.bbc-previous", "one"), ("mods/chainsaw.dll.disabled.bbc-new", "tw")]);
        remove(&host).unwrap();
        assert_eq!(fs::read_dir(host.home.join("mods")).unwrap().count(), 0);
    }

    #[test]
    fn a_newer_version_also_repairs() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        install(&host, &package(dir.path(), "1.0.0", "one", &[]), &|_, _| {}).unwrap();
        fs::remove_file(host.home.join("mods/chainsaw.dll")).unwrap();
        let state = |newest| inspect(&host, newest, &Hashes::default()).state;
        assert_eq!((state("1.0.0"), state("1.1.0")), (State::Damaged, State::Outdated));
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
