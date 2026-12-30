use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State, WebviewWindow};

use crate::catalog::{Catalog, built_in, is_newer};
use crate::config::Config;
use crate::host::{self, Host};
use crate::install::{self, Hashes, Installed};
use crate::keybinds::{self, Keybinds};
use crate::patches::{self, Patch, PatchCache, PatchState};
use crate::tools::{self, Place};
use crate::{download, files, switches};

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct App {
    config: Mutex<Config>,
    catalog: Mutex<Catalog>,
    hashes: Hashes,
    patches: PatchCache,
    busy: AtomicBool,
}

struct Busy<'a>(&'a AtomicBool);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    version: &'static str,
    update: Option<String>,
    update_on_start: bool,
    newest: String,
    host: Option<HostStatus>,
}

#[derive(Serialize)]
struct HostStatus {
    name: String,
    version: Option<String>,
    folder: PathBuf,
    /// Its own launcher can be opened.
    launcher: bool,
    asks: bool,
    vise: bool,
    running: bool,
    start: Option<String>,
    /// Otherwise the start only opens the launcher of the port.
    direct: bool,
    starts: Vec<String>,
    installed: Installed,
    switches: BTreeMap<String, bool>,
    plugins: BTreeMap<String, bool>,
    loaded: BTreeMap<String, bool>,
    keybinds: Keybinds,
    game: Option<PathBuf>,
    skin: PatchState,
    phone: PatchState,
}

#[derive(Serialize)]
pub struct Found {
    name: String,
    version: Option<String>,
    folder: PathBuf,
}

#[derive(Serialize, Clone)]
struct Progress<'a> {
    stage: &'a str,
    done: u64,
    total: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", tag = "result", content = "path")]
pub enum FileInstall {
    Cancelled,
    /// Not the published version.
    Unknown(PathBuf),
    /// Without a connection nobody can tell.
    Unchecked(PathBuf),
    Done,
}

type Answer = Result<Status, String>;

impl App {
    pub fn load() -> Self {
        Self {
            config: Mutex::new(Config::load()),
            catalog: Mutex::new(built_in()),
            hashes: Hashes::default(),
            patches: PatchCache::default(),
            busy: AtomicBool::new(false),
        }
    }

    fn begin(&self) -> Result<Busy<'_>, String> {
        if self.busy.swap(true, Ordering::AcqRel) { Err("error.busy".into()) } else { Ok(Busy(&self.busy)) }
    }

    fn change(&self, change: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut config = self.config.lock().unwrap();
        change(&mut config);
        config.save()
    }

    fn host(&self) -> Result<Host, String> {
        let folder = self.config.lock().unwrap().folder.clone();
        folder.as_deref().and_then(Host::find).ok_or_else(|| "error.no_folder".into())
    }

    fn ready_host(&self) -> Result<Host, String> {
        let host = self.host()?;
        if host.is_ready() { Ok(host) } else { Err("error.start_first".into()) }
    }

    fn game(&self, host: Option<&Host>) -> Option<PathBuf> {
        let chosen = self.config.lock().unwrap().game.clone();
        patches::game_folder(chosen, host)
    }

    fn status(&self) -> Status {
        let config = self.config.lock().unwrap().clone();
        let catalog = self.catalog.lock().unwrap().clone();
        let update = catalog.launcher.as_ref().filter(|new| is_newer(&new.version, VERSION));
        Status {
            version: VERSION,
            update: update.map(|new| new.version.clone()),
            update_on_start: config.update_on_start,
            host: self.host().ok().map(|host| self.host_status(&host, &config, &catalog)),
            newest: catalog.version,
        }
    }

    fn host_status(&self, host: &Host, config: &Config, catalog: &Catalog) -> HostStatus {
        let game = self.game(Some(host));
        let starts = host.starts();
        let start = config.start.clone().filter(|name| starts.contains(name)).or_else(|| host.default_start());
        let plugin = |file: &str| host.plugin(file).map(|(_, off)| off.is_none());
        let is_loaded = |file: &Option<String>| plugin(file.as_deref().unwrap_or(install::PAYLOAD)) == Some(true);
        HostStatus {
            name: host.name.clone(),
            version: host.version(),
            folder: host.folder.clone(),
            launcher: host.launcher().is_some(),
            asks: host.asks(),
            vise: host.has_vise(),
            running: host.is_running(),
            direct: start.as_deref().is_none_or(|name| host.starts_game(name)),
            start,
            starts,
            installed: install::inspect(host, &catalog.version, &self.hashes),
            switches: switches::read(&host.ini()),
            plugins: catalog.mods.iter().filter_map(|m| Some((m.id.clone(), plugin(m.file.as_deref()?)?))).collect(),
            loaded: catalog.mods.iter().map(|m| (m.id.clone(), is_loaded(&m.file))).collect(),
            keybinds: keybinds::read(host),
            skin: self.patches.get(Patch::Skin, game.as_deref()),
            phone: self.patches.get(Patch::Phone, game.as_deref()),
            game,
        }
    }

    fn fetch_catalog(&self) -> Result<Catalog, String> {
        let newest = download::catalog()?;
        let mut current = self.catalog.lock().unwrap();
        if !is_newer(&current.version, &newest.version) {
            *current = newest;
        }
        Ok(current.clone())
    }

    fn patch(&self, handle: &AppHandle, patch: Patch, apply: bool) -> Answer {
        let _busy = self.begin()?;
        let host = closed(self.host()?)?;
        let game = self.game(Some(&host)).ok_or("error.no_game")?;
        let progress = |_: &str| report(handle, "patch", 0, 0);
        if apply {
            patch.apply(&game, progress)?
        } else {
            patch.undo(&game, progress)?
        }
        Ok(self.status())
    }
}

fn closed(host: Host) -> Result<Host, String> {
    if host.is_running() { Err("error.running".into()) } else { Ok(host) }
}

fn report(handle: &AppHandle, stage: &str, done: u64, total: u64) {
    let _ = handle.emit("progress", Progress { stage, done, total });
}

#[tauri::command(async)]
pub fn catalog(app: State<App>) -> Catalog {
    app.catalog.lock().unwrap().clone()
}

#[tauri::command(async)]
pub fn status(app: State<App>) -> Status {
    app.status()
}

#[tauri::command(async)]
pub fn refresh(app: State<App>) -> Answer {
    app.fetch_catalog()?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn discover(app: State<App>) -> Vec<Found> {
    let known = app.config.lock().unwrap().known.clone();
    host::discover(&known)
        .into_iter()
        .map(|host| Found { version: host.version(), name: host.name, folder: host.folder })
        .collect()
}

#[tauri::command(async)]
pub fn pick_folder(window: WebviewWindow, app: State<App>, title: String) -> Answer {
    match rfd::FileDialog::new().set_parent(&window).set_title(title).pick_folder() {
        Some(folder) => use_folder(app, folder),
        None => Ok(app.status()),
    }
}

#[tauri::command(async)]
pub fn use_folder(app: State<App>, folder: PathBuf) -> Answer {
    let host = Host::pick(&folder)?;
    app.change(|config| config.use_folder(host.folder))?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn set_start(app: State<App>, name: String) -> Answer {
    if !app.host()?.starts().contains(&name) {
        return Err("error.no_start".into());
    }
    app.change(|config| config.start = Some(name))?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn set_update_on_start(app: State<App>, on: bool) -> Answer {
    app.change(|config| config.update_on_start = on)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn set_switch(app: State<App>, key: String, on: bool) -> Answer {
    let host = closed(app.ready_host()?)?;
    let mods = app.catalog.lock().unwrap().mods.clone();
    let group = mods.iter().find(|m| m.switches.iter().any(|s| s.key == key)).ok_or("error.unknown_key")?;
    switches::write(&host.ini(), &group.name, &key, on)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn set_plugin(app: State<App>, id: String, on: bool) -> Answer {
    let host = closed(app.host()?)?;
    let mods = app.catalog.lock().unwrap().mods.clone();
    let file = mods.iter().find(|m| m.id == id).and_then(|m| m.file.as_deref()).ok_or("error.unknown_key")?;
    let (path, off) = host.plugin(file).ok_or("error.nothing_installed")?;
    let moved = match off {
        Some(off) if on => files::rename(&off, &path),
        None if !on => files::rename(&path, &files::sibling(&path, ".disabled")),
        _ => Ok(()),
    };
    moved.map_err(|_| "error.file_in_use")?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn set_key(app: State<App>, action: String, bind: String) -> Answer {
    keybinds::set(&app.ready_host()?, &action, &bind)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn use_key_preset(app: State<App>, name: String) -> Answer {
    keybinds::use_preset(&app.ready_host()?, &name)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn install(handle: AppHandle, app: State<App>) -> Answer {
    let _busy = app.begin()?;
    let host = closed(app.ready_host()?)?;
    report(&handle, "check", 0, 0);
    let package = app.fetch_catalog()?.package.ok_or("error.no_package")?;
    let target = std::env::temp_dir().join(format!("{}.{}", package.file, std::process::id()));
    let result = download::asset(&package, &target, &|done, total| report(&handle, "download", done, total))
        .and_then(|()| install::install(&host, &target, &|done, total| report(&handle, "install", done, total)));
    let _ = fs::remove_file(&target);
    result.map(|()| app.status())
}

#[tauri::command(async)]
pub fn install_file(
    window: WebviewWindow,
    handle: AppHandle,
    app: State<App>,
    title: String,
    trusted: Option<PathBuf>,
) -> Result<FileInstall, String> {
    let _busy = app.begin()?;
    let host = closed(app.ready_host()?)?;
    let is_trusted = trusted.is_some();
    let picked =
        trusted.or_else(|| rfd::FileDialog::new().set_parent(&window).set_title(title).add_filter("ZIP", &["zip"]).pick_file());
    let Some(package) = picked else { return Ok(FileInstall::Cancelled) };
    if !is_trusted {
        let known = app.catalog.lock().unwrap().package.clone();
        let Some(expected) = known.or_else(|| app.fetch_catalog().ok()?.package) else {
            return Ok(FileInstall::Unchecked(package));
        };
        if !files::sha256(&package).is_ok_and(|hash| hash.eq_ignore_ascii_case(&expected.sha256)) {
            return Ok(FileInstall::Unknown(package));
        }
    }
    install::install(&host, &package, &|done, total| report(&handle, "install", done, total))?;
    Ok(FileInstall::Done)
}

#[tauri::command(async)]
pub fn remove(app: State<App>) -> Answer {
    let _busy = app.begin()?;
    install::remove(&closed(app.host()?)?)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn play(app: State<App>) -> Answer {
    let host = closed(app.host()?)?;
    let chosen = app.config.lock().unwrap().start.clone();
    let start = chosen.filter(|name| host.starts().contains(name)).or_else(|| host.default_start()).ok_or("error.no_start")?;
    tools::start(&host, &start)?;
    Ok(app.status())
}

#[tauri::command(async)]
pub fn open_host_launcher(app: State<App>) -> Result<(), String> {
    tools::open_host_launcher(&app.host()?)
}

#[tauri::command(async)]
pub fn pick_game(window: WebviewWindow, app: State<App>, title: String) -> Answer {
    if let Some(folder) = rfd::FileDialog::new().set_parent(&window).set_title(title).pick_folder() {
        if !patches::is_game_folder(&folder) {
            return Err("error.not_the_game".into());
        }
        app.change(|config| config.game = Some(folder))?;
    }
    Ok(app.status())
}

#[tauri::command(async)]
pub fn apply_patch(handle: AppHandle, app: State<App>, patch: Patch) -> Answer {
    app.patch(&handle, patch, true)
}

#[tauri::command(async)]
pub fn undo_patch(handle: AppHandle, app: State<App>, patch: Patch) -> Answer {
    app.patch(&handle, patch, false)
}

#[tauri::command(async)]
pub fn update_launcher(handle: AppHandle, app: State<App>) -> Result<(), String> {
    let _busy = app.begin()?;
    report(&handle, "check", 0, 0);
    let new = app.fetch_catalog()?.launcher.filter(|new| is_newer(&new.version, VERSION)).ok_or("error.no_package")?;
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let fresh = files::sibling(&current, ".new");
    fs::File::create(&fresh).map_err(|_| "error.launcher_folder")?;
    download::asset(&new, &fresh, &|done, total| report(&handle, "download", done, total))?;
    tools::replace_running(&current, &fresh)?;
    std::process::Command::new(&current).arg(tools::UPDATED).spawn().map_err(|e| e.to_string())?;
    handle.exit(0);
    Ok(())
}

#[tauri::command(async)]
pub fn open(app: State<App>, place: Place) -> Result<(), String> {
    match place.address() {
        Some(address) => tools::show(Path::new(&address)),
        None => tools::open(place, &app.ready_host()?),
    }
}
