use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bbc_runtime::detour;
pub use bbc_runtime::memory::{is_pointer as is_valid_ptr, peek as rd, poke as wr};

use crate::math::{Vec3, unpack_world_pos};

pub static BASE: AtomicUsize = AtomicUsize::new(0);
static SPEECH_API_VERIFIED: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn speech_api_verified() -> bool {
    SPEECH_API_VERIFIED.load(Ordering::Acquire)
}

pub const RVA_CR_SKELETON_UPDATE: usize = 0x04DA_4DB0;
pub const ENTRY_CR_SKELETON_UPDATE: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28];

pub const RVA_CR_SKELETON_POSE_UPDATE: usize = 0x04DA_5740;
pub const ENTRY_CR_SKELETON_POSE_UPDATE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

pub const RVA_CR_EXPR_PROCESS_ALL: usize = 0x0011_B580;
pub const ENTRY_CR_EXPR_PROCESS_ALL: &[u8] =
    &[0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x78];

pub const RVA_COMPUTE_BONE_OBJ: usize = 0x04DA_5AE0;
pub const ENTRY_COMPUTE_BONE_OBJ: &[u8] = &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xA8, 0x00, 0x00, 0x00];

pub const RVA_SMH_UPDATE_BBOX: usize = 0x04ED_DD90;
pub const ENTRY_SMH_UPDATE_BBOX: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00];

pub const RVA_SMH_PACK_BBOX: usize = 0x04ED_E010;
pub const ENTRY_SMH_PACK_BBOX: &[u8] = &[0xC5, 0xF8, 0x28, 0x02, 0xC5, 0xE8, 0x57, 0xD2, 0xC4, 0xC1, 0x78, 0x28, 0x08];

pub const RVA_SMH_COMPUTE_BBOX: usize = 0x04ED_E150;
pub const ENTRY_SMH_COMPUTE_BBOX: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

pub const RVA_SMH_BUILD_SIM_DISPATCH: usize = 0x051F_C540;
pub const ENTRY_SMH_BUILD_SIM_DISPATCH: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];

pub const RVA_SECMO_SYNC_NODE_FLAGS: usize = 0x02BA_5D80;
pub const ENTRY_SECMO_SYNC_NODE_FLAGS: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCF, 0x48, 0x89, 0xD6, 0x48, 0x8B, 0x4A, 0x40];

pub const RVA_SECMO_INIT_NODE_FLAGS: usize = 0x02BA_64C0;
pub const ENTRY_SECMO_INIT_NODE_FLAGS: &[u8] =
    &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x19, 0x48, 0x89, 0xD6];

pub const RVA_PROPAGATE_FRAME: usize = 0x00F5_1CB0;
pub const ENTRY_PROPAGATE_FRAME: &[u8] = &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xF8, 0x00, 0x00, 0x00];

pub const RVA_TRY_GET_VIEW_MODE_CTL: usize = 0x0507_3C20;
pub const ENTRY_TRY_GET_VIEW_MODE_CTL: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0xA7, 0x00, 0x00, 0x00, 0x84, 0xC0];

pub const RVA_CAM_GAMEPLAY_DIRECTOR: usize = 0x099F_ECE8;
pub const RVA_GET_SCRIPT_DIRECTOR: usize = 0x04EE_7630;
pub const RVA_CAM_CREATE: usize = 0x05A7_34C0;
pub const RVA_CAM_DEACTIVATE: usize = 0x05A7_3450;
pub const RVA_DOES_CAM_EXIST: usize = 0x03CE_3B70;
pub const RVA_SET_CAM_COORD: usize = 0x05DA_D4B0;
pub const RVA_SET_CAM_FOV: usize = 0x05DA_D420;
pub const RVA_SET_CAM_NEAR_CLIP: usize = 0x03CD_E840;
pub const RVA_POINT_CAM_AT_COORD: usize = 0x03CE_0260;
pub const RVA_SET_CAM_ACTIVE: usize = 0x03CD_EA40;
pub const RVA_RENDER_SCRIPT_CAMS: usize = 0x05B7_EB50;
pub const CAM_META_DEFAULT_SCRIPTED: u32 = 0x0192_86A9;

pub const RVA_AUD_SPEECH_PLAY: usize = 0x01AA_9BB0;
pub const ENTRY_AUD_SPEECH_PLAY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];

pub const RVA_CONV_DIR_UPDATE: usize = 0x00AD_6640;
pub const ENTRY_CONV_DIR_UPDATE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];

pub const RVA_ANIM_SCENE_MGR_UPDATE: usize = 0x0315_5FF0;
pub const ENTRY_ANIM_SCENE_MGR_UPDATE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30];

pub const RVA_ANIM_SCENE_UPDATE_STAGE: usize = 0x0315_8910;
pub const ENTRY_ANIM_SCENE_UPDATE_STAGE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xCB];

pub const RVA_ANIM_SCENE_EVENTS_STAGE: usize = 0x00BB_47E0;
pub const ENTRY_ANIM_SCENE_EVENTS_STAGE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x20];

pub const RVA_ANIM_SCENE_ENTITY_STAGE: usize = 0x0552_D250;
pub const ENTRY_ANIM_SCENE_ENTITY_STAGE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

pub const RVA_ANIM_SCENE_DRAIN_CMDS: usize = 0x00C3_87B0;
pub const ENTRY_ANIM_SCENE_DRAIN_CMDS: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];

pub const RVA_AI_TASK_UPDATE: usize = 0x0044_BE70;
pub const ENTRY_AI_TASK_UPDATE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

pub const RVA_ANIM_DIR_UPDATE_MOTION: usize = 0x04EE_CDC0;
pub const ENTRY_ANIM_DIR_UPDATE_MOTION: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x78];

pub const RVA_SECMO_COMP_TYPE: usize = 0x0AB8_3D80;

pub const RVA_PED_SET_MATRIX: usize = 0x0506_E300;
pub const ENTRY_PED_SET_MATRIX: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30];

pub const RVA_ENTITY_SET_POSITION: usize = 0x052A_E150;
pub const ENTRY_ENTITY_SET_POSITION: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58];

pub const RVA_EVERY_FRAME_STREAM: usize = 0x00C4_CE10;
pub const ENTRY_EVERY_FRAME_STREAM: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x15, 0xDF, 0xD5, 0x08];
pub const RIP_REL_EVERY_FRAME_STREAM: &[usize] = &[7];

pub const RVA_NATIVE_GET_GAME_TIMER: usize = 0x03E8_5810;
pub const RVA_NATIVE_GET_UNSCALED_TIMER: usize = 0x03E8_57D0;
pub const RVA_NATIVE_GET_FRAME_COUNT: usize = 0x03E8_5700;
pub const ENTRY_NATIVE_SIMPLE_TIMER: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE];
pub const RVA_NATIVE_GET_GAME_TIMER_SECS: usize = 0x03E8_7170;
pub const ENTRY_NATIVE_GET_GAME_TIMER_SECS: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE];

pub const RVA_AUDIO_UNPAUSE: usize = 0x00A7_8620;
pub const ENTRY_AUDIO_UNPAUSE: &[u8] =
    &[0x48, 0x83, 0xEC, 0x78, 0xC5, 0x79, 0x7F, 0x54, 0x24, 0x60, 0xC5, 0x79, 0x7F, 0x4C, 0x24, 0x50];
pub const RVA_AUDIO_PAUSE_STREAMS: usize = 0x00A7_8CC0;
pub const RVA_AUDIO_UNPAUSE_STREAMS: usize = 0x00A7_88D0;
pub const ENTRY_AUDIO_PAUSE_STREAMS: &[u8] =
    &[0x56, 0x48, 0x81, 0xEC, 0x50, 0x04, 0x00, 0x00, 0x48, 0x89, 0xCE, 0x48, 0x8D, 0x4C, 0x24, 0x20];
pub const RVA_GET_AUDIO_ENGINE: usize = 0x04DA_4590;
pub const ENTRY_GET_AUDIO_ENGINE: &[u8] = &[0xB8, 0x60, 0x16, 0x00, 0x00, 0x48, 0x03, 0x05];

pub const RVA_COMPUTE_SPEECH_TIMER_ID: usize = 0x02A9_B750;
pub const ENTRY_COMPUTE_SPEECH_TIMER_ID: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x8B, 0x49, 0x60];

pub const RVA_TIMER_ADD_PAUSE_REQ: usize = 0x0222_69B0;
pub const ENTRY_TIMER_ADD_PAUSE_REQ: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x89, 0xCB];
pub const RVA_TIMER_REMOVE_PAUSE_REQ: usize = 0x059A_31D0;
pub const ENTRY_TIMER_REMOVE_PAUSE_REQ: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x3D];

pub const RVA_AUDIO_TIMER_GRP0_SCALE: usize = 0x0AA3_1A78;
pub const RVA_AUDIO_TIMER_GRP0_MS: usize = 0x0AA3_1A7C;
pub const RVA_AUDIO_TIMER_GRP0_PAUSED: usize = 0x0AA3_1A80;
pub const RVA_AUDIO_TIMER_GRP6_SCALE: usize = 0x0AA3_1B38;
pub const RVA_AUDIO_TIMER_GRP6_MS: usize = 0x0AA3_1B3C;
pub const RVA_AUDIO_TIMER_GRP6_PAUSED: usize = 0x0AA3_1B40;
pub const RVA_AUDIO_TIMER_GRP8_PAUSED: usize = 0x0AA3_1B80;
pub const RVA_AUDIO_PAUSED_FLAG: usize = 0x09E5_85C8;

pub const RVA_SPEECH_INIT_PARAMS_CTOR: usize = 0x007D_1E30;
pub const ENTRY_SPEECH_INIT_PARAMS_CTOR: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8];
pub const RVA_SPEECH_SET_PARAMS: usize = 0x02A9_E610;
pub const ENTRY_SPEECH_SET_PARAMS: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x85, 0xD2];
pub const RVA_SPEECH_INIT_PARAMS_DTOR: usize = 0x003C_9020;
pub const ENTRY_SPEECH_INIT_PARAMS_DTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x80, 0x79, 0x0F];
pub const RVA_SYS_MEM_FREE: usize = 0x04D9_C130;
pub const ENTRY_SYS_MEM_FREE: &[u8] = &[0xE9, 0x1B, 0x00, 0x00, 0x00];
pub const RVA_PLAY_PED_SPEECH: usize = 0x0179_9F00;
pub const ENTRY_PLAY_PED_SPEECH: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];
pub const RVA_SPEECH_HANDLE_CTOR: usize = 0x0043_8820;
pub const ENTRY_SPEECH_HANDLE_CTOR: &[u8] = &[0x48, 0x89, 0xC8, 0xC5, 0xF8, 0x57, 0xC0, 0xC5];
pub const RVA_SPEECH_HANDLE_RESOLVE: usize = 0x051D_C190;
pub const ENTRY_SPEECH_HANDLE_RESOLVE: &[u8] = &[0x31, 0xC0, 0x48, 0x85, 0xC9, 0x75, 0x01, 0xC3];
pub const RVA_STOP_SPEECH_HANDLE: usize = 0x00D8_7A10;
pub const ENTRY_STOP_SPEECH_HANDLE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x85, 0xD2, 0x74];
pub const RVA_STOP_LIVE_SPEECH: usize = 0x009A_11B0;
pub const ENTRY_STOP_LIVE_SPEECH: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE];
pub const RVA_SPEECH_HANDLE_DTOR: usize = 0x0068_ADE0;
pub const ENTRY_SPEECH_HANDLE_DTOR: &[u8] = &[0xE9, 0x0B, 0x00, 0x00, 0x00];
pub const RVA_SPEECH_GET_BANK_ID: usize = 0x025A_CE60;
pub const ENTRY_SPEECH_GET_BANK_ID: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x48];
pub const RVA_SPEECH_REQUEST_BANK: usize = 0x0582_DFC0;
pub const ENTRY_SPEECH_REQUEST_BANK: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_SPEECH_LOAD_BANK: usize = 0x0585_F530;
pub const ENTRY_SPEECH_LOAD_BANK: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89];
pub const RVA_SPEECH_GET_WAVE_SLOT: usize = 0x0182_A1D0;
pub const ENTRY_SPEECH_GET_WAVE_SLOT: &[u8] = &[0x81, 0xF9, 0xFF, 0xFF, 0x01, 0x00, 0x74, 0x43];
pub const RVA_SPEECH_RELEASE_BANK: usize = 0x0068_AE90;
pub const ENTRY_SPEECH_RELEASE_BANK: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0x41, 0x08];
pub const RVA_SPEECH_SOUND_VTABLE_WAVE: usize = 0x0631_EFB0;
pub const RVA_SPEECH_SOUND_VTABLE_DUMMY: usize = 0x0631_EE50;

pub const RVA_UI_ITEM_CREATOR_FULL_REFRESH: usize = 0x0100_C570;
pub const ENTRY_UI_ITEM_CREATOR_FULL_REFRESH: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x4C, 0x8D, 0x74, 0x24, 0x28];
pub const RVA_UI_ITEM_CREATOR_COLL_CHANGED: usize = 0x01B0_F490;
pub const ENTRY_UI_ITEM_CREATOR_COLL_CHANGED: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40];
pub const RVA_UI_OBJ_TEMPLATE_FULL_REFRESH: usize = 0x0100_CF90;
pub const ENTRY_UI_OBJ_TEMPLATE_FULL_REFRESH: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x88, 0x02, 0x00, 0x00];
pub const RVA_UI_DATAMODEL_PATH_CANONICALIZE: usize = 0x0191_1CB0;
pub const ENTRY_UI_DATAMODEL_PATH_CANONICALIZE: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00];
pub const RVA_UI_ITEM_CREATOR_CREATE_ITEM: usize = 0x0199_8390;
pub const ENTRY_UI_ITEM_CREATOR_CREATE_ITEM: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x41, 0x8A, 0x58, 0x28];
pub const RVA_UI_ITEM_CREATOR_CLEAR_ITEMS: usize = 0x0100_C610;
pub const ENTRY_UI_ITEM_CREATOR_CLEAR_ITEMS: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48];
pub const RVA_UI_GET_CONTAINER_IFACE_ID: usize = 0x0066_A3D0;
pub const ENTRY_UI_GET_CONTAINER_IFACE_ID: &[u8] = &[0x8B, 0x05, 0x12, 0xA7, 0x30, 0x06, 0x89, 0x01, 0xC3];
pub const RVA_UI_PATH_DATA_CONTEXT_VTABLE: usize = 0x0631_8D70;
pub const RVA_UI_SCRIPT_EVENT_PUSH: usize = 0x01B9_6760;
pub const ENTRY_UI_SCRIPT_EVENT_PUSH: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x78, 0x01, 0x00, 0x00];
pub const RVA_PAR_REGISTER_STATIC: usize = 0x00C8_84B0;
pub const ENTRY_PAR_REGISTER_STATIC: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCB];
pub const RVA_CREATE_PAR_DATAMODEL_NODE: usize = 0x014E_7310;
pub const ENTRY_CREATE_PAR_DATAMODEL_NODE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28];
pub const RVA_PAR_DATAMODEL_BIND: usize = 0x01B1_8240;
pub const ENTRY_PAR_DATAMODEL_BIND: &[u8] = &[0x48, 0x89, 0x91, 0xB8, 0x04, 0x00, 0x00, 0x4C, 0x89, 0x81, 0xC0, 0x04, 0x00, 0x00];
pub const RVA_UI_DATAMODEL_REGISTER_ROOT: usize = 0x01B1_8260;
pub const ENTRY_UI_DATAMODEL_REGISTER_ROOT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48, 0x83, 0x3A, 0x00];
pub const RVA_UI_DATAMODEL_BUILD_PATH: usize = 0x0038_77D0;
pub const ENTRY_UI_DATAMODEL_BUILD_PATH: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xD7, 0x48, 0x89, 0xCE];
pub const RVA_UI_DATAMODEL_NOTIFY_PROP: usize = 0x0078_7A70;
pub const ENTRY_UI_DATAMODEL_NOTIFY_PROP: &[u8] =
    &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x80, 0xB9, 0x10, 0x2B, 0x08, 0x00, 0x01];
pub const RVA_UI_DATAMODEL_PUSH_PROP: usize = 0x0100_AE30;
pub const ENTRY_UI_DATAMODEL_PUSH_PROP: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x50];
pub const RVA_CPAR_DATAMODEL_PROP_VTABLE: usize = 0x061A_B1B0;
pub const RVA_HASH32_NS: usize = 0x04FC_2180;
pub const ENTRY_HASH32_NS: &[u8] = &[0x89, 0xC8, 0x48, 0x8B, 0x0D, 0x8F, 0xCB, 0xA3, 0x04];
pub const RVA_HASH64_NS: usize = 0x04F6_6800;
pub const ENTRY_HASH64_NS: &[u8] = &[0x89, 0xC8, 0x48, 0x8B, 0x0D, 0x27, 0x85, 0xA9, 0x04];
pub const RVA_REQUEST_UIAPP_TRANSITION: usize = 0x044D_0A50;
pub const ENTRY_REQUEST_UIAPP_TRANSITION: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x89, 0xD6, 0x89, 0xCF];
pub const RVA_PLAY_SOUND_FRONTEND: usize = 0x043D_D870;
pub const ENTRY_PLAY_SOUND_FRONTEND: &[u8] = &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x89, 0xCE, 0x31, 0xC9];
pub const RVA_MISSION_UNLOCK_EVAL: usize = 0x0238_E4C0;
pub const ENTRY_MISSION_UNLOCK_EVAL: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xD2, 0x74, 0x27, 0x48, 0x8D, 0x74];
pub const RVA_GET_PROGRESSION_MGR: usize = 0x0020_3E00;
pub const ENTRY_GET_PROGRESSION_MGR: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x0D, 0x8D, 0xF1, 0x71, 0x0A];
pub const RVA_PROGRESSION_ROOT_PTR: usize = 0x0A92_2F98;
pub const RVA_UI_DATAMODEL_MGR_PTR: usize = 0x09E2_4DA8;
pub const RVA_PAR_MANAGER_PTR: usize = 0x0ABC_D240;
pub const RVA_PAR_ATTR_BINDING_RW: usize = 0x0686_4BD0;
pub const RVA_PAR_ATTR_BINDING_RW_VTABLE: usize = 0x061B_5A60;
pub const RVA_UIAPP_MGR_PTR: usize = 0x0999_ABD8;
pub const RVA_DYNAMIC_LIST_GET_PAR_STRUCT: usize = 0x058B_30C0;
pub const ENTRY_DYNAMIC_LIST_GET_PAR_STRUCT: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8B, 0x05];
pub const RVA_DYNAMIC_LIST_CTOR: usize = 0x05BD_CD10;
pub const ENTRY_DYNAMIC_LIST_CTOR: &[u8] = &[0x48, 0x89, 0xC8, 0x4C, 0x8D, 0x05, 0xF6, 0x8A];
pub const RVA_DYNAMIC_LIST_VTABLE: usize = 0x0662_5810;
pub const RVA_PURECALL_STUB: usize = 0x05F4_0510;
pub const RVA_DYNAMIC_LIST_RESIZE: usize = 0x05BA_9AB0;
pub const ENTRY_DYNAMIC_LIST_RESIZE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_DYNAMIC_LIST_SET_ELEMENT: usize = 0x0230_E370;
pub const ENTRY_DYNAMIC_LIST_SET_ELEMENT: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_DYNAMIC_LIST_GET_SLOT: usize = 0x0230_3950;
pub const ENTRY_DYNAMIC_LIST_GET_SLOT: &[u8] = &[0x44, 0x8B, 0x89, 0x28, 0x01, 0x00, 0x00, 0x44];
pub const MISSION_HASH_PIPEWORK: u32 = 0xC851_3199;
pub const CELLPHONE_APP_HASH: u32 = 0xC44A_10D7;

pub const RVA_GAME_CLOCK_MAIN: usize = 0x0ABB_EF40;
pub const RVA_GAME_CLOCK_UNSCALED: usize = 0x0A94_3768;
pub const RVA_SYS_CLOCK_MAIN: usize = 0x0AB5_D010;
pub const RVA_ANIM_SCENE_GAME_FRAME: usize = 0x0800_2EF4;
pub const RVA_ANIM_SCENE_SYS_FRAME: usize = 0x092D_7D78;
pub const RVA_ANIM_SCENE_POOL_PTR: usize = 0x0A9E_CAC8;

pub const RVA_PED_COMP_IS_REQ_MODE: usize = 0x00AB_F950;
pub const ENTRY_PED_COMP_IS_REQ_MODE: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x47, 0x80, 0xB0, 0xFF];

pub const RVA_SCR_FIBER_DRAIN: usize = 0x01D6_08B0;
pub const ENTRY_SCR_FIBER_DRAIN: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

pub const RVA_SCR_UPDATE_ALL: usize = 0x03DE_C110;
pub const ENTRY_SCR_UPDATE_ALL: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00];
pub const RVA_SCR_THREADS_DATA: usize = 0x09DF_7858;
pub const RVA_SCR_THREADS_COUNT: usize = 0x09DF_7860;
pub const SCR_THREAD_STATE_OFF: usize = 0x344;
pub const SCR_THREAD_ID_OFF: usize = 0x348;

pub const RVA_GET_ENTITY_SKELETON: usize = 0x04E2_58A0;
pub const ENTRY_GET_ENTITY_SKELETON: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0xE8, 0x43, 0x00, 0x00];

pub const RVA_GET_BONE_IDX_FROM_TAG: usize = 0x0007_46E0;
pub const ENTRY_GET_BONE_IDX_FROM_TAG: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

pub const RVA_GET_ENTITY_BONE_POS: usize = 0x00AA_A700;
pub const ENTRY_GET_ENTITY_BONE_POS: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x4C, 0x89, 0xC6];

pub const RVA_PUT_PIECE: usize = 0x0385_0C10;
pub const ENTRY_PUT_PIECE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56];

pub const RVA_ITEM_DEF: usize = 0x0006_5FB0;
pub const ENTRY_ITEM_DEF: &[u8] = &[0x0F, 0xB6, 0xC1, 0x48, 0x8D, 0x0C, 0x40, 0xC1, 0xE1, 0x04, 0x48, 0x03];

pub const RVA_LOOKUP_SKIN_TONE_RECORD: usize = 0x027B_E5E0;
pub const ENTRY_LOOKUP_SKIN_TONE_RECORD: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00, 0x00, 0x8D, 0x48, 0xFF];
pub const RVA_LOOKUP_SKIN_BASE_RECORD: usize = 0x027B_E570;
pub const ENTRY_LOOKUP_SKIN_BASE_RECORD: &[u8] = &[0x44, 0x8B, 0x0D, 0x59, 0x7C, 0x21, 0x08, 0x4C, 0x8D, 0x05];

pub const RVA_LOCK: usize = 0x0000_4B40;
pub const RVA_UNLOCK: usize = 0x04D9_DAB0;
pub const ENTRY_UNLOCK: &[u8] = &[0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10];
pub const RVA_NATIVES_LOCK: usize = 0x0AAD_44E0;

pub const RVA_DEFAULT_LOOK: usize = 0x05B5_6080;
pub const ENTRY_DEFAULT_LOOK: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
pub const RVA_LOAD_LOOK: usize = 0x05BA_FA20;
pub const ENTRY_LOAD_LOOK: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x70];

pub const RVA_ENTITY_TO_REF16: usize = 0x002A_6520;
pub const ENTRY_ENTITY_TO_REF16: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38];

pub const RVA_FREEZE_ENTITY: usize = 0x03C3_2630;
pub const ENTRY_FREEZE_ENTITY: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30];

pub const RVA_SET_ENTITY_COLLISION: usize = 0x0208_33E0;
pub const ENTRY_SET_ENTITY_COLLISION: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];

pub const RVA_WORLD_PROBE_CTOR: usize = 0x051A_E520;
pub const ENTRY_WORLD_PROBE_CTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_WORLD_PROBE_GET: usize = 0x04FE_BB80;
pub const ENTRY_WORLD_PROBE_GET: &[u8] = &[0x48, 0x8D, 0x81, 0xA0, 0x04, 0x00, 0x00, 0xC3];
pub const RVA_WORLD_PROBE_SET_SE: usize = 0x051A_E4B0;
pub const ENTRY_WORLD_PROBE_SET_SE: &[u8] = &[0xC4, 0xC1, 0x78, 0x28, 0x00, 0xC5, 0xF8, 0x28];
pub const RVA_WORLD_PROBE_SET_RES: usize = 0x04F6_5500;
pub const ENTRY_WORLD_PROBE_SET_RES: &[u8] = &[0x41, 0x81, 0xF8, 0xFE, 0xFF, 0x00, 0x00, 0xB8];
pub const RVA_WORLD_PROBE_SUBMIT: usize = 0x0141_ABE0;
pub const ENTRY_WORLD_PROBE_SUBMIT: &[u8] = &[0x48, 0x89, 0x91, 0x70, 0x04, 0x00, 0x00, 0x4C];
pub const WORLD_PROBE_FLAGS_MAP: u64 = 0x0004;
pub const WORLD_PROBE_FLAGS_MAP_AND_PROPS: u64 = 0x2084;
pub const WORLD_PROBE_TYPE_FLAGS: u64 = 0x0040_0000;

pub const RVA_INTERIOR_PROXY_POOL: usize = 0x09E5_76C8;
pub const RVA_DOOR_SYSTEM_POOL: usize = 0x07C2_2DF0;
pub const RVA_GET_INTERIOR_AT_COORDS: usize = 0x0196_E550;
pub const ENTRY_GET_INTERIOR_AT_COORDS: &[u8] = &[0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x28, 0x01, 0x48, 0x8D];
pub const RVA_GET_DOOR_ENTITY: usize = 0x054A_A3E0;
pub const ENTRY_GET_DOOR_ENTITY: &[u8] = &[0x81, 0xF9, 0xFF, 0xFF, 0x01, 0x00, 0x74, 0x4D, 0x48, 0x8B];
const PROXY_ARCH_KEY_OFF: usize = 0x00;
const PROXY_BBOX_MIN_OFF: usize = 0x30;
const PROXY_BBOX_MAX_OFF: usize = 0x40;
const DOOR_ENTITY_ID_OFF: usize = 0x2C;
const DOOR_FLAGS_OFF: usize = 0x34;
const DOOR_LOCK_MASK: u32 = 0x01B8_0441;

pub const RVA_SET_ENTITY_VISIBLE_MODULE: usize = 0x00B1_9CC0;
pub const ENTRY_SET_ENTITY_VISIBLE_MODULE: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x45, 0x89];

pub const RVA_SET_ENTITY_COORDS: usize = 0x01B7_4350;
pub const ENTRY_SET_ENTITY_COORDS: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00];

pub const RVA_CAM_FADE_OUT: usize = 0x03DD_C280;
pub const ENTRY_CAM_FADE_OUT: &[u8] = &[0x48, 0x83, 0xEC, 0x38, 0x4C, 0x8D, 0x44, 0x24];

pub const RVA_CAM_FADE_IN: usize = 0x05B6_DA90;
pub const ENTRY_CAM_FADE_IN: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x54, 0x24];

pub const RVA_CAM_IS_FADED_OUT: usize = 0x04F8_62F0;
pub const ENTRY_CAM_IS_FADED_OUT: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00];

pub const RVA_CAM_IS_FADED_IN: usize = 0x04F6_1CE0;
pub const ENTRY_CAM_IS_FADED_IN: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x37, 0x46, 0x02];

pub const RVA_CLEAR_PED_TASKS_IMM: usize = 0x04AA_4B50;
pub const ENTRY_CLEAR_PED_TASKS_IMM: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];

pub const RVA_CLEAR_PED_TASKS_PRIMARY: usize = 0x044F_74C0;
pub const ENTRY_CLEAR_PED_TASKS_PRIMARY: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48, 0x8B];

pub const RVA_CLEAR_PED_TASKS: usize = 0x044F_75D0;
pub const ENTRY_CLEAR_PED_TASKS: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x85, 0xC9, 0x74, 0x3E, 0x48, 0x89];

pub const RVA_CLEAR_PED_TASKS_IMM_REAL: usize = 0x01C9_7670;
pub const ENTRY_CLEAR_PED_TASKS_IMM_REAL: &[u8] = &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0x01, 0x48, 0x8B, 0x49];

pub const RVA_STOP_ANIM_TASK: usize = 0x044E_C5A0;
pub const ENTRY_STOP_ANIM_TASK: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60];

pub const RVA_FEED_POST_TYPE1: usize = 0x0225_C6F0;
pub const ENTRY_FEED_POST_TYPE1: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
pub const RVA_FEED_GUARD: usize = 0x074F_6B00;
pub const RVA_FEED_OBJ_PTR: usize = 0x078A_EF28;

pub const RVA_MODAL_ITEM_CTOR: usize = 0x0237_F610;
pub const ENTRY_MODAL_ITEM_CTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0xBA, 0x07, 0x00, 0x00, 0x00, 0x48, 0x89, 0xCE];
pub const RVA_FEED_POST_MODAL: usize = 0x0225_CCB0;
pub const ENTRY_FEED_POST_MODAL: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0xB9, 0xF8, 0x00, 0x00, 0x00];
pub const RVA_FEED_DISMISS: usize = 0x0225_D290;
pub const ENTRY_FEED_DISMISS: &[u8] =
    &[0x48, 0x83, 0xEC, 0x38, 0x48, 0x8D, 0x44, 0x24, 0x20, 0x48, 0x81, 0xC1, 0x18, 0x14, 0x00, 0x00];
pub const RVA_UI_EVENT_BUS_DISPATCH: usize = 0x0224_CD60;
pub const ENTRY_UI_EVENT_BUS_DISPATCH: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x48, 0x89, 0xD6, 0x48, 0x89, 0xCB];

pub const RVA_GAME_ALLOC: usize = 0x04F9_7130;
pub const ENTRY_GAME_ALLOC: &[u8] = &[0xBA, 0x10, 0x00, 0x00, 0x00, 0xE9, 0x36, 0x50, 0xE0, 0xFF];

pub const RVA_MODEL_REQ_REQUEST: usize = 0x016F_74F0;
pub const ENTRY_MODEL_REQ_REQUEST: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60, 0x48, 0x89, 0xD3];
pub const RVA_MODEL_REQ_HAS_LOADED: usize = 0x0207_8B00;
pub const ENTRY_MODEL_REQ_HAS_LOADED: &[u8] = &[0x0F, 0xB6, 0x41, 0x14, 0x83, 0xF8, 0x01, 0x75, 0x09, 0x48];
pub const RVA_MODEL_REQ_RELEASE: usize = 0x0161_1D80;
pub const ENTRY_MODEL_REQ_RELEASE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x0F, 0xB6, 0x41, 0x14, 0x83];
pub const RVA_STR_REQ_MODEL: usize = 0x007A_0F90;
pub const ENTRY_STR_REQ_MODEL: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];
pub const RVA_STR_REQ_HAS_LOADED: usize = 0x0530_80E0;
pub const ENTRY_STR_REQ_HAS_LOADED: &[u8] = &[0x0F, 0xB7, 0x01, 0xA9, 0xFF, 0x3F, 0x00, 0x00, 0x0F, 0x85];
pub const RVA_STR_REQ_RELEASE: usize = 0x052D_56F0;
pub const ENTRY_STR_REQ_RELEASE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x0F, 0xB7, 0x01, 0xA9, 0xFF];
pub const RVA_MODEL_HAS_LOADED: usize = 0x04F1_6110;
pub const ENTRY_MODEL_HAS_LOADED: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_STR_REQ_TAG: usize = 0x0AAE_B6EC;

pub const RVA_GET_MODEL_LOOK_ENTRY: usize = 0x05B5_6120;
pub const ENTRY_GET_MODEL_LOOK_ENTRY: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD6, 0xE8, 0xA4, 0xC8, 0x33, 0xFF];
pub const RVA_HAS_LOOK_LOADED: usize = 0x0032_AC60;
pub const ENTRY_HAS_LOOK_LOADED: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x89, 0xC8, 0xF7];
pub const MANDY_PIPEWORK_OUTFIT_ID: u32 = 0x181B_1544;

pub const RVA_GET_ENTITY_PROMPT_NAME_COMP: usize = 0x0275_1110;
pub const ENTRY_GET_ENTITY_PROMPT_NAME_COMP: &[u8] = &[0xB8, 0x11, 0x05, 0x00, 0x00, 0x48, 0x8D, 0x15, 0x94, 0xE2, 0x46, 0x08];
pub const RVA_ADD_ENTITY_PROMPT_NAME_COMP: usize = 0x01A5_CAE0;
pub const ENTRY_ADD_ENTITY_PROMPT_NAME_COMP: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0xB8];
pub const RVA_ENTITY_PROMPT_NAME_MGR: usize = 0x0993_C290;
pub const RVA_ENTITY_PROMPT_NAME_POOL: usize = 0x099A_B020;
pub const MANDY_PROMPT_NAME_HASH: u32 = 0x2CF6_1041;

pub const RVA_PED_CREATE_PARAMS_INIT: usize = 0x009A_C2E0;
pub const ENTRY_PED_CREATE_PARAMS_INIT: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x29, 0x74];
pub const RVA_PED_CREATE_DIRECT: usize = 0x03B6_A750;
pub const ENTRY_PED_CREATE_DIRECT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x80, 0x79, 0x08];
pub const RVA_PED_POST_SPAWN_INIT: usize = 0x0128_AC60;
pub const ENTRY_PED_POST_SPAWN_INIT: &[u8] = &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x44, 0x89, 0xC3, 0x41];
pub const RVA_QUEUE_DESTROY_ENTITY: usize = 0x009E_A7E0;
pub const ENTRY_QUEUE_DESTROY_ENTITY: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_DESTROY_PED: usize = 0x0124_D700;
pub const ENTRY_DESTROY_PED: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_DESTROY_VEHICLE: usize = 0x0236_3D20;
pub const ENTRY_DESTROY_VEHICLE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
pub const RVA_CAN_PED_BE_DELETED: usize = 0x050C_1070;
pub const ENTRY_CAN_PED_BE_DELETED: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

pub const RVA_REQ_APPLY: usize = 0x0277_82F0;
pub const ENTRY_REQ_APPLY: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00];

pub const RVA_APPLY_OUTFIT: usize = 0x0277_8520;
pub const ENTRY_APPLY_OUTFIT: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];

pub const RVA_IS_PED_DEAD_OR_DYING: usize = 0x04E2_3920;
pub const ENTRY_IS_PED_DEAD_OR_DYING: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x83];
pub const RVA_GET_PED_VEHICLE: usize = 0x04DD_7510;
pub const ENTRY_GET_PED_VEHICLE: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x0F, 0xF6, 0x40];

pub const RVA_GET_PED_GROUP_INDEX: usize = 0x05E8_F3B0;
pub const ENTRY_GET_PED_GROUP_INDEX: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0xC5];
pub const RVA_SET_GROUP_SEPARATION_RANGE: usize = 0x04BE_2E40;
pub const ENTRY_SET_GROUP_SEPARATION_RANGE: &[u8] = &[0x48, 0x83, 0xEC, 0x48, 0xC5, 0xF8, 0x29, 0x74];
pub const RVA_SET_GROUP_FORMATION: usize = 0x04BE_2E90;
pub const ENTRY_SET_GROUP_FORMATION: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8];
pub const RVA_SET_PED_AS_GROUP_MEMBER: usize = 0x04BE_21E0;
pub const ENTRY_SET_PED_AS_GROUP_MEMBER: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53];
pub const RVA_SET_PED_NEVER_LEAVES_GROUP: usize = 0x04BE_1A70;
pub const ENTRY_SET_PED_NEVER_LEAVES_GROUP: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC];
pub const RVA_IS_PED_IN_GROUP_OF: usize = 0x04BE_7A90;
pub const ENTRY_IS_PED_IN_GROUP_OF: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38];
pub const RVA_REMOVE_PED_FROM_GROUP: usize = 0x04BE_5690;
pub const ENTRY_REMOVE_PED_FROM_GROUP: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B];

pub const REL_PLAYER_ALLY_HASH: u32 = 0xA448_EF1C;
pub const PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION: u32 = 222;
pub const RVA_SET_PED_REL_GROUP_HASH: usize = 0x0174_2AA0;
pub const ENTRY_SET_PED_REL_GROUP_HASH: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];
pub const RVA_GET_REL_GROUP: usize = 0x04FC_0450;
pub const ENTRY_GET_REL_GROUP: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_SET_PED_CONFIG_FLAG: usize = 0x0126_7370;
pub const ENTRY_SET_PED_CONFIG_FLAG: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
pub const RVA_GET_PED_INTEL_EVENTS: usize = 0x04D9_F7C0;
pub const ENTRY_GET_PED_INTEL_EVENTS: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D];
pub const RVA_CLEAR_PED_NON_TEMP_EVENTS: usize = 0x009C_4A90;
pub const ENTRY_CLEAR_PED_NON_TEMP_EVENTS: &[u8] = &[0x45, 0x89, 0xC1, 0x41, 0x89, 0xD0, 0x31, 0xD2];
pub const RVA_GET_PED_EVENT_BLOCKING_COMP: usize = 0x04ED_A820;
pub const ENTRY_GET_PED_EVENT_BLOCKING_COMP: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D];
pub const RVA_SET_PED_EVENT_BLOCKING: usize = 0x0043_9150;
pub const ENTRY_SET_PED_EVENT_BLOCKING: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57];

pub const RVA_TASK_FOLLOW_NAV_MESH_TO_COORD: usize = 0x044E_80A0;
pub const ENTRY_TASK_FOLLOW_NAV_MESH_TO_COORD: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x80, 0x05, 0x00];
pub const RVA_TASK_WANDER_STANDARD: usize = 0x044D_4DC0;
pub const ENTRY_TASK_WANDER_STANDARD: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00];
pub const RVA_GET_PED_INTELLIGENCE: usize = 0x04DA_10F0;
pub const ENTRY_GET_PED_INTELLIGENCE: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00];
pub const RVA_GET_REQ_INFO: usize = 0x04E5_9150;
pub const ENTRY_GET_REQ_INFO: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
pub const RVA_FIND_TASK_ACTIVE_BY_TYPE: usize = 0x04F3_EA60;
pub const ENTRY_FIND_TASK_ACTIVE_BY_TYPE: &[u8] = &[0x8B, 0x05, 0xF2, 0x57, 0xCF, 0x02, 0x4C, 0x8D, 0x0D, 0xA3, 0x65, 0xA1];
pub const TASK_ID_CONTROL_MOVEMENT: u32 = 0x108;
pub const TASK_ID_TURN_TO_FACE_ENTITY: u32 = 0x05;
pub const TASK_ID_ENTER_VEHICLE: u32 = 0x30;
pub const TASK_ID_VEHICLE_DRIVE_TO_COORD: u32 = 0xCD;
pub const TASK_ID_SCRIPTED_ANIM: u32 = 0x97;
pub const RVA_GET_SCRIPT_TASK_STATUS: usize = 0x044F_5070;
pub const ENTRY_GET_SCRIPT_TASK_STATUS: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCF, 0x89, 0xD1, 0xE8, 0xDF];
pub const RVA_TASK_TURN_PED_TO_FACE_ENTITY: usize = 0x044E_C280;
pub const ENTRY_TASK_TURN_PED_TO_FACE_ENTITY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00];

pub const RVA_REQ_NAMED_PTFX: usize = 0x0446_BB40;
pub const ENTRY_REQ_NAMED_PTFX: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x60, 0x89, 0xCE, 0xE8, 0x24, 0xE8];
pub const RVA_HAS_NAMED_PTFX: usize = 0x0446_CA30;
pub const ENTRY_HAS_NAMED_PTFX: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0xE7, 0x70, 0x51, 0xFE, 0x48];
pub const RVA_USE_PTFX_ASSET: usize = 0x03C2_1790;
pub const ENTRY_USE_PTFX_ASSET: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xCE, 0xE8, 0xD4, 0x8B];
pub const RVA_START_PTFX_NL_COORD: usize = 0x03C2_22E0;
pub const ENTRY_START_PTFX_NL_COORD: &[u8] = &[0x56, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0xC4, 0xC1, 0x78, 0x28];
pub const RVA_SET_PTFX_NL_COLOUR: usize = 0x03C2_3480;
pub const ENTRY_SET_PTFX_NL_COLOUR: &[u8] = &[0xE9, 0xFB, 0x1A, 0xD6, 0xFE];
pub const RVA_SET_PTFX_NL_ALPHA: usize = 0x03C2_3490;
pub const ENTRY_SET_PTFX_NL_ALPHA: &[u8] = &[0xE9, 0x0B, 0x1B, 0xD6, 0xFE];
pub const RVA_START_PTFX_LOOPED_COORD: usize = 0x03C2_30B0;
pub const ENTRY_START_PTFX_LOOPED_COORD: &[u8] = &[0x56, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0xC4, 0xC1, 0x78, 0x28];
pub const RVA_SET_PTFX_LOOPED_COLOUR: usize = 0x03C2_1A40;
pub const ENTRY_SET_PTFX_LOOPED_COLOUR: &[u8] = &[0x48, 0x83, 0xEC, 0x38, 0xC4, 0xE3, 0x71, 0x21, 0xC2, 0x10];
pub const RVA_SET_PTFX_LOOPED_ALPHA: usize = 0x03C2_1A70;
pub const ENTRY_SET_PTFX_LOOPED_ALPHA: &[u8] = &[0xE9, 0x6B, 0x3B, 0xD6, 0xFE];
pub const RVA_SET_PTFX_LOOPED_OFFSETS: usize = 0x03C2_19A0;
pub const ENTRY_SET_PTFX_LOOPED_OFFSETS: &[u8] = &[0x48, 0x83, 0xEC, 0x48, 0xC4, 0xC1, 0x78, 0x28, 0x00, 0x4C];
pub const RVA_STOP_PTFX_LOOPED: usize = 0x03C2_2590;
pub const ENTRY_STOP_PTFX_LOOPED: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xC9, 0x7E, 0x28, 0x31];

pub const RVA_IS_JUMP_OR_CLIMB_BLOCKED: usize = 0x009F_5140;
pub const ENTRY_IS_JUMP_OR_CLIMB_BLOCKED: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
pub const RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE: usize = 0x0541_4F10;
pub const ENTRY_IS_POS_IN_RESTRICTED_CLIMB_ZONE: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
pub const RVA_PROCESS_PED_BLOCKING_PUSH_OUT: usize = 0x00BF_8E50;
pub const ENTRY_PROCESS_PED_BLOCKING_PUSH_OUT: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00];

pub const RVA_STOP_CURRENT_PLAYING_SPEECH: usize = 0x03CE_A820;
pub const ENTRY_STOP_CURRENT_PLAYING_SPEECH: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x24, 0x8B, 0x89, 0x9C];
pub const RVA_SAFE_DESTROY_PED_CORE: usize = 0x01A2_3380;
pub const ENTRY_SAFE_DESTROY_PED_CORE: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x8B, 0xB9, 0x9C, 0x00, 0x00, 0x00];
pub const RVA_ADD_SCENARIO_BLOCKING_AABB: usize = 0x02CE_FA90;
pub const ENTRY_ADD_SCENARIO_BLOCKING_AABB: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x80, 0x3D, 0x06, 0x79, 0xF3];
pub const RVA_REMOVE_SCENARIO_BLOCKING_AREA: usize = 0x058C_A8C0;
pub const ENTRY_REMOVE_SCENARIO_BLOCKING_AREA: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x83, 0xF9, 0xFF, 0x74, 0x38, 0x89, 0xC8, 0x25];
pub const RVA_GET_COMP_33: usize = 0x04DA_6540;
pub const ENTRY_GET_COMP_33: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00];
pub const RVA_GET_WANTED_COMP: usize = 0x04F6_8B80;
pub const ENTRY_GET_WANTED_COMP: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
pub const RVA_RESET_TRESPASS_SUBTRACKER: usize = 0x0583_5130;
pub const ENTRY_RESET_TRESPASS_SUBTRACKER: &[u8] = &[0xC5, 0xFA, 0x10, 0x0D, 0xF0, 0x73, 0x92, 0x00, 0x31, 0xC0, 0xC5, 0xF8];
pub const RVA_GET_PED_FLAGS: usize = 0x04EF_6280;
pub const ENTRY_GET_PED_FLAGS: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
pub const RVA_GET_COMP_13_JUMP_CLIMB: usize = 0x050B_D950;
pub const ENTRY_GET_COMP_13_JUMP_CLIMB: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00];
pub const RVA_IS_PED_IN_CZ_ROSTER: usize = 0x04BE_87A0;
pub const ENTRY_IS_PED_IN_CZ_ROSTER: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0xAD, 0x08, 0xE0, 0x05, 0x44];
pub const RVA_GET_COMP_3B_PED_CZ: usize = 0x04EF_6110;
pub const ENTRY_GET_COMP_3B_PED_CZ: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00];
pub const RVA_GET_PED_CZ_HASH: usize = 0x0214_5130;
pub const ENTRY_GET_PED_CZ_HASH: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x31, 0xF6, 0x48, 0x85, 0xC9, 0x74, 0x25];
pub const RVA_SET_CZ_GROUP_ALERTED: usize = 0x04BD_F660;
pub const ENTRY_SET_CZ_GROUP_ALERTED: &[u8] = &[0x48, 0x8B, 0x05, 0xF1, 0x99, 0xE0, 0x05, 0x44, 0x8B, 0x88, 0x80, 0x00];
pub const DEFAULT_NAVMESH_FINAL_HEADING: f32 = 40_000.0;
pub const RVA_TASK_GO_STRAIGHT_TO_COORD: usize = 0x044E_8930;
pub const ENTRY_TASK_GO_STRAIGHT_TO_COORD: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xE8, 0x03, 0x00, 0x00, 0xC5, 0xF8, 0x29, 0xBC];
pub const RVA_TASK_ENTER_VEHICLE: usize = 0x0580_3700;
pub const ENTRY_TASK_ENTER_VEHICLE: &[u8] = &[0x48, 0x81, 0xEC, 0xC8, 0x00, 0x00, 0x00, 0xC5, 0xF8, 0x28, 0x01, 0xC5];
pub const RVA_TASK_LEAVE_VEHICLE: usize = 0x044E_1EA0;
pub const ENTRY_TASK_LEAVE_VEHICLE: &[u8] = &[0x48, 0x83, 0xEC, 0x68, 0xC4, 0xC1, 0x78, 0x10, 0x01, 0x4C, 0x8D, 0x4C, 0x24, 0x50];
pub const RVA_SET_PED_INTO_VEHICLE: usize = 0x04C0_3010;
pub const ENTRY_SET_PED_INTO_VEHICLE: &[u8] = &[0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x10, 0x02, 0x48, 0x8D];
pub const RVA_SET_VEHICLE_LOCK_STATE: usize = 0x00FC_5030;

pub const RVA_SET_VEH_LOCK_FLAG: usize = 0x0214_6120;
pub const ENTRY_SET_VEH_LOCK_FLAG: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x01, 0x48, 0x8B];
pub const RVA_SET_VEH_EXCLUSIVE_DRIVER: usize = 0x04A9_D860;
pub const ENTRY_SET_VEH_EXCLUSIVE_DRIVER: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x41, 0x83, 0xF8, 0x01, 0x77];
pub const RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK: usize = 0x05E8_B5C0;
pub const ENTRY_SET_VEH_INDIVIDUAL_DOOR_LOCK: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0x01, 0x48];
pub const RVA_SET_PED_PASSENGER_OPT: usize = 0x0214_46D0;
pub const ENTRY_SET_PED_PASSENGER_OPT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x01, 0x48, 0x8B];
pub const REL_GROUP_TAXI_DRIVER: u32 = 0x52F3_C299;

pub const RVA_TASK_VEH_DRIVE_TO_COORD_TAXI: usize = 0x05C3_A530;
pub const ENTRY_TASK_VEH_DRIVE_TO_COORD_TAXI: &[u8] = &[0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00, 0xC4, 0xC1, 0x78, 0x28, 0x10];
pub const RVA_TASK_VEH_DRIVE_TO_COORD: usize = 0x044D_A330;
pub const ENTRY_TASK_VEH_DRIVE_TO_COORD: &[u8] = &[0x48, 0x83, 0xEC, 0x78, 0xC4, 0xC1, 0x78, 0x28, 0x08, 0x4C];
pub const RVA_TASK_VEH_PARK: usize = 0x044D_8670;
pub const ENTRY_TASK_VEH_PARK: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81];
pub const RVA_TASK_VEH_WANDER: usize = 0x01B7_E0E0;
pub const ENTRY_TASK_VEH_WANDER: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xD0];
pub const DRIVING_MODE_TAXI: i32 = 0x0010_4007;

pub const RVA_GET_CURRENT_SCRIPT_HANDLER: usize = 0x00A5_4D90;
pub const ENTRY_GET_CURRENT_SCRIPT_HANDLER: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8D, 0x74, 0x24, 0x2C];
pub const RVA_DOES_ANIM_DICT_EXIST: usize = 0x0446_D550;
pub const ENTRY_DOES_ANIM_DICT_EXIST: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xC9, 0x74, 0x5E, 0x48];
pub const RVA_REQUEST_ANIM_DICT: usize = 0x0446_BE10;
pub const ENTRY_REQUEST_ANIM_DICT: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x68, 0x85, 0xC9, 0x0F, 0x84];
pub const RVA_HAS_ANIM_DICT_LOADED: usize = 0x0446_CCC0;
pub const ENTRY_HAS_ANIM_DICT_LOADED: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x85, 0xC9, 0x0F, 0x84];
pub const RVA_REMOVE_ANIM_DICT: usize = 0x0446_C130;
pub const ENTRY_REMOVE_ANIM_DICT: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xC9, 0x0F, 0x84, 0x8B];
pub const RVA_GET_ANIM_CLIP: usize = 0x0139_6220;
pub const ENTRY_GET_ANIM_CLIP: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40];
pub const RVA_CLIP_GET_INITIAL_TRANSFORM: usize = 0x0082_48E0;
pub const ENTRY_CLIP_GET_INITIAL_TRANSFORM: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0xC5, 0xF8, 0x29];
pub const RVA_TASK_SCRIPTED_ANIM: usize = 0x044F_2930;
pub const ENTRY_TASK_SCRIPTED_ANIM: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];

pub const ANIM_FLAG_LOOPING: u64 = 1 << 0;
pub const ANIM_FLAG_NOT_INTERRUPTABLE: u64 = 1 << 3;
pub const ANIM_FLAG_OVERRIDE_PHYSICS: u64 = 1 << 8;
pub const ANIM_FLAG_EXTRACT_INITIAL_OFFSET: u64 = 1 << 11;
pub const ANIM_FLAG_USE_KINEMATIC_PHYSICS: u64 = 1 << 15;

pub const RVA_OBJ_PROVIDER_PTR: usize = 0x09E2_4DE8;
pub const RVA_UIFEED_TYPE4_AUX_PTR: usize = 0x09E2_4DC8;
pub const RVA_OBJ_SET_STRING: usize = 0x0150_4870;
pub const ENTRY_OBJ_SET_STRING: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x44, 0x24];
pub const RVA_OBJ_SHOW: usize = 0x0150_3450;
pub const ENTRY_OBJ_SHOW: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x8A];
pub const RVA_OBJ_HIDE: usize = 0x0239_6E80;
pub const ENTRY_OBJ_HIDE: &[u8] = &[0x80, 0xB9, 0x35, 0x05, 0x00, 0x00, 0x01, 0x75, 0x1B, 0xC7];
pub const RVA_OBJ_SET_CACHED: usize = 0x0239_6E20;
pub const ENTRY_OBJ_SET_CACHED: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCE, 0x48, 0x8D];
pub const RVA_OBJ_CLEAR_CACHED: usize = 0x0239_6E60;
pub const ENTRY_OBJ_CLEAR_CACHED: &[u8] = &[0x80, 0xB9, 0x30, 0x03, 0x00, 0x00, 0x00, 0x74, 0x0F, 0x48];

pub const RVA_BLIP_GET_MGR: usize = 0x00C1_A840;
pub const ENTRY_BLIP_GET_MGR: &[u8] = &[0x48, 0x8B, 0x05, 0x89, 0x03, 0xD8, 0x08, 0xC3, 0xCC, 0xCC];
pub const RVA_BLIP_CREATE: usize = 0x00C1_C150;
pub const ENTRY_BLIP_CREATE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x49];
pub const RVA_BLIP_DESTROY: usize = 0x001F_13D0;
pub const ENTRY_BLIP_DESTROY: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x85, 0xD2, 0x74, 0x1D, 0x48];
pub const RVA_BLIP_FROM_HANDLE: usize = 0x0154_46D0;
pub const ENTRY_BLIP_FROM_HANDLE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xCE, 0xE8, 0x64, 0x44];
pub const RVA_BLIP_SET_SPRITE: usize = 0x00C1_BA00;
pub const ENTRY_BLIP_SET_SPRITE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xD2, 0x0F];
pub const RVA_BLIP_ADD_MODIFIER: usize = 0x00C1_BB10;
pub const ENTRY_BLIP_ADD_MODIFIER: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x8A, 0x81, 0x4B, 0x01];
pub const RVA_BLIP_SET_NAME: usize = 0x00C1_B770;
pub const ENTRY_BLIP_SET_NAME: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x8A, 0x81, 0x4B];
pub const RVA_BLIP_MAKE_STR: usize = 0x0375_E010;
pub const ENTRY_BLIP_MAKE_STR: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];
pub const RVA_BLIP_FREE_STR: usize = 0x00C1_B950;
pub const ENTRY_BLIP_FREE_STR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x31, 0xD2, 0x48, 0x89, 0xCE];
pub const RVA_BLIP_SET_COORDS: usize = 0x044E_F2D0;
pub const ENTRY_BLIP_SET_COORDS: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xD6, 0xE8, 0xF3];
pub const RVA_GPS_SET_BLIP: usize = 0x022D_DFD0;
pub const ENTRY_GPS_SET_BLIP: &[u8] = &[0x89, 0x91, 0xBC, 0x04, 0x00, 0x00, 0x48, 0x8B, 0x89, 0xF0];
pub const RVA_MAP_SET_BLIP_ROUTE: usize = 0x02D1_EC70;
pub const ENTRY_MAP_SET_BLIP_ROUTE: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xD8, 0x00, 0x00];
pub const RVA_GPS_CLEAR_ROUTE: usize = 0x02A7_8F40;
pub const ENTRY_GPS_CLEAR_ROUTE: &[u8] = &[0xE9, 0x0B, 0x00, 0x00, 0x00, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC];
const RVA_BLIP_COORD_SRC_VTABLE: usize = 0x066E_0090;
const RVA_GPS_MGR_PTR: usize = 0x074F_C260;
const RVA_GPS_ROUTE_MGR_PTR: usize = 0x07BC_7E88;
pub const GPS_ROUTE_COLOR_MISSION: u32 = 0x0490_DEB3;

pub const RVA_GET_LOCAL_INVENTORY: usize = 0x00D0_C870;
pub const ENTRY_GET_LOCAL_INVENTORY: &[u8] = &[0x48, 0x8B, 0x05, 0xC1, 0xA5, 0xE4, 0x09, 0x48, 0x85, 0xC0];
pub const RVA_GET_PED_INVENTORY: usize = 0x004D_D470;
pub const ENTRY_GET_PED_INVENTORY: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48];
pub const RVA_ITEM_DEF_DB_PTR: usize = 0x0ABB_75A0;
pub const RVA_ITEM_DEF_MGR_FIND: usize = 0x00B1_ED80;
pub const ENTRY_ITEM_DEF_MGR_FIND: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xD6, 0x48, 0x89];
pub const RVA_GET_CURRENCY_BALANCE: usize = 0x00B1_EF00;
pub const ENTRY_GET_CURRENCY_BALANCE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00];
pub const RVA_GET_TOTAL_CASH: usize = 0x00B7_CA30;
pub const ENTRY_GET_TOTAL_CASH: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0xFD, 0xA3, 0xFD];
pub const RVA_IS_SP_CURRENCY_INV: usize = 0x00B7_CB20;
pub const ENTRY_IS_SP_CURRENCY_INV: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x01, 0xFF, 0x50, 0x08];
pub const RVA_HUD_REFRESH_ALL_CASH: usize = 0x05B7_6B10;
pub const ENTRY_HUD_REFRESH_ALL_CASH: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0xE8, 0xF4, 0x5D];
pub const RVA_HUD_SYNC_CASH: usize = 0x05A8_20C0;
pub const ENTRY_HUD_SYNC_CASH: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0xBA, 0x83, 0x70, 0x40];
pub const RVA_INV_REMOVE_ITEM_AUTO: usize = 0x02EC_18F0;
pub const ENTRY_INV_REMOVE_ITEM_AUTO: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];
pub const RVA_INV_ADD_ITEM_AUTO: usize = 0x02EC_47E0;
pub const ENTRY_INV_ADD_ITEM_AUTO: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];

pub const HASH_CURRENCY_CAT: u32 = 0x7C40_7083;
pub const HASH_SP_CASH_96F2: u32 = 0x96F2_DE61;
pub const INV_REMOVE_CONTAINER_FILTER: u32 = 0xA121_2100;
pub const INV_REMOVE_REASON_SPEND: u32 = 0x518E_5C1C;
pub const INV_GRANT_REASON_DEFAULT: u32 = 0xBC94_03C8;

pub const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
pub const RVA_PED_POOL: usize = 0x0ABB_6918;
pub const RVA_VEHICLE_POOL: usize = 0x0ABB_E8C8;
pub const RVA_VEH_GET_NUM_SEATS: usize = 0x050E_1770;
pub const ENTRY_VEH_GET_NUM_SEATS: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x37, 0x4B, 0xCD, 0xFF, 0x48];
pub const RVA_GET_SEAT_MANAGER: usize = 0x04EB_3780;
pub const ENTRY_GET_SEAT_MANAGER: &[u8] = &[0xB8, 0x11, 0x05, 0x00, 0x00, 0x48, 0x8D, 0x15, 0x24, 0xBC, 0xD0, 0x05];
pub const RVA_GET_PED_IN_SEAT: usize = 0x04DB_6390;
pub const ENTRY_GET_PED_IN_SEAT: &[u8] = &[0x83, 0xFA, 0x0F, 0x77, 0x5F, 0x89, 0xD0, 0x8B, 0x54, 0x81, 0x44, 0x48];
pub const RVA_OBJECT_POOL: usize = 0x0ABB_E2E8;
pub const RVA_BUILDING_POOL: usize = 0x0A9E_C938;
pub const RVA_COMP_MUL: usize = 0x0ABB_EECC;
pub const RVA_COMP_TABLE: usize = 0x0ABB_EED8;
pub const RVA_COMP_POOL: usize = 0x0ABB_EEE8;

const RVA_MAP_COUNT: usize = 0x076D_5CD4;
const RVA_MAP_BUCKETS: usize = 0x076D_5CD8;
const RVA_IN_USE: usize = 0x076D_5CC0;
const RVA_RECORDS: usize = 0x076D_5C98;
const RVA_STRIDE: usize = 0x076D_5CA0;
const BUCKET_STRIDE: usize = 0x58;
const NO_MODEL: u32 = 0x003F_FFFF;

pub const MANDY_MODEL_KEY: u64 = 0x9546_0BFD_B390_7738;
pub const VICKI_MODEL_KEY: u64 = 0x6307_3D1E_E4A0_783A;
pub const JASON_MODEL_KEY: u64 = 0xFBF1_DAE4_1545_B75D;
pub const LUCIA_MODEL_KEY: u64 = 0x6B13_B6B4_3F95_9856;
pub const MANDY_TONE_MODEL_KEY: u64 = 0x60C2_ED33_168C_A0AB;
pub const ALL_TONES_NUDE_MODEL_KEY: u64 = 0x0C33_6006_DF26_28F4;
pub const VICKI_GENITALS_MODEL_KEY: u64 = 0x701B_45EC_E9EE_F895;
pub const MALE_GEN_CAU_MODEL_KEY: u64 = 0x2A48_446C_69F9_D5FA;
pub const MALE_GEN_BLK_MODEL_KEY: u64 = 0x1AC3_3233_2A7E_7C3F;
pub const MALE_GEN_TAN_MODEL_KEY: u64 = 0x8137_9303_F4EC_ADD1;
pub const MALE_GEN_FAIR_MODEL_KEY: u64 = 0x2B7C_732F_AAC1_D224;
const RECORD_WARDROBE_OFF: usize = 0x21C;

pub const ENT_MODEL_INFO_OFF: usize = 0x20;
pub const ENT_KIND_OFF: usize = 0x30;
pub const ENT_FLAGS_OFF: usize = 0x34;
pub const ENT_RIGHT_OFF: usize = 0x40;
pub const ENT_FWD_OFF: usize = 0x50;
pub const ENT_UP_OFF: usize = 0x60;
pub const ENT_POS_OFF: usize = 0x70;
pub const ENT_HANDLE_OFF: usize = 0x9C;

pub const MI_BB_MIN_OFF: usize = 0x30;
pub const MI_BB_MAX_OFF: usize = 0x40;
pub const MI_KEY64_OFF: usize = 0x60;
pub const MI_SPECIES_OFF: usize = 0x264;
pub const MI_GENDER_FLAGS_OFF: usize = 0x294;
pub const REQ_INFO_GENDER_FLAGS_OFF: usize = 0x2B;
pub const PED_SPECIES_HUMAN: u32 = 0xF6A7_0676;

pub const RVA_PAD_UPDATE_SLOT: usize = 0x065F_1CD0;
pub const RVA_PAD_APPLY: usize = 0x00C1_6250;
pub const RVA_PAD_APPLY_SLOT: usize = 0x065F_1CF0;
pub const PAD_CONNECTED_OFF: usize = 0x045C;
pub const PAD_LEFT_TRIGGER_OFF: usize = 0x48;
pub const PAD_RIGHT_TRIGGER_OFF: usize = 0x4C;
pub const PAD_LEFT_STICK_X_OFF: usize = 0x498;
pub const PAD_LEFT_STICK_Y_OFF: usize = 0x49C;
pub const PAD_RIGHT_STICK_X_OFF: usize = 0x4A0;
pub const PAD_RIGHT_STICK_Y_OFF: usize = 0x4A4;
pub const PAD_BUTTONS_OFF: usize = 0x4A8;
pub const PAD_CUR_BUTTONS_OFF: usize = 0x30;

pub const RVA_EFFECT_VTBL_OFF: usize = 0x065F_0AD0;
pub const RVA_EFFECT_VTBL_FEEDBACK: usize = 0x065F_0AF0;
pub const RVA_EFFECT_VTBL_VIBRATION: usize = 0x065F_0B30;
pub const RVA_EFFECT_VTBL_SLOPE: usize = 0x065F_0B90;

#[inline]
pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

pub fn verify_all_entries(b: usize) -> Result<(), String> {
    let table: &[(&str, usize, &[u8])] = &[
        ("crSkeleton::Update", RVA_CR_SKELETON_UPDATE, ENTRY_CR_SKELETON_UPDATE),
        ("crSkeleton::PoseAndUpdateFused", RVA_CR_SKELETON_POSE_UPDATE, ENTRY_CR_SKELETON_POSE_UPDATE),
        ("crExpressions::ProcessAll", RVA_CR_EXPR_PROCESS_ALL, ENTRY_CR_EXPR_PROCESS_ALL),
        ("crSkeleton::ComputeBoneObj", RVA_COMPUTE_BONE_OBJ, ENTRY_COMPUTE_BONE_OBJ),
        ("smhGroomInstance::UpdateBBox", RVA_SMH_UPDATE_BBOX, ENTRY_SMH_UPDATE_BBOX),
        ("smhGroomInstance::PackBBox", RVA_SMH_PACK_BBOX, ENTRY_SMH_PACK_BBOX),
        ("smhGroom::ComputeSkinnedBBox", RVA_SMH_COMPUTE_BBOX, ENTRY_SMH_COMPUTE_BBOX),
        ("smhGroomInstance::BuildSimDispatch", RVA_SMH_BUILD_SIM_DISPATCH, ENTRY_SMH_BUILD_SIM_DISPATCH),
        ("CAnimDirectorComponentSecMo::SyncNodeFlags", RVA_SECMO_SYNC_NODE_FLAGS, ENTRY_SECMO_SYNC_NODE_FLAGS),
        ("CAnimDirectorComponentSecMo::InitNodeFlags", RVA_SECMO_INIT_NODE_FLAGS, ENTRY_SECMO_INIT_NODE_FLAGS),
        ("camManager::PropagateFrame", RVA_PROPAGATE_FRAME, ENTRY_PROPAGATE_FRAME),
        ("TryGetViewModeController", RVA_TRY_GET_VIEW_MODE_CTL, ENTRY_TRY_GET_VIEW_MODE_CTL),
        ("scrThread::UpdateAll", RVA_SCR_UPDATE_ALL, ENTRY_SCR_UPDATE_ALL),
        ("scrFiberScheduler::DrainPending", RVA_SCR_FIBER_DRAIN, ENTRY_SCR_FIBER_DRAIN),
        ("CConversationDirector::Update", RVA_CONV_DIR_UPDATE, ENTRY_CONV_DIR_UPDATE),
        ("audNorthAudioEngine::UnPause", RVA_AUDIO_UNPAUSE, ENTRY_AUDIO_UNPAUSE),
        ("audNorthAudioEngine::PauseStreams", RVA_AUDIO_PAUSE_STREAMS, ENTRY_AUDIO_PAUSE_STREAMS),
        ("audNorthAudioEngine::UnPauseStreams", RVA_AUDIO_UNPAUSE_STREAMS, ENTRY_AUDIO_PAUSE_STREAMS),
        ("ComputeSpeechTimerId", RVA_COMPUTE_SPEECH_TIMER_ID, ENTRY_COMPUTE_SPEECH_TIMER_ID),
        ("GetAudioEngine", RVA_GET_AUDIO_ENGINE, ENTRY_GET_AUDIO_ENGINE),
        ("fwTimer::AddPauseRequest", RVA_TIMER_ADD_PAUSE_REQ, ENTRY_TIMER_ADD_PAUSE_REQ),
        ("fwTimer::RemovePauseRequest", RVA_TIMER_REMOVE_PAUSE_REQ, ENTRY_TIMER_REMOVE_PAUSE_REQ),
        ("CAnimSceneManager::Update", RVA_ANIM_SCENE_MGR_UPDATE, ENTRY_ANIM_SCENE_MGR_UPDATE),
        ("CAnimSceneManager::UpdateStage", RVA_ANIM_SCENE_UPDATE_STAGE, ENTRY_ANIM_SCENE_UPDATE_STAGE),
        ("CAnimSceneManager::UpdateEventsStage", RVA_ANIM_SCENE_EVENTS_STAGE, ENTRY_ANIM_SCENE_EVENTS_STAGE),
        ("CAnimSceneEntity::UpdateAllStages", RVA_ANIM_SCENE_ENTITY_STAGE, ENTRY_ANIM_SCENE_ENTITY_STAGE),
        ("CAnimSceneManager::DrainDeferredCommands", RVA_ANIM_SCENE_DRAIN_CMDS, ENTRY_ANIM_SCENE_DRAIN_CMDS),
        ("aiTaskTree::UpdateTask", RVA_AI_TASK_UPDATE, ENTRY_AI_TASK_UPDATE),
        ("fwAnimDirector::UpdateMotionTree", RVA_ANIM_DIR_UPDATE_MOTION, ENTRY_ANIM_DIR_UPDATE_MOTION),
        ("CPed::SetMatrix", RVA_PED_SET_MATRIX, ENTRY_PED_SET_MATRIX),
        ("ReqNamedPtfx", RVA_REQ_NAMED_PTFX, ENTRY_REQ_NAMED_PTFX),
        ("HasNamedPtfx", RVA_HAS_NAMED_PTFX, ENTRY_HAS_NAMED_PTFX),
        ("UsePtfxAsset", RVA_USE_PTFX_ASSET, ENTRY_USE_PTFX_ASSET),
        ("StartPtfxNonLoopedCoord", RVA_START_PTFX_NL_COORD, ENTRY_START_PTFX_NL_COORD),
        ("SetPtfxNonLoopedColour", RVA_SET_PTFX_NL_COLOUR, ENTRY_SET_PTFX_NL_COLOUR),
        ("SetPtfxNonLoopedAlpha", RVA_SET_PTFX_NL_ALPHA, ENTRY_SET_PTFX_NL_ALPHA),
        ("StartPtfxLoopedCoord", RVA_START_PTFX_LOOPED_COORD, ENTRY_START_PTFX_LOOPED_COORD),
        ("SetPtfxLoopedColour", RVA_SET_PTFX_LOOPED_COLOUR, ENTRY_SET_PTFX_LOOPED_COLOUR),
        ("SetPtfxLoopedAlpha", RVA_SET_PTFX_LOOPED_ALPHA, ENTRY_SET_PTFX_LOOPED_ALPHA),
        ("SetPtfxLoopedOffsets", RVA_SET_PTFX_LOOPED_OFFSETS, ENTRY_SET_PTFX_LOOPED_OFFSETS),
        ("StopPtfxLooped", RVA_STOP_PTFX_LOOPED, ENTRY_STOP_PTFX_LOOPED),
        ("CEntity::SetPosition", RVA_ENTITY_SET_POSITION, ENTRY_ENTITY_SET_POSITION),
        ("EveryFrameStreamTick", RVA_EVERY_FRAME_STREAM, ENTRY_EVERY_FRAME_STREAM),
        ("Native::GET_GAME_TIMER", RVA_NATIVE_GET_GAME_TIMER, ENTRY_NATIVE_SIMPLE_TIMER),
        ("Native::GET_UNSCALED_TIMER", RVA_NATIVE_GET_UNSCALED_TIMER, ENTRY_NATIVE_SIMPLE_TIMER),
        ("Native::GET_FRAME_COUNT", RVA_NATIVE_GET_FRAME_COUNT, ENTRY_NATIVE_SIMPLE_TIMER),
        ("Native::GET_GAME_TIMER_SECS", RVA_NATIVE_GET_GAME_TIMER_SECS, ENTRY_NATIVE_GET_GAME_TIMER_SECS),
        ("PedCompIsReqMode", RVA_PED_COMP_IS_REQ_MODE, ENTRY_PED_COMP_IS_REQ_MODE),
        ("GetEntitySkeleton", RVA_GET_ENTITY_SKELETON, ENTRY_GET_ENTITY_SKELETON),
        ("GetBoneIndexFromTag", RVA_GET_BONE_IDX_FROM_TAG, ENTRY_GET_BONE_IDX_FROM_TAG),
        ("GetEntityBonePosition", RVA_GET_ENTITY_BONE_POS, ENTRY_GET_ENTITY_BONE_POS),
        ("PutPiece", RVA_PUT_PIECE, ENTRY_PUT_PIECE),
        ("ItemDef", RVA_ITEM_DEF, ENTRY_ITEM_DEF),
        ("Unlock", RVA_UNLOCK, ENTRY_UNLOCK),
        ("DefaultLook", RVA_DEFAULT_LOOK, ENTRY_DEFAULT_LOOK),
        ("LoadLook", RVA_LOAD_LOOK, ENTRY_LOAD_LOOK),
        ("fwuiDynamicList::GetStaticParStructure", RVA_DYNAMIC_LIST_GET_PAR_STRUCT, ENTRY_DYNAMIC_LIST_GET_PAR_STRUCT),
        ("fwuiDynamicList::Ctor", RVA_DYNAMIC_LIST_CTOR, ENTRY_DYNAMIC_LIST_CTOR),
        ("fwuiDynamicList::ResizeElements", RVA_DYNAMIC_LIST_RESIZE, ENTRY_DYNAMIC_LIST_RESIZE),
        ("fwuiDynamicList::SetElement", RVA_DYNAMIC_LIST_SET_ELEMENT, ENTRY_DYNAMIC_LIST_SET_ELEMENT),
        ("fwuiDynamicList::GetSlotIndex", RVA_DYNAMIC_LIST_GET_SLOT, ENTRY_DYNAMIC_LIST_GET_SLOT),
        ("EntityToRef16", RVA_ENTITY_TO_REF16, ENTRY_ENTITY_TO_REF16),
        ("FreezeEntity", RVA_FREEZE_ENTITY, ENTRY_FREEZE_ENTITY),
        ("SetEntityCollision", RVA_SET_ENTITY_COLLISION, ENTRY_SET_ENTITY_COLLISION),
        ("WorldProbe::Ctor", RVA_WORLD_PROBE_CTOR, ENTRY_WORLD_PROBE_CTOR),
        ("WorldProbe::GetProbe", RVA_WORLD_PROBE_GET, ENTRY_WORLD_PROBE_GET),
        ("WorldProbe::SetStartAndEnd", RVA_WORLD_PROBE_SET_SE, ENTRY_WORLD_PROBE_SET_SE),
        ("WorldProbe::SetResults", RVA_WORLD_PROBE_SET_RES, ENTRY_WORLD_PROBE_SET_RES),
        ("WorldProbe::SubmitSync", RVA_WORLD_PROBE_SUBMIT, ENTRY_WORLD_PROBE_SUBMIT),
        ("GetInteriorAtCoords", RVA_GET_INTERIOR_AT_COORDS, ENTRY_GET_INTERIOR_AT_COORDS),
        ("GetDoorEntity", RVA_GET_DOOR_ENTITY, ENTRY_GET_DOOR_ENTITY),
        ("SetEntityVisibleForModule", RVA_SET_ENTITY_VISIBLE_MODULE, ENTRY_SET_ENTITY_VISIBLE_MODULE),
        ("SetEntityCoords", RVA_SET_ENTITY_COORDS, ENTRY_SET_ENTITY_COORDS),
        ("camInterface::FadeOut", RVA_CAM_FADE_OUT, ENTRY_CAM_FADE_OUT),
        ("camInterface::FadeIn", RVA_CAM_FADE_IN, ENTRY_CAM_FADE_IN),
        ("camInterface::IsFadedOut", RVA_CAM_IS_FADED_OUT, ENTRY_CAM_IS_FADED_OUT),
        ("camInterface::IsFadedIn", RVA_CAM_IS_FADED_IN, ENTRY_CAM_IS_FADED_IN),
        ("ClearPedTasksImm", RVA_CLEAR_PED_TASKS_IMM, ENTRY_CLEAR_PED_TASKS_IMM),
        ("ClearPedTasksPrimary", RVA_CLEAR_PED_TASKS_PRIMARY, ENTRY_CLEAR_PED_TASKS_PRIMARY),
        ("ClearPedTasks", RVA_CLEAR_PED_TASKS, ENTRY_CLEAR_PED_TASKS),
        ("ClearPedTasksImmReal", RVA_CLEAR_PED_TASKS_IMM_REAL, ENTRY_CLEAR_PED_TASKS_IMM_REAL),
        ("StopAnimTask", RVA_STOP_ANIM_TASK, ENTRY_STOP_ANIM_TASK),
        ("FeedPostType1", RVA_FEED_POST_TYPE1, ENTRY_FEED_POST_TYPE1),
        ("ModalItemCtor", RVA_MODAL_ITEM_CTOR, ENTRY_MODAL_ITEM_CTOR),
        ("FeedPostModal", RVA_FEED_POST_MODAL, ENTRY_FEED_POST_MODAL),
        ("FeedDismiss", RVA_FEED_DISMISS, ENTRY_FEED_DISMISS),
        ("UIEventBus::Dispatch", RVA_UI_EVENT_BUS_DISPATCH, ENTRY_UI_EVENT_BUS_DISPATCH),
        ("SpeechInitParams::ctor", RVA_SPEECH_INIT_PARAMS_CTOR, ENTRY_SPEECH_INIT_PARAMS_CTOR),
        ("SpeechInitParams::SetParams", RVA_SPEECH_SET_PARAMS, ENTRY_SPEECH_SET_PARAMS),
        ("SpeechInitParams::dtor", RVA_SPEECH_INIT_PARAMS_DTOR, ENTRY_SPEECH_INIT_PARAMS_DTOR),
        ("sysMemAllocator::Free", RVA_SYS_MEM_FREE, ENTRY_SYS_MEM_FREE),
        ("PlayPedSpeech", RVA_PLAY_PED_SPEECH, ENTRY_PLAY_PED_SPEECH),
        ("SpeechHandle::ctor", RVA_SPEECH_HANDLE_CTOR, ENTRY_SPEECH_HANDLE_CTOR),
        ("SpeechHandle::Resolve", RVA_SPEECH_HANDLE_RESOLVE, ENTRY_SPEECH_HANDLE_RESOLVE),
        ("StopSpeechHandle", RVA_STOP_SPEECH_HANDLE, ENTRY_STOP_SPEECH_HANDLE),
        ("SpeechHandle::dtor", RVA_SPEECH_HANDLE_DTOR, ENTRY_SPEECH_HANDLE_DTOR),
        ("GetSpeechBankId", RVA_SPEECH_GET_BANK_ID, ENTRY_SPEECH_GET_BANK_ID),
        ("RequestVocalizationBank", RVA_SPEECH_REQUEST_BANK, ENTRY_SPEECH_REQUEST_BANK),
        ("LoadVocalizationBank", RVA_SPEECH_LOAD_BANK, ENTRY_SPEECH_LOAD_BANK),
        ("GetWaveSlotByHandle", RVA_SPEECH_GET_WAVE_SLOT, ENTRY_SPEECH_GET_WAVE_SLOT),
        ("ReleaseVocalizationBank", RVA_SPEECH_RELEASE_BANK, ENTRY_SPEECH_RELEASE_BANK),
        ("UIItemCreator::OnFullRefresh", RVA_UI_ITEM_CREATOR_FULL_REFRESH, ENTRY_UI_ITEM_CREATOR_FULL_REFRESH),
        ("UIItemCreator::OnCollectionChanged", RVA_UI_ITEM_CREATOR_COLL_CHANGED, ENTRY_UI_ITEM_CREATOR_COLL_CHANGED),
        ("UIObjTemplate::OnFullRefresh", RVA_UI_OBJ_TEMPLATE_FULL_REFRESH, ENTRY_UI_OBJ_TEMPLATE_FULL_REFRESH),
        ("UIDataModelPath::Canonicalize", RVA_UI_DATAMODEL_PATH_CANONICALIZE, ENTRY_UI_DATAMODEL_PATH_CANONICALIZE),
        ("UIItemCreator::CreateAndInsertUIItem", RVA_UI_ITEM_CREATOR_CREATE_ITEM, ENTRY_UI_ITEM_CREATOR_CREATE_ITEM),
        ("UIItemCreator::ClearUIItems", RVA_UI_ITEM_CREATOR_CLEAR_ITEMS, ENTRY_UI_ITEM_CREATOR_CLEAR_ITEMS),
        ("GetUIContainerInterfaceId", RVA_UI_GET_CONTAINER_IFACE_ID, ENTRY_UI_GET_CONTAINER_IFACE_ID),
        ("parStructure::RegisterStatic", RVA_PAR_REGISTER_STATIC, ENTRY_PAR_REGISTER_STATIC),
        ("CreateParDataModelNode", RVA_CREATE_PAR_DATAMODEL_NODE, ENTRY_CREATE_PAR_DATAMODEL_NODE),
        ("CParDataModelNode::Bind", RVA_PAR_DATAMODEL_BIND, ENTRY_PAR_DATAMODEL_BIND),
        ("UIDataModelMgr::RegisterRoot", RVA_UI_DATAMODEL_REGISTER_ROOT, ENTRY_UI_DATAMODEL_REGISTER_ROOT),
        ("UIDataModel::BuildPropertyPathKey", RVA_UI_DATAMODEL_BUILD_PATH, ENTRY_UI_DATAMODEL_BUILD_PATH),
        ("UIDataModelMgr::NotifyPropertyChanged", RVA_UI_DATAMODEL_NOTIFY_PROP, ENTRY_UI_DATAMODEL_NOTIFY_PROP),
        ("UIDataModel::PushPropertyToTarget", RVA_UI_DATAMODEL_PUSH_PROP, ENTRY_UI_DATAMODEL_PUSH_PROP),
        ("atHashStringNamespace::Hash", RVA_HASH32_NS, ENTRY_HASH32_NS),
        ("atHashString64Namespace::Hash", RVA_HASH64_NS, ENTRY_HASH64_NS),
        ("REQUEST_UIAPP_TRANSITION_BY_HASH", RVA_REQUEST_UIAPP_TRANSITION, ENTRY_REQUEST_UIAPP_TRANSITION),
        ("PlaySoundFrontend", RVA_PLAY_SOUND_FRONTEND, ENTRY_PLAY_SOUND_FRONTEND),
        ("uiUnlockEvaluatorMission::Evaluate", RVA_MISSION_UNLOCK_EVAL, ENTRY_MISSION_UNLOCK_EVAL),
        ("GetMissionProgressionMgr", RVA_GET_PROGRESSION_MGR, ENTRY_GET_PROGRESSION_MGR),
        ("sysMemAllocator::Allocate", RVA_GAME_ALLOC, ENTRY_GAME_ALLOC),
        ("CModelRequest::Request", RVA_MODEL_REQ_REQUEST, ENTRY_MODEL_REQ_REQUEST),
        ("CModelRequest::HasLoaded", RVA_MODEL_REQ_HAS_LOADED, ENTRY_MODEL_REQ_HAS_LOADED),
        ("CModelRequest::Release", RVA_MODEL_REQ_RELEASE, ENTRY_MODEL_REQ_RELEASE),
        ("strModelRequest::Request", RVA_STR_REQ_MODEL, ENTRY_STR_REQ_MODEL),
        ("strModelRequest::IsRequested", RVA_STR_REQ_HAS_LOADED, ENTRY_STR_REQ_HAS_LOADED),
        ("strModelRequest::Release", RVA_STR_REQ_RELEASE, ENTRY_STR_REQ_RELEASE),
        ("CModelInfo::HasLoaded", RVA_MODEL_HAS_LOADED, ENTRY_MODEL_HAS_LOADED),
        ("GetModelLookEntry", RVA_GET_MODEL_LOOK_ENTRY, ENTRY_GET_MODEL_LOOK_ENTRY),
        ("HasLookLoaded", RVA_HAS_LOOK_LOADED, ENTRY_HAS_LOOK_LOADED),
        ("GetEntityPromptNameComp", RVA_GET_ENTITY_PROMPT_NAME_COMP, ENTRY_GET_ENTITY_PROMPT_NAME_COMP),
        ("AddEntityPromptNameComp", RVA_ADD_ENTITY_PROMPT_NAME_COMP, ENTRY_ADD_ENTITY_PROMPT_NAME_COMP),
        ("CPedCreateParams::Init", RVA_PED_CREATE_PARAMS_INIT, ENTRY_PED_CREATE_PARAMS_INIT),
        ("CPedFactory::CreatePedDirect", RVA_PED_CREATE_DIRECT, ENTRY_PED_CREATE_DIRECT),
        ("CPed::PostSpawnInit", RVA_PED_POST_SPAWN_INIT, ENTRY_PED_POST_SPAWN_INIT),
        ("CEntity::QueueDestroy", RVA_QUEUE_DESTROY_ENTITY, ENTRY_QUEUE_DESTROY_ENTITY),
        ("CPed::Destroy", RVA_DESTROY_PED, ENTRY_DESTROY_PED),
        ("CVehicle::Destroy", RVA_DESTROY_VEHICLE, ENTRY_DESTROY_VEHICLE),
        ("CanPedBeDeleted", RVA_CAN_PED_BE_DELETED, ENTRY_CAN_PED_BE_DELETED),
        ("ReqApply", RVA_REQ_APPLY, ENTRY_REQ_APPLY),
        ("IsPedDeadOrDying", RVA_IS_PED_DEAD_OR_DYING, ENTRY_IS_PED_DEAD_OR_DYING),
        ("GetPedVehicle", RVA_GET_PED_VEHICLE, ENTRY_GET_PED_VEHICLE),
        ("CVehicle::GetNumSeats", RVA_VEH_GET_NUM_SEATS, ENTRY_VEH_GET_NUM_SEATS),
        ("CVehicle::GetSeatManager", RVA_GET_SEAT_MANAGER, ENTRY_GET_SEAT_MANAGER),
        ("CSeatManager::GetPedInSeat", RVA_GET_PED_IN_SEAT, ENTRY_GET_PED_IN_SEAT),
        ("PED::GET_PED_GROUP_INDEX", RVA_GET_PED_GROUP_INDEX, ENTRY_GET_PED_GROUP_INDEX),
        ("PED::SET_GROUP_SEPARATION_RANGE", RVA_SET_GROUP_SEPARATION_RANGE, ENTRY_SET_GROUP_SEPARATION_RANGE),
        ("PED::SET_GROUP_FORMATION", RVA_SET_GROUP_FORMATION, ENTRY_SET_GROUP_FORMATION),
        ("PED::SET_PED_AS_GROUP_MEMBER", RVA_SET_PED_AS_GROUP_MEMBER, ENTRY_SET_PED_AS_GROUP_MEMBER),
        ("PED::SET_PED_NEVER_LEAVES_GROUP", RVA_SET_PED_NEVER_LEAVES_GROUP, ENTRY_SET_PED_NEVER_LEAVES_GROUP),
        ("PED::IS_PED_IN_GROUP_OF", RVA_IS_PED_IN_GROUP_OF, ENTRY_IS_PED_IN_GROUP_OF),
        ("PED::REMOVE_PED_FROM_GROUP", RVA_REMOVE_PED_FROM_GROUP, ENTRY_REMOVE_PED_FROM_GROUP),
        ("PED::SET_PED_REL_GROUP_HASH", RVA_SET_PED_REL_GROUP_HASH, ENTRY_SET_PED_REL_GROUP_HASH),
        ("PED::GET_REL_GROUP", RVA_GET_REL_GROUP, ENTRY_GET_REL_GROUP),
        ("PED::SET_PED_CONFIG_FLAG", RVA_SET_PED_CONFIG_FLAG, ENTRY_SET_PED_CONFIG_FLAG),
        ("GetPedIntelEvents", RVA_GET_PED_INTEL_EVENTS, ENTRY_GET_PED_INTEL_EVENTS),
        ("ClearPedNonTempEvents", RVA_CLEAR_PED_NON_TEMP_EVENTS, ENTRY_CLEAR_PED_NON_TEMP_EVENTS),
        ("GetPedEventBlockingComp", RVA_GET_PED_EVENT_BLOCKING_COMP, ENTRY_GET_PED_EVENT_BLOCKING_COMP),
        ("SetPedEventBlocking", RVA_SET_PED_EVENT_BLOCKING, ENTRY_SET_PED_EVENT_BLOCKING),
        ("TASK_FOLLOW_NAV_MESH_TO_COORD", RVA_TASK_FOLLOW_NAV_MESH_TO_COORD, ENTRY_TASK_FOLLOW_NAV_MESH_TO_COORD),
        ("TASK_WANDER_STANDARD", RVA_TASK_WANDER_STANDARD, ENTRY_TASK_WANDER_STANDARD),
        ("GetPedIntelligence", RVA_GET_PED_INTELLIGENCE, ENTRY_GET_PED_INTELLIGENCE),
        ("GetReqInfo", RVA_GET_REQ_INFO, ENTRY_GET_REQ_INFO),
        ("FindTaskActiveByType", RVA_FIND_TASK_ACTIVE_BY_TYPE, ENTRY_FIND_TASK_ACTIVE_BY_TYPE),
        ("TASK::GET_SCRIPT_TASK_STATUS", RVA_GET_SCRIPT_TASK_STATUS, ENTRY_GET_SCRIPT_TASK_STATUS),
        ("TASK::TASK_TURN_PED_TO_FACE_ENTITY", RVA_TASK_TURN_PED_TO_FACE_ENTITY, ENTRY_TASK_TURN_PED_TO_FACE_ENTITY),
        ("TASK_GO_STRAIGHT_TO_COORD", RVA_TASK_GO_STRAIGHT_TO_COORD, ENTRY_TASK_GO_STRAIGHT_TO_COORD),
        ("TASK_ENTER_VEHICLE", RVA_TASK_ENTER_VEHICLE, ENTRY_TASK_ENTER_VEHICLE),
        ("TASK_LEAVE_VEHICLE", RVA_TASK_LEAVE_VEHICLE, ENTRY_TASK_LEAVE_VEHICLE),
        ("PED::SET_PED_INTO_VEHICLE", RVA_SET_PED_INTO_VEHICLE, ENTRY_SET_PED_INTO_VEHICLE),
        ("SET_VEH_LOCK_FLAG", RVA_SET_VEH_LOCK_FLAG, ENTRY_SET_VEH_LOCK_FLAG),
        ("SET_VEH_EXCLUSIVE_DRIVER", RVA_SET_VEH_EXCLUSIVE_DRIVER, ENTRY_SET_VEH_EXCLUSIVE_DRIVER),
        ("SET_VEH_INDIVIDUAL_DOOR_LOCK", RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK, ENTRY_SET_VEH_INDIVIDUAL_DOOR_LOCK),
        ("SET_PED_PASSENGER_OPT", RVA_SET_PED_PASSENGER_OPT, ENTRY_SET_PED_PASSENGER_OPT),
        ("TASK_VEHICLE_DRIVE_TO_COORD_TAXI", RVA_TASK_VEH_DRIVE_TO_COORD_TAXI, ENTRY_TASK_VEH_DRIVE_TO_COORD_TAXI),
        ("TASK_VEHICLE_DRIVE_TO_COORD", RVA_TASK_VEH_DRIVE_TO_COORD, ENTRY_TASK_VEH_DRIVE_TO_COORD),
        ("TASK_VEHICLE_PARK", RVA_TASK_VEH_PARK, ENTRY_TASK_VEH_PARK),
        ("TASK_VEHICLE_DRIVE_WANDER", RVA_TASK_VEH_WANDER, ENTRY_TASK_VEH_WANDER),
        ("GetCurrentScriptHandler", RVA_GET_CURRENT_SCRIPT_HANDLER, ENTRY_GET_CURRENT_SCRIPT_HANDLER),
        ("STREAMING::DOES_ANIM_DICT_EXIST", RVA_DOES_ANIM_DICT_EXIST, ENTRY_DOES_ANIM_DICT_EXIST),
        ("STREAMING::REQUEST_ANIM_DICT", RVA_REQUEST_ANIM_DICT, ENTRY_REQUEST_ANIM_DICT),
        ("STREAMING::HAS_ANIM_DICT_LOADED", RVA_HAS_ANIM_DICT_LOADED, ENTRY_HAS_ANIM_DICT_LOADED),
        ("STREAMING::REMOVE_ANIM_DICT", RVA_REMOVE_ANIM_DICT, ENTRY_REMOVE_ANIM_DICT),
        ("fwAnimManager::GetClip", RVA_GET_ANIM_CLIP, ENTRY_GET_ANIM_CLIP),
        ("crClip::GetInitialTransform", RVA_CLIP_GET_INITIAL_TRANSFORM, ENTRY_CLIP_GET_INITIAL_TRANSFORM),
        ("TASK::TASK_SCRIPTED_ANIMATION", RVA_TASK_SCRIPTED_ANIM, ENTRY_TASK_SCRIPTED_ANIM),
        ("uiObjectives::SetObjectiveString", RVA_OBJ_SET_STRING, ENTRY_OBJ_SET_STRING),
        ("uiObjectives::ShowObjective", RVA_OBJ_SHOW, ENTRY_OBJ_SHOW),
        ("uiObjectives::HideObjective", RVA_OBJ_HIDE, ENTRY_OBJ_HIDE),
        ("uiObjectives::SetCachedObjectiveString", RVA_OBJ_SET_CACHED, ENTRY_OBJ_SET_CACHED),
        ("uiObjectives::ClearCachedObjectiveString", RVA_OBJ_CLEAR_CACHED, ENTRY_OBJ_CLEAR_CACHED),
        ("CBlipManager::GetMgr", RVA_BLIP_GET_MGR, ENTRY_BLIP_GET_MGR),
        ("CBlipManager::Create", RVA_BLIP_CREATE, ENTRY_BLIP_CREATE),
        ("CBlipManager::Destroy", RVA_BLIP_DESTROY, ENTRY_BLIP_DESTROY),
        ("CBlipManager::FromHandle", RVA_BLIP_FROM_HANDLE, ENTRY_BLIP_FROM_HANDLE),
        ("CBlip::SetSprite", RVA_BLIP_SET_SPRITE, ENTRY_BLIP_SET_SPRITE),
        ("CBlip::AddModifier", RVA_BLIP_ADD_MODIFIER, ENTRY_BLIP_ADD_MODIFIER),
        ("CBlip::SetName", RVA_BLIP_SET_NAME, ENTRY_BLIP_SET_NAME),
        ("CBlip::MakeStr", RVA_BLIP_MAKE_STR, ENTRY_BLIP_MAKE_STR),
        ("CBlip::FreeStr", RVA_BLIP_FREE_STR, ENTRY_BLIP_FREE_STR),
        ("CBlip::SetCoords", RVA_BLIP_SET_COORDS, ENTRY_BLIP_SET_COORDS),
        ("CGpsManager::SetBlip", RVA_GPS_SET_BLIP, ENTRY_GPS_SET_BLIP),
        ("MAP::SET_BLIP_ROUTE", RVA_MAP_SET_BLIP_ROUTE, ENTRY_MAP_SET_BLIP_ROUTE),
        ("CGpsManager::ClearRoute", RVA_GPS_CLEAR_ROUTE, ENTRY_GPS_CLEAR_ROUTE),
        ("CInventory::GetLocal", RVA_GET_LOCAL_INVENTORY, ENTRY_GET_LOCAL_INVENTORY),
        ("CInventory::GetPed", RVA_GET_PED_INVENTORY, ENTRY_GET_PED_INVENTORY),
        ("ItemDefMgr::Find", RVA_ITEM_DEF_MGR_FIND, ENTRY_ITEM_DEF_MGR_FIND),
        ("CInventory::GetCurrencyBalance", RVA_GET_CURRENCY_BALANCE, ENTRY_GET_CURRENCY_BALANCE),
        ("GetTotalCash", RVA_GET_TOTAL_CASH, ENTRY_GET_TOTAL_CASH),
        ("IsSpCurrencyInv", RVA_IS_SP_CURRENCY_INV, ENTRY_IS_SP_CURRENCY_INV),
        ("RefreshHudAllCash", RVA_HUD_REFRESH_ALL_CASH, ENTRY_HUD_REFRESH_ALL_CASH),
        ("HudSyncCash", RVA_HUD_SYNC_CASH, ENTRY_HUD_SYNC_CASH),
        ("CInventory::RemoveItemAutoResolve", RVA_INV_REMOVE_ITEM_AUTO, ENTRY_INV_REMOVE_ITEM_AUTO),
        ("CInventory::AddItemAutoResolve", RVA_INV_ADD_ITEM_AUTO, ENTRY_INV_ADD_ITEM_AUTO),
        ("CControlMgr::GetMainControl", RVA_GET_MAIN_CONTROL, ENTRY_GET_MAIN_CONTROL),
        ("CControlInputMap::DisableAll", RVA_CTRL_DISABLE_ALL, ENTRY_CTRL_DISABLE_ALL),
        ("CControlInputMap::EnableInput", RVA_CTRL_ENABLE_INPUT, ENTRY_CTRL_ENABLE_INPUT),
        ("CControlInputMap::GetEntry", RVA_CTRL_GET_ENTRY, ENTRY_CTRL_GET_ENTRY),
        ("CControlInputMap::DisableInputInner", RVA_CTRL_DISABLE_INNER, ENTRY_CTRL_DISABLE_INNER),
        ("CControlInputMap::HashToInput", RVA_CTRL_HASH_TO_INPUT, ENTRY_CTRL_HASH_TO_INPUT),
        ("PTFX::ReqNamedAsset", RVA_REQ_NAMED_PTFX, ENTRY_REQ_NAMED_PTFX),
        ("PTFX::HasNamedAsset", RVA_HAS_NAMED_PTFX, ENTRY_HAS_NAMED_PTFX),
        ("PTFX::UseAsset", RVA_USE_PTFX_ASSET, ENTRY_USE_PTFX_ASSET),
        ("PTFX::StartNonLoopedAtCoord", RVA_START_PTFX_NL_COORD, ENTRY_START_PTFX_NL_COORD),
        ("PTFX::SetNonLoopedColour", RVA_SET_PTFX_NL_COLOUR, ENTRY_SET_PTFX_NL_COLOUR),
        ("PTFX::SetNonLoopedAlpha", RVA_SET_PTFX_NL_ALPHA, ENTRY_SET_PTFX_NL_ALPHA),
        ("PTFX::StartLoopedAtCoord", RVA_START_PTFX_LOOPED_COORD, ENTRY_START_PTFX_LOOPED_COORD),
        ("PTFX::SetLoopedColour", RVA_SET_PTFX_LOOPED_COLOUR, ENTRY_SET_PTFX_LOOPED_COLOUR),
        ("PTFX::SetLoopedAlpha", RVA_SET_PTFX_LOOPED_ALPHA, ENTRY_SET_PTFX_LOOPED_ALPHA),
        ("PTFX::SetLoopedOffsets", RVA_SET_PTFX_LOOPED_OFFSETS, ENTRY_SET_PTFX_LOOPED_OFFSETS),
        ("PTFX::StopLooped", RVA_STOP_PTFX_LOOPED, ENTRY_STOP_PTFX_LOOPED),
        ("IsJumpOrClimbBlocked", RVA_IS_JUMP_OR_CLIMB_BLOCKED, ENTRY_IS_JUMP_OR_CLIMB_BLOCKED),
        ("IsPosInRestrictedClimbZone", RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE, ENTRY_IS_POS_IN_RESTRICTED_CLIMB_ZONE),
        ("ProcessPedBlockingPushOut", RVA_PROCESS_PED_BLOCKING_PUSH_OUT, ENTRY_PROCESS_PED_BLOCKING_PUSH_OUT),
        ("StopCurrentPlayingSpeech", RVA_STOP_CURRENT_PLAYING_SPEECH, ENTRY_STOP_CURRENT_PLAYING_SPEECH),
        ("SafeDestroyPed_Core", RVA_SAFE_DESTROY_PED_CORE, ENTRY_SAFE_DESTROY_PED_CORE),
        ("AddScenarioBlockingAABB", RVA_ADD_SCENARIO_BLOCKING_AABB, ENTRY_ADD_SCENARIO_BLOCKING_AABB),
        ("RemoveScenarioBlockingArea", RVA_REMOVE_SCENARIO_BLOCKING_AREA, ENTRY_REMOVE_SCENARIO_BLOCKING_AREA),
        ("GetComp33_PlayerInfo", RVA_GET_COMP_33, ENTRY_GET_COMP_33),
        ("GetWantedComp", RVA_GET_WANTED_COMP, ENTRY_GET_WANTED_COMP),
        ("ResetTrespassSubtracker", RVA_RESET_TRESPASS_SUBTRACKER, ENTRY_RESET_TRESPASS_SUBTRACKER),
        ("GetPedFlags", RVA_GET_PED_FLAGS, ENTRY_GET_PED_FLAGS),
        ("GetComp13_JumpClimb", RVA_GET_COMP_13_JUMP_CLIMB, ENTRY_GET_COMP_13_JUMP_CLIMB),
        ("IsPedInCzRoster", RVA_IS_PED_IN_CZ_ROSTER, ENTRY_IS_PED_IN_CZ_ROSTER),
        ("GetComp3B_PedCz", RVA_GET_COMP_3B_PED_CZ, ENTRY_GET_COMP_3B_PED_CZ),
        ("GetPedCzHash", RVA_GET_PED_CZ_HASH, ENTRY_GET_PED_CZ_HASH),
        ("SetCzGroupAlerted", RVA_SET_CZ_GROUP_ALERTED, ENTRY_SET_CZ_GROUP_ALERTED),
    ];
    for &(name, rva, expected) in table {
        if !detour::is_function(b + rva, expected) {
            return Err(format!("{name} is not at +{rva:#x}"));
        }
    }
    SPEECH_API_VERIFIED.store(true, Ordering::Release);
    Ok(())
}

pub fn lookup_model(key: u64) -> Option<(u32, usize)> {
    let b = base();
    if b == 0 || key == 0 {
        return None;
    }
    unsafe {
        let buckets = u64::from(rd::<u32>(b + RVA_MAP_COUNT)?);
        if buckets == 0 {
            return None;
        }
        let bucket = b + RVA_MAP_BUCKETS + (key % buckets) as usize * BUCKET_STRIDE;
        let entries = (rd::<u32>(bucket + 4)? as usize).min(1 << 20);
        let keys = rd::<usize>(bucket + 8)?;
        let numbers = rd::<usize>(bucket + 0x18)?;
        let idx = (0..entries).find(|&i| rd::<u64>(keys + i * 8) == Some(key))?;
        let number = rd::<u32>(numbers + idx * 4)? & NO_MODEL;
        if number == NO_MODEL {
            return None;
        }
        let in_use = rd::<usize>(b + RVA_IN_USE)?;
        if (rd::<u8>(in_use + (number >> 3) as usize)? >> (number & 7)) & 1 == 0 {
            return None;
        }
        let records = rd::<usize>(b + RVA_RECORDS)?;
        let stride = rd::<u32>(b + RVA_STRIDE)? as usize;
        let record = rd::<usize>(records + number as usize * stride)?;
        (record != 0).then_some((number, record))
    }
}

pub fn lookup_model_record(key: u64) -> Option<usize> {
    lookup_model(key).map(|(_, rec)| rec)
}

pub fn is_ped_model(ped: usize, key: u64) -> bool {
    let Some(rec) = lookup_model_record(key) else { return false };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(rec) }
}

pub fn is_mandy_ped(ped: usize) -> bool {
    is_ped_model(ped, MANDY_MODEL_KEY)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveProtagonist {
    Jason,
    Lucia,
}

pub fn is_jason_ped(ped: usize) -> bool {
    let Some(jason_rec) = lookup_model_record(JASON_MODEL_KEY) else { return false };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(jason_rec) }
}

pub fn is_lucia_ped(ped: usize) -> bool {
    let Some(lucia_rec) = lookup_model_record(LUCIA_MODEL_KEY) else { return false };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(lucia_rec) }
}

pub fn active_protagonist() -> Option<ActiveProtagonist> {
    let ped = local_player_ped()?;
    if is_jason_ped(ped) {
        Some(ActiveProtagonist::Jason)
    } else if is_lucia_ped(ped) {
        Some(ActiveProtagonist::Lucia)
    } else {
        None
    }
}

pub fn ped_model_number(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return None;
    }
    let want_rec = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(want_rec) {
        return None;
    }
    if let Some((num, rec)) = lookup_model(MANDY_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    if let Some((num, rec)) = lookup_model(LUCIA_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    if let Some((num, rec)) = lookup_model(JASON_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    unsafe {
        let records = rd::<usize>(b + RVA_RECORDS)?;
        let stride = rd::<u32>(b + RVA_STRIDE)? as usize;
        let in_use = rd::<usize>(b + RVA_IN_USE)?;
        if stride == 0 || !is_valid_ptr(records) || !is_valid_ptr(in_use) {
            return None;
        }
        for num in 0..32_768u32 {
            if (rd::<u8>(in_use + (num >> 3) as usize)? >> (num & 7)) & 1 == 0 {
                continue;
            }
            if rd::<usize>(records + (num as usize) * stride) == Some(want_rec) {
                return Some(num);
            }
        }
    }
    None
}

pub fn item_def_exists(item: u32) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    unsafe {
        let f: extern "win64" fn(u8, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        f(0, item) != 0
    }
}

pub fn preload_mandy_nude_files(target_ped: usize, is_mandy: bool, genitals_item: u32, need_stage_lingerie: bool) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(target_num) = ped_model_number(target_ped)
        .or_else(|| lookup_model(MANDY_MODEL_KEY).map(|(n, _)| n))
        .or_else(|| lookup_model(LUCIA_MODEL_KEY).map(|(n, _)| n))
    else {
        tracing::warn!("intimacy: could not resolve target model number for nude file preload");
        return;
    };
    let need_vicki = is_mandy || need_stage_lingerie || genitals_item == crate::undress::ITEM_GENITALS_VICKI_TAN;
    let need_vicki_genitals = genitals_item == crate::undress::ITEM_GENITALS_VICKI_TAN;
    let need_all_tones = !is_mandy
        && matches!(
            genitals_item,
            crate::undress::ITEM_GENITALS_LIGHT_CAU
                | crate::undress::ITEM_GENITALS_DEEP_BROWN
                | crate::undress::ITEM_GENITALS_OLIVE_LATINA
                | crate::undress::ITEM_GENITALS_FAIR_ASIAN
        );
    let need_mandy_tone = is_mandy || genitals_item == crate::undress::ITEM_GENITALS_LIGHT_CAU || need_all_tones;
    unsafe {
        let default_look: extern "win64" fn(*mut u8, u32, u32) = std::mem::transmute(b + RVA_DEFAULT_LOOK);
        let load_look: extern "win64" fn(*mut u8, u32, *const u8, u8) = std::mem::transmute(b + RVA_LOAD_LOOK);

        let stream_pack = |label: &str, key: u64, max_looks: usize, also_onto_src: bool| {
            let Some((pack_num, pack_rec)) = lookup_model(key) else { return };
            let filed = rd::<u32>(pack_rec + RECORD_WARDROBE_OFF).unwrap_or(0);
            let mut count = 0usize;
            let mut first = 0u32;
            while count < max_looks {
                let mut l = [0u8; 16];
                default_look(l.as_mut_ptr(), pack_num, count as u32);
                let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
                let under = u32::from_le_bytes([l[4], l[5], l[6], l[7]]);
                if (filed != 0 && under != filed) || (count > 0 && id == first) {
                    break;
                }
                if count == 0 {
                    first = id;
                }
                let kept: &'static mut [u8; 16] = Box::leak(Box::new(l));
                let out_t: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                load_look(out_t.as_mut_ptr(), target_num, kept.as_ptr(), 1);
                if also_onto_src && pack_num != target_num {
                    let out_p: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                    load_look(out_p.as_mut_ptr(), pack_num, kept.as_ptr(), 1);
                }
                count += 1;
            }
            tracing::info!("intimacy: requested {label} ({count} looks) stream onto pack={pack_num} & target={target_num}");
        };

        if let Some((lucia_num, _)) = lookup_model(LUCIA_MODEL_KEY) {
            for idx in 0..4u32 {
                let mut look = [0u8; 16];
                default_look(look.as_mut_ptr(), lucia_num, idx);
                let kept: &'static mut [u8; 16] = Box::leak(Box::new(look));
                let out_l: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                load_look(out_l.as_mut_ptr(), lucia_num, kept.as_ptr(), 1);
                if target_num != lucia_num {
                    let out_t: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                    load_look(out_t.as_mut_ptr(), target_num, kept.as_ptr(), 1);
                }
            }
            tracing::info!("intimacy: requested Lucia fr1 nude pieces stream onto lucia={lucia_num} & target={target_num}");
        }

        if need_vicki {
            stream_pack("Vicki chest pack (packs.rpf@3c74010)", VICKI_MODEL_KEY, 128, false);
        }

        if is_mandy {
            stream_pack("Mandy bikini pack (packs.rpf@387e010)", MANDY_MODEL_KEY, 32, true);
        }

        if need_mandy_tone {
            stream_pack("Mandy-tone nude pack (packs.rpf@3a60010)", MANDY_TONE_MODEL_KEY, 64, true);
        }

        if need_all_tones {
            stream_pack("all-tones fr1 (packs.rpf@123e010)", ALL_TONES_NUDE_MODEL_KEY, 16, true);
        }

        if need_vicki_genitals {
            stream_pack("Vicki-tan genitals (packs.rpf@42a1010)", VICKI_GENITALS_MODEL_KEY, 16, true);
        }
    }
}

pub fn preload_male_nude_files(target_ped: usize, genitals_item: u32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(target_num) = ped_model_number(target_ped) else {
        tracing::warn!("intimacy: could not resolve target model number for male nude file preload");
        return;
    };
    unsafe {
        let default_look: extern "win64" fn(*mut u8, u32, u32) = std::mem::transmute(b + RVA_DEFAULT_LOOK);
        let load_look: extern "win64" fn(*mut u8, u32, *const u8, u8) = std::mem::transmute(b + RVA_LOAD_LOOK);

        let stream_pack = |label: &str, key: u64, max_looks: usize, also_onto_src: bool| {
            let Some((pack_num, pack_rec)) = lookup_model(key) else { return };
            let filed = rd::<u32>(pack_rec + RECORD_WARDROBE_OFF).unwrap_or(0);
            let mut count = 0usize;
            let mut first = 0u32;
            while count < max_looks {
                let mut l = [0u8; 16];
                default_look(l.as_mut_ptr(), pack_num, count as u32);
                let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
                let under = u32::from_le_bytes([l[4], l[5], l[6], l[7]]);
                if (filed != 0 && under != filed) || (count > 0 && id == first) {
                    break;
                }
                if count == 0 {
                    first = id;
                }
                let flags: u8 = if count < 8 { 0x22 } else { 1 };
                let kept: &'static mut [u8; 16] = Box::leak(Box::new(l));
                let out_t: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                load_look(out_t.as_mut_ptr(), target_num, kept.as_ptr(), flags);
                if also_onto_src && pack_num != target_num {
                    let out_p: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
                    load_look(out_p.as_mut_ptr(), pack_num, kept.as_ptr(), flags);
                }
                count += 1;
            }
            tracing::info!(
                "intimacy: requested {label} ({count} looks, pin<=8) stream onto pack={pack_num} & target={target_num}"
            );
        };

        let (label, key, max_looks) = match genitals_item {
            crate::undress::ITEM_MALE_GENITALS_BLK => {
                ("Boobie-tone mr1 genitals (packs.rpf@3231010)", MALE_GEN_BLK_MODEL_KEY, 18)
            }
            crate::undress::ITEM_MALE_GENITALS_TAN => ("Omar-tone mr1 genitals (packs.rpf@39b3010)", MALE_GEN_TAN_MODEL_KEY, 12),
            crate::undress::ITEM_MALE_GENITALS_FAIR => ("Bert-tone mr1 genitals (packs.rpf@31e0010)", MALE_GEN_FAIR_MODEL_KEY, 8),
            _ => ("NakedJohn-tone mr1 genitals (packs.rpf@3947010)", MALE_GEN_CAU_MODEL_KEY, 8),
        };
        stream_pack(label, key, max_looks, true);
    }
}

pub fn local_player_ped() -> Option<usize> {
    let b = base();
    if b == 0 {
        return None;
    }
    let p = unsafe { rd::<usize>(b + RVA_PLAYER_PED)? };
    is_valid_ptr(p).then_some(p)
}

pub fn entity_world_pos(ent: usize) -> Option<Vec3> {
    let raw = unsafe { rd::<[u32; 4]>(ent + ENT_POS_OFF)? };
    Some(unpack_world_pos(raw))
}

pub fn entity_handle(ent: usize) -> Option<u32> {
    if !is_valid_ptr(ent) {
        return None;
    }
    let h = unsafe { rd::<u32>(ent + ENT_HANDLE_OFF)? };
    (h != 0).then_some(h)
}

pub fn entity_yaw(ent: usize) -> f32 {
    unsafe {
        let ry = rd::<f32>(ent + ENT_RIGHT_OFF + 4).unwrap_or(0.0);
        let fy = rd::<f32>(ent + ENT_FWD_OFF + 4).unwrap_or(1.0);
        ry.atan2(fy)
    }
}

pub fn for_each_live_ped<F: FnMut(usize, Vec3, usize)>(skip_ped: usize, mut f: F) {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_PED_POOL) else { return };
        if !is_valid_ptr(pool) {
            return;
        }
        let Some(items) = rd::<usize>(pool) else { return };
        let Some(stride) = rd::<u32>(pool + 8) else { return };
        let Some(count) = rd::<u32>(pool + 0x0C) else { return };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else { return };
        let Some(mask) = rd::<u32>(pool + 0x30) else { return };
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 2048 {
            return;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else { break };
            if (mask & !g) != 0 {
                continue;
            }
            let ped = items + i * (stride as usize);
            if ped == skip_ped || !is_valid_ptr(ped) {
                continue;
            }
            if rd::<u8>(ped + ENT_KIND_OFF) != Some(3) {
                continue;
            }
            let Some(pos) = entity_world_pos(ped) else { continue };
            let model_rec = rd::<usize>(ped + ENT_MODEL_INFO_OFF).unwrap_or(0);
            f(ped, pos, model_rec);
        }
    }
}

pub fn is_ped_live(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_PED_POOL) else { return false };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) =
            (rd::<usize>(pool), rd::<u32>(pool + 8), rd::<u32>(pool + 0x0C), rd::<usize>(pool + 0x28), rd::<u32>(pool + 0x30))
        else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || ped < items {
            return false;
        }
        let off = ped - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else { return false };
        (mask & !g) == 0 && rd::<u8>(ped + ENT_KIND_OFF) == Some(3)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectPoolStats {
    pub pool: usize,
    pub stride: u32,
    pub count: u32,
    pub live: usize,
}

pub fn for_each_live_object<F: FnMut(usize, Vec3)>(mut f: F) -> ObjectPoolStats {
    let mut stats = ObjectPoolStats::default();
    let b = base();
    if b == 0 {
        return stats;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_OBJECT_POOL) else { return stats };
        stats.pool = pool;
        if !is_valid_ptr(pool) {
            return stats;
        }
        let Some(items) = rd::<usize>(pool) else { return stats };
        let Some(stride) = rd::<u32>(pool + 8) else { return stats };
        let Some(count) = rd::<u32>(pool + 0x0C) else { return stats };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else { return stats };
        let Some(mask) = rd::<u32>(pool + 0x30) else { return stats };
        stats.stride = stride;
        stats.count = count;
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 0x20000 {
            return stats;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else { break };
            if (mask & !g) != 0 {
                continue;
            }
            let obj = items + i * (stride as usize);
            if !is_valid_ptr(obj) {
                continue;
            }
            if rd::<u8>(obj + ENT_KIND_OFF) != Some(4) {
                continue;
            }
            stats.live += 1;
            let Some(pos) = entity_world_pos(obj) else { continue };
            f(obj, pos);
        }
    }
    stats
}

#[inline]
pub fn entity_is_visible(ent: usize) -> bool {
    if !is_valid_ptr(ent) {
        return false;
    }
    unsafe { (rd::<u32>(ent + ENT_FLAGS_OFF).unwrap_or(0) & 1) != 0 }
}

pub fn entity_basis_and_pos(ent: usize) -> Option<(Vec3, Vec3, Vec3, Vec3)> {
    let pos = entity_world_pos(ent)?;
    unsafe {
        let r = rd::<[f32; 3]>(ent + ENT_RIGHT_OFF)?;
        let f = rd::<[f32; 3]>(ent + ENT_FWD_OFF)?;
        let u = rd::<[f32; 3]>(ent + ENT_UP_OFF)?;
        let right = Vec3::new(r[0], r[1], r[2]);
        let fwd = Vec3::new(f[0], f[1], f[2]);
        let up = Vec3::new(u[0], u[1], u[2]);
        let ok = right.x.is_finite()
            && right.y.is_finite()
            && right.z.is_finite()
            && fwd.x.is_finite()
            && fwd.y.is_finite()
            && fwd.z.is_finite()
            && up.x.is_finite()
            && up.y.is_finite()
            && up.z.is_finite()
            && right.len_sq() > 0.25
            && fwd.len_sq() > 0.25
            && up.len_sq() > 0.25;
        ok.then_some((right, fwd, up, pos))
    }
}

pub fn entity_model_key64_and_aabb(ent: usize) -> Option<(u64, Vec3, Vec3)> {
    if !is_valid_ptr(ent) {
        return None;
    }
    unsafe {
        let mi = rd::<usize>(ent + ENT_MODEL_INFO_OFF)?;
        if !is_valid_ptr(mi) {
            return None;
        }
        let key64 = rd::<u64>(mi + MI_KEY64_OFF)?;
        if key64 == 0 {
            return None;
        }
        let bmin = rd::<[f32; 3]>(mi + MI_BB_MIN_OFF)?;
        let bmax = rd::<[f32; 3]>(mi + MI_BB_MAX_OFF)?;
        let min = Vec3::new(bmin[0], bmin[1], bmin[2]);
        let max = Vec3::new(bmax[0], bmax[1], bmax[2]);
        let valid = min.x.is_finite()
            && min.y.is_finite()
            && min.z.is_finite()
            && max.x.is_finite()
            && max.y.is_finite()
            && max.z.is_finite()
            && max.x > min.x
            && max.y > min.y
            && max.z > min.z;
        valid.then_some((key64, min, max))
    }
}

pub fn for_each_live_building<F: FnMut(usize, Vec3)>(mut f: F) -> ObjectPoolStats {
    let mut stats = ObjectPoolStats::default();
    let b = base();
    if b == 0 {
        return stats;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_BUILDING_POOL) else { return stats };
        stats.pool = pool;
        if !is_valid_ptr(pool) {
            return stats;
        }
        let Some(items) = rd::<usize>(pool) else { return stats };
        let Some(stride) = rd::<u32>(pool + 8) else { return stats };
        let Some(count) = rd::<u32>(pool + 0x0C) else { return stats };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else { return stats };
        let Some(mask) = rd::<u32>(pool + 0x30) else { return stats };
        stats.stride = stride;
        stats.count = count;
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 0x20000 {
            return stats;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else { break };
            if (mask & !g) != 0 {
                continue;
            }
            let bldg = items + i * (stride as usize);
            if !is_valid_ptr(bldg) {
                continue;
            }
            if rd::<u8>(bldg + ENT_KIND_OFF) != Some(1) {
                continue;
            }
            stats.live += 1;
            let Some(pos) = entity_world_pos(bldg) else { continue };
            f(bldg, pos);
        }
    }
    stats
}

pub fn for_each_live_vehicle<F: FnMut(usize, Vec3)>(mut f: F) {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_VEHICLE_POOL) else { return };
        if !is_valid_ptr(pool) {
            return;
        }
        let Some(items) = rd::<usize>(pool) else { return };
        let Some(stride) = rd::<u32>(pool + 8) else { return };
        let Some(count) = rd::<u32>(pool + 0x0C) else { return };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else { return };
        let Some(mask) = rd::<u32>(pool + 0x30) else { return };
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 2048 {
            return;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else { break };
            if (mask & !g) != 0 {
                continue;
            }
            let veh = items + i * (stride as usize);
            if !is_valid_ptr(veh) {
                continue;
            }
            if rd::<u8>(veh + ENT_KIND_OFF) != Some(2) {
                continue;
            }
            let Some(pos) = entity_world_pos(veh) else { continue };
            f(veh, pos);
        }
    }
}

pub fn vehicle_num_seats(veh: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return None;
    }
    let addr = b + RVA_VEH_GET_NUM_SEATS;
    if !detour::is_function(addr, ENTRY_VEH_GET_NUM_SEATS) {
        return None;
    }
    let f: unsafe extern "system" fn(usize) -> u32 = unsafe { std::mem::transmute(b + RVA_VEH_GET_NUM_SEATS) };
    Some(unsafe { f(veh) })
}

pub fn is_vehicle_live(veh: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(veh) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_VEHICLE_POOL) else { return false };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) =
            (rd::<usize>(pool), rd::<u32>(pool + 8), rd::<u32>(pool + 0x0C), rd::<usize>(pool + 0x28), rd::<u32>(pool + 0x30))
        else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || veh < items {
            return false;
        }
        let off = veh - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else { return false };
        (mask & !g) == 0 && rd::<u8>(veh + ENT_KIND_OFF) == Some(2)
    }
}

pub fn is_object_live(obj: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(obj) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_OBJECT_POOL) else { return false };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) =
            (rd::<usize>(pool), rd::<u32>(pool + 8), rd::<u32>(pool + 0x0C), rd::<usize>(pool + 0x28), rd::<u32>(pool + 0x30))
        else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || obj < items {
            return false;
        }
        let off = obj - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else { return false };
        (mask & !g) == 0 && rd::<u8>(obj + ENT_KIND_OFF) == Some(4)
    }
}

pub fn find_mandy_near(player: usize, origin: Vec3, max_dist: f32) -> Option<(usize, Vec3)> {
    let mandy_rec = lookup_model_record(MANDY_MODEL_KEY)?;
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_ped(player, |ped, pos, rec| {
        if rec == mandy_rec {
            let d = pos.dist(origin);
            if d <= max_dist && best.map_or(true, |b| d < b.2) {
                best = Some((ped, pos, d));
            }
        }
    });
    best.map(|(p, pos, _)| (p, pos))
}

pub fn find_nearest_ped(player: usize, origin: Vec3, max_dist: f32) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_ped(player, |ped, pos, _| {
        let d = pos.dist(origin);
        if d <= max_dist && best.map_or(true, |b| d < b.2) {
            best = Some((ped, pos, d));
        }
    });
    best.map(|(p, pos, _)| (p, pos))
}

pub fn entity_skeleton(ent: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    let f: unsafe extern "C" fn(usize) -> usize = unsafe { std::mem::transmute(b + RVA_GET_ENTITY_SKELETON) };
    let skel = unsafe { f(ent) };
    is_valid_ptr(skel).then_some(skel)
}

pub fn bone_index_from_tag(skel: usize, tag: u32) -> Option<i32> {
    let b = base();
    if b == 0 || !is_valid_ptr(skel) {
        return None;
    }
    let f: unsafe extern "C" fn(usize, u32, *mut i32) -> u8 = unsafe { std::mem::transmute(b + RVA_GET_BONE_IDX_FROM_TAG) };
    let mut idx = -1i32;
    let ok = unsafe { f(skel, tag, &mut idx) };
    (ok != 0 && idx >= 0).then_some(idx)
}

pub fn entity_bone_world_pos(ent: usize, tag: u32) -> Option<Vec3> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    #[repr(align(16))]
    struct Aligned4([f32; 4]);
    let mut out = Aligned4([0.0; 4]);
    let f: unsafe extern "C" fn(usize, u32, *mut [f32; 4]) -> u8 = unsafe { std::mem::transmute(b + RVA_GET_ENTITY_BONE_POS) };
    let ok = unsafe { f(ent, tag, &mut out.0) };
    (ok != 0).then_some(Vec3::new(out.0[0], out.0[1], out.0[2]))
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct EntityRef16(pub [u64; 2]);

pub unsafe fn entity_to_ref16_locked(ped: usize) -> Option<EntityRef16> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mut r = EntityRef16::default();
    let f: unsafe extern "system" fn(usize, *mut EntityRef16, u32) = unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { f(ped, &mut r, 2) };
    (r.0[0] != 0 || r.0[1] != 0).then_some(r)
}

pub unsafe fn clear_ped_tasks_immediately_locked(ped: usize) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else { return };
    let f: unsafe extern "system" fn(*const EntityRef16) = unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_IMM) };
    unsafe { f(&r) };
}

pub unsafe fn clear_ped_tasks_primary_locked(
    ped: usize,
    clear_non_temp_events: bool,
    clear_primary: bool,
    clear_secondary: bool,
    reset_motion: bool,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u8, u8, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_PRIMARY) };
    unsafe {
        f(&r, u8::from(clear_non_temp_events), u8::from(clear_primary), u8::from(clear_secondary), u8::from(reset_motion));
    }
    true
}

pub unsafe fn clear_ped_tasks_real_locked(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let f: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS) };
    unsafe { f(ped) };
    true
}

pub unsafe fn clear_ped_tasks_immediately_real_locked(ped: usize, force_idle_motion: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_IMM_REAL) };
    unsafe { f(&r, 0, u8::from(force_idle_motion)) };
    true
}

pub unsafe fn stop_anim_task_locked(ped: usize, dict_hash: u32, clip_hash: u32, blend_out_delta: f32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || dict_hash == 0 || clip_hash == 0 {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u32, f32) = unsafe { std::mem::transmute(b + RVA_STOP_ANIM_TASK) };
    unsafe { f(&r, dict_hash, clip_hash, blend_out_delta) };
    true
}

pub unsafe fn freeze_entity_locked(ped: usize, freeze: bool) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else { return };
    let f: unsafe extern "system" fn(*const EntityRef16, u8) = unsafe { std::mem::transmute(b + RVA_FREEZE_ENTITY) };
    unsafe { f(&r, u8::from(freeze)) };
}

pub unsafe fn freeze_vehicle_locked(veh: usize, freeze: bool) {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return;
    }
    let mut r = EntityRef16::default();
    let to_ref: unsafe extern "system" fn(usize, *mut EntityRef16, u32) = unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { to_ref(veh, &mut r, 2) };
    if r.0[0] == 0 && r.0[1] == 0 {
        return;
    }
    let f: unsafe extern "system" fn(*const EntityRef16, u8) = unsafe { std::mem::transmute(b + RVA_FREEZE_ENTITY) };
    unsafe { f(&r, u8::from(freeze)) };
}

pub fn probe_world_ray(start: Vec3, end: Vec3, include_flags: u64) -> Option<Vec3> {
    let b = base();
    if b == 0
        || !start.x.is_finite()
        || !start.y.is_finite()
        || !start.z.is_finite()
        || !end.x.is_finite()
        || !end.y.is_finite()
        || !end.z.is_finite()
    {
        return None;
    }
    #[repr(C, align(16))]
    struct ProbeDesc([u8; 0x520]);
    #[repr(C, align(16))]
    struct ProbeHit([u8; 0x40]);
    #[repr(C, align(16))]
    struct AlignedVec4([f32; 4]);

    let mut desc = ProbeDesc([0u8; 0x520]);
    let mut hit = ProbeHit([0u8; 0x40]);
    let s4 = AlignedVec4([start.x, start.y, start.z, 0.0]);
    let e4 = AlignedVec4([end.x, end.y, end.z, 0.0]);

    let ctor: unsafe extern "win64" fn(*mut u8) = unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_CTOR) };
    let get_probe: unsafe extern "win64" fn(*mut u8) -> *mut u8 = unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_GET) };
    let set_se: unsafe extern "win64" fn(*mut u8, *const AlignedVec4, *const AlignedVec4) =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SET_SE) };
    let set_res: unsafe extern "win64" fn(*mut u8, *mut u8, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SET_RES) };
    let submit: unsafe extern "win64" fn(*mut u8, u64, u64, u64) -> i32 =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SUBMIT) };

    unsafe {
        std::ptr::write_unaligned(hit.0.as_mut_ptr().add(0x20) as *mut u64, 0xFFFF_FFFF_0000_0000u64);
        std::ptr::write_unaligned(hit.0.as_mut_ptr().add(0x28) as *mut u16, 0xFFFFu16);

        ctor(desc.0.as_mut_ptr());
        let probe = get_probe(desc.0.as_mut_ptr());
        set_se(probe, &s4, &e4);
        set_res(probe, hit.0.as_mut_ptr(), 1, 0);
        let hits = submit(desc.0.as_mut_ptr(), include_flags, WORLD_PROBE_TYPE_FLAGS, 0);
        if hits == 0 {
            return None;
        }
        let hx = std::ptr::read_unaligned(hit.0.as_ptr() as *const f32);
        let hy = std::ptr::read_unaligned(hit.0.as_ptr().add(4) as *const f32);
        let hz = std::ptr::read_unaligned(hit.0.as_ptr().add(8) as *const f32);
        if hx.is_finite() && hy.is_finite() && hz.is_finite() { Some(Vec3::new(hx, hy, hz)) } else { None }
    }
}

pub fn probe_surface_z(x: f32, y: f32, ref_standing_z: f32) -> Option<f32> {
    let start = Vec3::new(x, y, ref_standing_z + 0.30);
    let end = Vec3::new(x, y, ref_standing_z - 1.75);
    let hit = probe_world_ray(start, end, WORLD_PROBE_FLAGS_MAP_AND_PROPS)
        .or_else(|| probe_world_ray(start, end, WORLD_PROBE_FLAGS_MAP))?;
    if hit.z >= ref_standing_z - 1.65 && hit.z <= ref_standing_z + 0.25 { Some(hit.z) } else { None }
}

pub fn get_interior_at_coords(pos: Vec3) -> i32 {
    let b = base();
    if b == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() {
        return 0;
    }
    #[repr(C, align(16))]
    struct AlignedVec4([f32; 4]);
    let f: unsafe extern "win64" fn(*const AlignedVec4) -> i32 = unsafe { std::mem::transmute(b + RVA_GET_INTERIOR_AT_COORDS) };
    let v = AlignedVec4([pos.x, pos.y, pos.z, 0.0]);
    unsafe { f(&v) }
}

pub fn interior_proxy_from_handle(handle: i32) -> Option<usize> {
    if handle <= 0 {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    unsafe {
        let pool = rd::<usize>(b + RVA_INTERIOR_PROXY_POOL)?;
        if !is_valid_ptr(pool) {
            return None;
        }
        let storage = rd::<usize>(pool)?;
        let stride = rd::<u32>(pool + 0x08)? as usize;
        let count = rd::<u32>(pool + 0x0C)? as usize;
        let flags_ptr = rd::<usize>(pool + 0x28)?;
        let live_mask = rd::<u32>(pool + 0x30)?;
        let idx = ((handle as u32) >> 8) as usize;
        if idx >= count || !is_valid_ptr(storage) || !is_valid_ptr(flags_ptr) {
            return None;
        }
        let fl = rd::<u32>(flags_ptr + idx * 4)?;
        if (!fl & live_mask) != 0 {
            return None;
        }
        let gen_bits = ((handle as u32) << 24) ^ fl;
        if (gen_bits & 0x7F00_0000) != 0 {
            return None;
        }
        Some(storage + idx * stride)
    }
}

pub fn interior_proxy_info(handle: i32) -> Option<(u64, Vec3, Vec3)> {
    let proxy = interior_proxy_from_handle(handle)?;
    unsafe {
        let arch_key = rd::<u64>(proxy + PROXY_ARCH_KEY_OFF)?;
        let bmin = rd::<[f32; 3]>(proxy + PROXY_BBOX_MIN_OFF)?;
        let bmax = rd::<[f32; 3]>(proxy + PROXY_BBOX_MAX_OFF)?;
        if bmin.iter().all(|v| v.is_finite()) && bmax.iter().all(|v| v.is_finite()) {
            Some((arch_key, Vec3::new(bmin[0], bmin[1], bmin[2]), Vec3::new(bmax[0], bmax[1], bmax[2])))
        } else {
            None
        }
    }
}

pub fn probe_floor_stand_pos(x: f32, y: f32, ref_z: f32) -> Option<Vec3> {
    probe_clear_floor(x, y, ref_z).map(|floor| Vec3::new(x, y, floor.z + 0.95))
}

pub(crate) fn probe_clear_floor(x: f32, y: f32, ref_z: f32) -> Option<Vec3> {
    let hit = probe_world_ray(Vec3::new(x, y, ref_z + 0.50), Vec3::new(x, y, ref_z - 2.20), WORLD_PROBE_FLAGS_MAP)?;
    if hit.z < ref_z - 1.80 || hit.z > ref_z + 0.35 {
        return None;
    }
    let headroom_blocked =
        probe_world_ray(Vec3::new(x, y, hit.z + 0.35), Vec3::new(x, y, hit.z + 1.65), WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some();
    if headroom_blocked {
        return None;
    }
    Some(hit)
}

pub fn scan_same_floor_doors(origin: Vec3, max_xy: f32, max_dz: f32) -> Vec<(Vec3, Vec3, bool)> {
    let mut out = Vec::new();
    let b = base();
    if b == 0 || !origin.x.is_finite() || !origin.y.is_finite() || !origin.z.is_finite() {
        return out;
    }
    let get_door_ent: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_DOOR_ENTITY) };
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_DOOR_SYSTEM_POOL) else { return out };
        if !is_valid_ptr(pool) {
            return out;
        }
        let Some(storage) = rd::<usize>(pool) else { return out };
        let Some(stride) = rd::<u32>(pool + 0x08).map(|s| s as usize) else { return out };
        let Some(count) = rd::<u32>(pool + 0x0C).map(|c| (c as usize).min(16384)) else { return out };
        let Some(flags_ptr) = rd::<usize>(pool + 0x28) else { return out };
        let Some(live_mask) = rd::<u32>(pool + 0x30) else { return out };
        if !is_valid_ptr(storage) || !is_valid_ptr(flags_ptr) || stride < 0x40 {
            return out;
        }
        for i in 0..count {
            let Some(fl) = rd::<u32>(flags_ptr + i * 4) else { continue };
            if (!fl & live_mask) != 0 {
                continue;
            }
            let door_data = storage + i * stride;
            let Some(ent_id) = rd::<u32>(door_data + DOOR_ENTITY_ID_OFF) else { continue };
            if ent_id == 0x1_FFFF {
                continue;
            }
            let ent = get_door_ent(ent_id);
            if !is_valid_ptr(ent) {
                continue;
            }
            let Some(dpos) = entity_world_pos(ent) else { continue };
            if (dpos.z - origin.z).abs() > max_dz || dpos.dist_2d(origin) > max_xy {
                continue;
            }
            let fwd_raw = rd::<[f32; 3]>(ent + ENT_FWD_OFF).unwrap_or([0.0, 1.0, 0.0]);
            let fwd = Vec3::new(fwd_raw[0], fwd_raw[1], 0.0).normalize();
            let flags = rd::<u32>(door_data + DOOR_FLAGS_OFF).unwrap_or(0);
            let locked = (flags & DOOR_LOCK_MASK) != 0;
            out.push((dpos, fwd, locked));
        }
    }
    out.sort_by(|a, b| a.0.dist_2d(origin).total_cmp(&b.0.dist_2d(origin)));
    out
}

pub fn adjust_anchor_for_boundaries(pos: Vec3, yaw: f32) -> Vec3 {
    const STANDING_CENTER_ABOVE_FLOOR: f32 = 0.96;
    const PROBE_RADIUS: f32 = 0.85;
    const MAX_PUSH_M: f32 = 0.65;

    let Some(surface_z) = probe_surface_z(pos.x, pos.y, pos.z) else {
        return pos;
    };
    let mut best_x = pos.x;
    let mut best_y = pos.y;
    let mut best_surface_z = surface_z;

    let mut push_x = 0.0f32;
    let mut push_y = 0.0f32;
    let mut hit_count = 0u32;
    for k in 0..8 {
        let ang = yaw + (k as f32) * (std::f32::consts::FRAC_PI_4);
        let dx = ang.cos();
        let dy = ang.sin();
        let mut closest = PROBE_RADIUS;
        for &h in &[0.35f32, 0.78f32] {
            let s = Vec3::new(pos.x, pos.y, surface_z + h);
            let e = Vec3::new(pos.x + dx * PROBE_RADIUS, pos.y + dy * PROBE_RADIUS, surface_z + h);
            if let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let d = ((hit.x - pos.x).powi(2) + (hit.y - pos.y).powi(2)).sqrt();
                if d < closest {
                    closest = d;
                }
            }
        }
        if closest < PROBE_RADIUS {
            hit_count += 1;
            let pen = PROBE_RADIUS - closest;
            push_x -= dx * pen;
            push_y -= dy * pen;
        }
    }

    let push_len = (push_x * push_x + push_y * push_y).sqrt();
    if push_len > 0.04 {
        let scale = push_len.min(MAX_PUSH_M) / push_len;
        let cand_x = pos.x + push_x * scale;
        let cand_y = pos.y + push_y * scale;
        let path_clear = probe_world_ray(
            Vec3::new(pos.x, pos.y, surface_z + 0.55),
            Vec3::new(cand_x, cand_y, surface_z + 0.55),
            WORLD_PROBE_FLAGS_MAP_AND_PROPS,
        )
        .is_none();
        if path_clear {
            if let Some(cand_surf) = probe_surface_z(cand_x, cand_y, pos.z) {
                if (cand_surf - surface_z).abs() <= 0.35 {
                    best_x = cand_x;
                    best_y = cand_y;
                    best_surface_z = cand_surf;
                }
            }
        }
    }

    let out = Vec3::new(best_x, best_y, best_surface_z + STANDING_CENTER_ABOVE_FLOOR);
    tracing::info!(
        "intimacy[boundary]: in=({:.2},{:.2},{:.2}) surface_z={:.2}->{:.2} hits={hit_count} shift=({:+.2},{:+.2}) -> anchor=({:.2},{:.2},{:.2})",
        pos.x,
        pos.y,
        pos.z,
        surface_z,
        best_surface_z,
        best_x - pos.x,
        best_y - pos.y,
        out.x,
        out.y,
        out.z,
    );
    out
}

pub unsafe fn set_entity_collision_locked(ped: usize, enable: bool) {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return;
    }
    let f: unsafe extern "system" fn(usize, u8, u8, u8) = unsafe { std::mem::transmute(b + RVA_SET_ENTITY_COLLISION) };
    unsafe { f(ped, u8::from(enable), 0, 1) };
}

pub unsafe fn set_object_visible_locked(obj: usize, visible: bool) {
    let b = base();
    if b == 0 || !is_object_live(obj) {
        return;
    }
    const INTIMACY_VIS_MODULE_BIT: u32 = 15;
    let f: unsafe extern "system" fn(usize, u32, u8, u8) = unsafe { std::mem::transmute(b + RVA_SET_ENTITY_VISIBLE_MODULE) };
    unsafe { f(obj, INTIMACY_VIS_MODULE_BIT, u8::from(visible), 1) };
}

pub unsafe fn set_entity_coords_locked(ped: usize, pos: Vec3, yaw_rad: f32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else { return };
    #[repr(C, align(16))]
    struct Coords4([f32; 4]);
    let coords = Coords4([pos.x, pos.y, pos.z, 0.0]);
    let f: unsafe extern "system" fn(*const EntityRef16, *const Coords4, f32, u8, u8, f32) =
        unsafe { std::mem::transmute(b + RVA_SET_ENTITY_COORDS) };
    unsafe { f(&r, &coords, yaw_rad, 1, 1, 0.0) };
}

pub unsafe fn cam_fade_out_locked(duration_ms: u32, hold_black: bool) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: unsafe extern "system" fn(u32, u8) = unsafe { std::mem::transmute(b + RVA_CAM_FADE_OUT) };
    unsafe { f(duration_ms, u8::from(hold_black)) };
}

pub unsafe fn cam_fade_in_locked(duration_ms: u32) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: unsafe extern "system" fn(u32) = unsafe { std::mem::transmute(b + RVA_CAM_FADE_IN) };
    unsafe { f(duration_ms) };
}

pub unsafe fn cam_is_faded_out_locked() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "system" fn() -> u8 = unsafe { std::mem::transmute(b + RVA_CAM_IS_FADED_OUT) };
    unsafe { f() != 0 }
}

pub fn is_first_person_view_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "system" fn() -> usize = unsafe { std::mem::transmute(b + RVA_TRY_GET_VIEW_MODE_CTL) };
    let ctl = unsafe { f() };
    if !is_valid_ptr(ctl) {
        return false;
    }
    let mode = unsafe { rd::<u32>(ctl + 0x98) }.unwrap_or(0);
    let slot4 = unsafe { rd::<u8>(ctl + 0xD9) }.unwrap_or(0);
    mode == 2 || slot4 == 1
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct AlignedCamVec4([f32; 4]);

pub fn gameplay_cam_frame() -> Option<(Vec3, Vec3, f32)> {
    let b = base();
    if b == 0 {
        return None;
    }
    let dir = unsafe { rd::<usize>(b + RVA_CAM_GAMEPLAY_DIRECTOR) }?;
    if !is_valid_ptr(dir) {
        return None;
    }
    let frame = dir + 0x180;
    let raw_pos = unsafe { rd::<[u32; 4]>(frame + 0x30) }?;
    let raw_fwd = unsafe { rd::<[f32; 3]>(frame + 0x10) }?;
    let fov = unsafe { rd::<f32>(frame + 0x50) }?;
    let pos = crate::math::unpack_world_pos(raw_pos);
    let fwd = Vec3::new(raw_fwd[0], raw_fwd[1], raw_fwd[2]);
    if !pos.x.is_finite()
        || !pos.y.is_finite()
        || !pos.z.is_finite()
        || !fwd.x.is_finite()
        || !fwd.y.is_finite()
        || !fwd.z.is_finite()
        || !fov.is_finite()
    {
        return None;
    }
    Some((pos, fwd, fov))
}

pub unsafe fn script_cam_exists_locked(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let f: extern "win64" fn(i32) -> u8 = unsafe { std::mem::transmute(b + RVA_DOES_CAM_EXIST) };
    f(cam_id) != 0
}

pub unsafe fn script_cam_create_locked() -> i32 {
    let b = base();
    if b == 0 {
        return -1;
    }
    let get_dir: extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_DIRECTOR) };
    let dir = get_dir();
    if !is_valid_ptr(dir) {
        return -1;
    }
    let create_fn: extern "win64" fn(usize, u32) -> i32 = unsafe { std::mem::transmute(b + RVA_CAM_CREATE) };
    let id = create_fn(dir, CAM_META_DEFAULT_SCRIPTED);
    if id >= 0 && unsafe { script_cam_exists_locked(id) } { id } else { -1 }
}

pub unsafe fn script_cam_configure_locked(cam_id: i32, pos: Vec3, look_at: Vec3, fov_deg: f32, near_clip: f32) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let p = AlignedCamVec4([pos.x, pos.y, pos.z, 0.0]);
    let l = AlignedCamVec4([look_at.x, look_at.y, look_at.z, 0.0]);
    let set_coord: extern "win64" fn(i32, *const AlignedCamVec4, u8) = unsafe { std::mem::transmute(b + RVA_SET_CAM_COORD) };
    let set_fov: extern "win64" fn(i32, f32) = unsafe { std::mem::transmute(b + RVA_SET_CAM_FOV) };
    let set_near: extern "win64" fn(i32, f32) = unsafe { std::mem::transmute(b + RVA_SET_CAM_NEAR_CLIP) };
    let point_at: extern "win64" fn(i32, *const AlignedCamVec4) = unsafe { std::mem::transmute(b + RVA_POINT_CAM_AT_COORD) };
    set_coord(cam_id, &p, 1);
    set_fov(cam_id, fov_deg);
    set_near(cam_id, near_clip);
    point_at(cam_id, &l);
}

pub unsafe fn script_cam_set_active_locked(cam_id: i32, active: bool) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let f: extern "win64" fn(i32, u8) = unsafe { std::mem::transmute(b + RVA_SET_CAM_ACTIVE) };
    f(cam_id, u8::from(active));
}

pub unsafe fn script_cam_render_locked(render: bool, ease: bool, ease_time_ms: i32) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: extern "win64" fn(u8, u8, i32, u8, u8, i32) = unsafe { std::mem::transmute(b + RVA_RENDER_SCRIPT_CAMS) };
    f(u8::from(render), u8::from(ease), ease_time_ms, 1, 0, 0);
}

pub unsafe fn script_cam_destroy_locked(cam_id: i32) {
    if cam_id < 0 || !unsafe { script_cam_exists_locked(cam_id) } {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let get_dir: extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_DIRECTOR) };
    let dir = get_dir();
    if !is_valid_ptr(dir) {
        return;
    }
    let deact: extern "win64" fn(usize, i32) = unsafe { std::mem::transmute(b + RVA_CAM_DEACTIVATE) };
    deact(dir, cam_id);
}

pub unsafe fn post_feed_toast_locked(title: &std::ffi::CStr, body: &std::ffi::CStr, duration_secs: f32) -> u32 {
    let b = base();
    if b == 0 {
        return 0;
    }
    let Some(guard) = (unsafe { rd::<i32>(b + RVA_FEED_GUARD) }) else { return 0 };
    if ((guard.wrapping_add(1)) & !1) == 0 {
        return 0;
    }
    let Some(feed_obj) = (unsafe { rd::<usize>(b + RVA_FEED_OBJ_PTR) }) else { return 0 };
    if !is_valid_ptr(feed_obj) {
        return 0;
    }

    #[repr(C, align(16))]
    struct FeedMsgType1 {
        raw: [u8; 0x70],
    }
    let mut msg = FeedMsgType1 { raw: [0u8; 0x70] };
    unsafe {
        let p = msg.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x48) as *mut u32, 1u32);
        std::ptr::write_unaligned(p.add(0x4C) as *mut f32, duration_secs.clamp(1.5, 15.0));
        std::ptr::write_unaligned(p.add(0x60) as *mut *const i8, title.as_ptr());
        std::ptr::write_unaligned(p.add(0x68) as *mut *const i8, body.as_ptr());

        let post: unsafe extern "system" fn(usize, *const FeedMsgType1) -> u32 = std::mem::transmute(b + RVA_FEED_POST_TYPE1);
        post(feed_obj, &msg)
    }
}

pub unsafe fn dismiss_feed_toast_locked(handle: u32) {
    unsafe { dismiss_feed_item_locked(1, handle) }
}

pub unsafe fn post_modal_dialog_locked(
    title_hash: u32,
    body_hash: u32,
    accept_hash: u32,
    option_hash: u32,
    back_hash: u32,
) -> u32 {
    let b = base();
    if b == 0 {
        return 0;
    }
    let Some(guard) = (unsafe { rd::<i32>(b + RVA_FEED_GUARD) }) else { return 0 };
    if ((guard.wrapping_add(1)) & !1) == 0 {
        return 0;
    }
    let Some(feed_obj) = (unsafe { rd::<usize>(b + RVA_FEED_OBJ_PTR) }) else { return 0 };
    if !is_valid_ptr(feed_obj) {
        return 0;
    }

    #[repr(C, align(16))]
    struct ModalDialogItem {
        raw: [u8; 0xF8],
    }
    let mut item = ModalDialogItem { raw: [0u8; 0xF8] };
    unsafe {
        let ctor: unsafe extern "system" fn(*mut ModalDialogItem) -> *mut ModalDialogItem =
            std::mem::transmute(b + RVA_MODAL_ITEM_CTOR);
        ctor(&mut item);

        let p = item.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x34) as *mut u32, 0xF77A_5ECEu32);
        std::ptr::write_unaligned(p.add(0x4C) as *mut f32, -1.0f32);
        std::ptr::write_unaligned(p.add(0x58) as *mut u32, title_hash);
        std::ptr::write_unaligned(p.add(0x68) as *mut u32, body_hash);

        if accept_hash != 0 {
            std::ptr::write_unaligned(p.add(0x80) as *mut u32, accept_hash);
            std::ptr::write_unaligned(p.add(0x84) as *mut u16, 0x0101u16);
        }
        if back_hash != 0 {
            std::ptr::write_unaligned(p.add(0xA0) as *mut u32, back_hash);
            std::ptr::write_unaligned(p.add(0xA4) as *mut u16, 0x0101u16);
        }
        if option_hash != 0 {
            std::ptr::write_unaligned(p.add(0xC0) as *mut u32, option_hash);
            std::ptr::write_unaligned(p.add(0xC4) as *mut u16, 0x0101u16);
        }

        let post: unsafe extern "system" fn(usize, *const ModalDialogItem) -> u32 = std::mem::transmute(b + RVA_FEED_POST_MODAL);
        post(feed_obj, &item)
    }
}

pub unsafe fn dismiss_modal_dialog_locked(handle: u32) {
    unsafe { dismiss_feed_item_locked(7, handle) }
}

unsafe fn dismiss_feed_item_locked(channel: u32, handle: u32) {
    if handle == 0 {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let Some(guard) = (unsafe { rd::<i32>(b + RVA_FEED_GUARD) }) else { return };
    if ((guard.wrapping_add(1)) & !1) == 0 {
        return;
    }
    let Some(feed_obj) = (unsafe { rd::<usize>(b + RVA_FEED_OBJ_PTR) }) else { return };
    if !is_valid_ptr(feed_obj) {
        return;
    }
    unsafe {
        let dismiss: unsafe extern "system" fn(usize, u32, u32) = std::mem::transmute(b + RVA_FEED_DISMISS);
        dismiss(feed_obj, channel, handle);
    }
}

pub fn get_progression_mgr() -> Option<usize> {
    let b = base();
    if b == 0 || local_player_ped().is_none() {
        return None;
    }
    let root = unsafe { rd::<usize>(b + RVA_PROGRESSION_ROOT_PTR)? };
    if !is_valid_ptr(root) {
        return None;
    }
    let f: unsafe extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_PROGRESSION_MGR) };
    let mgr = unsafe { f() };
    is_valid_ptr(mgr).then_some(mgr)
}

pub fn is_pipework_completed() -> bool {
    let b = base();
    if b == 0 || get_progression_mgr().is_none() {
        return false;
    }
    let eval: unsafe extern "win64" fn(usize, u32) -> u8 = unsafe { std::mem::transmute(b + RVA_MISSION_UNLOCK_EVAL) };
    unsafe { eval(0, MISSION_HASH_PIPEWORK) != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionProbeSnapshot {
    pub prog_0c: u32,
    pub prog_10: u32,
    pub prog_14: u32,
    pub prog_18: u32,
    pub prog_64: u32,
    pub prog_68: u32,
    pub prog_78: u32,
    pub prog_258: u16,
    pub prog_288: u16,
    pub prog_2b8: u16,
    pub prog_2d0: u16,
    pub prog_3d0: u32,
    pub misc_a8: u8,
    pub misc_a9: u8,
    pub misc_aa: u8,
}

pub fn probe_mission_candidates() -> Option<MissionProbeSnapshot> {
    let b = base();
    let mgr = get_progression_mgr()?;
    if b == 0 {
        return None;
    }
    Some(MissionProbeSnapshot {
        prog_0c: unsafe { rd::<u32>(mgr + 0x0C).unwrap_or(0) },
        prog_10: unsafe { rd::<u32>(mgr + 0x10).unwrap_or(0) },
        prog_14: unsafe { rd::<u32>(mgr + 0x14).unwrap_or(0) },
        prog_18: unsafe { rd::<u32>(mgr + 0x18).unwrap_or(0) },
        prog_64: unsafe { rd::<u32>(mgr + 0x64).unwrap_or(0) },
        prog_68: unsafe { rd::<u32>(mgr + 0x68).unwrap_or(0) },
        prog_78: unsafe { rd::<u32>(mgr + 0x78).unwrap_or(0) },
        prog_258: unsafe { rd::<u16>(mgr + 0x258).unwrap_or(0) },
        prog_288: unsafe { rd::<u16>(mgr + 0x288).unwrap_or(0) },
        prog_2b8: unsafe { rd::<u16>(mgr + 0x2B8).unwrap_or(0) },
        prog_2d0: unsafe { rd::<u16>(mgr + 0x2D0).unwrap_or(0) },
        prog_3d0: unsafe { rd::<u32>(mgr + 0x3D0).unwrap_or(0) },
        misc_a8: unsafe { rd::<u8>(b + 0x098F_84A8).unwrap_or(0) },
        misc_a9: unsafe { rd::<u8>(b + 0x098F_84A9).unwrap_or(0) },
        misc_aa: unsafe { rd::<u8>(b + 0x098F_84AA).unwrap_or(0) },
    })
}

pub fn is_on_mission() -> bool {
    false
}

pub fn is_cellphone_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(mgr) = (unsafe { rd::<usize>(b + RVA_UIAPP_MGR_PTR) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let Some(entries) = (unsafe { rd::<usize>(mgr + 0x20) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let count = unsafe { rd::<u16>(mgr + 0x28).unwrap_or(0) }.min(64) as usize;
    for i in 0..count {
        if unsafe { rd::<u32>(entries + i * 16) } == Some(CELLPHONE_APP_HASH) {
            if let Some(app) = (unsafe { rd::<usize>(entries + i * 16 + 8) }).filter(|&p| is_valid_ptr(p)) {
                return unsafe { rd::<u8>(app + 0x3A) } == Some(2);
            }
        }
    }
    false
}

pub fn request_cellphone_transition(trans_hash: u32) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(u32, u32) -> u8 = unsafe { std::mem::transmute(b + RVA_REQUEST_UIAPP_TRANSITION) };
    unsafe { f(CELLPHONE_APP_HASH, trans_hash) != 0 }
}

pub fn play_text_alert_sound() {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let hash32: unsafe extern "win64" fn(u32, *const i8) -> u32 = std::mem::transmute(b + RVA_HASH32_NS);
        let play: unsafe extern "win64" fn(u32, *const i8, u32) = std::mem::transmute(b + RVA_PLAY_SOUND_FRONTEND);
        let sound_hash = hash32(0, c"Text_Alert".as_ptr());
        play(sound_hash, c"Phone_SoundSet_Default".as_ptr(), 0);
    }
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AlignedVec4(pub [f32; 4]);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Mat34V {
    pub right: [f32; 4],
    pub fwd: [f32; 4],
    pub up: [f32; 4],
    pub pos: [f32; 4],
}

impl Mat34V {
    pub fn from_pos_yaw(pos: Vec3, yaw: f32) -> Self {
        let s = yaw.sin();
        let c = yaw.cos();
        Self { right: [c, s, 0.0, 0.0], fwd: [-s, c, 0.0, 0.0], up: [0.0, 0.0, 1.0, 0.0], pos: [pos.x, pos.y, pos.z, 0.0] }
    }
}

#[repr(C, align(16))]
pub struct PinnedPedModelReq {
    ityp_req: [u8; 0x20],
    stage1_issued: bool,
    drawable_req: u32,
    drawable_issued: bool,
}

impl PinnedPedModelReq {
    pub fn new_boxed() -> Box<Self> {
        let mut b = Box::new(Self { ityp_req: [0u8; 0x20], stage1_issued: false, drawable_req: 0, drawable_issued: false });
        unsafe {
            std::ptr::write_unaligned(b.ityp_req.as_mut_ptr().add(0x08) as *mut u16, 1u16);
        }
        b
    }

    pub unsafe fn poll_ready_locked(&mut self, mm64: u64) -> Option<u32> {
        let b = base();
        if b == 0 || mm64 == 0 {
            return None;
        }
        if !self.stage1_issued {
            let req_fn: unsafe extern "win64" fn(*mut u8, u64) -> u8 = unsafe { std::mem::transmute(b + RVA_MODEL_REQ_REQUEST) };
            let ok = unsafe { req_fn(self.ityp_req.as_mut_ptr(), mm64) != 0 };
            self.stage1_issued = true;
            tracing::info!("intimacy[stream]: Stage1 CModelRequest(mm64={mm64:#018x}) -> ok={ok}");
        }
        let (model_idx, _mi) = lookup_model(mm64)?;
        if !self.drawable_issued {
            let is_req_fn: unsafe extern "win64" fn(*const u32) -> u8 =
                unsafe { std::mem::transmute(b + RVA_STR_REQ_HAS_LOADED) };
            if unsafe { is_req_fn(&self.drawable_req) } == 0 {
                let zero_u32: u32 = 0;
                let zero_u128: [u8; 16] = [0u8; 16];
                let str_req_fn: unsafe extern "win64" fn(*mut u32, *const u32, usize, *const u32, u8, u8, u8, *const [u8; 16]) =
                    unsafe { std::mem::transmute(b + RVA_STR_REQ_MODEL) };
                unsafe {
                    str_req_fn(&mut self.drawable_req, &model_idx, b + RVA_STR_REQ_TAG, &zero_u32, 0x16, 1, 0, &zero_u128);
                }
            }
            self.drawable_issued = true;
            tracing::info!(
                "intimacy[stream]: Stage2 StrReqModel(mm64={mm64:#018x}, idx={model_idx}) -> handle={:#06x}",
                self.drawable_req
            );
        }
        let has_loaded: unsafe extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_MODEL_HAS_LOADED) };
        if unsafe { has_loaded(model_idx) } != 0 { Some(model_idx) } else { None }
    }

    pub unsafe fn release_locked(&mut self) {
        let b = base();
        if b == 0 {
            return;
        }
        if self.drawable_issued {
            let rel2: unsafe extern "win64" fn(*mut u32) = unsafe { std::mem::transmute(b + RVA_STR_REQ_RELEASE) };
            unsafe { rel2(&mut self.drawable_req) };
            self.drawable_req = 0;
            self.drawable_issued = false;
        }
        if self.stage1_issued {
            let rel1: unsafe extern "win64" fn(*mut u8) = unsafe { std::mem::transmute(b + RVA_MODEL_REQ_RELEASE) };
            unsafe { rel1(self.ityp_req.as_mut_ptr()) };
            self.ityp_req = [0u8; 0x20];
            unsafe {
                std::ptr::write_unaligned(self.ityp_req.as_mut_ptr().add(0x08) as *mut u16, 1u16);
            }
            self.stage1_issued = false;
        }
    }
}

pub fn find_model_look_by_outfit(model_idx: u32, want_outfit_id: u32) -> Option<[u8; 12]> {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return None;
    }
    let get_entry: unsafe extern "win64" fn(u32, u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_MODEL_LOOK_ENTRY) };

    let mut found_idx: Option<u32> = None;
    let mut total_entries = 0u32;
    let mut summary = String::new();
    for idx in 0..512u32 {
        let entry = unsafe { get_entry(model_idx, idx) };
        if !is_valid_ptr(entry) {
            break;
        }
        total_entries += 1;
        let look_id = unsafe { rd::<u32>(entry) }.unwrap_or(0);
        let outfit_id = unsafe { rd::<u32>(entry + 4) }.unwrap_or(0);
        if idx < 12 {
            if !summary.is_empty() {
                summary.push_str(", ");
            }
            summary.push_str(&format!("#{idx}:look={look_id:#010x}/outfit={outfit_id:#010x}"));
        }
        if (outfit_id == want_outfit_id || look_id == want_outfit_id) && found_idx.is_none() {
            found_idx = Some(idx);
        }
    }
    tracing::info!(
        "intimacy[look]: model_idx={model_idx} want_outfit={want_outfit_id:#010x} matched={found_idx:?} total={total_entries} sample=[{summary}]"
    );
    let idx = found_idx?;
    default_model_look(model_idx, idx)
}

pub fn default_model_look(model_idx: u32, look_idx: u32) -> Option<[u8; 12]> {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return None;
    }
    let build_look: unsafe extern "win64" fn(*mut u8, u32, u32) = unsafe { std::mem::transmute(b + RVA_DEFAULT_LOOK) };
    let mut buf = [0u8; 16];
    unsafe { build_look(buf.as_mut_ptr(), model_idx, look_idx) };
    let mut out = [0u8; 12];
    out.copy_from_slice(&buf[..12]);
    let out_id = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
    (out_id != 0).then_some(out)
}

pub fn has_look_loaded(model_idx: u32, look12: &[u8; 12]) -> bool {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return false;
    }
    let f: unsafe extern "win64" fn(u32, *const u8, u8) -> u8 = unsafe { std::mem::transmute(b + RVA_HAS_LOOK_LOADED) };
    unsafe { f(model_idx, look12.as_ptr(), 0) != 0 }
}

pub fn request_load_look_on_stream_thread(model_idx: u32, look12: [u8; 12]) -> ([u8; 12], bool) {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return (look12, false);
    }
    let orig_id = u32::from_le_bytes([look12[0], look12[1], look12[2], look12[3]]);
    let mut look16 = [0u8; 16];
    look16[..12].copy_from_slice(&look12);
    let kept: &'static mut [u8; 16] = Box::leak(Box::new(look16));
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    let load_look: unsafe extern "win64" fn(*mut u8, u32, *mut u8, u8) = unsafe { std::mem::transmute(b + RVA_LOAD_LOOK) };
    unsafe { load_look(out.as_mut_ptr(), model_idx, kept.as_mut_ptr(), 0x22) };
    let mut resolved = [0u8; 12];
    resolved.copy_from_slice(&kept[..12]);
    let res_id = u32::from_le_bytes([resolved[0], resolved[1], resolved[2], resolved[3]]);
    let final_look = if res_id != 0 { resolved } else { look12 };
    let out_handle = u16::from_le_bytes([out[0], out[1]]) & 0x3FFF;
    let loaded = has_look_loaded(model_idx, &final_look);
    tracing::info!(
        "intimacy[look]: streamed look orig={orig_id:#010x} -> resolved={res_id:#010x} onto model_idx={model_idx} (handle={out_handle:#x}, loaded={loaded})"
    );
    (final_look, loaded)
}

pub unsafe fn set_ped_prompt_name_hash_locked(ped: usize, label_hash: u32) -> bool {
    let b = base();
    if b == 0 || label_hash == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + 0x9C) }) else { return false };
    let get_comp: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_ENTITY_PROMPT_NAME_COMP) };
    let mut comp = unsafe { get_comp(handle) };
    if !is_valid_ptr(comp) {
        let mgr_va = b + RVA_ENTITY_PROMPT_NAME_MGR;
        let mgr_vtable = unsafe { rd::<usize>(mgr_va) }.unwrap_or(0);
        let pool_ptr = unsafe { rd::<usize>(b + RVA_ENTITY_PROMPT_NAME_POOL) }.unwrap_or(0);
        if !is_valid_ptr(mgr_vtable) || !is_valid_ptr(pool_ptr) {
            tracing::warn!(
                "intimacy[name]: CEntityPromptNameComponent pool/mgr not ready (vtable={mgr_vtable:#x}, pool={pool_ptr:#x})"
            );
            return false;
        }
        let add_comp: unsafe extern "win64" fn(usize, usize, u32, usize) -> usize =
            unsafe { std::mem::transmute(b + RVA_ADD_ENTITY_PROMPT_NAME_COMP) };
        comp = unsafe { add_comp(mgr_va, ped, handle, 0) };
        if !is_valid_ptr(comp) {
            comp = unsafe { get_comp(handle) };
        }
    }
    if !is_valid_ptr(comp) {
        tracing::warn!("intimacy[name]: failed to attach CEntityPromptNameComponent on ped={ped:#x} handle={handle:#x}");
        return false;
    }
    unsafe {
        std::ptr::write_unaligned((comp + 0x20) as *mut u32, label_hash);
    }
    tracing::info!("intimacy[name]: set CEntityPromptNameComponent @ {comp:#x} [+0x20]={label_hash:#010x} on ped={ped:#x}");
    true
}

pub unsafe fn spawn_world_ped_stock_locked(model_idx: u32, pos: Vec3, yaw: f32, look12: Option<[u8; 12]>) -> Option<usize> {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() {
        return None;
    }
    #[repr(C, align(16))]
    struct PedCreateParamsBuf([u8; 0x180]);
    let mut params = PedCreateParamsBuf([0u8; 0x180]);
    let mat = Mat34V::from_pos_yaw(pos, yaw);

    let init_fn: unsafe extern "win64" fn(*mut u8, *const u32, *const Mat34V) =
        unsafe { std::mem::transmute(b + RVA_PED_CREATE_PARAMS_INIT) };
    let create_fn: unsafe extern "win64" fn(*mut u8) -> usize = unsafe { std::mem::transmute(b + RVA_PED_CREATE_DIRECT) };
    let post_init: unsafe extern "win64" fn(usize, u32, u32) = unsafe { std::mem::transmute(b + RVA_PED_POST_SPAWN_INIT) };

    unsafe {
        init_fn(params.0.as_mut_ptr(), &model_idx, &mat);
        let p = params.0.as_mut_ptr();
        std::ptr::write_unaligned(p as *mut u16, 1u16);
        std::ptr::write_unaligned(p.add(0x04) as *mut u32, 7u32);
        *p.add(0x08) = 0x22;
        if let Some(l) = look12 {
            std::ptr::copy_nonoverlapping(l.as_ptr(), p.add(0x54), 12);
        }
        *p.add(0x60) = 0;
        std::ptr::write_unaligned(p.add(0x61) as *mut u32, 0x0101_0101u32);
        *p.add(0x69) = 1;
        *p.add(0x6D) = 1;
        *p.add(0x73) = 1;

        let ped = create_fn(p);
        if !is_valid_ptr(ped) || !is_ped_live(ped) {
            return None;
        }
        post_init(ped, 0, 0);
        Some(ped)
    }
}

pub unsafe fn queue_destroy_entity_locked(ent: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) || local_player_ped() == Some(ent) {
        return false;
    }
    let orig = crate::undress::ORIG_QUEUE_DESTROY_ENTITY.load(std::sync::atomic::Ordering::Acquire);
    let target = if orig != 0 { orig } else { b + RVA_QUEUE_DESTROY_ENTITY };
    let f: unsafe extern "win64" fn(usize) -> u8 = unsafe { std::mem::transmute(target) };
    unsafe { f(ent) != 0 }
}

pub fn is_ped_dead_or_dying(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return true;
    }
    let Some(ped_ref) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return true;
    };
    let f: unsafe extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_PED_DEAD_OR_DYING) };
    unsafe { f(ped_ref) != 0 }
}

pub fn ped_current_vehicle(ped: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let ped_ref = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF)? };
    let f: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_VEHICLE) };
    let veh = unsafe { f(ped_ref) };
    (is_valid_ptr(veh) && is_vehicle_live(veh)).then_some(veh)
}

pub unsafe fn entity_ptr_to_ref16_locked(ent: usize) -> Option<EntityRef16> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    let mut r = EntityRef16::default();
    let f: unsafe extern "system" fn(usize, *mut EntityRef16, u32) = unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { f(ent, &mut r, 2) };
    (r.0[0] != 0 || r.0[1] != 0).then_some(r)
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupId16(pub [u64; 2]);

impl GroupId16 {
    #[inline]
    pub fn is_valid(&self) -> bool {
        self.0[0] != 0 || self.0[1] != 0
    }
}

pub unsafe fn get_ped_group_index_locked(ped: usize) -> Option<GroupId16> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mut gid = GroupId16::default();
    let f: unsafe extern "win64" fn(*mut GroupId16, usize) = unsafe { std::mem::transmute(b + RVA_GET_PED_GROUP_INDEX) };
    unsafe { f(&mut gid, ped) };
    gid.is_valid().then_some(gid)
}

pub unsafe fn set_group_separation_range_locked(group: &GroupId16, range: f32) -> bool {
    let b = base();
    if b == 0 || !group.is_valid() || !range.is_finite() || range <= 0.0 {
        return false;
    }
    let f: unsafe extern "win64" fn(*const GroupId16, f32) = unsafe { std::mem::transmute(b + RVA_SET_GROUP_SEPARATION_RANGE) };
    unsafe { f(group, range) };
    true
}

pub unsafe fn set_group_formation_locked(group: &GroupId16, formation_type: i32) -> bool {
    let b = base();
    if b == 0 || !group.is_valid() {
        return false;
    }
    let f: unsafe extern "win64" fn(*const GroupId16, i32) = unsafe { std::mem::transmute(b + RVA_SET_GROUP_FORMATION) };
    unsafe { f(group, formation_type) };
    true
}

pub unsafe fn set_ped_as_group_member_locked(ped: usize, group: &GroupId16) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const GroupId16) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_AS_GROUP_MEMBER) };
    unsafe { f(&ped_ref, group) };
    true
}

pub unsafe fn set_ped_never_leaves_group_locked(ped: usize, group: &GroupId16, toggle: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const GroupId16, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_NEVER_LEAVES_GROUP) };
    unsafe { f(&ped_ref, group, u8::from(toggle)) };
    true
}

pub unsafe fn is_ped_in_group_of_locked(ped: usize, group: &GroupId16, check_leader: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, *const GroupId16, u8) -> u8 =
        unsafe { std::mem::transmute(b + RVA_IS_PED_IN_GROUP_OF) };
    unsafe { f(ped, group, u8::from(check_leader)) != 0 }
}

pub unsafe fn remove_ped_from_group_locked(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16) = unsafe { std::mem::transmute(b + RVA_REMOVE_PED_FROM_GROUP) };
    unsafe { f(&ped_ref) };
    true
}

pub fn ped_relationship_group_hash(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let f: unsafe extern "win64" fn(usize) -> usize = unsafe { std::mem::transmute(b + RVA_GET_REL_GROUP) };
    let grp = unsafe { f(ped) };
    if !is_valid_ptr(grp) {
        return None;
    }
    unsafe { rd::<u32>(grp + 0x10) }
}

pub unsafe fn set_ped_relationship_group_hash_locked(ped: usize, rel_hash: u32, set_default: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || rel_hash == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, *const u32, u8) = unsafe { std::mem::transmute(b + RVA_SET_PED_REL_GROUP_HASH) };
    unsafe { f(ped, &rel_hash, u8::from(set_default)) };
    true
}

pub unsafe fn set_ped_config_flag_locked(ped: usize, flag_id: u32, enable: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, u32, u8) = unsafe { std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG) };
    unsafe { f(ped, flag_id, u8::from(enable)) };
    true
}

pub unsafe fn set_ped_blocking_non_temp_events_locked(ped: usize, block: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return false;
    };
    if block {
        let get_intel: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_INTEL_EVENTS) };
        let intel = unsafe { get_intel(handle) };
        if is_valid_ptr(intel) {
            let clear_ev: unsafe extern "win64" fn(usize, u32, u32) =
                unsafe { std::mem::transmute(b + RVA_CLEAR_PED_NON_TEMP_EVENTS) };
            unsafe { clear_ev(intel, 0, 0) };
        }
    }
    let get_blk: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_EVENT_BLOCKING_COMP) };
    let comp = unsafe { get_blk(handle) };
    if !is_valid_ptr(comp) {
        return false;
    }
    let set_blk: unsafe extern "win64" fn(usize, u8, u32, f32, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_EVENT_BLOCKING) };
    unsafe { set_blk(comp, u8::from(block), 1, -1.0, 0) };
    true
}

pub unsafe fn configure_companion_ped_locked(ped: usize, enable_event_block: bool) -> (u32, u32, bool) {
    let before = ped_relationship_group_hash(ped).unwrap_or(0);
    unsafe {
        let _ = set_ped_relationship_group_hash_locked(ped, REL_PLAYER_ALLY_HASH, true);
        let _ = set_ped_config_flag_locked(ped, PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION, true);
    }
    let block_ok = unsafe { set_ped_blocking_non_temp_events_locked(ped, enable_event_block) };
    let after = ped_relationship_group_hash(ped).unwrap_or(0);
    (before, after, block_ok)
}

pub unsafe fn unconfigure_companion_ped_locked(ped: usize, restore_rel_hash: Option<u32>) {
    if !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return;
    }
    unsafe {
        let _ = set_ped_config_flag_locked(ped, PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION, false);
        let _ = set_ped_blocking_non_temp_events_locked(ped, false);
        if let Some(rel) = restore_rel_hash.filter(|&h| h != 0 && h != REL_PLAYER_ALLY_HASH) {
            let _ = set_ped_relationship_group_hash_locked(ped, rel, true);
        }
    }
}

pub unsafe fn configure_escort_client_ped_locked(ped: usize, enable_event_block: bool) -> (u32, u32, bool) {
    let before = ped_relationship_group_hash(ped).unwrap_or(0);
    unsafe {
        let _ = set_ped_relationship_group_hash_locked(ped, REL_GROUP_TAXI_DRIVER, true);
    }
    let block_ok = unsafe { set_ped_blocking_non_temp_events_locked(ped, enable_event_block) };
    let after = ped_relationship_group_hash(ped).unwrap_or(0);
    (before, after, block_ok)
}

pub fn is_ped_task_active(ped: usize, task_id: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return false;
    };
    let get_intel: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_INTELLIGENCE) };
    let intel = unsafe { get_intel(handle) };
    if !is_valid_ptr(intel) {
        return false;
    }
    let Some(tree) = (unsafe { rd::<usize>(intel + 0x650) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let find_task: unsafe extern "win64" fn(usize, u32, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_FIND_TASK_ACTIVE_BY_TYPE) };
    let task = unsafe { find_task(tree, task_id, 3) };
    if !is_valid_ptr(task) {
        return false;
    }
    let active_id = unsafe { rd::<u32>(task + 0xD0) }.unwrap_or(0) & 0x7FF;
    active_id == (task_id & 0x7FF)
}

pub unsafe fn task_follow_nav_mesh_to_coord_locked(
    ped: usize,
    coord: Vec3,
    move_speed: f32,
    timeout_ms: i32,
    stopping_range: f32,
    final_heading: f32,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !coord.x.is_finite() || !coord.y.is_finite() || !coord.z.is_finite() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    #[repr(C, align(16))]
    struct NavMeshCoordParams {
        coord: [f32; 4],
        move_speed: f32,
        timeout_ms: i32,
        stopping_range: f32,
        final_heading: f32,
    }
    let params = NavMeshCoordParams {
        coord: [coord.x, coord.y, coord.z, 0.0],
        move_speed,
        timeout_ms: if timeout_ms == 0 { -1 } else { timeout_ms },
        stopping_range: stopping_range.max(0.25),
        final_heading,
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const NavMeshCoordParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_FOLLOW_NAV_MESH_TO_COORD) };
    unsafe { f(&ped_ref, &params) };
    true
}

pub unsafe fn task_wander_standard_locked(ped: usize, heading: f32, flags: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, f32, u32) = unsafe { std::mem::transmute(b + RVA_TASK_WANDER_STANDARD) };
    unsafe { f(&ped_ref, heading, flags) };
    true
}

pub unsafe fn task_enter_vehicle_locked(ped: usize, veh: usize, timeout_ms: i32, seat: i32, move_speed: f32, flags: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let safe_timeout = if timeout_ms <= 0 { -1 } else { timeout_ms };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, i32, i32, f32, u32) =
        unsafe { std::mem::transmute(b + RVA_TASK_ENTER_VEHICLE) };
    unsafe { f(&ped_ref, &veh_ref, safe_timeout, seat, move_speed, flags) };
    true
}

pub unsafe fn set_vehicle_lock_flag_locked(veh: usize, flag_id: u32, enabled: bool) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u8) = unsafe { std::mem::transmute(b + RVA_SET_VEH_LOCK_FLAG) };
    unsafe { f(&veh_ref, flag_id, u8::from(enabled)) };
    true
}

pub unsafe fn set_vehicle_exclusive_driver_locked(veh: usize, driver: Option<usize>, slot: u32) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) || slot > 1 {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let drv_ref = match driver {
        Some(ped) if is_ped_live(ped) => match unsafe { entity_to_ref16_locked(ped) } {
            Some(r) => r,
            None => return false,
        },
        _ => EntityRef16([0, 0]),
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, u32) =
        unsafe { std::mem::transmute(b + RVA_SET_VEH_EXCLUSIVE_DRIVER) };
    unsafe { f(&veh_ref, &drv_ref, slot) };
    true
}

pub unsafe fn set_vehicle_individual_door_lock_locked(veh: usize, door: u32, lock_state: u32) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK) };
    unsafe { f(&veh_ref, door, lock_state) };
    true
}

pub unsafe fn set_ped_passenger_opt_locked(ped: usize, bit: u32, enabled: bool, slot: u8) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_PASSENGER_OPT) };
    unsafe { f(&ped_ref, bit, u8::from(enabled), slot) };
    true
}

pub unsafe fn task_leave_vehicle_locked(ped: usize, veh: usize, flags: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let zero_pos = AlignedVec4([0.0; 4]);
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, u32, *const AlignedVec4, u64, u32) =
        unsafe { std::mem::transmute(b + RVA_TASK_LEAVE_VEHICLE) };
    unsafe { f(&ped_ref, &veh_ref, flags, &zero_pos, 0, 0) };
    true
}

pub unsafe fn create_native_blip_at_coords_locked(pos: Vec3, style_hash: u32, sprite_hash: u32, label: &str) -> i32 {
    let b = base();
    if b == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() || style_hash == 0 {
        return 0;
    }
    unsafe {
        let get_mgr: unsafe extern "win64" fn() -> usize = std::mem::transmute(b + RVA_BLIP_GET_MGR);
        let mgr = get_mgr();
        if !is_valid_ptr(mgr) {
            return 0;
        }
        let alloc: unsafe extern "win64" fn(usize) -> usize = std::mem::transmute(b + RVA_GAME_ALLOC);
        let coord_src = alloc(0x20);
        if !is_valid_ptr(coord_src) {
            return 0;
        }
        wr::<usize>(coord_src, b + RVA_BLIP_COORD_SRC_VTABLE);
        wr::<u16>(coord_src + 0x08, 0x0168);
        wr::<[f32; 4]>(coord_src + 0x10, [pos.x, pos.y, pos.z, 0.0]);

        let mut holder = coord_src;
        let create_fn: unsafe extern "win64" fn(usize, u32, *mut usize) -> usize = std::mem::transmute(b + RVA_BLIP_CREATE);
        let cblip = create_fn(mgr, style_hash, &mut holder);

        if is_valid_ptr(holder) {
            if let Some(vt) = rd::<usize>(holder) {
                if let Some(dtor) = rd::<usize>(vt + 0x20) {
                    if is_valid_ptr(dtor) {
                        let dtor_fn: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(dtor);
                        dtor_fn(holder, 1);
                    }
                }
            }
        }
        if !is_valid_ptr(cblip) {
            return 0;
        }
        let blip_id = rd::<i32>(cblip + 0x140).unwrap_or(0);
        if blip_id == 0 {
            return 0;
        }
        if sprite_hash != 0 {
            let set_sprite: unsafe extern "win64" fn(usize, u32, u8) = std::mem::transmute(b + RVA_BLIP_SET_SPRITE);
            set_sprite(cblip, sprite_hash, 1);
        }
        if !label.is_empty() {
            if let Ok(clabel) = std::ffi::CString::new(mod_settings::lang::tr(label).replace('\0', "")) {
                #[repr(C, align(16))]
                struct BlipNameBuf([u8; 0x30]);
                let mut buf = BlipNameBuf([0u8; 0x30]);
                let make_str: unsafe extern "win64" fn(*mut u8, *const i8, u8) = std::mem::transmute(b + RVA_BLIP_MAKE_STR);
                let set_name: unsafe extern "win64" fn(usize, *const u8) = std::mem::transmute(b + RVA_BLIP_SET_NAME);
                let free_str: unsafe extern "win64" fn(*mut u8) = std::mem::transmute(b + RVA_BLIP_FREE_STR);
                make_str(buf.0.as_mut_ptr(), clabel.as_ptr(), 1);
                set_name(cblip, buf.0.as_ptr());
                free_str(buf.0.as_mut_ptr());
            }
        }
        blip_id
    }
}

pub unsafe fn set_native_blip_coords_locked(blip_id: i32, pos: Vec3) {
    let b = base();
    if b == 0 || blip_id == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() {
        return;
    }
    let v = AlignedVec4([pos.x, pos.y, pos.z, 0.0]);
    let f: unsafe extern "win64" fn(i32, *const AlignedVec4) = unsafe { std::mem::transmute(b + RVA_BLIP_SET_COORDS) };
    unsafe { f(blip_id, &v) };
}

pub unsafe fn add_native_blip_modifier_locked(blip_id: i32, modifier_hash: u32) {
    let b = base();
    if b == 0 || blip_id == 0 || modifier_hash == 0 {
        return;
    }
    unsafe {
        let get_blip: unsafe extern "win64" fn(i32) -> usize = std::mem::transmute(b + RVA_BLIP_FROM_HANDLE);
        let cblip = get_blip(blip_id);
        if !is_valid_ptr(cblip) {
            return;
        }
        let add_mod: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_BLIP_ADD_MODIFIER);
        add_mod(cblip, modifier_hash);
    }
}

pub unsafe fn set_native_gps_blip_locked(blip_id: i32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(gps_mgr) = (unsafe { rd::<usize>(b + RVA_GPS_MGR_PTR) }) else { return };
    if !is_valid_ptr(gps_mgr) {
        return;
    }
    let f: unsafe extern "win64" fn(usize, i32) = unsafe { std::mem::transmute(b + RVA_GPS_SET_BLIP) };
    unsafe { f(gps_mgr, blip_id) };
}

pub unsafe fn set_native_blip_route_locked(blip_id: i32) -> bool {
    let b = base();
    if b == 0 || blip_id == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(*const i32, u32) = unsafe { std::mem::transmute(b + RVA_MAP_SET_BLIP_ROUTE) };
    unsafe { f(&blip_id, GPS_ROUTE_COLOR_MISSION) };
    true
}

pub unsafe fn clear_native_blip_route_locked() {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(mgr) = (unsafe { rd::<usize>(b + RVA_GPS_ROUTE_MGR_PTR) }) else { return };
    if !is_valid_ptr(mgr) {
        return;
    }
    let f: unsafe extern "win64" fn(usize, i32) = unsafe { std::mem::transmute(b + RVA_GPS_CLEAR_ROUTE) };
    unsafe { f(mgr, 1) };
}

pub unsafe fn remove_native_blip_locked(blip_id: i32) {
    let b = base();
    if b == 0 || blip_id == 0 {
        return;
    }
    unsafe {
        let get_mgr: unsafe extern "win64" fn() -> usize = std::mem::transmute(b + RVA_BLIP_GET_MGR);
        let mgr = get_mgr();
        if !is_valid_ptr(mgr) {
            return;
        }
        let destroy: unsafe extern "win64" fn(usize, i32, u8) = std::mem::transmute(b + RVA_BLIP_DESTROY);
        destroy(mgr, blip_id, 0);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LiveCashSnapshot {
    pub total: i64,
    pub is_sp_inv: bool,
    pub sp_96f2: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct CashDeductResult {
    pub before: LiveCashSnapshot,
    pub after_immediate: LiveCashSnapshot,
    pub deducted_usd: i64,
    pub op_id: u32,
}

#[inline]
pub fn compute_cash_deduction(rate_usd: u32, wallet_cash: i64) -> i64 {
    if rate_usd == 0 || wallet_cash <= 0 { 0 } else { (rate_usd as i64).min(wallet_cash) }
}

unsafe fn get_ped_or_local_inventory_locked(ped: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return None;
    }
    let handle = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF)? };
    let get_ped_inv: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_INVENTORY) };
    let mut inv = unsafe { get_ped_inv(handle) };
    if !is_valid_ptr(inv) {
        let get_local_inv: unsafe extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_LOCAL_INVENTORY) };
        inv = unsafe { get_local_inv() };
    }
    is_valid_ptr(inv).then_some(inv)
}

unsafe fn item_def_mgr_find_locked(item_hash: u32) -> Option<usize> {
    let b = base();
    if b == 0 || item_hash == 0 {
        return None;
    }
    let db = unsafe { rd::<usize>(b + RVA_ITEM_DEF_DB_PTR)? };
    if !is_valid_ptr(db) {
        return None;
    }
    let find_fn: unsafe extern "win64" fn(usize, u32) -> usize = unsafe { std::mem::transmute(b + RVA_ITEM_DEF_MGR_FIND) };
    let def = unsafe { find_fn(db, item_hash) };
    is_valid_ptr(def).then_some(def)
}

pub unsafe fn snapshot_player_cash_locked() -> Option<LiveCashSnapshot> {
    let b = base();
    if b == 0 {
        return None;
    }
    let inv = local_player_ped().and_then(|ped| unsafe { get_ped_or_local_inventory_locked(ped) }).or_else(|| {
        let get_inv: unsafe extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_LOCAL_INVENTORY) };
        let p = unsafe { get_inv() };
        is_valid_ptr(p).then_some(p)
    })?;
    let get_total: unsafe extern "win64" fn() -> i64 = unsafe { std::mem::transmute(b + RVA_GET_TOTAL_CASH) };
    let is_sp_fn: unsafe extern "win64" fn(usize) -> u8 = unsafe { std::mem::transmute(b + RVA_IS_SP_CURRENCY_INV) };
    let get_bal: unsafe extern "win64" fn(usize, u32, u32) -> i64 = unsafe { std::mem::transmute(b + RVA_GET_CURRENCY_BALANCE) };
    Some(LiveCashSnapshot {
        total: unsafe { get_total() },
        is_sp_inv: unsafe { is_sp_fn(inv) } != 0,
        sp_96f2: unsafe { get_bal(inv, HASH_CURRENCY_CAT, HASH_SP_CASH_96F2) },
    })
}

pub unsafe fn refresh_native_hud_cash_locked() {
    let b = base();
    if b == 0 {
        return;
    }
    let refresh_all: unsafe extern "win64" fn() = unsafe { std::mem::transmute(b + RVA_HUD_REFRESH_ALL_CASH) };
    unsafe { refresh_all() };
    if let Some(inv) = local_player_ped().and_then(|ped| unsafe { get_ped_or_local_inventory_locked(ped) }) {
        let sync_hud: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_HUD_SYNC_CASH) };
        unsafe { sync_hud(inv) };
    }
}

pub unsafe fn remove_player_cash_locked(amount_usd: u32) -> Option<CashDeductResult> {
    let b = base();
    if b == 0 || amount_usd == 0 {
        return None;
    }
    let ped = local_player_ped()?;
    let before = unsafe { snapshot_player_cash_locked()? };
    let deduct = compute_cash_deduction(amount_usd, before.sp_96f2);
    if deduct <= 0 {
        tracing::info!(
            "intimacy[cash]: skipping deduction of ${amount_usd} — Wallet_96F2DE61=${} (total=${}, is_sp={})",
            before.sp_96f2,
            before.total,
            before.is_sp_inv
        );
        return Some(CashDeductResult { before, after_immediate: before, deducted_usd: 0, op_id: 0 });
    }
    let Some(_) = (unsafe { item_def_mgr_find_locked(HASH_CURRENCY_CAT) }) else {
        tracing::warn!("intimacy[cash]: g_ItemDefDB lookup failed for HASH_CURRENCY_CAT (0x{HASH_CURRENCY_CAT:08X})");
        return None;
    };
    let inv = unsafe { get_ped_or_local_inventory_locked(ped)? };
    let mut out_op_id: u32 = 0;
    let flag: u8 = 0;
    let remove_auto: unsafe extern "win64" fn(usize, *mut u32, u32, i64, u32, u32, *const u8, u32) =
        unsafe { std::mem::transmute(b + RVA_INV_REMOVE_ITEM_AUTO) };
    unsafe {
        remove_auto(
            inv,
            &mut out_op_id,
            HASH_CURRENCY_CAT,
            deduct,
            INV_REMOVE_CONTAINER_FILTER,
            INV_REMOVE_REASON_SPEND,
            &flag,
            0,
        );
        refresh_native_hud_cash_locked();
    }
    let after_immediate = unsafe { snapshot_player_cash_locked() }.unwrap_or(before);
    tracing::info!(
        "intimacy[cash]: RemoveItemAutoResolve(0x02EC_18F0) inv={inv:#x} req=${amount_usd} deduct=${deduct} op_id=0x{out_op_id:08X} Wallet {} -> {} total {} -> {} is_sp={}",
        before.sp_96f2,
        after_immediate.sp_96f2,
        before.total,
        after_immediate.total,
        before.is_sp_inv,
    );
    Some(CashDeductResult { before, after_immediate, deducted_usd: deduct, op_id: out_op_id })
}

pub const RVA_CONTROL_UPDATE: usize = 0x0085_EA30;
pub const ENTRY_CONTROL_UPDATE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38];

const RVA_G_CONTROL_INPUT_MAP: usize = 0x0AB7_7B90;

const RVA_GET_MAIN_CONTROL: usize = 0x00A3_35D0;
const ENTRY_GET_MAIN_CONTROL: &[u8] = &[0x85, 0xC9, 0x75, 0x07, 0x31, 0xC9, 0xE9, 0x15, 0x00, 0x00];

const RVA_CTRL_DISABLE_ALL: usize = 0x0000_8E10;
const ENTRY_CTRL_DISABLE_ALL: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

const RVA_CTRL_ENABLE_INPUT: usize = 0x01AC_AC90;
const ENTRY_CTRL_ENABLE_INPUT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8D, 0x71, 0x08];

const RVA_CTRL_MUTEX_LOCK: usize = 0x0000_4B40;
const RVA_CTRL_MUTEX_UNLOCK: usize = 0x04D9_DAB0;

const RVA_CTRL_GET_ENTRY: usize = 0x0501_BDD0;
const ENTRY_CTRL_GET_ENTRY: &[u8] = &[0x66, 0x45, 0x85, 0xC0, 0x48, 0x89, 0xC8, 0x0F, 0x95, 0xC1];

const RVA_CTRL_DISABLE_INNER: usize = 0x0198_C900;
const ENTRY_CTRL_DISABLE_INNER: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCE];

const RVA_CTRL_HASH_TO_INPUT: usize = 0x00B1_B050;
const ENTRY_CTRL_HASH_TO_INPUT: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

const RVA_TIMER_PAUSE_COUNTS: usize = 0x0744_62F0;

const CTRL_DISABLE_ALL_REASON: u32 = 0x47;

pub fn is_game_paused() -> bool {
    let b = base();
    b != 0 && unsafe { rd::<u64>(b + RVA_TIMER_PAUSE_COUNTS) }.unwrap_or(0) != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlLockMode {
    FullScene,
    CribModifiers { pad_mask: u32, kb_mods: crate::keybinds::KbModSet },
}

static LOGGED_SCENE_LOCK: AtomicBool = AtomicBool::new(false);

pub unsafe fn lock_gameplay_controls_for_frame(mode: ControlLockMode) {
    if is_game_paused() {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let map = b + RVA_G_CONTROL_INPUT_MAP;
    let hash_to_input: unsafe extern "win64" fn(usize, *mut [u8; 4], u32) =
        unsafe { std::mem::transmute(b + RVA_CTRL_HASH_TO_INPUT) };

    if mode == ControlLockMode::FullScene {
        let num_inputs = unsafe { rd::<u32>(map + 0x44) }.unwrap_or(0);
        let disable_all: unsafe extern "win64" fn(usize, *const u32) = unsafe { std::mem::transmute(b + RVA_CTRL_DISABLE_ALL) };
        let enable_input: unsafe extern "win64" fn(usize, *const [u8; 4]) =
            unsafe { std::mem::transmute(b + RVA_CTRL_ENABLE_INPUT) };

        let reason: u32 = CTRL_DISABLE_ALL_REASON;
        unsafe { disable_all(map, &reason) };

        let mut pause_enabled = 0usize;
        for name in ["INPUT_FRONTEND_PAUSE", "INPUT_FRONTEND_PAUSE_ALTERNATE"] {
            let mut out = [0u8; 4];
            unsafe { hash_to_input(map, &mut out, bbc_runtime::hash::joaat(name)) };
            let id = u16::from_le_bytes([out[0], out[1]]);
            if id != 0 && out[2] != 0 {
                out[3] = 0;
                unsafe { enable_input(map, &out) };
                pause_enabled += 1;
            }
        }

        if !LOGGED_SCENE_LOCK.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "intimacy: CControlInputMap::DisableAll locked all {num_inputs} inputs on g_Control (re-enabled {pause_enabled} Pause Menu inputs)"
            );
        }
        return;
    }

    let ControlLockMode::CribModifiers { pad_mask, kb_mods } = mode else { return };
    if pad_mask == 0 && kb_mods.is_empty() {
        return;
    }

    const PAD_MOD_SUPPRESSIONS: &[(u32, &str)] = &[
        (crate::gamepad::BTN_LB, "INPUT_OPEN_WHEEL_MENU"),
        (crate::gamepad::BTN_RB, "INPUT_COVER"),
        (crate::gamepad::BTN_LT, "INPUT_AIM"),
        (crate::gamepad::BTN_RT, "INPUT_ATTACK"),
        (crate::gamepad::BTN_RT, "INPUT_MELEE_ATTACK_LIGHT"),
        (crate::gamepad::BTN_LTHUMB, "INPUT_DUCK"),
        (crate::gamepad::BTN_RTHUMB, "INPUT_LOOK_BEHIND"),
        (crate::gamepad::BTN_DPAD_UP, "INPUT_PHONE"),
        (crate::gamepad::BTN_BACK, "INPUT_NEXT_CAMERA"),
    ];
    const KB_MOD_SUPPRESSIONS: &[(i32, &str)] = &[
        (0x09, "INPUT_OPEN_WHEEL_MENU"),
        (crate::keybinds::VK_RBUTTON, "INPUT_AIM"),
        (crate::keybinds::VK_LBUTTON, "INPUT_ATTACK"),
        (crate::keybinds::VK_LBUTTON, "INPUT_MELEE_ATTACK_LIGHT"),
        (crate::keybinds::VK_CONTROL, "INPUT_DUCK"),
        (crate::keybinds::VK_SHIFT, "INPUT_SPRINT"),
        (crate::keybinds::VK_MENU, "INPUT_CHARACTER_WHEEL"),
        (b'Q' as i32, "INPUT_COVER"),
        (b'C' as i32, "INPUT_LOOK_BEHIND"),
        (b'V' as i32, "INPUT_NEXT_CAMERA"),
        (b'R' as i32, "INPUT_RELOAD"),
        (b'R' as i32, "INPUT_MELEE_ATTACK_LIGHT"),
        (b'F' as i32, "INPUT_ENTER"),
        (0x20, "INPUT_JUMP"),
    ];
    let mut resolved = [(0u16, 0u8); 24];
    let mut resolved_len = 0usize;
    let mut push_target = |target_name: &str| {
        if resolved_len >= resolved.len() {
            return;
        }
        let mut out = [0u8; 4];
        unsafe { hash_to_input(map, &mut out, bbc_runtime::hash::joaat(target_name)) };
        let id = u16::from_le_bytes([out[0], out[1]]);
        let flag = out[2];
        if id != 0 && flag != 0 && !resolved[..resolved_len].contains(&(id, flag)) {
            resolved[resolved_len] = (id, flag);
            resolved_len += 1;
        }
    };
    for &(btn_bit, target_name) in PAD_MOD_SUPPRESSIONS {
        if (pad_mask & btn_bit) != 0 {
            push_target(target_name);
        }
    }
    let kb_slice = kb_mods.as_slice();
    for &(vk, target_name) in KB_MOD_SUPPRESSIONS {
        if kb_slice.contains(&vk) {
            push_target(target_name);
        }
    }
    if resolved_len == 0 {
        return;
    }

    let Some(entries_table) = (unsafe { rd::<usize>(map + 0x48) }) else { return };
    if !is_valid_ptr(entries_table) {
        return;
    }
    let active_slot = unsafe { rd::<u8>(map + 0x2785) }.unwrap_or(0);

    let lock_fn: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_CTRL_MUTEX_LOCK) };
    let unlock_fn: unsafe extern "win64" fn(usize) = unsafe { std::mem::transmute(b + RVA_CTRL_MUTEX_UNLOCK) };
    let get_entry: unsafe extern "win64" fn(usize, u8, u16, u8) -> usize = unsafe { std::mem::transmute(b + RVA_CTRL_GET_ENTRY) };
    let disable_inner: unsafe extern "win64" fn(usize, usize, *const u32, u8) =
        unsafe { std::mem::transmute(b + RVA_CTRL_DISABLE_INNER) };

    let mutex = map + 0x08;
    let reason: u32 = CTRL_DISABLE_ALL_REASON;
    unsafe {
        lock_fn(mutex);
        for &(id, flag) in &resolved[..resolved_len] {
            let entry = get_entry(entries_table, active_slot, id, flag);
            if is_valid_ptr(entry) {
                disable_inner(map, entry, &reason, 0);
            }
        }
        unlock_fn(mutex);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CashAddResult {
    pub before: LiveCashSnapshot,
    pub after_immediate: LiveCashSnapshot,
    pub op_id: u32,
}

pub unsafe fn add_player_cash_locked(amount_usd: u32) -> Option<CashAddResult> {
    let b = base();
    if b == 0 || amount_usd == 0 {
        return None;
    }
    let ped = local_player_ped()?;
    let before = unsafe { snapshot_player_cash_locked()? };
    let Some(_) = (unsafe { item_def_mgr_find_locked(HASH_CURRENCY_CAT) }) else {
        tracing::warn!("intimacy[cash]: g_ItemDefDB lookup failed for HASH_CURRENCY_CAT (0x{HASH_CURRENCY_CAT:08X})");
        return None;
    };
    let inv = unsafe { get_ped_or_local_inventory_locked(ped)? };
    let mut out_op_id: u32 = 0;
    let flag: u8 = 0;
    let add_auto: unsafe extern "win64" fn(usize, *mut u32, u32, i64, u32, *const u8) =
        unsafe { std::mem::transmute(b + RVA_INV_ADD_ITEM_AUTO) };
    unsafe {
        add_auto(inv, &mut out_op_id, HASH_CURRENCY_CAT, amount_usd as i64, INV_GRANT_REASON_DEFAULT, &flag);
        refresh_native_hud_cash_locked();
    }
    let after_immediate = unsafe { snapshot_player_cash_locked() }.unwrap_or(before);
    tracing::info!(
        "intimacy[cash]: AddItemAutoResolve(0x02EC_47E0) inv={inv:#x} +${amount_usd} op_id=0x{out_op_id:08X} Wallet {} -> {} total {} -> {} is_sp={}",
        before.sp_96f2,
        after_immediate.sp_96f2,
        before.total,
        after_immediate.total,
        before.is_sp_inv,
    );
    Some(CashAddResult { before, after_immediate, op_id: out_op_id })
}

pub fn set_native_objective_text(text: &str, duration_ms: u32) -> bool {
    let b = base();
    if b == 0 || text.is_empty() {
        return false;
    }
    let Some(provider) = (unsafe { rd::<usize>(b + RVA_OBJ_PROVIDER_PTR) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let Some(aux_ptr) = (unsafe { rd::<usize>(b + RVA_UIFEED_TYPE4_AUX_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(aux_ptr) {
        return false;
    }
    let Ok(ctext) = std::ffi::CString::new(mod_settings::lang::tr(text).replace('\0', "")) else {
        return false;
    };
    let clamped_ms = duration_ms.clamp(3_000, 120_000);
    unsafe {
        let set_str: unsafe extern "win64" fn(usize, *const i8) = std::mem::transmute(b + RVA_OBJ_SET_STRING);
        let set_cached: unsafe extern "win64" fn(usize, *const i8) = std::mem::transmute(b + RVA_OBJ_SET_CACHED);
        let show_obj: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_OBJ_SHOW);
        set_str(provider, ctext.as_ptr());
        set_cached(provider, ctext.as_ptr());
        show_obj(provider, clamped_ms);
    }
    true
}

pub fn clear_native_objective_text() {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(provider) = (unsafe { rd::<usize>(b + RVA_OBJ_PROVIDER_PTR) }).filter(|&p| is_valid_ptr(p)) else {
        return;
    };
    unsafe {
        let hide_fn: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_OBJ_HIDE);
        let clear_cached_fn: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_OBJ_CLEAR_CACHED);
        hide_fn(provider);
        clear_cached_fn(provider);
    }
}

pub unsafe fn has_current_script_handler_locked() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn() -> usize = unsafe { std::mem::transmute(b + RVA_GET_CURRENT_SCRIPT_HANDLER) };
    is_valid_ptr(unsafe { f() })
}

pub unsafe fn does_anim_dict_exist_locked(dict_hash: u32) -> bool {
    let b = base();
    if b == 0 || dict_hash == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_DOES_ANIM_DICT_EXIST) };
    unsafe { f(dict_hash) != 0 }
}

pub unsafe fn request_anim_dict_locked(dict_hash: u32) {
    let b = base();
    if b == 0 || dict_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return;
    }
    let f: unsafe extern "win64" fn(u32) = unsafe { std::mem::transmute(b + RVA_REQUEST_ANIM_DICT) };
    unsafe { f(dict_hash) };
}

pub unsafe fn has_anim_dict_loaded_locked(dict_hash: u32) -> bool {
    let b = base();
    if b == 0 || dict_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_HAS_ANIM_DICT_LOADED) };
    unsafe { f(dict_hash) != 0 }
}

pub unsafe fn get_anim_clip_locked(dict_hash: u32, clip_hash: u32) -> usize {
    let b = base();
    if b == 0 || dict_hash == 0 || clip_hash == 0 {
        return 0;
    }
    let f: unsafe extern "win64" fn(u32, u32, u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_ANIM_CLIP) };
    unsafe { f(dict_hash, clip_hash, 1) }
}

#[repr(C, align(16))]
struct ScriptedAnimParams {
    raw: [u8; 0x90],
}

pub unsafe fn task_scripted_anim_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
    duration_ms: i32,
    flags1: u64,
    flags2: u64,
    blend_in_sec: f32,
    blend_out_sec: f32,
) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || dict_hash == 0 || clip_hash == 0 {
        return None;
    }
    let clip_ptr = unsafe { get_anim_clip_locked(dict_hash, clip_hash) };
    if !is_valid_ptr(clip_ptr) {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let mut params = ScriptedAnimParams { raw: [0u8; 0x90] };
    unsafe {
        let p = params.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x08) as *mut u32, dict_hash);
        std::ptr::write_unaligned(p.add(0x0C) as *mut u32, clip_hash);
        std::ptr::write_unaligned(p.add(0x10) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x14) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x18) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x1C) as *mut u32, 0u32);
        std::ptr::write_unaligned(p.add(0x20) as *mut f32, blend_in_sec);
        std::ptr::write_unaligned(p.add(0x24) as *mut f32, blend_out_sec);
        std::ptr::write_unaligned(p.add(0x28) as *mut i32, duration_ms);
        std::ptr::write_unaligned(p.add(0x38) as *mut u64, flags1);
        std::ptr::write_unaligned(p.add(0x40) as *mut u64, flags2);
        std::ptr::write_unaligned(p.add(0x50) as *mut f32, blend_out_sec);
    }
    let f: unsafe extern "win64" fn(*const EntityRef16, *const ScriptedAnimParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_SCRIPTED_ANIM) };
    unsafe { f(&ent_ref, &params) };
    Some(clip_ptr)
}

pub unsafe fn clip_initial_mover_pos_locked(clip_ptr: usize) -> Option<Vec3> {
    let b = base();
    if b == 0 || !is_valid_ptr(clip_ptr) {
        return None;
    }
    #[repr(C, align(16))]
    struct Mat34V([f32; 16]);
    let mut out = Mat34V([0.0; 16]);
    let f: unsafe extern "win64" fn(*mut [f32; 16], usize, f32, u8) =
        unsafe { std::mem::transmute(b + RVA_CLIP_GET_INITIAL_TRANSFORM) };
    unsafe { f(&mut out.0, clip_ptr, 0.0, 1) };
    let v = Vec3::new(out.0[12], out.0[13], out.0[14]);
    if v.x.is_finite() && v.y.is_finite() && v.z.is_finite() && v.x.abs() <= 25.0 && v.y.abs() <= 25.0 && v.z.abs() <= 25.0 {
        Some(v)
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
pub unsafe fn task_scripted_anim_at_origin_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
    duration_ms: i32,
    flags1: u64,
    flags2: u64,
    blend_in_sec: f32,
    blend_out_sec: f32,
    origin_pos: Vec3,
    origin_yaw_rad: f32,
) -> Option<usize> {
    let b = base();
    if b == 0
        || !is_valid_ptr(ped)
        || dict_hash == 0
        || clip_hash == 0
        || !origin_pos.x.is_finite()
        || !origin_pos.y.is_finite()
        || !origin_pos.z.is_finite()
        || !origin_yaw_rad.is_finite()
    {
        return None;
    }
    let clip_ptr = unsafe { get_anim_clip_locked(dict_hash, clip_hash) };
    if !is_valid_ptr(clip_ptr) {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let mut params = ScriptedAnimParams { raw: [0u8; 0x90] };
    unsafe {
        let p = params.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x08) as *mut u32, dict_hash);
        std::ptr::write_unaligned(p.add(0x0C) as *mut u32, clip_hash);
        std::ptr::write_unaligned(p.add(0x10) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x14) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x18) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x1C) as *mut u32, 0u32);
        std::ptr::write_unaligned(p.add(0x20) as *mut f32, blend_in_sec);
        std::ptr::write_unaligned(p.add(0x24) as *mut f32, blend_out_sec);
        std::ptr::write_unaligned(p.add(0x28) as *mut i32, duration_ms);
        std::ptr::write_unaligned(p.add(0x38) as *mut u64, flags1);
        std::ptr::write_unaligned(p.add(0x40) as *mut u64, flags2);
        std::ptr::write_unaligned(p.add(0x50) as *mut f32, blend_out_sec);
        std::ptr::write_unaligned(p.add(0x58) as *mut f32, origin_pos.x);
        std::ptr::write_unaligned(p.add(0x5C) as *mut f32, origin_pos.y);
        std::ptr::write_unaligned(p.add(0x60) as *mut f32, origin_pos.z);
        std::ptr::write_unaligned(p.add(0x68) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x6C) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x70) as *mut f32, origin_yaw_rad.to_degrees());
    }
    let f: unsafe extern "win64" fn(*const EntityRef16, *const ScriptedAnimParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_SCRIPTED_ANIM) };
    unsafe { f(&ent_ref, &params) };
    Some(clip_ptr)
}

#[repr(C, align(16))]
struct Align16Vec4([f32; 4]);

pub unsafe fn task_vehicle_drive_to_coord_taxi_locked(
    ped: usize,
    veh: usize,
    dest: Vec3,
    speed_mps: f32,
    driving_mode: i32,
    drive_mode_type: i32,
    slow_range_m: f32,
    stop_range_m: f32,
) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || !is_valid_ptr(veh) || !dest.x.is_finite() || !dest.y.is_finite() || !dest.z.is_finite() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let coord = Align16Vec4([dest.x, dest.y, dest.z, 0.0]);
    let stop_r = stop_range_m.max(1.5);
    let slow_r = slow_range_m.max(stop_r + 2.0);
    let f: unsafe extern "win64" fn(
        *const EntityRef16,
        *const EntityRef16,
        *const Align16Vec4,
        f32,
        i32,
        i32,
        f32,
        f32,
        u8,
        u8,
    ) -> usize = unsafe { std::mem::transmute(b + RVA_TASK_VEH_DRIVE_TO_COORD_TAXI) };
    let task_ptr = unsafe {
        f(&ped_ref, &veh_ref, &coord, speed_mps.clamp(4.0, 35.0), driving_mode, drive_mode_type.clamp(0, 9), slow_r, stop_r, 0, 0)
    };
    task_ptr != 0
}

pub unsafe fn task_vehicle_park_locked(
    ped: usize,
    veh: usize,
    dest: Vec3,
    heading_rad: f32,
    mode: i32,
    radius_deg: f32,
    keep_engine_on: bool,
) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || !is_valid_ptr(veh) || !dest.x.is_finite() || !dest.y.is_finite() || !dest.z.is_finite() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let coord = Align16Vec4([dest.x, dest.y, dest.z, 0.0]);
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, *const Align16Vec4, f32, i32, f32, u8) =
        unsafe { std::mem::transmute(b + RVA_TASK_VEH_PARK) };
    unsafe {
        f(&ped_ref, &veh_ref, &coord, heading_rad, mode, radius_deg.clamp(10.0, 180.0), u8::from(keep_engine_on));
    }
    true
}

pub unsafe fn task_vehicle_drive_wander_locked(ped: usize, veh: usize, speed_mps: f32, driving_mode: i32) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || !is_valid_ptr(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else { return false };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else { return false };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, f32, i32, u8) =
        unsafe { std::mem::transmute(b + RVA_TASK_VEH_WANDER) };
    unsafe {
        f(&ped_ref, &veh_ref, speed_mps.clamp(4.0, 28.0), driving_mode, 0);
    }
    true
}

pub fn ped_gender_debug(ped: usize) -> Option<(u32, u8, Option<u8>)> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mi = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(mi) {
        return None;
    }
    let species = unsafe { rd::<u32>(mi + MI_SPECIES_OFF)? };
    let mi_flags = unsafe { rd::<u8>(mi + MI_GENDER_FLAGS_OFF)? };
    let req_flags = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }.and_then(|handle| {
        let get_req: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_REQ_INFO) };
        let req = unsafe { get_req(handle) };
        if is_valid_ptr(req) { unsafe { rd::<u8>(req + REQ_INFO_GENDER_FLAGS_OFF) } } else { None }
    });
    Some((species, mi_flags, req_flags))
}

pub fn is_ped_male_human(ped: usize) -> bool {
    let Some((species, mi_flags, req_flags)) = ped_gender_debug(ped) else {
        return false;
    };
    if species != 0 && species != PED_SPECIES_HUMAN {
        return false;
    }
    if let Some(rf) = req_flags { (rf & 0x08) != 0 } else { (mi_flags & 0x04) != 0 }
}

pub fn is_ped_female_human(ped: usize) -> bool {
    let Some((species, mi_flags, req_flags)) = ped_gender_debug(ped) else {
        return false;
    };
    if species != 0 && species != PED_SPECIES_HUMAN {
        return false;
    }
    if let Some(rf) = req_flags { (rf & 0x08) == 0 } else { (mi_flags & 0x04) == 0 }
}

pub fn ped_model_key64(ped: usize) -> Option<u64> {
    if !is_ped_live(ped) {
        return None;
    }
    let mi = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(mi) {
        return None;
    }
    let k = unsafe { rd::<u64>(mi + MI_KEY64_OFF)? };
    (k != 0).then_some(k)
}

pub fn get_ped_in_vehicle_seat(veh: usize, seat: i32) -> Option<usize> {
    let b = base();
    let seat_idx = seat.checked_add(1)?;
    if b == 0 || !is_vehicle_live(veh) || !(0..=15).contains(&seat_idx) {
        return None;
    }
    let handle = unsafe { rd::<u32>(veh + ENT_HANDLE_OFF)? };
    let get_mgr: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let seat_mgr = unsafe { get_mgr(handle) };
    if !is_valid_ptr(seat_mgr) {
        return None;
    }
    let get_ped: unsafe extern "win64" fn(usize, u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_PED_IN_SEAT) };
    let ped = unsafe { get_ped(seat_mgr + 0x40, seat_idx as u32) };
    (is_valid_ptr(ped) && is_ped_live(ped)).then_some(ped)
}

pub fn find_vehicle_front_occupants(veh: usize) -> (Option<usize>, Option<usize>) {
    (get_ped_in_vehicle_seat(veh, -1), get_ped_in_vehicle_seat(veh, 0))
}

pub unsafe fn set_ped_into_vehicle_locked(ped: usize, veh: usize, seat: i32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(usize, *const EntityRef16, i32) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_INTO_VEHICLE) };
    unsafe { f(ped, &veh_ref, seat) };
    true
}

pub unsafe fn unlock_vehicle_doors_locked(veh: usize) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(veh + ENT_HANDLE_OFF) }) else {
        return false;
    };
    let get_vc: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let vc = unsafe { get_vc(handle) };
    if !is_valid_ptr(vc) {
        return false;
    }
    let set_lock: unsafe extern "C" fn(usize, u32, u8, u8) = unsafe { std::mem::transmute(b + RVA_SET_VEHICLE_LOCK_STATE) };
    unsafe { set_lock(vc, 1, 1, 0) };
    true
}

pub fn vehicle_door_lock_state(veh: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return None;
    }
    let handle = unsafe { rd::<u32>(veh + ENT_HANDLE_OFF)? };
    let get_vc: unsafe extern "win64" fn(u32) -> usize = unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let vc = unsafe { get_vc(handle) };
    if !is_valid_ptr(vc) {
        return None;
    }
    unsafe { rd::<u32>(vc + 0xF4C) }
}

pub unsafe fn get_script_task_status_locked(ped: usize, script_task_id: u32) -> i32 {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return 7;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return 7;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32) -> i32 =
        unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_TASK_STATUS) };
    unsafe { f(&ped_ref, script_task_id) }
}

pub unsafe fn is_script_task_active_locked(ped: usize, script_task_id: u32) -> bool {
    matches!(unsafe { get_script_task_status_locked(ped, script_task_id) }, 0 | 1)
}

pub unsafe fn task_turn_ped_to_face_entity_locked(ped: usize, target_ent: usize, duration_ms: i32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_valid_ptr(target_ent) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let safe_ms = duration_ms.clamp(500, 120_000);
    let f: unsafe extern "win64" fn(*const EntityRef16, usize, i32) =
        unsafe { std::mem::transmute(b + RVA_TASK_TURN_PED_TO_FACE_ENTITY) };
    unsafe { f(&ped_ref, target_ent, safe_ms) };
    true
}

pub unsafe fn request_named_ptfx_asset_locked(asset_hash: u32) {
    let b = base();
    if b == 0 || asset_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return;
    }
    let f: unsafe extern "win64" fn(u32) = unsafe { std::mem::transmute(b + RVA_REQ_NAMED_PTFX) };
    unsafe { f(asset_hash) };
}

pub unsafe fn has_named_ptfx_asset_loaded_locked(asset_hash: u32) -> bool {
    let b = base();
    if b == 0 || asset_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 = unsafe { std::mem::transmute(b + RVA_HAS_NAMED_PTFX) };
    unsafe { f(asset_hash) != 0 }
}

pub unsafe fn spawn_ptfx_at_coord_locked(asset_hash: u32, effect_hash: u32, pos: Vec3, rot_deg: Vec3, scale: f32) -> bool {
    let b = base();
    if b == 0
        || asset_hash == 0
        || effect_hash == 0
        || !pos.x.is_finite()
        || !pos.y.is_finite()
        || !pos.z.is_finite()
        || !unsafe { has_current_script_handler_locked() }
    {
        return false;
    }
    #[repr(C, align(16))]
    struct Vec4A([f32; 4]);
    let p4 = Vec4A([pos.x, pos.y, pos.z, 0.0]);
    let r4 = Vec4A([rot_deg.x, rot_deg.y, rot_deg.z, 0.0]);
    let use_asset: unsafe extern "win64" fn(u32) = unsafe { std::mem::transmute(b + RVA_USE_PTFX_ASSET) };
    let start_fx: unsafe extern "win64" fn(u32, *const [f32; 4], *const [f32; 4], f32, u8, u8, u8, u32) =
        unsafe { std::mem::transmute(b + RVA_START_PTFX_NL_COORD) };
    unsafe {
        use_asset(asset_hash);
        start_fx(effect_hash, &p4.0, &r4.0, scale, 0, 0, 0, 0);
    }
    true
}

const SCENARIO_BLOCK_FLAGS_STAGE: u32 = 0xD7;
const PED_CONFIG_FLAG_PLAYER_CZ_IGNORE: u32 = 1048;
const CRIME_SUPPRESS_MASK_18: u32 = (1 << 16) | (1 << 18) | (1 << 19) | (1 << 31);
const CRIME_SUPPRESS_MASK_1C: u32 = 1 << 24;

#[derive(Clone, Copy, Debug, Default)]
pub struct SavedPlayerTrespass {
    pub active: bool,
    pub law_cfg: usize,
    pub orig_mask_18: u32,
    pub orig_mask_1c: u32,
}

#[inline]
pub fn is_local_player_entity_id(entity_id: u32) -> bool {
    if entity_id == 0 {
        return false;
    }
    let Some(player) = local_player_ped() else {
        return false;
    };
    unsafe { rd::<u32>(player + 0x9C) == Some(entity_id) }
}

pub fn enable_player_shift_authorization(player_ped: usize, saved: &mut SavedPlayerTrespass) {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(player_ped) {
        return;
    }
    let Some(eid) = (unsafe { rd::<u32>(player_ped + 0x9C) }) else { return };
    unsafe {
        let set_flag: unsafe extern "win64" fn(usize, u32, u8) = std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG);
        set_flag(player_ped, PED_CONFIG_FLAG_PLAYER_CZ_IGNORE, 1);

        let get_comp33: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_COMP_33);
        let comp33 = get_comp33(eid);
        if is_valid_ptr(comp33) {
            if let Some(law_cfg) = rd::<usize>(comp33 + 0x1080).filter(|&p| is_valid_ptr(p)) {
                let cur18 = rd::<u32>(law_cfg + 0x18).unwrap_or(0);
                let cur1c = rd::<u32>(law_cfg + 0x1C).unwrap_or(0);
                if !saved.active || saved.law_cfg != law_cfg {
                    saved.active = true;
                    saved.law_cfg = law_cfg;
                    saved.orig_mask_18 = cur18;
                    saved.orig_mask_1c = cur1c;
                    tracing::info!(
                        "intimacy[club]: enabled shift trespass auth (comp33={comp33:#x}, law_cfg={law_cfg:#x}, orig_18=0x{cur18:08X}, orig_1c=0x{cur1c:08X})"
                    );
                }
                wr::<u32>(law_cfg + 0x18, cur18 | CRIME_SUPPRESS_MASK_18);
                wr::<u32>(law_cfg + 0x1C, cur1c | CRIME_SUPPRESS_MASK_1C);
            }
        }

        let get_w: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_WANTED_COMP);
        let wanted = get_w(eid);
        if is_valid_ptr(wanted) {
            let reset_sub: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_RESET_TRESPASS_SUBTRACKER);
            reset_sub(wanted + 0x5510);
        }
    }
}

pub fn disable_player_shift_authorization(player_ped: usize, saved: &mut SavedPlayerTrespass) {
    let b = base();
    if b == 0 || !speech_api_verified() {
        saved.active = false;
        saved.law_cfg = 0;
        return;
    }
    unsafe {
        if is_ped_live(player_ped) {
            let set_flag: unsafe extern "win64" fn(usize, u32, u8) = std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG);
            set_flag(player_ped, PED_CONFIG_FLAG_PLAYER_CZ_IGNORE, 0);
        }
        if saved.active && is_valid_ptr(saved.law_cfg) {
            let cur18 = rd::<u32>(saved.law_cfg + 0x18).unwrap_or(0);
            let cur1c = rd::<u32>(saved.law_cfg + 0x1C).unwrap_or(0);
            let rest18 = (cur18 & !CRIME_SUPPRESS_MASK_18) | (saved.orig_mask_18 & CRIME_SUPPRESS_MASK_18);
            let rest1c = (cur1c & !CRIME_SUPPRESS_MASK_1C) | (saved.orig_mask_1c & CRIME_SUPPRESS_MASK_1C);
            wr::<u32>(saved.law_cfg + 0x18, rest18);
            wr::<u32>(saved.law_cfg + 0x1C, rest1c);
            tracing::info!(
                "intimacy[club]: restored vanilla trespass bits (law_cfg={:#x}, 18=0x{:08X}, 1c=0x{:08X})",
                saved.law_cfg,
                rest18,
                rest1c
            );
        }
    }
    saved.active = false;
    saved.law_cfg = 0;
}

pub const CLUB_STAGE_VL_WORD1_MASK: u32 = 0x0021_586E;
pub const CLUB_STAGE_VL_WORD2_MASK: u32 = 0x0024_0080;

pub fn clear_player_jump_climb_ped_flags(player_ped: usize) {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(player_ped) {
        return;
    }
    let Some(eid) = (unsafe { rd::<u32>(player_ped + 0x9C) }) else { return };
    unsafe {
        let get_flags: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_FLAGS);
        let flags = get_flags(eid);
        if is_valid_ptr(flags) {
            if let Some(v) = rd::<u8>(flags + 0x51) {
                if (v & 0x80) != 0 {
                    wr::<u8>(flags + 0x51, v & !0x80);
                }
            }
            if let Some(v) = rd::<u8>(flags + 0xDD) {
                if (v & 0x80) != 0 {
                    wr::<u8>(flags + 0xDD, v & !0x80);
                }
            }
            if let Some(v) = rd::<u8>(flags + 0x52) {
                if (v & 0x01) != 0 {
                    wr::<u8>(flags + 0x52, v & !0x01);
                }
            }
            if let Some(v) = rd::<u8>(flags + 0xDE) {
                if (v & 0x01) != 0 {
                    wr::<u8>(flags + 0xDE, v & !0x01);
                }
            }
        }
        let get_intel: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_INTEL_EVENTS);
        let intel = get_intel(eid);
        if is_valid_ptr(intel) {
            if let Some(v) = rd::<u8>(intel + 0x16D) {
                if (v & 0x05) != 0 {
                    wr::<u8>(intel + 0x16D, v & !0x05);
                }
            }
        }
        let get_comp13: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_COMP_13_JUMP_CLIMB);
        let comp13 = get_comp13(eid);
        if is_valid_ptr(comp13) {
            if let Some(v) = rd::<u8>(comp13 + 0x11) {
                if (v & 0x80) != 0 {
                    wr::<u8>(comp13 + 0x11, v & !0x80);
                }
            }
        }
        let get_comp20: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_PED_EVENT_BLOCKING_COMP);
        let comp20 = get_comp20(eid);
        if is_valid_ptr(comp20) {
            if let Some(v) = rd::<u8>(comp20 + 0x12) {
                if (v & 0x04) != 0 {
                    wr::<u8>(comp20 + 0x12, v & !0x04);
                }
            }
        }
        let get_comp33: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_COMP_33);
        let comp33 = get_comp33(eid);
        if is_valid_ptr(comp33) {
            if let Some(vl) = rd::<usize>(comp33 + 0x1080).filter(|&p| is_valid_ptr(p)) {
                let w1 = rd::<u32>(vl + 0x1C).unwrap_or(0);
                let w2 = rd::<u32>(vl + 0x20).unwrap_or(0);
                if (w1 & CLUB_STAGE_VL_WORD1_MASK) != 0 {
                    wr::<u32>(vl + 0x1C, w1 & !CLUB_STAGE_VL_WORD1_MASK);
                }
                if (w2 & CLUB_STAGE_VL_WORD2_MASK) != 0 {
                    wr::<u32>(vl + 0x20, w2 & !CLUB_STAGE_VL_WORD2_MASK);
                }
                if let Some(b101) = rd::<u8>(vl + 0x101) {
                    if (b101 & 0x80) != 0 {
                        wr::<u8>(vl + 0x101, b101 & !0x80);
                    }
                }
            }
        }
    }
}

pub fn ped_cz_staff_roster_hash_native(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return None;
    }
    let eid = unsafe { rd::<u32>(ped + 0x9C) }?;
    unsafe {
        let is_roster: unsafe extern "win64" fn(usize, u32) -> u8 = std::mem::transmute(b + RVA_IS_PED_IN_CZ_ROSTER);
        let get_3b: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(b + RVA_GET_COMP_3B_PED_CZ);
        let comp_3b = get_3b(eid);
        if is_valid_ptr(comp_3b) {
            let staff_cz = rd::<u32>(comp_3b + 0x108).unwrap_or(0);
            if staff_cz != 0 && is_roster(ped, staff_cz) != 0 {
                return Some(staff_cz);
            }
        }
        let get_cz: unsafe extern "win64" fn(usize) -> u32 = std::mem::transmute(b + RVA_GET_PED_CZ_HASH);
        let vol_cz = get_cz(ped);
        if vol_cz != 0 && is_roster(ped, vol_cz) != 0 {
            return Some(vol_cz);
        }
    }
    None
}

pub fn clear_cz_group_alert_native(cz_hash: u32) {
    let b = base();
    if b == 0 || !speech_api_verified() || cz_hash == 0 {
        return;
    }
    unsafe {
        let set_alert: unsafe extern "win64" fn(u32, u8) = std::mem::transmute(b + RVA_SET_CZ_GROUP_ALERTED);
        set_alert(cz_hash, 0);
    }
}

pub fn dismiss_ambient_ped_native(ped: usize) -> bool {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return false;
    }
    unsafe {
        let stop_speech: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_STOP_CURRENT_PLAYING_SPEECH);
        stop_speech(ped);
        let destroy_ped: unsafe extern "win64" fn(usize) -> u8 = std::mem::transmute(b + RVA_SAFE_DESTROY_PED_CORE);
        destroy_ped(ped) != 0
    }
}

pub fn add_scenario_blocking_area_native(min: Vec3, max: Vec3) -> i32 {
    let b = base();
    if b == 0
        || !speech_api_verified()
        || !min.x.is_finite()
        || !min.y.is_finite()
        || !min.z.is_finite()
        || !max.x.is_finite()
        || !max.y.is_finite()
        || !max.z.is_finite()
    {
        return -1;
    }
    #[repr(C, align(16))]
    struct Vec4A([f32; 4]);
    let lo = Vec4A([min.x.min(max.x), min.y.min(max.y), min.z.min(max.z), 0.0]);
    let hi = Vec4A([min.x.max(max.x), min.y.max(max.y), min.z.max(max.z), 0.0]);
    let flags = SCENARIO_BLOCK_FLAGS_STAGE;
    unsafe {
        let add_area: unsafe extern "win64" fn(*const Vec4A, *const Vec4A, *const u32) -> i32 =
            std::mem::transmute(b + RVA_ADD_SCENARIO_BLOCKING_AABB);
        add_area(&lo, &hi, &flags)
    }
}

pub fn remove_scenario_blocking_area_native(handle: i32) {
    let b = base();
    if b == 0 || !speech_api_verified() || handle < 0 {
        return;
    }
    unsafe {
        let remove_area: unsafe extern "win64" fn(i32) = std::mem::transmute(b + RVA_REMOVE_SCENARIO_BLOCKING_AREA);
        remove_area(handle);
    }
}

const RVA_SET_PAD_SHAKE: usize = 0x04BD_F010;
const ENTRY_SET_PAD_SHAKE: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x41, 0x81, 0xF8, 0x00];
static PAD_SHAKE_VERIFIED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_pad_shake(pad_idx: i32, duration_ms: i32, intensity: i32) {
    let b = base();
    if b == 0 || intensity <= 0 {
        return;
    }
    let state = PAD_SHAKE_VERIFIED.load(Ordering::Acquire);
    let ok = if state != 0 {
        state == 2
    } else {
        let matched = unsafe {
            let ptr = (b + RVA_SET_PAD_SHAKE) as *const u8;
            is_valid_ptr(ptr as usize) && std::slice::from_raw_parts(ptr, ENTRY_SET_PAD_SHAKE.len()) == ENTRY_SET_PAD_SHAKE
        };
        PAD_SHAKE_VERIFIED.store(if matched { 2 } else { 1 }, Ordering::Release);
        matched
    };
    if !ok {
        return;
    }
    let f: unsafe extern "win64" fn(i32, i32, i32) = unsafe { std::mem::transmute(b + RVA_SET_PAD_SHAKE) };
    unsafe { f(pad_idx, duration_ms.clamp(10, 500), intensity.clamp(0, 255)) };
}
