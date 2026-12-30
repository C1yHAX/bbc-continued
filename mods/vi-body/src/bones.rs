use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::detour;
use bbc_runtime::hash::joaat;
use body_core::{BodyPreset, BoneSculpt, GarmentRefitConfig};

use crate::rva::{
    ENTRY_CR_SKELETON_POSE_UPDATE, ENTRY_CR_SKELETON_UPDATE, RVA_CR_SKELETON_POSE_UPDATE, RVA_CR_SKELETON_UPDATE, Vec3,
    bone_index_from_tag, is_pointer, rd,
};
use crate::state;

const PENIS_CHAIN_TAGS: [u32; 6] = [0x0D37_6C19, 0xF543_6868, 0x0A25_922C, 0x18D0_AF82, 0x1465_A28F, 0x54EE_A5B9];
const SCROTUM_TAGS: [u32; 3] = [0x1C71_2675, 0x0742_3B04, 0x7258_9B5E];
const BREAST_TAGS: [u32; 2] = [0xDD55_D570, 0xEBAC_0423];
const BREAST_CHILD_L1_TAGS: [u32; 4] = [0xB9F6_05FE, 0x9588_B38E, 0xD162_4A07, 0xEC1E_6328];
const BREAST_CHILD_L2_TAGS: [u32; 4] = [0x357C_CAC0, 0xC20A_F69B, 0x15B4_A0CF, 0x5E8B_E823];
const BUTT_TAGS: [u32; 4] = [0xB2A7_CDA2, 0x3BCC_5A51, 0x3082_960E, 0xA6CB_B422];
const WAIST_TAGS: [u32; 3] = [0xE855_6444, 0x142C_5DE5, 0x798B_726C];
const WAIST_CHILD_TAGS: [u32; 2] = [0x793B_3153, 0x2E24_BC32];
const THIGH_TAGS: [u32; 2] = [0xC8C4_8A54, 0x8C7B_2AD1];
const THIGH_CHILD_L_TAGS: [u32; 2] = [0x5705_BDD7, 0x2419_545A];
const THIGH_CHILD_R_TAGS: [u32; 2] = [0x948E_8A84, 0xA686_292D];
const CALF_TAGS: [u32; 2] = [0x4DA2_EA0D, 0x3F7B_E8FD];
const CALF_CHILD_L_TAGS: [u32; 4] = [0xDD2D_EB3C, 0xE0F5_36E8, 0x0FDC_B412, 0x272A_3B40];
const CALF_CHILD_R_TAGS: [u32; 4] = [0x3713_8050, 0x6138_68BD, 0xD42F_2067, 0x34BE_9009];

const GM_CHEST_TAGS: [u32; 14] = [
    0x08DB_422A,
    0xC600_3C71,
    0x2941_258A,
    0xE111_0DA7,
    0xA99D_9ED1,
    0xBA95_C82D,
    0xE496_F77B,
    0x89AF_41A1,
    0x059A_7019,
    0x2EB1_C24B,
    0xA14F_0DE8,
    0x7833_BBB2,
    0x83D9_CBCA,
    0xFA1B_B840,
];
const GM_BUTT_TAGS: [u32; 19] = [
    0xBDED_D60A,
    0x8376_6110,
    0x8BAD_F193,
    0x0A7C_E8FC,
    0x29C4_ED06,
    0xD66A_C637,
    0x0418_DC40,
    0x8149_E39F,
    0x67FC_B109,
    0x5356_65EF,
    0xDA7B_373C,
    0xEEB0_086D,
    0x3555_15BA,
    0x648C_66BD,
    0xDADE_5CFD,
    0x11B1_4AAA,
    0x196D_D081,
    0x9096_4682,
    0x6694_F290,
];
const GM_WAIST_TAGS: [u32; 16] = [
    0x7047_A415,
    0x3348_AA18,
    0x0DF7_3A31,
    0x78BA_3D1E,
    0xFC28_C3FD,
    0x47A5_ADA9,
    0xD4A0_2434,
    0x9DB6_B662,
    0x9A81_4FB8,
    0xEADF_7073,
    0x35D2_3A11,
    0x089D_5760,
    0x3043_26AB,
    0xC4BF_D7EA,
    0x4727_C048,
    0x0FA6_5146,
];
const GM_THIGH_TAGS: [u32; 14] = [
    0x3D81_3B04,
    0x2676_0D26,
    0x8412_0770,
    0x3CF5_F935,
    0xC81E_7A66,
    0xFFDF_E9E8,
    0xEAEF_D679,
    0x392D_72F7,
    0xE6F7_F08E,
    0xA00C_62B8,
    0xC1C7_4946,
    0xD30C_BB8B,
    0x76AF_02E1,
    0x5D3F_9F0D,
];
const GM_CALF_TAGS: [u32; 16] = [
    0x8183_951C,
    0x3736_0082,
    0x070F_36EB,
    0x957F_53CD,
    0xB0A1_E01E,
    0x09BD_9254,
    0x5A98_092A,
    0x3E04_5007,
    0x3A31_03EF,
    0xF12D_71E5,
    0x2A7B_DFAE,
    0x4AAC_A00B,
    0xFD7C_89FF,
    0xC993_A22E,
    0x8DBA_B996,
    0xBB8A_954D,
];

const MAX_TRACKED_SKELS: usize = 64;
const MAX_ARMPIT_PREVIEW_SKELS: usize = 4;
const ARMPIT_BLEND_MS: f32 = 220.0;
const ARMPIT_LIFT_MAX_RAD: f32 = 138.0 * std::f32::consts::PI / 180.0;

pub(crate) const SKEL_HEAD_TAG: u32 = joaat("SKEL_Head");
pub(crate) const SKEL_PELVIS_TAG: u32 = joaat("SKEL_Pelvis");
pub(crate) const SKEL_L_CLAVICLE_TAG: u32 = joaat("SKEL_L_Clavicle");
pub(crate) const SKEL_R_CLAVICLE_TAG: u32 = joaat("SKEL_R_Clavicle");
pub(crate) const SKEL_L_UPPERARM_TAG: u32 = joaat("SKEL_L_UpperArm");
pub(crate) const SKEL_R_UPPERARM_TAG: u32 = joaat("SKEL_R_UpperArm");
pub(crate) const SKEL_L_FOREARM_TAG: u32 = joaat("SKEL_L_Forearm");
pub(crate) const SKEL_R_FOREARM_TAG: u32 = joaat("SKEL_R_Forearm");
pub(crate) const SKEL_L_HAND_TAG: u32 = joaat("SKEL_L_Hand");
pub(crate) const SKEL_R_HAND_TAG: u32 = joaat("SKEL_R_Hand");

const _: () = assert!(SKEL_HEAD_TAG == 0x34C5_3E77);
const _: () = assert!(SKEL_PELVIS_TAG == 0x8133_DE19);
const _: () = assert!(SKEL_L_HAND_TAG == 0xA49B_BD43);
const _: () = assert!(SKEL_R_HAND_TAG == 0xB35A_BA83);

static ARMPIT_WEIGHT_BITS: AtomicU32 = AtomicU32::new(0);
static ARMPIT_LAST_TICK_MS: AtomicU64 = AtomicU64::new(0);
static ARMPIT_SKELS: [AtomicUsize; MAX_ARMPIT_PREVIEW_SKELS] = [const { AtomicUsize::new(0) }; MAX_ARMPIT_PREVIEW_SKELS];

pub fn set_armpit_preview(active: bool, target_skels: &[usize], now_ms: u64) {
    let prev_ms = ARMPIT_LAST_TICK_MS.swap(now_ms, Ordering::Relaxed);
    let dt_ms = if prev_ms == 0 || now_ms.saturating_sub(prev_ms) > 250 { 16.0 } else { now_ms.saturating_sub(prev_ms) as f32 };
    let cur = f32::from_bits(ARMPIT_WEIGHT_BITS.load(Ordering::Relaxed));
    let step = (dt_ms / ARMPIT_BLEND_MS).clamp(0.0, 1.0);
    let next = if active { (cur + step).min(1.0) } else { (cur - step).max(0.0) };
    let next_clean = if next < 0.001 { 0.0 } else { next };

    if next_clean > 0.0 {
        let mut written = 0usize;
        for &sk in target_skels {
            if written >= MAX_ARMPIT_PREVIEW_SKELS {
                break;
            }
            if is_pointer(sk) {
                ARMPIT_SKELS[written].store(sk, Ordering::Release);
                written += 1;
            }
        }
        if !target_skels.is_empty() {
            for i in written..MAX_ARMPIT_PREVIEW_SKELS {
                ARMPIT_SKELS[i].store(0, Ordering::Release);
            }
        }
    } else {
        for slot in &ARMPIT_SKELS {
            slot.store(0, Ordering::Release);
        }
    }
    ARMPIT_WEIGHT_BITS.store(next_clean.to_bits(), Ordering::Release);
}

pub fn clear_armpit_preview_immediate() {
    ARMPIT_WEIGHT_BITS.store(0, Ordering::Release);
    ARMPIT_LAST_TICK_MS.store(0, Ordering::Relaxed);
    for slot in &ARMPIT_SKELS {
        slot.store(0, Ordering::Release);
    }
}

#[inline]
fn armpit_weight_for_skel(skel: usize) -> f32 {
    let bits = ARMPIT_WEIGHT_BITS.load(Ordering::Acquire);
    if bits == 0 {
        return 0.0;
    }
    let w = f32::from_bits(bits);
    if w <= 0.001 {
        return 0.0;
    }
    for slot in &ARMPIT_SKELS {
        if slot.load(Ordering::Acquire) == skel {
            return w;
        }
    }
    0.0
}

#[derive(Clone, Copy)]
struct TrackedSkel {
    skel: usize,
    is_male: bool,
    bones: BoneSculpt,
    gm_chest_scale: f32,
    gm_butt_scale: f32,
    gm_waist_scale: f32,
    gm_thigh_scale: f32,
    gm_calf_scale: f32,
    penis_idx: [i32; 6],
    scrotum_idx: [i32; 3],
    breast_idx: [i32; 2],
    breast_child_l1_idx: [i32; 4],
    breast_child_l2_idx: [i32; 4],
    butt_idx: [i32; 4],
    waist_idx: [i32; 3],
    waist_child_idx: [i32; 2],
    thigh_idx: [i32; 2],
    thigh_child_l_idx: [i32; 2],
    thigh_child_r_idx: [i32; 2],
    calf_idx: [i32; 2],
    calf_child_l_idx: [i32; 4],
    calf_child_r_idx: [i32; 4],
    gm_chest_idx: [i32; 14],
    gm_butt_idx: [i32; 19],
    gm_waist_idx: [i32; 16],
    gm_thigh_idx: [i32; 14],
    gm_calf_idx: [i32; 16],
}

static ORIG_POSE_UPDATE: AtomicUsize = AtomicUsize::new(0);
static ORIG_SKEL_UPDATE: AtomicUsize = AtomicUsize::new(0);
static HAS_ACTIVE_BONES: AtomicBool = AtomicBool::new(false);
static TRACKED: Mutex<Vec<TrackedSkel>> = Mutex::new(Vec::new());

pub fn garment_zone_offsets_m(preset: &BodyPreset, refit: &GarmentRefitConfig) -> [f32; 5] {
    if !refit.enabled {
        return [0.0; 5];
    }
    let uncapped_excess = |id: &str| -> f32 {
        if !preset.uncapped {
            return 0.0;
        }
        (preset.get_morph(id) - 1.0).max(0.0)
    };
    let chest = (uncapped_excess("gcbreasts") * 0.012
        + uncapped_excess("gcplasticbreasts") * 0.012
        + uncapped_excess("gcweightchest") * 0.006
        + (preset.bones.breast_bone_scale - 1.0).max(0.0) * 0.024
        + refit.chest_push.clamp(0.0, 1.0) * 0.012)
        .clamp(0.0, 0.025);
    let butt = (uncapped_excess("gcbutt") * 0.010
        + uncapped_excess("gcweightbutt") * 0.008
        + uncapped_excess("gchipwidth") * 0.008
        + (preset.bones.butt_bone_scale - 1.0).max(0.0) * 0.024
        + refit.butt_push.clamp(0.0, 1.0) * 0.012)
        .clamp(0.0, 0.025);
    let waist = (uncapped_excess("gcweightbelly") * 0.008
        + uncapped_excess("gcweightmuffin") * 0.008
        + (preset.bones.waist_bone_scale - 1.0) * 0.018
        + refit.waist_push.clamp(0.0, 1.0) * 0.010)
        .clamp(-0.010, 0.020);
    let thigh = (uncapped_excess("gcweightthigh") * 0.008
        + (preset.bones.thigh_bone_scale - 1.0).max(0.0) * 0.020
        + refit.thigh_push.clamp(0.0, 1.0) * 0.010)
        .clamp(0.0, 0.020);
    let calf = (uncapped_excess("gcweightcalf") * 0.008
        + (preset.bones.calf_bone_scale - 1.0).max(0.0) * 0.018
        + refit.thigh_push.clamp(0.0, 1.0) * 0.006)
        .clamp(0.0, 0.018);
    [chest, butt, waist, thigh, calf]
}

pub fn needs_garment_refit(preset: &BodyPreset, refit: &GarmentRefitConfig) -> bool {
    let o = garment_zone_offsets_m(preset, refit);
    o.iter().any(|&v| v.abs() > 0.0005)
}

pub fn refresh_tracked_skeletons(entries: &[(usize, bool, BodyPreset)], refit: &GarmentRefitConfig) {
    let mut next: Vec<TrackedSkel> = Vec::with_capacity(entries.len().min(MAX_TRACKED_SKELS));
    for (skel, is_male, preset) in entries.iter().take(MAX_TRACKED_SKELS) {
        let skel = *skel;
        let is_male = *is_male;
        let bones = preset.bones;
        let gm = garment_zone_offsets_m(preset, refit);
        let gm_active = gm.iter().any(|&v| v.abs() > 0.0005);
        if !is_pointer(skel) || (bones.is_neutral() && !gm_active) {
            continue;
        }
        let mut penis_idx = [-1i32; 6];
        let mut scrotum_idx = [-1i32; 3];
        let mut breast_idx = [-1i32; 2];
        let mut breast_child_l1_idx = [-1i32; 4];
        let mut breast_child_l2_idx = [-1i32; 4];
        let mut butt_idx = [-1i32; 4];
        let mut waist_idx = [-1i32; 3];
        let mut waist_child_idx = [-1i32; 2];
        let mut thigh_idx = [-1i32; 2];
        let mut thigh_child_l_idx = [-1i32; 2];
        let mut thigh_child_r_idx = [-1i32; 2];
        let mut calf_idx = [-1i32; 2];
        let mut calf_child_l_idx = [-1i32; 4];
        let mut calf_child_r_idx = [-1i32; 4];
        let mut gm_chest_idx = [-1i32; 14];
        let mut gm_butt_idx = [-1i32; 19];
        let mut gm_waist_idx = [-1i32; 16];
        let mut gm_thigh_idx = [-1i32; 14];
        let mut gm_calf_idx = [-1i32; 16];

        if is_male {
            for (i, &tag) in PENIS_CHAIN_TAGS.iter().enumerate() {
                penis_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in SCROTUM_TAGS.iter().enumerate() {
                scrotum_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
        }
        if !is_male {
            for (i, &tag) in BREAST_TAGS.iter().enumerate() {
                breast_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in BREAST_CHILD_L1_TAGS.iter().enumerate() {
                breast_child_l1_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in BREAST_CHILD_L2_TAGS.iter().enumerate() {
                breast_child_l2_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
        }
        for (i, &tag) in BUTT_TAGS.iter().enumerate() {
            butt_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in WAIST_TAGS.iter().enumerate() {
            waist_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in WAIST_CHILD_TAGS.iter().enumerate() {
            waist_child_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in THIGH_TAGS.iter().enumerate() {
            thigh_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in THIGH_CHILD_L_TAGS.iter().enumerate() {
            thigh_child_l_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in THIGH_CHILD_R_TAGS.iter().enumerate() {
            thigh_child_r_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in CALF_TAGS.iter().enumerate() {
            calf_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in CALF_CHILD_L_TAGS.iter().enumerate() {
            calf_child_l_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        for (i, &tag) in CALF_CHILD_R_TAGS.iter().enumerate() {
            calf_child_r_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
        }
        if gm_active {
            for (i, &tag) in GM_CHEST_TAGS.iter().enumerate() {
                gm_chest_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in GM_BUTT_TAGS.iter().enumerate() {
                gm_butt_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in GM_WAIST_TAGS.iter().enumerate() {
                gm_waist_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in GM_THIGH_TAGS.iter().enumerate() {
                gm_thigh_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
            for (i, &tag) in GM_CALF_TAGS.iter().enumerate() {
                gm_calf_idx[i] = bone_index_from_tag(skel, tag).unwrap_or(-1);
            }
        }

        next.push(TrackedSkel {
            skel,
            is_male,
            bones,
            gm_chest_scale: gm[0],
            gm_butt_scale: gm[1],
            gm_waist_scale: gm[2],
            gm_thigh_scale: gm[3],
            gm_calf_scale: gm[4],
            penis_idx,
            scrotum_idx,
            breast_idx,
            breast_child_l1_idx,
            breast_child_l2_idx,
            butt_idx,
            waist_idx,
            waist_child_idx,
            thigh_idx,
            thigh_child_l_idx,
            thigh_child_r_idx,
            calf_idx,
            calf_child_l_idx,
            calf_child_r_idx,
            gm_chest_idx,
            gm_butt_idx,
            gm_waist_idx,
            gm_thigh_idx,
            gm_calf_idx,
        });
    }
    let any = !next.is_empty();
    if let Ok(mut g) = TRACKED.lock() {
        *g = next;
    }
    HAS_ACTIVE_BONES.store(any, Ordering::Release);
}

#[derive(Clone, Copy)]
struct Quat {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

impl Quat {
    #[inline]
    fn from_arr(a: [f32; 4]) -> Self {
        let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3]).sqrt();
        if len > 1e-6 {
            Self { x: a[0] / len, y: a[1] / len, z: a[2] / len, w: a[3] / len }
        } else {
            Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }
        }
    }

    #[inline]
    fn mul(self, b: Self) -> Self {
        Self {
            x: self.w * b.x + self.x * b.w + self.y * b.z - self.z * b.y,
            y: self.w * b.y - self.x * b.z + self.y * b.w + self.z * b.x,
            z: self.w * b.z + self.x * b.y - self.y * b.x + self.z * b.w,
            w: self.w * b.w - self.x * b.x - self.y * b.y - self.z * b.z,
        }
    }

    #[inline]
    fn conj(self) -> Self {
        Self { x: -self.x, y: -self.y, z: -self.z, w: self.w }
    }

    #[inline]
    fn normalize(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len > 1e-6 {
            Self { x: self.x / len, y: self.y / len, z: self.z / len, w: self.w / len }
        } else {
            Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }
        }
    }

    #[inline]
    fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let len = axis.len();
        if len < 1e-6 || angle.abs() < 1e-6 {
            return Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        }
        let n = axis.scale(1.0 / len);
        let half = angle * 0.5;
        let s = half.sin();
        Self { x: n.x * s, y: n.y * s, z: n.z * s, w: half.cos() }
    }

    #[inline]
    fn rotate_vec(self, v: Vec3) -> Vec3 {
        let uv = Vec3::new(self.y * v.z - self.z * v.y, self.z * v.x - self.x * v.z, self.x * v.y - self.y * v.x);
        let uuv = Vec3::new(self.y * uv.z - self.z * uv.y, self.z * uv.x - self.x * uv.z, self.x * uv.y - self.y * uv.x);
        v.add(uv.scale(2.0 * self.w)).add(uuv.scale(2.0))
    }
}

#[inline]
unsafe fn get_bone_parent(bone_idx: i32, part0_count: i32, part0_parents: usize, extra_parents: usize) -> i32 {
    if bone_idx < part0_count {
        if is_pointer(part0_parents) {
            unsafe { rd::<i16>(part0_parents + (bone_idx as usize) * 2).unwrap_or(-1) as i32 }
        } else {
            -1
        }
    } else if is_pointer(extra_parents) {
        let rel = (bone_idx - part0_count) as usize;
        unsafe { rd::<i16>(extra_parents + rel * 2).unwrap_or(-1) as i32 }
    } else {
        -1
    }
}

unsafe fn scale_single_bone(
    pose_buf: usize,
    obj_base: usize,
    remap_base: usize,
    total_bones: i32,
    active_slots: i32,
    part0_count: i32,
    part0_parents: usize,
    extra_parents: usize,
    bone_idx: i32,
    mult: [f32; 3],
) {
    if bone_idx < 0 || bone_idx >= total_bones {
        return;
    }
    let sl = unsafe { rd::<i16>(remap_base + (bone_idx as usize) * 2) }.unwrap_or(-1);
    if sl < 0 || (sl as i32) >= active_slots {
        return;
    }
    let lp = pose_buf + (sl as usize) * 0x30;
    let ls_r = unsafe { rd::<[f32; 4]>(lp + 0x20) }.unwrap_or([1.0, 1.0, 1.0, 0.0]);
    let new_ls = [
        (ls_r[0] * mult[0]).clamp(0.25, 3.0),
        (ls_r[1] * mult[1]).clamp(0.25, 3.0),
        (ls_r[2] * mult[2]).clamp(0.25, 3.0),
        ls_r[3],
    ];
    unsafe { std::ptr::write_unaligned((lp + 0x20) as *mut [f32; 4], new_ls) };

    let pidx = unsafe { get_bone_parent(bone_idx, part0_count, part0_parents, extra_parents) };
    let psl =
        if pidx >= 0 && pidx < total_bones { unsafe { rd::<i16>(remap_base + (pidx as usize) * 2) }.unwrap_or(-1) } else { -1 };
    let dst = obj_base + (sl as usize) * 0x30;
    if psl >= 0 && (psl as i32) < active_slots {
        let pp = obj_base + (psl as usize) * 0x30;
        let pq = Quat::from_arr(unsafe { rd::<[f32; 4]>(pp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
        let pt_r = unsafe { rd::<[f32; 3]>(pp + 0x10) }.unwrap_or([0.0; 3]);
        let ps_r = unsafe { rd::<[f32; 3]>(pp + 0x20) }.unwrap_or([1.0; 3]);
        let lq = Quat::from_arr(unsafe { rd::<[f32; 4]>(lp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
        let lt_r = unsafe { rd::<[f32; 3]>(lp + 0x10) }.unwrap_or([0.0; 3]);

        let oq = pq.mul(lq);
        let scaled_lt = Vec3::new(ps_r[0] * lt_r[0], ps_r[1] * lt_r[1], ps_r[2] * lt_r[2]);
        let ot = Vec3::new(pt_r[0], pt_r[1], pt_r[2]).add(pq.rotate_vec(scaled_lt));
        let os = [ps_r[0] * new_ls[0], ps_r[1] * new_ls[1], ps_r[2] * new_ls[2], 0.0];
        unsafe {
            std::ptr::write_unaligned(dst as *mut [f32; 4], [oq.x, oq.y, oq.z, oq.w]);
            std::ptr::write_unaligned((dst + 0x10) as *mut [f32; 4], [ot.x, ot.y, ot.z, 0.0]);
            std::ptr::write_unaligned((dst + 0x20) as *mut [f32; 4], os);
        }
    } else {
        let cur_os = unsafe { rd::<[f32; 4]>(dst + 0x20) }.unwrap_or([1.0, 1.0, 1.0, 0.0]);
        let os = [
            (cur_os[0] * mult[0]).clamp(0.25, 3.0),
            (cur_os[1] * mult[1]).clamp(0.25, 3.0),
            (cur_os[2] * mult[2]).clamp(0.25, 3.0),
            cur_os[3],
        ];
        unsafe { std::ptr::write_unaligned((dst + 0x20) as *mut [f32; 4], os) };
    }
}

unsafe fn push_gm_bone_radially(
    pose_buf: usize,
    obj_base: usize,
    remap_base: usize,
    total_bones: i32,
    active_slots: i32,
    part0_count: i32,
    part0_parents: usize,
    extra_parents: usize,
    bone_idx: i32,
    push_m: f32,
) {
    if bone_idx < 0 || bone_idx >= total_bones || push_m.abs() < 1e-4 {
        return;
    }
    let sl = unsafe { rd::<i16>(remap_base + (bone_idx as usize) * 2) }.unwrap_or(-1);
    if sl < 0 || (sl as i32) >= active_slots {
        return;
    }
    let lp = pose_buf + (sl as usize) * 0x30;
    let lt_r = unsafe { rd::<[f32; 4]>(lp + 0x10) }.unwrap_or([0.0; 4]);
    let len = (lt_r[0] * lt_r[0] + lt_r[1] * lt_r[1] + lt_r[2] * lt_r[2]).sqrt();
    if len < 0.015 {
        return;
    }
    let scale = ((len + push_m) / len).clamp(0.80, 1.35);
    let new_lt = [lt_r[0] * scale, lt_r[1] * scale, lt_r[2] * scale, lt_r[3]];
    unsafe { std::ptr::write_unaligned((lp + 0x10) as *mut [f32; 4], new_lt) };

    let pidx = unsafe { get_bone_parent(bone_idx, part0_count, part0_parents, extra_parents) };
    let psl =
        if pidx >= 0 && pidx < total_bones { unsafe { rd::<i16>(remap_base + (pidx as usize) * 2) }.unwrap_or(-1) } else { -1 };
    let dst = obj_base + (sl as usize) * 0x30;
    if psl >= 0 && (psl as i32) < active_slots {
        let pp = obj_base + (psl as usize) * 0x30;
        let pq = Quat::from_arr(unsafe { rd::<[f32; 4]>(pp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
        let pt_r = unsafe { rd::<[f32; 3]>(pp + 0x10) }.unwrap_or([0.0; 3]);
        let ps_r = unsafe { rd::<[f32; 3]>(pp + 0x20) }.unwrap_or([1.0; 3]);
        let scaled_lt = Vec3::new(ps_r[0] * new_lt[0], ps_r[1] * new_lt[1], ps_r[2] * new_lt[2]);
        let ot = Vec3::new(pt_r[0], pt_r[1], pt_r[2]).add(pq.rotate_vec(scaled_lt));
        unsafe { std::ptr::write_unaligned((dst + 0x10) as *mut [f32; 4], [ot.x, ot.y, ot.z, 0.0]) };
    }
}

unsafe fn apply_bones_to_skel(skel: usize, entry: &TrackedSkel) {
    let (Some(pose_buf), Some(part0_count), Some(total_bones), Some(active_slots)) =
        (unsafe { rd::<usize>(skel) }, unsafe { rd::<i32>(skel + 0x1D0) }, unsafe { rd::<i32>(skel + 0x1D4) }, unsafe {
            rd::<i32>(skel + 0x1D8)
        })
    else {
        return;
    };
    if !is_pointer(pose_buf) || total_bones <= 0 || active_slots <= 0 {
        return;
    }
    let n = active_slots as usize;
    let obj_base = pose_buf + n * 0x30 + 0x30;
    let remap_base = pose_buf + n * 0x60 + 0x30;
    let sd0 = unsafe { rd::<usize>(skel + 0x18) }.unwrap_or(0);
    let part0_parents = if is_pointer(sd0) { unsafe { rd::<usize>(sd0 + 0x40) }.unwrap_or(0) } else { 0 };
    let extra_parents = unsafe { rd::<usize>(skel + 0x198) }.unwrap_or(0);
    let b = &entry.bones;

    if entry.is_male {
        let penis_changed =
            (b.penis_length - 1.0).abs() > 0.005 || (b.penis_girth - 1.0).abs() > 0.005 || (b.penis_head - 1.0).abs() > 0.005;
        if penis_changed && entry.penis_idx[0] >= 0 {
            let l = b.penis_length.clamp(0.45, 2.50);
            let g = b.penis_girth.clamp(0.50, 2.20);
            let h = b.penis_head.clamp(0.60, 2.00);
            let mults: [[f32; 3]; 6] = [[l, g, g], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [h, h, h], [1.0, 1.0, 1.0]];
            for (i, &bidx) in entry.penis_idx.iter().enumerate() {
                if bidx >= 0 {
                    unsafe {
                        scale_single_bone(
                            pose_buf,
                            obj_base,
                            remap_base,
                            total_bones,
                            active_slots,
                            part0_count,
                            part0_parents,
                            extra_parents,
                            bidx,
                            mults[i],
                        );
                    }
                }
            }
        }

        if (b.scrotum_size - 1.0).abs() > 0.005 {
            let s = b.scrotum_size.clamp(0.50, 2.20);
            let has_scrotum = entry.scrotum_idx[0] >= 0;
            if has_scrotum {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        entry.scrotum_idx[0],
                        [s, s, s],
                    );
                }
            }
            let test_m = if has_scrotum { [1.0, 1.0, 1.0] } else { [s, s, s] };
            for &bidx in &entry.scrotum_idx[1..] {
                if bidx >= 0 {
                    unsafe {
                        scale_single_bone(
                            pose_buf,
                            obj_base,
                            remap_base,
                            total_bones,
                            active_slots,
                            part0_count,
                            part0_parents,
                            extra_parents,
                            bidx,
                            test_m,
                        );
                    }
                }
            }
        }
    }

    if !entry.is_male && (b.breast_bone_scale - 1.0).abs() > 0.005 {
        let s = b.breast_bone_scale.clamp(0.55, 2.20);
        for &bidx in &entry.breast_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [s, s, s],
                    );
                }
            }
        }
        for &bidx in &entry.breast_child_l1_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [1.0, 1.0, 1.0],
                    );
                }
            }
        }
        for &bidx in &entry.breast_child_l2_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [1.0, 1.0, 1.0],
                    );
                }
            }
        }
    }
    if (b.butt_bone_scale - 1.0).abs() > 0.005 {
        let s = b.butt_bone_scale.clamp(0.55, 2.20);
        let has_bm_l = entry.butt_idx[0] >= 0;
        let has_bm_r = entry.butt_idx[1] >= 0;
        for &bidx in &entry.butt_idx[0..2] {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [s, s, s],
                    );
                }
            }
        }
        if entry.butt_idx[2] >= 0 {
            let m = if has_bm_l { [1.0, 1.0, 1.0] } else { [s, s, s] };
            unsafe {
                scale_single_bone(
                    pose_buf,
                    obj_base,
                    remap_base,
                    total_bones,
                    active_slots,
                    part0_count,
                    part0_parents,
                    extra_parents,
                    entry.butt_idx[2],
                    m,
                );
            }
        }
        if entry.butt_idx[3] >= 0 {
            let m = if has_bm_r { [1.0, 1.0, 1.0] } else { [s, s, s] };
            unsafe {
                scale_single_bone(
                    pose_buf,
                    obj_base,
                    remap_base,
                    total_bones,
                    active_slots,
                    part0_count,
                    part0_parents,
                    extra_parents,
                    entry.butt_idx[3],
                    m,
                );
            }
        }
    }
    if (b.waist_bone_scale - 1.0).abs() > 0.005 {
        let s = b.waist_bone_scale.clamp(0.65, 1.60);
        for &bidx in &entry.waist_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [1.0, s, s],
                    );
                }
            }
        }
        let child_m = if entry.waist_idx[2] >= 0 { [1.0, 1.0, 1.0] } else { [1.0, s, s] };
        for &bidx in &entry.waist_child_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        child_m,
                    );
                }
            }
        }
    }
    if (b.thigh_bone_scale - 1.0).abs() > 0.005 {
        let s = b.thigh_bone_scale.clamp(0.65, 1.80);
        for &bidx in &entry.thigh_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [1.0, s, s],
                    );
                }
            }
        }
        let child_l_m = if entry.thigh_idx[0] >= 0 { [1.0, 1.0, 1.0] } else { [1.0, s, s] };
        for &bidx in &entry.thigh_child_l_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        child_l_m,
                    );
                }
            }
        }
        let child_r_m = if entry.thigh_idx[1] >= 0 { [1.0, 1.0, 1.0] } else { [1.0, s, s] };
        for &bidx in &entry.thigh_child_r_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        child_r_m,
                    );
                }
            }
        }
    }
    if (b.calf_bone_scale - 1.0).abs() > 0.005 {
        let s = b.calf_bone_scale.clamp(0.65, 1.80);
        for &bidx in &entry.calf_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        [1.0, s, s],
                    );
                }
            }
        }
        let child_l_m = if entry.calf_idx[0] >= 0 { [1.0, 1.0, 1.0] } else { [1.0, s, s] };
        for &bidx in &entry.calf_child_l_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        child_l_m,
                    );
                }
            }
        }
        let child_r_m = if entry.calf_idx[1] >= 0 { [1.0, 1.0, 1.0] } else { [1.0, s, s] };
        for &bidx in &entry.calf_child_r_idx {
            if bidx >= 0 {
                unsafe {
                    scale_single_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        child_r_m,
                    );
                }
            }
        }
    }

    let push_gm_zone = |indices: &[i32], push_m: f32| {
        if push_m.abs() <= 0.0005 {
            return;
        }
        for &bidx in indices {
            if bidx >= 0 {
                unsafe {
                    push_gm_bone_radially(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        bidx,
                        push_m,
                    );
                }
            }
        }
    };
    push_gm_zone(&entry.gm_chest_idx, entry.gm_chest_scale);
    push_gm_zone(&entry.gm_butt_idx, entry.gm_butt_scale);
    push_gm_zone(&entry.gm_waist_idx, entry.gm_waist_scale);
    push_gm_zone(&entry.gm_thigh_idx, entry.gm_thigh_scale);
    push_gm_zone(&entry.gm_calf_idx, entry.gm_calf_scale);
}

fn find_tracked(skel: usize) -> Option<TrackedSkel> {
    if !HAS_ACTIVE_BONES.load(Ordering::Acquire) || !state::is_enabled() {
        return None;
    }
    let g = TRACKED.try_lock().ok()?;
    g.iter().find(|t| t.skel == skel).copied()
}

fn shortest_arc_rotation(cur_dir: Vec3, want_dir: Vec3) -> Option<(Vec3, f32)> {
    let cl = cur_dir.len();
    let wl = want_dir.len();
    if cl < 1e-4 || wl < 1e-4 {
        return None;
    }
    let a = cur_dir.scale(1.0 / cl);
    let b = want_dir.scale(1.0 / wl);
    let dot = a.dot(b).clamp(-1.0, 1.0);
    if dot > 0.9995 {
        return None;
    }
    let cr = a.cross(b);
    let cr_len = cr.len();
    if cr_len < 1e-5 {
        return None;
    }
    let angle = cr_len.atan2(dot);
    if angle.abs() < 0.005 {
        return None;
    }
    Some((cr.scale(1.0 / cr_len), angle))
}

#[inline]
fn target_raised_upper_arm_dir(up_obj: Vec3, outward: Vec3, smooth_w: f32) -> Vec3 {
    let theta = ARMPIT_LIFT_MAX_RAD * smooth_w.clamp(0.0, 1.0);
    up_obj.scale(-theta.cos()).add(outward.scale(theta.sin())).normalize()
}

#[inline]
fn target_raised_forearm_dir(up_obj: Vec3, outward: Vec3) -> Vec3 {
    up_obj.scale(0.85).sub(outward.scale(0.52)).normalize()
}

unsafe fn apply_obj_rotation_to_bone(
    pose_buf: usize,
    obj_base: usize,
    remap_base: usize,
    total_bones: i32,
    active_slots: i32,
    part0_count: i32,
    part0_parents: usize,
    extra_parents: usize,
    bone_idx: i32,
    dq_obj: Quat,
) -> bool {
    if bone_idx < 0 || bone_idx >= total_bones {
        return false;
    }
    let sl = unsafe { rd::<i16>(remap_base + (bone_idx as usize) * 2) }.unwrap_or(-1);
    if sl < 0 || (sl as i32) >= active_slots {
        return false;
    }
    let pidx = unsafe { get_bone_parent(bone_idx, part0_count, part0_parents, extra_parents) };
    let psl =
        if pidx >= 0 && pidx < total_bones { unsafe { rd::<i16>(remap_base + (pidx as usize) * 2) }.unwrap_or(-1) } else { -1 };
    if psl < 0 || (psl as i32) >= active_slots {
        return false;
    }
    let pp = obj_base + (psl as usize) * 0x30;
    let pq = Quat::from_arr(unsafe { rd::<[f32; 4]>(pp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
    let dq_parent = pq.conj().mul(dq_obj).mul(pq).normalize();

    let lp = pose_buf + (sl as usize) * 0x30;
    let lq_old = Quat::from_arr(unsafe { rd::<[f32; 4]>(lp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
    let lq_new = dq_parent.mul(lq_old).normalize();
    unsafe {
        std::ptr::write_unaligned(lp as *mut [f32; 4], [lq_new.x, lq_new.y, lq_new.z, lq_new.w]);
    }
    true
}

unsafe fn propagate_arm_subtrees(
    pose_buf: usize,
    obj_base: usize,
    remap_base: usize,
    total_bones: i32,
    active_slots: i32,
    part0_count: i32,
    part0_parents: usize,
    extra_parents: usize,
    roots: &[i32],
) {
    const MAX_MASK: usize = 1024;
    let count = (total_bones as usize).min(MAX_MASK);
    let mut touched = [false; MAX_MASK];
    for &r in roots {
        if r >= 0 && (r as usize) < count {
            touched[r as usize] = true;
        }
    }
    for bidx in 0..count {
        let pidx = unsafe { get_bone_parent(bidx as i32, part0_count, part0_parents, extra_parents) };
        if !touched[bidx] {
            if pidx >= 0 && (pidx as usize) < count && touched[pidx as usize] {
                touched[bidx] = true;
            } else {
                continue;
            }
        }
        let sl = unsafe { rd::<i16>(remap_base + bidx * 2) }.unwrap_or(-1);
        if sl < 0 || (sl as i32) >= active_slots {
            continue;
        }
        if pidx < 0 || pidx >= total_bones {
            continue;
        }
        let psl = unsafe { rd::<i16>(remap_base + (pidx as usize) * 2) }.unwrap_or(-1);
        if psl < 0 || (psl as i32) >= active_slots {
            continue;
        }
        let pp = obj_base + (psl as usize) * 0x30;
        let pq = Quat::from_arr(unsafe { rd::<[f32; 4]>(pp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
        let pt_r = unsafe { rd::<[f32; 3]>(pp + 0x10) }.unwrap_or([0.0; 3]);
        let ps_r = unsafe { rd::<[f32; 3]>(pp + 0x20) }.unwrap_or([1.0; 3]);

        let lp = pose_buf + (sl as usize) * 0x30;
        let lq = Quat::from_arr(unsafe { rd::<[f32; 4]>(lp) }.unwrap_or([0.0, 0.0, 0.0, 1.0]));
        let lt_r = unsafe { rd::<[f32; 3]>(lp + 0x10) }.unwrap_or([0.0; 3]);
        let ls_r = unsafe { rd::<[f32; 3]>(lp + 0x20) }.unwrap_or([1.0; 3]);

        let oq = pq.mul(lq).normalize();
        let scaled_lt = Vec3::new(ps_r[0] * lt_r[0], ps_r[1] * lt_r[1], ps_r[2] * lt_r[2]);
        let ot = Vec3::new(pt_r[0], pt_r[1], pt_r[2]).add(pq.rotate_vec(scaled_lt));
        let os = [ps_r[0] * ls_r[0], ps_r[1] * ls_r[1], ps_r[2] * ls_r[2], 0.0];

        let dst = obj_base + (sl as usize) * 0x30;
        unsafe {
            std::ptr::write_unaligned(dst as *mut [f32; 4], [oq.x, oq.y, oq.z, oq.w]);
            std::ptr::write_unaligned((dst + 0x10) as *mut [f32; 4], [ot.x, ot.y, ot.z, 0.0]);
            std::ptr::write_unaligned((dst + 0x20) as *mut [f32; 4], os);
        }
    }
}

unsafe fn apply_armpit_preview_to_skel(skel: usize, raw_w: f32) {
    let w = raw_w.clamp(0.0, 1.0);
    if w <= 0.001 {
        return;
    }
    let smooth_w = w * w * (3.0 - 2.0 * w);

    let (Some(pose_buf), Some(part0_count), Some(total_bones), Some(active_slots)) =
        (unsafe { rd::<usize>(skel) }, unsafe { rd::<i32>(skel + 0x1D0) }, unsafe { rd::<i32>(skel + 0x1D4) }, unsafe {
            rd::<i32>(skel + 0x1D8)
        })
    else {
        return;
    };
    if !is_pointer(pose_buf) || total_bones <= 0 || active_slots <= 0 {
        return;
    }
    let n = active_slots as usize;
    let obj_base = pose_buf + n * 0x30 + 0x30;
    let remap_base = pose_buf + n * 0x60 + 0x30;
    let sd0 = unsafe { rd::<usize>(skel + 0x18) }.unwrap_or(0);
    let part0_parents = if is_pointer(sd0) { unsafe { rd::<usize>(sd0 + 0x40) }.unwrap_or(0) } else { 0 };
    let extra_parents = unsafe { rd::<usize>(skel + 0x198) }.unwrap_or(0);

    let obj_pos = |bidx: i32| -> Option<Vec3> {
        if bidx < 0 || bidx >= total_bones {
            return None;
        }
        let sl = unsafe { rd::<i16>(remap_base + (bidx as usize) * 2) }.unwrap_or(-1);
        if sl < 0 || (sl as i32) >= active_slots {
            return None;
        }
        let t = unsafe { rd::<[f32; 3]>(obj_base + (sl as usize) * 0x30 + 0x10) }?;
        Some(Vec3::new(t[0], t[1], t[2]))
    };

    let head_idx = bone_index_from_tag(skel, SKEL_HEAD_TAG).unwrap_or(-1);
    let pelvis_idx = bone_index_from_tag(skel, SKEL_PELVIS_TAG).unwrap_or(-1);
    let l_clav = bone_index_from_tag(skel, SKEL_L_CLAVICLE_TAG).unwrap_or(-1);
    let r_clav = bone_index_from_tag(skel, SKEL_R_CLAVICLE_TAG).unwrap_or(-1);
    let l_upper = bone_index_from_tag(skel, SKEL_L_UPPERARM_TAG).unwrap_or(-1);
    let r_upper = bone_index_from_tag(skel, SKEL_R_UPPERARM_TAG).unwrap_or(-1);
    let l_fore = bone_index_from_tag(skel, SKEL_L_FOREARM_TAG).unwrap_or(-1);
    let r_fore = bone_index_from_tag(skel, SKEL_R_FOREARM_TAG).unwrap_or(-1);
    let l_hand = bone_index_from_tag(skel, SKEL_L_HAND_TAG).unwrap_or(-1);
    let r_hand = bone_index_from_tag(skel, SKEL_R_HAND_TAG).unwrap_or(-1);

    let (Some(head_p), Some(pelvis_p), Some(l_sh_p), Some(r_sh_p)) =
        (obj_pos(head_idx), obj_pos(pelvis_idx), obj_pos(l_upper), obj_pos(r_upper))
    else {
        return;
    };
    let up_raw = head_p.sub(pelvis_p);
    let right_raw = r_sh_p.sub(l_sh_p);
    if up_raw.len() < 0.20 || right_raw.len() < 0.10 {
        return;
    }
    let up_obj = up_raw.normalize();
    let right_orth = right_raw.sub(up_obj.scale(right_raw.dot(up_obj)));
    if right_orth.len() < 0.10 {
        return;
    }
    let right_obj = right_orth.normalize();

    let arms = [(-1.0f32, l_clav, l_upper, l_fore, l_hand), (1.0f32, r_clav, r_upper, r_fore, r_hand)];

    let mut lifted_any = false;
    for &(side, clav_idx, upper_idx, fore_idx, _) in &arms {
        let (Some(sh_p), Some(el_p)) = (obj_pos(upper_idx), obj_pos(fore_idx)) else {
            continue;
        };
        let cur_upper = el_p.sub(sh_p);
        if cur_upper.len() < 0.05 {
            continue;
        }
        let cur_u = cur_upper.normalize();
        let outward = right_obj.scale(side);
        let want_u = target_raised_upper_arm_dir(up_obj, outward, smooth_w);
        if cur_u.dot(up_obj) >= want_u.dot(up_obj) - 0.015 {
            continue;
        }
        if let Some((axis_obj, angle)) = shortest_arc_rotation(cur_u, want_u) {
            let clav_frac = if clav_idx >= 0 { 0.22 } else { 0.0 };
            if clav_idx >= 0 {
                let dq_clav = Quat::from_axis_angle(axis_obj, angle * clav_frac);
                if unsafe {
                    apply_obj_rotation_to_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        clav_idx,
                        dq_clav,
                    )
                } {
                    unsafe {
                        propagate_arm_subtrees(
                            pose_buf,
                            obj_base,
                            remap_base,
                            total_bones,
                            active_slots,
                            part0_count,
                            part0_parents,
                            extra_parents,
                            &[clav_idx],
                        );
                    }
                    lifted_any = true;
                }
            }
            let rem_rot = if let (Some(sh2), Some(el2)) = (obj_pos(upper_idx), obj_pos(fore_idx)) {
                shortest_arc_rotation(el2.sub(sh2), want_u)
            } else {
                Some((axis_obj, angle * (1.0 - clav_frac)))
            };
            if let Some((ax2, ang2)) = rem_rot {
                let dq_up = Quat::from_axis_angle(ax2, ang2);
                if unsafe {
                    apply_obj_rotation_to_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        upper_idx,
                        dq_up,
                    )
                } {
                    lifted_any = true;
                }
            }
        }
    }

    if lifted_any {
        unsafe {
            propagate_arm_subtrees(
                pose_buf,
                obj_base,
                remap_base,
                total_bones,
                active_slots,
                part0_count,
                part0_parents,
                extra_parents,
                &[l_clav, r_clav, l_upper, r_upper],
            );
        }
    }

    let elbow_w = ((smooth_w - 0.15) / 0.85).clamp(0.0, 1.0);
    if elbow_w > 0.01 {
        let mut bent_any = false;
        for &(side, _, _, fore_idx, hand_idx) in &arms {
            let (Some(el_p), Some(ha_p)) = (obj_pos(fore_idx), obj_pos(hand_idx)) else {
                continue;
            };
            let cur_fore = ha_p.sub(el_p);
            if cur_fore.len() < 0.05 {
                continue;
            }
            let cur_f = cur_fore.normalize();
            let outward = right_obj.scale(side);
            let want_f = target_raised_forearm_dir(up_obj, outward);
            let cur_inward = cur_f.dot(outward.scale(-1.0));
            let want_inward = want_f.dot(outward.scale(-1.0)) * elbow_w;
            if cur_inward >= want_inward - 0.02 {
                continue;
            }
            if let Some((axis_obj, angle)) = shortest_arc_rotation(cur_f, want_f) {
                let dq_f = Quat::from_axis_angle(axis_obj, angle * elbow_w);
                if unsafe {
                    apply_obj_rotation_to_bone(
                        pose_buf,
                        obj_base,
                        remap_base,
                        total_bones,
                        active_slots,
                        part0_count,
                        part0_parents,
                        extra_parents,
                        fore_idx,
                        dq_f,
                    )
                } {
                    bent_any = true;
                }
            }
        }
        if bent_any {
            unsafe {
                propagate_arm_subtrees(
                    pose_buf,
                    obj_base,
                    remap_base,
                    total_bones,
                    active_slots,
                    part0_count,
                    part0_parents,
                    extra_parents,
                    &[l_fore, r_fore],
                );
            }
        }
    }
}

unsafe extern "system" fn hook_pose_update(skel: usize, frame_data: usize, map: usize) {
    let orig = ORIG_POSE_UPDATE.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "system" fn(usize, usize, usize) = unsafe { std::mem::transmute(orig) };
        unsafe { f(skel, frame_data, map) };
    }
    let arm_w = armpit_weight_for_skel(skel);
    if arm_w > 0.001 {
        unsafe { apply_armpit_preview_to_skel(skel, arm_w) };
    }
    if let Some(entry) = find_tracked(skel) {
        unsafe { apply_bones_to_skel(skel, &entry) };
    }
}

unsafe extern "system" fn hook_skel_update(skel: usize) {
    let orig = ORIG_SKEL_UPDATE.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "system" fn(usize) = unsafe { std::mem::transmute(orig) };
        unsafe { f(skel) };
    }
    let arm_w = armpit_weight_for_skel(skel);
    if arm_w > 0.001 {
        unsafe { apply_armpit_preview_to_skel(skel, arm_w) };
    }
    if let Some(entry) = find_tracked(skel) {
        unsafe { apply_bones_to_skel(skel, &entry) };
    }
}

pub fn install(base_addr: usize) {
    unsafe {
        detour::install(
            "skeleton poses",
            base_addr + RVA_CR_SKELETON_POSE_UPDATE,
            ENTRY_CR_SKELETON_POSE_UPDATE,
            hook_pose_update as *const () as usize,
            &ORIG_POSE_UPDATE,
        )
    };

    unsafe {
        detour::install(
            "skeleton updates",
            base_addr + RVA_CR_SKELETON_UPDATE,
            ENTRY_CR_SKELETON_UPDATE,
            hook_skel_update as *const () as usize,
            &ORIG_SKEL_UPDATE,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armpit_preview_arm_lift_geometry_is_symmetric_and_upward() {
        let up = Vec3::new(0.0, 0.0, 1.0);
        let right = Vec3::new(1.0, 0.0, 0.0);

        let l_out = right.scale(-1.0);
        let l_want = target_raised_upper_arm_dir(up, l_out, 1.0);
        assert!(l_want.z > 0.70, "left arm should lift above horizontal: z={}", l_want.z);
        assert!(l_want.x < -0.60, "left arm should abduct outward left: x={}", l_want.x);

        let down = Vec3::new(0.0, 0.0, -1.0);
        let (ax, ang) = shortest_arc_rotation(down, l_want).expect("non-zero lift");
        let rotated = Quat::from_axis_angle(ax, ang).rotate_vec(down);
        assert!((rotated.x - l_want.x).abs() < 1e-4);
        assert!((rotated.y - l_want.y).abs() < 1e-4);
        assert!((rotated.z - l_want.z).abs() < 1e-4);

        let r_want = target_raised_upper_arm_dir(up, right, 1.0);
        assert!((r_want.z - l_want.z).abs() < 1e-5);
        assert!((r_want.x + l_want.x).abs() < 1e-5);

        let l_fore = target_raised_forearm_dir(up, l_out);
        assert!(l_fore.z > 0.80 && l_fore.x > 0.45);
        let r_fore = target_raised_forearm_dir(up, right);
        assert!(r_fore.z > 0.80 && r_fore.x < -0.45);
    }
}
