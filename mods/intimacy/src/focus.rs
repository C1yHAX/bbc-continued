use crate::{rva, starter};
use bbc_runtime::memory::{read, starts_with};
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

static HELD: AtomicBool = AtomicBool::new(false);
static AIM_KEYS: OnceLock<Vec<i32>> = OnceLock::new();

fn aim_keys(ini: &str) -> Vec<i32> {
    use crate::keybinds::{VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1, VK_XBUTTON2, name_to_vk};
    let mut keys = Vec::new();
    for line in ini.lines() {
        let Some((key, value)) = line.split(['#', ';']).next().and_then(|l| l.split_once('=')) else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("aim_key") {
            keys = value.split(',').filter_map(name_to_vk).collect();
        }
    }
    if !keys.iter().any(|k| matches!(*k, VK_RBUTTON | VK_LBUTTON | VK_MBUTTON | VK_XBUTTON1 | VK_XBUTTON2)) {
        keys.push(VK_RBUTTON);
    }
    keys
}

pub(super) fn init(base: usize) {
    for &(offset, bytes) in FOCUS_SIGNATURES {
        if !starts_with(base + offset, bytes) {
            tracing::warn!("intimacy/focus: unsupported layout at {offset:x}, disabling NPC focus");
            return;
        }
    }
    let ini = starter::file("controls.ini").and_then(|file| std::fs::read_to_string(file).ok()).unwrap_or_default();
    let _ = AIM_KEYS.set(aim_keys(&ini));
}

pub(super) fn clear() {
    HELD.store(false, Ordering::Release);
}

pub(super) fn poll(active: bool, pad: &crate::gamepad::PadState, keys: &crate::KeyLatch) {
    let held =
        active && AIM_KEYS.get().is_some_and(|aim| pad.held(crate::gamepad::BTN_LT) || aim.iter().any(|&key| keys.held(key)));
    HELD.store(held, Ordering::Release);
}

pub(super) fn held() -> bool {
    HELD.load(Ordering::Acquire)
}

fn ptr(addr: usize) -> Option<usize> {
    let p = usize::from_le_bytes(read(addr)?);
    rva::is_valid_ptr(p).then_some(p)
}
fn word(addr: usize) -> Option<u32> {
    Some(u32::from_le_bytes(read(addr)?))
}

const INDEX_MASK: u32 = 0x1ffff;
const PLAYER_INFO: usize = 0x33;

fn player_info(base: usize, handle: u32) -> Option<usize> {
    let stride = word(base + 0xabbeecc)? as usize;
    if handle & 0x3e0000 != 0x60000 || !(PLAYER_INFO + 1..=4096).contains(&stride) {
        return None;
    }
    let index = (handle & INDEX_MASK) as usize * stride + PLAYER_INFO;
    let indices = ptr(base + 0xabbeed8)?;
    let item = u16::from_le_bytes(read(indices + index * 2)?);
    if item == u16::MAX {
        return None;
    }
    let pool = ptr(base + 0xabbeee8)? + PLAYER_INFO * 16;
    let size = usize::from_le_bytes(read(pool + 8)?);
    if !(0x10f0..=0x100000).contains(&size) {
        return None;
    }
    ptr(pool)?.checked_add(size * item as usize)
}

fn selected_handle(info: usize) -> Option<u32> {
    let interaction = ptr(info + 0x10c8)?;
    let handle = word(interaction + 0x14f0)?;
    let handle = if handle == 0 || handle & INDEX_MASK == INDEX_MASK { word(ptr(info + 0x10e8)? + 0x10)? } else { handle };
    (handle & 0x3e0000 == 0x60000 && handle & INDEX_MASK != INDEX_MASK).then_some(handle)
}

fn resolve_ped(pool: usize, handle: u32) -> Option<usize> {
    let index = (handle & INDEX_MASK) as usize;
    let stride = word(pool + 8)? as usize;
    let count = word(pool + 12)? as usize;
    if index >= count || count > 2048 || stride == 0 {
        return None;
    }
    let ped = ptr(pool)?.checked_add(index * stride)?;
    (word(ped + rva::ENT_HANDLE_OFF)? == handle).then_some(ped)
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub player: usize,
    pub ped: usize,
    pub handle: u32,
}

impl Target {
    pub fn is_current(&self) -> bool {
        current_locked().as_ref() == Some(self)
    }
}

pub(super) fn current_locked() -> Option<Target> {
    if !held() || !crate::is_enabled() {
        return None;
    }
    let player = rva::local_player_ped().filter(|&p| rva::is_ped_live(p))?;
    let base = rva::base();
    let info = player_info(base, rva::entity_handle(player)?)?;
    let handle = selected_handle(info)?;
    let ped = resolve_ped(ptr(base + rva::RVA_PED_POOL)?, handle)?;
    (ped != player && rva::is_ped_live(ped) && rva::entity_handle(ped) == Some(handle)).then_some(Target { player, ped, handle })
}

const FOCUS_SIGNATURES: &[(usize, &[u8])] = &[
    (0x0014da5d, &[0x4c, 0x8b, 0xb8, 0xc8, 0x10, 0, 0]),
    (0x0014da94, &[0x41, 0x8b, 0x87, 0xf0, 0x14, 0, 0]),
    (0x0286be5c, &[0x48, 0x8b, 0x80, 0xe8, 0x10, 0, 0]),
    (0x0286be6c, &[0x8b, 0x50, 0x10]),
    (0x04da6554, &[0x0f, 0xaf, 0x0d, 0x71, 0x89, 0xe1, 0x05, 0x48, 0x8b, 0x05, 0x76, 0x89, 0xe1, 0x05, 0x83, 0xc1, 0x33]),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_bindings_respect_mouse_overrides() {
        assert_eq!(aim_keys("aim_key = Z ; trigger"), [90, 2]);
        assert_eq!(aim_keys("aim_key=Mouse4, Z"), [5, 90]);
        assert_eq!(aim_keys(""), [2]);
    }
    #[test]
    fn selected_handle_uses_native_focus_without_camera_or_nearby_fallback() {
        let mut info = [0usize; 0x1100 / 8];
        let mut interaction = [0u32; 0x1500 / 4];
        let mut social = [0u32; 8];
        info[0x10c8 / 8] = interaction.as_mut_ptr() as usize;
        info[0x10e8 / 8] = social.as_mut_ptr() as usize;
        let info = info.as_ptr() as usize;
        assert_eq!(selected_handle(info), None);
        social[0x10 / 4] = 0x860001;
        interaction[0x14f0 / 4] = INDEX_MASK;
        assert_eq!(selected_handle(info), Some(0x860001));
        interaction[0x14f0 / 4] = 0x860002;
        assert_eq!(selected_handle(info), Some(0x860002));
        interaction[0x14f0 / 4] = 0x880002;
        assert_eq!(selected_handle(info), None);
        std::hint::black_box((&interaction, &social));
    }
    #[test]
    fn ped_resolution_checks_bounds_and_generation() {
        let mut items = [[0u32; 64]; 2];
        items[1][rva::ENT_HANDLE_OFF / 4] = 0x860001;
        let pool = [items.as_ptr() as usize, 256 | (2usize << 32)];
        let addr = pool.as_ptr() as usize;
        assert_eq!(resolve_ped(addr, 0x860001), Some(items[1].as_ptr() as usize));
        assert_eq!(resolve_ped(addr, 0x460001), None);
        assert_eq!(resolve_ped(addr, 0x860002), None);
        std::hint::black_box(&pool);
    }
    #[test]
    #[ignore = "requires installed game executable"]
    fn native_layout_matches_game() {
        let u32_at = |buf: &[u8], i: usize| u32::from_le_bytes(buf[i..i + 4].try_into().unwrap());
        let path = std::path::PathBuf::from(std::env::var_os("BBC_TEST_GAME").unwrap()).join("game_scarlett_master.exe");
        let file = std::fs::read(path).unwrap();
        let pe = u32_at(&file, 0x3c) as usize;
        let section = pe + 24 + u16::from_le_bytes(file[pe + 20..pe + 22].try_into().unwrap()) as usize;
        assert_eq!(&file[section..section + 5], b".text");
        for (rva, expected) in FOCUS_SIGNATURES {
            let at = rva - u32_at(&file, section + 12) as usize + u32_at(&file, section + 20) as usize;
            assert_eq!(&file[at..at + expected.len()], *expected, "{rva:x}");
        }
    }
}
