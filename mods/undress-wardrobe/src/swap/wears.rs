use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use bbc_runtime::detour;
use bbc_runtime::memory::{read, read_bytes};

use super::hook::{self, Regs};
use super::settings::{self, Wardrobe};

const MAP_COUNT: usize = 0x076d_5cd4;
const MAP_BUCKETS: usize = 0x076d_5cd8;
const IN_USE: usize = 0x076d_5cc0;
const RECORDS: usize = 0x076d_5c98;
const STRIDE: usize = 0x076d_5ca0;
const BUCKET: usize = 0x58;
const NO_MODEL: u32 = 0x3f_ffff;

const LOCAL_PLAYER: usize = 0x0ab5_6e38;
const CREATE_PLAYER: usize = 0x0267_38d0;
const CREATE_PLAYER_PROLOGUE: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00];
const APPLY_OUTFIT: usize = 0x0277_8520;
const APPLY_OUTFIT_PROLOGUE: [u8; 19] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const BUILD_PED: usize = 0x00dc_3fb0;
const BUILD_PED_PROLOGUE: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];
const WRAPPER_DRESS_SITE: usize = 0x019e_4ec8;
const EVERY_FRAME_SITE: usize = 0x021f_1fe4;
const EVERY_FRAME_TARGET: usize = 0x00c4_ce10;
const DEFAULT_LOOK: usize = 0x05b5_6080;
const LOAD_LOOK: usize = 0x05ba_fa20;
const REQUEST_LOOK_ASYNC: usize = 0x007a_0f90;
const REQUEST_LOOK_ASYNC_PROLOGUE: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38];
const OUTFIT_DEP_REMOVE: usize = 0x023c_ccf0;
const OUTFIT_DEP_REMOVE_PROLOGUE: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58];
const OUTFIT_DEP_HAS_SLOT: usize = 0x023c_d160;
const OUTFIT_DEP_HAS_SLOT_PROLOGUE: [u8; 16] =
    [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
const OUTFIT_RECORD_OF: usize = 0x0277_8940;
const DRESS: usize = 0x019e_4e60;
const RECORD_WARDROBE: usize = 0x21c;
const MOST_LOOKS: usize = 128;

const LUCIA_KEY: u64 = 0x6b13_b6b4_3f95_9856;
const JASON_KEY: u64 = 0xfbf1_dae4_1545_b75d;

#[rustfmt::skip]
const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

static BASE: AtomicUsize = AtomicUsize::new(0);
static WEARS_SAID: AtomicU64 = AtomicU64::new(0);
static WEARS_LAST: Mutex<Option<((u64, [u8; 12], u8, u32), std::time::Instant)>> = Mutex::new(None);
static WEARS_SKIPPED: AtomicU64 = AtomicU64::new(0);
const WEARS_RUN: std::time::Duration = std::time::Duration::from_millis(1000);
type Pieces = Vec<(u32, u32)>;
static PIECES_SEEN: Mutex<Vec<((u32, u32), Option<Pieces>)>> = Mutex::new(Vec::new());
static GUARDED: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
static IN_TICK: AtomicBool = AtomicBool::new(false);
static TICKS: AtomicU64 = AtomicU64::new(0);

pub const NOT_YET: usize = 0;
pub const READY: usize = 1;
pub const NO_LOOKS: usize = 2;
pub const NOT_FOUND: usize = 3;

pub struct Lead {
    index: usize,
    name: &'static str,
    key: u64,
    record: AtomicUsize,
    number: AtomicUsize,
    own_look: AtomicUsize,
    look: AtomicUsize,
    other: AtomicU64,
    other_number: AtomicUsize,
    other_record: AtomicUsize,
    stand_in_asked: AtomicBool,
    filed: AtomicUsize,
    looks: AtomicUsize,
    status: AtomicUsize,
    busy: AtomicBool,
    loaded: AtomicBool,
    wearing_pieces: Mutex<Pieces>,
    seen: Mutex<Option<(u64, usize, bool)>>,
}

impl Lead {
    const fn new(index: usize, name: &'static str, key: u64) -> Lead {
        Lead {
            index,
            name,
            key,
            record: AtomicUsize::new(0),
            number: AtomicUsize::new(NO_MODEL as usize),
            own_look: AtomicUsize::new(0),
            look: AtomicUsize::new(0),
            other: AtomicU64::new(0),
            other_number: AtomicUsize::new(NO_MODEL as usize),
            other_record: AtomicUsize::new(0),
            stand_in_asked: AtomicBool::new(false),
            filed: AtomicUsize::new(0),
            looks: AtomicUsize::new(0),
            status: AtomicUsize::new(NOT_YET),
            busy: AtomicBool::new(false),
            loaded: AtomicBool::new(true),
            wearing_pieces: Mutex::new(Vec::new()),
            seen: Mutex::new(None),
        }
    }
}

static LEADS: [Lead; settings::LEADS] = [Lead::new(0, "Lucia", LUCIA_KEY), Lead::new(1, "Jason", JASON_KEY)];

pub fn looks(lead: usize) -> usize {
    let l = &LEADS[lead];
    if l.other.load(Relaxed) == settings::character(lead).key { l.looks.load(Relaxed) } else { 0 }
}

fn at(rva: usize) -> usize {
    BASE.load(Relaxed) + rva
}

#[derive(Clone, Copy)]
struct Model {
    number: u32,
    record: usize,
}

fn record_of(number: u32) -> Option<usize> {
    if number == NO_MODEL {
        return None;
    }
    let in_use = read::<u64>(at(IN_USE))? as usize;
    if read::<u8>(in_use + (number >> 3) as usize)? >> (number & 7) & 1 == 0 {
        return None;
    }
    let records = read::<u64>(at(RECORDS))? as usize;
    let stride = read::<u32>(at(STRIDE))? as usize;
    if records == 0 {
        return None;
    }
    let record = read::<u64>(records + number as usize * stride)? as usize;
    (record != 0).then_some(record)
}

fn lookup(key: u64) -> Option<Model> {
    let buckets = u64::from(read::<u32>(at(MAP_COUNT))?);
    if key == 0 || buckets == 0 {
        return None;
    }
    let bucket = at(MAP_BUCKETS) + (key % buckets) as usize * BUCKET;
    let entries = (read::<u32>(bucket + 4)? as usize).min(1 << 20);
    let (keys, numbers) = (read::<u64>(bucket + 8)? as usize, read::<u64>(bucket + 0x18)? as usize);
    let i = (0..entries).find(|&i| read::<u64>(keys + i * 8) == Some(key))?;
    let number = read::<u32>(numbers + i * 4)? & NO_MODEL;
    Some(Model { number, record: record_of(number)? })
}

fn local_player() -> u64 {
    read::<u64>(at(LOCAL_PLAYER)).unwrap_or(0)
}

type DefaultLook = unsafe extern "C" fn(*mut u8, u32, u32);
type LoadLook = unsafe extern "C" fn(*mut u8, u32, *const u8, u8);
type RequestLookAsync = unsafe extern "win64" fn(*mut u8, *const u32, *const u8, *const u32, u8, u8, u8, *const [u8; 16]);
type OutfitDepHasSlot = unsafe extern "win64" fn(usize, u32) -> u8;
type OutfitRecordOf = unsafe extern "C" fn(*const u8) -> u64;
type Dress = unsafe extern "C" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8;

#[repr(C, align(16))]
struct AlignedZero16([u8; 16]);

fn default_look() -> DefaultLook {
    unsafe { std::mem::transmute(at(DEFAULT_LOOK)) }
}
fn load_look() -> LoadLook {
    unsafe { std::mem::transmute(at(LOAD_LOOK)) }
}
fn request_look_async() -> RequestLookAsync {
    unsafe { std::mem::transmute(at(REQUEST_LOOK_ASYNC)) }
}
fn outfit_dep_has_slot() -> OutfitDepHasSlot {
    unsafe { std::mem::transmute(at(OUTFIT_DEP_HAS_SLOT)) }
}

fn look_of(number: u32, index: usize) -> ([u8; 16], u32) {
    let mut look = [0u8; 16];
    unsafe { default_look()(look.as_mut_ptr(), number, index as u32) };
    (look, u32::from_le_bytes([look[4], look[5], look[6], look[7]]))
}

fn ask_files(number: u32, look: usize) {
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    unsafe { load_look()(out.as_mut_ptr(), number, look as *const u8, 1) };
}

fn ask_files_async(number: u32, look: usize) {
    if number == NO_MODEL || look < 0x1_0000 {
        return;
    }
    let mut look12 = [0u8; 12];
    if !read_bytes(look, &mut look12) || u32::from_le_bytes([look12[0], look12[1], look12[2], look12[3]]) == 0 {
        return;
    }
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    out[4..8].copy_from_slice(&number.to_le_bytes());
    out[8..20].copy_from_slice(&look12);
    out[0x12] = 1;
    out[0x15] = 1;
    let zero: u32 = 0;
    let zeros16 = AlignedZero16([0u8; 16]);
    unsafe {
        request_look_async()(out.as_mut_ptr(), &number, out.as_ptr().add(8), &zero, 1, 1, 1, &zeros16.0);
    }
}

impl Lead {
    fn known(&self) -> bool {
        if self.record.load(Relaxed) != 0 {
            return true;
        }
        let Some(own) = lookup(self.key) else {
            return false;
        };
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        if self.record.load(Relaxed) == 0 {
            let look: &'static mut [u8; 16] = Box::leak(Box::new(look_of(own.number, 0).0));
            self.own_look.store(look.as_ptr() as usize, Relaxed);
            self.number.store(own.number as usize, Relaxed);
            self.record.store(own.record, Relaxed);
        }
        self.busy.store(false, Relaxed);
        true
    }

    fn wearing(&self) -> bool {
        let key = settings::character(self.index).key;
        if key == 0 || settings::restore() || !self.known() {
            return false;
        }
        if self.other.load(Relaxed) == key {
            return self.status.load(Relaxed) == READY;
        }
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        let taken = self.take(key);
        self.busy.store(false, Relaxed);
        taken
    }

    fn take(&self, key: u64) -> bool {
        let who = settings::character(self.index).name;
        self.other_number.store(NO_MODEL as usize, Relaxed);
        self.other_record.store(0, Relaxed);
        let Some(other) = lookup(key) else {
            self.looks.store(0, Relaxed);
            self.status.store(NOT_FOUND, Relaxed);
            self.other.store(key, Relaxed);
            tracing::debug!(
                "{} wears: {who} (key {key:#018x}) is not among the game's models: left as the game has them",
                self.name
            );
            return false;
        };
        let filed = read::<u32>(other.record + RECORD_WARDROBE).unwrap_or(0);
        let mut count = 0;
        let mut first = 0u32;
        while filed != 0 && count < MOST_LOOKS {
            let (look, under) = look_of(other.number, count);
            let id = u32::from_le_bytes([look[0], look[1], look[2], look[3]]);
            if under != filed || (count > 0 && id == first) {
                break;
            }
            if count == 0 {
                first = id;
            }
            count += 1;
        }
        if count == 0 {
            self.looks.store(0, Relaxed);
            self.status.store(NO_LOOKS, Relaxed);
            self.other.store(key, Relaxed);
            tracing::debug!(
                "{} wears: {who} (model {}) has no looks of its own (filed under {filed:#010x}): cannot be worn, left as the game has them",
                self.name,
                other.number
            );
            return false;
        }
        let bikini = (0..count).find(|&i| {
            let (l, _) = look_of(other.number, i);
            look_pieces(l.as_ptr() as u64).is_some_and(|p| p.iter().any(|(c, _)| BIKINI_PIECES.contains(c)))
        });
        BIKINI[self.index].store(bikini.unwrap_or(usize::MAX), Relaxed);
        if let Some(b) = bikini {
            tracing::debug!("{} wears: {who}'s bikini is look {b}", self.name);
        }
        let index = settings::look(self.index).min(count - 1);
        let (new, _) = look_of(other.number, index);
        let look = match self.look.load(Relaxed) {
            0 => {
                let fresh: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
                self.look.store(fresh.as_ptr() as usize, Relaxed);
                fresh.as_ptr() as usize
            }
            there => there,
        };
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        ask_files(self.number.load(Relaxed) as u32, look);
        self.note_pieces(look, who);
        self.filed.store(filed as usize, Relaxed);
        self.looks.store(count, Relaxed);
        self.other_number.store(other.number as usize, Relaxed);
        self.other_record.store(other.record, Relaxed);
        self.stand_in_asked.store(false, Relaxed);
        self.status.store(READY, Relaxed);
        self.other.store(key, Relaxed);
        tracing::debug!(
            "{} wears: peds of {}'s model {} (record {:#x}) are dressed as {who} in {:02x?} (model {}, look {index} of {count}); its files were asked for",
            self.name,
            self.name,
            self.number.load(Relaxed),
            self.record.load(Relaxed),
            &new[..12],
            other.number
        );
        true
    }

    fn dress_player(&self, look: usize, what: &str) {
        let player = local_player();
        if player == 0 || read::<u64>(player as usize + 0x20) != Some(self.record.load(Relaxed) as u64) {
            tracing::debug!("  the player is not {} now: it shows when the game next dresses them", self.name);
            return;
        }
        let (record_of, dress): (OutfitRecordOf, Dress) =
            unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
        let record = unsafe { record_of(look as *const u8) } as usize;
        let Some(token) = read::<u64>(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
            tracing::warn!("  the outfit record of {what} was not found: it shows when the game next dresses them");
            return;
        };
        let blocks = [[0u8; 32]; 2];
        let done = unsafe { dress(player, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
        tracing::debug!(
            "  the game was asked to dress the player's ped at {player:#x} in {what}: {}",
            if done != 0 { "taken" } else { "refused" }
        );
    }

    fn put_on(&self) {
        if !self.wearing() {
            return;
        }
        let Some(other) = lookup(self.other.load(Relaxed)) else {
            return;
        };
        let count = self.looks.load(Relaxed).max(1);
        let index = settings::look(self.index).min(count - 1);
        let (new, under) = look_of(other.number, index);
        if under as usize != self.filed.load(Relaxed) {
            tracing::debug!(
                "{} wears: {} has no look {index}: the look stays as it is",
                self.name,
                settings::character(self.index).name
            );
            return;
        }
        let look = self.look.load(Relaxed);
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        ask_files(self.number.load(Relaxed) as u32, look);
        self.note_pieces(look, settings::character(self.index).name);
        tracing::debug!(
            "{} wears: the look is now {:02x?} ({}, look {index})",
            self.name,
            &new[..12],
            settings::character(self.index).name
        );
        self.dress_player(look, "the other look");
    }

    fn take_off(&self) {
        let own = self.own_look.load(Relaxed);
        if !self.known() || own == 0 {
            return;
        }
        ask_files(self.number.load(Relaxed) as u32, own);
        self.dress_player(own, "their own default look");
    }

    fn files_this_session(&self, look: u64) {
        if self.loaded.swap(true, Relaxed) || look == 0 {
            return;
        }
        ask_files(self.number.load(Relaxed) as u32, look as usize);
        tracing::debug!("{} wears: a new session: the look's files were asked for again", self.name);
    }

    fn worn(&self, appearance: u64) -> Option<u64> {
        if appearance < 0x1_0000 {
            return None;
        }
        let filed = read::<u32>(appearance as usize + 4)?;
        let composed = read::<u8>(appearance as usize + 8).is_some_and(|k| k & 0xf == 3);
        if !self.wearing() {
            let own = self.own_look.load(Relaxed) as u64;
            if !composed || own == 0 || !settings::swapped(self.index) {
                return None;
            }
            let pieces = look_pieces(appearance)?;
            if self.index == 0 {
                if lucias_body(&pieces) || part_of_hers(&pieces) || !has_other_character_body(&pieces) {
                    return None;
                }
                return Some(own);
            }
            let whole = look_pieces(own)?;
            let held = whole.iter().filter(|p| pieces.contains(p)).count();
            let bodiless = !whole.is_empty() && held * 3 < whole.len() * 2;
            let id = read::<u32>(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    tracing::debug!(
                        "{} wears: the game's outfit id {id:#010x} filed {filed:#010x} ({} pieces) holds {held} of his own default look's {}: {}",
                        self.name,
                        pieces.len(),
                        whole.len(),
                        if bodiless { "no body in it, his own default look is put on in its place" } else { "left as it is" }
                    );
                }
            }
            return bodiless.then_some(own);
        }
        if composed {
            let mode = settings::wardrobe(self.index);
            if mode == Wardrobe::Off && self.undress_only(appearance) {
                if UNDRESS_SAID.fetch_add(1, Relaxed) < 50 {
                    tracing::debug!("{} wears: an outfit of the worn look's own pieces only (Undress): let through", self.name);
                }
                return None;
            }
            if mode != Wardrobe::Off {
                let pieces = look_pieces(appearance);
                let hers = self.index == 0 && pieces.as_ref().is_some_and(|p| lucias_body_besides_added_nude(p));
                let (held, of) = pieces.as_ref().map_or((0, 0), |p| self.of_worn(p));
                let has_body = pieces.as_ref().is_some_and(|p| has_swapped_body(self.other.load(Relaxed), p));
                let bodiless = pieces.is_some() && of > 0 && !hers && !has_body && held * 3 < of * 2;
                let through = match mode {
                    Wardrobe::On => !bodiless,
                    _ => !hers && !bodiless,
                };
                if through {
                    return None;
                }
                if bodiless {
                    let id = read::<u32>(appearance as usize).unwrap_or(0);
                    if let Ok(mut said) = GUARDED.lock() {
                        if !said.contains(&(id, filed)) && said.len() < 4096 {
                            said.push((id, filed));
                            tracing::debug!(
                                "{} wears: the game's outfit id {id:#010x} filed {filed:#010x} holds no body ({held} of the worn look's {of} pieces): the worn look is put on in its place",
                                self.name
                            );
                        }
                    }
                }
            }
        }
        if read::<u8>(appearance as usize + 8).is_some_and(|k| k & 0xf == 1) {
            let id = read::<u32>(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    tracing::debug!(
                        "{} wears: a piece the game adds by itself ({id:08x}:{filed:08x}, a look of kind 1) is left to the game",
                        self.name
                    );
                }
            }
            return None;
        }
        (filed as usize != self.filed.load(Relaxed)).then(|| self.look.load(Relaxed) as u64)
    }

    fn played(&self) -> bool {
        let key = settings::character(self.index).key;
        settings::swap_places()
            && key != 0
            && !settings::restore()
            && self.other.load(Relaxed) == key
            && self.status.load(Relaxed) == READY
    }

    fn stand_in(&self, appearance: u64) -> Option<u64> {
        let own = self.own_look.load(Relaxed) as u64;
        if own == 0 || appearance < 0x1_0000 {
            return None;
        }
        if read::<u8>(appearance as usize + 8)? & 0xf != 4
            || read::<u32>(appearance as usize + 4)? == read::<u32>(own as usize + 4)?
        {
            return None;
        }
        Some(own)
    }

    fn stand_in_files(&self) {
        let (number, own) = (self.other_number.load(Relaxed), self.own_look.load(Relaxed));
        if number == NO_MODEL as usize || own == 0 || self.stand_in_asked.swap(true, Relaxed) {
            return;
        }
        ask_files(number as u32, own);
        tracing::debug!(
            "swap places: {}'s own look's files were asked for, for {}'s model {number}",
            self.name,
            settings::character(self.index).name
        );
    }

    fn undress_only(&self, appearance: u64) -> bool {
        let Some(pieces) = look_pieces(appearance) else { return false };
        let Ok(worn) = self.wearing_pieces.lock() else { return false };
        !pieces.is_empty() && !worn.is_empty() && pieces.iter().all(|p| worn.contains(p) || ADDED_NUDE.contains(&p.0))
    }

    fn of_worn(&self, pieces: &[(u32, u32)]) -> (usize, usize) {
        match self.wearing_pieces.lock() {
            Ok(worn) => (worn.iter().filter(|p| pieces.contains(p)).count(), worn.len()),
            Err(_) => (0, 0),
        }
    }

    fn note_pieces(&self, look: usize, _who: &str) {
        let pieces = look_pieces(look as u64).unwrap_or_default();
        if let Ok(mut held) = self.wearing_pieces.lock() {
            *held = pieces;
        }
    }
}
fn lead_of_record(record: u64) -> Option<&'static Lead> {
    LEADS.iter().find(|l| l.known() && l.record.load(Relaxed) as u64 == record)
}

static PLACES_SAID: AtomicU64 = AtomicU64::new(0);

fn swap_in(lead: &Lead, regs: &mut Regs, what: &str, ped: u64) {
    let appearance = regs.rdx;
    let stand_in = lead.stand_in(appearance);
    if stand_in.is_some() {
        lead.stand_in_files();
    }
    if PLACES_SAID.fetch_add(1, Relaxed) < 3000 {
        let who = settings::character(lead.index).name;
        if appearance < 0x1_0000 {
            tracing::debug!("swap places: a ped of {who}'s model is {what} with no look given: left as it is (ped {ped:#x})");
        } else {
            tracing::debug!(
                "swap places: a ped of {who}'s model is {what} {} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x})",
                if stand_in.is_some() {
                    format!("as {}, in {}'s own default look", lead.name, lead.name)
                } else {
                    "in a look left as it is".to_string()
                },
                read::<u32>(appearance as usize).unwrap_or(0),
                read::<u32>(appearance as usize + 4).unwrap_or(0),
                read::<u32>(appearance as usize + 8).unwrap_or(0),
                regs.ret.wrapping_sub(BASE.load(Relaxed) as u64)
            );
        }
    }
    if let Some(own) = stand_in {
        regs.rdx = own;
    }
}

const BIKINI_PIECES: [u32; 2] = [0x662d_9bf7, 0x191c_995c];
static BIKINI: [AtomicUsize; settings::LEADS] = [AtomicUsize::new(usize::MAX), AtomicUsize::new(usize::MAX)];
static UNDRESS_SAID: AtomicU64 = AtomicU64::new(0);

static WEAR_REQ: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static WEAR_ASKED: AtomicBool = AtomicBool::new(false);
static WEAR_TRIES: AtomicUsize = AtomicUsize::new(0);
const VICKI_KEY: u64 = 0x6307_3d1e_e4a0_783a;
const MANDY_KEY: u64 = 0x9546_0bfd_b390_7738;
const VICKI_STAGE_LOOK: u32 = 0x738a_b724;
const MANDY_NIPPLE_KEY: u64 = 0x60c2_ed33_168c_a0ab;
const VICKI_GENITAL_KEY: u64 = 0x701b_45ec_e9ee_f895;

static MANDY_NIPPLE_FILES: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static MANDY_NIPPLE_LOADED: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static VICKI_GENITAL_FILES: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static VICKI_GENITAL_LOADED: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];

pub fn load_mandy_nipple_files(lead: usize) {
    if MANDY_NIPPLE_LOADED.get(lead).is_some_and(|l| l.load(Relaxed)) {
        return;
    }
    if let Some(f) = MANDY_NIPPLE_FILES.get(lead) {
        f.store(true, Relaxed);
    }
}

pub fn load_vicki_genital_files(lead: usize) {
    if VICKI_GENITAL_LOADED.get(lead).is_some_and(|l| l.load(Relaxed)) {
        return;
    }
    if let Some(f) = VICKI_GENITAL_FILES.get(lead) {
        f.store(true, Relaxed);
    }
}

fn ask_all_looks_of(lead: &Lead, key: u64, label: &str) -> bool {
    let Some(src) = lookup(key) else {
        return false;
    };
    let lead_num = lead.number.load(Relaxed) as u32;
    let filed = read::<u32>(src.record + RECORD_WARDROBE).unwrap_or(0);
    let mut count = 0usize;
    let mut first = 0u32;
    while count < 64 {
        let (l, under) = look_of(src.number, count);
        let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
        if (filed != 0 && under != filed) || (count > 0 && id == first) {
            break;
        }
        if count == 0 {
            first = id;
        }
        ask_files_async(lead_num, l.as_ptr() as usize);
        if src.number != lead_num {
            ask_files_async(src.number, l.as_ptr() as usize);
        }
        count += 1;
    }
    tracing::debug!(
        "{}: {label} pack ({key:016x}, model {}, filed 0x{filed:08x}, {count} look(s)) files asked for (async)",
        lead.name,
        src.number
    );
    true
}

pub fn wear_outfit(lead: usize) {
    WEAR_ASKED.store(false, Relaxed);
    WEAR_TRIES.store(0, Relaxed);
    if let Some(r) = WEAR_REQ.get(lead) {
        r.store(true, Relaxed);
    }
}

fn wanted_look(lead: &Lead, key: u64) -> Option<usize> {
    let other = lookup(key)?;
    let count = lead.looks.load(Relaxed);
    if key == VICKI_KEY {
        return (0..count).find(|&i| {
            let (l, _) = look_of(other.number, i);
            u32::from_le_bytes([l[0], l[1], l[2], l[3]]) == VICKI_STAGE_LOOK
        });
    }
    if key == MANDY_KEY {
        if let Some(b) = bikini(lead.index) {
            return Some(b);
        }
        if !WEAR_ASKED.swap(true, Relaxed) {
            for i in 0..count {
                let (l, _) = look_of(other.number, i);
                ask_files_async(lead.number.load(Relaxed) as u32, l.as_ptr() as usize);
            }
            tracing::debug!("{} wears: Mandy's {count} looks' files asked for (finding the bikini)", lead.name);
            return None;
        }
        let found = (0..count).find(|&i| {
            let (l, _) = look_of(other.number, i);
            look_pieces(l.as_ptr() as u64).is_some_and(|p| p.iter().any(|(c, _)| BIKINI_PIECES.contains(c)))
        });
        if let Some(b) = found {
            BIKINI[lead.index].store(b, Relaxed);
        }
        return found;
    }
    None
}

pub fn bikini(lead: usize) -> Option<usize> {
    let b = BIKINI[lead].load(Relaxed);
    (b != usize::MAX && looks(lead) > 0).then_some(b)
}

const ADDED_NUDE: [u32; 7] = [0xc4a5_0ff5, 0x5ba5_864b, 0x1058_a252, 0xc4f3_abea, 0xb6eb_5ca8, 0xce4d_ee0e, 0x768f_20fb];

fn has_other_character_body(pieces: &[(u32, u32)]) -> bool {
    const OTHER_BODY: [u32; 24] = [
        0x806b_7d17,
        0x2d33_8191,
        0xda41_b1ae,
        0x9342_c964,
        0xe709_7c92,
        0x14e0_819e,
        0xbdee_046e,
        0xa28d_f068,
        0xe50b_1137,
        0xe2cf_81e3,
        0x78db_dd55,
        0x1959_e557,
        0x0e90_6361,
        0x322b_75c7,
        0xe76e_e9cc,
        0xd8e9_5667,
        0x614a_8cef,
        0x4d15_6356,
        0x49ac_91c5,
        0xb233_fc57,
        0x85de_0416,
        0x9349_b1d7,
        0x56c8_472f,
        0x1036_32d5,
    ];
    pieces.iter().any(|(c, _)| OTHER_BODY.contains(c))
}

fn has_swapped_body(key: u64, pieces: &[(u32, u32)]) -> bool {
    let has = |id: u32| pieces.iter().any(|(c, _)| *c == id);
    match key {
        MANDY_KEY => has(0x806b_7d17) && has(0x2d33_8191) && has(0xda41_b1ae),
        VICKI_KEY => has(0x0e90_6361) && has(0x322b_75c7) && has(0xe76e_e9cc),
        _ => false,
    }
}

fn lucias_body_besides_added_nude(pieces: &[(u32, u32)]) -> bool {
    pieces.iter().any(|(component, _)| LUCIA_BODY.contains(component) && !ADDED_NUDE.contains(component))
}

fn lucias_body(pieces: &[(u32, u32)]) -> bool {
    pieces.iter().any(|(component, _)| LUCIA_BODY.contains(component))
}

fn part_of_hers(pieces: &[(u32, u32)]) -> bool {
    let Ok(seen) = PIECES_SEEN.lock() else {
        return false;
    };
    seen.iter().any(|(_, whole)| whole.as_ref().is_some_and(|w| lucias_body(w) && pieces.iter().all(|p| w.contains(p))))
}

fn shown(pieces: &[(u32, u32)]) -> String {
    pieces.iter().map(|(c, w)| format!("{c:08x}:{w:08x}")).collect::<Vec<_>>().join(" ")
}

fn look_pieces(asked: u64) -> Option<Pieces> {
    let (Some(id), Some(filed)) = (read::<u32>(asked as usize), read::<u32>(asked as usize + 4)) else {
        return None;
    };
    if let Ok(seen) = PIECES_SEEN.lock() {
        if let Some((_, pieces)) = seen.iter().find(|s| s.0 == (id, filed)) {
            return pieces.clone();
        }
    }
    type Alloc = unsafe extern "C" fn(*mut u32, *mut u8, u8);
    type OnState = unsafe extern "C" fn(u32);
    type AddLook = unsafe extern "C" fn(u32, *const u8, u8, u32) -> u8;
    type Get = unsafe extern "C" fn(u32) -> u64;
    type Lock = unsafe extern "C" fn(usize);
    let (alloc, release, clear, add_look, get, lock, unlock): (Alloc, OnState, OnState, AddLook, Get, Lock, Lock) = unsafe {
        (
            std::mem::transmute(at(0x01ad_8d40)),
            std::mem::transmute(at(0x01ad_8a70)),
            std::mem::transmute(at(0x0277_50b0)),
            std::mem::transmute(at(0x0277_5560)),
            std::mem::transmute(at(0x0277_2490)),
            std::mem::transmute(at(0x0000_4b40)),
            std::mem::transmute(at(0x04d9_dab0)),
        )
    };
    let the_lock = at(0x0789_5ab8);
    let (mut state, mut reused) = (0u32, 0u8);
    let mut pieces: Option<Pieces> = None;
    unsafe {
        lock(the_lock);
        alloc(&mut state, &mut reused, 1);
        if state != 0 && state != u32::MAX {
            clear(state);
            add_look(state, asked as *const u8, 0, 0);
            let entry = get(state) as usize;
            if entry >= 0x1_0000 {
                if let (Some(count), Some(pairs)) = (read::<u32>(entry + 0x4c).filter(|n| *n <= 128), read::<u64>(entry + 0x50)) {
                    pieces = (0..count as usize)
                        .map(|i| Some((read::<u32>(pairs as usize + i * 8)?, read::<u32>(pairs as usize + i * 8 + 4)?)))
                        .collect();
                }
            }
            clear(state);
            release(state);
        }
        unlock(the_lock);
    }
    tracing::debug!(
        "pieces of look id {id:#010x} filed {filed:#010x} kind {:#010x}: {}",
        read::<u32>(asked as usize + 8).unwrap_or(0),
        match &pieces {
            Some(p) => format!("{} (Lucia's own body among them: {}): {}", p.len(), lucias_body(p), shown(p)),
            None => "could not be read".to_string(),
        }
    );
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        if seen.len() < 4096 && pieces.as_ref().is_some_and(|p| !p.is_empty()) {
            seen.push(((id, filed), pieces.clone()));
        }
    }
    pieces
}
fn wears_said(lead: &Lead, what: &str, appearance: u64, ped: u64, asker: u64) {
    let n = WEARS_SAID.fetch_add(1, Relaxed);
    if n >= 20_000 {
        return;
    }
    tracing::debug!(
        "{} wears: {what} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x}; time {})",
        lead.name,
        read::<u32>(appearance as usize).unwrap_or(0),
        read::<u32>(appearance as usize + 4).unwrap_or(0),
        read::<u32>(appearance as usize + 8).unwrap_or(0),
        asker.wrapping_sub(BASE.load(Relaxed) as u64),
        n + 1
    );
}

fn ready_early() {
    if settings::restore() {
        return;
    }
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        if key != 0 && lead.other.load(Relaxed) != key && lead.known() && lookup(key).is_some() {
            let _ = lead.wearing();
        }
    }
}

unsafe extern "C" fn outfit_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if regs.rcx < 0x1_0000 {
        return;
    }
    ready_early();
    let record = read::<u64>(regs.rcx as usize + 0x20);
    let Some(lead) = record.and_then(lead_of_record) else {
        if let Some(lead) =
            record.and_then(|r| LEADS.iter().find(|l| l.played() && r != 0 && l.other_record.load(Relaxed) as u64 == r))
        {
            let ped = regs.rcx;
            swap_in(lead, regs, "dressed", ped);
        }
        return;
    };
    if lead.index == 0 {
        crate::wardrobe::note_lucia_ped(regs.rcx as usize, regs.ret.wrapping_sub(BASE.load(Relaxed) as u64));
    }
    let wearing = lead.wearing();
    match lead.worn(regs.rdx) {
        Some(look) => {
            if lead.index == 0 && wearing && read::<u8>(regs.rdx as usize + 8).is_some_and(|k| k & 0xf == 3) {
                if let Some(rejected) = look_pieces(regs.rdx) {
                    crate::wardrobe::on_wrong_body_outfit_replaced(regs.rcx as usize, &rejected);
                }
            }
            lead.files_this_session(look);
            wears_said(
                lead,
                if wearing { "dressed in the other look" } else { "dressed in their own default look" },
                regs.rdx,
                regs.rcx,
                regs.ret,
            );
            regs.rdx = look;
        }
        None if wearing => wears_said(lead, "dressed in a look left as it is", regs.rdx, regs.rcx, regs.ret),
        None => {}
    }
}

unsafe extern "C" fn dress_called(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    if regs.rcx < 0x1_0000 {
        return;
    }
    let Some(lead) = read::<u64>(regs.rcx as usize + 0x20).and_then(lead_of_record) else {
        return;
    };
    if lead.worn(regs.rdx).is_none() {
        return;
    }
    let mut look = [0u8; 12];
    if !read_bytes(regs.rdx as usize, &mut look) {
        return;
    }
    let asked = (regs.rcx, look, regs.r8 as u8, regs.r9 as u32);
    let now = std::time::Instant::now();
    let Ok(mut last) = WEARS_LAST.lock() else {
        return;
    };
    let composed = look[8] & 0xf == 3;
    if let Some((before, when)) = last.as_ref() {
        if !composed && *before == asked && now.duration_since(*when) < WEARS_RUN {
            regs.rax = 1;
            let n = WEARS_SKIPPED.fetch_add(1, Relaxed) + 1;
            if n == 1 || n % 1000 == 0 {
                tracing::debug!("{} wears: a repeat of the last request for the same ped was left out ({n} so far)", lead.name);
            }
        }
    }
    *last = Some((asked, now));
}

unsafe extern "C" fn build_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    ready_early();
    let number = (regs.rcx as u32 & NO_MODEL) as usize;
    let Some(lead) = LEADS.iter().find(|l| l.known() && l.number.load(Relaxed) == number) else {
        if let Some(lead) =
            LEADS.iter().find(|l| l.played() && number != NO_MODEL as usize && l.other_number.load(Relaxed) == number)
        {
            swap_in(lead, regs, "built", 0);
        }
        return;
    };
    let wearing = lead.wearing();
    if let Some(look) = lead.worn(regs.rdx) {
        lead.files_this_session(look);
        wears_said(
            lead,
            if wearing { "built in the other look" } else { "built in their own default look" },
            regs.rdx,
            0,
            regs.ret,
        );
        regs.rdx = look;
    }
}

unsafe extern "C" fn create_entered(_regs: *mut Regs) {
    if IN_TICK.load(Relaxed) {
        return;
    }
    for lead in &LEADS {
        if lead.wearing() {
            ask_files(lead.number.load(Relaxed) as u32, lead.look.load(Relaxed));
            tracing::debug!("{} wears: a session starts: the look's files are asked for", lead.name);
        } else if settings::swapped(lead.index) && !settings::restore() && lead.known() && lead.own_look.load(Relaxed) != 0 {
            ask_files(lead.number.load(Relaxed) as u32, lead.own_look.load(Relaxed));
            tracing::debug!("{} is themselves again: a session starts: their own look's files are asked for", lead.name);
        }
        lead.loaded.store(false, Relaxed);
        lead.stand_in_asked.store(false, Relaxed);
        if lead.played() {
            lead.stand_in_files();
        }
    }
    if let Ok(mut last) = WEARS_LAST.lock() {
        *last = None;
    }
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        seen.clear();
    }
    if let Ok(mut said) = GUARDED.lock() {
        said.clear();
    }
    for f in &MANDY_NIPPLE_LOADED {
        f.store(false, Relaxed);
    }
    for f in &VICKI_GENITAL_LOADED {
        f.store(false, Relaxed);
    }
    for f in &OWN_FILES_LOADED {
        f.store(false, Relaxed);
    }
    for f in &WARDROBE_PACK_LOADED {
        f.store(false, Relaxed);
    }
    crate::wardrobe::on_session_start();
}

static OUTFIT_DEP_SKIP_SAID: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" fn remove_outfit_dep_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    let module = regs.rcx as usize;
    let slot = regs.rdx as u32;
    let slot_idx = slot & NO_MODEL;
    let valid_bitset = module >= 0x1_0000 && read::<u64>(module + 0xa0).is_some_and(|p| p >= 0x1_0000);
    if slot_idx == NO_MODEL || !valid_bitset || unsafe { outfit_dep_has_slot()(module, slot) } == 0 {
        regs.rax = 1;
        let n = OUTFIT_DEP_SKIP_SAID.fetch_add(1, Relaxed);
        if n < 16 {
            tracing::warn!(
                "outfit dep store: skipped double-remove of already-freed slot {slot_idx:#x} (module {module:#x}, count {})",
                n + 1
            );
        }
    }
}

static OWN_FILES: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
static OWN_FILES_LOADED: [AtomicBool; settings::LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];

static WARDROBE_PACK_REQ: [AtomicBool; 4] =
    [AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false)];
static WARDROBE_PACK_LOADED: [AtomicBool; 4] =
    [AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false)];

pub fn load_own_look_files(lead: usize) {
    if OWN_FILES_LOADED.get(lead).is_some_and(|l| l.load(Relaxed)) {
        return;
    }
    if let Some(flag) = OWN_FILES.get(lead) {
        flag.store(true, Relaxed);
    }
}

pub fn load_wardrobe_pack(pack: u8) {
    if let Some(flag) = WARDROBE_PACK_REQ.get(pack as usize) {
        flag.store(true, Relaxed);
    }
}

fn load_pack_for_lucia(pack: usize) -> bool {
    let lead = &LEADS[0];
    if !lead.known() {
        return false;
    }
    let lucia_num = lead.number.load(Relaxed) as u32;
    if pack == 0 {
        let own = lead.own_look.load(Relaxed);
        if own == 0 {
            return false;
        }
        ask_files_async(lucia_num, own);
        tracing::debug!("Wardrobe: Lucia's clothing pack files asked for (async)");
        return true;
    }
    let (who, key) = match pack {
        1 => ("Mandy", MANDY_KEY),
        2 => ("Vicki", VICKI_KEY),
        3 => ("Dancer", MANDY_NIPPLE_KEY),
        _ => return true,
    };
    let Some(other) = lookup(key) else {
        return false;
    };
    let filed = read::<u32>(other.record + RECORD_WARDROBE).unwrap_or(0);
    if filed == 0 {
        return false;
    }
    let mut count = 0usize;
    let mut first = 0u32;
    while count < MOST_LOOKS {
        let (l, under) = look_of(other.number, count);
        let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
        if under != filed || (count > 0 && id == first) {
            break;
        }
        if count == 0 {
            first = id;
        }
        ask_files_async(lucia_num, l.as_ptr() as usize);
        count += 1;
    }
    if count > 0 {
        tracing::debug!("Wardrobe: {who}'s {count} looks' files asked for (cross-character clothing, async)");
        true
    } else {
        false
    }
}

unsafe extern "C" fn tick(_regs: *mut Regs) {
    if TICKS.fetch_add(1, Relaxed) == 0 {
        tracing::debug!("the every-frame hook runs");
    }
    if IN_TICK.swap(true, Relaxed) {
        return;
    }
    if TICKS.load(Relaxed) % 120 == 0 {
        for lead in &LEADS {
            let look = lead.look.load(Relaxed);
            if look == 0 || lead.status.load(Relaxed) != READY || settings::character(lead.index).key == 0 {
                continue;
            }
            let empty = lead.wearing_pieces.lock().map(|w| w.is_empty()).unwrap_or(false);
            if empty {
                lead.note_pieces(look, "");
            }
            let bikini = lead.wearing_pieces.lock().map(|w| w.iter().any(|(c, _)| BIKINI_PIECES.contains(c))).unwrap_or(false);
            let here = settings::look(lead.index);
            if bikini && BIKINI[lead.index].swap(here, Relaxed) != here {
                tracing::debug!("{} wears: look {here} is the bikini (menu label)", lead.name);
            }
        }
    }
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        if WEAR_REQ[lead.index].load(Relaxed) && key != 0 && lead.status.load(Relaxed) == READY && lead.other.load(Relaxed) == key
        {
            match wanted_look(lead, key) {
                Some(i) => {
                    WEAR_REQ[lead.index].store(false, Relaxed);
                    tracing::debug!("{} wears: the asked-for outfit is look {i}: put on", lead.name);
                    settings::set_look_session(lead.index, i);
                }
                None if WEAR_TRIES.fetch_add(1, Relaxed) > 60 * 20 => {
                    WEAR_REQ[lead.index].store(false, Relaxed);
                    tracing::warn!("{} wears: the asked-for outfit was not found in 20 s: given up", lead.name);
                }
                None => {}
            }
        }
    }
    for lead in &LEADS {
        if MANDY_NIPPLE_FILES[lead.index].load(Relaxed) && lead.known() {
            if MANDY_NIPPLE_LOADED[lead.index].load(Relaxed)
                || ask_all_looks_of(lead, MANDY_NIPPLE_KEY, "Mandy nude (0x768f20fb + 0x1ee1efb2)")
            {
                MANDY_NIPPLE_LOADED[lead.index].store(true, Relaxed);
                MANDY_NIPPLE_FILES[lead.index].store(false, Relaxed);
            }
        }
        if VICKI_GENITAL_FILES[lead.index].load(Relaxed) && lead.known() {
            if VICKI_GENITAL_LOADED[lead.index].load(Relaxed)
                || ask_all_looks_of(lead, VICKI_GENITAL_KEY, "Vicki genitals (0x0d0f4c0d)")
            {
                VICKI_GENITAL_LOADED[lead.index].store(true, Relaxed);
                VICKI_GENITAL_FILES[lead.index].store(false, Relaxed);
            }
        }
    }
    for lead in &LEADS {
        if OWN_FILES[lead.index].load(Relaxed) && lead.known() && lead.own_look.load(Relaxed) != 0 {
            if !OWN_FILES_LOADED[lead.index].swap(true, Relaxed) {
                ask_files_async(lead.number.load(Relaxed) as u32, lead.own_look.load(Relaxed));
                tracing::debug!("{}: their own look's files were asked for (Undress: their own nude pieces, async)", lead.name);
            }
            OWN_FILES[lead.index].store(false, Relaxed);
        }
    }
    for pack in 0..4 {
        if WARDROBE_PACK_REQ[pack].load(Relaxed) {
            if WARDROBE_PACK_LOADED[pack].load(Relaxed) || load_pack_for_lucia(pack) {
                WARDROBE_PACK_LOADED[pack].store(true, Relaxed);
                WARDROBE_PACK_REQ[pack].store(false, Relaxed);
            }
        }
    }
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        let now = (key, settings::look(lead.index), settings::restore() || key == 0);
        let before = {
            let Ok(mut seen) = lead.seen.lock() else { continue };
            seen.replace(now)
        };
        let Some(before) = before else { continue };
        if before == now {
            continue;
        }
        let who = settings::character(lead.index).name;
        if lead.index == 0 {
            crate::wardrobe::on_character_swapped();
        }
        if now.2 {
            if !before.2 {
                tracing::debug!(
                    "{} is now as the game has them ({})",
                    lead.name,
                    if settings::restore() { "the mod is OFF" } else { "no character chosen" }
                );
                lead.take_off();
            }
        } else {
            tracing::debug!("{} now plays as {who}, look {}", lead.name, now.1);
            if lead.wearing() {
                lead.put_on();
            } else {
                lead.take_off();
            }
        }
    }
    IN_TICK.store(false, Relaxed);
}

pub fn install(base: usize) -> Result<(), String> {
    let functions: [(usize, &[u8]); 6] = [
        (APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE),
        (BUILD_PED, &BUILD_PED_PROLOGUE),
        (CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE),
        (REQUEST_LOOK_ASYNC, &REQUEST_LOOK_ASYNC_PROLOGUE),
        (OUTFIT_DEP_REMOVE, &OUTFIT_DEP_REMOVE_PROLOGUE),
        (OUTFIT_DEP_HAS_SLOT, &OUTFIT_DEP_HAS_SLOT_PROLOGUE),
    ];
    if let Some((rva, _)) = functions.iter().find(|(rva, entry)| !detour::is_function(base + rva, entry)) {
        return Err(format!("no known function at {rva:#x}"));
    }
    for (site, target) in [(WRAPPER_DRESS_SITE, APPLY_OUTFIT), (EVERY_FRAME_SITE, EVERY_FRAME_TARGET)] {
        if !hook::is_call(base + site, base + target) {
            return Err(format!("no known call at {site:#x}"));
        }
    }
    BASE.store(base, Relaxed);
    unsafe {
        hook::before_function(base + APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE, outfit_entered, false)?;
        hook::before_function(base + BUILD_PED, &BUILD_PED_PROLOGUE, build_entered, false)?;
        hook::before_function(base + CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE, create_entered, false)?;
        hook::before_function(base + OUTFIT_DEP_REMOVE, &OUTFIT_DEP_REMOVE_PROLOGUE, remove_outfit_dep_entered, true)?;
        hook::before_call(base + WRAPPER_DRESS_SITE, base + APPLY_OUTFIT, dress_called, true)?;
        hook::before_call(base + EVERY_FRAME_SITE, base + EVERY_FRAME_TARGET, tick, false)
    }
}
