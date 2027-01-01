pub mod anim;
pub mod audio;
pub mod chainsaw;
pub mod dualsense;
pub mod haptics;
pub mod icon;
pub mod math;
pub mod rva;

use std::ffi::{c_char, c_void};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::{detour, language, logging, memory, sdk};

use crate::anim::{
    ORIG_POSE_UPDATE, ORIG_SECMO_INIT_NODE_FLAGS, ORIG_SECMO_SYNC_NODE_FLAGS, ORIG_SKEL_UPDATE, hook_pose_and_update_fused,
    hook_secmo_init_node_flags, hook_secmo_sync_node_flags, hook_skeleton_update,
};
use crate::chainsaw::{
    AUTO_GRANT, DS_HAPTICS_CHOICE, DS_TRIGGERS_ON, ENABLED, EQUIP_NOW_REQ, GORE_VFX_ON, HAPTICS_NAMES, RUMBLE_CHOICE,
    RUMBLE_NAMES, SLOT_CHOICE, SLOT_NAMES, VOLUME_CHOICE, VOLUME_NAMES, WEDGE_CHOICE, WEDGE_NAMES,
};
use crate::rva::{
    BASE, ENTRY_CR_SKELETON_POSE_UPDATE, ENTRY_CR_SKELETON_UPDATE, ENTRY_LOCALIZED_TEXT_RESOLVE, ENTRY_SECMO_INIT_NODE_FLAGS,
    ENTRY_SECMO_SYNC_NODE_FLAGS, ENTRY_UNLOCK, RVA_CR_SKELETON_POSE_UPDATE, RVA_CR_SKELETON_UPDATE, RVA_LOCALIZED_TEXT_RESOLVE,
    RVA_NATIVES_LOCK, RVA_SECMO_INIT_NODE_FLAGS, RVA_SECMO_SYNC_NODE_FLAGS, RVA_UNLOCK, verify_all_entries,
};

static INIT_ONCE: Once = Once::new();
static ORIG_UNLOCK: AtomicUsize = AtomicUsize::new(0);
static ORIG_LOCALIZED_TEXT_RESOLVE: AtomicUsize = AtomicUsize::new(0);
static LOGGED_TEXT_OVERRIDES: AtomicUsize = AtomicUsize::new(0);
static IN_TICK: AtomicBool = AtomicBool::new(false);
static LAST_TICK_FRAME: AtomicU32 = AtomicU32::new(u32::MAX);
static LAST_PAUSE_TICK_MS: AtomicU64 = AtomicU64::new(0);

unsafe extern "win64" fn hook_localized_text_resolve(this: *mut u8, override_str: *const c_char) {
    let orig = ORIG_LOCALIZED_TEXT_RESOLVE.load(Ordering::Acquire);
    if orig == 0 {
        return;
    }
    let f: unsafe extern "win64" fn(*mut u8, *const c_char) = unsafe { std::mem::transmute(orig) };

    unsafe { f(this, override_str) };

    if override_str.is_null() && memory::is_pointer(this as usize) {
        let hash = unsafe { std::ptr::read_unaligned(this.add(0x28) as *const u32) };
        if chainsaw::is_active_label_hash(hash) {
            let flags = unsafe { *this.add(0x2F) };
            let cur_ptr = unsafe { std::ptr::read_unaligned(this.add(0x10) as *const usize) };
            let b2d = unsafe { *this.add(0x2D) };
            let b2e = unsafe { *this.add(0x2E) };
            if (flags & 0x04) != 0 && memory::is_pointer(cur_ptr) {
                unsafe {
                    std::ptr::write_unaligned(
                        this.add(0x10) as *mut *const c_char,
                        if language::is_chinese() { c"电锯" } else { c"Chainsaw" }.as_ptr(),
                    );
                }
                if LOGGED_TEXT_OVERRIDES.fetch_add(1, Ordering::Relaxed) < 8 {
                    let prev_str = unsafe { std::ffi::CStr::from_ptr(cur_ptr as *const c_char) }.to_string_lossy();
                    tracing::info!(
                        "chainsaw[text]: CLocalizedText::Resolve(0x{hash:08X}) '{prev_str}' -> \"Chainsaw\" (flags=0x{flags:02X}, b2d=0x{b2d:02X}, b2e=0x{b2e:02X})"
                    );
                }
            } else if LOGGED_TEXT_OVERRIDES.fetch_add(1, Ordering::Relaxed) < 8 {
                tracing::warn!(
                    "chainsaw[text]: CLocalizedText::Resolve(0x{hash:08X}) skipped swap (flags=0x{flags:02X}, ptr={cur_ptr:#x}, b2d=0x{b2d:02X}, b2e=0x{b2e:02X})"
                );
            }
        }
    }
}

unsafe extern "win64" fn hook_unlock(lock: usize) {
    let base = BASE.load(Ordering::Relaxed);
    if base != 0 && lock == base + RVA_NATIVES_LOCK {
        let cur_frame = rva::game_frame_count();
        let last_frame = LAST_TICK_FRAME.load(Ordering::Relaxed);
        let should_run = if cur_frame != 0 && cur_frame != last_frame {
            true
        } else if cur_frame == 0 || rva::is_game_paused() {
            let now = ms();
            now.saturating_sub(LAST_PAUSE_TICK_MS.load(Ordering::Relaxed)) >= 100
        } else {
            false
        };

        if should_run && !IN_TICK.swap(true, Ordering::AcqRel) {
            let ran = chainsaw::tick_script_thread();
            if ran && cur_frame != 0 {
                LAST_TICK_FRAME.store(cur_frame, Ordering::Relaxed);
            }
            if cur_frame == 0 || rva::is_game_paused() {
                LAST_PAUSE_TICK_MS.store(ms(), Ordering::Relaxed);
            }
            IN_TICK.store(false, Ordering::Release);
        }
    }
    let orig = ORIG_UNLOCK.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(orig) };
        unsafe { f(lock) };
    }
}

extern "C" fn get_enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}
extern "C" fn set_enabled(v: bool) {
    ENABLED.store(v, Ordering::Release);
    if !v {
        chainsaw::shutdown_active();
    }
    chainsaw::refresh_dynamic_labels();
}

extern "C" fn get_auto_grant() -> bool {
    AUTO_GRANT.load(Ordering::Acquire)
}
extern "C" fn set_auto_grant(v: bool) {
    AUTO_GRANT.store(v, Ordering::Release);
}

extern "C" fn get_equip_now() -> bool {
    EQUIP_NOW_REQ.load(Ordering::Acquire)
}
extern "C" fn set_equip_now(v: bool) {
    if v && chainsaw::has_entered_gameplay() {
        EQUIP_NOW_REQ.store(true, Ordering::Release);
    }
}

extern "C" fn get_gore_vfx() -> bool {
    GORE_VFX_ON.load(Ordering::Acquire)
}
extern "C" fn set_gore_vfx(v: bool) {
    GORE_VFX_ON.store(v, Ordering::Release);
}

extern "C" fn rumble_values(ctx: *mut c_void, push: sdk::Push) {
    for &name in RUMBLE_NAMES {
        push(ctx, name.as_ptr(), name.len());
    }
}
extern "C" fn get_rumble_choice() -> usize {
    RUMBLE_CHOICE.load(Ordering::Acquire)
}
extern "C" fn set_rumble_choice(idx: usize) {
    RUMBLE_CHOICE.store(idx.min(RUMBLE_NAMES.len() - 1), Ordering::Release);
}

extern "C" fn ds_haptics_values(ctx: *mut c_void, push: sdk::Push) {
    for &name in HAPTICS_NAMES {
        push(ctx, name.as_ptr(), name.len());
    }
}
extern "C" fn get_ds_haptics_choice() -> usize {
    DS_HAPTICS_CHOICE.load(Ordering::Acquire)
}
extern "C" fn set_ds_haptics_choice(idx: usize) {
    DS_HAPTICS_CHOICE.store(idx.min(HAPTICS_NAMES.len() - 1), Ordering::Release);
    chainsaw::apply_haptics_setting();
}

extern "C" fn get_ds_triggers() -> bool {
    DS_TRIGGERS_ON.load(Ordering::Acquire)
}
extern "C" fn set_ds_triggers(v: bool) {
    DS_TRIGGERS_ON.store(v, Ordering::Release);
    chainsaw::on_ds_triggers_changed();
}

extern "C" fn volume_values(ctx: *mut c_void, push: sdk::Push) {
    for &name in VOLUME_NAMES {
        push(ctx, name.as_ptr(), name.len());
    }
}
extern "C" fn get_volume_choice() -> usize {
    VOLUME_CHOICE.load(Ordering::Acquire)
}
extern "C" fn set_volume_choice(idx: usize) {
    VOLUME_CHOICE.store(idx.min(VOLUME_NAMES.len() - 1), Ordering::Release);
    chainsaw::apply_volume_setting();
}

extern "C" fn slot_values(ctx: *mut c_void, push: sdk::Push) {
    for &name in SLOT_NAMES {
        push(ctx, name.as_ptr(), name.len());
    }
}
extern "C" fn get_slot_choice() -> usize {
    SLOT_CHOICE.load(Ordering::Acquire)
}
extern "C" fn set_slot_choice(idx: usize) {
    SLOT_CHOICE.store(idx.min(SLOT_NAMES.len() - 1), Ordering::Release);
    chainsaw::shutdown_active();
    chainsaw::refresh_dynamic_labels();
}

extern "C" fn wedge_values(ctx: *mut c_void, push: sdk::Push) {
    for &name in WEDGE_NAMES {
        push(ctx, name.as_ptr(), name.len());
    }
}
extern "C" fn get_wedge_choice() -> usize {
    WEDGE_CHOICE.load(Ordering::Acquire)
}
extern "C" fn set_wedge_choice(idx: usize) {
    WEDGE_CHOICE.store(idx.min(WEDGE_NAMES.len() - 1), Ordering::Release);
    chainsaw::invalidate_wheel_config();
}

fn register_mod_settings() {
    sdk::register_switch(
        "Chainsaw",
        "chainsaw.on",
        "Chainsaw Weapon",
        "Enables the playable gas Chainsaw on the native Weapon Wheel. Hold R2 / RT / LMB to rev & saw; hold L2+R2 / LT+RT / RMB+LMB for a wide horizontal sweep.",
        get_enabled,
        set_enabled,
    );
    sdk::register_switch(
        "Chainsaw",
        "chainsaw.equip_now",
        "Equip Chainsaw Now",
        "Grants and immediately equips the Chainsaw into your hands on unpause.",
        get_equip_now,
        set_equip_now,
    );
    sdk::register_choice(
        "Chainsaw",
        "chainsaw.slot",
        "Weapon Wheel Slot",
        "Select which standalone weapon slot becomes the Chainsaw (Standalone keeps your Hunting Knife untouched).",
        slot_values,
        get_slot_choice,
        set_slot_choice,
    );
    sdk::register_choice(
        "Chainsaw",
        "chainsaw.wedge",
        "Weapon Wheel Wedge",
        "Choose whether the standalone Chainsaw cycles inside the Melee wedge alongside your Knife or occupies the Longarm wedge.",
        wedge_values,
        get_wedge_choice,
        set_wedge_choice,
    );
    sdk::register_switch(
        "Chainsaw",
        "chainsaw.auto_grant",
        "Auto-Grant to Weapon Wheel",
        "Automatically adds the Chainsaw's Weapon Wheel slot to your inventory when loading into freeroam.",
        get_auto_grant,
        set_auto_grant,
    );
    sdk::register_choice(
        "Chainsaw",
        "chainsaw.volume",
        "2-Stroke Engine Volume",
        "Volume of the pull-start, 2-stroke idle, rev scream, and cutting audio.",
        volume_values,
        get_volume_choice,
        set_volume_choice,
    );
    sdk::register_switch(
        "Chainsaw",
        "chainsaw.vfx",
        "Blood & Spark VFX",
        "Triggers native in-game blood spray, wound decals, vehicle metal sparks, and 2-stroke exhaust smoke.",
        get_gore_vfx,
        set_gore_vfx,
    );
    sdk::register_choice(
        "Chainsaw",
        "chainsaw.rumble_level",
        "Controller Rumble",
        "Vibration strength (Off / Low / Medium / High) when revving and sawing through targets on DualSense, Xbox, and Bluetooth controllers.",
        rumble_values,
        get_rumble_choice,
        set_rumble_choice,
    );
    sdk::register_choice(
        "Chainsaw",
        "chainsaw.ds_haptics",
        "DualSense HD Haptics",
        "Strength of 48 kHz DualSense USB voice-coil haptic feedback for pull-start, engine throb, flesh cuts, and sparks.",
        ds_haptics_values,
        get_ds_haptics_choice,
        set_ds_haptics_choice,
    );
    sdk::register_switch(
        "Chainsaw",
        "chainsaw.ds_triggers",
        "DualSense Adaptive Triggers",
        "Drives L2/R2 adaptive trigger resistance and throttle/cutting vibration on PlayStation DualSense controllers.",
        get_ds_triggers,
        set_ds_triggers,
    );
}

unsafe fn install_hooks(base: usize) {
    use detour::install;
    let at = |function: *const ()| function as usize;
    let hooks: [(&str, usize, &[u8], usize, &AtomicUsize); 6] = [
        ("skeleton", RVA_CR_SKELETON_UPDATE, ENTRY_CR_SKELETON_UPDATE, at(hook_skeleton_update as _), &ORIG_SKEL_UPDATE),
        (
            "pose",
            RVA_CR_SKELETON_POSE_UPDATE,
            ENTRY_CR_SKELETON_POSE_UPDATE,
            at(hook_pose_and_update_fused as _),
            &ORIG_POSE_UPDATE,
        ),
        ("script lock", RVA_UNLOCK, ENTRY_UNLOCK, at(hook_unlock as _), &ORIG_UNLOCK),
        (
            "texts",
            RVA_LOCALIZED_TEXT_RESOLVE,
            ENTRY_LOCALIZED_TEXT_RESOLVE,
            at(hook_localized_text_resolve as _),
            &ORIG_LOCALIZED_TEXT_RESOLVE,
        ),
        (
            "cloth update",
            RVA_SECMO_SYNC_NODE_FLAGS,
            ENTRY_SECMO_SYNC_NODE_FLAGS,
            at(hook_secmo_sync_node_flags as _),
            &ORIG_SECMO_SYNC_NODE_FLAGS,
        ),
        (
            "cloth start",
            RVA_SECMO_INIT_NODE_FLAGS,
            ENTRY_SECMO_INIT_NODE_FLAGS,
            at(hook_secmo_init_node_flags as _),
            &ORIG_SECMO_INIT_NODE_FLAGS,
        ),
    ];
    let count = hooks.len();
    let installed = hooks
        .into_iter()
        .filter(|(name, rva, entry, hook, original)| unsafe { install(name, base + rva, entry, *hook, original) })
        .count();
    tracing::info!("{installed} of {count} hooks installed");
}

#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(base: usize, tls_index: u32) {
    INIT_ONCE.call_once(|| {
        logging::to_file("chainsaw.log");
        tracing::info!("Chainsaw {} (base {base:#x}, tls {tls_index})", env!("CARGO_PKG_VERSION"));
        BASE.store(base, Ordering::Release);

        if !sdk::init(base, tls_index) {
            tracing::warn!("not installed: bbc_mods.dll is missing");
            return;
        }
        if !verify_all_entries(base) {
            return;
        }

        register_mod_settings();
        chainsaw::apply_volume_setting();
        chainsaw::apply_haptics_setting();
        chainsaw::refresh_dynamic_labels();

        unsafe { install_hooks(base) };
        let icon = icon::install(base);
        let (pad, triggers) = dualsense::install_pad_hook(base);
        tracing::info!("icon: {icon}, controller: {pad}, adaptive triggers: {triggers}");
    });
}
