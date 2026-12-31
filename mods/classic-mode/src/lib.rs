//! Free combat, stealing any car, killing anyone, keeping a good reputation and a higher bank limit.

use std::sync::atomic::{AtomicBool, Ordering};

mod aim;
mod bank;
mod damage;
mod game;
mod input;
mod karma;
mod people;
mod vehicles;
mod weapon_select;
mod weapons;
mod zones;

use bank::BANK_LIMIT_ON;
use game::Placed;
use karma::{KARMA_RESET_APPLIED, reset_relationship_and_reputation_to_max};
use vehicles::STEAL_ARMORED_ON;
use zones::{LIFT_CALM_ZONES, apply_patches};

static KILL_ALLIES: AtomicBool = AtomicBool::new(false);
static KILL_ESSENTIAL: AtomicBool = AtomicBool::new(false);
static FREE_COMBAT_ON: AtomicBool = AtomicBool::new(false);
static STEAL_ANY_CAR_ON: AtomicBool = AtomicBool::new(false);
static FREE_KARMA_ON: AtomicBool = AtomicBool::new(false);
static RESET_KARMA_POSITIVE_ON: AtomicBool = AtomicBool::new(false);

fn steal_any_car_active() -> bool {
    STEAL_ANY_CAR_ON.load(Ordering::Relaxed) || FREE_COMBAT_ON.load(Ordering::Relaxed)
}

fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| {
        let s = v.trim();
        s == "1" || s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("yes")
    })
}

fn register_switches() {
    use mod_settings::switches::{Switch, register};
    let group = "Classic Mode";
    register(Switch {
        group,
        key: "classic_mode.free_combat",
        label: "Free combat",
        help: "Guns work everywhere: no-weapon areas, calm zones and protected targets no longer stop you.",
        get: || FREE_COMBAT_ON.load(Ordering::Acquire),
        set: |on| {
            FREE_COMBAT_ON.store(on, Ordering::Release);
            apply_patches();
        },
    });
    register(Switch {
        group,
        key: "classic_mode.steal_any_car",
        label: "Steal any car",
        help: "Every car can be taken with the normal break-in: showroom, race, event and neighborhood cars included. Armored vehicles stay locked. Also active with Free combat.",
        get: || STEAL_ANY_CAR_ON.load(Ordering::Acquire),
        set: |on| STEAL_ANY_CAR_ON.store(on, Ordering::Release),
    });
    register(Switch {
        group,
        key: "classic_mode.steal_armored",
        label: "Include armored vehicles",
        help: "With Steal any car: money transporters, armored police trucks and military armor can be broken into as well.",
        get: || STEAL_ARMORED_ON.load(Ordering::Acquire),
        set: |on| STEAL_ARMORED_ON.store(on, Ordering::Release),
    });
    register(Switch {
        group,
        key: "classic_mode.kill_essential",
        label: "Kill essential characters",
        help: "With Free combat: the other protagonist, companions and story characters can be hurt and killed.",
        get: || KILL_ESSENTIAL.load(Ordering::Acquire),
        set: |on| KILL_ESSENTIAL.store(on, Ordering::Release),
    });
    register(Switch {
        group,
        key: "classic_mode.kill_allies",
        label: "Kill mission allies",
        help: "With Free combat: allies on your side in a mission can be targeted too.",
        get: || KILL_ALLIES.load(Ordering::Acquire),
        set: |on| KILL_ALLIES.store(on, Ordering::Release),
    });
    register(Switch {
        group,
        key: "classic_mode.free_karma",
        label: "Free karma",
        help: "No negative reputation or relationship changes from what you do.",
        get: || FREE_KARMA_ON.load(Ordering::Acquire),
        set: |on| FREE_KARMA_ON.store(on, Ordering::Release),
    });
    register(Switch {
        group,
        key: "classic_mode.reset_karma_positive",
        label: "Reset karma & relationship to positive max",
        help: "Maxes Jason & Lucia's relationship (100/100) and resets all reputation/temperament stats to positive max immediately and on save load.",
        get: || RESET_KARMA_POSITIVE_ON.load(Ordering::Acquire),
        set: |on| {
            RESET_KARMA_POSITIVE_ON.store(on, Ordering::Release);
            if on {
                let _ = reset_relationship_and_reputation_to_max();
            } else {
                KARMA_RESET_APPLIED.store(false, Ordering::Release);
            }
        },
    });
    register(Switch {
        group,
        key: "classic_mode.bank_limit",
        label: "High bank limit",
        help: "The bank account holds up to $999 million in every chapter. After switching off, the limit stays high for as long as there is more money in the account than the game allows.",
        get: || BANK_LIMIT_ON.load(Ordering::Acquire),
        set: |on| {
            BANK_LIMIT_ON.store(on, Ordering::Release);
            bank::raise_limit(0);
        },
    });
}

pub fn install(base: usize) {
    if std::env::var("BBC_MOD_CLASSIC_MODE").is_ok_and(|v| v.trim() == "0") {
        return;
    }
    game::BASE.store(base, Ordering::Release);
    LIFT_CALM_ZONES.store(!env_on("BBC_MOD_KEEP_AREA_LOCKS"), Ordering::Release);
    for (switch, name) in [
        (&FREE_COMBAT_ON, "BBC_MOD_FREE_COMBAT"),
        (&STEAL_ANY_CAR_ON, "BBC_MOD_STEAL_ANY_CAR"),
        (&STEAL_ARMORED_ON, "BBC_MOD_STEAL_ARMORED"),
        (&KILL_ESSENTIAL, "BBC_MOD_KILL_ESSENTIAL"),
        (&KILL_ALLIES, "BBC_MOD_KILL_ALLIES"),
        (&FREE_KARMA_ON, "BBC_MOD_FREE_KARMA"),
        (&RESET_KARMA_POSITIVE_ON, "BBC_MOD_RESET_KARMA_POSITIVE"),
        (&BANK_LIMIT_ON, "BBC_MOD_BANK_LIMIT"),
    ] {
        switch.store(env_on(name), Ordering::Release);
    }
    register_switches();

    let parts = [
        karma::install,
        damage::install,
        input::install,
        weapons::install,
        weapon_select::install,
        aim::install,
        vehicles::install,
        zones::install,
        bank::install,
    ];
    let Placed { done, all } = parts.into_iter().map(|install| install(base)).fold(Placed::default(), |sum, part| sum + part);
    tracing::info!("classic-mode: {done} of {all} hooks placed");
}
