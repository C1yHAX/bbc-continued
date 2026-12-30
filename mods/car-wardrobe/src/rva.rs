use std::sync::atomic::{AtomicUsize, Ordering};

pub use bbc_runtime::clock::ms;
pub use bbc_runtime::detour::is_function;
#[cfg(test)]
pub use bbc_runtime::hash::joaat;
pub use bbc_runtime::memory::{is_pointer, read};

pub static BASE: AtomicUsize = AtomicUsize::new(0);

pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn len_sq(self) -> f32 {
        self.dot(self)
    }

    #[inline]
    pub fn dist(self, o: Self) -> f32 {
        self.sub(o).len_sq().sqrt()
    }

    #[inline]
    pub fn dist_2d(self, o: Self) -> f32 {
        let dx = self.x - o.x;
        let dy = self.y - o.y;
        (dx * dx + dy * dy).sqrt()
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let l = self.len_sq().sqrt();
        if l > 1e-6 && l.is_finite() { self.scale(1.0 / l) } else { Self::new(0.0, 1.0, 0.0) }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

const SECTOR: f32 = 32.0;

#[inline]
pub fn unpack_world_pos(raw: [u32; 4]) -> Vec3 {
    let lx = f32::from_bits(raw[0]);
    let ly = f32::from_bits(raw[1]);
    let z = f32::from_bits(raw[2]);
    let sx = (raw[3] & 0xFFFF) as i16 as f32;
    let sy = (raw[3] >> 16) as i16 as f32;
    Vec3::new(lx + sx * SECTOR, ly + sy * SECTOR, z)
}

pub const RVA_UNLOCK: usize = 0x04D9_DAB0;
pub const ENTRY_UNLOCK: &[u8] = &[0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10];
pub const RVA_NATIVES_LOCK: usize = 0x0AAD_44E0;

pub const RVA_VM_INVOKE_FN: usize = 0x03DE_1F10;
pub const ENTRY_VM_INVOKE_FN: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83];
pub const RVA_ALLOC_SCRIPT_OBJECT: usize = 0x007C_D470;
pub const ENTRY_ALLOC_SCRIPT_OBJECT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8D, 0x5C, 0x24, 0x28];
pub const RVA_IS_PED_JASON: usize = 0x0214_4BF0;
pub const ENTRY_IS_PED_JASON: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x18, 0x8B, 0x89, 0x9C];
pub const RVA_GET_ROOM_OR_CHAR_HASH: usize = 0x020F_4D80;
pub const ENTRY_GET_ROOM_OR_CHAR_HASH: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xE8, 0xA6, 0xB5, 0x3B, 0xFE, 0x31, 0xF6];
pub const RVA_GET_ENTITY_HEADING: usize = 0x0208_4FA0;
pub const ENTRY_GET_ENTITY_HEADING: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x3D, 0x31, 0xD2, 0xE8];
pub const RVA_GET_PED_CAPSULE_H: usize = 0x05E8_F3A0;
pub const ENTRY_GET_PED_CAPSULE_H: &[u8] = &[0x48, 0x85, 0xC9, 0x0F, 0x85, 0x27, 0x05, 0x95, 0xFA, 0xC5, 0xF8, 0x57];

pub const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
pub const RVA_VEHICLE_POOL: usize = 0x0ABB_E8C8;
pub const RVA_BLIP_POOL: usize = 0x07BC_6828;
pub const BLIP_STYLE_PERSONAL_VEHICLE: u32 = 0xD528_7ECC;
pub const RVA_GET_PED_VEHICLE: usize = 0x04DD_7510;

pub const RVA_PROMPT_SYSTEM_PTR: usize = 0x09E2_5800;
pub const RVA_CONTROL_HASH_MAP: usize = 0x0AB7_7B90;
pub const RVA_RAGE_ALLOC: usize = 0x04F9_7130;
pub const ENTRY_RAGE_ALLOC: &[u8] = &[0xBA, 0x10, 0x00, 0x00, 0x00, 0xE9, 0x36, 0x50, 0xE0, 0xFF];
pub const RVA_UIPROMPT_PARAMS_CTOR: usize = 0x05A7_4910;
pub const ENTRY_UIPROMPT_PARAMS_CTOR: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x31, 0xFF, 0x48, 0xC7];
pub const RVA_UIPROMPT_CTOR: usize = 0x0050_ADA0;
pub const ENTRY_UIPROMPT_CTOR: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];
pub const RVA_UIPROMPT_SET_FLAG: usize = 0x0050_8870;
pub const ENTRY_UIPROMPT_SET_FLAG: &[u8] = &[0x41, 0x89, 0xD1, 0x41, 0xC1, 0xE9, 0x06, 0x4A, 0x8B, 0x84];
pub const RVA_UIPROMPT_SET_ENABLED: usize = 0x0050_88F0;
pub const ENTRY_UIPROMPT_SET_ENABLED: &[u8] = &[0xF6, 0x81, 0xC2, 0x00, 0x00, 0x00, 0x20, 0x75, 0x09, 0x48];
pub const RVA_UIPROMPT_SET_ID: usize = 0x0050_8DB0;
pub const ENTRY_UIPROMPT_SET_ID: &[u8] = &[0x48, 0x39, 0x91, 0xD0, 0x0B, 0x00, 0x00, 0x75, 0x01, 0xC3];
pub const RVA_UIPROMPT_ADD_CONTROL: usize = 0x0050_8D50;
pub const ENTRY_UIPROMPT_ADD_CONTROL: &[u8] = &[0xF6, 0x81, 0x7C, 0x0C, 0x00, 0x00, 0x08, 0x75, 0x09, 0x48];
pub const RVA_UIPROMPT_SET_STD_MODE: usize = 0x056C_6780;
pub const ENTRY_UIPROMPT_SET_STD_MODE: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0xB9];
pub const RVA_UIPROMPT_SET_TEXT_CSTR: usize = 0x056C_6710;
pub const ENTRY_UIPROMPT_SET_TEXT_CSTR: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];
pub const RVA_UIPROMPT_AFTER_SET_TEXT: usize = 0x0050_AC40;
pub const ENTRY_UIPROMPT_AFTER_SET_TEXT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8D, 0x99];
pub const RVA_GET_WORLD_PROMPT_MGR: usize = 0x0050_8C80;
pub const ENTRY_GET_WORLD_PROMPT_MGR: &[u8] = &[0x48, 0x8B, 0x05, 0x89, 0xFE, 0xFE, 0x06, 0xC3];
pub const RVA_WORLD_PROMPT_REGISTER: usize = 0x0050_A010;
pub const ENTRY_WORLD_PROMPT_REGISTER: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
pub const RVA_WORLD_PROMPT_UPDATE_POS: usize = 0x0050_B590;
pub const ENTRY_WORLD_PROMPT_UPDATE_POS: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
pub const RVA_WORLD_PROMPT_ON_CHANGE: usize = 0x027F_5E40;
pub const ENTRY_WORLD_PROMPT_ON_CHANGE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC];
pub const RVA_UIPROMPT_SET_WORLD_POINT: usize = 0x0050_ACD0;
pub const ENTRY_UIPROMPT_SET_WORLD_POINT: &[u8] = &[0x41, 0x80, 0xC9, 0x02, 0x44, 0x88, 0x49, 0x20, 0x89, 0x51, 0x24];
pub const RVA_CONTROL_HASH_TO_INPUT: usize = 0x00B1_B050;
pub const ENTRY_CONTROL_HASH_TO_INPUT: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

#[inline]
pub fn player_ped() -> Option<usize> {
    let b = base();
    if b == 0 {
        return None;
    }
    read::<usize>(b + RVA_PLAYER_PED).filter(|&p| is_pointer(p))
}

#[inline]
pub fn entity_world_pos(ent: usize) -> Option<Vec3> {
    if !is_pointer(ent) {
        return None;
    }
    let raw = read::<[u32; 4]>(ent + 0x70)?;
    let p = unpack_world_pos(raw);
    p.is_finite().then_some(p)
}

#[inline]
pub fn entity_axes(ent: usize) -> Option<(Vec3, Vec3, Vec3)> {
    if !is_pointer(ent) {
        return None;
    }
    let r = read::<[f32; 3]>(ent + 0x40)?;
    let f = read::<[f32; 3]>(ent + 0x50)?;
    let u = read::<[f32; 3]>(ent + 0x60)?;
    let right = Vec3::new(r[0], r[1], r[2]);
    let fwd = Vec3::new(f[0], f[1], f[2]);
    let up = Vec3::new(u[0], u[1], u[2]);
    if right.is_finite() && fwd.is_finite() && up.is_finite() && fwd.len_sq() > 0.25 {
        Some((right.normalize(), fwd.normalize(), up.normalize()))
    } else {
        None
    }
}

pub fn ped_current_vehicle(ped: usize) -> usize {
    let b = base();
    if b == 0 || !is_pointer(ped) {
        return 0;
    }
    let Some(handle) = read::<u32>(ped + 0x9C) else {
        return 0;
    };
    if (handle & 0x3E_0000) != 0x6_0000 {
        return 0;
    }
    let f: unsafe extern "win64" fn(u32) -> usize = unsafe { core::mem::transmute(b + RVA_GET_PED_VEHICLE) };
    let veh = unsafe { f(handle) };
    if is_pointer(veh) { veh } else { 0 }
}
