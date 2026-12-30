//! Shared access to the game.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bbc_runtime::{detour, memory};

const MAX_LOGS: usize = 400;

pub static BASE: AtomicUsize = AtomicUsize::new(0);
static LOGGED_KEYS: Mutex<Option<HashSet<(u8, u32)>>> = Mutex::new(None);
static LOG_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn log_once(tag: u8, key: u32, msg: std::fmt::Arguments) {
    if LOG_COUNT.load(Ordering::Relaxed) >= MAX_LOGS {
        return;
    }
    let first = {
        let mut g = LOGGED_KEYS.lock().unwrap_or_else(|e| e.into_inner());
        g.get_or_insert_with(HashSet::new).insert((tag, key))
    };
    if first && LOG_COUNT.fetch_add(1, Ordering::Relaxed) < MAX_LOGS {
        tracing::debug!("classic-mode: {msg}");
    }
}

#[inline]
pub unsafe fn rd<T: Copy>(addr: usize) -> T {
    unsafe { (addr as *const T).read_unaligned() }
}

#[inline]
pub unsafe fn wr<T: Copy>(addr: usize, val: T) {
    unsafe { (addr as *mut T).write_unaligned(val) }
}

/// Exchanges code at an aligned address in one write, because the game may be running it.
pub unsafe fn swap_code(address: usize, from: [u8; 7], to: [u8; 7]) -> Result<(), String> {
    let mut word = memory::read::<[u8; 8]>(address).ok_or("not readable")?;
    if word[..7] == to {
        return Ok(());
    }
    if word[..7] != from {
        return Err(format!("unknown code {word:02x?} at {address:#x}"));
    }
    word[..7].copy_from_slice(&to);
    unsafe { memory::patch_word(address, u64::from_le_bytes(word)) }
}

/// How many hooks are in place, and how many there are.
#[derive(Clone, Copy, Default)]
pub struct Placed {
    pub done: usize,
    pub all: usize,
}

impl std::ops::Add for Placed {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self { done: self.done + other.done, all: self.all + other.all }
    }
}

/// Name, place in the game, first bytes there, our function and the way to the original.
pub type Hook = (&'static str, usize, &'static [u8], *const (), &'static AtomicUsize);
/// Name, place of the call, its bytes and our function.
pub type Call = (&'static str, usize, [u8; 5], *const ());

pub fn place_all(base: usize, hooks: &[Hook]) -> Placed {
    let place = |(name, rva, entry, ours, original): &&Hook| unsafe {
        detour::install(name, base + rva, entry, *ours as usize, original)
    };
    Placed { done: hooks.iter().filter(place).count(), all: hooks.len() }
}

pub fn redirect_all(base: usize, calls: &[Call]) -> Placed {
    let redirect = |(name, rva, old, ours): &&Call| {
        let result = unsafe { detour::call_site(base + rva, old, *ours as usize) };
        result.inspect_err(|e| tracing::warn!("{name} not redirected: {e}")).is_ok()
    };
    Placed { done: calls.iter().filter(redirect).count(), all: calls.len() }
}
