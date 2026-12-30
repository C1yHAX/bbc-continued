use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::pack::OralRole;
use crate::rva::{
    RVA_PLAY_PED_SPEECH, RVA_SPEECH_GET_BANK_ID, RVA_SPEECH_GET_WAVE_SLOT, RVA_SPEECH_HANDLE_CTOR, RVA_SPEECH_HANDLE_DTOR,
    RVA_SPEECH_HANDLE_RESOLVE, RVA_SPEECH_INIT_PARAMS_CTOR, RVA_SPEECH_INIT_PARAMS_DTOR, RVA_SPEECH_LOAD_BANK,
    RVA_SPEECH_RELEASE_BANK, RVA_SPEECH_REQUEST_BANK, RVA_SPEECH_SET_PARAMS, RVA_SPEECH_SOUND_VTABLE_DUMMY,
    RVA_SPEECH_SOUND_VTABLE_WAVE, RVA_STOP_SPEECH_HANDLE, RVA_SYS_MEM_FREE, base, is_ped_live, is_valid_ptr, rd,
    speech_api_verified,
};

#[inline]
pub const fn partial_joaat(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let c = if b >= b'A' && b <= b'Z' {
            b + 32
        } else if b == b'\\' {
            b'/'
        } else {
            b
        };
        h = h.wrapping_add(c as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h
}

pub const CTX_MOAN_INTIMATE: u32 = partial_joaat("moan_intimate");
pub const CTX_KISS: u32 = partial_joaat("kiss");
pub const CTX_LAUGH_INTIMATE: u32 = partial_joaat("laugh_intimate");
pub const CTX_SIGH_LOW: u32 = partial_joaat("sigh_low");
pub const CTX_SIGH_HIGH: u32 = partial_joaat("sigh_high");

pub const CTX_SCREAM_PANIC_SHORT: u32 = partial_joaat("scream_panic_short");
pub const CTX_SCREAM_PANIC: u32 = partial_joaat("scream_panic");
pub const CTX_PAIN_LOW: u32 = partial_joaat("pain_low");
pub const CTX_PAIN_MEDIUM: u32 = partial_joaat("pain_medium");

pub const CTX_GREET_FRIENDLY: u32 = partial_joaat("greet_friendly");
pub const CTX_GET_LOST: u32 = partial_joaat("get_lost");
pub const CTX_GENERIC_CURSE_HIGH: u32 = partial_joaat("generic_curse_high");
pub const CTX_GENERIC_SHOCKED: u32 = partial_joaat("generic_shocked");

pub const VOICE_LUCIA_VOFX: [u32; 4] = [0xACC5_032E, 0x2CB1_8305, 0xA2F0_6F81, 0x9094_CACA];
pub const VOICE_JASON_VOFX: [u32; 4] = [0x6A3D_6867, 0x3B9F_8B2C, 0x1582_BEF3, 0xE7E0_63B3];

const SPEECH_PARAMS_FORCE: u32 = 0xF85D_D899;

const OFF_PARAMS_PINNED_SLOT: usize = 0x48;
const OFF_PARAMS_COLLISION_MASK: usize = 0x80;
const OFF_PARAMS_BUF_PTR: usize = 0xD8;
const OFF_PARAMS_BUF_FLAG: usize = 0xE2;
const OFF_PARAMS_VOICE_HASH: usize = 0x118;
const OFF_PARAMS_SUB_DTOR: usize = 0x120;
const OFF_PARAMS_CONTEXT_HASH: usize = 0x130;
const OFF_PARAMS_SCRIPT_FLAG: usize = 0x19B;
const OFF_PARAMS_ALLOW_REPEAT_A: usize = 0x1A2;
const OFF_PARAMS_ALLOW_REPEAT_B: usize = 0x1A8;
const OFF_PARAMS_SKIP_PROB_ROLL: usize = 0x1B4;

const INVALID_SLOT_HANDLE: u32 = 0x1FFFF;

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct BankSlotRef {
    pad0: u64,
    slot_handle: u32,
    pad1: u32,
    bank_id: u32,
    pad2: u32,
    pad3: u64,
}

impl BankSlotRef {
    const fn empty() -> Self {
        Self { pad0: 0, slot_handle: INVALID_SLOT_HANDLE, pad1: 0, bank_id: u32::MAX, pad2: 0, pad3: 0 }
    }
}

#[repr(C)]
struct BankFlagsArray {
    ptr: *const u32,
    count_cap: u32,
    pad: u32,
}

static PIN_BANK_FLAGS_VALUE: u32 = 3;

const BANKS_PER_VOICE: usize = 4;
const PANIC_BANK: usize = 2 * BANKS_PER_VOICE;
const NUM_PINNED_BANKS: usize = PANIC_BANK + 1;

const PINNED_BANK_VOICES: [u32; NUM_PINNED_BANKS] = [
    VOICE_LUCIA_VOFX[0],
    VOICE_LUCIA_VOFX[1],
    VOICE_LUCIA_VOFX[2],
    VOICE_LUCIA_VOFX[3],
    VOICE_JASON_VOFX[0],
    VOICE_JASON_VOFX[1],
    VOICE_JASON_VOFX[2],
    VOICE_JASON_VOFX[3],
    0x5F45_3047,
];
const PINNED_BANK_NAMES: [&str; NUM_PINNED_BANKS] = [
    "lucia_01",
    "lucia_02",
    "lucia_03",
    "lucia_04",
    "jason_01",
    "jason_02",
    "jason_03",
    "jason_04",
    "vofx_set_female_neutral_01",
];

const PIN_ORDER: [usize; NUM_PINNED_BANKS] = [0, 4, PANIC_BANK, 1, 5, 2, 6, 3, 7];

static mut PINNED_BANK_REFS: [BankSlotRef; NUM_PINNED_BANKS] = [BankSlotRef::empty(); NUM_PINNED_BANKS];

fn is_panic(ctx: u32) -> bool {
    matches!(ctx, CTX_SCREAM_PANIC_SHORT | CTX_SCREAM_PANIC)
}

#[inline]
pub const fn is_play_speech_ok(rc: i32) -> bool {
    rc >= 0x4B && rc <= 0x4F
}

#[inline]
pub fn is_intimacy_speech_context(ctx_hash: u32) -> bool {
    matches!(ctx_hash, CTX_MOAN_INTIMATE | CTX_KISS | CTX_LAUGH_INTIMATE | CTX_SIGH_LOW | CTX_SIGH_HIGH)
        || is_intense_context(ctx_hash)
}

#[inline]
pub fn is_intense_context(ctx_hash: u32) -> bool {
    (is_panic(ctx_hash) || matches!(ctx_hash, CTX_PAIN_LOW | CTX_PAIN_MEDIUM)) && SCENE_VOCALS_LIVE.load(Ordering::Relaxed)
}

#[inline]
pub const fn context_name(ctx_hash: u32) -> &'static str {
    match ctx_hash {
        CTX_MOAN_INTIMATE => "moan_intimate",
        CTX_KISS => "kiss",
        CTX_LAUGH_INTIMATE => "laugh_intimate",
        CTX_SIGH_LOW => "sigh_low",
        CTX_SIGH_HIGH => "sigh_high",
        CTX_SCREAM_PANIC_SHORT => "scream_panic_short",
        CTX_SCREAM_PANIC => "scream_panic",
        CTX_PAIN_LOW => "pain_low",
        CTX_PAIN_MEDIUM => "pain_medium",
        _ => "unknown",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VocalIntensity {
    Soft = 0,
    Normal = 1,
    Wild = 2,
}

impl VocalIntensity {
    pub const fn labels() -> [&'static str; 3] {
        ["Soft (moans only)", "Normal (screams build up)", "Wild (frequent screams)"]
    }
    pub const fn from_idx(i: usize) -> Self {
        match i {
            0 => Self::Soft,
            2 => Self::Wild,
            _ => Self::Normal,
        }
    }
    const fn chance_mul(self) -> f32 {
        match self {
            Self::Soft => 0.0,
            Self::Normal => 1.0,
            Self::Wild => 2.1,
        }
    }
    const fn cooldown_mul(self) -> f32 {
        match self {
            Self::Soft | Self::Normal => 1.0,
            Self::Wild => 0.55,
        }
    }
}

static VOCAL_INTENSITY: AtomicU32 = AtomicU32::new(VocalIntensity::Normal as u32);
static SCENE_VOCALS_LIVE: AtomicBool = AtomicBool::new(false);

pub fn vocal_intensity_idx() -> usize {
    VOCAL_INTENSITY.load(Ordering::Relaxed) as usize
}

pub fn set_vocal_intensity_idx(i: usize) {
    VOCAL_INTENSITY.store(VocalIntensity::from_idx(i) as u32, Ordering::Relaxed);
}

#[inline]
fn vocal_intensity() -> VocalIntensity {
    VocalIntensity::from_idx(vocal_intensity_idx())
}

#[derive(Clone, Copy)]
struct IntenseCue {
    ctx: u32,
    weight: u32,
    min_heat: f32,
}

const FEMALE_INTENSE: [IntenseCue; 4] = [
    IntenseCue { ctx: CTX_SCREAM_PANIC_SHORT, weight: 45, min_heat: 0.0 },
    IntenseCue { ctx: CTX_PAIN_MEDIUM, weight: 30, min_heat: 0.0 },
    IntenseCue { ctx: CTX_PAIN_LOW, weight: 15, min_heat: 0.25 },
    IntenseCue { ctx: CTX_SCREAM_PANIC, weight: 10, min_heat: 0.6 },
];
const MALE_INTENSE: [IntenseCue; 2] = [
    IntenseCue { ctx: CTX_PAIN_LOW, weight: 60, min_heat: 0.0 },
    IntenseCue { ctx: CTX_PAIN_MEDIUM, weight: 40, min_heat: 0.35 },
];
const MAX_INTENSE_CUES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IntenseRoute {
    VofxPinned = 0,
    VofxStream = 1,
    NativeVoice = 2,
}
const ROUTES: [IntenseRoute; 3] = [IntenseRoute::VofxPinned, IntenseRoute::VofxStream, IntenseRoute::NativeVoice];
const ROUTE_MAX_FAILS: u8 = 2;

#[derive(Clone, Copy)]
struct IntenseRoutes {
    consecutive_fails: [[u8; 3]; MAX_INTENSE_CUES],
    fails: [[u16; 3]; MAX_INTENSE_CUES],
    oks: [[u16; 3]; MAX_INTENSE_CUES],
}

impl IntenseRoutes {
    const fn new() -> Self {
        Self { consecutive_fails: [[0; 3]; MAX_INTENSE_CUES], fails: [[0; 3]; MAX_INTENSE_CUES], oks: [[0; 3]; MAX_INTENSE_CUES] }
    }
    fn first_live_route(&self, cue: usize, pinned_ready: bool) -> Option<IntenseRoute> {
        ROUTES.iter().copied().find(|&r| {
            (r != IntenseRoute::VofxPinned || pinned_ready) && self.consecutive_fails[cue][r as usize] < ROUTE_MAX_FAILS
        })
    }
    fn mark_fail(&mut self, cue: usize, route: IntenseRoute) {
        let f = &mut self.fails[cue][route as usize];
        *f = f.saturating_add(1);
        let streak = &mut self.consecutive_fails[cue][route as usize];
        *streak = streak.saturating_add(1);
    }
    fn mark_ok(&mut self, cue: usize, route: IntenseRoute) {
        self.consecutive_fails[cue][route as usize] = 0;
        let o = &mut self.oks[cue][route as usize];
        *o = o.saturating_add(1);
    }
}

#[derive(Clone, Copy)]
struct PendingVerify {
    ctx: u32,
    bank: Option<usize>,
    intense: Option<(usize, IntenseRoute)>,
    at_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VocalMood {
    ForeplayKiss,
    Oral,
    SlowSex,
    FastSex,
}

impl VocalMood {
    pub fn classify(stage_id: &str, stage_label: &str, oral_mouth_open: f32) -> Self {
        if oral_mouth_open > 0.3 {
            return Self::Oral;
        }
        let s = format!("{} {}", stage_id.to_ascii_lowercase(), stage_label.to_ascii_lowercase());
        if s.contains("oral") || s.contains("blowjob") {
            Self::Oral
        } else if s.contains("kiss") || s.contains("foreplay") {
            Self::ForeplayKiss
        } else if s.contains("fast") || s.contains("press") || s.contains("cowgirl") {
            Self::FastSex
        } else {
            Self::SlowSex
        }
    }
}

#[repr(C, align(16))]
struct SpeechInitParams([u8; 0x240]);

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct SpeechHandle([u64; 2]);

struct AudioState {
    active: bool,
    pending_stop: bool,
    banks_pinned: bool,
    banks_ready_logged: bool,
    banks_pin_ms: u64,
    pinned_ok: [bool; NUM_PINNED_BANKS],
    bank_status: [i32; NUM_PINNED_BANKS],
    last_bank: [usize; 2],
    heat: f32,
    heat_ms: u64,
    last_intense_ms: [u64; 2],
    routes: [IntenseRoutes; 2],
    verify: [Option<PendingVerify>; 2],
    intense_ok: u64,
    intense_fail: u64,
    actor0: usize,
    actor1: usize,
    mood: VocalMood,
    oral_role: OralRole,
    speed: f32,
    next_actor0_ms: u64,
    next_actor1_ms: u64,
    handle0: SpeechHandle,
    handle1: SpeechHandle,
    probe0_at_ms: u64,
    probe1_at_ms: u64,
    probed0: u32,
    probed1: u32,
    rng: u64,
    played_ok: u64,
    played_fail: u64,
    logged_ok0: u32,
    logged_ok1: u32,
    last_fail_log_ms: u64,
    forced_ctx0: u32,
    forced_ctx1: u32,
    force_cut_speech: bool,
}

impl AudioState {
    const fn new() -> Self {
        Self {
            active: false,
            pending_stop: false,
            banks_pinned: false,
            banks_ready_logged: false,
            banks_pin_ms: 0,
            pinned_ok: [false; NUM_PINNED_BANKS],
            bank_status: [-1; NUM_PINNED_BANKS],
            last_bank: [usize::MAX; 2],
            heat: 0.0,
            heat_ms: 0,
            last_intense_ms: [0; 2],
            routes: [IntenseRoutes::new(); 2],
            verify: [None; 2],
            intense_ok: 0,
            intense_fail: 0,
            actor0: 0,
            actor1: 0,
            mood: VocalMood::ForeplayKiss,
            oral_role: OralRole::None,
            speed: 1.0,
            next_actor0_ms: 0,
            next_actor1_ms: 0,
            handle0: SpeechHandle([0, 0]),
            handle1: SpeechHandle([0, 0]),
            probe0_at_ms: 0,
            probe1_at_ms: 0,
            probed0: 0,
            probed1: 0,
            rng: 0x9E37_79B9_7F4A_7C15,
            played_ok: 0,
            played_fail: 0,
            logged_ok0: 0,
            logged_ok1: 0,
            last_fail_log_ms: 0,
            forced_ctx0: 0,
            forced_ctx1: 0,
            force_cut_speech: false,
        }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.rng >> 32) as u32
    }

    #[inline]
    fn rand_range_ms(&mut self, lo: u64, hi: u64) -> u64 {
        if hi <= lo {
            return lo;
        }
        lo + (u64::from(self.next_u32()) % (hi - lo + 1))
    }

    fn pick_context_and_delay(&mut self, is_female: bool) -> (u32, u64) {
        let roll = self.next_u32() % 100;
        let inv_spd = (1.0 / self.speed.clamp(0.4, 2.5)) as f64;
        let scale = |ms: u64| ((ms as f64) * inv_spd).clamp(650.0, 6500.0) as u64;
        match (self.mood, is_female) {
            (VocalMood::ForeplayKiss, true) => {
                let ctx = if roll < 68 {
                    CTX_MOAN_INTIMATE
                } else if roll < 90 {
                    CTX_KISS
                } else {
                    CTX_LAUGH_INTIMATE
                };
                let d = self.rand_range_ms(950, 1650);
                (ctx, scale(d))
            }
            (VocalMood::ForeplayKiss, false) => {
                let ctx = if roll < 42 {
                    CTX_MOAN_INTIMATE
                } else if roll < 76 {
                    CTX_KISS
                } else {
                    CTX_SIGH_LOW
                };
                let d = self.rand_range_ms(1900, 3000);
                (ctx, scale(d))
            }
            (VocalMood::Oral, true) => {
                if self.oral_role == OralRole::MaleToFemale {
                    let ctx = if roll < 92 { CTX_MOAN_INTIMATE } else { CTX_LAUGH_INTIMATE };
                    let d = self.rand_range_ms(850, 1450);
                    (ctx, scale(d))
                } else {
                    let ctx = if roll < 88 { CTX_MOAN_INTIMATE } else { CTX_KISS };
                    let d = self.rand_range_ms(1450, 2350);
                    (ctx, scale(d))
                }
            }
            (VocalMood::Oral, false) => {
                if self.oral_role == OralRole::MaleToFemale {
                    let ctx = if roll < 55 { CTX_KISS } else { CTX_SIGH_LOW };
                    let d = self.rand_range_ms(2200, 3400);
                    (ctx, scale(d))
                } else {
                    let ctx = if roll < 65 {
                        CTX_MOAN_INTIMATE
                    } else if roll < 85 {
                        CTX_SIGH_LOW
                    } else {
                        CTX_SIGH_HIGH
                    };
                    let d = self.rand_range_ms(1350, 2250);
                    (ctx, scale(d))
                }
            }
            (VocalMood::SlowSex, true) => {
                let ctx = if roll < 90 {
                    CTX_MOAN_INTIMATE
                } else if roll < 96 {
                    CTX_LAUGH_INTIMATE
                } else {
                    CTX_KISS
                };
                let d = self.rand_range_ms(950, 1650);
                (ctx, scale(d))
            }
            (VocalMood::SlowSex, false) => {
                let ctx = if roll < 65 {
                    CTX_MOAN_INTIMATE
                } else if roll < 86 {
                    CTX_SIGH_LOW
                } else {
                    CTX_SIGH_HIGH
                };
                let d = self.rand_range_ms(2000, 3100);
                (ctx, scale(d))
            }
            (VocalMood::FastSex, true) => {
                let ctx = CTX_MOAN_INTIMATE;
                let d = self.rand_range_ms(750, 1200);
                (ctx, scale(d))
            }
            (VocalMood::FastSex, false) => {
                let ctx = if roll < 75 { CTX_MOAN_INTIMATE } else { CTX_SIGH_HIGH };
                let d = self.rand_range_ms(1500, 2400);
                (ctx, scale(d))
            }
        }
    }

    fn pick_pinned_voice(&mut self, is_female: bool, slots: &[u32; NUM_PINNED_BANKS]) -> usize {
        let base_idx = if is_female { 0 } else { BANKS_PER_VOICE };
        let actor_slot = usize::from(is_female);
        let last = self.last_bank[actor_slot];
        let mut cands = [0usize; BANKS_PER_VOICE];
        let mut n = 0;
        for (offset, &handle) in slots[base_idx..base_idx + BANKS_PER_VOICE].iter().enumerate() {
            if handle != INVALID_SLOT_HANDLE {
                cands[n] = base_idx + offset;
                n += 1;
            }
        }
        if n == 0 {
            for i in base_idx..base_idx + BANKS_PER_VOICE {
                if self.pinned_ok[i] {
                    cands[n] = i;
                    n += 1;
                }
            }
        }
        if n == 0 {
            cands[0] = base_idx;
            cands[1] = base_idx + 1;
            n = 2;
        }
        let mut idx = cands[(self.next_u32() as usize) % n];
        if n > 1 && idx == last {
            let pos = cands[..n].iter().position(|&c| c == idx).unwrap_or(0);
            idx = cands[(pos + 1 + (self.next_u32() as usize) % (n - 1)) % n];
        }
        idx
    }

    fn update_heat(&mut self, now_ms: u64) {
        if self.heat_ms == 0 {
            self.heat_ms = now_ms;
            return;
        }
        let dt = (now_ms.saturating_sub(self.heat_ms).min(250) as f32) / 1000.0;
        self.heat_ms = now_ms;
        let spd = self.speed.clamp(0.4, 2.5);
        let rate = match self.mood {
            VocalMood::FastSex => spd / 55.0,
            VocalMood::SlowSex => spd / 110.0,
            VocalMood::Oral if self.oral_role == OralRole::MaleToFemale => spd / 80.0,
            VocalMood::Oral => spd / 180.0,
            VocalMood::ForeplayKiss => -1.0 / 45.0,
        };
        self.heat = (self.heat + rate * dt).clamp(0.0, 1.0);
    }

    fn intense_chance(&self, is_female: bool, intensity: VocalIntensity) -> f32 {
        let h = self.heat;
        let spd_boost = (0.75 + 0.25 * self.speed.clamp(0.4, 2.5)).clamp(0.85, 1.4);
        let base = match (self.mood, is_female) {
            (VocalMood::ForeplayKiss, _) => 0.0,
            (VocalMood::Oral, true) if self.oral_role != OralRole::MaleToFemale => 0.0,
            (VocalMood::Oral, false) if matches!(self.oral_role, OralRole::MaleToFemale | OralRole::Mutual69) => 0.0,
            (VocalMood::Oral, true) => 0.06 + 0.16 * h,
            (VocalMood::Oral, false) => 0.03 + 0.05 * h,
            (VocalMood::SlowSex, true) => 0.03 + 0.09 * h,
            (VocalMood::SlowSex, false) => 0.02 + 0.04 * h,
            (VocalMood::FastSex, true) => 0.10 + 0.22 * h,
            (VocalMood::FastSex, false) => 0.05 + 0.10 * h,
        };
        (base * spd_boost * intensity.chance_mul()).clamp(0.0, 0.85)
    }

    fn intense_cooldown_ms(&self, is_female: bool, intensity: VocalIntensity) -> u64 {
        let base = if is_female { 3800.0 } else { 6500.0 };
        let inv_spd = 1.0 / self.speed.clamp(0.4, 2.5);
        (base * inv_spd.clamp(0.6, 1.6) * intensity.cooldown_mul()) as u64
    }

    fn pick_intense_cue(
        &mut self,
        is_female: bool,
        slots: &[u32; NUM_PINNED_BANKS],
        opening: bool,
    ) -> Option<(usize, IntenseRoute)> {
        let cues: &[IntenseCue] = if is_female { &FEMALE_INTENSE } else { &MALE_INTENSE };
        let routes = &self.routes[usize::from(is_female)];
        let start = if is_female { 0 } else { BANKS_PER_VOICE };
        let character_ready = slots[start..start + BANKS_PER_VOICE].iter().any(|&h| h != INVALID_SLOT_HANDLE);
        let mut live = [None; MAX_INTENSE_CUES];
        let mut total = 0;
        for (i, c) in cues.iter().enumerate() {
            if self.heat < c.min_heat {
                continue;
            }
            let ready = if is_panic(c.ctx) { slots[PANIC_BANK] != INVALID_SLOT_HANDLE } else { character_ready };
            let Some(route) = routes.first_live_route(i, ready) else { continue };
            if opening && routes.fails[i] == [0; 3] {
                return Some((i, route));
            }
            live[i] = Some(route);
            total += c.weight;
        }
        if total == 0 {
            return None;
        }
        let mut roll = self.next_u32() % total;
        for (i, c) in cues.iter().enumerate() {
            let Some(route) = live[i] else { continue };
            if roll < c.weight {
                return Some((i, route));
            }
            roll -= c.weight;
        }
        None
    }
}

#[inline]
fn intense_cue(is_female: bool, cue: usize) -> IntenseCue {
    if is_female { FEMALE_INTENSE[cue] } else { MALE_INTENSE[cue] }
}

pub static ORIG_STOP_LIVE_SPEECH: AtomicUsize = AtomicUsize::new(0);
static STOP_OBSERVER_LOGGED: AtomicU32 = AtomicU32::new(0);

static STATE: Mutex<AudioState> = Mutex::new(AudioState::new());
static AUDIO_ENABLED: AtomicBool = AtomicBool::new(true);
static LAST_VOCAL_MS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static LAST_VOCAL_CTX: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

pub fn trigger_climax_vocal(now_ms: u64, is_peak: bool) {
    let Ok(mut s) = STATE.lock() else { return };
    if !s.active || !AUDIO_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    if is_peak {
        s.forced_ctx1 = CTX_MOAN_INTIMATE;
        s.forced_ctx0 = CTX_MOAN_INTIMATE;
        s.force_cut_speech = true;
        s.next_actor1_ms = now_ms;
        s.next_actor0_ms = now_ms.saturating_add(140);
    } else {
        s.forced_ctx1 = 0;
        s.forced_ctx0 = CTX_SIGH_LOW;
        s.force_cut_speech = false;
        s.next_actor0_ms = now_ms.saturating_add(450);
    }
}

#[inline]
pub fn vocal_pulse(actor_idx: usize, now_ms: u64) -> (f32, u32) {
    if actor_idx > 1 {
        return (0.0, 0);
    }
    let t0 = LAST_VOCAL_MS[actor_idx].load(Ordering::Acquire);
    if t0 == 0 || now_ms < t0 {
        return (0.0, 0);
    }
    let dt = now_ms.saturating_sub(t0);
    let ctx = LAST_VOCAL_CTX[actor_idx].load(Ordering::Relaxed);
    let (rise, release) = if is_panic(ctx) { (110u64, 1500u64) } else { (160u64, 890u64) };
    if dt >= rise + release {
        return (0.0, 0);
    }
    let env = if dt < rise {
        let u = dt as f32 / rise as f32;
        u * u * (3.0 - 2.0 * u)
    } else {
        let u = ((dt - rise) as f32 / release as f32).clamp(0.0, 1.0);
        let s = 1.0 - u;
        s * s
    };
    (env, ctx)
}

pub fn start_scene_audio(
    actor0: usize,
    actor1: usize,
    stage_id: &str,
    stage_label: &str,
    oral_mouth_open: f32,
    oral_role: OralRole,
    speed: f32,
    now_ms: u64,
) {
    let mood = VocalMood::classify(stage_id, stage_label, oral_mouth_open);
    if let Ok(mut s) = STATE.lock() {
        s.active = true;
        s.pending_stop = false;
        s.actor0 = actor0;
        s.actor1 = actor1;
        s.mood = mood;
        s.oral_role = oral_role;
        s.speed = speed.clamp(0.4, 2.5);
        s.rng ^= now_ms.wrapping_mul(0x517C_C1B7_2722_0A95);
        s.next_actor1_ms = now_ms.saturating_add(120);
        s.next_actor0_ms = now_ms.saturating_add(950);
        s.played_ok = 0;
        s.played_fail = 0;
        s.logged_ok0 = 0;
        s.logged_ok1 = 0;
        s.probe0_at_ms = 0;
        s.probe1_at_ms = 0;
        s.probed0 = 0;
        s.probed1 = 0;
        s.banks_ready_logged = false;
        s.banks_pin_ms = now_ms;
        s.last_fail_log_ms = 0;
        s.last_bank = [usize::MAX; 2];
        s.heat = 0.0;
        s.heat_ms = 0;
        s.last_intense_ms = [now_ms; 2];
        s.routes = [IntenseRoutes::new(); 2];
        s.verify = [None; 2];
        s.intense_ok = 0;
        s.intense_fail = 0;
    }
    SCENE_VOCALS_LIVE.store(true, Ordering::Relaxed);
    LAST_VOCAL_MS[0].store(0, Ordering::Relaxed);
    LAST_VOCAL_MS[1].store(0, Ordering::Relaxed);
    LAST_VOCAL_CTX[0].store(0, Ordering::Relaxed);
    LAST_VOCAL_CTX[1].store(0, Ordering::Relaxed);
    STOP_OBSERVER_LOGGED.store(0, Ordering::Relaxed);
    tracing::info!(
        "intimacy[audio]: armed native 3D ped vocalizations (mood={mood:?}, speed={speed:.2}x, intensity={:?}, api_verified={})",
        vocal_intensity(),
        speech_api_verified()
    );
}

pub fn update_stage(stage_id: &str, stage_label: &str, oral_mouth_open: f32, oral_role: OralRole, speed: f32, now_ms: u64) {
    let mood = VocalMood::classify(stage_id, stage_label, oral_mouth_open);
    if let Ok(mut s) = STATE.lock() {
        if !s.active {
            return;
        }
        let mood_changed = s.mood != mood || s.oral_role != oral_role;
        s.forced_ctx0 = 0;
        s.forced_ctx1 = 0;
        s.force_cut_speech = false;
        s.mood = mood;
        s.oral_role = oral_role;
        s.speed = speed.clamp(0.4, 2.5);
        let cap1 = now_ms.saturating_add(220);
        if s.next_actor1_ms > cap1 {
            s.next_actor1_ms = cap1;
        }
        if mood_changed {
            let cap0 = now_ms.saturating_add(950);
            if s.next_actor0_ms > cap0 {
                s.next_actor0_ms = cap0;
            }
        }
    }
}

pub fn update_speed(speed: f32) {
    if let Ok(mut s) = STATE.lock() {
        s.speed = speed.clamp(0.4, 2.5);
    }
}

pub fn request_stop_scene_audio() {
    if let Ok(mut s) = STATE.lock() {
        if s.active || s.banks_pinned || s.handle0.0[0] != 0 || s.handle1.0[0] != 0 {
            s.active = false;
            s.pending_stop = true;
        }
    }
}

pub fn has_work() -> bool {
    STATE.try_lock().map(|s| s.active || s.pending_stop).unwrap_or(false)
}

unsafe fn resolve_live_speech(b: usize, handle: &SpeechHandle) -> Option<usize> {
    if handle.0[0] == 0 {
        return None;
    }
    unsafe {
        let resolve: unsafe extern "win64" fn(u64) -> usize = std::mem::transmute(b + RVA_SPEECH_HANDLE_RESOLVE);
        let live = resolve(handle.0[0]);
        is_valid_ptr(live).then_some(live)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Playback {
    Preparing,
    Playing,
    Finished,
    Cancelled,
    Failed,
}

fn stopped_playback(reason: u32) -> Playback {
    match reason {
        0 => Playback::Cancelled,
        1 => Playback::Finished,
        _ => Playback::Failed,
    }
}

unsafe fn playback_status(b: usize, handle: &SpeechHandle, pending: PendingVerify) -> Playback {
    unsafe {
        let Some(live) = resolve_live_speech(b, handle) else {
            return if handle.0[0] == 0 { stopped_playback(handle.0[1] as u32) } else { Playback::Failed };
        };
        live_playback_status(b, live, pending)
    }
}

unsafe fn live_playback_status(b: usize, live: usize, pending: PendingVerify) -> Playback {
    unsafe {
        match rd::<u32>(live + 0x214) {
            Some(6) => stopped_playback(rd::<u32>(live + 0x218).unwrap_or(0)),
            Some(state @ (4 | 5)) => {
                let Some(sound) = rd::<usize>(live + 0x1C8).filter(|&p| is_valid_ptr(p)) else {
                    return Playback::Preparing;
                };
                let vt = rd::<usize>(sound);
                if vt == Some(b + RVA_SPEECH_SOUND_VTABLE_DUMMY) {
                    Playback::Failed
                } else if vt == Some(b + RVA_SPEECH_SOUND_VTABLE_WAVE) && rd::<u8>(sound + 0xA8D).unwrap_or(0) & 1 != 0 {
                    if pending.intense.is_some() {
                        let ctx = rd::<u32>(sound + 0xA3C).unwrap_or(0);
                        let voice = rd::<u32>(sound + 0xA30).unwrap_or(0);
                        let wave = rd::<u32>(sound + 0xA38).unwrap_or(0);
                        tracing::info!(
                            "intimacy[audio]: INTENSE wave '{}' requested='{}' state={state} voice={voice:#x} wave={wave:#x}",
                            context_name(ctx),
                            context_name(pending.ctx)
                        );
                        if ctx != pending.ctx {
                            return Playback::Failed;
                        }
                    }
                    Playback::Playing
                } else {
                    Playback::Preparing
                }
            }
            _ => Playback::Preparing,
        }
    }
}

unsafe fn stop_and_release_handle(b: usize, handle: &mut SpeechHandle) {
    if handle.0[0] != 0 {
        unsafe {
            let resolve: unsafe extern "win64" fn(u64) -> usize = std::mem::transmute(b + RVA_SPEECH_HANDLE_RESOLVE);
            let live = resolve(handle.0[0]);
            if is_valid_ptr(live) {
                let stop: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_STOP_SPEECH_HANDLE);
                stop(live, 0);
            }
            let dtor: unsafe extern "win64" fn(*mut SpeechHandle) = std::mem::transmute(b + RVA_SPEECH_HANDLE_DTOR);
            dtor(handle as *mut SpeechHandle);
        }
    }
    handle.0 = [0, 0];
}

unsafe fn slot_load_status(b: usize, slot_handle: u32) -> i32 {
    if slot_handle == INVALID_SLOT_HANDLE {
        return -1;
    }
    unsafe {
        let get_slot: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_SPEECH_GET_WAVE_SLOT);
        let slot = get_slot(slot_handle);
        if !is_valid_ptr(slot) {
            return -1;
        }
        let Some(vt) = rd::<usize>(slot).filter(|&p| is_valid_ptr(p)) else { return -1 };
        let Some(fn_ptr) = rd::<usize>(vt + 0x30).filter(|&p| is_valid_ptr(p)) else { return -1 };
        let get_status: unsafe extern "win64" fn(usize) -> i32 = std::mem::transmute(fn_ptr);
        get_status(slot)
    }
}

unsafe fn log_live_snapshot(b: usize, prefix: &str, live: usize) {
    unsafe {
        let state = rd::<u32>(live + 0x214).unwrap_or(0);
        let bmode = rd::<u32>(live + 0x1F8).unwrap_or(0);
        let stype = rd::<u32>(live + 0x1F4).unwrap_or(0);
        let pslot = rd::<u32>(live + 0x1EC).unwrap_or(INVALID_SLOT_HANDLE);
        let wslot = rd::<u32>(live + 0xA0).unwrap_or(INVALID_SLOT_HANDLE);
        let wslot_st = slot_load_status(b, wslot);
        let snd = rd::<usize>(live + 0x1C8).unwrap_or(0);
        if is_valid_ptr(snd) {
            let vt = rd::<usize>(snd).unwrap_or(0);
            let kind = if vt == b + RVA_SPEECH_SOUND_VTABLE_WAVE {
                "Wave(Type2)"
            } else if vt == b + RVA_SPEECH_SOUND_VTABLE_DUMMY {
                "Dummy(Type3)"
            } else {
                "Other"
            };
            let tid = rd::<u32>(snd + 0xA84).unwrap_or(0);
            let flags = rd::<u8>(snd + 0xA8D).unwrap_or(0);
            let bank = rd::<u32>(snd + 0xA1C).unwrap_or(0);
            let voice = rd::<u32>(snd + 0xA30).unwrap_or(0);
            let wave_hash = rd::<u32>(snd + 0xA38).unwrap_or(0);
            let ctx = rd::<u32>(snd + 0xA3C).unwrap_or(0);
            let var = rd::<u32>(snd + 0xA40).unwrap_or(0);
            let inner_h = rd::<u32>(snd + 0x1C8).unwrap_or(0);
            tracing::info!(
                "intimacy[audio]: {prefix} '{}' state={state} bmode={bmode} stype={stype} kind={kind} started={} flags_d={flags:#x} timer={tid} bank={bank:#x} voice={voice:#x} var={var} wave={wave_hash:#x} inner_h={inner_h:#x} pslot={pslot:#x} wslot={wslot:#x}(st={wslot_st})",
                context_name(ctx),
                flags & 1
            );
        } else {
            tracing::info!(
                "intimacy[audio]: {prefix} state={state} bmode={bmode} stype={stype} snd=0 pslot={pslot:#x} wslot={wslot:#x}(st={wslot_st})"
            );
        }
    }
}

pub extern "win64" fn hook_stop_live_speech(live: usize, reason: u32) {
    if reason != 1 {
        let b = base();
        if b != 0 && is_valid_ptr(live) {
            unsafe {
                let pre_state = rd::<u32>(live + 0x214).unwrap_or(6);
                if pre_state != 6 {
                    let snd = rd::<usize>(live + 0x1C8).unwrap_or(0);
                    if is_valid_ptr(snd) {
                        let ctx = rd::<u32>(snd + 0xA3C).unwrap_or(0);
                        if is_intimacy_speech_context(ctx) {
                            let n = STOP_OBSERVER_LOGGED.fetch_add(1, Ordering::Relaxed);
                            if n < 6 {
                                let tag = format!("STOP(reason={reason:#x}/{reason})");
                                log_live_snapshot(b, &tag, live);
                            }
                        }
                    }
                }
            }
        }
    }
    let orig_addr = ORIG_STOP_LIVE_SPEECH.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "win64" fn(usize, u32) = unsafe { std::mem::transmute(orig_addr) };
        orig(live, reason);
    }
}

unsafe fn log_live_handle_probe(b: usize, label: &str, handle: &SpeechHandle) {
    if handle.0[0] == 0 {
        let stop_reason = (handle.0[1] & 0xFFFF_FFFF) as u32;
        let stop_time_ms = (handle.0[1] >> 32) as u32;
        tracing::info!(
            "intimacy[audio]: probe {label} handle=0 (cleared: stop_reason={stop_reason:#x}/{stop_reason}, stop_t={stop_time_ms})"
        );
        return;
    }
    unsafe {
        let resolve: unsafe extern "win64" fn(u64) -> usize = std::mem::transmute(b + RVA_SPEECH_HANDLE_RESOLVE);
        let live = resolve(handle.0[0]);
        if !is_valid_ptr(live) {
            let raw_live = handle.0[0] as usize;
            let raw_reason = if is_valid_ptr(raw_live) { rd::<u32>(raw_live + 0x218).unwrap_or(0) } else { 0 };
            tracing::info!("intimacy[audio]: probe {label} live=0 (state=6 stopped, reason={raw_reason:#x}/{raw_reason})");
            return;
        }
        let tag = format!("probe {label}");
        log_live_snapshot(b, &tag, live);
    }
}

unsafe fn pin_vofx_banks_on_main_thread(
    b: usize,
    pinned_ok: &mut [bool; NUM_PINNED_BANKS],
    bank_status: &mut [i32; NUM_PINNED_BANKS],
) {
    unsafe {
        let get_bank_id: unsafe extern "win64" fn(*mut u32, *const u32, *const u32) =
            std::mem::transmute(b + RVA_SPEECH_GET_BANK_ID);
        let request_bank: unsafe extern "win64" fn(*mut BankSlotRef, u32, *const BankFlagsArray) -> u32 =
            std::mem::transmute(b + RVA_SPEECH_REQUEST_BANK);
        let load_bank: unsafe extern "win64" fn(*mut BankSlotRef) = std::mem::transmute(b + RVA_SPEECH_LOAD_BANK);
        let include_panic = vocal_intensity() != VocalIntensity::Soft;
        let flags_arr = BankFlagsArray { ptr: &raw const PIN_BANK_FLAGS_VALUE, count_cap: 0x0002_0001, pad: 0 };
        let mut summary = String::new();
        for (n, &i) in PIN_ORDER.iter().enumerate() {
            if i == PANIC_BANK && !include_panic {
                pinned_ok[i] = false;
                bank_status[i] = -1;
                continue;
            }
            let ctx = if i == PANIC_BANK { CTX_SCREAM_PANIC_SHORT } else { CTX_MOAN_INTIMATE };
            let voice = PINNED_BANK_VOICES[i];
            let mut bank_id: u32 = u32::MAX;
            get_bank_id(&mut bank_id, &voice, &ctx);
            let slot_ref = (&raw mut PINNED_BANK_REFS[i]) as *mut BankSlotRef;
            (*slot_ref).slot_handle = INVALID_SLOT_HANDLE;
            (*slot_ref).bank_id = bank_id;
            let rc = if bank_id < 0xFFFF_FFFD { request_bank(slot_ref, bank_id, &flags_arr) } else { 2 };
            let handle = (*slot_ref).slot_handle;
            let ok = handle != INVALID_SLOT_HANDLE;
            if ok {
                load_bank(slot_ref);
            }
            let st = if ok { slot_load_status(b, handle) } else { -1 };
            pinned_ok[i] = ok;
            bank_status[i] = st;
            if n > 0 {
                summary.push_str(", ");
            }
            summary.push_str(&format!("{}(bank={bank_id:#x},rc={rc},slot={handle:#x},st={st})", PINNED_BANK_NAMES[i]));
        }
        tracing::info!("intimacy[audio]: pinned & loading VOFX wave banks -> {summary}");
    }
}

unsafe fn poll_vofx_bank_status(
    b: usize,
    pinned_ok: &[bool; NUM_PINNED_BANKS],
    bank_status: &mut [i32; NUM_PINNED_BANKS],
) -> (bool, bool, bool) {
    unsafe {
        let load_bank: unsafe extern "win64" fn(*mut BankSlotRef) = std::mem::transmute(b + RVA_SPEECH_LOAD_BANK);
        for i in 0..NUM_PINNED_BANKS {
            if !pinned_ok[i] {
                bank_status[i] = -1;
                continue;
            }
            let slot_ref = (&raw mut PINNED_BANK_REFS[i]) as *mut BankSlotRef;
            let handle = (*slot_ref).slot_handle;
            let mut st = slot_load_status(b, handle);
            if st == 0 {
                load_bank(slot_ref);
                st = slot_load_status(b, handle);
            }
            bank_status[i] = st;
        }
    }
    let lucia_ready = voice_bank_ready(bank_status, true);
    let jason_ready = voice_bank_ready(bank_status, false);
    let all_ready = (0..NUM_PINNED_BANKS).all(|i| !pinned_ok[i] || bank_status[i] == 3);
    (lucia_ready, jason_ready, all_ready)
}

#[inline]
fn voice_bank_ready(bank_status: &[i32; NUM_PINNED_BANKS], is_female: bool) -> bool {
    let base_idx = if is_female { 0 } else { BANKS_PER_VOICE };
    bank_status[base_idx..base_idx + BANKS_PER_VOICE].contains(&3)
}

unsafe fn release_vofx_banks_on_main_thread(
    b: usize,
    pinned_ok: &mut [bool; NUM_PINNED_BANKS],
    bank_status: &mut [i32; NUM_PINNED_BANKS],
) {
    unsafe {
        let release_bank: unsafe extern "win64" fn(*mut BankSlotRef) = std::mem::transmute(b + RVA_SPEECH_RELEASE_BANK);
        for i in 0..NUM_PINNED_BANKS {
            let slot_ref = (&raw mut PINNED_BANK_REFS[i]) as *mut BankSlotRef;
            if (*slot_ref).slot_handle != INVALID_SLOT_HANDLE {
                release_bank(slot_ref);
            }
            (*slot_ref).slot_handle = INVALID_SLOT_HANDLE;
            (*slot_ref).bank_id = u32::MAX;
            pinned_ok[i] = false;
            bank_status[i] = -1;
        }
    }
}

unsafe fn play_ped_vocalization(
    b: usize,
    ped: usize,
    context_hash: u32,
    voice_hash: u32,
    pinned_slot_handle: u32,
    handle: &mut SpeechHandle,
) -> i32 {
    if !is_ped_live(ped) {
        return -1;
    }
    unsafe {
        let params_ctor: unsafe extern "win64" fn(*mut u8) -> *mut u8 = std::mem::transmute(b + RVA_SPEECH_INIT_PARAMS_CTOR);
        let set_params: unsafe extern "win64" fn(*mut u8, u32) = std::mem::transmute(b + RVA_SPEECH_SET_PARAMS);
        let play_ped_speech: unsafe extern "win64" fn(usize, *mut u8, *mut SpeechHandle) -> i32 =
            std::mem::transmute(b + RVA_PLAY_PED_SPEECH);
        let params_sub_dtor: unsafe extern "win64" fn(*mut u8) = std::mem::transmute(b + RVA_SPEECH_INIT_PARAMS_DTOR);
        let sys_free: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_SYS_MEM_FREE);
        let handle_ctor: unsafe extern "win64" fn(*mut SpeechHandle) = std::mem::transmute(b + RVA_SPEECH_HANDLE_CTOR);

        if handle.0[0] != 0 {
            stop_and_release_handle(b, handle);
        }
        handle_ctor(handle as *mut SpeechHandle);

        let mut params = SpeechInitParams([0u8; 0x240]);
        let p = params.0.as_mut_ptr();
        params_ctor(p);
        set_params(p, SPEECH_PARAMS_FORCE);

        if pinned_slot_handle != INVALID_SLOT_HANDLE {
            (p.add(OFF_PARAMS_PINNED_SLOT) as *mut u32).write_unaligned(pinned_slot_handle);
        }
        *p.add(OFF_PARAMS_COLLISION_MASK) = 0;
        (p.add(OFF_PARAMS_CONTEXT_HASH) as *mut u32).write_unaligned(context_hash);
        if voice_hash != 0 {
            (p.add(OFF_PARAMS_VOICE_HASH) as *mut u32).write_unaligned(voice_hash);
        }
        *p.add(OFF_PARAMS_SCRIPT_FLAG) = 1;
        *p.add(OFF_PARAMS_ALLOW_REPEAT_A) = 0;
        *p.add(OFF_PARAMS_ALLOW_REPEAT_B) = 0;
        *p.add(OFF_PARAMS_SKIP_PROB_ROLL) = 1;

        let rc = play_ped_speech(ped, p, handle as *mut SpeechHandle);

        params_sub_dtor(p.add(OFF_PARAMS_SUB_DTOR));
        if rd::<u16>(p as usize + OFF_PARAMS_BUF_FLAG).unwrap_or(0) != 0 {
            if let Some(buf) = rd::<usize>(p as usize + OFF_PARAMS_BUF_PTR).filter(|&ptr| is_valid_ptr(ptr)) {
                sys_free(buf);
            }
        }

        rc
    }
}

struct OneShotSpeechReq {
    ped: usize,
    contexts: [u32; 3],
    count: usize,
}

static ONE_SHOT_QUEUE: Mutex<Vec<OneShotSpeechReq>> = Mutex::new(Vec::new());
static ONE_SHOT_HANDLE: Mutex<SpeechHandle> = Mutex::new(SpeechHandle([0, 0]));

pub fn request_ambient_speech(ped: usize, contexts: &[u32]) {
    if ped == 0 || contexts.is_empty() || !AUDIO_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let mut arr = [0u32; 3];
    let n = contexts.len().min(3);
    arr[..n].copy_from_slice(&contexts[..n]);
    if let Ok(mut q) = ONE_SHOT_QUEUE.lock() {
        if q.len() >= 8 {
            q.remove(0);
        }
        q.push(OneShotSpeechReq { ped, contexts: arr, count: n });
    }
}

fn drain_one_shot_speech_on_main_thread(b: usize) {
    let req = {
        let Ok(mut q) = ONE_SHOT_QUEUE.try_lock() else { return };
        if q.is_empty() {
            return;
        }
        q.remove(0)
    };
    if !is_ped_live(req.ped) {
        return;
    }
    let Ok(mut h) = ONE_SHOT_HANDLE.try_lock() else { return };
    for &ctx in &req.contexts[..req.count] {
        let rc = unsafe { play_ped_vocalization(b, req.ped, ctx, 0, INVALID_SLOT_HANDLE, &mut h) };
        if is_play_speech_ok(rc) {
            tracing::info!(
                "intimacy[audio]: one-shot ambient PlayPedSpeech ok (ped={:#x}, ctx={ctx:#010x}, rc={rc:#x})",
                req.ped
            );
            return;
        }
    }
    tracing::debug!(
        "intimacy[audio]: one-shot ambient PlayPedSpeech had no bank hit for ped={:#x} (tried {} contexts)",
        req.ped,
        req.count
    );
}

pub fn tick_on_main_thread(now_ms: u64) {
    let b = base();
    if b == 0 || !speech_api_verified() {
        return;
    }
    drain_one_shot_speech_on_main_thread(b);
    let Ok(mut s) = STATE.try_lock() else {
        return;
    };

    if s.pending_stop || (!s.active && (s.banks_pinned || s.handle0.0[0] != 0 || s.handle1.0[0] != 0)) {
        unsafe {
            let st = &mut *s;
            for female in [false, true] {
                if let Some(pending) = st.verify[usize::from(female)] {
                    let status = playback_status(b, actor_handle(st, female), pending);
                    settle_playback(st, female, status, now_ms);
                }
            }
            stop_and_release_handle(b, &mut st.handle0);
            stop_and_release_handle(b, &mut st.handle1);
            if st.banks_pinned {
                release_vofx_banks_on_main_thread(b, &mut st.pinned_ok, &mut st.bank_status);
                st.banks_pinned = false;
            }
        }
        s.pending_stop = false;
        s.banks_ready_logged = false;
        s.verify = [None; 2];
        for ms in &LAST_VOCAL_MS {
            ms.store(0, Ordering::Relaxed);
        }
        SCENE_VOCALS_LIVE.store(false, Ordering::Relaxed);
        s.forced_ctx0 = 0;
        s.forced_ctx1 = 0;
        s.force_cut_speech = false;
        tracing::info!(
            "intimacy[audio]: stopped native vocalizations & released VOFX banks cleanly (played_ok={}, played_fail={}, intense_ok={}, intense_fail={}, routes: {})",
            s.played_ok,
            s.played_fail,
            s.intense_ok,
            s.intense_fail,
            intense_route_summary(&s)
        );
        return;
    }

    if !s.active || !AUDIO_ENABLED.load(Ordering::Relaxed) {
        return;
    }

    if !s.banks_pinned {
        let mut pinned_ok = s.pinned_ok;
        let mut bank_status = s.bank_status;
        unsafe { pin_vofx_banks_on_main_thread(b, &mut pinned_ok, &mut bank_status) };
        s.pinned_ok = pinned_ok;
        s.bank_status = bank_status;
        s.banks_pinned = true;
        s.banks_pin_ms = now_ms;
    }

    let (mut lucia_ready, mut jason_ready) = (voice_bank_ready(&s.bank_status, true), voice_bank_ready(&s.bank_status, false));
    if !s.banks_ready_logged {
        let pinned_ok = s.pinned_ok;
        let mut bank_status = s.bank_status;
        let (lr, jr, all_ready) = unsafe { poll_vofx_bank_status(b, &pinned_ok, &mut bank_status) };
        s.bank_status = bank_status;
        lucia_ready = lr;
        jason_ready = jr;
        let elapsed = now_ms.saturating_sub(s.banks_pin_ms);
        if all_ready || elapsed >= 2500 {
            s.banks_ready_logged = true;
            let summary = (0..NUM_PINNED_BANKS)
                .map(|i| format!("{}=st{}", PINNED_BANK_NAMES[i], s.bank_status[i]))
                .collect::<Vec<_>>()
                .join(", ");
            tracing::info!("intimacy[audio]: VOFX banks ready (+{elapsed}ms) -> {summary}");
        }
    }
    let pin_timeout_ok = now_ms.saturating_sub(s.banks_pin_ms) >= 2500;

    if s.probe1_at_ms != 0 && now_ms >= s.probe1_at_ms {
        s.probe1_at_ms = 0;
        unsafe { log_live_handle_probe(b, "actor1", &s.handle1) };
    }
    if s.probe0_at_ms != 0 && now_ms >= s.probe0_at_ms {
        s.probe0_at_ms = 0;
        unsafe { log_live_handle_probe(b, "actor0", &s.handle0) };
    }

    if s.force_cut_speech {
        s.force_cut_speech = false;
        s.verify = [None; 2];
        unsafe {
            let st = &mut *s;
            stop_and_release_handle(b, &mut st.handle0);
            stop_and_release_handle(b, &mut st.handle1);
        }
    }

    s.update_heat(now_ms);

    if s.actor1 != 0 && (s.verify[1].is_some() || ((lucia_ready || pin_timeout_ok) && now_ms >= s.next_actor1_ms)) {
        unsafe { tick_actor(b, &mut s, true, now_ms) };
    }

    if s.actor0 != 0 && (s.verify[0].is_some() || ((jason_ready || pin_timeout_ok) && now_ms >= s.next_actor0_ms)) {
        unsafe { tick_actor(b, &mut s, false, now_ms) };
    }
}

#[inline]
fn actor_handle(st: &mut AudioState, is_female: bool) -> &mut SpeechHandle {
    if is_female { &mut st.handle1 } else { &mut st.handle0 }
}

#[inline]
fn set_next_beat(st: &mut AudioState, is_female: bool, at_ms: u64) {
    if is_female {
        st.next_actor1_ms = at_ms;
    } else {
        st.next_actor0_ms = at_ms;
    }
}

fn record_failure(st: &mut AudioState, slot: usize, intense: Option<(usize, IntenseRoute)>) {
    st.played_fail += 1;
    if let Some((cue, route)) = intense {
        st.routes[slot].mark_fail(cue, route);
        st.intense_fail += 1;
    }
}

fn settle_playback(st: &mut AudioState, is_female: bool, status: Playback, now_ms: u64) -> bool {
    let slot = usize::from(is_female);
    if status == Playback::Preparing {
        return false;
    }
    let Some(v) = st.verify[slot].take() else { return false };
    if v.intense.is_some() && matches!(status, Playback::Cancelled | Playback::Failed) {
        tracing::info!(
            "intimacy[audio]: actor{slot} INTENSE '{}' {status:?} before playback (+{}ms)",
            context_name(v.ctx),
            now_ms.saturating_sub(v.at_ms)
        );
    }
    if status == Playback::Cancelled {
        return false;
    }
    if status == Playback::Failed {
        record_failure(st, slot, v.intense);
        tracing::debug!(
            "intimacy[audio]: '{}' failed before playback (+{}ms)",
            context_name(v.ctx),
            now_ms.saturating_sub(v.at_ms)
        );
        return v.intense.is_some();
    }

    let started_ms = if status == Playback::Playing { now_ms } else { v.at_ms };
    if status == Playback::Playing {
        LAST_VOCAL_CTX[slot].store(v.ctx, Ordering::Relaxed);
        LAST_VOCAL_MS[slot].store(started_ms, Ordering::Release);
    }
    if let Some(bank) = v.bank.filter(|&i| i != PANIC_BANK) {
        st.last_bank[slot] = bank;
    }
    if let Some((cue, route)) = v.intense {
        st.routes[slot].mark_ok(cue, route);
        st.last_intense_ms[slot] = started_ms;
        st.intense_ok += 1;
        if st.intense_ok <= 8 {
            tracing::info!(
                "intimacy[audio]: actor{slot} INTENSE '{}' via {route:?} ({status:?}, heat={:.2})",
                context_name(v.ctx),
                st.heat
            );
        }
    }
    st.played_ok += 1;
    let logged = if is_female { &mut st.logged_ok1 } else { &mut st.logged_ok0 };
    if *logged < 6 {
        *logged += 1;
        tracing::info!("intimacy[audio]: actor{slot} PLAYED '{}' ({status:?}, bank={:?})", context_name(v.ctx), v.bank);
    }
    false
}

fn select_intense_beat(
    st: &mut AudioState,
    is_female: bool,
    now_ms: u64,
    slots: &[u32; NUM_PINNED_BANKS],
    intensity: VocalIntensity,
) -> Option<(usize, IntenseRoute)> {
    let slot = usize::from(is_female);
    let first_beat = if is_female { st.logged_ok1 == 0 } else { st.logged_ok0 == 0 };
    let elapsed = now_ms.saturating_sub(st.last_intense_ms[slot]);
    let cooldown = st.intense_cooldown_ms(is_female, intensity);
    let chance = st.intense_chance(is_female, intensity);
    if first_beat || elapsed < cooldown || chance <= 0.0 {
        return None;
    }
    let wild = intensity == VocalIntensity::Wild;
    let opening = wild && st.routes[slot].oks == [[0; 3]; MAX_INTENSE_CUES];
    let due = opening || (wild && elapsed >= 2 * cooldown);
    if !due && (st.next_u32() % 10_000) as f32 >= chance * 10_000.0 {
        return None;
    }
    st.pick_intense_cue(is_female, slots, opening)
}

fn schedule_beat(
    st: &mut AudioState,
    is_female: bool,
    now_ms: u64,
    fallback: bool,
    slots: &[u32; NUM_PINNED_BANKS],
    mut play: impl FnMut(u32, u32, u32, &mut SpeechHandle) -> i32,
) {
    let slot = usize::from(is_female);
    let forced = if is_female { std::mem::take(&mut st.forced_ctx1) } else { std::mem::take(&mut st.forced_ctx0) };
    let mut intense =
        if fallback || forced != 0 { None } else { select_intense_beat(st, is_female, now_ms, slots, vocal_intensity()) };
    loop {
        let (ctx, delay) = if forced != 0 {
            (forced, st.pick_context_and_delay(is_female).1.min(1800))
        } else if let Some((cue, _)) = intense {
            let ctx = intense_cue(is_female, cue).ctx;
            let hold = if ctx == CTX_SCREAM_PANIC { 1800 } else { 1100 };
            (ctx, st.pick_context_and_delay(is_female).1.max(hold))
        } else {
            let (ctx, delay) = st.pick_context_and_delay(is_female);
            let first = is_female && st.logged_ok1 == 0;
            (if first { CTX_MOAN_INTIMATE } else { ctx }, delay)
        };
        let route = intense.map(|(_, route)| route);
        let (bank, voice, handle) = if route == Some(IntenseRoute::NativeVoice) {
            (None, 0, INVALID_SLOT_HANDLE)
        } else {
            let idx = if is_panic(ctx) { PANIC_BANK } else { st.pick_pinned_voice(is_female, slots) };
            let handle = if route == Some(IntenseRoute::VofxStream) { INVALID_SLOT_HANDLE } else { slots[idx] };
            (Some(idx), PINNED_BANK_VOICES[idx], handle)
        };
        let rc = play(ctx, voice, handle, actor_handle(st, is_female));
        if let Some(route) = route {
            tracing::info!(
                "intimacy[audio]: actor{slot} INTENSE request '{}' via {route:?} voice={voice:#x} slot={handle:#x} rc={rc:#x}",
                context_name(ctx)
            );
        }
        if is_play_speech_ok(rc) {
            st.verify[slot] = Some(PendingVerify { ctx, bank, intense, at_ms: now_ms });
            set_next_beat(st, is_female, now_ms.saturating_add(delay));
            return;
        }
        if rc == 0x1F {
            set_next_beat(st, is_female, now_ms.saturating_add(450));
            return;
        }

        record_failure(st, slot, intense);
        if intense.take().is_some() {
            continue;
        }
        set_next_beat(st, is_female, now_ms.saturating_add(delay));
        if now_ms.saturating_sub(st.last_fail_log_ms) >= 3000 {
            st.last_fail_log_ms = now_ms;
            tracing::warn!("intimacy[audio]: actor{slot} '{}' failed (voice={voice:#x}, rc={rc:#x})", context_name(ctx));
        }
        return;
    }
}

unsafe fn tick_actor(b: usize, st: &mut AudioState, is_female: bool, now_ms: u64) {
    let slot = usize::from(is_female);
    let due = if is_female { st.next_actor1_ms } else { st.next_actor0_ms };
    let mut fallback = false;
    if let Some(pending) = st.verify[slot] {
        let status = unsafe { playback_status(b, actor_handle(st, is_female), pending) };
        fallback = settle_playback(st, is_female, status, now_ms);
        if status == Playback::Preparing || (!fallback && now_ms < due) {
            return;
        }
    }
    if !fallback && unsafe { resolve_live_speech(b, actor_handle(st, is_female)) }.is_some() {
        set_next_beat(st, is_female, now_ms.saturating_add(if is_female { 160 } else { 180 }));
        return;
    }

    let slots = std::array::from_fn(|i| {
        if st.bank_status[i] == 3 { unsafe { PINNED_BANK_REFS[i].slot_handle } } else { INVALID_SLOT_HANDLE }
    });
    let ped = if is_female { st.actor1 } else { st.actor0 };
    schedule_beat(st, is_female, now_ms, fallback, &slots, |ctx, voice, pinned_slot, h| unsafe {
        play_ped_vocalization(b, ped, ctx, voice, pinned_slot, h)
    });

    let (probed, probe_at) =
        if is_female { (&mut st.probed1, &mut st.probe1_at_ms) } else { (&mut st.probed0, &mut st.probe0_at_ms) };
    if st.verify[slot].is_some() && *probed < 3 {
        *probed += 1;
        *probe_at = now_ms.saturating_add(220);
        let tag = if is_female { "actor1@t0" } else { "actor0@t0" };
        unsafe { log_live_handle_probe(b, tag, actor_handle(st, is_female)) };
    }
}

fn intense_route_summary(st: &AudioState) -> String {
    let mut out = String::new();
    for (slot, cues) in [(1usize, &FEMALE_INTENSE[..]), (0usize, &MALE_INTENSE[..])] {
        for (i, c) in cues.iter().enumerate() {
            let r = &st.routes[slot];
            if ROUTES.iter().all(|&rt| r.oks[i][rt as usize] == 0 && r.fails[i][rt as usize] == 0) {
                continue;
            }
            if !out.is_empty() {
                out.push_str("; ");
            }
            out.push_str(&format!(
                "{}:{} pinned={}/{} stream={}/{} native={}/{}",
                if slot == 1 { "f" } else { "m" },
                context_name(c.ctx),
                r.oks[i][0],
                r.fails[i][0],
                r.oks[i][1],
                r.fails[i][1],
                r.oks[i][2],
                r.fails[i][2]
            ));
        }
    }
    if out.is_empty() { "none attempted".to_owned() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mood_classification_matches_all_stage_types() {
        assert_eq!(VocalMood::classify("01_kiss_foreplay", "Standing Kiss & Foreplay", 0.0), VocalMood::ForeplayKiss);
        assert_eq!(VocalMood::classify("02_kneel_oral", "Kneeling Oral", 1.0), VocalMood::Oral);
        assert_eq!(VocalMood::classify("03_missionary_slow", "Missionary (Slow)", 0.0), VocalMood::SlowSex);
        assert_eq!(VocalMood::classify("04_missionary_fast", "Missionary (Fast)", 0.0), VocalMood::FastSex);
        assert_eq!(VocalMood::classify("05_mating_press", "Mating Press", 0.0), VocalMood::FastSex);
        assert_eq!(VocalMood::classify("06_cowgirl", "Cowgirl", 0.0), VocalMood::FastSex);
        assert_eq!(VocalMood::classify("08_doggystyle_slow", "Doggystyle (Slow)", 0.0), VocalMood::SlowSex);
        assert_eq!(VocalMood::classify("09_doggystyle_fast", "Doggystyle (Fast)", 0.0), VocalMood::FastSex);
        assert_eq!(VocalMood::classify("10_spooning", "Spooning Embrace", 0.0), VocalMood::SlowSex);
    }

    #[test]
    fn timer0_allowlist_covers_only_intimacy_contexts() {
        assert!(is_intimacy_speech_context(CTX_MOAN_INTIMATE));
        assert!(is_intimacy_speech_context(CTX_KISS));
        assert!(is_intimacy_speech_context(CTX_LAUGH_INTIMATE));
        assert!(is_intimacy_speech_context(CTX_SIGH_LOW));
        assert!(is_intimacy_speech_context(CTX_SIGH_HIGH));
        assert!(!is_intimacy_speech_context(0));
        assert!(!is_intimacy_speech_context(0x1234_5678));
    }

    #[test]
    fn partial_context_hashes_match_finalized_joaat() {
        fn finalize(mut h: u32) -> u32 {
            h = h.wrapping_add(h << 3);
            h ^= h >> 11;
            h.wrapping_add(h << 15)
        }
        assert_eq!(CTX_MOAN_INTIMATE, 0x273A_9A3C);
        assert_eq!(finalize(CTX_MOAN_INTIMATE), 0x07FB_CDF1);
        assert_eq!(CTX_KISS, 0xB792_0F83);
        assert_eq!(finalize(CTX_KISS), 0x7C11_0FCA);
        assert_eq!(CTX_LAUGH_INTIMATE, 0xBFAF_2EE6);
        assert_eq!(finalize(CTX_LAUGH_INTIMATE), 0x3EC0_0302);
        assert_eq!(CTX_SIGH_LOW, 0xA253_938A);
        assert_eq!(finalize(CTX_SIGH_LOW), 0x0DD6_31DF);
        assert_eq!(CTX_SIGH_HIGH, 0xCFAB_0C82);
        assert_eq!(finalize(CTX_SIGH_HIGH), 0xB588_D0FC);

        let lucia_names = ["lucia_01", "lucia_02", "lucia_03", "lucia_04"];
        let jason_names = ["jason_01", "jason_02", "jason_03", "jason_04"];
        for (i, nm) in lucia_names.iter().enumerate() {
            assert_eq!(VOICE_LUCIA_VOFX[i], finalize(partial_joaat(nm)));
        }
        for (i, nm) in jason_names.iter().enumerate() {
            assert_eq!(VOICE_JASON_VOFX[i], finalize(partial_joaat(nm)));
        }
        assert_eq!(PINNED_BANK_VOICES[PANIC_BANK], finalize(partial_joaat("vofx_set_female_neutral_01")));
    }

    #[test]
    fn intense_context_hashes_match_engine_switch_constants() {
        assert_eq!(CTX_SCREAM_PANIC_SHORT, 0x95AA_02B5);
        assert_eq!(CTX_SCREAM_PANIC, 0x2AA9_9E7A);
        assert_eq!(CTX_PAIN_MEDIUM, 0xAA3D_1DD9);
        assert_eq!(CTX_PAIN_LOW, 0x1C69_7DB4);
    }

    #[test]
    fn intense_contexts_only_on_timer0_while_scene_live() {
        SCENE_VOCALS_LIVE.store(false, Ordering::Relaxed);
        assert!(!is_intimacy_speech_context(CTX_SCREAM_PANIC));
        SCENE_VOCALS_LIVE.store(true, Ordering::Relaxed);
        assert!(is_intimacy_speech_context(CTX_SCREAM_PANIC));
        assert!(is_intimacy_speech_context(CTX_PAIN_MEDIUM));
        SCENE_VOCALS_LIVE.store(false, Ordering::Relaxed);
    }

    #[test]
    fn heat_builds_in_sex_and_cools_in_foreplay() {
        let mut s = AudioState::new();
        s.mood = VocalMood::FastSex;
        s.speed = 1.0;
        s.update_heat(1);
        for t in 1..=400u64 {
            s.update_heat(1 + t * 250);
        }
        assert!(s.heat > 0.9, "heat={}", s.heat);
        s.mood = VocalMood::ForeplayKiss;
        for t in 401..=800u64 {
            s.update_heat(1 + t * 250);
        }
        assert!(s.heat < 0.1, "heat={}", s.heat);
    }

    #[test]
    fn no_screams_while_mouth_busy_or_soft() {
        let mut s = AudioState::new();
        s.heat = 1.0;
        s.mood = VocalMood::Oral;
        s.oral_role = OralRole::FemaleToMale;
        assert_eq!(s.intense_chance(true, VocalIntensity::Normal), 0.0);
        s.oral_role = OralRole::Mutual69;
        assert_eq!(s.intense_chance(true, VocalIntensity::Wild), 0.0);
        assert_eq!(s.intense_chance(false, VocalIntensity::Wild), 0.0);
        s.mood = VocalMood::ForeplayKiss;
        assert_eq!(s.intense_chance(true, VocalIntensity::Normal), 0.0);
        s.mood = VocalMood::FastSex;
        assert_eq!(s.intense_chance(true, VocalIntensity::Soft), 0.0);
        assert!(s.intense_chance(true, VocalIntensity::Normal) > s.intense_chance(false, VocalIntensity::Normal));
    }

    #[test]
    fn dead_routes_fall_through_and_cues_exhaust() {
        let mut r = IntenseRoutes::new();
        assert_eq!(r.first_live_route(0, true), Some(IntenseRoute::VofxPinned));
        r.mark_fail(0, IntenseRoute::VofxPinned);
        r.mark_fail(0, IntenseRoute::VofxPinned);
        assert_eq!(r.first_live_route(0, true), Some(IntenseRoute::VofxStream));
        r.mark_fail(0, IntenseRoute::VofxStream);
        r.mark_ok(0, IntenseRoute::VofxStream);
        r.mark_fail(0, IntenseRoute::VofxStream);
        assert_eq!(r.first_live_route(0, true), Some(IntenseRoute::VofxStream));
        r.mark_fail(0, IntenseRoute::VofxStream);
        assert_eq!(r.first_live_route(0, true), Some(IntenseRoute::NativeVoice));
        assert_eq!(r.fails[0][IntenseRoute::VofxStream as usize], 3);
        assert_eq!(r.first_live_route(1, true), Some(IntenseRoute::VofxPinned));
        let mut r2 = IntenseRoutes::new();
        for rt in ROUTES {
            r2.mark_fail(1, rt);
            r2.mark_fail(1, rt);
        }
        assert_eq!(r2.first_live_route(1, true), None);
    }

    #[test]
    fn pinned_voice_rotation_avoids_repeats() {
        let mut s = AudioState::new();
        let slots = std::array::from_fn(|i| i as u32);
        for i in 0..64 {
            let female = i % 2 == 0;
            let slot = usize::from(female);
            let last = s.last_bank[slot];
            schedule_beat(&mut s, female, i, true, &slots, |_, v, h, _| {
                let idx = h as usize;
                assert_eq!(idx < BANKS_PER_VOICE, female);
                assert_eq!(v, PINNED_BANK_VOICES[idx]);
                assert_ne!(idx, last);
                0x4B
            });
            assert_eq!(s.last_bank[slot], last);
            settle_playback(&mut s, female, Playback::Finished, i + 1);
            assert_ne!(s.last_bank[slot], last);
        }
    }

    fn ready_actor() -> AudioState {
        let mut s = AudioState::new();
        s.mood = VocalMood::FastSex;
        s.heat = 1.0;
        s.logged_ok1 = 1;
        s.rng = 77;
        s
    }

    const TWO_BANKS: [u32; NUM_PINNED_BANKS] = [
        11,
        12,
        INVALID_SLOT_HANDLE,
        INVALID_SLOT_HANDLE,
        INVALID_SLOT_HANDLE,
        INVALID_SLOT_HANDLE,
        INVALID_SLOT_HANDLE,
        INVALID_SLOT_HANDLE,
        19,
    ];

    #[test]
    fn wild_opens_on_the_first_eligible_beat_and_respects_cooldowns_and_exclusions() {
        let mut s = AudioState::new();
        s.mood = VocalMood::SlowSex;
        s.last_intense_ms[1] = 40_000;
        let intensity = VocalIntensity::Wild;
        let gap = s.intense_cooldown_ms(true, intensity);
        let now = 40_000 + gap;
        let pick = |s: &mut AudioState, ms| select_intense_beat(s, true, ms, &TWO_BANKS, intensity);
        assert_eq!(pick(&mut s, now), None);
        s.logged_ok1 = 1;
        assert_eq!(pick(&mut s, now - 1), None);
        s.mood = VocalMood::ForeplayKiss;
        assert_eq!(pick(&mut s, now), None);
        s.mood = VocalMood::Oral;
        s.oral_role = OralRole::Mutual69;
        assert_eq!(pick(&mut s, now), None);
        s.mood = VocalMood::SlowSex;
        assert_eq!(select_intense_beat(&mut s, true, now, &TWO_BANKS, VocalIntensity::Soft), None);
        for seed in 0..128 {
            s.rng = seed;
            let (cue, route) = pick(&mut s, now).unwrap();
            assert_eq!((FEMALE_INTENSE[cue].ctx, route), (CTX_SCREAM_PANIC_SHORT, IntenseRoute::VofxPinned));
        }
        s.routes[1].mark_fail(0, IntenseRoute::VofxPinned);
        let (cue, route) = pick(&mut s, now + 1200).unwrap();
        assert_eq!((FEMALE_INTENSE[cue].ctx, route), (CTX_PAIN_MEDIUM, IntenseRoute::VofxPinned));
        s.routes[1].mark_ok(cue, route);
        s.last_intense_ms[1] = now + 1250;
        assert_eq!(pick(&mut s, now + 1250 + gap - 1), None);
        assert!(pick(&mut s, now + 1250 + 2 * gap).is_some());
    }

    #[test]
    fn a_ready_character_slot_cannot_play_a_panic_cue() {
        let mut s = ready_actor();
        let mut slots = TWO_BANKS;
        slots[PANIC_BANK] = INVALID_SLOT_HANDLE;
        schedule_beat(&mut s, true, 100_000, false, &slots, |ctx, voice, h, _| {
            assert_eq!(ctx, CTX_SCREAM_PANIC_SHORT);
            assert_eq!((voice, h), (PINNED_BANK_VOICES[PANIC_BANK], INVALID_SLOT_HANDLE));
            0x4B
        });
        assert_eq!(s.verify[1].unwrap().intense, Some((0, IntenseRoute::VofxStream)));
        settle_playback(&mut s, true, Playback::Finished, 100_100);
        assert_eq!(s.last_bank[1], usize::MAX);
    }

    #[test]
    fn state_five_requires_a_started_wave_with_the_requested_context() {
        let pending = PendingVerify {
            ctx: CTX_SCREAM_PANIC_SHORT,
            bank: Some(PANIC_BANK),
            intense: Some((0, IntenseRoute::VofxPinned)),
            at_ms: 100_000,
        };
        let mut live = [0u8; 0x220];
        let mut sound = [0u8; 0xA90];
        live[0x1C8..0x1D0].copy_from_slice(&(sound.as_ptr() as usize).to_ne_bytes());
        sound[..8].copy_from_slice(&RVA_SPEECH_SOUND_VTABLE_WAVE.to_ne_bytes());
        sound[0xA3C..0xA40].copy_from_slice(&pending.ctx.to_ne_bytes());
        let status = |live: &[u8]| unsafe { live_playback_status(0, live.as_ptr() as usize, pending) };
        live[0x214..0x218].copy_from_slice(&2u32.to_ne_bytes());
        assert_eq!(status(&live), Playback::Preparing);
        for state in [5u32, 4] {
            live[0x214..0x218].copy_from_slice(&state.to_ne_bytes());
            sound[0xA8D] = 0;
            assert_eq!(status(&live), Playback::Preparing);
            sound[0xA8D] = 0xD9;
            assert_eq!(status(&live), Playback::Playing);
        }
        live[0x214..0x218].copy_from_slice(&5u32.to_ne_bytes());
        sound[0xA3C..0xA40].copy_from_slice(&CTX_MOAN_INTIMATE.to_ne_bytes());
        assert_eq!(status(&live), Playback::Failed);
        sound[..8].copy_from_slice(&RVA_SPEECH_SOUND_VTABLE_DUMMY.to_ne_bytes());
        assert_eq!(status(&live), Playback::Failed);
        std::hint::black_box(sound);
    }

    #[test]
    fn preparation_failure_replaces_the_cue_without_a_false_pulse_or_cooldown() {
        let mut s = ready_actor();
        let now = 100_000;
        s.last_bank[1] = 0;
        schedule_beat(&mut s, true, now, false, &TWO_BANKS, |ctx, voice, h, _| {
            assert_eq!((ctx, voice, h), (CTX_SCREAM_PANIC_SHORT, PINNED_BANK_VOICES[PANIC_BANK], 19));
            0x4B
        });
        assert!(!settle_playback(&mut s, true, Playback::Preparing, now + 10));
        assert!(s.verify[1].is_some());
        assert!(s.next_actor1_ms > now + 45);
        let fallback = settle_playback(&mut s, true, stopped_playback(4), now + 45);
        assert!(fallback);
        assert_eq!(vocal_pulse(1, now + 110), (0.0, 0));
        assert_eq!((s.played_ok, s.played_fail, s.intense_ok, s.intense_fail), (0, 1, 0, 1));
        assert_eq!((s.last_intense_ms[1], s.last_bank[1]), (0, 0));
        assert_eq!(s.routes[1].fails[0][0], 1);

        s.rng = 77;
        schedule_beat(&mut s, true, now + 45, fallback, &TWO_BANKS, |ctx, _, h, _| {
            assert_eq!((ctx, h), (CTX_MOAN_INTIMATE, 12));
            0x4B
        });
        assert!(!settle_playback(&mut s, true, Playback::Playing, now + 60));
        assert_eq!(vocal_pulse(1, now + 220), (1.0, CTX_MOAN_INTIMATE));
        assert_eq!((s.played_ok, s.intense_ok, s.last_bank[1]), (1, 0, 1));
        LAST_VOCAL_MS[1].store(0, Ordering::Relaxed);
        LAST_VOCAL_CTX[1].store(0, Ordering::Relaxed);
    }

    #[test]
    fn rejected_attempt_does_not_advance_rotation_or_repeat_the_previous_bank() {
        let mut s = ready_actor();
        s.last_bank[1] = 0;
        let mut calls = Vec::new();
        schedule_beat(&mut s, true, 100_000, false, &TWO_BANKS, |ctx, _, h, _| {
            calls.push((ctx, h));
            if calls.len() == 1 { 3 } else { 0x4B }
        });
        assert_eq!(calls, [(CTX_SCREAM_PANIC_SHORT, 19), (CTX_MOAN_INTIMATE, 12)]);
        assert_eq!(s.last_bank[1], 0);
        settle_playback(&mut s, true, stopped_playback(1), 100_200);
        assert_eq!((s.last_bank[1], s.intense_fail, s.played_ok), (1, 1, 1));
    }

    #[test]
    fn missing_slots_skip_pinned_and_reach_native_on_third_attempt() {
        let mut s = ready_actor();
        let mut slots = [INVALID_SLOT_HANDLE; NUM_PINNED_BANKS];
        slots[BANKS_PER_VOICE] = 13;
        let mut requests = Vec::new();
        for i in 0..3 {
            s.rng = 77;
            let now = 100_000 + i * 5000;
            schedule_beat(&mut s, true, now, false, &slots, |ctx, voice, h, _| {
                if ctx == CTX_SCREAM_PANIC_SHORT {
                    requests.push((voice == 0, h));
                    if voice != 0 {
                        return 3;
                    }
                }
                0x4B
            });
            settle_playback(&mut s, true, Playback::Finished, now + 200);
        }
        assert_eq!(requests, [(false, INVALID_SLOT_HANDLE), (false, INVALID_SLOT_HANDLE), (true, INVALID_SLOT_HANDLE)]);
        assert_eq!(s.routes[1].fails[0], [0, 2, 0]);
        assert_eq!(s.routes[1].oks[0], [0, 0, 1]);
        assert_eq!(s.routes[1].first_live_route(0, true), Some(IntenseRoute::VofxPinned));
    }

    #[test]
    fn confirmed_cue_can_later_fail_over_and_counts_once() {
        let mut s = ready_actor();
        let mut requests = Vec::new();
        for i in 0..4 {
            s.rng = 77;
            let now = 100_000 + i * 5000;
            schedule_beat(&mut s, true, now, false, &TWO_BANKS, |ctx, _, h, _| {
                assert_eq!(ctx, CTX_SCREAM_PANIC_SHORT);
                requests.push(h);
                0x4B
            });
            let failed = i == 1 || i == 2;
            let status = if failed { Playback::Failed } else { Playback::Finished };
            assert_eq!(settle_playback(&mut s, true, status, now + 100), failed);
            assert!(!settle_playback(&mut s, true, status, now + 101));
        }
        assert!(requests[..3].iter().all(|&h| h != INVALID_SLOT_HANDLE));
        assert_eq!(requests[3], INVALID_SLOT_HANDLE);
        assert_eq!((s.intense_ok, s.intense_fail, s.last_intense_ms[1]), (2, 2, 115_000));
        assert_eq!(s.routes[1].fails[0], [2, 0, 0]);
        assert_eq!(s.routes[1].oks[0], [1, 1, 0]);
    }

    #[test]
    fn collisions_and_cancellations_do_not_consume_a_route_or_bank() {
        let mut s = ready_actor();
        schedule_beat(&mut s, true, 100_000, false, &TWO_BANKS, |_, _, _, _| 0x1F);
        assert_eq!(s.next_actor1_ms, 100_450);
        assert!(s.verify[1].is_none());
        s.rng = 77;
        schedule_beat(&mut s, true, 100_450, false, &TWO_BANKS, |_, _, _, _| 0x4B);
        assert!(!settle_playback(&mut s, true, stopped_playback(0), 100_500));
        assert_eq!((s.last_bank[1], s.last_intense_ms[1]), (usize::MAX, 0));
        assert_eq!((s.played_ok, s.played_fail, s.intense_ok, s.intense_fail), (0, 0, 0, 0));
        assert_eq!(intense_route_summary(&s), "none attempted");
    }

    #[test]
    fn play_speech_ok_range_matches_binary() {
        assert!(!is_play_speech_ok(0x4A));
        assert!(is_play_speech_ok(0x4B));
        assert!(is_play_speech_ok(0x4F));
        assert!(!is_play_speech_ok(0x50));
        assert!(!is_play_speech_ok(-1));
    }
}
