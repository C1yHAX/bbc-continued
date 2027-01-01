mod clothing;
mod persist;
mod rva;
mod salon_catalog;

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::{detour, logging, sdk};
use rva::{BASE, ENTRY_UNLOCK, RVA_NATIVES_LOCK, RVA_UNLOCK, base, ms, player_ped};

static STARTED: AtomicBool = AtomicBool::new(false);
static ORIG_UNLOCK: AtomicUsize = AtomicUsize::new(0);
static LAST_TICK_MS: AtomicU64 = AtomicU64::new(0);
static LAST_CATALOG_SYNC_MS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static IN_TICK: Cell<bool> = const { Cell::new(false) };
}

extern "C" fn get_retain() -> bool {
    persist::is_retain_enabled()
}

extern "C" fn set_retain(on: bool) {
    persist::set_retain_enabled(on);
    tracing::info!("setting: Retain Salon Hair & Makeup = {}", if on { "On" } else { "Off" });
}

extern "C" fn get_all_salons() -> bool {
    salon_catalog::is_all_salons_enabled()
}

extern "C" fn set_all_salons(on: bool) {
    salon_catalog::set_all_salons_enabled(on);
    persist::save_ini();
    tracing::info!("setting: All Styles at Every Salon = {}", if on { "On" } else { "Off" });
}

fn tick_script_thread_locked() {
    let now = ms();
    if now.saturating_sub(LAST_TICK_MS.load(Ordering::Relaxed)) < 150 {
        return;
    }
    LAST_TICK_MS.store(now, Ordering::Relaxed);

    if salon_catalog::take_sync_dirty() || now.saturating_sub(LAST_CATALOG_SYNC_MS.load(Ordering::Relaxed)) >= 3000 {
        LAST_CATALOG_SYNC_MS.store(now, Ordering::Release);
        salon_catalog::sync_catalog_tree();
    }

    if let Some(ped) = player_ped() {
        persist::tick_locked(ped);
    }
}

unsafe extern "win64" fn hook_unlock(lock_ptr: usize) {
    let b = base();
    if b != 0 && lock_ptr == b + RVA_NATIVES_LOCK && !IN_TICK.with(|c| c.get()) {
        IN_TICK.with(|c| c.set(true));
        tick_script_thread_locked();
        IN_TICK.with(|c| c.set(false));
    }

    let orig = ORIG_UNLOCK.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(orig) };
        unsafe { f(lock_ptr) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(game_base: usize, tls_index: u32) {
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    BASE.store(game_base, Ordering::Release);
    logging::to_file("salon-plus.log");
    tracing::info!("Salon Plus {} (base {game_base:#x}, tls {tls_index})", env!("CARGO_PKG_VERSION"));

    persist::load_ini();

    if sdk::init(game_base, tls_index) {
        sdk::register_switch(
            "Salon Plus",
            "salon_plus.retain",
            "Retain Salon Hair & Makeup",
            "Automatically retain and reapply your salon hairstyle, hair color, facial hair, and makeup after sleeping, showering, freshening up, or getting dressed.",
            get_retain,
            set_retain,
        );
        sdk::register_switch(
            "Salon Plus",
            "salon_plus.all_salons",
            "All Styles at Every Salon",
            "Unlock all hairstyles, hair colors, makeup, and facial hair styles offered across Leonida at every salon, hair salon, and barbershop.",
            get_all_salons,
            set_all_salons,
        );
    } else {
        tracing::warn!("bbc_mods.dll is missing, the switches are not in Mod Settings");
    }

    salon_catalog::install_hooks(game_base);
    persist::install_hooks(game_base);

    let hook = hook_unlock as *const () as usize;
    unsafe { detour::install("script lock", game_base + RVA_UNLOCK, ENTRY_UNLOCK, hook, &ORIG_UNLOCK) };
}
