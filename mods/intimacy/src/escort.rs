use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::furniture::{self, FurnitureTarget};
use crate::furniture_catalog::FurnitureKind;
use crate::math::Vec3;
use crate::native_ui::KitchenChoice;
use crate::pack::StripLevel;
use crate::rva::{
    ANIM_FLAG_EXTRACT_INITIAL_OFFSET, ANIM_FLAG_LOOPING, ANIM_FLAG_NOT_INTERRUPTABLE, ANIM_FLAG_OVERRIDE_PHYSICS,
    ANIM_FLAG_USE_KINEMATIC_PHYSICS, DEFAULT_NAVMESH_FINAL_HEADING, DRIVING_MODE_TAXI, LiveCashSnapshot, PinnedPedModelReq,
    TASK_ID_CONTROL_MOVEMENT, TASK_ID_ENTER_VEHICLE, TASK_ID_SCRIPTED_ANIM, TASK_ID_TURN_TO_FACE_ENTITY,
    TASK_ID_VEHICLE_DRIVE_TO_COORD, WORLD_PROBE_FLAGS_MAP, WORLD_PROBE_FLAGS_MAP_AND_PROPS, add_native_blip_modifier_locked,
    add_player_cash_locked, clear_native_blip_route_locked, clear_native_objective_text, clear_ped_tasks_immediately_real_locked,
    clear_ped_tasks_primary_locked, clear_ped_tasks_real_locked, clip_initial_mover_pos_locked,
    configure_escort_client_ped_locked, create_native_blip_at_coords_locked, default_model_look, does_anim_dict_exist_locked,
    entity_basis_and_pos, entity_bone_world_pos, entity_handle, entity_is_visible, entity_model_key64_and_aabb, entity_world_pos,
    entity_yaw, find_model_look_by_outfit, find_vehicle_front_occupants, for_each_live_building, for_each_live_object,
    for_each_live_ped, for_each_live_vehicle, gameplay_cam_frame, get_anim_clip_locked, get_interior_at_coords,
    get_script_task_status_locked, has_anim_dict_loaded_locked, has_current_script_handler_locked, has_look_loaded,
    is_cellphone_active, is_first_person_view_active, is_lucia_ped, is_ped_dead_or_dying, is_ped_in_group_of_locked, is_ped_live,
    is_ped_male_human, is_ped_task_active, is_script_task_active_locked, is_vehicle_live, local_player_ped, ped_current_vehicle,
    ped_gender_debug, play_text_alert_sound, probe_world_ray, refresh_native_hud_cash_locked, remove_native_blip_locked,
    remove_ped_from_group_locked, request_anim_dict_locked, script_cam_configure_locked, script_cam_create_locked,
    script_cam_destroy_locked, script_cam_exists_locked, script_cam_render_locked, script_cam_set_active_locked,
    set_entity_coords_locked, set_group_formation_locked, set_group_separation_range_locked, set_native_blip_coords_locked,
    set_native_blip_route_locked, set_native_gps_blip_locked, set_native_objective_text, set_ped_as_group_member_locked,
    set_ped_config_flag_locked, set_ped_into_vehicle_locked, set_ped_never_leaves_group_locked, set_ped_passenger_opt_locked,
    set_vehicle_exclusive_driver_locked, set_vehicle_individual_door_lock_locked, set_vehicle_lock_flag_locked,
    snapshot_player_cash_locked, spawn_world_ped_stock_locked, stop_anim_task_locked, task_enter_vehicle_locked,
    task_follow_nav_mesh_to_coord_locked, task_leave_vehicle_locked, task_scripted_anim_at_origin_locked,
    task_scripted_anim_locked, task_turn_ped_to_face_entity_locked, task_vehicle_drive_to_coord_taxi_locked,
    task_vehicle_drive_wander_locked, task_vehicle_park_locked, task_wander_standard_locked, unlock_vehicle_doors_locked,
    vehicle_door_lock_state, vehicle_num_seats,
};
use crate::undress::{self, MaleNudeProfile};
use bbc_runtime::hash::joaat;

const RATE_KEEP_OUTFIT_USD: u32 = 200;
const RATE_NAKED_USD: u32 = 350;

const BLIP_STYLE_OBJECTIVE: u32 = 0x1857_A152;
const BLIP_MODIFIER_GPS_WAYPOINT: u32 = 0x17A6_64B2;

#[derive(Clone, Copy)]
struct StreetClientArchetype {
    name: &'static str,
    model_key: u64,
    outfit_id: u32,
    nude_profile: MaleNudeProfile,
}

const STREET_CLIENT_ROSTER: &[StreetClientArchetype] = &[
    StreetClientArchetype {
        name: "Mateo",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: 0x78E3_6BA3,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Devon",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x1F9D_7095,
        nude_profile: MaleNudeProfile::deep_brown(),
    },
    StreetClientArchetype {
        name: "Luke",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: 0xF5A1_57D8,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Rafa",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0xA2A7_F6AC,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Nico",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: 0xA3C1_5B42,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Tariq",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x7C45_A9E8,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
];

const PED_STANDING_HALF_HEIGHT: f32 = 0.965;
const POLE_EXIT_STANDOFF_M: f32 = 0.72;
const POLE_PROMPT_MAX_DIST_M: f32 = 1.95;

const APT_LOUNGE_POLE_TIDY_KEY: u64 = 0x3224_D252_8650_0794;
const APT_LOUNGE_POLE_KEY: u64 = 0x3A92_0115_7BB4_83B5;

const STRIPPER_POLE_KEYS: &[u64] =
    &[0x3224_D252_8650_0794, 0x3A92_0115_7BB4_83B5, 0xCCDB_E5B7_CA57_D115, 0x643F_6283_3B9F_C25D, 0xDADD_9F56_1770_556B];

#[derive(Clone, Copy)]
struct NativeDanceMove {
    label: &'static str,
    dict: &'static str,
    dict_hash_override: u32,
    clip: &'static str,
    looping: bool,
    scene_pole_local: Option<[f32; 3]>,
    grip_right: f32,
    grip_fwd: f32,
    base_z_offset: f32,
}

impl NativeDanceMove {
    #[inline]
    fn resolved_dict_hash(self) -> u32 {
        if self.dict_hash_override != 0 { self.dict_hash_override } else { joaat(self.dict) }
    }
}

const POLE_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Pole Pose B (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.36,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Lucia Pole Practice",
        dict: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
        dict_hash_override: 0,
        clip: "pole_dance_practice_lucia",
        looping: true,
        scene_pole_local: Some([-0.863, 2.846, -1.753]),
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose B (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.01,
        grip_fwd: 0.33,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CCW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b",
        dict_hash_override: 0,
        clip: "low_b_pole_main_trans_low_d_pole_ccw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.05,
        grip_fwd: -0.06,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin 180 (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_180_long_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Delights Pole Spin",
        dict: "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
        dict_hash_override: 0,
        clip: "cc_idle_00_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.09,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (High)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
        dict_hash_override: 0,
        clip: "high_c_pole_main_trans_high_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose C (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip: "c_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.10,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low D)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
        dict_hash_override: 0,
        clip: "low_d_pole_main_trans_low_a_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Twerk (Front)",
        dict: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.38,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.07,
        base_z_offset: 0.0,
    },
];

const TWERK_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Standing Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_standing_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Hands-on-Ground Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_hands_on_ground_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style A)",
        dict: "ambient@scenarios@stand@dance@twerk@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style B)",
        dict: "ambient@scenarios@stand@dance@twerk@female_b@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
];

const SECLUDED_SPOTS: &[(&str, [f32; 3])] = &[
    ("Vice Beach Quiet Pull-Off", [1855.0, 1410.0, 3.2]),
    ("Ocean View Back Lot", [1760.0, 980.0, 3.5]),
    ("Key Lento Cove Pull-Off", [-2260.0, -5450.0, 4.2]),
    ("Keys Causeway Overlook", [-1940.0, -5210.0, 4.0]),
    ("Port Gellhorn Motel Back Lot", [-2815.0, 560.0, 4.0]),
    ("Port Gellhorn Dock Yard", [-3050.0, 420.0, 3.6]),
    ("Bayside Marina Lot", [420.0, 1180.0, 2.8]),
    ("South Beach Alley", [1620.0, 240.0, 3.4]),
    ("Starlet Motel Parking", [-5280.0, 3390.0, 65.0]),
    ("Ambrosia Industrial Lot", [-3140.0, -6480.0, 3.5]),
];

#[derive(Clone, Copy, Debug)]
struct StripperPoleTarget {
    entity: usize,
    key64: u64,
    is_building: bool,
    world_pos: Vec3,
    raw_pos: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
    floor_z: f32,
    dist_2d: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DanceMode {
    None,
    Pole {
        pole_pos: Vec3,
        floor_z: f32,
        stand_pos: Vec3,
        stand_yaw: f32,
        nudge_pos: Vec3,
        nudge_yaw: f32,
        exit_pos: Vec3,
        exit_yaw: f32,
        locked_ped: usize,
        started_ms: u64,
    },
    StreetTwerk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoloOutfitStage {
    Clothed,
    TopOff,
    FullNude,
}

struct TwerkNotice {
    min_delay_ms: u64,
    chance_pct: u32,
    parked_delay_ms: u64,
}

impl SoloOutfitStage {
    fn twerk_notice(self) -> TwerkNotice {
        match self {
            Self::Clothed => TwerkNotice { min_delay_ms: 6_500, chance_pct: 12, parked_delay_ms: 18_000 },
            Self::TopOff => TwerkNotice { min_delay_ms: 4_000, chance_pct: 28, parked_delay_ms: 12_000 },
            Self::FullNude => TwerkNotice { min_delay_ms: 2_000, chance_pct: 45, parked_delay_ms: 8_000 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrafficScan {
    PassingOnly,
    PassingThenParked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SolicitPhase {
    Idle,
    Soliciting,
    SpawningClient,
    ClientApproaching,
    ClientWalkingToPlayer,
    ClientWaiting,
    Negotiating,
    FollowToCar,
    DrivingToSpot,
    Parking,
    AtSecludedSpot,
    InScene,
    PayoutAndDismiss,
}

#[derive(Clone, Copy, Debug)]
struct AnimRequest {
    dict_hash: u32,
    clip_hash: u32,
    label: &'static str,
    dict_name: &'static str,
    clip_name: &'static str,
    looping: bool,
    requested_ms: u64,
    dispatched_ms: u64,
    dict_requested: bool,
    dict_loaded: bool,
    dispatched: bool,
    attempts_remaining: usize,
}

#[derive(Clone, Copy, Debug)]
struct PendingEscortCashVerify {
    before: LiveCashSnapshot,
    added_usd: u32,
    op_id: u32,
    verify_at_ms: u64,
}

struct EscortState {
    nearby_pole: Option<StripperPoleTarget>,
    snapped_stage_poles: Vec<(Vec3, f32, f32)>,
    last_pole_scan_ms: u64,
    last_logged_pole_sig: (usize, u64),

    dance_mode: DanceMode,
    move_idx: usize,
    anim_req: Option<AnimRequest>,
    active_anim: Option<(u32, u32)>,
    pending_stop_anim: Option<(u32, u32)>,
    pending_pole_exit: Option<(Vec3, Vec3, f32)>,
    pending_pole_renudge_at_ms: u64,
    pole_ground_next_ms: u64,
    pole_ground_samples_left: u8,
    pole_cam_id: i32,
    pole_cam_rendering: bool,
    pole_cam_initialized: bool,
    pole_cam_yaw: f32,
    pole_cam_pitch: f32,
    pole_cam_dist: f32,
    pole_cam_fov: f32,
    pole_cam_smooth_focus: Vec3,
    pole_cam_smooth_dist: f32,
    pole_cam_ceiling_z: f32,
    pole_cam_wall_dist: f32,
    pole_cam_last_probe_ms: u64,
    pole_cam_delta_yaw: f32,
    pole_cam_delta_pitch: f32,
    pole_cam_delta_dist: f32,
    solo_outfit: SoloOutfitStage,
    pending_clear_player_tasks: bool,
    pending_clear_force_idle: bool,

    solicit: SolicitPhase,
    client_ped: usize,
    client_veh: usize,
    client_configured: bool,
    client_exited_car_cmd_sent: bool,
    taxi_ride_flags_applied: bool,
    driver_door_locked: bool,
    client_enter_task_active: bool,
    player_enter_task_active: bool,
    pending_clear_player_ride_flags: bool,
    pending_player_board_car: bool,
    client_entered_phase_ms: u64,
    last_traffic_scan_ms: u64,
    notice_roll_counter: u64,
    last_scan_log_ms: u64,
    last_drive_cmd_ms: u64,
    spawn_roster_idx: usize,
    spawn_target_veh: usize,
    spawn_model_req: Option<Box<PinnedPedModelReq>>,
    spawn_look_checked: bool,
    spawn_look12: Option<[u8; 12]>,
    spawn_look_wait_ms: u64,
    pending_release_model_req: bool,
    pullup_pos: Vec3,
    walk_target_pos: Vec3,
    walk_target_yaw: f32,
    secluded_spot: Vec3,
    secluded_spot_name: &'static str,
    agreed_rate_usd: u32,
    agreed_naked: bool,
    park_early_requested: bool,
    car_still_since_ms: u64,
    both_seated_since_ms: u64,
    player_out_of_car_since_ms: u64,
    last_car_pos: Vec3,
    last_car_check_ms: u64,
    spot_walked_out: bool,
    spot_primary_target: Option<FurnitureTarget>,
    spot_secondary_target: Option<FurnitureTarget>,
    last_spot_group_check_ms: u64,
    pending_launch_scene: Option<Option<FurnitureTarget>>,
    pending_payout_usd: u32,
    pending_cash_verify: Option<PendingEscortCashVerify>,
    pending_dismiss_client: Option<(usize, usize)>,
    declined_vehs: Vec<(usize, u64)>,
    ambient: crate::ambient::Schedule,
    ambient_declined_peds: crate::flirt::CooldownList,
    pending_walk_up: Option<crate::ambient::Candidate>,
    walk_up_handle: Option<u32>,
    walk_up_launch_ready: bool,

    blip_handle: i32,
    blip_wants_route: bool,
    desired_blip_pos: Option<(Vec3, &'static str, bool)>,
    last_blip_update_ms: u64,
    desired_objective: Option<String>,
    last_objective_sent: String,
    last_objective_ms: u64,

    prompt_primary: Option<&'static str>,
    prompt_secondary: Option<&'static str>,
    prompt_cancel: Option<&'static str>,
    prompts_dirty: bool,
    was_club_owned: bool,
}

impl EscortState {
    fn start_soliciting(&mut self, now: u64) {
        self.solicit = SolicitPhase::Soliciting;
        self.client_entered_phase_ms = now;
        self.last_traffic_scan_ms = now;
    }

    fn traffic_scan(&mut self, now: u64, roll: impl FnOnce(u64) -> u32) -> Option<TrafficScan> {
        if now.saturating_sub(self.last_traffic_scan_ms) < 600 {
            return None;
        }
        self.last_traffic_scan_ms = now;
        let elapsed = now.saturating_sub(self.client_entered_phase_ms);
        let notice = self.solo_outfit.twerk_notice();
        if elapsed < notice.min_delay_ms {
            return None;
        }
        self.notice_roll_counter = self.notice_roll_counter.wrapping_add(1);
        if roll(self.notice_roll_counter) >= notice.chance_pct {
            return None;
        }
        Some(if elapsed >= notice.parked_delay_ms { TrafficScan::PassingThenParked } else { TrafficScan::PassingOnly })
    }

    const fn new() -> Self {
        Self {
            nearby_pole: None,
            snapped_stage_poles: Vec::new(),
            last_pole_scan_ms: 0,
            last_logged_pole_sig: (0, 0),
            dance_mode: DanceMode::None,
            move_idx: 0,
            anim_req: None,
            active_anim: None,
            pending_stop_anim: None,
            pending_pole_exit: None,
            pending_pole_renudge_at_ms: 0,
            pole_ground_next_ms: 0,
            pole_ground_samples_left: 0,
            pole_cam_id: -1,
            pole_cam_rendering: false,
            pole_cam_initialized: false,
            pole_cam_yaw: 0.0,
            pole_cam_pitch: 0.08,
            pole_cam_dist: 1.80,
            pole_cam_fov: 45.0,
            pole_cam_smooth_focus: Vec3::ZERO,
            pole_cam_smooth_dist: 1.80,
            pole_cam_ceiling_z: 0.0,
            pole_cam_wall_dist: 1.80,
            pole_cam_last_probe_ms: 0,
            pole_cam_delta_yaw: 0.0,
            pole_cam_delta_pitch: 0.0,
            pole_cam_delta_dist: 0.0,
            solo_outfit: SoloOutfitStage::Clothed,
            pending_clear_player_tasks: false,
            pending_clear_force_idle: false,
            solicit: SolicitPhase::Idle,
            client_ped: 0,
            client_veh: 0,
            client_configured: false,
            client_exited_car_cmd_sent: false,
            taxi_ride_flags_applied: false,
            driver_door_locked: false,
            client_enter_task_active: false,
            player_enter_task_active: false,
            pending_clear_player_ride_flags: false,
            pending_player_board_car: false,
            client_entered_phase_ms: 0,
            last_traffic_scan_ms: 0,
            notice_roll_counter: 0,
            last_scan_log_ms: 0,
            last_drive_cmd_ms: 0,
            spawn_roster_idx: 0,
            spawn_target_veh: 0,
            spawn_model_req: None,
            spawn_look_checked: false,
            spawn_look12: None,
            spawn_look_wait_ms: 0,
            pending_release_model_req: false,
            pullup_pos: Vec3::ZERO,
            walk_target_pos: Vec3::ZERO,
            walk_target_yaw: 0.0,
            secluded_spot: Vec3::ZERO,
            secluded_spot_name: "",
            agreed_rate_usd: RATE_KEEP_OUTFIT_USD,
            agreed_naked: false,
            park_early_requested: false,
            car_still_since_ms: 0,
            both_seated_since_ms: 0,
            player_out_of_car_since_ms: 0,
            last_car_pos: Vec3::ZERO,
            last_car_check_ms: 0,
            spot_walked_out: false,
            spot_primary_target: None,
            spot_secondary_target: None,
            last_spot_group_check_ms: 0,
            pending_launch_scene: None,
            pending_payout_usd: 0,
            pending_cash_verify: None,
            pending_dismiss_client: None,
            declined_vehs: Vec::new(),
            ambient: crate::ambient::Schedule::new(),
            ambient_declined_peds: crate::flirt::CooldownList::new(),
            pending_walk_up: None,
            walk_up_handle: None,
            walk_up_launch_ready: false,
            blip_handle: 0,
            blip_wants_route: false,
            desired_blip_pos: None,
            last_blip_update_ms: 0,
            desired_objective: None,
            last_objective_sent: String::new(),
            last_objective_ms: 0,
            prompt_primary: None,
            prompt_secondary: None,
            prompt_cancel: None,
            prompts_dirty: false,
            was_club_owned: false,
        }
    }
}

static STATE: Mutex<EscortState> = Mutex::new(EscortState::new());
static ENABLED: AtomicBool = AtomicBool::new(true);
static SOLICIT_ENABLED: AtomicBool = AtomicBool::new(true);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static HAS_TID0_WORK: AtomicBool = AtomicBool::new(false);
static DANCE_OR_SOLICIT_ACTIVE: AtomicBool = AtomicBool::new(false);
static NEAR_POLE_FAST: AtomicBool = AtomicBool::new(false);
static POLE_CAM_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn has_tid0_work() -> bool {
    HAS_TID0_WORK.load(Ordering::Acquire)
}

pub fn is_active_dance_or_solicit_fast() -> bool {
    DANCE_OR_SOLICIT_ACTIVE.load(Ordering::Acquire)
}

pub fn is_near_pole_fast() -> bool {
    NEAR_POLE_FAST.load(Ordering::Acquire)
}

fn sync_active_atomic(st: &EscortState) {
    DANCE_OR_SOLICIT_ACTIVE.store(st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle, Ordering::Release);
}

fn sync_tid0_work_atomic(st: &EscortState) {
    let has_t0 = st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
        || st.anim_req.is_some_and(|r| !r.dispatched && r.dict_loaded);
    HAS_TID0_WORK.store(has_t0, Ordering::Release);
}

pub fn is_pole_cam_active() -> bool {
    POLE_CAM_ACTIVE.load(Ordering::Acquire)
}

pub fn adjust_pole_cam_orbit(dyaw: f32, dpitch: f32, ddist: f32) {
    if !POLE_CAM_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    if let Ok(mut st) = STATE.try_lock() {
        if dyaw.is_finite() {
            st.pole_cam_delta_yaw += dyaw;
        }
        if dpitch.is_finite() {
            st.pole_cam_delta_pitch += dpitch;
        }
        if ddist.is_finite() {
            st.pole_cam_delta_dist += ddist;
        }
    }
}

fn compute_pole_script_cam_pose(focus: Vec3, floor_z: f32, ceiling_z: f32, yaw: f32, pitch: f32, safe_dist: f32) -> Vec3 {
    let dist = safe_dist.clamp(1.15, 2.45);
    let min_z = floor_z + 0.45;
    let max_z = (ceiling_z - 0.30).max(floor_z + 1.15);
    let raw_z = focus.z + pitch.sin() * dist;
    let cam_z = raw_z.clamp(min_z, max_z);
    let dz = cam_z - focus.z;
    let horiz_dist = (dist * dist - dz * dz).max(1.05 * 1.05).sqrt().min(dist);
    Vec3::new(focus.x + yaw.sin() * horiz_dist, focus.y + yaw.cos() * horiz_dist, cam_z)
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("switch off");
    }
}

pub fn solicit_enabled() -> bool {
    SOLICIT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_solicit_enabled(on: bool) {
    SOLICIT_ENABLED.store(on, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

#[inline]
fn is_catalog_stripper_pole(key64: u64) -> bool {
    key64 != 0 && STRIPPER_POLE_KEYS.contains(&key64)
}

#[inline]
fn is_geometric_indoor_pole(bb_min: Vec3, bb_max: Vec3, up_z: f32) -> bool {
    if up_z < 0.96 {
        return false;
    }
    let sx = bb_max.x - bb_min.x;
    let sy = bb_max.y - bb_min.y;
    let sz = bb_max.z - bb_min.z;
    if !(0.03..=0.55).contains(&sx) || !(0.03..=0.55).contains(&sy) {
        return false;
    }
    let aspect = sx / sy.max(0.001);
    if !(0.50..=2.00).contains(&aspect) {
        return false;
    }
    (2.00..=9.50).contains(&sz)
}

#[inline]
fn pole_local_cylinder_center(key64: u64, bb_min: Vec3, bb_max: Vec3) -> Vec3 {
    if key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY {
        return Vec3::new(0.1163, 0.2332, 0.0066);
    }
    Vec3::new(0.5 * (bb_min.x + bb_max.x), 0.5 * (bb_min.y + bb_max.y), 0.5 * (bb_min.z + bb_max.z))
}

#[cfg(test)]
pub(crate) fn compute_pole_ground_z_adjustment(
    floor_z: f32,
    toe_min_z: Option<f32>,
    foot_min_z: Option<f32>,
    hand_min_z: Option<f32>,
) -> f32 {
    let mut sole_est = f32::MAX;
    if let Some(z) = toe_min_z {
        sole_est = sole_est.min(z - 0.035);
    }
    if let Some(z) = foot_min_z {
        sole_est = sole_est.min(z - 0.095);
    }
    if let Some(z) = hand_min_z {
        sole_est = sole_est.min(z - 0.045);
    }
    if !sole_est.is_finite() || sole_est > 1e8 {
        return 0.0;
    }
    let clearance = sole_est - floor_z;
    if clearance > 0.035 && clearance <= 0.65 {
        -clearance.clamp(0.0, 0.55)
    } else if clearance < -0.035 && clearance >= -0.45 {
        (-clearance).clamp(0.0, 0.35)
    } else {
        0.0
    }
}

#[inline]
fn normalize_yaw_rad(mut yaw: f32) -> f32 {
    while yaw > std::f32::consts::PI {
        yaw -= std::f32::consts::TAU;
    }
    while yaw < -std::f32::consts::PI {
        yaw += std::f32::consts::TAU;
    }
    yaw
}

pub(crate) fn select_open_pole_yaw(preferred_yaw: f32, mut is_open: impl FnMut(f32) -> bool) -> f32 {
    const OFFSETS_DEG: &[f32] =
        &[0.0, 15.0, -15.0, 30.0, -30.0, 45.0, -45.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0, 150.0, -150.0, 180.0];
    for &deg in OFFSETS_DEG {
        let cand = normalize_yaw_rad(preferred_yaw + deg.to_radians());
        if is_open(cand) {
            return cand;
        }
    }
    normalize_yaw_rad(preferred_yaw)
}

fn compute_native_pole_origin(
    pole_pos: Vec3,
    floor_z: f32,
    eff_yaw: f32,
    nudge_pos: Vec3,
    clip_init_mover: Option<Vec3>,
    mv: NativeDanceMove,
) -> (Vec3, f32, bool) {
    if let Some(m) = clip_init_mover {
        if let Some([px, py, pz]) = mv.scene_pole_local {
            let rel_x = m.x - px;
            let rel_y = m.y - py;
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let scene_yaw_rad = if rel_x.hypot(rel_y) > 0.02 {
                normalize_yaw_rad(desired_away_ang - rel_y.atan2(rel_x))
            } else {
                normalize_yaw_rad(eff_yaw)
            };
            let (sy, cy) = scene_yaw_rad.sin_cos();
            let rx = cy * px - sy * py;
            let ry = sy * px + cy * py;
            return (
                Vec3::new(pole_pos.x - rx + nudge_pos.x, pole_pos.y - ry + nudge_pos.y, floor_z - pz + nudge_pos.z),
                scene_yaw_rad,
                true,
            );
        }
        let xy = m.x.hypot(m.y);
        if xy > 0.02 && xy <= 0.85 {
            let origin_z = if m.z >= 0.45 { floor_z } else { floor_z + PED_STANDING_HALF_HEIGHT };
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let clip_ang = m.y.atan2(m.x);
            let scene_yaw_rad = normalize_yaw_rad(desired_away_ang - clip_ang);
            return (Vec3::new(pole_pos.x + nudge_pos.x, pole_pos.y + nudge_pos.y, origin_z + nudge_pos.z), scene_yaw_rad, true);
        }
    }
    let anchor =
        compute_pole_move_anchor(pole_pos, floor_z, eff_yaw, mv.grip_right, mv.grip_fwd, mv.base_z_offset).add(nudge_pos);
    (anchor, normalize_yaw_rad(eff_yaw), false)
}

#[inline]
fn compute_pole_move_anchor(
    pole_center: Vec3,
    floor_z: f32,
    yaw: f32,
    grip_right: f32,
    grip_fwd: f32,
    base_z_offset: f32,
) -> Vec3 {
    let (sy, cy) = yaw.sin_cos();
    let fx = -sy;
    let fy = cy;
    let rx = cy;
    let ry = sy;
    Vec3::new(
        pole_center.x - rx * grip_right - fx * grip_fwd,
        pole_center.y - ry * grip_right - fy * grip_fwd,
        floor_z + PED_STANDING_HALF_HEIGHT + base_z_offset,
    )
}

#[inline]
fn compute_pole_transforms_with_yaw(
    pole_center: Vec3,
    floor_z: f32,
    stand_yaw: f32,
    mv: NativeDanceMove,
    exit_standoff: f32,
) -> (Vec3, f32, Vec3, f32) {
    let (sy, cy) = stand_yaw.sin_cos();
    let anchor = compute_pole_move_anchor(pole_center, floor_z, stand_yaw, mv.grip_right, mv.grip_fwd, mv.base_z_offset);
    let exit_pos =
        Vec3::new(pole_center.x + sy * exit_standoff, pole_center.y - cy * exit_standoff, floor_z + PED_STANDING_HALF_HEIGHT);
    (anchor, stand_yaw, exit_pos, stand_yaw)
}

#[cfg(test)]
fn compute_pole_transforms(pole_center: Vec3, floor_z: f32, player_pos: Vec3, mv: NativeDanceMove) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let to_pole = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_pole.x).atan2(to_pole.y);
    compute_pole_transforms_with_yaw(pole_center, floor_z, yaw, mv, POLE_EXIT_STANDOFF_M)
}

pub(crate) fn select_flat_pole_floor_z(player_floor_z: f32, candidate_hits: &[f32]) -> f32 {
    let mut min_valid = f32::INFINITY;
    let mut valid = [0.0f32; 8];
    let mut count = 0usize;
    for &z in candidate_hits {
        if z.is_finite() && z <= player_floor_z + 0.12 && z >= player_floor_z - 0.22 {
            if count < valid.len() {
                valid[count] = z;
                count += 1;
            }
            if z < min_valid {
                min_valid = z;
            }
        }
    }
    if count == 0 {
        return player_floor_z;
    }
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &valid[..count] {
        if (z - min_valid) <= 0.04 {
            sum += z;
            n += 1;
        }
    }
    (sum / (n.max(1) as f32)).clamp(player_floor_z - 0.15, player_floor_z + 0.12)
}

fn is_pole_yaw_open_on_deck(pole_center: Vec3, floor_z: f32, yaw: f32, check_low_furniture: bool) -> bool {
    let (sy, cy) = yaw.sin_cos();
    let back_x = sy;
    let back_y = -cy;
    let sx = pole_center.x + back_x * 0.48;
    let sy_p = pole_center.y + back_y * 0.48;
    let Some(hit) =
        probe_world_ray(Vec3::new(sx, sy_p, floor_z + 0.85), Vec3::new(sx, sy_p, floor_z - 0.85), WORLD_PROBE_FLAGS_MAP)
    else {
        return false;
    };
    if (hit.z - floor_z).abs() > 0.14 {
        return false;
    }
    let clear_start = Vec3::new(pole_center.x + back_x * 0.12, pole_center.y + back_y * 0.12, floor_z + 1.05);
    let clear_end = Vec3::new(pole_center.x + back_x * 0.65, pole_center.y + back_y * 0.65, floor_z + 1.05);
    if probe_world_ray(clear_start, clear_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
        return false;
    }
    if check_low_furniture {
        let low_start = Vec3::new(pole_center.x + back_x * 0.14, pole_center.y + back_y * 0.14, floor_z + 0.42);
        let low_end = Vec3::new(pole_center.x + back_x * 0.68, pole_center.y + back_y * 0.68, floor_z + 0.42);
        if probe_world_ray(low_start, low_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
            return false;
        }
    }
    true
}

fn compute_pole_transforms_live(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let preferred_yaw = away.x.atan2(-away.y);
    let mut any_full_open = false;
    let stand_yaw_full = select_open_pole_yaw(preferred_yaw, |y| {
        let ok = is_pole_yaw_open_on_deck(pole_center, floor_z, y, true);
        if ok {
            any_full_open = true;
        }
        ok
    });
    let stand_yaw = if any_full_open {
        stand_yaw_full
    } else {
        select_open_pole_yaw(preferred_yaw, |y| is_pole_yaw_open_on_deck(pole_center, floor_z, y, false))
    };
    let (sy, cy) = stand_yaw.sin_cos();
    let ex_full_x = pole_center.x + sy * POLE_EXIT_STANDOFF_M;
    let ex_full_y = pole_center.y - cy * POLE_EXIT_STANDOFF_M;
    let full_exit_ok = probe_world_ray(
        Vec3::new(ex_full_x, ex_full_y, floor_z + 0.85),
        Vec3::new(ex_full_x, ex_full_y, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    )
    .is_some_and(|h| (h.z - floor_z).abs() <= 0.18);
    let exit_standoff = if full_exit_ok { POLE_EXIT_STANDOFF_M } else { 0.50 };
    compute_pole_transforms_with_yaw(pole_center, floor_z, stand_yaw, mv, exit_standoff)
}

fn count_ambient_peds_near(pt: Vec3, radius_m: f32) -> usize {
    let skip = local_player_ped().unwrap_or(0);
    let mut count = 0usize;
    for_each_live_ped(skip, |ped, pos, _| {
        if !is_ped_dead_or_dying(ped) && pos.dist_2d(pt) <= radius_m {
            count += 1;
        }
    });
    count
}

fn pick_secluded_spot(origin: Vec3, veh_fwd: Vec3) -> (&'static str, Vec3) {
    let mut best: Option<(&'static str, Vec3, f32)> = None;
    for &(name, raw) in SECLUDED_SPOTS {
        let pt = Vec3::new(raw[0], raw[1], raw[2]);
        let d = origin.dist_2d(pt);
        if !(100.0..=650.0).contains(&d) {
            continue;
        }
        let peds = count_ambient_peds_near(pt, 45.0);
        let score = (d - 240.0).abs() + (peds as f32) * 140.0;
        if best.map_or(true, |b| score < b.2) {
            best = Some((name, pt, score));
        }
    }
    if let Some((name, pt, _)) = best {
        let z = probe_world_ray(Vec3::new(pt.x, pt.y, pt.z + 25.0), Vec3::new(pt.x, pt.y, pt.z - 25.0), WORLD_PROBE_FLAGS_MAP)
            .map(|h| h.z)
            .unwrap_or(pt.z);
        return (name, Vec3::new(pt.x, pt.y, z));
    }

    let base_yaw = (-veh_fwd.x).atan2(veh_fwd.y);
    let mut best_dyn: Option<(Vec3, f32)> = None;
    for &(d_yaw, dist) in &[
        (0.40f32, 235.0f32),
        (-0.40, 235.0),
        (0.90, 215.0),
        (-0.90, 215.0),
        (1.45, 225.0),
        (-1.45, 225.0),
        (0.0, 260.0),
        (std::f32::consts::PI, 220.0),
    ] {
        let y = base_yaw + d_yaw;
        let cand_x = origin.x - y.sin() * dist;
        let cand_y = origin.y + y.cos() * dist;
        if let Some(hit) = probe_world_ray(
            Vec3::new(cand_x, cand_y, origin.z + 40.0),
            Vec3::new(cand_x, cand_y, origin.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if hit.z > 1.2 && (hit.z - origin.z).abs() < 28.0 {
                let peds = count_ambient_peds_near(hit, 45.0);
                let score = (peds as f32) * 140.0 + (dist - 230.0).abs() + d_yaw.abs() * 15.0;
                if best_dyn.map_or(true, |b| score < b.1) {
                    best_dyn = Some((hit, score));
                }
            }
        }
    }
    if let Some((hit, _)) = best_dyn {
        return ("Quiet Side Street", hit);
    }
    ("Quiet Spot", Vec3::new(origin.x - base_yaw.sin() * 210.0, origin.y + base_yaw.cos() * 210.0, origin.z))
}

fn probe_stage_deck_floor_z(cx: f32, cy: f32, ref_ped_z: f32) -> Option<f32> {
    let mut hits = [0.0f32; 4];
    let mut count = 0usize;
    let ray_top = ref_ped_z + 0.70;
    let ray_bot = ref_ped_z - 2.20;
    let max_valid_z = ref_ped_z + 0.55;
    for &(ox, oy) in &[(0.35f32, 0.0f32), (-0.35, 0.0), (0.0, 0.35), (0.0, -0.35)] {
        if let Some(h) =
            probe_world_ray(Vec3::new(cx + ox, cy + oy, ray_top), Vec3::new(cx + ox, cy + oy, ray_bot), WORLD_PROBE_FLAGS_MAP)
        {
            if h.z <= max_valid_z {
                hits[count] = h.z;
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    let max_z = hits[..count].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &hits[..count] {
        if (max_z - z) <= 0.10 {
            sum += z;
            n += 1;
        }
    }
    Some(sum / (n.max(1) as f32))
}

fn probe_physical_stage_brass_pole(origin: Vec3, scan_floor_z: f32) -> Option<(Vec3, f32, f32, f32)> {
    const N_DIRS: usize = 36;
    const MAX_SCAN_M: f32 = 2.15;
    let z_low = scan_floor_z + 0.70;
    let z_mid = scan_floor_z + 1.30;
    let z_high = scan_floor_z + 1.85;

    let mut best: Option<(Vec3, f32, f32, f32)> = None;
    for i in 0..N_DIRS {
        let ang = (i as f32) * (std::f32::consts::TAU / N_DIRS as f32);
        let dir_x = ang.cos();
        let dir_y = ang.sin();
        let perp_x = -dir_y;
        let perp_y = dir_x;

        let s_mid = Vec3::new(origin.x, origin.y, z_mid);
        let e_mid = Vec3::new(origin.x + dir_x * MAX_SCAN_M, origin.y + dir_y * MAX_SCAN_M, z_mid);
        let Some(hit_mid) = probe_world_ray(s_mid, e_mid, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_mid = ((hit_mid.x - origin.x).powi(2) + (hit_mid.y - origin.y).powi(2)).sqrt();
        if !(0.12..=2.05).contains(&d_mid) {
            continue;
        }
        if best.is_some_and(|(_, _, _, bd)| d_mid >= bd + 0.08) {
            continue;
        }

        let s_lo = Vec3::new(origin.x, origin.y, z_low);
        let e_lo = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_low);
        let Some(hit_lo) = probe_world_ray(s_lo, e_lo, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_lo = ((hit_lo.x - origin.x).powi(2) + (hit_lo.y - origin.y).powi(2)).sqrt();
        if (d_lo - d_mid).abs() > 0.09 {
            continue;
        }

        let s_hi = Vec3::new(origin.x, origin.y, z_high);
        let e_hi = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_high);
        let Some(hit_hi) = probe_world_ray(s_hi, e_hi, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_hi = ((hit_hi.x - origin.x).powi(2) + (hit_hi.y - origin.y).powi(2)).sqrt();
        if (d_hi - d_mid).abs() > 0.09 {
            continue;
        }

        let mut blocked_side = false;
        for side in [-0.11f32, 0.11f32] {
            let sx = origin.x + perp_x * side;
            let sy = origin.y + perp_y * side;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.16), sy + dir_y * (d_mid + 0.16), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if sd <= d_mid + 0.12 {
                    blocked_side = true;
                    break;
                }
            }
        }
        if blocked_side {
            continue;
        }

        let mut t_min = 0.0f32;
        let mut t_max = 0.0f32;
        let mut d_closest = d_mid;
        let mut hit_any = false;
        for step in -7i32..=7i32 {
            let t = (step as f32) * 0.015;
            let sx = origin.x + perp_x * t;
            let sy = origin.y + perp_y * t;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.22), sy + dir_y * (d_mid + 0.22), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if (sd - d_mid).abs() <= 0.10 {
                    if !hit_any {
                        t_min = t;
                        t_max = t;
                        hit_any = true;
                    } else {
                        t_min = t_min.min(t);
                        t_max = t_max.max(t);
                    }
                    d_closest = d_closest.min(sd);
                }
            }
        }
        if !hit_any {
            continue;
        }
        let raw_radius = 0.5 * (t_max - t_min);
        if raw_radius > 0.060 {
            continue;
        }
        let t_mid = 0.5 * (t_min + t_max);
        let radius = raw_radius.clamp(0.022, 0.055);
        let cx = origin.x + dir_x * (d_closest + radius) + perp_x * t_mid;
        let cy = origin.y + dir_y * (d_closest + radius) + perp_y * t_mid;
        let pole_floor_z = probe_stage_deck_floor_z(cx, cy, origin.z).unwrap_or(scan_floor_z);
        let center = Vec3::new(cx, cy, pole_floor_z + 1.40);
        let dist = origin.dist_2d(center);
        if dist <= POLE_PROMPT_MAX_DIST_M && best.is_none_or(|(_, _, _, bd)| dist < bd) {
            best = Some((center, pole_floor_z, radius, dist));
        }
    }
    best
}

fn upsert_snapped_stage_pole(cache: &mut Vec<(Vec3, f32, f32)>, center: Vec3, floor_z: f32, radius: f32) {
    for entry in cache.iter_mut() {
        if entry.0.dist_2d(center) <= 0.60 {
            entry.0 = center;
            entry.1 = floor_z;
            entry.2 = radius;
            return;
        }
    }
    if cache.len() < 12 {
        cache.push((center, floor_z, radius));
    }
}

fn scan_nearby_stripper_pole(player_pos: Vec3, snapped_cache: &mut Vec<(Vec3, f32, f32)>) -> Option<StripperPoleTarget> {
    let indoors = get_interior_at_coords(player_pos) != 0;
    let on_shift = crate::strip_club::is_on_shift();
    if !indoors || !on_shift {
        snapped_cache.clear();
    }
    let mut best: Option<StripperPoleTarget> = None;

    let mut check_entity = |ent: usize, ent_pos: Vec3, is_building: bool| {
        if !entity_is_visible(ent) {
            return;
        }
        let d2 = player_pos.dist_2d(ent_pos);
        if d2 > 3.2 || (ent_pos.z - player_pos.z).abs() > 2.6 {
            return;
        }
        let Some((key64, bb_min, bb_max)) = entity_model_key64_and_aabb(ent) else {
            return;
        };
        let Some((right, fwd, up, raw_pos)) = entity_basis_and_pos(ent) else {
            return;
        };
        let catalog_hit = is_catalog_stripper_pole(key64);
        let geo_hit = !catalog_hit && indoors && is_geometric_indoor_pole(bb_min, bb_max, up.z);
        if !catalog_hit && !geo_hit {
            return;
        }
        let mid = pole_local_cylinder_center(key64, bb_min, bb_max);
        let pole_center = Vec3::new(
            raw_pos.x + right.x * mid.x + fwd.x * mid.y + up.x * mid.z,
            raw_pos.y + right.y * mid.x + fwd.y * mid.y + up.y * mid.z,
            raw_pos.z + right.z * mid.x + fwd.z * mid.y + up.z * mid.z,
        );
        let is_apt_pole = key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY;
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .filter(|&z| (z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() <= 0.35)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
        let floor_z = if is_apt_pole || !on_shift {
            let mut hits = [0.0f32; 5];
            let mut n = 0usize;
            for &(ox, oy) in &[(0.42f32, 0.0f32), (-0.42, 0.0), (0.0, 0.42), (0.0, -0.42)] {
                if let Some(h) = probe_world_ray(
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z + 0.50),
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z - 1.20),
                    WORLD_PROBE_FLAGS_MAP,
                ) {
                    hits[n] = h.z;
                    n += 1;
                }
            }
            hits[n] = player_floor_z;
            n += 1;
            select_flat_pole_floor_z(player_floor_z, &hits[..n])
        } else {
            probe_stage_deck_floor_z(pole_center.x, pole_center.y, player_pos.z).unwrap_or(player_floor_z)
        };
        let center_z_min = raw_pos.z + bb_min.z;
        if geo_hit && (center_z_min - floor_z).abs() > 1.25 {
            return;
        }
        let dist_2d = player_pos.dist_2d(pole_center);
        if dist_2d > POLE_PROMPT_MAX_DIST_M {
            return;
        }
        if best.map_or(true, |b| {
            let b_cat = is_catalog_stripper_pole(b.key64);
            (catalog_hit && !b_cat) || (catalog_hit == b_cat && dist_2d < b.dist_2d)
        }) {
            best = Some(StripperPoleTarget {
                entity: ent,
                key64,
                is_building,
                world_pos: pole_center,
                raw_pos,
                bb_min,
                bb_max,
                floor_z,
                dist_2d,
            });
        }
    };

    for_each_live_object(|obj, pos| check_entity(obj, pos, false));
    for_each_live_building(|bldg, pos| check_entity(bldg, pos, true));

    if best.is_none() && indoors && on_shift {
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);

        if let Some((center, pole_floor_z, radius, _)) = probe_physical_stage_brass_pole(player_pos, player_floor_z) {
            upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
        }

        let captured = crate::strip_club::captured_stage_poles();
        for &seed in &captured {
            if player_pos.dist_2d(seed) > POLE_PROMPT_MAX_DIST_M + 0.65 || (seed.z - player_pos.z).abs() > 1.5 {
                continue;
            }
            if snapped_cache.iter().any(|(c, _, _)| c.dist_2d(seed) <= 0.75) {
                continue;
            }
            let deck_z = probe_stage_deck_floor_z(seed.x, seed.y, seed.z).unwrap_or(seed.z - PED_STANDING_HALF_HEIGHT);
            for &(ox, oy) in &[(0.85f32, 0.0f32), (-0.85, 0.0), (0.0, 0.85), (0.0, -0.85)] {
                let origin = Vec3::new(seed.x + ox, seed.y + oy, deck_z + PED_STANDING_HALF_HEIGHT);
                if let Some((center, pole_floor_z, radius, _)) = probe_physical_stage_brass_pole(origin, deck_z) {
                    if center.dist_2d(seed) <= 0.90 {
                        upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
                        break;
                    }
                }
            }
        }

        for &(center, pole_floor_z, radius) in snapped_cache.iter() {
            let d2 = player_pos.dist_2d(center);
            if d2 > POLE_PROMPT_MAX_DIST_M || (pole_floor_z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() > 1.25 {
                continue;
            }
            if best.map_or(true, |b| d2 < b.dist_2d) {
                best = Some(StripperPoleTarget {
                    entity: 0,
                    key64: 0x57A6_E000_0000_0002,
                    is_building: true,
                    world_pos: center,
                    raw_pos: center,
                    bb_min: Vec3::new(-radius, -radius, -1.40),
                    bb_max: Vec3::new(radius, radius, 1.80),
                    floor_z: pole_floor_z,
                    dist_2d: d2,
                });
            }
        }

        if best.is_none() {
            for pole_pos in captured {
                let d2 = player_pos.dist_2d(pole_pos);
                if d2 > POLE_PROMPT_MAX_DIST_M || (pole_pos.z - player_pos.z).abs() > 1.4 {
                    continue;
                }
                let floor_z = probe_stage_deck_floor_z(pole_pos.x, pole_pos.y, pole_pos.z).unwrap_or(player_floor_z);
                if best.map_or(true, |b| d2 < b.dist_2d) {
                    best = Some(StripperPoleTarget {
                        entity: 0,
                        key64: 0x57A6_E000_0000_0001,
                        is_building: true,
                        world_pos: Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.40),
                        raw_pos: pole_pos,
                        bb_min: Vec3::new(-0.06, -0.06, 0.0),
                        bb_max: Vec3::new(0.06, 0.06, 3.20),
                        floor_z,
                        dist_2d: d2,
                    });
                }
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Default)]
struct TrafficScanStats {
    total: u32,
    in_range: u32,
    size_ok: u32,
    seats_ok: u32,
    has_driver: u32,
    solo_front: u32,
    male_ok: u32,
    sample_reject: Option<(u32, u8, Option<u8>)>,
}

fn scan_passing_male_client(
    player: usize,
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> (Option<(usize, usize, Vec3)>, TrafficScanStats) {
    let mut stats = TrafficScanStats::default();
    let mut best: Option<(usize, usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        stats.total += 1;
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(6.0..=45.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 7.5 {
            return;
        }
        stats.in_range += 1;
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.85 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        if !(1.35..=2.85).contains(&sx) || !(2.50..=6.60).contains(&sy) {
            return;
        }
        stats.size_ok += 1;
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        stats.seats_ok += 1;
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        let Some(driver) = driver_opt else {
            return;
        };
        stats.has_driver += 1;
        if passenger_opt.is_some() {
            return;
        }
        stats.solo_front += 1;
        if driver == player || is_lucia_ped(driver) || !is_ped_live(driver) || is_ped_dead_or_dying(driver) {
            return;
        }
        if !is_ped_male_human(driver) {
            if stats.sample_reject.is_none() {
                stats.sample_reject = ped_gender_debug(driver);
            }
            return;
        }
        stats.male_ok += 1;
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.3) {
            best = Some((driver, veh, vpos, score));
        }
    });
    (best.map(|(d, v, p, _)| (d, v, p)), stats)
}

fn scan_nearby_parked_client_car(player_pos: Vec3, declined: &[(usize, u64)], now_ms: u64) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(10.0..=48.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 6.5 {
            return;
        }
        let Some((_, _, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.90 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        if !(1.45..=2.75).contains(&sx) || !(2.80..=6.20).contains(&sy) {
            return;
        }
        if vehicle_num_seats(veh).unwrap_or(2) < 2 {
            return;
        }
        let (driver_opt, passenger_opt) = find_vehicle_front_occupants(veh);
        if driver_opt.is_some() || passenger_opt.is_some() {
            return;
        }
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.2) {
            best = Some((veh, vpos, score));
        }
    });
    best.map(|(v, p, _)| (v, p))
}

fn accepted_client_phase(walk_up: bool) -> SolicitPhase {
    if walk_up { SolicitPhase::AtSecludedSpot } else { SolicitPhase::FollowToCar }
}

fn walk_up_lost(st: &EscortState) -> bool {
    st.walk_up_handle.is_some_and(|handle| {
        !is_ped_live(st.client_ped) || entity_handle(st.client_ped) != Some(handle) || is_ped_dead_or_dying(st.client_ped)
    })
}

fn cancel_walk_up(st: &mut EscortState, now: u64) {
    release_client_inner(st, false, now);
    st.solicit = SolicitPhase::Idle;
    set_desired_objective(st, None);
    set_desired_prompts(st, None, None, None);
    sync_active_atomic(st);
}

unsafe fn validate_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::rva::ActiveProtagonist::Lucia;
    if let Some(handle) = st.walk_up_handle {
        if !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss) {
            if !enabled() || !unsafe { crate::ambient::eligible_locked(Lucia, st.client_ped, handle) } {
                cancel_walk_up(st, now);
            } else if st.pending_launch_scene.is_some() {
                st.walk_up_launch_ready = true;
            }
        }
        return;
    }

    let Some(candidate) = st.pending_walk_up.take() else { return };
    if !enabled()
        || st.solicit != SolicitPhase::Idle
        || st.dance_mode != DanceMode::None
        || crate::native_ui::is_modal_open()
        || crate::focus::held()
        || crate::is_scene_active()
        || crate::strip_club::owns_escort_prompts()
        || crate::flirt::is_in_progress()
    {
        return;
    }
    let ped = candidate.ped;
    if !unsafe { crate::ambient::eligible_locked(Lucia, ped, candidate.handle) } {
        st.ambient.skip(candidate.handle, now);
        tracing::info!("intimacy/ambient: skipped ineligible walk-up handle={:#x}", candidate.handle);
        return;
    }
    st.ambient.started(now, Lucia);
    st.walk_up_handle = Some(candidate.handle);
    st.client_ped = ped;
    st.client_veh = 0;
    st.solicit = SolicitPhase::ClientWalkingToPlayer;
    st.client_entered_phase_ms = now;
    st.last_drive_cmd_ms = 0;
    undress::set_protected_escort_entities(ped, 0);
    st.desired_blip_pos = Some((candidate.pos, "Client", false));
    set_desired_objective(st, Some("A ~COLOR_MISSION_SIDE~man~s~ is walking over to make you an offer."));
    undress::request_toast("AMBIENT OFFER", "A guy noticed you and is walking over to talk.", 3.5);
    tracing::info!("intimacy/ambient: started walk-up handle={:#x}", candidate.handle);
}

unsafe fn pump_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::ambient::COMMAND_MS;
    if !matches!(
        st.solicit,
        SolicitPhase::ClientWalkingToPlayer
            | SolicitPhase::ClientWaiting
            | SolicitPhase::Negotiating
            | SolicitPhase::AtSecludedSpot
    ) || (st.last_drive_cmd_ms != 0 && now.saturating_sub(st.last_drive_cmd_ms) < 1_200)
    {
        return;
    }
    let ped = st.client_ped;
    let Some(player) = local_player_ped() else { return cancel_walk_up(st, now) };
    let (Some(p), Some(c)) = (entity_world_pos(player), entity_world_pos(ped)) else { return cancel_walk_up(st, now) };
    let dist = p.dist_2d(c);
    st.last_drive_cmd_ms = now;
    if !dist.is_finite() || dist > 65.0 {
        return cancel_walk_up(st, now);
    }
    if matches!(st.solicit, SolicitPhase::ClientWaiting | SolicitPhase::Negotiating) || dist <= 3.5 {
        if dist <= 5.0 {
            unsafe {
                let _ = task_turn_ped_to_face_entity_locked(ped, player, COMMAND_MS);
            }
        }
        return;
    }
    let Some((pos, yaw)) = crate::ambient::walk_target(p, c, crate::rva::probe_clear_floor) else {
        return cancel_walk_up(st, now);
    };
    if !unsafe { task_follow_nav_mesh_to_coord_locked(ped, pos, 1.25, COMMAND_MS, 1.5, yaw) } {
        cancel_walk_up(st, now);
    }
}

fn compute_client_walk_approach(player_pos: Vec3, client_pos: Vec3) -> (Vec3, f32) {
    let mut away = Vec3::new(client_pos.x - player_pos.x, client_pos.y - player_pos.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, 1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let raw = Vec3::new(player_pos.x + away.x * 1.85, player_pos.y + away.y * 1.85, player_pos.z);
    let z = probe_world_ray(Vec3::new(raw.x, raw.y, raw.z + 2.5), Vec3::new(raw.x, raw.y, raw.z - 3.5), WORLD_PROBE_FLAGS_MAP)
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    let to_player = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_player.x).atan2(to_player.y);
    (Vec3::new(raw.x, raw.y, z), yaw)
}

fn compute_curb_pullup(player_pos: Vec3, car_pos: Vec3) -> Vec3 {
    let mut dir = Vec3::new(car_pos.x - player_pos.x, car_pos.y - player_pos.y, 0.0);
    let len = (dir.x * dir.x + dir.y * dir.y).sqrt().max(0.01);
    dir.x /= len;
    dir.y /= len;
    let raw = Vec3::new(player_pos.x + dir.x * 3.8, player_pos.y + dir.y * 3.8, player_pos.z);
    let z = probe_world_ray(Vec3::new(raw.x, raw.y, raw.z + 3.0), Vec3::new(raw.x, raw.y, raw.z - 4.0), WORLD_PROBE_FLAGS_MAP)
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
    Vec3::new(raw.x, raw.y, z)
}

fn queue_move_anim(st: &mut EscortState, now_ms: u64) {
    let bank = match st.dance_mode {
        DanceMode::Pole { .. } => POLE_MOVES,
        DanceMode::StreetTwerk => TWERK_MOVES,
        DanceMode::None => return,
    };
    if bank.is_empty() {
        return;
    }
    let idx = st.move_idx % bank.len();
    let mv = bank[idx];
    st.anim_req = Some(AnimRequest {
        dict_hash: mv.resolved_dict_hash(),
        clip_hash: joaat(mv.clip),
        label: mv.label,
        dict_name: mv.dict,
        clip_name: mv.clip,
        looping: mv.looping,
        requested_ms: now_ms,
        dispatched_ms: 0,
        dict_requested: false,
        dict_loaded: false,
        dispatched: false,
        attempts_remaining: bank.len(),
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn set_desired_prompts(
    st: &mut EscortState,
    primary: Option<&'static str>,
    secondary: Option<&'static str>,
    cancel: Option<&'static str>,
) {
    if st.prompt_primary != primary || st.prompt_secondary != secondary || st.prompt_cancel != cancel {
        st.prompt_primary = primary;
        st.prompt_secondary = secondary;
        st.prompt_cancel = cancel;
        st.prompts_dirty = true;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn set_desired_objective(st: &mut EscortState, text: Option<&str>) {
    match text {
        Some(t) => {
            if st.desired_objective.as_deref() != Some(t) {
                st.desired_objective = Some(t.to_owned());
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        None => {
            if st.desired_objective.is_some() || !st.last_objective_sent.is_empty() {
                st.desired_objective = None;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
}

fn probe_pole_cam_clearance(pole_pos: Vec3, floor_z: f32, focus: Vec3, back_xy: Vec3, desired_dist: f32) -> (f32, f32) {
    let mut ceiling_z = floor_z + 4.80;
    let probe_pts = [
        (pole_pos.x + 0.85, pole_pos.y),
        (pole_pos.x - 0.85, pole_pos.y),
        (pole_pos.x, pole_pos.y + 0.85),
        (pole_pos.x, pole_pos.y - 0.85),
        (focus.x + back_xy.x * 1.60, focus.y + back_xy.y * 1.60),
    ];
    for (px, py) in probe_pts {
        if let Some(hit) =
            probe_world_ray(Vec3::new(px, py, floor_z + 1.15), Vec3::new(px, py, floor_z + 7.50), WORLD_PROBE_FLAGS_MAP_AND_PROPS)
        {
            if hit.z >= floor_z + 2.05 && hit.z < ceiling_z {
                ceiling_z = hit.z;
            }
        }
    }

    let stage_poles = crate::strip_club::captured_stage_poles();
    let probe_z = (focus.z + 0.25).clamp(floor_z + 0.65, (ceiling_z - 0.35).max(floor_z + 1.15));
    let mut t_start = 0.45f32;
    let max_t = desired_dist + 0.32;
    let mut wall_dist = desired_dist;
    for _ in 0..3 {
        if t_start >= max_t - 0.10 {
            break;
        }
        let s = Vec3::new(focus.x + back_xy.x * t_start, focus.y + back_xy.y * t_start, probe_z);
        let e = Vec3::new(focus.x + back_xy.x * max_t, focus.y + back_xy.y * max_t, probe_z);
        let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            break;
        };
        let hit_t = ((hit.x - focus.x) * back_xy.x + (hit.y - focus.y) * back_xy.y).max(t_start);
        let is_brass_pole = hit.dist_2d(pole_pos) <= 0.26
            || stage_poles.iter().any(|sp| hit.dist_2d(*sp) <= 0.26)
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES.iter().any(|sp| hit.dist_2d(*sp) <= 0.26);
        if is_brass_pole {
            t_start = hit_t + 0.28;
            continue;
        }
        let max_w = desired_dist.max(1.15);
        wall_dist = (hit_t - 0.28).clamp(1.15, max_w);
        break;
    }

    (ceiling_z, wall_dist)
}

fn stop_dance_inner(st: &mut EscortState, restore_outfit: bool) {
    POLE_CAM_ACTIVE.store(false, Ordering::Release);
    let prev_mode = st.dance_mode;
    if prev_mode != DanceMode::None {
        st.dance_mode = DanceMode::None;
        st.anim_req = None;
        st.pending_pole_renudge_at_ms = 0;
        st.pole_ground_next_ms = 0;
        st.pole_ground_samples_left = 0;
        st.pole_cam_last_probe_ms = 0;
        st.pole_cam_initialized = false;
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;
        if st.pole_cam_id >= 0 || st.pole_cam_rendering {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if let Some(prev_anim) = st.active_anim.take() {
            st.pending_stop_anim = Some(prev_anim);
        }
        st.pending_clear_player_tasks = true;
        st.pending_clear_force_idle = matches!(prev_mode, DanceMode::Pole { .. });
        if let DanceMode::Pole { pole_pos, exit_pos, exit_yaw, .. } = prev_mode {
            st.pending_pole_exit = Some((pole_pos, exit_pos, exit_yaw));
        }
        HAS_TID0_WORK.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
    sync_active_atomic(st);
    if restore_outfit && st.solo_outfit != SoloOutfitStage::Clothed {
        st.solo_outfit = SoloOutfitStage::Clothed;
        undress::request_restore_all();
    }
}

fn release_client_inner(st: &mut EscortState, add_cooldown: bool, now_ms: u64) {
    let ped = st.client_ped;
    let veh = st.client_veh;
    st.client_ped = 0;
    st.client_veh = 0;
    st.client_configured = false;
    st.client_exited_car_cmd_sent = false;
    if st.taxi_ride_flags_applied {
        st.pending_clear_player_ride_flags = true;
    }
    st.taxi_ride_flags_applied = false;
    st.driver_door_locked = false;
    st.client_enter_task_active = false;
    st.player_enter_task_active = false;
    st.pending_player_board_car = false;
    st.park_early_requested = false;
    st.spot_walked_out = false;
    st.spot_primary_target = None;
    st.spot_secondary_target = None;
    st.last_spot_group_check_ms = 0;
    st.pending_launch_scene = None;
    st.pending_walk_up = None;
    st.walk_up_launch_ready = false;
    st.both_seated_since_ms = 0;
    st.player_out_of_car_since_ms = 0;
    st.spawn_target_veh = 0;
    st.spawn_look_checked = false;
    st.spawn_look12 = None;
    st.spawn_look_wait_ms = 0;
    if st.spawn_model_req.is_some() {
        st.pending_release_model_req = true;
    }
    st.desired_blip_pos = None;
    st.blip_wants_route = false;
    undress::clear_protected_escort_entities();
    if add_cooldown && veh != 0 {
        st.declined_vehs.retain(|&(_, until)| now_ms < until);
        st.declined_vehs.push((veh, now_ms.saturating_add(60_000)));
    }
    let walk_up = st.walk_up_handle.take();
    if let Some(handle) = walk_up {
        if st.solicit == SolicitPhase::Negotiating {
            crate::native_ui::cancel_offer_modal(true);
        }
        if add_cooldown {
            st.ambient_declined_peds.record(handle, now_ms);
            st.ambient.defer(now_ms, 45_000);
        }
        tracing::info!("intimacy/ambient: released walk-up handle={handle:#x} phase={:?}", st.solicit);
    } else if ped != 0 {
        st.pending_dismiss_client = Some((ped, veh));
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

pub fn is_pole_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        let stage = match st.solo_outfit {
            SoloOutfitStage::Clothed => 0,
            SoloOutfitStage::TopOff => 1,
            SoloOutfitStage::FullNude => 2,
        };
        Some((pole_pos, floor_z, st.move_idx, stage))
    } else {
        None
    }
}

pub fn is_floor_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if st.dance_mode != DanceMode::StreetTwerk {
        return None;
    }
    let player = local_player_ped()?;
    let ppos = entity_world_pos(player)?;
    let floor_z = ppos.z - PED_STANDING_HALF_HEIGHT;
    let stage = match st.solo_outfit {
        SoloOutfitStage::Clothed => 0,
        SoloOutfitStage::TopOff => 1,
        SoloOutfitStage::FullNude => 2,
    };
    Some((ppos, floor_z, st.move_idx, stage))
}

pub fn request_start_client_floor_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player)
        || is_ped_dead_or_dying(player)
        || ped_current_vehicle(player).is_some()
        || !crate::bootycall::is_paying_client_active_fast()
    {
        return false;
    }
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    st.dance_mode = DanceMode::StreetTwerk;
    st.move_idx = 0;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "PRIVATE DANCE SHOW",
        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
        4.0,
    );
    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying incall client");
    true
}

pub fn nudge_active_pole_dance(dxyz_world: Vec3, dyaw: f32, reset: bool) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    let move_idx = st.move_idx;
    let DanceMode::Pole { pole_pos, floor_z, ref mut stand_pos, stand_yaw, ref mut nudge_pos, ref mut nudge_yaw, .. } =
        st.dance_mode
    else {
        return false;
    };
    if reset {
        *nudge_pos = Vec3::ZERO;
        *nudge_yaw = 0.0;
    } else {
        nudge_pos.x = (nudge_pos.x + dxyz_world.x).clamp(-1.5, 1.5);
        nudge_pos.y = (nudge_pos.y + dxyz_world.y).clamp(-1.5, 1.5);
        nudge_pos.z = (nudge_pos.z + dxyz_world.z).clamp(-0.85, 0.85);
        let ny = *nudge_yaw + dyaw;
        *nudge_yaw = ny.sin().atan2(ny.cos());
    }
    let ey = stand_yaw + *nudge_yaw;
    let eff_yaw = ey.sin().atan2(ey.cos());
    let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
    *stand_pos =
        compute_pole_move_anchor(pole_pos, floor_z, eff_yaw, mv.grip_right, mv.grip_fwd, mv.base_z_offset).add(*nudge_pos);
    let now = crate::now_ms();
    st.pending_pole_renudge_at_ms = if reset { now } else { now.saturating_add(140) };
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    true
}

pub fn is_near_pole() -> bool {
    STATE.lock().is_ok_and(|st| st.nearby_pole.is_some())
}

pub fn is_active_dance_or_solicit() -> bool {
    STATE.lock().is_ok_and(|st| st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
}

pub fn request_start_nearby_pole_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    let Some(pole) = st.nearby_pole else {
        return false;
    };
    let mv0 = POLE_MOVES[0];
    let (stand_pos, stand_yaw, exit_pos, exit_yaw) = compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
    st.dance_mode = DanceMode::Pole {
        pole_pos: pole.world_pos,
        floor_z: pole.floor_z,
        stand_pos,
        stand_yaw,
        nudge_pos: Vec3::ZERO,
        nudge_yaw: 0.0,
        exit_pos,
        exit_yaw,
        locked_ped: player,
        started_ms: now,
    };
    st.move_idx = 0;
    st.pending_pole_exit = None;
    st.pending_pole_renudge_at_ms = 0;
    st.pending_clear_player_tasks = true;
    st.pending_clear_force_idle = false;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast("STRIPPER POLE", "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move", 3.5);
    tracing::info!(
        "intimacy[pole]: started native Pole Dance via club prompt at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} yaw={:.2}",
        pole.world_pos.x,
        pole.world_pos.y,
        pole.world_pos.z,
        pole.floor_z,
        stand_yaw
    );
    true
}

pub fn request_abort(reason: &str) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    st.pending_walk_up = None;
    let had_pole = st.nearby_pole.take().is_some();
    NEAR_POLE_FAST.store(false, Ordering::Release);
    let had_prompts = st.prompt_primary.is_some() || st.prompt_secondary.is_some() || st.prompt_cancel.is_some();
    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle {
        if had_pole || had_prompts {
            set_desired_prompts(&mut st, None, None, None);
            crate::prompt::reset_escort_latches();
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }
    tracing::info!("intimacy[escort]: aborting ({reason})");
    stop_dance_inner(&mut st, true);
    release_client_inner(&mut st, false, now);
    st.solicit = SolicitPhase::Idle;
    sync_active_atomic(&st);
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    crate::prompt::reset_escort_latches();
}

pub fn on_scene_stopped(user_exit: bool) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    if st.solicit != SolicitPhase::InScene {
        return;
    }
    let elapsed_ms = now.saturating_sub(st.client_entered_phase_ms);
    if !user_exit && elapsed_ms < 1_500 {
        tracing::warn!(
            "intimacy[escort]: car sex scene aborted early after {elapsed_ms}ms (user_exit=false) -> releasing cleanly without payout"
        );
        release_client_inner(&mut st, false, now);
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(&mut st, None);
        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        return;
    }
    let rate = st.agreed_rate_usd;
    tracing::info!(
        "intimacy[escort]: car sex scene finished (user_exit={user_exit}, elapsed={elapsed_ms}ms) -> crediting +${rate} real Wallet cash"
    );
    st.pending_payout_usd = rate;
    st.solicit = SolicitPhase::PayoutAndDismiss;
    st.client_entered_phase_ms = now;
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

pub fn tick_frame(game_foreground: bool, game_paused: bool, scene_active: bool, twerk_toggle_pressed: bool) {
    let now = crate::now_ms();

    if !ENABLED.load(Ordering::Relaxed) || scene_active {
        if let Ok(mut st) = STATE.lock() {
            st.pending_walk_up = None;
            if scene_active && st.walk_up_handle.is_some() && st.solicit != SolicitPhase::InScene {
                cancel_walk_up(&mut st, now);
            }
            if !ENABLED.load(Ordering::Relaxed) && (st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle) {
                stop_dance_inner(&mut st, true);
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    let Some(player) = local_player_ped() else {
        return;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        request_abort("not playing as Lucia/female cast or ped dead");
        return;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return;
    };
    let in_veh = ped_current_vehicle(player);
    let companion_active = crate::bootycall::active_companion_ped().is_some();
    let paying_client_active = companion_active && crate::bootycall::is_paying_client_active_fast();

    if let Ok(mut st) = STATE.lock()
        && st.walk_up_handle.is_some()
        && !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss)
        && (walk_up_lost(&st) || !crate::ambient::allowed() || in_veh.is_some() || companion_active || is_cellphone_active())
    {
        cancel_walk_up(&mut st, now);
    }

    if let Some(choice) = crate::native_ui::take_street_escort_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.solicit == SolicitPhase::Negotiating {
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let naked = choice == KitchenChoice::Nude;
                        let rate = if naked { RATE_NAKED_USD } else { RATE_KEEP_OUTFIT_USD };
                        st.agreed_naked = naked;
                        st.agreed_rate_usd = rate;
                        stop_dance_inner(&mut st, false);
                        st.client_entered_phase_ms = now;
                        st.last_drive_cmd_ms = 0;
                        st.client_enter_task_active = false;
                        st.player_enter_task_active = false;
                        st.both_seated_since_ms = 0;
                        st.player_out_of_car_since_ms = 0;
                        st.pending_player_board_car = false;
                        st.solicit = accepted_client_phase(st.walk_up_handle.is_some());
                        if st.solicit == SolicitPhase::FollowToCar {
                            set_desired_objective(
                                &mut st,
                                Some("Follow the ~COLOR_MISSION_SIDE~client~s~ back to his car and press [Y/E] to get in."),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &format!(
                                    "Deal agreed (${rate}, {}). Follow him back to his car!",
                                    if naked { "Naked" } else { "Keep Outfit" }
                                ),
                                4.0,
                            );
                        } else {
                            st.spot_walked_out = true;
                            st.spot_primary_target = None;
                            st.spot_secondary_target = None;
                            st.last_spot_group_check_ms = 0;
                            st.client_exited_car_cmd_sent = false;
                            set_desired_objective(
                                &mut st,
                                Some(
                                    "Lead the ~COLOR_MISSION_SIDE~client~s~ to a wall, parked car, or quiet spot and press [Y/E].",
                                ),
                            );
                            undress::request_toast(
                                "STREET CLIENT",
                                &format!(
                                    "Deal agreed (${rate}, {}). He's following you - find a quiet spot!",
                                    if naked { "Naked" } else { "Keep Outfit" }
                                ),
                                4.0,
                            );
                        }
                        tracing::info!(
                            "intimacy[escort]: deal accepted (rate=${rate}, naked={naked}, client={:#x}, veh={:#x}) -> {:?}",
                            st.client_ped,
                            st.client_veh,
                            st.solicit
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    KitchenChoice::Decline => {
                        tracing::info!("intimacy[escort]: player waved off client in modal");
                        release_client_inner(&mut st, true, now);
                        if st.dance_mode == DanceMode::StreetTwerk && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                            st.start_soliciting(now);
                            set_desired_objective(
                                &mut st,
                                Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."),
                            );
                        } else {
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                        }
                    }
                }
            }
        }
    }

    if crate::flirt::is_in_progress() {
        if twerk_toggle_pressed {
            show_on_a_date_notice();
        }
        if let Ok(mut st) = STATE.lock() {
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    if !game_foreground || game_paused || crate::native_ui::is_modal_open() {
        crate::prompt::reset_escort_latches();
        return;
    }

    let launch_req: Option<(usize, usize, bool, Option<FurnitureTarget>)> = {
        if let Ok(mut st) = STATE.lock() {
            if st.walk_up_handle.is_some() && st.pending_launch_scene.is_some() {
                if !st.walk_up_launch_ready || walk_up_lost(&st) || !crate::ambient::allowed() {
                    return;
                }
                st.walk_up_launch_ready = false;
                undress::register_ped_male_nude_profile(st.client_ped, MaleNudeProfile::tan_latino());
                undress::request_preload_male_files(st.client_ped);
            }
            st.pending_launch_scene.take().map(|target| (st.client_ped, st.client_veh, st.agreed_naked, target))
        } else {
            None
        }
    };
    if let Some((c_ped, c_veh, naked, target)) = launch_req {
        if crate::start_escort_scene(c_ped, c_veh, naked, target) {
            if let Ok(mut st) = STATE.lock() {
                st.solicit = SolicitPhase::InScene;
                st.client_entered_phase_ms = now;
                st.spot_primary_target = None;
                st.spot_secondary_target = None;
                set_desired_objective(&mut st, None);
                set_desired_prompts(&mut st, None, None, None);
                st.desired_blip_pos = None;
                st.blip_wants_route = false;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            return;
        } else {
            tracing::warn!("intimacy[escort]: start_escort_scene failed -> staying at secluded spot");
        }
    }

    let club_owns_prompts = crate::strip_club::owns_escort_prompts();

    let (p_primary, p_secondary, p_cancel) =
        if club_owns_prompts { (false, false, false) } else { crate::prompt::poll_escort_triggered() };

    let Ok(mut st) = STATE.lock() else { return };

    if in_veh.is_none()
        && st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && (!companion_active || paying_client_active)
    {
        if now.saturating_sub(st.last_pole_scan_ms) >= 250 {
            st.last_pole_scan_ms = now;
            let pole = scan_nearby_stripper_pole(ppos, &mut st.snapped_stage_poles);
            if let Some(pt) = pole {
                let sig = (pt.entity, pt.key64);
                if st.last_logged_pole_sig != sig {
                    st.last_logged_pole_sig = sig;
                    tracing::info!(
                        "intimacy[pole]: detected real stripper pole ent={:#x} key={:#018x} bldg={} center=({:.3},{:.3},{:.3}) raw=({:.3},{:.3},{:.3}) bb_min=({:.3},{:.3},{:.3}) bb_max=({:.3},{:.3},{:.3}) floor_z={:.3} dist={:.2}m",
                        pt.entity,
                        pt.key64,
                        pt.is_building,
                        pt.world_pos.x,
                        pt.world_pos.y,
                        pt.world_pos.z,
                        pt.raw_pos.x,
                        pt.raw_pos.y,
                        pt.raw_pos.z,
                        pt.bb_min.x,
                        pt.bb_min.y,
                        pt.bb_min.z,
                        pt.bb_max.x,
                        pt.bb_max.y,
                        pt.bb_max.z,
                        pt.floor_z,
                        pt.dist_2d
                    );
                }
            }
            st.nearby_pole = pole;
        }
    } else if st.dance_mode != DanceMode::None || in_veh.is_some() || (companion_active && !paying_client_active) {
        st.nearby_pole = None;
    }
    NEAR_POLE_FAST.store(st.nearby_pole.is_some(), Ordering::Release);

    let on_a_date = companion_active && !paying_client_active;
    if twerk_toggle_pressed && in_veh.is_none() && on_a_date {
        show_on_a_date_notice();
    } else if twerk_toggle_pressed && in_veh.is_none() {
        match st.dance_mode {
            DanceMode::None if st.solicit == SolicitPhase::Idle => {
                st.dance_mode = DanceMode::StreetTwerk;
                st.move_idx = 0;
                queue_move_anim(&mut st, now);
                if paying_client_active {
                    undress::request_toast(
                        "PRIVATE DANCE SHOW",
                        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
                        4.0,
                    );
                    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying client via toggle");
                } else {
                    let indoors = get_interior_at_coords(ppos) != 0;
                    if !indoors && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                        st.start_soliciting(now);
                        set_desired_objective(&mut st, Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."));
                        undress::request_toast(
                            "STREET SOLICITING",
                            "Keep twerking to attract a client. Stripping helps you get noticed faster.",
                            3.5,
                        );
                    } else {
                        undress::request_toast("TWERK", "Twerking! [Y/E] Next Style, [B] Stop", 3.0);
                    }
                    tracing::info!("intimacy[dance]: started Street Twerk (indoors={indoors}, solicit={:?})", st.solicit);
                }
            }
            DanceMode::StreetTwerk | DanceMode::Pole { .. } => {
                let was_soliciting = st.solicit == SolicitPhase::Soliciting;
                let restore_outfit = !crate::strip_club::is_on_shift();
                stop_dance_inner(&mut st, restore_outfit);
                if was_soliciting {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
                tracing::info!("intimacy[dance]: stopped dancing via toggle");
            }
            _ => {}
        }
    }

    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && !companion_active
        && !club_owns_prompts
        && !p_primary
        && !crate::strip_club::is_on_shift()
        && !crate::flirt::is_in_progress()
        && crate::ambient::enabled()
        && !is_cellphone_active()
        && crate::game_is_foreground()
    {
        let EscortState { ambient, ambient_declined_peds, .. } = &mut *st;
        if let Some(candidate) = ambient.poll(now, crate::rva::ActiveProtagonist::Lucia, player, ppos, ambient_declined_peds) {
            st.pending_walk_up = Some(candidate);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    let mut just_started_pole = false;
    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && (!companion_active || paying_client_active)
    {
        if let Some(pole) = st.nearby_pole {
            if p_primary {
                let mv0 = POLE_MOVES[0];
                let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
                    compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
                st.dance_mode = DanceMode::Pole {
                    pole_pos: pole.world_pos,
                    floor_z: pole.floor_z,
                    stand_pos,
                    stand_yaw,
                    nudge_pos: Vec3::ZERO,
                    nudge_yaw: 0.0,
                    exit_pos,
                    exit_yaw,
                    locked_ped: player,
                    started_ms: now,
                };
                st.move_idx = 0;
                st.pending_pole_exit = None;
                st.pending_pole_renudge_at_ms = 0;
                st.pending_clear_player_tasks = true;
                st.pending_clear_force_idle = false;
                queue_move_anim(&mut st, now);
                just_started_pole = true;
                undress::request_toast(
                    "STRIPPER POLE",
                    "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move",
                    3.5,
                );
                tracing::info!(
                    "intimacy[pole]: started native Pole Dance at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                    pole.world_pos.x,
                    pole.world_pos.y,
                    pole.world_pos.z,
                    pole.floor_z,
                    exit_pos.x,
                    exit_pos.y,
                    exit_pos.z,
                    stand_yaw
                );
            }
        }
    }

    if st.dance_mode != DanceMode::None && !just_started_pole {
        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }

        if st.pole_ground_samples_left > 0 && st.pole_ground_next_ms != 0 && now >= st.pole_ground_next_ms {
            st.pole_ground_samples_left = 0;
            st.pole_ground_next_ms = 0;
            if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
                let ent_d = ppos.sub(pole_pos);
                let pelv = entity_bone_world_pos(player, joaat("SKEL_Pelvis")).map(|v| v.sub(pole_pos));
                let lhand_w = entity_bone_world_pos(player, joaat("SKEL_L_Hand"));
                let rhand_w = entity_bone_world_pos(player, joaat("SKEL_R_Hand"));
                let ltoe_w = entity_bone_world_pos(player, joaat("SKEL_L_Toe0"));
                let rtoe_w = entity_bone_world_pos(player, joaat("SKEL_R_Toe0"));
                let lfoot_w = entity_bone_world_pos(player, joaat("SKEL_L_Foot"));
                let rfoot_w = entity_bone_world_pos(player, joaat("SKEL_R_Foot"));
                let toe_min_z = match (ltoe_w, rtoe_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let foot_min_z = match (lfoot_w, rfoot_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let lhand = lhand_w.map(|v| v.sub(pole_pos));
                let rhand = rhand_w.map(|v| v.sub(pole_pos));
                let mv_label = POLE_MOVES.get(st.move_idx).map_or("?", |m| m.label);
                tracing::info!(
                    "intimacy[pole-align]: move='{}' ent_d=({:.3},{:.3},z={:.3} above_floor={:.3}) pelvis_d={:?} lhand_d={:?} rhand_d={:?} toe_above={:?} foot_above={:?}",
                    mv_label,
                    ent_d.x,
                    ent_d.y,
                    ent_d.z,
                    ppos.z - floor_z,
                    pelv.map(|v| (v.x, v.y, v.z)),
                    lhand.map(|v| (v.x, v.y, v.z)),
                    rhand.map(|v| (v.x, v.y, v.z)),
                    toe_min_z.map(|z| z - floor_z),
                    foot_min_z.map(|z| z - floor_z),
                );
            }
        }

        if in_veh.is_some() {
            stop_dance_inner(&mut st, false);
        } else {
            let near_waiting_client = st.solicit == SolicitPhase::ClientWaiting
                && ((st.client_ped != 0 && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 4.8))
                    || (st.client_veh != 0 && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 4.8)));

            if !near_waiting_client {
                if p_primary {
                    let bank_len = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES.len(),
                        DanceMode::StreetTwerk => TWERK_MOVES.len(),
                        DanceMode::None => 1,
                    };
                    if let Some(prev_anim) = st.active_anim.take() {
                        st.pending_stop_anim = Some(prev_anim);
                    }
                    let next_idx = (st.move_idx + 1) % bank_len.max(1);
                    st.move_idx = next_idx;
                    if let DanceMode::Pole { pole_pos, floor_z, ref mut stand_pos, stand_yaw, nudge_pos, nudge_yaw, .. } =
                        st.dance_mode
                    {
                        let mv = POLE_MOVES[next_idx];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        *stand_pos =
                            compute_pole_move_anchor(pole_pos, floor_z, eff_yaw, mv.grip_right, mv.grip_fwd, mv.base_z_offset)
                                .add(nudge_pos);
                    }
                    st.pending_pole_renudge_at_ms = 0;
                    st.pole_ground_next_ms = 0;
                    st.pole_ground_samples_left = 0;
                    queue_move_anim(&mut st, now);
                } else if p_secondary {
                    st.solo_outfit = match st.solo_outfit {
                        SoloOutfitStage::Clothed => SoloOutfitStage::TopOff,
                        SoloOutfitStage::TopOff => SoloOutfitStage::FullNude,
                        SoloOutfitStage::FullNude => SoloOutfitStage::Clothed,
                    };
                    match st.solo_outfit {
                        SoloOutfitStage::Clothed => {
                            if crate::strip_club::is_on_shift() {
                                crate::strip_club::reapply_shift_outfit(player);
                                undress::request_toast("OUTFIT", "Stage outfit restored", 2.0);
                            } else {
                                undress::request_restore_all();
                                undress::request_toast("OUTFIT", "Outfit restored", 2.0);
                            }
                        }
                        SoloOutfitStage::TopOff => {
                            undress::request_strip(player, StripLevel::Top, true);
                            undress::request_toast("OUTFIT", "Top removed", 2.0);
                        }
                        SoloOutfitStage::FullNude => {
                            undress::request_strip(player, StripLevel::Full, true);
                            undress::request_toast("OUTFIT", "Full nude", 2.0);
                        }
                    }
                } else if p_cancel {
                    let was_scanning_only = st.solicit == SolicitPhase::Soliciting;
                    let restore_outfit =
                        (was_scanning_only || st.solicit == SolicitPhase::Idle) && !crate::strip_club::is_on_shift();
                    stop_dance_inner(&mut st, restore_outfit);
                    if was_scanning_only {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                    tracing::info!("intimacy[dance]: stopped dancing via [B] prompt");
                }
            }
        }
    }

    match st.solicit {
        SolicitPhase::Idle => {}
        SolicitPhase::Soliciting => {
            if st.dance_mode != DanceMode::StreetTwerk {
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(scan) = st.traffic_scan(now, |counter| {
                crate::flirt::roll_0_99(now, crate::rva::entity_handle(player).unwrap_or(0), counter)
            }) {
                let (found, stats) = scan_passing_male_client(player, ppos, &st.declined_vehs, now);
                if let Some((driver, veh, vpos)) = found {
                    let pullup = compute_curb_pullup(ppos, vpos);
                    st.client_ped = driver;
                    st.client_veh = veh;
                    st.client_configured = false;
                    st.client_exited_car_cmd_sent = false;
                    st.pending_player_board_car = false;
                    st.pullup_pos = pullup;
                    st.solicit = SolicitPhase::ClientApproaching;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    undress::set_protected_escort_entities(driver, veh);
                    undress::register_ped_male_nude_profile(driver, MaleNudeProfile::tan_latino());
                    undress::request_preload_male_files(driver);
                    st.desired_blip_pos = Some((vpos, "Client", false));
                    set_desired_objective(
                        &mut st,
                        Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over."),
                    );
                    undress::request_toast("CLIENT APPROACHING", "A guy spotted you and is pulling over!", 3.5);
                    tracing::info!(
                        "intimacy[escort]: locked onto male client ped={driver:#x} veh={veh:#x} dist={:.1}m pullup=({:.1},{:.1},{:.1}) [scan: total={} range={} size={} seats={} drv={} solo={} male={}]",
                        ppos.dist_2d(vpos),
                        pullup.x,
                        pullup.y,
                        pullup.z,
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if scan == TrafficScan::PassingThenParked {
                    if let Some((veh, vpos)) = scan_nearby_parked_client_car(ppos, &st.declined_vehs, now) {
                        st.spawn_target_veh = veh;
                        st.spawn_look_checked = false;
                        st.spawn_look12 = None;
                        st.spawn_look_wait_ms = 0;
                        if st.spawn_model_req.is_none() {
                            st.spawn_model_req = Some(PinnedPedModelReq::new_boxed());
                        }
                        st.pending_release_model_req = false;
                        st.solicit = SolicitPhase::SpawningClient;
                        st.client_entered_phase_ms = now;
                        st.pullup_pos = compute_curb_pullup(ppos, vpos);
                        let arch = STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
                        tracing::info!(
                            "intimacy[escort]: no live male driver within 45m -> spawning persistent companion '{}' into nearby car veh={veh:#x} dist={:.1}m",
                            arch.name,
                            ppos.dist_2d(vpos)
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                        st.last_scan_log_ms = now;
                        tracing::info!(
                            "intimacy[escort]: soliciting scan (no nearby male driver or empty car within 48m) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                            stats.total,
                            stats.in_range,
                            stats.size_ok,
                            stats.seats_ok,
                            stats.has_driver,
                            stats.solo_front,
                            stats.male_ok,
                            stats.sample_reject,
                        );
                    }
                } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                    st.last_scan_log_ms = now;
                    tracing::info!(
                        "intimacy[escort]: soliciting scan (no match yet) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo_front={} male_ok={} sample_reject={:?}",
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo_front,
                        stats.male_ok,
                        stats.sample_reject,
                    );
                }
            }
        }
        SolicitPhase::SpawningClient => {
            if st.dance_mode != DanceMode::StreetTwerk {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if st.spawn_target_veh == 0
                || !is_vehicle_live(st.spawn_target_veh)
                || now.saturating_sub(st.client_entered_phase_ms) >= 12_000
            {
                tracing::warn!("intimacy[escort]: SpawningClient target lost/timed out -> resuming Soliciting");
                st.spawn_target_veh = 0;
                if st.spawn_model_req.is_some() {
                    st.pending_release_model_req = true;
                }
                st.start_soliciting(now);
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientApproaching => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) || !is_vehicle_live(st.client_veh) {
                tracing::info!("intimacy[escort]: approaching client lost -> resuming scan");
                release_client_inner(&mut st, false, now);
                if st.dance_mode == DanceMode::StreetTwerk {
                    st.start_soliciting(now);
                } else {
                    st.solicit = SolicitPhase::Idle;
                }
                if st.solicit == SolicitPhase::Idle {
                    set_desired_objective(&mut st, None);
                } else {
                    set_desired_objective(&mut st, Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."));
                }
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d2 = ppos.dist_2d(vpos);
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((vpos, "Client", false));

                if now.saturating_sub(st.last_car_check_ms) >= 300 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 1.2 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let already_stopped_nearby = d2 <= 32.0
                    && st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 1_200
                    && elapsed >= 2_500;
                let exited_early = elapsed >= 1_500 && d2 <= 36.0 && ped_current_vehicle(st.client_ped).is_none();

                if d2 <= 15.0 || (d2 <= 32.0 && elapsed >= 5_500) || already_stopped_nearby || exited_early {
                    let cpos = entity_world_pos(st.client_ped).unwrap_or(vpos);
                    let (wpos, wyaw) = compute_client_walk_approach(ppos, cpos);
                    st.walk_target_pos = wpos;
                    st.walk_target_yaw = wyaw;
                    st.solicit = SolicitPhase::ClientWalkingToPlayer;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    st.car_still_since_ms = 0;
                    set_desired_objective(
                        &mut st,
                        Some("A ~COLOR_MISSION_SIDE~client~s~ pulled over and is walking over to you."),
                    );
                    undress::request_toast(
                        "CLIENT PULLED OVER",
                        "A guy stopped his car and is walking over to talk to you!",
                        4.0,
                    );
                    tracing::info!(
                        "intimacy[escort]: client pulled over at dist={d2:.1}m (stopped={already_stopped_nearby}, exited={exited_early}) -> ClientWalkingToPlayer"
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 24_000 || d2 > 115.0 {
                    tracing::info!("intimacy[escort]: approaching client timed out/left at dist={d2:.1}m -> releasing");
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk {
                        st.start_soliciting(now);
                    } else {
                        st.solicit = SolicitPhase::Idle;
                    }
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else if now.saturating_sub(st.last_drive_cmd_ms) >= 3_500 {
                    st.pullup_pos = compute_curb_pullup(ppos, vpos);
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWalkingToPlayer => {
            let veh_lost = st.client_veh != 0 && !is_vehicle_live(st.client_veh);
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) || veh_lost {
                tracing::info!("intimacy[escort]: walking client lost -> resuming scan if still twerking");
                release_client_inner(&mut st, false, now);
                if st.dance_mode == DanceMode::StreetTwerk {
                    st.start_soliciting(now);
                    set_desired_objective(&mut st, Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."));
                } else {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let vpos = (st.client_veh != 0).then(|| entity_world_pos(st.client_veh)).flatten();
                let d_ped = ppos.dist_2d(cpos);
                let d_veh = vpos.map_or(f32::INFINITY, |v| ppos.dist_2d(v));
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((cpos, "Client", false));

                if let Some(vpos) = vpos
                    && ped_current_vehicle(st.client_ped) == Some(st.client_veh)
                {
                    if now.saturating_sub(st.last_car_check_ms) >= 250 {
                        let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                        let speed = vpos.dist(st.last_car_pos) / dt;
                        st.last_car_pos = vpos;
                        st.last_car_check_ms = now;
                        if speed <= 1.5 {
                            if st.car_still_since_ms == 0 {
                                st.car_still_since_ms = now;
                            }
                        } else {
                            st.car_still_since_ms = 0;
                        }
                    }
                } else if st.client_veh != 0 {
                    let (wpos, wyaw) = compute_client_walk_approach(ppos, cpos);
                    st.walk_target_pos = wpos;
                    st.walk_target_yaw = wyaw;
                }

                let arrived_on_foot = ped_current_vehicle(st.client_ped).is_none() && d_ped <= 3.6;
                let player_walked_up = d_ped <= 3.6 || d_veh <= 4.0 || in_veh == Some(st.client_veh);
                if arrived_on_foot || player_walked_up {
                    st.solicit = SolicitPhase::ClientWaiting;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    set_desired_objective(&mut st, Some("Talk to the ~COLOR_MISSION_SIDE~client~s~ to negotiate."));
                    undress::request_toast("CLIENT READY", "Press [Y/E] to negotiate, or [X/G] to wave him off.", 4.0);
                    tracing::info!(
                        "intimacy[escort]: client reached Lucia (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m, on_foot={}) -> ClientWaiting",
                        ped_current_vehicle(st.client_ped).is_none()
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if elapsed >= 32_000 || (d_ped > 85.0 && d_veh > 85.0) {
                    tracing::info!(
                        "intimacy[escort]: walking client timed out (d_ped={d_ped:.1}m, d_veh={d_veh:.1}m) -> releasing"
                    );
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk {
                        st.start_soliciting(now);
                    } else {
                        st.solicit = SolicitPhase::Idle;
                    }
                    if st.solicit == SolicitPhase::Idle {
                        set_desired_objective(&mut st, None);
                    }
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWaiting => {
            let veh_lost = st.client_veh != 0 && !is_vehicle_live(st.client_veh);
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) || veh_lost {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let vpos_opt = if st.client_veh != 0 { entity_world_pos(st.client_veh) } else { None };
                let d_ped = ppos.dist_2d(cpos);
                let d_veh = vpos_opt.map_or(f32::INFINITY, |v| ppos.dist_2d(v));
                let d_near = d_ped.min(d_veh);
                st.desired_blip_pos = Some((cpos, "Client", false));
                if d_near > 50.0 || now.saturating_sub(st.client_entered_phase_ms) >= 90_000 {
                    tracing::info!("intimacy[escort]: waiting client left/timed out (dist={d_near:.1}m)");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if (st.client_veh != 0 && in_veh == Some(st.client_veh)) || (d_near <= 4.8 && p_primary) {
                    st.solicit = SolicitPhase::Negotiating;
                    st.client_entered_phase_ms = now;
                    crate::native_ui::open_street_escort_modal(RATE_KEEP_OUTFIT_USD, RATE_NAKED_USD, st.client_veh == 0);
                } else if d_near <= 4.8 && p_secondary {
                    tracing::info!("intimacy[escort]: player waved off waiting client");
                    release_client_inner(&mut st, true, now);
                    if st.dance_mode == DanceMode::StreetTwerk && SOLICIT_ENABLED.load(Ordering::Relaxed) {
                        st.start_soliciting(now);
                        set_desired_objective(&mut st, Some("Twerk by the street to attract a ~COLOR_MISSION_SIDE~client~s~."));
                    } else {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                }
            }
        }
        SolicitPhase::Negotiating => {
            if now.saturating_sub(st.client_entered_phase_ms) >= 60_000 {
                st.solicit = SolicitPhase::ClientWaiting;
                st.client_entered_phase_ms = now;
            }
        }
        SolicitPhase::FollowToCar => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) || !is_vehicle_live(st.client_veh) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let (Some(cpos), Some(vpos)) = (entity_world_pos(st.client_ped), entity_world_pos(st.client_veh)) {
                let client_in_car = ped_current_vehicle(st.client_ped) == Some(st.client_veh);
                let player_in_car = in_veh == Some(st.client_veh);
                let blip_pt = if client_in_car { vpos } else { cpos };
                st.desired_blip_pos = Some((blip_pt, "Client", false));

                if !player_in_car && ppos.dist_2d(vpos) <= 5.5 && p_primary {
                    st.pending_player_board_car = true;
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }

                let (driver_opt, pass_opt) = find_vehicle_front_occupants(st.client_veh);
                let player_entering = st.player_enter_task_active;
                let client_entering = st.client_enter_task_active;
                let both_fully_seated =
                    player_in_car && client_in_car && !player_entering && !client_entering && driver_opt == Some(st.client_ped);
                let player_driving_ready = player_in_car
                    && !player_entering
                    && driver_opt == Some(player)
                    && (client_in_car || now.saturating_sub(st.client_entered_phase_ms) >= 12_000);

                if both_fully_seated || player_driving_ready {
                    if st.both_seated_since_ms == 0 {
                        st.both_seated_since_ms = now;
                    }
                } else {
                    st.both_seated_since_ms = 0;
                }

                if st.both_seated_since_ms != 0 && now.saturating_sub(st.both_seated_since_ms) >= 1_000 {
                    let (_, fwd, _, vpos_now) = entity_basis_and_pos(st.client_veh).unwrap_or((
                        Vec3::ZERO,
                        Vec3::new(0.0, 1.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        vpos,
                    ));
                    let (spot_name, spot) = pick_secluded_spot(vpos_now, fwd);
                    st.secluded_spot = spot;
                    st.secluded_spot_name = spot_name;
                    st.solicit = SolicitPhase::DrivingToSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    st.player_out_of_car_since_ms = 0;
                    st.last_car_pos = vpos_now;
                    st.last_car_check_ms = now;
                    st.desired_blip_pos = Some((spot, spot_name, true));
                    if driver_opt == Some(player) {
                        set_desired_objective(&mut st, Some("Drive to a ~COLOR_MISSION_SIDE~secluded spot~s~ and park."));
                    } else {
                        set_desired_objective(&mut st, Some("Ride with the ~COLOR_MISSION_SIDE~client~s~ to a secluded spot."));
                    }
                    tracing::info!(
                        "intimacy[escort]: both fully seated in veh={:#x} (drv={driver_opt:#x?} pass={pass_opt:#x?} p_ent={player_entering} c_ent={client_entering}) -> DrivingToSpot '{}' ({:.1},{:.1},{:.1}) dist={:.0}m",
                        st.client_veh,
                        spot_name,
                        spot.x,
                        spot.y,
                        spot.z,
                        vpos_now.dist_2d(spot)
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.client_entered_phase_ms) >= 180_000
                    || (ppos.dist_2d(vpos) > 110.0 && ppos.dist_2d(cpos) > 110.0)
                {
                    tracing::info!("intimacy[escort]: FollowToCar timed out -> releasing client");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::DrivingToSpot => {
            let lost_entity =
                !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) || !is_vehicle_live(st.client_veh);
            if in_veh != Some(st.client_veh) {
                if st.player_out_of_car_since_ms == 0 {
                    st.player_out_of_car_since_ms = now;
                }
            } else {
                st.player_out_of_car_since_ms = 0;
            }
            let exited_sustained = st.player_out_of_car_since_ms != 0 && now.saturating_sub(st.player_out_of_car_since_ms) >= 600;
            if lost_entity || exited_sustained {
                let (d_opt, p_opt) =
                    if is_vehicle_live(st.client_veh) { find_vehicle_front_occupants(st.client_veh) } else { (None, None) };
                tracing::info!(
                    "intimacy[escort]: exited client vehicle during ride -> cancelling job (lost={lost_entity} in_veh={in_veh:#x?} drv={d_opt:#x?} pass={p_opt:#x?} c_in_veh={:#x?})",
                    ped_current_vehicle(st.client_ped)
                );
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d_spot = vpos.dist_2d(st.secluded_spot);
                let (driver_opt, _) = find_vehicle_front_occupants(st.client_veh);
                let player_driving = driver_opt == Some(player);

                if now.saturating_sub(st.last_car_check_ms) >= 250 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }

                if p_secondary {
                    st.park_early_requested = true;
                }

                let arrived_at_spot = d_spot <= 20.0;
                let player_parked = player_driving
                    && st.car_still_since_ms != 0
                    && now.saturating_sub(st.car_still_since_ms) >= 1_200
                    && now.saturating_sub(st.client_entered_phase_ms) >= 4_000;
                let ride_timeout = now.saturating_sub(st.client_entered_phase_ms) >= 90_000;

                if arrived_at_spot || st.park_early_requested || player_parked || ride_timeout {
                    st.solicit = SolicitPhase::Parking;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.car_still_since_ms = 0;
                    set_desired_objective(&mut st, Some("Parking for your session..."));
                    tracing::info!(
                        "intimacy[escort]: transitioning to Parking (arrived={arrived_at_spot}, early={}, player_parked={player_parked}, d={d_spot:.1}m)",
                        st.park_early_requested
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if !player_driving
                    && !is_ped_task_active(st.client_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    && now.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::Parking => {
            if !is_ped_live(st.client_ped)
                || is_ped_dead_or_dying(st.client_ped)
                || !is_vehicle_live(st.client_veh)
                || in_veh != Some(st.client_veh)
            {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                if now.saturating_sub(st.last_car_check_ms) >= 200 {
                    let dt = (now.saturating_sub(st.last_car_check_ms) as f32 / 1000.0).max(0.05);
                    let speed = vpos.dist(st.last_car_pos) / dt;
                    st.last_car_pos = vpos;
                    st.last_car_check_ms = now;
                    if speed <= 0.45 {
                        if st.car_still_since_ms == 0 {
                            st.car_still_since_ms = now;
                        }
                    } else {
                        st.car_still_since_ms = 0;
                    }
                }
                let settled = st.car_still_since_ms != 0 && now.saturating_sub(st.car_still_since_ms) >= 600;
                let force_settle = now.saturating_sub(st.client_entered_phase_ms) >= 5_000;
                if settled || force_settle {
                    st.solicit = SolicitPhase::AtSecludedSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.spot_walked_out = false;
                    st.last_spot_group_check_ms = 0;
                    st.taxi_ride_flags_applied = false;
                    st.pending_clear_player_ride_flags = true;
                    st.desired_blip_pos = None;
                    st.blip_wants_route = false;
                    if let Some(cpos) = entity_world_pos(st.client_ped) {
                        if let Some((front, sec)) =
                            furniture::solve_parked_car_targets_now(st.client_veh, player, st.client_ped, ppos, cpos)
                        {
                            st.spot_primary_target = Some(front);
                            st.spot_secondary_target = sec;
                        }
                    }
                    set_desired_objective(
                        &mut st,
                        Some(
                            "Start inside the car, or step out and lead the ~COLOR_MISSION_SIDE~client~s~ to a spot (hood, wall, or street).",
                        ),
                    );
                    undress::request_toast(
                        "SECLUDED SPOT",
                        "Start in the car, or step out so he follows you to the hood, a wall, or the street!",
                        4.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: car parked cleanly (settled={settled}, force={force_settle}) -> AtSecludedSpot (secondary={:?})",
                        st.spot_secondary_target.map(|t| t.kind),
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::AtSecludedSpot => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let d_client = ppos.dist_2d(cpos);
                let client_veh_now = ped_current_vehicle(st.client_ped);

                if d_client > 65.0 {
                    tracing::info!("intimacy[escort]: Lucia walked >65m away at secluded spot -> releasing client");
                    release_client_inner(&mut st, true, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if in_veh == Some(st.client_veh) && is_vehicle_live(st.client_veh) {
                    st.spot_walked_out = false;
                    st.desired_blip_pos = None;
                    if client_veh_now == Some(st.client_veh) {
                        if now.saturating_sub(st.last_car_check_ms) >= 400 || st.spot_primary_target.is_none() {
                            st.last_car_check_ms = now;
                            if let Some((front, sec)) =
                                furniture::solve_parked_car_targets_now(st.client_veh, player, st.client_ped, ppos, cpos)
                            {
                                st.spot_primary_target = Some(front);
                                st.spot_secondary_target = sec;
                            }
                        }
                        if p_secondary {
                            if let Some(front) = st.spot_primary_target {
                                st.pending_launch_scene = Some(Some(front));
                            }
                        } else if p_cancel {
                            if let Some(sec) = st.spot_secondary_target {
                                st.pending_launch_scene = Some(Some(sec));
                            }
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                } else if in_veh.is_none() {
                    if !st.spot_walked_out {
                        st.spot_walked_out = true;
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                        st.client_exited_car_cmd_sent = false;
                        st.last_spot_group_check_ms = 0;
                        set_desired_objective(
                            &mut st,
                            Some(
                                "Lead the ~COLOR_MISSION_SIDE~client~s~ to the car hood, a wall, or any street spot and press [Y/E].",
                            ),
                        );
                        tracing::info!(
                            "intimacy[escort]: Lucia stepped out at secluded spot -> client exiting & following on foot"
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    st.desired_blip_pos = Some((cpos, "Client", false));

                    if client_veh_now.is_none() {
                        let in_interior = get_interior_at_coords(ppos) != 0;
                        let ctx = furniture::scan_context_targets(
                            player,
                            st.client_ped,
                            ppos,
                            entity_yaw(player),
                            cpos,
                            in_interior,
                            None,
                            None,
                            now,
                        );
                        st.spot_primary_target = ctx.map(|(p, _)| p);
                        st.spot_secondary_target = ctx.and_then(|(_, s)| s);

                        if p_primary && d_client <= 6.5 {
                            st.walk_up_launch_ready = false;
                            st.pending_launch_scene = Some(st.spot_primary_target);
                        } else if p_cancel {
                            tracing::info!(
                                "intimacy[escort]: Lucia cancelled at secluded spot -> dismissing client without payout"
                            );
                            let walk_up = st.walk_up_handle.is_some();
                            release_client_inner(&mut st, true, now);
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                            undress::request_toast(
                                "STREET CLIENT",
                                if walk_up {
                                    "You called it off. The client is leaving."
                                } else {
                                    "You called it off. Client is heading back to his car."
                                },
                                3.0,
                            );
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                }
            }
        }
        SolicitPhase::InScene => {}
        SolicitPhase::PayoutAndDismiss => {
            if st.pending_payout_usd == 0 && now.saturating_sub(st.client_entered_phase_ms) >= 1_800 {
                release_client_inner(&mut st, true, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
        }
    }

    if !club_owns_prompts {
        let handed_back = st.was_club_owned;
        st.was_club_owned = false;
        let (want_p, want_s, want_c) = compute_desired_prompts(&st, ppos, in_veh, companion_active, paying_client_active);
        set_desired_prompts(&mut st, want_p, want_s, want_c);
        if handed_back {
            st.prompts_dirty = true;
        }
    } else {
        st.was_club_owned = true;
        st.prompt_primary = None;
        st.prompt_secondary = None;
        st.prompt_cancel = None;
        st.prompts_dirty = false;
    }

    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    if st.anim_req.is_some_and(|r| !r.dispatched && !r.dict_loaded)
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.pending_clear_player_ride_flags
        || st.pending_release_model_req
        || st.prompts_dirty
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
    {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn show_on_a_date_notice() {
    undress::request_toast("ON A DATE", "You can't look for clients while you're on a date.", 3.0);
}

fn compute_desired_prompts(
    st: &EscortState,
    ppos: Vec3,
    in_veh: Option<usize>,
    companion_active: bool,
    paying_client_active: bool,
) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
    if companion_active {
        if !paying_client_active {
            return (None, None, None);
        }
        return match st.dance_mode {
            DanceMode::Pole { .. } => (
                Some("Next Pole Move"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Stop Dancing"),
            ),
            DanceMode::StreetTwerk => (
                Some("Next Dance Style"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Finish Show"),
            ),
            DanceMode::None if in_veh.is_none() && st.nearby_pole.is_some() => (Some("Dance on Pole for Client"), None, None),
            _ => (None, None, None),
        };
    }
    match st.solicit {
        SolicitPhase::ClientWaiting => {
            let near_client = (st.client_ped != 0 && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 4.8))
                || (st.client_veh != 0 && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 4.8));
            if in_veh.is_none() && near_client {
                return (Some("Negotiate with Client"), Some("Wave Client Off"), None);
            }
        }
        SolicitPhase::FollowToCar => {
            if in_veh.is_none() && st.client_veh != 0 && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 5.5)
            {
                return (Some("Get In Passenger Seat"), None, None);
            }
            return (None, None, None);
        }
        SolicitPhase::DrivingToSpot => {
            if in_veh == Some(st.client_veh) && !st.park_early_requested {
                return (None, Some("Tell Client to Park Here"), None);
            }
            return (None, None, None);
        }
        SolicitPhase::AtSecludedSpot => {
            if in_veh == Some(st.client_veh) && st.client_ped != 0 && ped_current_vehicle(st.client_ped) == Some(st.client_veh) {
                let sec_label = match st.spot_secondary_target.map(|t| t.kind) {
                    Some(FurnitureKind::TruckBed) => Some("Truck Bed with Client"),
                    Some(FurnitureKind::CarRear) => Some("Backseat with Client"),
                    _ => None,
                };
                return (None, Some("Front Seat with Client"), sec_label);
            }
            if in_veh.is_none()
                && st.client_ped != 0
                && ped_current_vehicle(st.client_ped).is_none()
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 6.5)
            {
                let prim_label = match st.spot_primary_target.map(|t| t.kind) {
                    Some(FurnitureKind::CarHood) => "Use Car Hood with Client",
                    Some(FurnitureKind::CarTrunk) => "Use Car Trunk with Client",
                    Some(FurnitureKind::TruckBed) => "Use Truck Bed with Client",
                    Some(FurnitureKind::CarSide) => "Use Car Side with Client",
                    Some(FurnitureKind::Wall) => "Use Wall with Client",
                    Some(FurnitureKind::Bed) => "Use Bed with Client",
                    Some(FurnitureKind::Couch) => "Use Couch with Client",
                    Some(FurnitureKind::Chair) => "Use Chair with Client",
                    Some(FurnitureKind::Table) => "Use Table with Client",
                    Some(FurnitureKind::Counter) => "Use Counter with Client",
                    _ => "Start with Client",
                };
                return (Some(prim_label), None, Some("Cancel & Send Client Away"));
            }
            return (None, None, None);
        }
        SolicitPhase::Negotiating | SolicitPhase::Parking | SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss => {
            return (None, None, None);
        }
        SolicitPhase::Idle
        | SolicitPhase::Soliciting
        | SolicitPhase::SpawningClient
        | SolicitPhase::ClientApproaching
        | SolicitPhase::ClientWalkingToPlayer => {}
    }

    match st.dance_mode {
        DanceMode::Pole { .. } => (
            Some("Next Pole Move"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Dancing"),
        ),
        DanceMode::StreetTwerk => (
            Some("Next Twerk Style"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Twerking"),
        ),
        DanceMode::None => {
            if in_veh.is_none() && st.nearby_pole.is_some() {
                (Some("Dance on Pole"), None, None)
            } else {
                (None, None, None)
            }
        }
    }
}

pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let Ok(mut st) = STATE.lock() else {
        return;
    };

    unsafe { validate_walk_up_locked(&mut st, now_ms) };

    if st.prompts_dirty && !crate::strip_club::owns_escort_prompts() {
        if crate::prompt::set_escort_prompts(st.prompt_primary, st.prompt_secondary, st.prompt_cancel) {
            st.prompts_dirty = false;
        } else {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    match st.desired_objective.as_deref() {
        Some(text) => {
            let changed = text != st.last_objective_sent;
            let refresh = now_ms.saturating_sub(st.last_objective_ms) >= 45_000;
            if changed || refresh {
                if set_native_objective_text(text, 90_000) {
                    st.last_objective_sent = text.to_owned();
                    st.last_objective_ms = now_ms;
                }
            }
        }
        None => {
            if !st.last_objective_sent.is_empty() {
                clear_native_objective_text();
                st.last_objective_sent.clear();
                st.last_objective_ms = 0;
            }
        }
    }

    match st.desired_blip_pos {
        Some((pos, label, want_route)) => {
            if st.blip_handle == 0 {
                let sprite = joaat("blip_ambient_partner");
                let id = unsafe { create_native_blip_at_coords_locked(pos, BLIP_STYLE_OBJECTIVE, sprite, label) };
                if id != 0 {
                    st.blip_handle = id;
                    st.last_blip_update_ms = now_ms;
                    if want_route {
                        unsafe {
                            add_native_blip_modifier_locked(id, BLIP_MODIFIER_GPS_WAYPOINT);
                            set_native_gps_blip_locked(id);
                            set_native_blip_route_locked(id);
                        }
                        st.blip_wants_route = true;
                    }
                    tracing::info!(
                        "intimacy[escort]: created native companion blip_id={id} label='{label}' route={want_route} pos=({:.1},{:.1},{:.1})",
                        pos.x,
                        pos.y,
                        pos.z
                    );
                }
            } else if now_ms.saturating_sub(st.last_blip_update_ms) >= 250 {
                st.last_blip_update_ms = now_ms;
                unsafe { set_native_blip_coords_locked(st.blip_handle, pos) };
                if want_route && !st.blip_wants_route {
                    unsafe {
                        add_native_blip_modifier_locked(st.blip_handle, BLIP_MODIFIER_GPS_WAYPOINT);
                        set_native_gps_blip_locked(st.blip_handle);
                        set_native_blip_route_locked(st.blip_handle);
                    }
                    st.blip_wants_route = true;
                }
            }
        }
        None => {
            if st.blip_handle != 0 {
                let id = st.blip_handle;
                st.blip_handle = 0;
                st.blip_wants_route = false;
                unsafe {
                    clear_native_blip_route_locked();
                    set_native_gps_blip_locked(0);
                    remove_native_blip_locked(id);
                }
            }
        }
    }

    if st.pending_release_model_req {
        st.pending_release_model_req = false;
        if let Some(ref mut req) = st.spawn_model_req {
            unsafe { req.release_locked() };
        }
        st.spawn_model_req = None;
    }

    if st.solicit == SolicitPhase::SpawningClient && st.spawn_target_veh != 0 {
        let target_veh = st.spawn_target_veh;
        if !is_vehicle_live(target_veh) {
            st.spawn_target_veh = 0;
            st.start_soliciting(now_ms);
        } else {
            let arch = STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
            let model_idx_opt = st.spawn_model_req.as_mut().and_then(|req| unsafe { req.poll_ready_locked(arch.model_key) });
            if let Some(model_idx) = model_idx_opt {
                let mut look_ready = false;
                if !st.spawn_look_checked {
                    st.spawn_look_checked = true;
                    let look = find_model_look_by_outfit(model_idx, arch.outfit_id).or_else(|| default_model_look(model_idx, 0));
                    st.spawn_look12 = look;
                    if let Some(l) = look {
                        if has_look_loaded(model_idx, &l) {
                            look_ready = true;
                        } else {
                            undress::request_preload_look(model_idx, l);
                            st.spawn_look_wait_ms = 0;
                        }
                    } else {
                        look_ready = true;
                    }
                } else if let Some(l) = st.spawn_look12 {
                    if st.spawn_look_wait_ms == 0 {
                        if let Some((resolved, loaded_now)) = undress::take_preloaded_look(model_idx) {
                            st.spawn_look12 = Some(resolved);
                            if loaded_now {
                                look_ready = true;
                            } else {
                                st.spawn_look_wait_ms = now_ms.max(1);
                            }
                        }
                    } else if has_look_loaded(model_idx, &l) || now_ms.saturating_sub(st.spawn_look_wait_ms) >= 1_500 {
                        look_ready = true;
                    }
                } else {
                    look_ready = true;
                }

                if look_ready {
                    if let Some(vpos) = entity_world_pos(target_veh) {
                        let vyaw = entity_yaw(target_veh);
                        let spawn_pt = Vec3::new(vpos.x, vpos.y, vpos.z + 0.5);
                        if let Some(ped) = unsafe { spawn_world_ped_stock_locked(model_idx, spawn_pt, vyaw, st.spawn_look12) } {
                            let unlocked = unsafe { unlock_vehicle_doors_locked(target_veh) };
                            let seated = unsafe { set_ped_into_vehicle_locked(ped, target_veh, -1) };
                            let (rb, ra, blk) = unsafe { configure_escort_client_ped_locked(ped, true) };
                            unsafe {
                                let _ = set_ped_config_flag_locked(ped, 180, false);
                            }
                            undress::set_protected_escort_entities(ped, target_veh);
                            undress::register_ped_male_nude_profile(ped, arch.nude_profile);
                            undress::request_preload_male_files(ped);

                            let ppos = local_player_ped().and_then(entity_world_pos).unwrap_or(vpos);
                            st.client_ped = ped;
                            st.client_veh = target_veh;
                            st.client_configured = true;
                            st.client_exited_car_cmd_sent = false;
                            st.pending_player_board_car = false;
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.pullup_pos = compute_curb_pullup(ppos, vpos);
                            st.solicit = SolicitPhase::ClientApproaching;
                            st.client_entered_phase_ms = now_ms;
                            st.last_drive_cmd_ms = 0;
                            st.last_car_pos = vpos;
                            st.last_car_check_ms = now_ms;
                            st.car_still_since_ms = 0;
                            st.desired_blip_pos = Some((vpos, "Client", false));
                            set_desired_objective(
                                &mut st,
                                Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over."),
                            );
                            undress::request_toast(
                                "CLIENT APPROACHING",
                                &format!("{} spotted you and is pulling up!", arch.name),
                                3.5,
                            );
                            tracing::info!(
                                "intimacy[escort]: spawned persistent companion '{}' ped={ped:#x} into veh={target_veh:#x} dist={:.1}m unlocked={unlocked} seated={seated} rel={rb:#x}->{ra:#x} blk={blk}",
                                arch.name,
                                ppos.dist_2d(vpos)
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[escort]: spawn_world_ped_stock_locked failed for '{}' (model_idx={model_idx}) -> resuming Soliciting",
                                arch.name
                            );
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.start_soliciting(now_ms);
                        }
                    }
                }
            }
        }
    }

    if st.pending_stop_anim.is_some() || st.pending_clear_player_tasks || st.pending_pole_exit.is_some() {
        HAS_TID0_WORK.store(true, Ordering::Release);
    }

    if st.pending_pole_renudge_at_ms != 0 && now_ms >= st.pending_pole_renudge_at_ms {
        st.pending_pole_renudge_at_ms = 0;
        if matches!(st.dance_mode, DanceMode::Pole { .. }) && !st.anim_req.is_some_and(|r| !r.dispatched) {
            queue_move_anim(&mut st, now_ms);
        }
    }

    let want_pole_cam = if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        if is_first_person_view_active() {
            None
        } else {
            local_player_ped().filter(|&p| ped_current_vehicle(p).is_none()).map(|player| (player, pole_pos, floor_z))
        }
    } else {
        None
    };
    if let Some((player, pole_pos, floor_z)) = want_pole_cam {
        let ppos = entity_world_pos(player).unwrap_or(pole_pos);
        let body = entity_bone_world_pos(player, joaat("SKEL_Spine2"))
            .or_else(|| entity_bone_world_pos(player, joaat("SKEL_Pelvis")))
            .unwrap_or(Vec3::new(ppos.x, ppos.y, floor_z + 1.0));
        let target_focus = Vec3::new(
            pole_pos.x + (body.x - pole_pos.x) * 0.40,
            pole_pos.y + (body.y - pole_pos.y) * 0.40,
            body.z.clamp(floor_z + 0.50, floor_z + 2.35),
        );
        let is_club = crate::strip_club::is_on_shift()
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES.iter().any(|sp| pole_pos.dist_2d(*sp) < 25.0);
        if !st.pole_cam_initialized {
            let default_dist = if is_club { 1.80 } else { 1.65 };
            let mut init_yaw = 0.0f32;
            let mut init_pitch = 0.08f32;
            let mut init_dist = default_dist;
            let mut init_fov = 45.0f32;
            if let Some((gpos, gfwd, gfov)) = gameplay_cam_frame() {
                let dx = gpos.x - target_focus.x;
                let dy = gpos.y - target_focus.y;
                let dz = gpos.z - target_focus.z;
                let hdist = dx.hypot(dy);
                if hdist > 0.25 && hdist < 10.0 {
                    init_yaw = dx.atan2(dy);
                    init_pitch = (dz / hdist.max(0.25)).atan().clamp(-0.35, 0.55);
                    init_dist = gpos.dist(target_focus).clamp(1.55, 1.95);
                } else if gfwd.x.hypot(gfwd.y) > 0.05 {
                    init_yaw = (-gfwd.x).atan2(-gfwd.y);
                }
                if gfov.is_finite() && gfov >= 35.0 && gfov <= 65.0 {
                    init_fov = gfov.clamp(44.0, 48.0);
                }
            }
            st.pole_cam_yaw = init_yaw;
            st.pole_cam_pitch = init_pitch;
            st.pole_cam_dist = init_dist;
            st.pole_cam_fov = init_fov;
            st.pole_cam_smooth_focus = target_focus;
            st.pole_cam_smooth_dist = init_dist;
            st.pole_cam_wall_dist = init_dist;
            st.pole_cam_ceiling_z = floor_z + 4.80;
            st.pole_cam_last_probe_ms = 0;
            st.pole_cam_delta_yaw = 0.0;
            st.pole_cam_delta_pitch = 0.0;
            st.pole_cam_delta_dist = 0.0;
            st.pole_cam_initialized = true;
        }

        st.pole_cam_yaw += st.pole_cam_delta_yaw;
        st.pole_cam_pitch = (st.pole_cam_pitch + st.pole_cam_delta_pitch).clamp(-0.42, 0.68);
        st.pole_cam_dist = (st.pole_cam_dist + st.pole_cam_delta_dist).clamp(1.20, 2.35);
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;

        if st.pole_cam_smooth_focus.dist(target_focus) > 3.5 {
            st.pole_cam_smooth_focus = target_focus;
        } else {
            let f = st.pole_cam_smooth_focus;
            st.pole_cam_smooth_focus = Vec3::new(
                f.x + (target_focus.x - f.x) * 0.22,
                f.y + (target_focus.y - f.y) * 0.22,
                f.z + (target_focus.z - f.z) * 0.16,
            );
        }

        if st.pole_cam_last_probe_ms == 0 || now_ms.saturating_sub(st.pole_cam_last_probe_ms) >= 100 {
            st.pole_cam_last_probe_ms = now_ms;
            let back_xy = Vec3::new(st.pole_cam_yaw.sin(), st.pole_cam_yaw.cos(), 0.0);
            let (ceil_z, wall_d) =
                probe_pole_cam_clearance(pole_pos, floor_z, st.pole_cam_smooth_focus, back_xy, st.pole_cam_dist);
            st.pole_cam_ceiling_z = ceil_z;
            st.pole_cam_wall_dist = wall_d;
        }
        let target_dist = st.pole_cam_wall_dist.min(st.pole_cam_dist).clamp(1.15, 2.35);
        st.pole_cam_smooth_dist += (target_dist - st.pole_cam_smooth_dist) * 0.18;

        let cam_pos = compute_pole_script_cam_pose(
            st.pole_cam_smooth_focus,
            floor_z,
            st.pole_cam_ceiling_z,
            st.pole_cam_yaw,
            st.pole_cam_pitch,
            st.pole_cam_smooth_dist,
        );

        let mut newly_created = false;
        if st.pole_cam_id < 0 || !unsafe { script_cam_exists_locked(st.pole_cam_id) } {
            let id = unsafe { script_cam_create_locked() };
            if id >= 0 {
                st.pole_cam_id = id;
                newly_created = true;
            }
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_configure_locked(st.pole_cam_id, cam_pos, st.pole_cam_smooth_focus, st.pole_cam_fov, 0.08);
            }
            if !st.pole_cam_rendering || newly_created {
                unsafe {
                    script_cam_set_active_locked(st.pole_cam_id, true);
                    script_cam_render_locked(true, true, 250);
                }
                st.pole_cam_rendering = true;
                POLE_CAM_ACTIVE.store(true, Ordering::Release);
                tracing::info!(
                    "intimacy[pole-cam]: activated native DEFAULT_SCRIPTED_CAMERA id={} dist={:.2}m fov={:.1} ceil_z={:.2} club={}",
                    st.pole_cam_id,
                    st.pole_cam_smooth_dist,
                    st.pole_cam_fov,
                    st.pole_cam_ceiling_z,
                    is_club
                );
            }
        }
    } else if st.pole_cam_id >= 0 || st.pole_cam_rendering {
        POLE_CAM_ACTIVE.store(false, Ordering::Release);
        if st.pole_cam_rendering {
            unsafe { script_cam_render_locked(false, true, 250) };
            st.pole_cam_rendering = false;
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_set_active_locked(st.pole_cam_id, false);
                script_cam_destroy_locked(st.pole_cam_id);
            }
            tracing::info!("intimacy[pole-cam]: released native DEFAULT_SCRIPTED_CAMERA id={}", st.pole_cam_id);
            st.pole_cam_id = -1;
        }
        st.pole_cam_initialized = false;
    }

    if let Some(mut req) = st.anim_req {
        if !req.dispatched && !req.dict_loaded {
            let mut advance_to_next = false;
            if unsafe { has_current_script_handler_locked() } {
                if !req.dict_requested {
                    if !unsafe { does_anim_dict_exist_locked(req.dict_hash) } {
                        tracing::warn!(
                            "intimacy[dance]: anim dict '{}' ({:#010x}) not found in fwAnimManager — skipping to next move",
                            req.dict_name,
                            req.dict_hash
                        );
                        advance_to_next = true;
                    } else {
                        unsafe { request_anim_dict_locked(req.dict_hash) };
                        req.dict_requested = true;
                        req.requested_ms = now_ms;
                    }
                } else if unsafe { has_anim_dict_loaded_locked(req.dict_hash) } {
                    let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                    if clip_ptr == 0 {
                        tracing::warn!(
                            "intimacy[dance]: clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                            req.clip_name,
                            req.clip_hash,
                            req.dict_name
                        );
                        advance_to_next = true;
                    } else {
                        req.dict_loaded = true;
                        HAS_TID0_WORK.store(true, Ordering::Release);
                    }
                } else if now_ms.saturating_sub(req.requested_ms) >= 2_500 {
                    tracing::warn!("intimacy[dance]: timed out streaming dict '{}' — skipping to next move", req.dict_name);
                    advance_to_next = true;
                }
            }
            if advance_to_next {
                let rem = req.attempts_remaining.saturating_sub(1);
                if rem > 0 {
                    let bank = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES,
                        DanceMode::StreetTwerk => TWERK_MOVES,
                        DanceMode::None => &[],
                    };
                    if !bank.is_empty() {
                        st.move_idx = (st.move_idx + 1) % bank.len();
                        let mv = bank[st.move_idx];
                        st.anim_req = Some(AnimRequest {
                            dict_hash: mv.resolved_dict_hash(),
                            clip_hash: joaat(mv.clip),
                            label: mv.label,
                            dict_name: mv.dict,
                            clip_name: mv.clip,
                            looping: mv.looping,
                            requested_ms: now_ms,
                            dispatched_ms: 0,
                            dict_requested: false,
                            dict_loaded: false,
                            dispatched: false,
                            attempts_remaining: rem,
                        });
                    } else {
                        st.anim_req = None;
                    }
                } else {
                    tracing::warn!("intimacy[dance]: exhausted all clips in bank without a live match");
                    st.anim_req = None;
                }
            } else {
                st.anim_req = Some(req);
            }
        } else if req.dispatched
            && !req.looping
            && matches!(st.dance_mode, DanceMode::Pole { .. })
            && now_ms.saturating_sub(req.dispatched_ms) >= 500
        {
            if let Some(player) = local_player_ped() {
                if !unsafe { is_script_task_active_locked(player, TASK_ID_SCRIPTED_ANIM) } {
                    let next_idx = (st.move_idx + 1) % POLE_MOVES.len();
                    tracing::info!(
                        "intimacy[pole]: non-looping move '{}' finished -> auto-advancing to '{}'",
                        req.label,
                        POLE_MOVES[next_idx].label
                    );
                    st.move_idx = next_idx;
                    queue_move_anim(&mut st, now_ms);
                }
            }
        }
    }

    if st.pending_payout_usd > 0 {
        let amt = st.pending_payout_usd;
        st.pending_payout_usd = 0;
        let res = unsafe { add_player_cash_locked(amt) };
        play_text_alert_sound();
        if let Some(r) = res {
            st.pending_cash_verify = Some(PendingEscortCashVerify {
                before: r.before,
                added_usd: amt,
                op_id: r.op_id,
                verify_at_ms: now_ms.saturating_add(450),
            });
            let display_bal = if r.before.is_sp_inv {
                r.after_immediate.sp_96f2.max(r.before.sp_96f2 + amt as i64)
            } else {
                r.after_immediate.total.max(r.before.total + amt as i64)
            };
            undress::request_toast("ESCORT PAYOUT", &format!("Client paid you +${amt} (Cash: ${display_bal})"), 4.5);
        } else {
            tracing::warn!("intimacy[escort]: add_player_cash_locked(+${amt}) returned None");
        }
    }

    if let Some(pv) = st.pending_cash_verify {
        if now_ms >= pv.verify_at_ms {
            st.pending_cash_verify = None;
            if local_player_ped().is_some_and(is_ped_live) {
                unsafe { refresh_native_hud_cash_locked() };
                if let Some(after) = unsafe { snapshot_player_cash_locked() } {
                    let d_wallet = after.sp_96f2 - pv.before.sp_96f2;
                    let d_total = after.total - pv.before.total;
                    tracing::info!(
                        "intimacy[cash]: verified escort payout (+${}, op_id=0x{:08X}): Wallet {} -> {} (delta={:+}), total {} -> {} (delta={:+}) is_sp={}",
                        pv.added_usd,
                        pv.op_id,
                        pv.before.sp_96f2,
                        after.sp_96f2,
                        d_wallet,
                        pv.before.total,
                        after.total,
                        d_total,
                        after.is_sp_inv,
                    );
                }
            }
        }
    }

    if st.pending_clear_player_ride_flags {
        st.pending_clear_player_ride_flags = false;
        if let Some(player) = local_player_ped() {
            unsafe {
                let _ = set_ped_config_flag_locked(player, 539, false);
                let _ = set_ped_passenger_opt_locked(player, 3, false, 1);
            }
        }
    }

    if let Some((ped, veh)) = st.pending_dismiss_client.take() {
        if veh != 0 && is_vehicle_live(veh) {
            unsafe {
                let _ = set_vehicle_lock_flag_locked(veh, 44, false);
                let _ = set_vehicle_exclusive_driver_locked(veh, None, 0);
                let _ = set_vehicle_individual_door_lock_locked(veh, 0, 1);
                let _ = set_vehicle_individual_door_lock_locked(veh, 1, 1);
            }
        }
        if is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            unsafe {
                let _ = remove_ped_from_group_locked(ped);
                let _ = set_ped_config_flag_locked(ped, 180, false);
            }
            if veh != 0 && is_vehicle_live(veh) {
                if ped_current_vehicle(ped) == Some(veh) {
                    unsafe {
                        let _ = clear_ped_tasks_real_locked(ped);
                        task_vehicle_drive_wander_locked(ped, veh, 15.0, DRIVING_MODE_TAXI);
                    }
                } else {
                    unsafe {
                        task_enter_vehicle_locked(ped, veh, 20_000, -1, 1.0, 0x1000);
                    }
                }
            } else {
                unsafe {
                    task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                }
            }
        }
    }

    let c_ped = st.client_ped;
    let c_veh = st.client_veh;
    if st.walk_up_handle.is_some() {
        unsafe { pump_walk_up_locked(&mut st, now_ms) };
    } else if c_ped != 0 && is_ped_live(c_ped) && c_veh != 0 && is_vehicle_live(c_veh) {
        if !st.client_configured {
            st.client_configured = true;
            let (rb, ra, blk) = unsafe {
                if c_veh != 0 {
                    let _ = unlock_vehicle_doors_locked(c_veh);
                }
                let rel = configure_escort_client_ped_locked(c_ped, true);
                let _ = set_ped_config_flag_locked(c_ped, 180, false);
                let _ = clear_ped_tasks_real_locked(c_ped);
                rel
            };
            tracing::info!(
                "intimacy[escort]: configured client ped={c_ped:#x} with Taxi neutral rel=0x{rb:08x}->0x{ra:08x} block_events={blk}"
            );
        }
        match st.solicit {
            SolicitPhase::ClientApproaching => {
                let driving = unsafe { is_script_task_active_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                if st.last_drive_cmd_ms == 0 || (!driving && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500) {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.pullup_pos,
                            11.0,
                            DRIVING_MODE_TAXI,
                            0,
                            12.0,
                            3.5,
                        )
                    };
                    let st_after = unsafe { get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                    tracing::info!(
                        "intimacy[escort]: Taxi TASK_VEHICLE_DRIVE_TO_COORD pullup client={c_ped:#x} veh={c_veh:#x} dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={st_after}",
                        st.pullup_pos.x,
                        st.pullup_pos.y,
                        st.pullup_pos.z
                    );
                }
            }
            SolicitPhase::ClientWalkingToPlayer => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    } else {
                        let car_slow = st.car_still_since_ms != 0 && now_ms.saturating_sub(st.car_still_since_ms) >= 350;
                        let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                        let ready_to_exit = car_slow || elapsed >= 1_600;
                        if ready_to_exit
                            && (!st.client_exited_car_cmd_sent || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_800)
                        {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe { task_leave_vehicle_locked(c_ped, c_veh, 0) };
                            tracing::info!("intimacy[escort]: TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}");
                        }
                    }
                } else {
                    let since = now_ms.saturating_sub(st.last_drive_cmd_ms);
                    let moving = is_ped_task_active(c_ped, TASK_ID_CONTROL_MOVEMENT);
                    if st.last_drive_cmd_ms == 0 || (!moving && since >= 900) || since >= 2_500 {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            task_follow_nav_mesh_to_coord_locked(c_ped, st.walk_target_pos, 1.25, -1, 1.5, st.walk_target_yaw)
                        };
                        tracing::info!(
                            "intimacy[escort]: client walking to Lucia target=({:.1},{:.1},{:.1}) yaw={:.2} ok={ok}",
                            st.walk_target_pos.x,
                            st.walk_target_pos.y,
                            st.walk_target_pos.z,
                            st.walk_target_yaw
                        );
                    }
                }
            }
            SolicitPhase::ClientWaiting | SolicitPhase::Negotiating => {
                if ped_current_vehicle(c_ped) == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 60.0, true);
                            }
                        }
                    }
                } else if let Some(player) = local_player_ped() {
                    let facing = unsafe { is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY) };
                    if st.last_drive_cmd_ms == 0 || (!facing && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 1_500) {
                        let first_cmd = st.last_drive_cmd_ms == 0;
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe { task_turn_ped_to_face_entity_locked(c_ped, player, 25_000) };
                        if first_cmd {
                            tracing::info!("intimacy[escort]: client standing & facing Lucia ped={c_ped:#x} ok={ok}");
                        }
                    }
                }
            }
            SolicitPhase::FollowToCar => {
                let client_enter_st = unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) };
                let client_entering = matches!(client_enter_st, 0 | 1);
                st.client_enter_task_active = client_entering;

                let player_opt = local_player_ped();
                let player_enter_st =
                    player_opt.map(|p| unsafe { get_script_task_status_locked(p, TASK_ID_ENTER_VEHICLE) }).unwrap_or(7);
                let player_entering = matches!(player_enter_st, 0 | 1);
                st.player_enter_task_active = player_entering;

                let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                if ped_current_vehicle(c_ped) != Some(c_veh) {
                    if elapsed < 1_800 {
                        if let Some(player) = player_opt {
                            let facing = unsafe { is_script_task_active_locked(c_ped, TASK_ID_TURN_TO_FACE_ENTITY) };
                            if !facing {
                                unsafe {
                                    let _ = task_turn_ped_to_face_entity_locked(c_ped, player, 3_000);
                                }
                            }
                        }
                    } else if elapsed >= 28_000 {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe { set_ped_into_vehicle_locked(c_ped, c_veh, -1) };
                        tracing::info!("intimacy[escort]: client door-blocked safeguard SET_PED_INTO_VEHICLE(-1) ok={ok}");
                    } else if !client_entering
                        && (st.last_drive_cmd_ms == 0 || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 3_000)
                    {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            task_enter_vehicle_locked(c_ped, c_veh, 20_000, -1, 1.0, 0x1000)
                        };
                        let st_after = unsafe { get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE) };
                        st.client_enter_task_active = matches!(st_after, 0 | 1);
                        let d_to_veh =
                            entity_world_pos(c_ped).zip(entity_world_pos(c_veh)).map(|(cp, vp)| cp.dist_2d(vp)).unwrap_or(-1.0);
                        let lock_st = vehicle_door_lock_state(c_veh).unwrap_or(99);
                        tracing::info!(
                            "intimacy[escort]: client walking back to driver seat ped={c_ped:#x} veh={c_veh:#x} d_veh={d_to_veh:.1}m lock={lock_st} ok={ok} status_0x30={client_enter_st}->{st_after}"
                        );
                    }
                } else if !client_entering {
                    if !st.driver_door_locked {
                        st.driver_door_locked = true;
                        st.taxi_ride_flags_applied = true;
                        unsafe {
                            let _ = set_vehicle_lock_flag_locked(c_veh, 44, true);
                            let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 0, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 1, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 2, 1);
                            let _ = set_vehicle_individual_door_lock_locked(c_veh, 3, 1);
                            let _ = set_ped_config_flag_locked(c_ped, 180, true);
                            if let Some(player) = player_opt {
                                let _ = set_ped_config_flag_locked(player, 539, true);
                                let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                            }
                        }
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                        tracing::info!(
                            "intimacy[escort]: client seated & waiting patiently (Taxi lock flag 44 + exclusive driver, all doors unlocked, parked)"
                        );
                    }
                }

                if st.pending_player_board_car {
                    st.pending_player_board_car = false;
                    if let Some(player) = player_opt {
                        if ped_current_vehicle(player) != Some(c_veh) && !player_entering {
                            if !st.taxi_ride_flags_applied {
                                st.taxi_ride_flags_applied = true;
                                unsafe {
                                    let _ = set_ped_config_flag_locked(player, 539, true);
                                    let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                                    let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                                }
                            }
                            let ok = unsafe { task_enter_vehicle_locked(player, c_veh, 20_000, 0, 1.0, 0x41) };
                            let st_after = unsafe { get_script_task_status_locked(player, TASK_ID_ENTER_VEHICLE) };
                            st.player_enter_task_active = matches!(st_after, 0 | 1);
                            tracing::info!(
                                "intimacy[escort]: Lucia boarding front passenger seat veh={c_veh:#x} ok={ok} status_0x30={player_enter_st}->{st_after}"
                            );
                        }
                    }
                }
            }
            SolicitPhase::DrivingToSpot => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                let drive_st = unsafe { get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                let drive_active = matches!(drive_st, 0 | 1);
                if driver_opt == Some(c_ped)
                    && (st.last_drive_cmd_ms == 0 || (!drive_active && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500))
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.secluded_spot,
                            16.0,
                            DRIVING_MODE_TAXI,
                            0,
                            20.0,
                            6.0,
                        )
                    };
                    let st_after = unsafe { get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD) };
                    tracing::info!(
                        "intimacy[escort]: DrivingToSpot Taxi TASK_VEHICLE_DRIVE_TO_COORD dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={drive_st}->{st_after}",
                        st.secluded_spot.x,
                        st.secluded_spot.y,
                        st.secluded_spot.z
                    );
                }
            }
            SolicitPhase::Parking => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                if driver_opt == Some(c_ped) && st.last_drive_cmd_ms == 0 {
                    st.last_drive_cmd_ms = now_ms;
                    if let Some(vpos) = entity_world_pos(c_veh) {
                        let vyaw = entity_yaw(c_veh);
                        unsafe {
                            task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 75.0, true);
                        }
                    }
                }
            }
            SolicitPhase::AtSecludedSpot => {
                let player_opt = local_player_ped();
                let player_in_veh = player_opt.and_then(ped_current_vehicle);
                let client_in_veh = ped_current_vehicle(c_ped);

                if st.driver_door_locked {
                    st.driver_door_locked = false;
                    unsafe {
                        let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                        let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                        let _ = set_ped_config_flag_locked(c_ped, 180, false);
                    }
                }

                if st.spot_walked_out && player_in_veh.is_none() {
                    if client_in_veh == Some(c_veh) {
                        if !st.client_exited_car_cmd_sent || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500 {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = clear_ped_tasks_real_locked(c_ped);
                                task_leave_vehicle_locked(c_ped, c_veh, 0)
                            };
                            tracing::info!(
                                "intimacy[escort]: AtSecludedSpot TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}"
                            );
                        }
                    } else if let Some(player) = player_opt {
                        if st.last_spot_group_check_ms == 0 || now_ms.saturating_sub(st.last_spot_group_check_ms) >= 1_500 {
                            st.last_spot_group_check_ms = now_ms;
                            let in_grp = unsafe {
                                if let Some(grp) = crate::bootycall::resolve_player_group_locked(player).0 {
                                    if is_ped_in_group_of_locked(c_ped, &grp, false) {
                                        true
                                    } else {
                                        let _ = set_group_separation_range_locked(&grp, 40.0);
                                        let _ = set_group_formation_locked(&grp, 0);
                                        let _ = set_ped_as_group_member_locked(c_ped, &grp);
                                        let _ = set_ped_never_leaves_group_locked(c_ped, &grp, true);
                                        tracing::info!(
                                            "intimacy[escort]: AtSecludedSpot joined client={c_ped:#x} to Lucia CPedGroup (following on foot)"
                                        );
                                        true
                                    }
                                } else {
                                    false
                                }
                            };
                            if !in_grp {
                                if let (Some(ppos), Some(cpos)) = (entity_world_pos(player), entity_world_pos(c_ped)) {
                                    if ppos.dist_2d(cpos) > 3.5 {
                                        let to_p = ppos.sub(cpos);
                                        let yaw = (-to_p.x).atan2(to_p.y);
                                        unsafe {
                                            let _ = task_follow_nav_mesh_to_coord_locked(c_ped, ppos, 1.25, 15_000, 1.8, yaw);
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if player_in_veh == Some(c_veh) && client_in_veh == Some(c_veh) {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, 1, 90.0, true);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    let still_busy = st.prompts_dirty
        || st.pending_pole_renudge_at_ms != 0
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.anim_req.is_some_and(|r| {
            (!r.dispatched && !r.dict_loaded) || (r.dispatched && !r.looping && matches!(st.dance_mode, DanceMode::Pole { .. }))
        })
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
        || (st.desired_objective.is_none() && !st.last_objective_sent.is_empty())
        || (st.desired_blip_pos.is_none() && st.blip_handle != 0);
    HAS_SCRIPT_WORK.store(still_busy, Ordering::Release);
}

pub unsafe fn pump_tid0_locked(now_ms: u64) {
    let (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job) = {
        let Ok(mut st) = STATE.lock() else {
            return;
        };
        let stop_anim = st.pending_stop_anim.take();
        let clear_tasks = st.pending_clear_player_tasks;
        st.pending_clear_player_tasks = false;
        let force_idle = st.pending_clear_force_idle;
        st.pending_clear_force_idle = false;
        let pole_exit = st.pending_pole_exit.take();
        let dispatch_job = st.anim_req.filter(|r| !r.dispatched && r.dict_loaded).map(|r| (r, st.dance_mode, st.move_idx));
        (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job)
    };

    if let Some((dict_hash, clip_hash)) = stop_anim {
        if let Some(player) = local_player_ped() {
            let ok = unsafe { stop_anim_task_locked(player, dict_hash, clip_hash, -4.0) };
            tracing::info!(
                "intimacy[dance]: tid0 STOP_ANIM_TASK(0x044E_C5A0) dict={dict_hash:#010x} clip={clip_hash:#010x} ok={ok}"
            );
        }
    }

    if clear_tasks {
        if let Some(player) = local_player_ped() {
            let ok_clr = unsafe { clear_ped_tasks_primary_locked(player, true, true, true, true) };
            let ok_imm = if force_idle { unsafe { clear_ped_tasks_immediately_real_locked(player, true) } } else { false };
            tracing::info!(
                "intimacy[dance]: tid0 CLEAR_PED_TASKS(0x044F_74C0)={ok_clr} CLEAR_PED_TASKS_IMMEDIATELY(0x01C9_7670,force_idle={force_idle})={ok_imm} ped={player:#x}"
            );
        }
    }

    if let Some((pole_pos, exit_pos, exit_yaw)) = pole_exit {
        if let Some(player) = local_player_ped() {
            if let Some(cur_pos) = entity_world_pos(player) {
                let d_pole = cur_pos.dist_2d(pole_pos);
                if d_pole < 0.50 {
                    unsafe { set_entity_coords_locked(player, exit_pos, exit_yaw) };
                    tracing::info!(
                        "intimacy[pole]: tid0 dismount step-off (d_pole={d_pole:.3}m < 0.50m) -> exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                        exit_pos.x,
                        exit_pos.y,
                        exit_pos.z,
                        exit_yaw
                    );
                } else {
                    tracing::info!("intimacy[pole]: tid0 clean dismount in-place (d_pole={d_pole:.3}m >= 0.50m)");
                }
            }
        }
    }

    let mut dispatch_outcome: Option<(u32, u32, bool, bool)> = None;
    if let Some((req, dance_mode, move_idx)) = dispatch_job {
        if dance_mode != DanceMode::None {
            if let Some(player) = local_player_ped() {
                let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                if clip_ptr == 0 {
                    tracing::warn!(
                        "intimacy[dance]: tid0 clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                        req.clip_name,
                        req.clip_hash,
                        req.dict_name
                    );
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, false, true));
                } else {
                    let ok = if let DanceMode::Pole { pole_pos, floor_z, stand_yaw, nudge_pos, nudge_yaw, .. } = dance_mode {
                        let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        let clip_init_mover = unsafe { clip_initial_mover_pos_locked(clip_ptr) };
                        let (origin_pos, scene_yaw, use_extract) =
                            compute_native_pole_origin(pole_pos, floor_z, eff_yaw, nudge_pos, clip_init_mover, mv);
                        let flags1 = ANIM_FLAG_OVERRIDE_PHYSICS
                            | ANIM_FLAG_USE_KINEMATIC_PHYSICS
                            | ANIM_FLAG_NOT_INTERRUPTABLE
                            | if req.looping { ANIM_FLAG_LOOPING } else { 0 }
                            | if use_extract { ANIM_FLAG_EXTRACT_INITIAL_OFFSET } else { 0 };
                        let ok = unsafe {
                            task_scripted_anim_at_origin_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.30,
                                0.35,
                                origin_pos,
                                scene_yaw,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[pole]: native dispatch '{}' ({} / {}) loop={} extract={} flags1={:#x} clip_init={:?} origin=({:.3},{:.3},{:.3}) eff_yaw={:.1}deg scene_yaw={:.1}deg",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping,
                                use_extract,
                                flags1,
                                clip_init_mover.map(|v| (v.x, v.y, v.z)),
                                origin_pos.x,
                                origin_pos.y,
                                origin_pos.z,
                                eff_yaw.to_degrees(),
                                scene_yaw.to_degrees()
                            );
                        }
                        ok
                    } else {
                        let flags1 = if req.looping { ANIM_FLAG_LOOPING } else { 0 };
                        let ok =
                            unsafe { task_scripted_anim_locked(player, req.dict_hash, req.clip_hash, -1, flags1, 0, 0.28, 0.35) }
                                .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[dance]: playing native in-game clip '{}' ({} / {}) loop={}",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping
                            );
                        }
                        ok
                    };
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, ok, false));
                }
            }
        }
    }

    if let Ok(mut st) = STATE.lock() {
        if let Some((dict_hash, clip_hash, ok, clip_missing)) = dispatch_outcome {
            if let Some(mut req) = st.anim_req {
                if !req.dispatched && req.dict_hash == dict_hash && req.clip_hash == clip_hash {
                    if ok && st.dance_mode != DanceMode::None {
                        req.dispatched = true;
                        req.dispatched_ms = now_ms;
                        st.anim_req = Some(req);
                        st.active_anim = Some((dict_hash, clip_hash));
                        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
                            st.pole_ground_next_ms = now_ms.saturating_add(360);
                            st.pole_ground_samples_left = 1;
                            if !req.looping {
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            }
                        }
                    } else if clip_missing && st.dance_mode != DanceMode::None {
                        let rem = req.attempts_remaining.saturating_sub(1);
                        if rem > 0 {
                            let bank = match st.dance_mode {
                                DanceMode::Pole { .. } => POLE_MOVES,
                                DanceMode::StreetTwerk => TWERK_MOVES,
                                DanceMode::None => &[],
                            };
                            if !bank.is_empty() {
                                st.move_idx = (st.move_idx + 1) % bank.len();
                                let mv = bank[st.move_idx];
                                st.anim_req = Some(AnimRequest {
                                    dict_hash: mv.resolved_dict_hash(),
                                    clip_hash: joaat(mv.clip),
                                    label: mv.label,
                                    dict_name: mv.dict,
                                    clip_name: mv.clip,
                                    looping: mv.looping,
                                    requested_ms: now_ms,
                                    dispatched_ms: 0,
                                    dict_requested: false,
                                    dict_loaded: false,
                                    dispatched: false,
                                    attempts_remaining: rem,
                                });
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            } else {
                                st.anim_req = None;
                            }
                        } else {
                            st.anim_req = None;
                        }
                    }
                }
            }
        }
        sync_tid0_work_atomic(&st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roadside_notice_checks_outfit_delays_and_exact_odds() {
        use TrafficScan::{PassingOnly, PassingThenParked};
        let mut st = EscortState::new();
        for (outfit, wait, chance, parked) in [
            (SoloOutfitStage::Clothed, 6_500, 12, 18_000),
            (SoloOutfitStage::TopOff, 4_000, 28, 12_000),
            (SoloOutfitStage::FullNude, 2_000, 45, 8_000),
        ] {
            st.solo_outfit = outfit;
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(wait - 1, |_| panic!("early roll")), None);
            for roll in 0..100 {
                st.start_soliciting(0);
                assert_eq!(st.traffic_scan(wait, |_| roll), (roll < chance).then_some(PassingOnly));
            }
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked - 1, |_| 0), Some(PassingOnly));
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked, |_| chance), None);
            assert_eq!(st.traffic_scan(parked + 600, |_| 0), Some(PassingThenParked));
        }
    }

    #[test]
    fn changing_outfit_keeps_time_but_resuming_solicitation_restarts_it() {
        let mut st = EscortState::new();
        st.start_soliciting(10_000);
        assert_eq!(st.traffic_scan(13_400, |_| panic!("early roll")), None);
        st.solo_outfit = SoloOutfitStage::TopOff;
        assert_eq!(st.traffic_scan(14_000, |_| 28), None);
        st.solo_outfit = SoloOutfitStage::FullNude;
        assert_eq!(st.traffic_scan(14_599, |_| panic!("duplicate roll")), None);
        assert_eq!(st.traffic_scan(14_600, |_| 28), Some(TrafficScan::PassingOnly));
        st.start_soliciting(20_000);
        assert_eq!(st.traffic_scan(21_400, |_| panic!("stale wait")), None);
        assert_eq!(st.traffic_scan(22_000, |_| 0), Some(TrafficScan::PassingOnly));
    }

    #[test]
    fn catalog_matches_50pct_save_apartment_stripper_pole() {
        assert!(is_catalog_stripper_pole(0x3224_D252_8650_0794));
        assert!(!is_catalog_stripper_pole(0));
        assert!(!is_catalog_stripper_pole(0x1234_5678_9ABC_DEF0));
    }

    #[test]
    fn walk_up_release_clears_handoff_without_queuing_driver_cleanup() {
        for phase in [
            SolicitPhase::ClientWalkingToPlayer,
            SolicitPhase::ClientWaiting,
            SolicitPhase::AtSecludedSpot,
            SolicitPhase::InScene,
            SolicitPhase::PayoutAndDismiss,
        ] {
            for declined in [true, false] {
                let mut st = EscortState::new();
                st.solicit = phase;
                st.client_ped = 123;
                st.walk_up_handle = Some(42);
                st.walk_up_launch_ready = true;
                st.pending_launch_scene = Some(None);
                release_client_inner(&mut st, declined, 1000);
                assert_eq!(st.client_ped, 0);
                assert_eq!(st.walk_up_handle, None);
                assert!(st.pending_dismiss_client.is_none());
                assert!(!st.walk_up_launch_ready && st.pending_launch_scene.is_none());
                assert_eq!(st.ambient_declined_peds.is_cooled_down(42, 1001), declined);
            }
        }
        let mut driver = EscortState::new();
        driver.client_ped = 123;
        driver.client_veh = 456;
        release_client_inner(&mut driver, true, 1000);
        assert_eq!(driver.pending_dismiss_client, Some((123, 456)));
    }

    #[test]
    fn ambient_deals_skip_the_car_and_driver_deals_keep_it() {
        assert_eq!(accepted_client_phase(true), SolicitPhase::AtSecludedSpot);
        assert_eq!(accepted_client_phase(false), SolicitPhase::FollowToCar);
    }

    #[test]
    fn geometric_indoor_pole_accepts_brass_poles_and_rejects_furniture() {
        assert!(is_geometric_indoor_pole(Vec3::new(-0.07, -0.07, 0.0), Vec3::new(0.07, 0.07, 3.10), 1.0));
        assert!(!is_geometric_indoor_pole(Vec3::new(-1.1, -0.4, 0.0), Vec3::new(1.1, 0.4, 0.9), 1.0));
        assert!(!is_geometric_indoor_pole(Vec3::new(-0.10, -0.10, 0.0), Vec3::new(0.10, 0.10, 1.40), 1.0));
        assert!(!is_geometric_indoor_pole(Vec3::new(-0.07, -0.07, 0.0), Vec3::new(0.07, 0.07, 3.10), 0.80));
    }

    #[test]
    fn pole_stand_transform_anchors_grips_on_pole_axis_and_exits_safely() {
        let pole = Vec3::new(10.0, 20.0, 5.0);
        let player = Vec3::new(10.0, 18.5, 5.965);
        let mv = POLE_MOVES[0];
        let (anchor, yaw, exit_pos, exit_yaw) = compute_pole_transforms(pole, 5.0, player, mv);
        assert!(yaw.abs() < 1e-4);
        assert!(exit_yaw.abs() < 1e-4);
        assert!((anchor.x - (10.0 - mv.grip_right)).abs() < 1e-4);
        assert!((anchor.y - (20.0 - mv.grip_fwd)).abs() < 1e-4);
        assert!((anchor.z - (5.0 + PED_STANDING_HALF_HEIGHT + mv.base_z_offset)).abs() < 1e-4);
        for deg in [0.0f32, 37.0, 90.0, 145.0, 180.0, -125.0, -63.0] {
            let rad = deg.to_radians();
            let approach = Vec3::new(pole.x + rad.cos() * 1.4, pole.y + rad.sin() * 1.4, 5.965);
            for &m in POLE_MOVES {
                let (anc, y, _, _) = compute_pole_transforms(pole, 5.0, approach, m);
                let (sy, cy) = y.sin_cos();
                let grip_x = anc.x + cy * m.grip_right - sy * m.grip_fwd;
                let grip_y = anc.y + sy * m.grip_right + cy * m.grip_fwd;
                assert!((grip_x - pole.x).abs() < 1e-4, "move={} deg={deg}", m.label);
                assert!((grip_y - pole.y).abs() < 1e-4, "move={} deg={deg}", m.label);
            }
        }
        assert!((exit_pos.x - 10.0).abs() < 1e-4);
        assert!((exit_pos.y - (20.0 - POLE_EXIT_STANDOFF_M)).abs() < 1e-4);
        assert!((exit_pos.z - (5.0 + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);
        let apt_mid =
            pole_local_cylinder_center(APT_LOUNGE_POLE_TIDY_KEY, Vec3::new(-3.0, -1.96, -1.44), Vec3::new(2.83, 2.38, 1.43));
        assert!((apt_mid.x - 0.1163).abs() < 1e-4);
        assert!((apt_mid.y - 0.2332).abs() < 1e-4);
    }

    #[test]
    fn dance_banks_have_unique_valid_native_clip_names() {
        assert_eq!(POLE_MOVES.len(), 13);
        assert!(TWERK_MOVES.len() >= 4);
        let lucia_practice = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .expect("Lucia's native apartment pole practice clip must be present");
        assert_eq!(lucia_practice.resolved_dict_hash(), 0x3059_5318);
        assert_eq!(joaat(lucia_practice.clip), 0x9411_FEF2);
        for (i, mv) in POLE_MOVES.iter().enumerate() {
            if !mv.looping {
                let next = POLE_MOVES[(i + 1) % POLE_MOVES.len()];
                assert!(next.looping, "non-looping pole spin '{}' must auto-advance into a looping pose", mv.label);
            }
        }
        for mv in POLE_MOVES.iter().chain(TWERK_MOVES.iter()) {
            assert!(!mv.dict.is_empty() && !mv.clip.is_empty());
            assert_ne!(mv.resolved_dict_hash(), 0);
            assert_ne!(joaat(mv.clip), 0);
            assert!(!mv.dict.contains("vip_pole_dancer@pose_x"));
            assert!(!mv.dict.contains("delights@single_pole_dancer"));
            assert!(!mv.clip.contains("e_low_base"));
            assert_eq!(mv.base_z_offset, 0.0, "move={} must anchor at standing height", mv.label);
        }
    }

    #[test]
    fn native_pole_origin_uses_extract_offset_when_clip_has_mover_and_falls_back_cleanly() {
        let pole = Vec3::new(-684.627, 1218.644, 4.487);
        let floor_z = 3.087;
        let nudge = Vec3::new(0.05, -0.02, 0.01);
        let mv = POLE_MOVES[0];

        let m_pose_b = Vec3::new(0.1585, 0.3726, 0.8829);
        for deg in [-135.0f32, -45.0, 0.0, 60.0, 123.6, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(pole, floor_z, eff_yaw, nudge, Some(m_pose_b), mv);
            assert!(extract);
            assert!((orig.x - (pole.x + nudge.x)).abs() < 1e-4);
            assert!((orig.y - (pole.y + nudge.y)).abs() < 1e-4);
            assert!((orig.z - (floor_z + nudge.z)).abs() < 1e-4);
            let (s, c) = scene_yaw.sin_cos();
            let rx = c * m_pose_b.x - s * m_pose_b.y;
            let ry = s * m_pose_b.x + c * m_pose_b.y;
            let rlen = m_pose_b.x.hypot(m_pose_b.y);
            let (sy, cy) = eff_yaw.sin_cos();
            assert!((rx - sy * rlen).abs() < 1e-3, "deg={deg} rx={rx} exp={}", sy * rlen);
            assert!((ry - (-cy * rlen)).abs() < 1e-3, "deg={deg} ry={ry} exp={}", -cy * rlen);
        }

        let (orig_stand, _, extract_stand) =
            compute_native_pole_origin(pole, floor_z, 0.0, Vec3::ZERO, Some(Vec3::new(0.0, -0.36, 0.0)), mv);
        assert!(extract_stand);
        assert!((orig_stand.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        let (orig_low, _, extract_low) =
            compute_native_pole_origin(pole, floor_z, 0.0, Vec3::ZERO, Some(Vec3::new(0.0, -0.25, -0.50)), mv);
        assert!(extract_low);
        assert!((orig_low.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        let (orig_zero, yaw_zero, extract_zero) =
            compute_native_pole_origin(pole, floor_z, 0.75, Vec3::ZERO, Some(Vec3::new(0.0, 0.0, 1.0)), mv);
        assert!(!extract_zero);
        assert!((yaw_zero - 0.75).abs() < 1e-4);
        let expected_anchor = compute_pole_move_anchor(pole, floor_z, 0.75, mv.grip_right, mv.grip_fwd, 0.0);
        assert!((orig_zero.x - expected_anchor.x).abs() < 1e-4);
        assert!((orig_zero.y - expected_anchor.y).abs() < 1e-4);

        let (_, _, extract_far) =
            compute_native_pole_origin(pole, floor_z, 0.0, Vec3::ZERO, Some(Vec3::new(2.1, -1.9, 0.90)), mv);
        assert!(!extract_far);

        let lucia_mv = POLE_MOVES.iter().find(|m| m.clip == "pole_dance_practice_lucia").unwrap();
        assert_eq!(lucia_mv.dict, "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction");
        assert_eq!(joaat(lucia_mv.dict), 0x3059_5318);
        let p_local = lucia_mv.scene_pole_local.unwrap();
        let m_lucia = Vec3::new(-1.6188282, 2.215932, -0.8087859);
        let rel_len = (m_lucia.x - p_local[0]).hypot(m_lucia.y - p_local[1]);
        for deg in [-135.0f32, -50.18, 0.0, 45.0, 132.9, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(pole, floor_z, eff_yaw, nudge, Some(m_lucia), *lucia_mv);
            assert!(extract);
            let (s, c) = scene_yaw.sin_cos();
            let mapped_pole_x = orig.x + c * p_local[0] - s * p_local[1];
            let mapped_pole_y = orig.y + s * p_local[0] + c * p_local[1];
            let mapped_pole_z = orig.z + p_local[2];
            assert!((mapped_pole_x - (pole.x + nudge.x)).abs() < 1e-3);
            assert!((mapped_pole_y - (pole.y + nudge.y)).abs() < 1e-3);
            assert!((mapped_pole_z - (floor_z + nudge.z)).abs() < 1e-3);
            let w0_x = orig.x + c * m_lucia.x - s * m_lucia.y;
            let w0_y = orig.y + s * m_lucia.x + c * m_lucia.y;
            let w0_z = orig.z + m_lucia.z;
            let (sy, cy) = eff_yaw.sin_cos();
            assert!(((w0_x - (pole.x + nudge.x)) - sy * rel_len).abs() < 1e-3);
            assert!(((w0_y - (pole.y + nudge.y)) - (-cy * rel_len)).abs() < 1e-3);
            assert!((w0_z - (floor_z + nudge.z + 0.9442)).abs() < 0.01);
        }
    }

    #[test]
    fn pole_ground_z_adjustment_snaps_floating_or_sunken_feet_without_breaking_floor_or_aerial_poses() {
        let floor_z = 2.86;
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.04), Some(floor_z + 0.11), Some(floor_z + 1.20)),
            0.0
        );
        let dz_float =
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.215), Some(floor_z + 0.285), Some(floor_z + 1.35));
        assert!((dz_float - (-0.18)).abs() < 1e-3, "dz_float={dz_float}");
        let dz_sunk =
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z - 0.065), Some(floor_z + 0.01), Some(floor_z + 1.00));
        assert!((dz_sunk - 0.10).abs() < 1e-3, "dz_sunk={dz_sunk}");
        let dz_delights =
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.40), Some(floor_z + 0.50), Some(floor_z + 0.62));
        assert!((dz_delights - (-0.365)).abs() < 1e-3, "dz_delights={dz_delights}");
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.30), Some(floor_z + 0.35), Some(floor_z + 0.05)),
            0.0
        );
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.85), Some(floor_z + 0.92), Some(floor_z + 1.70)),
            0.0
        );
    }

    #[test]
    fn open_pole_yaw_preserves_open_approach_and_rotates_away_from_blocked_stage_edge() {
        let kept = select_open_pole_yaw(0.5, |_| true);
        assert!((kept - 0.5).abs() < 1e-4);
        let rotated = select_open_pole_yaw(0.0, |y| y.abs() > 25.0f32.to_radians());
        assert!((rotated - 30.0f32.to_radians()).abs() < 1e-3, "rotated={rotated}");
    }

    #[test]
    fn snapped_stage_pole_cache_merges_same_cylinder_and_keeps_distinct_poles() {
        let mut cache = Vec::new();
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.57, 1218.83, 4.26), 2.86, 0.025);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.58, 1218.84, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 1);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-681.57, 1217.62, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn flat_pole_floor_z_rejects_coffee_table_and_couch_hits() {
        let player_floor_z = 3.20;
        let z = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.68, 3.21, 3.19]);
        assert!((z - 3.20).abs() < 1e-4, "must reject coffee table/couch and average true floor hits, got {z}");

        let z_all_high = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.70, 3.55]);
        assert!((z_all_high - player_floor_z).abs() < 1e-4, "all-high fallback got {z_all_high}");

        let z_drop = select_flat_pole_floor_z(player_floor_z, &[1.10, 3.205, 3.65]);
        assert!((z_drop - 3.205).abs() < 1e-4, "drop-off hit should be rejected, got {z_drop}");

        let pose_c = POLE_MOVES.iter().find(|m| m.clip == "c_low_base_ped_00").unwrap();
        assert!((pose_c.grip_right - 0.21).abs() < 1e-4);
        assert!((pose_c.grip_fwd - (-0.10)).abs() < 1e-4);
    }

    #[test]
    fn pole_script_cam_pose_frames_high_climb_below_canopy_at_natural_distance() {
        let floor_z = 2.86;
        let ceiling_z = 5.30;
        let focus = Vec3::new(-684.57, 1218.84, floor_z + 1.85);
        let dist = 1.80;
        let pos = compute_pole_script_cam_pose(focus, floor_z, ceiling_z, 0.5, 0.45, dist);
        assert!(pos.z <= ceiling_z - 0.299, "cam_z={} exceeded ceiling!", pos.z);
        assert!(pos.z >= floor_z + 0.45);
        assert!((pos.dist(focus) - dist).abs() < 0.05, "dist={}", pos.dist(focus));
        let far = compute_pole_script_cam_pose(focus, floor_z, floor_z + 4.80, 0.0, 0.05, 5.0);
        assert!(far.dist(focus) <= 2.46);
    }
}
