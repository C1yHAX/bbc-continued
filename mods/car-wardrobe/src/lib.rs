mod prompt;
mod rva;
mod vehicle;
mod wardrobe;

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::{detour, logging, sdk};
use rva::{BASE, ENTRY_UNLOCK, RVA_NATIVES_LOCK, RVA_UNLOCK, base, ms, player_ped};

static STARTED: AtomicBool = AtomicBool::new(false);
static ENABLED: AtomicBool = AtomicBool::new(true);
static ORIG_UNLOCK: AtomicUsize = AtomicUsize::new(0);
static LAST_PUMP_MS: AtomicU64 = AtomicU64::new(0);
static COOLDOWN_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static WAS_WARDROBE_ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IN_PUMP: Cell<bool> = const { Cell::new(false) };
    static IN_POST_UNLOCK: Cell<bool> = const { Cell::new(false) };
}

extern "C" fn get_enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}

extern "C" fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Release);
    tracing::info!("setting: Car Trunk Wardrobe = {}", if on { "On" } else { "Off" });
}

fn pump_script_thread_locked() {
    let now = ms();
    let prev = LAST_PUMP_MS.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < 16 {
        return;
    }
    LAST_PUMP_MS.store(now, Ordering::Relaxed);

    let Some(ped) = player_ped() else {
        prompt::hide();
        return;
    };

    if !ENABLED.load(Ordering::Acquire) {
        prompt::hide();
        return;
    }

    if wardrobe::is_session_active() {
        WAS_WARDROBE_ACTIVE.store(true, Ordering::Release);
        prompt::hide();
        return;
    }
    if WAS_WARDROBE_ACTIVE.swap(false, Ordering::AcqRel) {
        COOLDOWN_UNTIL_MS.store(now.saturating_add(800), Ordering::Release);
        prompt::hide();
        return;
    }

    if now < COOLDOWN_UNTIL_MS.load(Ordering::Acquire) {
        prompt::hide();
        return;
    }

    wardrobe::maybe_queue_prewarm_locked(ped);

    let nearby = vehicle::poll_nearby_car_trunk(ped);
    let pressed = prompt::update_and_poll(nearby.map(|t| t.prompt_pos));
    if let (Some(trunk), true) = (nearby, pressed) {
        prompt::hide();
        if wardrobe::queue_open_locked(ped) {
            tracing::info!(
                "session: trunk prompt pressed behind vehicle {:#x} (personal={}, d_rear={:.2}m)",
                trunk.vehicle,
                trunk.is_personal,
                trunk.dist_rear
            );
        } else {
            COOLDOWN_UNTIL_MS.store(now.saturating_add(1000), Ordering::Release);
        }
    }
}

unsafe extern "win64" fn hook_unlock(lock_ptr: usize) {
    let b = base();
    let is_natives_lock = b != 0 && lock_ptr == b + RVA_NATIVES_LOCK;
    if is_natives_lock && !IN_PUMP.with(|c| c.get()) && !IN_POST_UNLOCK.with(|c| c.get()) {
        IN_PUMP.with(|c| c.set(true));
        pump_script_thread_locked();
        IN_PUMP.with(|c| c.set(false));
    }

    let orig = ORIG_UNLOCK.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize) = unsafe { core::mem::transmute(orig) };
        unsafe { f(lock_ptr) };
    }

    if is_natives_lock && wardrobe::has_pending_work() && !IN_POST_UNLOCK.with(|c| c.get()) {
        IN_POST_UNLOCK.with(|c| c.set(true));
        wardrobe::try_dispatch_post_unlock();
        IN_POST_UNLOCK.with(|c| c.set(false));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(game_base: usize, tls_index: u32) {
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    BASE.store(game_base, Ordering::Release);
    logging::to_file("car-wardrobe.log");
    tracing::info!("Trunk Wardrobe {} (base {game_base:#x}, tls {tls_index})", env!("CARGO_PKG_VERSION"));

    if sdk::init(game_base, tls_index) {
        sdk::register_switch(
            "Car Trunk Wardrobe",
            "car_wardrobe.enabled",
            "Car Trunk Wardrobe",
            "Show a native 3D Wardrobe prompt at the back of your Personal Vehicle or last-driven car to open the game's Safehouse Wardrobe.",
            get_enabled,
            set_enabled,
        );
    } else {
        tracing::warn!("bbc_mods.dll is missing, the switch is not in Mod Settings");
    }

    let hook = hook_unlock as *const () as usize;
    unsafe { detour::install("script lock", game_base + RVA_UNLOCK, ENTRY_UNLOCK, hook, &ORIG_UNLOCK) };
}

#[cfg(test)]
mod tests {
    use super::rva::{Vec3, joaat, unpack_world_pos};

    #[test]
    fn rage9_packed_world_pos_unpacks_sectors() {
        let sx: u16 = (-73i16) as u16;
        let sy: u16 = (-173i16) as u16;
        let packed_sector = (sx as u32) | ((sy as u32) << 16);
        let raw = [(-3.5f32).to_bits(), 3.25f32.to_bits(), 2.0f32.to_bits(), packed_sector];
        let pos = unpack_world_pos(raw);
        assert!((pos.x - (-73.0 * 32.0 - 3.5)).abs() < 1e-4);
        assert!((pos.y - (-173.0 * 32.0 + 3.25)).abs() < 1e-4);
        assert!((pos.z - 2.0).abs() < 1e-4);
        assert!(pos.is_finite());
    }

    #[test]
    fn hashes_ignore_case() {
        assert_eq!(joaat("INPUT_CONTEXT_X"), joaat("input_context_x"));
        assert_eq!(Vec3::new(3.0, 4.0, 0.0).dist_2d(Vec3::ZERO), 5.0);
    }
}
