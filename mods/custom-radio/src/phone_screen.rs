use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use bbc_runtime::memory::read;
use bbc_runtime::{clock, detour};

const RVA_RBF_READER_CTOR: usize = 0x016B_3200;
const ENTRY_RBF_READER_CTOR: &[u8] = &[0x48, 0x89, 0xC8, 0x4C, 0x8D, 0x0D, 0xB6, 0xE9, 0xEE, 0x04];

const OUR_SCREEN: &[u8] = include_bytes!("../assets/phone_player_screen.rbf");
const STOCK_SCENES: [(u32, &[u8]); 1] = [(47056, b"SCRN_App_Weather")];
#[cfg(test)]
const OUR_NAME: &[u8] = b"SCRN_CustomRadio_Player";

static ORIG_CTOR: AtomicUsize = AtomicUsize::new(0);
static SWAPS: AtomicU32 = AtomicU32::new(0);
static ARMED_UNTIL: AtomicUsize = AtomicUsize::new(0);

pub fn install(base: usize) {
    let at = base + RVA_RBF_READER_CTOR;
    let hook = hook_ctor as *const () as usize;
    if let Err(e) = unsafe { detour::detour_rip(at, ENTRY_RBF_READER_CTOR, &[6], hook, &ORIG_CTOR) } {
        tracing::warn!("no player screen on the phone: {e}");
    }
}

pub fn arm() {
    ARMED_UNTIL.store(clock::ms() as usize + 1000, Ordering::Release);
}

pub fn disarm() {
    ARMED_UNTIL.store(0, Ordering::Release);
}

fn contains(hay_ptr: usize, len: usize, needle: &[u8]) -> bool {
    let Some(hay) = (0..len).map(|i| read::<u8>(hay_ptr + i)).collect::<Option<Vec<u8>>>() else { return false };
    hay.windows(needle.len()).any(|w| w == needle)
}

unsafe fn try_swap(stream: usize) {
    let buf = read::<usize>(stream + 0x10).unwrap_or(0);
    let pos = read::<u32>(stream + 0x20).unwrap_or(u32::MAX);
    let filled = read::<u32>(stream + 0x24).unwrap_or(0);
    let cap = read::<u32>(stream + 0x28).unwrap_or(0) as usize;
    if buf < 0x10000 || pos != 4 || cap < OUR_SCREEN.len() || OUR_SCREEN.len() > 0x1000 {
        return;
    }
    let Some(&(_, name)) = STOCK_SCENES.iter().find(|(len, _)| (*len as usize).min(cap) == filled as usize) else { return };
    if read::<u32>(buf) != Some(u32::from_le_bytes(*b"RBF0")) || !contains(buf, filled as usize, name) {
        return;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(OUR_SCREEN.as_ptr(), buf as *mut u8, OUR_SCREEN.len());
        ((stream + 0x24) as *mut u32).write(OUR_SCREEN.len() as u32);
    }
    ARMED_UNTIL.store(0, Ordering::Release);
    let n = SWAPS.fetch_add(1, Ordering::Relaxed) + 1;
    tracing::info!("custom-radio screen: Radio player screen swapped in ({} bytes, #{n})", OUR_SCREEN.len());
}

unsafe extern "win64" fn hook_ctor(reader: usize, stream: usize, settings: usize) -> usize {
    let orig: unsafe extern "win64" fn(usize, usize, usize) -> usize =
        unsafe { std::mem::transmute(ORIG_CTOR.load(Ordering::Acquire)) };
    if stream > 0x10000 && (clock::ms() as usize) < ARMED_UNTIL.load(Ordering::Acquire) {
        unsafe { try_swap(stream) };
    }
    unsafe { orig(reader, stream, settings) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_screen_fits_the_stream_buffer() {
        assert_eq!(&OUR_SCREEN[..4], b"RBF0");
        assert!(OUR_SCREEN.len() <= 0x1000);
        assert!(OUR_SCREEN.windows(OUR_NAME.len()).any(|w| w == OUR_NAME));
        assert!(OUR_SCREEN.windows(4).any(|w| w == b"FILL"));
        assert!(OUR_SCREEN.windows(7).any(|w| w == b"CR_PLAY"));
    }
}
