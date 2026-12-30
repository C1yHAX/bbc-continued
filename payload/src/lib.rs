//! `bbc_mods.dll`: starts the built-in mods and offers Mod Settings to the plugins.

mod sdk;

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Once, OnceLock};

use bbc_runtime::title::{self, Title};
use bbc_runtime::{logging, modules, plugins};
use mod_settings::switches::{self, Switch};

static STARTED: Once = Once::new();
/// The switch as it is now. A change counts from the next start on.
static SCRIPTS: AtomicBool = AtomicBool::new(true);
static SCRIPTS_AT_START: OnceLock<bool> = OnceLock::new();

/// Starts the mods. Called on the game's main thread before its first instruction, by this DLL
/// itself or by a starter that knows the interface.
#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(base: usize, tls_index: u32) {
    STARTED.call_once(|| {
        logging::to_file("bbc-mods.log");
        tracing::info!("BBC Continued {} (base {base:#x}, tls {tls_index})", env!("CARGO_PKG_VERSION"));
        bbc_runtime::sdk::set_title_tls_index(tls_index);
        if own_plugins().iter().any(|file| plugins::is_script_host(file)) {
            switches::register(Switch {
                group: "BBCVIHook",
                key: "bbcvi_hook.enabled",
                label: "Enable BBCVIHook on launch",
                help: "Load third-party scripts on the next game start. Only use trusted mods.",
                get: || SCRIPTS.load(Ordering::Acquire),
                set: |on| SCRIPTS.store(on, Ordering::Release),
            });
        }
        let _ = SCRIPTS_AT_START.set(SCRIPTS.load(Ordering::Acquire));
        undress_wardrobe::install(base);
        classic_mode::install(base);
        first_person::install(base);
        intimacy::install(base);
        mod_settings::pause_entries::install(base);
        tracing::info!("all built-in mods installed");
    });
}

fn start(title: Title) {
    if STARTED.is_completed() || title.has_built_in_mods() {
        return;
    }
    bbc_mod_init(title.base, title.tls_index);
    plugins::start(own_plugins(), title);
}

/// A starter with a mod loader decides which DLLs are on, so only the ones it has loaded count.
fn own_plugins() -> Vec<PathBuf> {
    if is_started_by_loader() {
        return plugins::installed();
    }
    modules::own_path().and_then(|own| own.parent().map(plugins::loaded_from)).unwrap_or_default()
}

/// `xinput1_4.dll` of this pack starts the mods itself.
fn is_started_by_loader() -> bool {
    modules::find(c"xinput1_4.dll")
        .is_some_and(|module| unsafe { modules::export::<usize>(module, c"bbc_loader_active") }.is_some())
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(_: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    const PROCESS_ATTACH: u32 = 1;
    if reason == PROCESS_ATTACH && !is_started_by_loader() {
        title::on_start(start);
    }
    1
}
