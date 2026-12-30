use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use bbc_runtime::detour::{self, is_function};
use bbc_runtime::memory::read;

const RVA_SET_OUTPUT_VOLUMES: usize = 0x04EE_DE30;
const ENTRY_SET_OUTPUT_VOLUMES: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38];

const RVA_AUDIO_MIXER: usize = 0x0A92_4088;
const RVA_RADIO_AUDIO_ENTITY: usize = 0x0AA2_82E0;
const RADIO_SUBMIX_START_OFF: usize = 0xBEC8;
const RADIO_SUBMIX_COUNT: usize = 32;
const SUBMIX_STRIDE: usize = 0x820;

const RVA_AUDIO_SLIDER_RADIO: usize = 0x09F1_5E98;
const RVA_AUDIO_SLIDER_MASTER: usize = 0x09F1_5EAC;

const RVA_CAT_TABLE_COUNT: usize = 0x0AA2_82EC;
const RVA_CAT_TABLE_PTR: usize = 0x0AA2_82F8;
const RVA_RADIO_MUSIC_CAT_PTR: usize = 0x0759_4928;
const RVA_RADIO_EXTRA_CAT_PTR: usize = 0x0759_4930;
const HASH_CAT_RADIO: u32 = 0x6E24_E5B7;
const HASH_CAT_MUSIC: u32 = 0xC946_49CC;
const CAT_STATIC_VOL_OFF: usize = 0x00;
const CAT_DYNAMIC_DELTA_OFF: usize = 0x70;
const CAT_PARENT_IDX_OFF: usize = 0x108;
const CAT_INDEX_OFF: usize = 0x10A;
const CAT_FLAGS_OFF: usize = 0x13C;

const RVA_RADIO_STATION_MGR: usize = 0x0AB5_CDF8;
const RVA_GET_PLAYER_RADIO_STATION: usize = 0x0012_7200;
const ENTRY_GET_PLAYER_RADIO_STATION: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8];

const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
const RVA_PED_VEHICLE: usize = 0x04DD_7510;
const ENTRY_PED_VEHICLE: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00, 0x00];

const RVA_SCRIPTED_CONV_MGR: usize = 0x0AB7_39C0;
const RVA_IS_ANY_CONVERSATION_PLAYING: usize = 0x0214_67E0;
const ENTRY_IS_ANY_CONVERSATION_PLAYING: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xC8, 0x48, 0x8B, 0x0D, 0xD1, 0xD1, 0xA2, 0x08];

const RVA_UI_FRONTEND_ACTIVE: usize = 0x0984_8C01;
const RVA_USER_PAUSE: usize = 0x0ABB_E2E0;
const RVA_MENU_PAUSE: usize = 0x0ABB_E2E1;
const RVA_SYS_PAUSE: usize = 0x0744_6278;
const RVA_CAM_GAMEPLAY_DIRECTOR: usize = 0x099F_ECE8;
const RVA_CAM_DOMINANT_DIRECTOR: usize = 0x098C_14E8;

static BASE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SET_OUTPUT_VOLUMES: AtomicUsize = AtomicUsize::new(0);
static HAVE_PED_VEHICLE: AtomicBool = AtomicBool::new(false);
static HAVE_GET_RADIO_STATION: AtomicBool = AtomicBool::new(false);
static HAVE_IS_ANY_CONVERSATION_PLAYING: AtomicBool = AtomicBool::new(false);
static LAST_LOGGED_CONVERSATION: AtomicBool = AtomicBool::new(false);

static MUTE_GAME_RADIO: AtomicBool = AtomicBool::new(false);

static GAME_STATE_BITS: AtomicU8 = AtomicU8::new(0);
static LAST_GAME_STATION_PTR: AtomicUsize = AtomicUsize::new(0);
static GAME_RADIO_SLIDER_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static GAME_DYNAMIC_DUCK_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

static RADIO_CAT_CHAIN: OnceLock<Vec<usize>> = OnceLock::new();
static LAST_LOGGED_DUCK_TENTHS: AtomicI32 = AtomicI32::new(-9999);

const BIT_IN_VEHICLE: u8 = 1 << 0;
const BIT_PAUSED: u8 = 1 << 1;
const BIT_CUTSCENE: u8 = 1 << 2;
const BIT_PLAYER_READY: u8 = 1 << 3;
const BIT_CONVERSATION: u8 = 1 << 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSnapshot {
    pub player_ready: bool,
    pub in_vehicle: bool,
    pub paused: bool,
    pub in_cutscene: bool,
    pub in_conversation: bool,
    pub game_station_ptr: usize,
    pub game_radio_slider: f32,
    pub game_dynamic_duck: f32,
}

#[repr(align(32))]
struct ZeroVol([f32; 16]);
static ZERO_VOL_MATRIX: ZeroVol = ZeroVol([0.0f32; 16]);

pub fn set_mute_game_radio(mute: bool) {
    MUTE_GAME_RADIO.store(mute, Ordering::Release);
}

pub fn snapshot() -> GameSnapshot {
    let b = GAME_STATE_BITS.load(Ordering::Acquire);
    GameSnapshot {
        player_ready: (b & BIT_PLAYER_READY) != 0,
        in_vehicle: (b & BIT_IN_VEHICLE) != 0,
        paused: (b & BIT_PAUSED) != 0,
        in_cutscene: (b & BIT_CUTSCENE) != 0,
        in_conversation: (b & BIT_CONVERSATION) != 0,
        game_station_ptr: LAST_GAME_STATION_PTR.load(Ordering::Acquire),
        game_radio_slider: f32::from_bits(GAME_RADIO_SLIDER_BITS.load(Ordering::Relaxed)),
        game_dynamic_duck: f32::from_bits(GAME_DYNAMIC_DUCK_BITS.load(Ordering::Relaxed)),
    }
}

fn find_category_ptr(base: usize, target_hash: u32) -> Option<usize> {
    let count = read::<i32>(base + RVA_CAT_TABLE_COUNT).unwrap_or(0);
    if count <= 0 || count > 8192 {
        return None;
    }
    let table = read::<usize>(base + RVA_CAT_TABLE_PTR).filter(|&p| p > 0x10000)?;
    let mut lo: i32 = 0;
    let mut hi: i32 = count - 1;
    while lo <= hi {
        let mid = ((lo as u32 + hi as u32) >> 1) as i32;
        let entry = table + (mid as usize) * 16;
        let h = read::<u32>(entry + 8)?;
        if h < target_hash {
            lo = mid + 1;
        } else if h > target_hash {
            hi = mid - 1;
        } else {
            return read::<usize>(entry).filter(|&p| p > 0x10000);
        }
    }
    None
}

fn find_category_by_index(base: usize, target_idx: i16) -> Option<usize> {
    if target_idx < 0 {
        return None;
    }
    let count = read::<i32>(base + RVA_CAT_TABLE_COUNT).unwrap_or(0);
    if count <= 0 || count > 8192 {
        return None;
    }
    let table = read::<usize>(base + RVA_CAT_TABLE_PTR).filter(|&p| p > 0x10000)?;
    for i in 0..(count as usize) {
        let entry = table + i * 16;
        let Some(cat_ptr) = read::<usize>(entry).filter(|&p| p > 0x10000) else {
            continue;
        };
        if read::<i16>(cat_ptr + CAT_INDEX_OFF) == Some(target_idx) {
            return Some(cat_ptr);
        }
    }
    None
}

fn build_radio_category_chain(base: usize) -> Option<Vec<usize>> {
    let start = find_category_ptr(base, HASH_CAT_RADIO).or_else(|| find_category_ptr(base, HASH_CAT_MUSIC))?;
    let mut chain = Vec::with_capacity(8);
    let mut cur = start;
    for _ in 0..16 {
        if chain.contains(&cur) {
            break;
        }
        chain.push(cur);
        let flags = read::<u8>(cur + CAT_FLAGS_OFF).unwrap_or(0);
        if flags & 1 != 0 {
            break;
        }
        let parent_idx = read::<i16>(cur + CAT_PARENT_IDX_OFF).unwrap_or(-1);
        if parent_idx < 0 {
            break;
        }
        let Some(parent_ptr) = find_category_by_index(base, parent_idx) else {
            break;
        };
        cur = parent_ptr;
    }
    if chain.is_empty() { None } else { Some(chain) }
}

#[inline]
fn read_cat_dynamic_delta_db(cat_ptr: usize) -> f32 {
    read::<f32>(cat_ptr + CAT_DYNAMIC_DELTA_OFF).filter(|db| db.is_finite() && (-120.0..=12.0).contains(db)).unwrap_or(0.0)
}

pub fn poll_audio_ducking() {
    let base = BASE.load(Ordering::Relaxed);
    if base == 0 {
        return;
    }

    if let (Some(radio_s), Some(master_s)) =
        (read::<u32>(base + RVA_AUDIO_SLIDER_RADIO), read::<u32>(base + RVA_AUDIO_SLIDER_MASTER))
        && radio_s <= 10
        && master_s <= 10
    {
        if radio_s > 0 || master_s > 0 {
            let lin = ((radio_s as f32) * (master_s as f32) * 0.01).clamp(0.0, 1.0);
            GAME_RADIO_SLIDER_BITS.store(lin.to_bits(), Ordering::Relaxed);
        }
    }

    let chain = match RADIO_CAT_CHAIN.get() {
        Some(c) => c,
        None => {
            let Some(built) = build_radio_category_chain(base) else {
                return;
            };
            let static_sum: f32 =
                built.iter().map(|&p| read::<f32>(p + CAT_STATIC_VOL_OFF).filter(|v| v.is_finite()).unwrap_or(0.0)).sum();
            let dyn_sum: f32 = built.iter().map(|&p| read_cat_dynamic_delta_db(p)).sum();
            tracing::info!(
                "custom-radio audio: resolved radio category chain (depth={}, static_base={static_sum:.1}dB, live_dyn={dyn_sum:.1}dB)",
                built.len()
            );
            let _ = RADIO_CAT_CHAIN.set(built);
            RADIO_CAT_CHAIN.get().unwrap()
        }
    };

    let mut dyn_db: f32 = chain.iter().map(|&p| read_cat_dynamic_delta_db(p)).sum();

    for ptr_rva in [RVA_RADIO_MUSIC_CAT_PTR, RVA_RADIO_EXTRA_CAT_PTR] {
        if let Some(cat_ptr) = read::<usize>(base + ptr_rva).filter(|&p| p > 0x10000)
            && !chain.contains(&cat_ptr)
        {
            let extra_dyn = read_cat_dynamic_delta_db(cat_ptr);
            if extra_dyn < dyn_db {
                dyn_db = extra_dyn;
            }
        }
    }

    let duck_db = dyn_db.min(0.0);
    let lin = if duck_db <= -90.0 { 0.0 } else { 10.0_f32.powf(duck_db / 20.0).clamp(0.0, 1.0) };
    GAME_DYNAMIC_DUCK_BITS.store(lin.to_bits(), Ordering::Relaxed);

    let tenths = (duck_db * 10.0).round() as i32;
    let prev = LAST_LOGGED_DUCK_TENTHS.load(Ordering::Relaxed);
    if (tenths - prev).abs() >= 20 {
        LAST_LOGGED_DUCK_TENTHS.store(tenths, Ordering::Relaxed);
        tracing::info!("custom-radio dynamic ducking: {duck_db:.1}dB -> gain={lin:.3}");
    }
}

#[inline]
unsafe fn is_radio_submix(base: usize, src: usize, dst_id: u32) -> bool {
    let ids_ptr = (base + RVA_RADIO_AUDIO_ENTITY + RADIO_SUBMIX_START_OFF) as *const i16;
    if dst_id < 4096 {
        let target = dst_id as i16;
        for i in 0..RADIO_SUBMIX_COUNT {
            let id = unsafe { ids_ptr.add(i).read_volatile() };
            if id >= 0 && id == target {
                return true;
            }
        }
    }
    let mixer = unsafe { ((base + RVA_AUDIO_MIXER) as *const usize).read_volatile() };
    if mixer > 0x10000 {
        let submixes = unsafe { ((mixer + 0x18) as *const usize).read_volatile() };
        let count = unsafe { ((mixer + 0x14) as *const u32).read_volatile() } as usize;
        if submixes > 0x10000 && src >= submixes && count > 0 {
            let delta = src - submixes;
            if delta % SUBMIX_STRIDE == 0 {
                let src_id = delta / SUBMIX_STRIDE;
                if src_id < count && src_id < 4096 {
                    let s16 = src_id as i16;
                    for i in 0..RADIO_SUBMIX_COUNT {
                        let id = unsafe { ids_ptr.add(i).read_volatile() };
                        if id >= 0 && id == s16 {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

unsafe extern "win64" fn hook_set_output_volumes(src: usize, dst_id: u32, flags: u32, vol_matrix: *const f32) {
    type Orig = unsafe extern "win64" fn(usize, u32, u32, *const f32);
    let orig: Orig = unsafe { std::mem::transmute(ORIG_SET_OUTPUT_VOLUMES.load(Ordering::Acquire)) };
    if MUTE_GAME_RADIO.load(Ordering::Relaxed) {
        let base = BASE.load(Ordering::Relaxed);
        if base != 0 && unsafe { is_radio_submix(base, src, dst_id) } {
            unsafe { orig(src, dst_id, flags, ZERO_VOL_MATRIX.0.as_ptr()) };
            return;
        }
    }
    unsafe { orig(src, dst_id, flags, vol_matrix) };
}

pub fn install(base: usize) -> bool {
    BASE.store(base, Ordering::Release);
    HAVE_PED_VEHICLE.store(is_function(base + RVA_PED_VEHICLE, ENTRY_PED_VEHICLE), Ordering::Release);
    HAVE_GET_RADIO_STATION
        .store(is_function(base + RVA_GET_PLAYER_RADIO_STATION, ENTRY_GET_PLAYER_RADIO_STATION), Ordering::Release);
    HAVE_IS_ANY_CONVERSATION_PLAYING
        .store(is_function(base + RVA_IS_ANY_CONVERSATION_PLAYING, ENTRY_IS_ANY_CONVERSATION_PLAYING), Ordering::Release);
    let (target, hook) = (base + RVA_SET_OUTPUT_VOLUMES, hook_set_output_volumes as *const () as usize);
    unsafe { detour::install("volume of the game's radio", target, ENTRY_SET_OUTPUT_VOLUMES, hook, &ORIG_SET_OUTPUT_VOLUMES) }
}

const STATION_LISTENERS_COUNT: usize = 0x354;
const STATION_LISTENERS_ARRAY: usize = 0x358;
const EMITTER_STATION: usize = 0x1C0;
const EMITTER_VOLUME: usize = 0x228;
const EMITTER_ACTIVE: usize = 0x3D7;
const EMITTER_RADIO_ON: usize = 0x38C;
const EMITTER_POSITION_PTR: usize = 0x418;
const PED_TRANSFORM_PTR: usize = 0x38;
const TRANSFORM_POSITION: usize = 0x90;

fn read_vec3(at: usize) -> Option<[f32; 3]> {
    let v = [read::<f32>(at)?, read::<f32>(at + 4)?, read::<f32>(at + 8)?];
    v.iter().all(|c| c.is_finite() && c.abs() < 100_000.0).then_some(v)
}

pub fn player_position() -> Option<[f32; 3]> {
    let base = BASE.load(Ordering::Relaxed);
    if base == 0 {
        return None;
    }
    let ped = read::<usize>(base + RVA_PLAYER_PED).filter(|&p| p > 0x10000)?;
    let xf = read::<usize>(ped + PED_TRANSFORM_PTR).filter(|&p| p > 0x10000)?;
    read_vec3(xf + TRANSFORM_POSITION)
}

pub fn nearest_emitter(station_ptr: usize, from: [f32; 3]) -> Option<(f32, f32)> {
    if station_ptr < 0x10000 {
        return None;
    }
    let count = read::<u32>(station_ptr + STATION_LISTENERS_COUNT)? as usize;
    let arr = read::<usize>(station_ptr + STATION_LISTENERS_ARRAY).filter(|&p| p > 0x10000)?;
    let mut best: Option<(f32, f32)> = None;
    for i in 0..count.min(64) {
        let Some(e) = read::<usize>(arr + i * 8).filter(|&p| p > 0x10000) else { continue };
        if read::<usize>(e + EMITTER_STATION) != Some(station_ptr) || read::<u8>(e + EMITTER_ACTIVE).unwrap_or(0) == 0 {
            continue;
        }
        let Some(pos) = read::<usize>(e + EMITTER_POSITION_PTR).filter(|&p| p > 0x10000).and_then(read_vec3) else {
            continue;
        };
        let vol = read::<f32>(e + EMITTER_VOLUME).filter(|v| v.is_finite()).map_or(1.0, |v| v.clamp(0.0, 1.0));
        let d = ((pos[0] - from[0]).powi(2) + (pos[1] - from[1]).powi(2) + (pos[2] - from[2]).powi(2)).sqrt();
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, vol));
        }
    }
    best
}

pub fn vehicle_radio_on(station_ptr: usize) -> Option<bool> {
    if station_ptr < 0x10000 {
        return None;
    }
    let count = read::<u32>(station_ptr + STATION_LISTENERS_COUNT)? as usize;
    if count == 0 {
        return Some(false);
    }
    let arr = read::<usize>(station_ptr + STATION_LISTENERS_ARRAY).filter(|&p| p > 0x10000)?;
    for i in 0..count.min(64) {
        let Some(e) = read::<usize>(arr + i * 8).filter(|&p| p > 0x10000) else { continue };
        if read::<usize>(e + EMITTER_STATION) != Some(station_ptr)
            || read::<usize>(e + EMITTER_POSITION_PTR).is_some_and(|p| p > 0x10000)
        {
            continue;
        }
        if read::<u8>(e + EMITTER_ACTIVE).unwrap_or(0) != 0 && read::<u32>(e + EMITTER_RADIO_ON).unwrap_or(0) != 0 {
            return Some(true);
        }
    }
    Some(false)
}

pub fn poll_from_script_tick() {
    let base = BASE.load(Ordering::Relaxed);
    if base == 0 {
        return;
    }
    let mut bits: u8 = 0;

    let paused = read::<u8>(base + RVA_UI_FRONTEND_ACTIVE).unwrap_or(0) != 0
        || read::<u8>(base + RVA_USER_PAUSE).unwrap_or(0) != 0
        || read::<u8>(base + RVA_MENU_PAUSE).unwrap_or(0) != 0
        || read::<u8>(base + RVA_SYS_PAUSE).unwrap_or(0) != 0;
    if paused {
        bits |= BIT_PAUSED;
    }

    let dom = read::<usize>(base + RVA_CAM_DOMINANT_DIRECTOR).unwrap_or(0);
    let gp = read::<usize>(base + RVA_CAM_GAMEPLAY_DIRECTOR).unwrap_or(0);
    if dom != 0 && gp != 0 && dom != gp {
        bits |= BIT_CUTSCENE;
    }

    if let Some(ped) = read::<usize>(base + RVA_PLAYER_PED).filter(|&p| p != 0) {
        bits |= BIT_PLAYER_READY;
        if HAVE_PED_VEHICLE.load(Ordering::Relaxed)
            && let Some(ped_id) = read::<u32>(ped + 0x9C)
            && ped_id != 0
        {
            let get_veh: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(base + RVA_PED_VEHICLE) };
            if unsafe { get_veh(ped_id) } != 0 {
                bits |= BIT_IN_VEHICLE;
            }
        }
    }

    if HAVE_IS_ANY_CONVERSATION_PLAYING.load(Ordering::Relaxed)
        && read::<usize>(base + RVA_SCRIPTED_CONV_MGR).is_some_and(|m| m > 0x10000)
    {
        let is_conv: unsafe extern "win64" fn(u8) -> u8 = unsafe { std::mem::transmute(base + RVA_IS_ANY_CONVERSATION_PLAYING) };
        let playing = unsafe { is_conv(0) } != 0;
        if playing {
            bits |= BIT_CONVERSATION;
        }
        if LAST_LOGGED_CONVERSATION.swap(playing, Ordering::Relaxed) != playing {
            tracing::info!("custom-radio conversation ducking: active={playing}");
        }
    }

    if HAVE_GET_RADIO_STATION.load(Ordering::Relaxed)
        && let Some(mgr) = read::<usize>(base + RVA_RADIO_STATION_MGR).filter(|&m| m > 0x10000)
    {
        let get_st: unsafe extern "win64" fn(usize) -> usize =
            unsafe { std::mem::transmute(base + RVA_GET_PLAYER_RADIO_STATION) };
        let st_ptr = unsafe { get_st(mgr) };
        LAST_GAME_STATION_PTR.store(st_ptr, Ordering::Release);
    }

    GAME_STATE_BITS.store(bits, Ordering::Release);
}
