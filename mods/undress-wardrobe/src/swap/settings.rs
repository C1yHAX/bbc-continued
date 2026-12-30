use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};

use bbc_runtime::folders;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
}

pub const LEADS: usize = 2;

const LUCIA_AS: &[Character] = &[
    Character { id: "lucia", name: "Lucia (herself)", key: 0 },
    Character { id: "mandy", name: "Mandy", key: 0x9546_0bfd_b390_7738 },
    Character { id: "vicki", name: "Vicki", key: 0x6307_3d1e_e4a0_783a },
];
const JASON_AS: &[Character] = &[
    Character { id: "jason", name: "Jason (himself)", key: 0 },
    Character { id: "cal", name: "Cal", key: 0x78b2_6fde_4636_0cd8 },
    Character { id: "boobie", name: "Boobie Ike", key: 0x1ac3_3233_2a7e_7c3f },
    Character { id: "drequan", name: "Dre'Quan", key: 0x7bec_e054_2858_499b },
    Character { id: "raul", name: "Raul", key: 0x0520_920f_df95_1443 },
    Character { id: "brian", name: "Brian Heder", key: 0xb691_2a80_ed6c_91a8 },
];

pub fn roster(lead: usize) -> &'static [Character] {
    if lead == 0 { LUCIA_AS } else { JASON_AS }
}

static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static PICKED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static RESTORE: AtomicBool = AtomicBool::new(false);
static PLACES: AtomicBool = AtomicBool::new(false);
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static FILE: Mutex<()> = Mutex::new(());

pub fn character_index(lead: usize) -> usize {
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    match SESSION_LOOK[lead].load(Relaxed) {
        usize::MAX => LOOK[lead].load(Relaxed),
        n => n,
    }
}

static SESSION_LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(usize::MAX), AtomicUsize::new(usize::MAX)];

pub fn wardrobe(lead: usize) -> Wardrobe {
    if lead == 0 { Wardrobe::Auto } else { Wardrobe::On }
}

pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; Character Swap. The menu (pause menu > Mod Settings > Undress) writes this file. Changes made here count at once.
; mod: on, or off (everyone as the game has them).
; lucia: lucia (herself), mandy or vicki.   lucia_look: number of that character's outfit, from 0.
; jason: jason (himself), cal, boobie, drequan, raul or brian.   jason_look: as above.
; wardrobe, jason_wardrobe: on (the game's wardrobe and shops change the outfit) or off (always the outfit above).
; swap_places: on, the character somebody plays as wears their looks in scenes, or off.
; The other lines are the mod's own notes.
";

fn file() -> PathBuf {
    folders::root().join("character-swap.ini")
}

fn text_now() -> String {
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_look_picked = {}\r\njason_look_picked = {}\r\n",
        if restore() { "off" } else { "on" },
        character(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        character(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        if look_picked(0) { "yes" } else { "no" },
        if look_picked(1) { "yes" } else { "no" },
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} look {}, wardrobe {:?}, Jason as {} look {}, wardrobe {:?}, swap places {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        look(0),
        wardrobe(0),
        character(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" }
    )
}

/// Takes over what somebody has changed in the file.
pub fn reload() {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file();
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    let before = summary();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        let named = |lead: usize| roster(lead).iter().position(|c| c.id == v);
        match k.as_str() {
            "mod" => RESTORE.store(matches!(v.as_str(), "off" | "0"), Relaxed),
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "lucia_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "lucia_look_picked" => PICKED[0].store(matches!(v.as_str(), "yes" | "on" | "1"), Relaxed),
            "jason_look_picked" => PICKED[1].store(matches!(v.as_str(), "yes" | "on" | "1"), Relaxed),
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = named(0) {
                    CHARACTER[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    CHARACTER[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    let after = summary();
    if after != before {
        tracing::info!("character swap: {after}");
    }
}

pub fn set_look(lead: usize, n: usize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    LOOK[lead].store(n.min(63), Relaxed);
    WARDROBE[lead].store(0, Relaxed);
    PICKED[lead].store(true, Relaxed);
    save();
}

pub fn set_look_session(lead: usize, n: usize) {
    SESSION_LOOK[lead].store(n.min(63), Relaxed);
}

pub fn look_picked(lead: usize) -> bool {
    PICKED[lead].load(Relaxed)
}

pub fn set_look_default(lead: usize, n: usize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    LOOK[lead].store(n.min(63), Relaxed);
    save();
}

pub fn set_character(lead: usize, index: usize) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    CHARACTER[lead].store(index.min(roster(lead).len() - 1), Relaxed);
    LOOK[lead].store(0, Relaxed);
    SESSION_LOOK[lead].store(usize::MAX, Relaxed);
    PICKED[lead].store(false, Relaxed);
    if character(lead).key != 0 {
        SWAPPED[lead].store(true, Relaxed);
    }
    save();
}

pub fn set_wardrobe(lead: usize, w: Wardrobe) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    WARDROBE[lead].store(
        match w {
            Wardrobe::Off => 0,
            Wardrobe::On => 1,
            Wardrobe::Auto => 2,
        },
        Relaxed,
    );
    save();
}

pub fn set_swap_places(on: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    PLACES.store(on, Relaxed);
    save();
}

pub fn set_restore(off: bool) {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    RESTORE.store(off, Relaxed);
    save();
}

fn save() {
    let path = file();
    let tmp = path.with_extension("ini.new");
    if std::fs::write(&tmp, text_now()).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}
