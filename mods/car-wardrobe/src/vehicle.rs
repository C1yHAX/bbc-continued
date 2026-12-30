use std::sync::Mutex;

use crate::rva::{
    BLIP_STYLE_PERSONAL_VEHICLE, RVA_BLIP_POOL, RVA_VEHICLE_POOL, Vec3, base, entity_axes, entity_world_pos, is_pointer, ms,
    ped_current_vehicle, read,
};

const MAX_REAR_DIST_M: f32 = 2.65;
const MAX_LATERAL_M: f32 = 1.45;
const MAX_VERT_M: f32 = 1.65;
const MAX_VEH_SPEED_MPS: f32 = 0.85;

#[derive(Clone, Copy, Debug)]
pub struct NearbyCarTrunk {
    pub vehicle: usize,
    pub vpos: Vec3,
    pub prompt_pos: Vec3,
    pub is_personal: bool,
    pub dist_rear: f32,
}

struct VehicleTracker {
    last_driven: usize,
    last_checked_veh: usize,
    last_veh_pos: Vec3,
    last_veh_ms: u64,
    veh_moving: bool,
}

static TRACKER: Mutex<VehicleTracker> = Mutex::new(VehicleTracker {
    last_driven: 0,
    last_checked_veh: 0,
    last_veh_pos: Vec3::ZERO,
    last_veh_ms: 0,
    veh_moving: false,
});

#[repr(C, align(16))]
struct AlignedVec4([f32; 4]);

fn for_each_live_vehicle(mut f: impl FnMut(usize)) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(pool) = read::<usize>(b + RVA_VEHICLE_POOL) else {
        return;
    };
    if !is_pointer(pool) {
        return;
    }
    let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) = (
        read::<usize>(pool),
        read::<u32>(pool + 0x08),
        read::<u32>(pool + 0x0C),
        read::<usize>(pool + 0x28),
        read::<u32>(pool + 0x30),
    ) else {
        return;
    };
    if !is_pointer(items) || !is_pointer(gen_ptr) || stride < 0x100 || count == 0 || count > 2048 || mask == 0 {
        return;
    }
    for i in 0..(count as usize) {
        let Some(g) = read::<u32>(gen_ptr + i * 4) else {
            break;
        };
        if (mask & !g) != 0 {
            continue;
        }
        let v = items + i * (stride as usize);
        if is_pointer(v) {
            f(v);
        }
    }
}

fn personal_vehicle_blip_positions() -> Vec<Vec3> {
    let mut out = Vec::new();
    let b = base();
    if b == 0 {
        return out;
    }
    let Some(pool) = read::<usize>(b + RVA_BLIP_POOL).filter(|&p| is_pointer(p)) else {
        return out;
    };
    let (Some(items), Some(flags_arr)) =
        (read::<usize>(pool).filter(|&p| is_pointer(p)), read::<usize>(pool + 0x28).filter(|&p| is_pointer(p)))
    else {
        return out;
    };
    let elem_size = read::<u32>(pool + 0x08).unwrap_or(0) as usize;
    let cap = read::<u32>(pool + 0x0C).unwrap_or(0).min(4096) as usize;
    let live_bit = read::<u32>(pool + 0x30).unwrap_or(0);
    if !(0x150..=0x1000).contains(&elem_size) || live_bit == 0 {
        return out;
    }
    for i in 0..cap {
        let fl = read::<u32>(flags_arr + i * 4).unwrap_or(0);
        if (fl & live_bit) != live_bit {
            continue;
        }
        let cblip = items + i * elem_size;
        if read::<u8>(cblip + 0x14A).unwrap_or(1) != 0 {
            continue;
        }
        if read::<u32>(cblip + 0x88) != Some(BLIP_STYLE_PERSONAL_VEHICLE) {
            continue;
        }
        if let Some(src) = read::<usize>(cblip + 0xB0).filter(|&p| is_pointer(p)) {
            if let Some(vt) = read::<usize>(src).filter(|&p| is_pointer(p)) {
                if let Some(get_pos_addr) = read::<usize>(vt + 0x28).filter(|&p| is_pointer(p)) {
                    let get_pos: unsafe extern "win64" fn(usize, *mut AlignedVec4) -> u8 =
                        unsafe { core::mem::transmute(get_pos_addr) };
                    let mut pos4 = AlignedVec4([0.0; 4]);
                    if unsafe { get_pos(src, &mut pos4) } != 0 {
                        let p = Vec3::new(pos4.0[0], pos4.0[1], pos4.0[2]);
                        if p.is_finite() && (p.x.abs() > 1.0 || p.y.abs() > 1.0) {
                            out.push(p);
                        }
                    }
                }
            }
        }
    }
    out
}

fn vehicle_rear_bumper(veh: usize) -> Option<(Vec3, Vec3, Vec3, Vec3, Vec3)> {
    let vpos = entity_world_pos(veh)?;
    let (vright, vfwd, vup) = entity_axes(veh)?;
    let mut rear_y = -2.35f32;
    if let Some(arch) = read::<usize>(veh + 0x20) {
        if is_pointer(arch) {
            if let Some(bb_min) = read::<[f32; 3]>(arch + 0x30) {
                let y = bb_min[1];
                if y.is_finite() && (-6.5..=-0.6).contains(&y) {
                    rear_y = y;
                }
            }
        }
    }
    let rear_pos = vpos.add(vfwd.scale(rear_y));
    Some((vpos, rear_pos, vfwd, vright, vup))
}

pub fn poll_nearby_car_trunk(ped: usize) -> Option<NearbyCarTrunk> {
    if !is_pointer(ped) {
        return None;
    }

    let cur_veh = ped_current_vehicle(ped);
    if cur_veh != 0 {
        if let Ok(mut tr) = TRACKER.lock() {
            if tr.last_driven != cur_veh {
                tr.last_driven = cur_veh;
                tracing::info!("last car: {cur_veh:#x}");
            }
        }
        return None;
    }

    let ppos = entity_world_pos(ped)?;
    let last_driven = TRACKER.lock().ok().map(|t| t.last_driven).unwrap_or(0);
    let pv_blips = personal_vehicle_blip_positions();

    let mut best: Option<NearbyCarTrunk> = None;

    for_each_live_vehicle(|veh| {
        let Some((vpos, rear_pos, vfwd, vright, vup)) = vehicle_rear_bumper(veh) else {
            return;
        };

        if ppos.dist_2d(vpos) > 12.0 {
            return;
        }

        let is_personal = pv_blips.iter().any(|&bp| bp.dist_2d(vpos) <= 4.0);
        let is_last = veh == last_driven;
        if !is_personal && !is_last {
            return;
        }

        let rel = ppos.sub(rear_pos);
        let dz = rel.z.abs();
        let dist_rear = (rel.x * rel.x + rel.y * rel.y).sqrt();
        let lat = rel.dot(vright).abs();
        let along = rel.dot(vfwd);

        if dist_rear <= MAX_REAR_DIST_M && lat <= MAX_LATERAL_M && dz <= MAX_VERT_M && (-MAX_REAR_DIST_M..=0.85).contains(&along)
        {
            let prompt_pos = rear_pos.add(vright.scale(0.55)).add(vfwd.scale(0.05)).add(vup.scale(0.18));
            let cand = NearbyCarTrunk { vehicle: veh, vpos, prompt_pos, is_personal, dist_rear };
            if best.is_none_or(|b| cand.dist_rear < b.dist_rear) {
                best = Some(cand);
            }
        }
    });

    let cand = best?;

    let now = ms();
    if let Ok(mut tr) = TRACKER.lock() {
        if tr.last_checked_veh == cand.vehicle {
            let dt_ms = now.saturating_sub(tr.last_veh_ms);
            if dt_ms >= 100 {
                let speed = cand.vpos.dist(tr.last_veh_pos) / (dt_ms as f32 * 0.001);
                tr.veh_moving = speed > MAX_VEH_SPEED_MPS;
                tr.last_veh_pos = cand.vpos;
                tr.last_veh_ms = now;
            }
        } else {
            tr.last_checked_veh = cand.vehicle;
            tr.last_veh_pos = cand.vpos;
            tr.last_veh_ms = now;
            tr.veh_moving = false;
        }
        if tr.veh_moving {
            return None;
        }
    }

    Some(cand)
}
