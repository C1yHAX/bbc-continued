//! Finds the programs that start the game and knows where each of them keeps its mods.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use crate::files;

pub const LOADER: &str = "xinput1_4.dll";
const FOR_OLD_PORTS: &str = "older-ports/";
const MAX_FOUND: usize = 16;

struct Kind {
    name: &'static str,
    /// The file that tells this starter from the others, or a part of its name.
    sign: &'static str,
    /// Part of the name of every program that runs the game.
    engine: &'static str,
    /// Folder in `%LOCALAPPDATA%` with the mods, by its names since the first version. Else they are beside the program.
    data: &'static [&'static str],
    /// Where the settings are, seen from the folder that holds `mods`.
    settings: &'static str,
    /// Its launcher starts the game at once when called with `--play`.
    plays: bool,
    /// The player must allow each mod in the starter itself.
    asks: bool,
    /// Its first versions do not load mods.
    aged: bool,
    /// The launcher and the game are one program, which locks this file while the game runs.
    lock: &'static str,
}

const PLAIN: Kind =
    Kind { name: "", sign: "", engine: "", data: &[], settings: "", plays: false, asks: false, aged: false, lock: "" };

const KNOWN: [Kind; 14] = [
    Kind { name: "Vodka Continued", sign: "vodka-continued.exe", engine: "vodka", plays: true, ..PLAIN },
    Kind { name: "VODKA", sign: "vodka.exe", engine: "vodka", plays: true, aged: true, ..PLAIN },
    Kind { name: "Larp More Better", sign: "larp-launcher.exe", engine: "larp", plays: true, ..PLAIN },
    Kind { name: "LARP", sign: "larp.exe", engine: "larp", aged: true, ..PLAIN },
    Kind {
        name: "Suspect",
        sign: "suspect-launcher",
        engine: "suspect",
        data: &["Suspect", "VIctorySuspect"],
        plays: true,
        ..PLAIN
    },
    Kind { name: "Mandy", sign: "leonida.exe", engine: "leonida", ..PLAIN },
    Kind { name: "Coroq", sign: "coroq.exe", engine: "coroq-engine", data: &["Coroq"], asks: true, ..PLAIN },
    Kind { name: "Darner", sign: "darner.exe", engine: "darner", ..PLAIN },
    Kind { name: "Tequila", sign: "tequila.exe", engine: "tequila", plays: true, ..PLAIN },
    Kind { name: "Bogdy", sign: "bogdy.exe", engine: "bogdy", ..PLAIN },
    Kind { name: "Clancy", sign: "clancy.exe", engine: "clancy", ..PLAIN },
    Kind { name: "Yotikz", sign: "yotikz.exe", engine: "yotikz", ..PLAIN },
    Kind { name: "WingVIn", sign: "wingvin.exe", engine: "WingVIn", lock: "state/run.lock", ..PLAIN },
    Kind { name: "Palmline", sign: "palmline.exe", engine: "palmline", settings: "mods/bbc", asks: true, ..PLAIN },
];

impl Kind {
    fn is(&self, program: &str) -> bool {
        let program = program.to_ascii_lowercase();
        if self.sign.ends_with(".exe") { program == self.sign } else { program.contains(self.sign) }
    }
}

/// A starter on this PC.
#[derive(Clone)]
pub struct Host {
    kind: &'static Kind,
    pub name: String,
    /// Where the player finds it.
    pub folder: PathBuf,
    /// Holds `mods` and the settings.
    pub home: PathBuf,
    /// Holds the program that runs the game.
    pub bin: PathBuf,
    program: String,
    engine: String,
    launcher: Option<String>,
    /// Too old to load mods, so the pack brings its own loader.
    pub needs_loader: bool,
}

impl Host {
    fn at(folder: &Path) -> Option<Self> {
        let programs = [programs(&folder.join("bin")), programs(folder)].concat();
        let (kind, program) = KNOWN.iter().find_map(|kind| Some((kind, programs.iter().find(|name| kind.is(name))?)))?;
        Some(Self::new(kind, kind.name, kind.engine, program, folder))
    }

    /// Any other starter that can load mods.
    fn unknown(folder: &Path) -> Option<Self> {
        [folder.join("bin"), folder.into()].iter().find_map(|place| {
            const MOST: usize = 24;
            let mut programs = programs(place).into_iter().take(MOST);
            let program = programs.find(|name| !is_launcher(name) && loads_mods(&place.join(name)))?;
            let name = Path::new(&program).file_stem()?.to_str()?;
            Some(Self::new(&PLAIN, name, name, &program, folder))
        })
    }

    fn new(kind: &'static Kind, name: &str, engine: &str, program: &str, folder: &Path) -> Self {
        let runs_game = |program: &String| is_engine(program, engine);
        let bin = [folder.join("bin"), folder.into()].into_iter().find(|place| programs(place).iter().any(runs_game));
        let bin = bin.unwrap_or_else(|| folder.into());
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default();
        let launcher = if kind.lock.is_empty() { launcher(programs(folder), kind.sign, name) } else { Some(program.into()) };
        Self {
            kind,
            name: name.into(),
            folder: folder.into(),
            home: data_folder(&local, kind.data).unwrap_or_else(|| folder.into()),
            needs_loader: kind.aged && !loads_mods(&bin.join(program)),
            bin,
            program: program.into(),
            engine: engine.into(),
            launcher,
        }
    }

    /// The starter in a folder that was picked before.
    pub fn find(folder: &Path) -> Option<Self> {
        Self::at(folder).or_else(|| Self::unknown(folder))
    }

    /// Accepts the folder itself, its `bin` folder or a file inside it.
    pub fn pick(picked: &Path) -> Result<Self, String> {
        let folder = if picked.is_file() { picked.parent().unwrap_or(picked) } else { picked };
        let is_bin = folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case("bin"));
        let above = folder.parent().filter(|_| is_bin).and_then(Self::find);
        above.or_else(|| Self::find(folder)).ok_or_else(|| "error.not_a_launcher".into())
    }

    pub fn launcher(&self) -> Option<PathBuf> {
        self.launcher.as_ref().map(|name| self.folder.join(name))
    }

    pub fn plays(&self) -> bool {
        self.kind.plays
    }

    pub fn asks(&self) -> bool {
        self.kind.asks
    }

    /// Whether the folder for the mods exists. Some starters make it at their first start.
    pub fn is_ready(&self) -> bool {
        self.home.is_dir()
    }

    pub fn is_larp(&self) -> bool {
        self.engine == "larp"
    }

    pub fn settings(&self) -> PathBuf {
        self.home.join(self.kind.settings)
    }

    pub fn ini(&self) -> PathBuf {
        self.settings().join("mods.ini")
    }

    pub fn version(&self) -> Option<String> {
        let texts = ["BUILD.txt", "CHANGELOG.md", "installed.txt"]
            .map(|name| fs::read_to_string(self.folder.join(name)).unwrap_or_default());
        let folder = self.folder.file_name()?.to_string_lossy();
        texts.iter().find_map(|text| text.lines().take(40).find_map(version_in)).or_else(|| version_in(&folder))
    }

    pub fn has_vise(&self) -> bool {
        [&self.home, &self.bin, &self.home.join("mods/vise")].iter().any(|folder| folder.join("vise_core.dll").is_file())
    }

    /// Where a file of the package belongs, seen from the home folder.
    pub fn place(&self, packed: &str) -> Option<String> {
        let Some(loader) = packed.strip_prefix(FOR_OLD_PORTS) else { return Some(packed.into()) };
        let folder = if self.bin == self.home { "" } else { "bin/" };
        (self.needs_loader && loader == LOADER).then(|| format!("{folder}{loader}"))
    }

    /// Path of a plugin DLL, and where it lies if it is switched off.
    pub fn plugin(&self, file: &str) -> Option<(PathBuf, Option<PathBuf>)> {
        let path = self.home.join("mods").join(file);
        let off = if path.is_file() { None } else { Some(files::switched_off(&path)?) };
        Some((path, off))
    }

    /// The launcher and the scripts of the starter, else its program.
    pub fn starts(&self) -> Vec<String> {
        let mut names: Vec<String> = self.launcher.iter().cloned().collect();
        if self.kind.data.is_empty() {
            let mut scripts = [files_in(&self.folder, &["cmd", "bat"]), files_in(&self.bin, &["cmd", "bat"])].concat();
            scripts.retain(|name| !is_helper(name));
            scripts.dedup();
            names.extend(scripts);
        }
        if names.is_empty() {
            names.push(self.program.clone());
        }
        names
    }

    pub fn default_start(&self) -> Option<String> {
        let names = self.starts();
        let named = |wanted: &str| names.iter().find(|name| name.eq_ignore_ascii_case(wanted));
        let script = ["start.cmd", "series-x.cmd"].into_iter().find_map(named).filter(|_| self.launcher.is_none());
        script.or(names.first()).cloned()
    }

    /// Some launchers only open their own window, and the game is started there.
    pub fn starts_game(&self, name: &str) -> bool {
        self.plays() || self.launcher() != Some(self.start_path(name))
    }

    pub fn start_path(&self, name: &str) -> PathBuf {
        let path = self.folder.join(name);
        if path.is_file() { path } else { self.bin.join(name) }
    }

    pub fn is_running(&self) -> bool {
        if self.kind.lock.is_empty() {
            return processes().iter().any(|program| is_engine(program, &self.engine));
        }
        fs::File::open(self.home.join(self.kind.lock)).is_ok_and(|file| is_locked(&file))
    }

    /// Folders of the game that the starter's own settings name.
    pub fn games(&self) -> Vec<PathBuf> {
        let word = first_word(&self.name);
        let is_own =
            |folder: &PathBuf| folder.file_name().is_some_and(|name| name.to_string_lossy().to_ascii_lowercase().contains(&word));
        let roaming = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
        let settings = [self.home.clone(), self.folder.clone()].into_iter().chain(children(&roaming).filter(is_own));
        settings.flat_map(|folder| starter_settings::games(&folder)).collect()
    }
}

/// Some launchers differ from the program only in capital letters.
fn is_engine(program: &str, engine: &str) -> bool {
    program.contains(engine) && !is_launcher(program)
}

fn first_word(name: &str) -> String {
    name.split(' ').next().unwrap_or_default().to_ascii_lowercase()
}

fn is_launcher(program: &str) -> bool {
    program.to_ascii_lowercase().contains("launcher")
}

/// The launcher that is named after the starter, before any other.
fn launcher(programs: Vec<String>, sign: &str, name: &str) -> Option<String> {
    let stem = sign.trim_end_matches(".exe");
    let word = first_word(name);
    let distance = |program: &String| {
        let program = program.to_ascii_lowercase();
        (!program.contains(stem), !program.contains(&word))
    };
    programs.into_iter().filter(|program| is_launcher(program)).min_by_key(distance)
}

/// Starters that load `mods` have a switch against it.
fn loads_mods(program: &Path) -> bool {
    static SEEN: Mutex<Option<HashMap<PathBuf, (SystemTime, bool)>>> = Mutex::new(None);
    const SWITCH: &[u8] = b"_NO_MODS";
    const LARGEST: u64 = 500 << 20;
    let Ok(file) = program.metadata() else { return false };
    let Some(modified) = file.modified().ok().filter(|_| file.len() <= LARGEST) else { return false };
    let mut seen = SEEN.lock().unwrap();
    let seen = seen.get_or_insert_default();
    match seen.get(program) {
        Some((time, loads)) if *time == modified => *loads,
        _ => {
            let loads = fs::read(program).is_ok_and(|bytes| bytes.windows(SWITCH.len()).any(|part| part == SWITCH));
            seen.insert(program.into(), (modified, loads));
            loads
        }
    }
}

/// The starter's folder in `%LOCALAPPDATA%`, which may name another one that the player chose.
fn data_folder(local: &Path, names: &[&str]) -> Option<PathBuf> {
    let folders: Vec<PathBuf> = names.iter().map(|name| local.join(name)).collect();
    let is_used = |folder: &&PathBuf| fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_some());
    let folder = folders.iter().find(is_used).or(folders.first())?;
    let text = fs::read_to_string(folder.join("home.txt")).unwrap_or_default();
    let chosen = PathBuf::from(text.trim_start_matches('\u{feff}').trim());
    Some(if chosen.is_absolute() { chosen } else { folder.clone() })
}

fn programs(folder: &Path) -> Vec<String> {
    files_in(folder, &["exe"])
}

fn files_in(folder: &Path, kinds: &[&str]) -> Vec<String> {
    let is_wanted = |path: &Path| path.extension().is_some_and(|own| kinds.iter().any(|kind| own.eq_ignore_ascii_case(kind)));
    let files = fs::read_dir(folder).into_iter().flatten().flatten().filter(|entry| is_wanted(Path::new(&entry.file_name())));
    files.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
}

fn children(folder: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.path())
}

fn is_helper(script: &str) -> bool {
    const FIRST: [&str; 9] =
        ["bench", "configure", "doctor", "import-cache", "install", "logs", "uninstall", "update", "vorbereiten"];
    let script = script.to_ascii_lowercase();
    FIRST.iter().any(|word| script.starts_with(word))
        || ["defender", "nvidia", "runasadmin"].iter().any(|word| script.contains(word))
}

pub fn version_in(text: &str) -> Option<String> {
    text.split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|token| token.trim_matches('.'))
        .find(|token| token.split('.').count() >= 2 && token.split('.').all(|number| !number.is_empty()))
        .map(str::to_owned)
}

fn is_locked(file: &fs::File) -> bool {
    let is_free = file.try_lock_shared().is_ok();
    let _ = file.unlock();
    !is_free
}

fn processes() -> Vec<String> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    let mut names = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return names;
        }
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..std::mem::zeroed() };
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            let length = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            names.push(String::from_utf16_lossy(&entry.szExeFile[..length]));
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    names
}

fn drives() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let drives = ('A'..='Z').enumerate().filter(|(bit, _)| mask & (1 << bit) != 0).map(|(_, letter)| format!("{letter}:\\"));
    let is_fixed = |drive: &String| {
        let name: Vec<u16> = drive.encode_utf16().chain([0]).collect();
        unsafe { GetDriveTypeW(name.as_ptr()) == FIXED }
    };
    drives.filter(is_fixed).map(PathBuf::from).collect()
}

/// Looks into the known folders, then around them and this program and where such programs usually are.
pub fn discover(known: &[PathBuf]) -> Vec<Host> {
    let variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let own = std::env::current_exe().ok().and_then(|program| program.parent().map(Path::to_path_buf));
    let above = |folder: &PathBuf| folder.parent().map(Path::to_path_buf);
    let mut places: Vec<(PathBuf, u8)> =
        known.iter().chain(&own).filter_map(above).chain(own.clone()).map(|folder| (folder, 2)).collect();
    if let Some(profile) = variable("USERPROFILE") {
        places.extend(["Desktop", "Downloads", "Documents", "Games"].map(|name| (profile.join(name), 2)));
    }
    if let Some(local) = variable("LOCALAPPDATA") {
        places.extend([(local.join("Programs"), 1), (local, 1)]);
    }
    places.extend(drives().into_iter().flat_map(|drive| [(drive.join("Games"), 2), (drive, 1)]));
    let mut found = known.iter().filter_map(|folder| Host::find(folder)).collect();
    for (place, depth) in places {
        scan(&place, depth, &mut found);
    }
    found
}

fn scan(folder: &Path, depth: u8, found: &mut Vec<Host>) {
    if found.len() >= MAX_FOUND {
        return;
    }
    if let Some(host) = Host::at(folder) {
        // A launcher with its files elsewhere may lie among other downloads.
        let is_alone = host.home == host.folder;
        if !found.iter().any(|other| other.home == host.home) {
            found.push(host);
        }
        if is_alone {
            return;
        }
    }
    if depth == 0 {
        return;
    }
    for child in children(folder) {
        let name = child.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
        if !name.starts_with(['.', '$']) && !["target", "node_modules", "backups", "cache"].contains(&name.as_str()) {
            scan(&child, depth - 1, found);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn put(folder: &Path, files: &[(&str, &str)]) {
        for (name, content) in files {
            let path = folder.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
    }

    pub fn fake(folder: &Path, files: &[&str]) -> Host {
        put(folder, &files.iter().map(|name| (*name, "x")).collect::<Vec<_>>());
        Host::at(folder).unwrap()
    }

    #[test]
    fn every_known_starter_is_found() {
        let layouts: [(&str, &[&str], &str); 15] = [
            ("Vodka Continued", &["vodka-continued.exe", "vodka-continued-launcher.exe"], "vodka-continued-launcher.exe"),
            ("VODKA", &["vodka.exe", "vodka-launcher.exe"], "vodka-launcher.exe"),
            ("Larp More Better", &["larp-launcher.exe", "tools/larp-convert.exe"], "larp-launcher.exe"),
            ("Larp More Better", &["bin/larp.exe", "larp-launcher.exe"], "larp-launcher.exe"),
            ("LARP", &["bin/larp.exe", "configure.cmd", "series-s.cmd", "start.cmd"], "start.cmd"),
            ("Mandy", &["leonida.exe", "mandy-launcher.exe", "scripts/native/leonida-native.exe"], "mandy-launcher.exe"),
            ("Darner", &["darner.exe"], "darner.exe"),
            ("Tequila", &["tequila.exe", "tequila-launcher.exe"], "tequila-launcher.exe"),
            ("Bogdy", &["bogdy.exe", "Bogdy-Launcher.exe"], "Bogdy-Launcher.exe"),
            ("Clancy", &["Clancy Launcher.exe", "Clancy.cmd", "bin/clancy.exe"], "Clancy Launcher.exe"),
            ("Yotikz", &["Yotikz.exe", "bin/yotikz.exe"], "yotikz.exe"),
            ("WingVIn", &["WingVIn.exe", "installed.txt"], "WingVIn.exe"),
            ("Palmline", &["palmline.exe", "Logs-packen.cmd", "Start-Series-S.cmd", "Start.cmd"], "Start.cmd"),
            ("Coroq", &["Coroq.exe", "native/coroq-engine.exe"], "Coroq.exe"),
            ("Suspect", &["Suspect-Launcher (1).exe", "other-launcher.exe", "note.cmd"], "Suspect-Launcher (1).exe"),
        ];
        for (name, files, start) in layouts {
            let dir = tempfile::tempdir().unwrap();
            let host = fake(dir.path(), files);
            assert_eq!((host.name.as_str(), host.default_start().as_deref()), (name, Some(start)), "{files:?}");
            assert!(host.start_path(start).is_file());
            assert_eq!(Host::pick(&dir.path().join(files[0])).unwrap().name, name);
        }
        assert!(Host::pick(tempfile::tempdir().unwrap().path()).is_err());
    }

    #[test]
    fn unknown_starters_need_a_mod_loader() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), &[("bin/newcomer.exe", "x"), ("Newcomer Launcher.exe", "NEWCOMER_NO_MODS")]);
        assert!(Host::find(dir.path()).is_none());
        put(dir.path(), &[("bin/other.exe", "OTHER_NO_MODS")]);
        let host = Host::pick(&dir.path().join("bin")).unwrap();
        assert_eq!((host.name.as_str(), &host.home), ("other", &dir.path().to_path_buf()));
        assert_eq!(host.default_start().unwrap(), "Newcomer Launcher.exe");
    }

    #[test]
    fn only_old_starters_get_the_loader() {
        let dir = tempfile::tempdir().unwrap();
        let place = |host: &Host| host.place("older-ports/xinput1_4.dll");
        let larp = fake(dir.path(), &["bin/larp.exe"]);
        assert_eq!(place(&larp).unwrap(), "bin/xinput1_4.dll");
        assert_eq!(larp.place("mods/chainsaw.dll").unwrap(), "mods/chainsaw.dll");
        assert_eq!(larp.place("older-ports/README.txt"), None);
        put(dir.path(), &[("bin/larp.exe", "with LARP_NO_MODS")]);
        fs::File::options()
            .write(true)
            .open(dir.path().join("bin/larp.exe"))
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
        assert_eq!(place(&Host::at(dir.path()).unwrap()), None);
        assert_eq!(place(&fake(&dir.path().join("vodka"), &["vodka.exe"])).unwrap(), "xinput1_4.dll");
        assert_eq!(place(&fake(&dir.path().join("mandy"), &["leonida.exe"])), None);
    }

    #[test]
    fn mods_can_be_far_from_the_program() {
        let dir = tempfile::tempdir().unwrap();
        let folder = |names: &[&str]| data_folder(dir.path(), names);
        assert_eq!(folder(&[]), None);
        assert_eq!(folder(&["New", "Old"]).unwrap(), dir.path().join("New"));
        put(dir.path(), &[("Old/versions/1/a.exe", "x")]);
        fs::create_dir(dir.path().join("New")).unwrap();
        assert_eq!(folder(&["New", "Old"]).unwrap(), dir.path().join("Old"));
        put(dir.path(), &[("New/home.txt", "\u{feff}D:\\Games\\New\r\n")]);
        assert_eq!(folder(&["New", "Old"]).unwrap(), Path::new("D:\\Games\\New"));

        let palmline = fake(&dir.path().join("palmline"), &["palmline.exe"]);
        assert_eq!(palmline.ini(), palmline.folder.join("mods/bbc/mods.ini"));
    }

    #[test]
    fn a_launcher_among_downloads_does_not_hide_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            &[("Suspect-Launcher.exe", "x"), ("a/vodka.exe", "x"), ("b/c/leonida.exe", "x"), (".git/darner.exe", "x")],
        );
        let mut found = Vec::new();
        scan(dir.path(), 2, &mut found);
        let mut names: Vec<_> = found.iter().map(|host| host.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Mandy", "Suspect", "VODKA"]);
    }

    #[test]
    fn launchers_are_no_running_game() {
        for (program, engine) in [("larp.exe", "larp"), ("vodka-native.exe", "vodka"), ("victory-suspect.exe", "suspect")] {
            assert!(is_engine(program, engine), "{program}");
        }
        for (program, engine) in [("Yotikz.exe", "yotikz"), ("Coroq.exe", "coroq-engine"), ("vodka-launcher.exe", "vodka")] {
            assert!(!is_engine(program, engine), "{program}");
        }
        assert!(processes().len() > 5);
    }

    #[test]
    fn a_launcher_that_is_also_the_game_tells_when_it_plays() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            &[("state/run.lock", "{}"), ("installed.txt", "serial 1798683087\nversion 0.1.22\nnote Fixed in 0.1.21")],
        );
        let host = fake(dir.path(), &["WingVIn.exe"]);
        assert_eq!(host.version().as_deref(), Some("0.1.22"));
        assert!(host.launcher().is_some() && !host.starts_game("WingVIn.exe") && !host.is_running());
        let lock = fs::File::open(dir.path().join("state/run.lock")).unwrap();
        lock.lock().unwrap();
        assert!(host.is_running());
        lock.unlock().unwrap();
        assert!(!host.is_running());
    }

    #[test]
    fn versions_are_read_from_text() {
        assert_eq!(version_in("## 1.1.4 - Native is the default").as_deref(), Some("1.1.4"));
        assert_eq!(version_in("LARP v1.3.1-rc.4").as_deref(), Some("1.3.1"));
        assert_eq!(version_in("LarpMoreBetter-0.9.1").as_deref(), Some("0.9.1"));
        assert_eq!(version_in("vodka-continued-win64"), None);
    }
}
