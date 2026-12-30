use std::cell::Cell;
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use bbc_runtime::clock::ms;
use bbc_runtime::detour::{self, is_function};
use bbc_runtime::hash::{joaat, joaat_exact};
use bbc_runtime::memory::{is_pointer, read};
use bbc_runtime::sdk;

const RVA_UI_ITEM_CREATOR_FULL_REFRESH: usize = 0x0100_C570;
const ENTRY_UI_ITEM_CREATOR_FULL_REFRESH: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x4C, 0x8D, 0x74, 0x24, 0x28];
const RVA_UI_DATAMODEL_PATH_CANONICALIZE: usize = 0x0191_1CB0;
const ENTRY_UI_DATAMODEL_PATH_CANONICALIZE: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00];
const RVA_UI_SCRIPT_EVENT_PUSH: usize = 0x01B9_6760;
const ENTRY_UI_SCRIPT_EVENT_PUSH: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x78, 0x01, 0x00, 0x00];
const RVA_UI_DATAMODEL_PUSH_PROP: usize = 0x0100_AE30;
const ENTRY_UI_DATAMODEL_PUSH_PROP: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x50];

const RVA_UI_ITEM_CREATOR_CREATE_ITEM: usize = 0x0199_8390;
const ENTRY_UI_ITEM_CREATOR_CREATE_ITEM: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x41, 0x8A, 0x58, 0x28];
const RVA_UI_GET_CONTAINER_IFACE_ID: usize = 0x0066_A3D0;
const ENTRY_UI_GET_CONTAINER_IFACE_ID: &[u8] = &[0x8B, 0x05, 0x12, 0xA7, 0x30, 0x06, 0x89, 0x01, 0xC3];
const RVA_UI_PATH_DATA_CONTEXT_VTABLE: usize = 0x0631_8D70;
const RVA_PAR_REGISTER_STATIC: usize = 0x00C8_84B0;
const ENTRY_PAR_REGISTER_STATIC: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCB];
const RVA_CREATE_PAR_DATAMODEL_NODE: usize = 0x014E_7310;
const ENTRY_CREATE_PAR_DATAMODEL_NODE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28];
const RVA_PAR_DATAMODEL_BIND: usize = 0x01B1_8240;
const ENTRY_PAR_DATAMODEL_BIND: &[u8] = &[0x48, 0x89, 0x91, 0xB8, 0x04, 0x00, 0x00, 0x4C, 0x89, 0x81, 0xC0, 0x04, 0x00, 0x00];
const RVA_UI_DATAMODEL_REGISTER_ROOT: usize = 0x01B1_8260;
const ENTRY_UI_DATAMODEL_REGISTER_ROOT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48, 0x83, 0x3A, 0x00];
const RVA_UI_DATAMODEL_BUILD_PATH: usize = 0x0038_77D0;
const ENTRY_UI_DATAMODEL_BUILD_PATH: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xD7, 0x48, 0x89, 0xCE];
const RVA_UI_DATAMODEL_NOTIFY_PROP: usize = 0x0078_7A70;
const ENTRY_UI_DATAMODEL_NOTIFY_PROP: &[u8] =
    &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x80, 0xB9, 0x10, 0x2B, 0x08, 0x00, 0x01];
const RVA_CPAR_DATAMODEL_PROP_VTABLE: usize = 0x061A_B1B0;
const RVA_REQUEST_UIAPP_TRANSITION: usize = 0x044D_0A50;
const ENTRY_REQUEST_UIAPP_TRANSITION: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x89, 0xD6, 0x89, 0xCF];
const RVA_UI_DATAMODEL_MGR_PTR: usize = 0x09E2_4DA8;
const RVA_PAR_MANAGER_PTR: usize = 0x0ABC_D240;
const RVA_PAR_ATTR_BINDING_RW: usize = 0x0686_4BD0;
const RVA_PAR_ATTR_BINDING_RW_VTABLE: usize = 0x061B_5A60;
const RVA_UIAPP_MGR_PTR: usize = 0x0999_ABD8;

const CELLPHONE_APP_HASH: u32 = 0xC44A_10D7;
const CHANNEL_CELLPHONE_CI: u32 = 0xC44A_10D7;
const CHANNEL_CELLPHONE_CS: u32 = 0xF8B7_61CE;

const HASH_UI_HOMESCREEN_APP: u32 = 0x5AF9_E133;
const HASH_HOMESCREEN_DYNAMIC_APP_LIST: u32 = 0x5BB4_C195;
const HASH_FOCUSED_APP_LABEL: u32 = 0xD1DD_B326;
const HASH_SHOW_APP_NAME: u32 = 0xFC9C_5015;
const HASH_CELLPHONE_APP_ID: u32 = 0x6F05_0917;
const HASH_APP_TILED_TEX_ID: u32 = 0xB650_AEA9;
const HASH_IS_APP_ENABLED: u32 = 0xEA35_08CA;
const HASH_NOTIFICATION_VISIBLE: u32 = 0xF43E_B017;
const HASH_TRIGGER_PULSE_ANIM: u32 = 0x5FEF_3696;

const HASH_UI_CUSTOM_RADIO: u32 = joaat_exact("UiCustomRadio");
const HASH_PLAYER_TILED_TEX_ID: u32 = joaat_exact("_playerTiledTextureId");
const HASH_PLAYER_TXD: u32 = joaat_exact("_playerTextureDictionary");
const HASH_PLAYER_TXN: u32 = joaat_exact("_playerTextureName");
const HASH_VOLUME_HINT: u32 = joaat_exact("_volumeHintLabel");

const HASH_ROOT: u32 = joaat_exact("CustomRadioPhoneRoot");
const HASH_STRUCT_HOME_TILE: u32 = joaat_exact("CustomRadioPhoneHomeTile");
const HASH_STRUCT_HOME_BANNER: u32 = joaat_exact("CustomRadioPhoneHomeBanner");
const HASH_STRUCT_PLAYER: u32 = joaat_exact("CustomRadioPhonePlayer");
const HASH_FIELD_HOME_TILE: u32 = joaat_exact("_homeTile");
const HASH_FIELD_PLAYER: u32 = joaat_exact("_player");

const APP_ID: u32 = joaat_exact("customradio");

const EV_TYPE_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EV_TYPE_ITEM_SELECTED: u32 = 0xB841_988C;
const EV_LAUNCH_FOCUSED_CI: u32 = 0xE15D_E0A1;
const EV_LAUNCH_FOCUSED_CS: u32 = 0x9C7D_AD63;
const EV_ACCEPT_CI: u32 = 0x5DAF_DC72;
const EV_ACCEPT_CS: u32 = 0xA67A_ED64;
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;
const TRANS_EXIT_APP: u32 = 0xF3D4_D121;
const TRANS_TO_HOST_APP: u32 = joaat_exact("to_app_weather");
const EV_PLAYER: [&str; 4] = ["CR_PLAY", "CR_TRACK", "CR_STATION", "CR_VOLUME"];

const TEX_APP_ICON: u64 = 0x7B83_E249_10C3_369E;
const TEX_STATION_LOGO: u64 = 0xA9F0_C7E3_951A_62E2;

const TXT_APP_NAME: u32 = 0xBEBE_7000;
const TXT_VOLUME_HINT: [u32; 2] = [0xBEBE_7040, 0xBEBE_7041];
const HINT_LABELS: [(&str, crate::lang::Text); 4] = [
    ("cradio_hint_play", crate::lang::Text::HintPlayPause),
    ("cradio_hint_track", crate::lang::Text::HintTrack),
    ("cradio_hint_station", crate::lang::Text::HintStation),
    ("cradio_hint_back", crate::lang::Text::HintExit),
];

const PAR_TYPE_BOOL: u8 = 0x00;
const PAR_TYPE_INT32: u8 = 0x05;
const PAR_TYPE_STRING: u8 = 0x0B;
const PAR_TYPE_STRUCT: u8 = 0x0C;
const PAR_STR_SUBTYPE_HASH32: u8 = 0x07;
const PAR_STR_SUBTYPE_HASH64: u8 = 0x0E;

static ORIG_FULL_REFRESH: AtomicUsize = AtomicUsize::new(0);
static ORIG_PATH_CANONICALIZE: AtomicUsize = AtomicUsize::new(0);
static ORIG_EVENT_PUSH: AtomicUsize = AtomicUsize::new(0);
static ORIG_PUSH_PROP: AtomicUsize = AtomicUsize::new(0);

static BASE: AtomicUsize = AtomicUsize::new(0);
static HOOKED: AtomicBool = AtomicBool::new(false);
static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);
static REG_FAILED_LOGGED: AtomicBool = AtomicBool::new(false);
static BANNER_READY: AtomicBool = AtomicBool::new(false);
static PAIR_LABEL_SUB: AtomicU32 = AtomicU32::new(0);
static PAIR_SHOW_SUB: AtomicU32 = AtomicU32::new(0);
static TILE_FOCUSED: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
static CLOSED_AT: AtomicU64 = AtomicU64::new(0);
static LOGGED: AtomicU32 = AtomicU32::new(0);
static SHOWN_SIG: AtomicU64 = AtomicU64::new(0);
static ART_SLOT: AtomicUsize = AtomicUsize::new(0);
static FORCE_REFRESH: AtomicBool = AtomicBool::new(false);
static SHOWN_VOL: AtomicU32 = AtomicU32::new(u32::MAX);
static VOL_SLOT: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static IN_REFRESH: Cell<bool> = const { Cell::new(false) };
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberSimpleData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    init_value: f64,
}

impl ParMemberSimpleData {
    const fn new(name_hash: u32, par_type: u8, init_value: f64) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type,
            par_subtype: 0,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            init_value,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStringData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    max_len: u32,
}

impl ParMemberStringData {
    const fn new(name_hash: u32, par_subtype: u8, extra_flags: u16) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRING,
            par_subtype,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags,
            max_len: 0,
        }
    }
    const fn hash32(name_hash: u32) -> Self {
        Self::new(name_hash, PAR_STR_SUBTYPE_HASH32, 0)
    }
    const fn hash64(name_hash: u32) -> Self {
        Self::new(name_hash, PAR_STR_SUBTYPE_HASH64, 0x0002)
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStructData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    structure_ptr: u64,
    _reserved: [u8; 20],
}

impl ParMemberStructData {
    const fn embedded(name_hash: u32) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRUCT,
            par_subtype: 0,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            structure_ptr: 0,
            _reserved: [0u8; 20],
        }
    }
}

#[repr(C, packed)]
struct ParStructureStaticData<const N: usize> {
    par_struct: usize,
    blob_ptr: usize,
    struct_name_hash: u32,
    struct_size: u32,
    flags: u16,
    member_offsets: [u32; N],
}

#[repr(C, align(8))]
struct UiDataModelPathBuf {
    span_ptr: usize,
    span_len: usize,
    hashes: [u32; 48],
    count: i32,
    _pad: i32,
}

impl UiDataModelPathBuf {
    fn new(hs: &[u32]) -> Self {
        let mut hashes = [0u32; 48];
        hashes[..hs.len()].copy_from_slice(hs);
        Self { span_ptr: 0, span_len: hs.len(), hashes, count: hs.len() as i32, _pad: 0 }
    }
    fn fix_span_ptr(&mut self) {
        self.span_ptr = self.hashes.as_ptr() as usize;
    }
}

#[repr(C, align(8))]
struct PathDataContext {
    vtable: usize,
    refcount: u32,
    _pad: u32,
    path: UiDataModelPathBuf,
}

#[repr(C, align(8))]
struct UiItemDesc {
    _unused: [usize; 3],
    data_context: usize,
    template_hash: u32,
    _pad: u32,
    is_selected: u8,
    _pad2: [u8; 7],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SharedPtr16 {
    ptr: usize,
    ctrl: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct UiScriptEvent {
    event_hash: u32,
    int_param: i32,
    hash_param: u32,
    _pad0: u32,
    data_context_handle: u32,
    _pad1: u32,
}

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    fn get(&self) -> *mut T {
        self.0.get()
    }
}

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct HomeTileData {
    cellphone_app_id: u32,
    is_app_enabled: i32,
    app_tiled_tex_id: u64,
    notification_visible: u8,
    trigger_pulse_anim: u8,
    _pad: [u8; 6],
}

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct HomeBannerData {
    focused_app_label: u32,
    show_app_name: u8,
    _pad: [u8; 3],
}

#[repr(C, align(8))]
struct CParDataModelPropStub {
    vtable: usize,
    _pad0: [u8; 0xF0],
    par_member: usize,
    data_ptr: usize,
    _pad1: [u8; 0x20],
}

impl CParDataModelPropStub {
    const fn zeroed() -> Self {
        Self { vtable: 0, _pad0: [0u8; 0xF0], par_member: 0, data_ptr: 0, _pad1: [0u8; 0x20] }
    }
}

#[repr(C, align(8))]
struct PlayerData {
    tiled_tex_id: u64,
    txd: u64,
    txn: u32,
    volume_hint: u32,
}

#[repr(C, align(8))]
struct RootData {
    home_tile: HomeTileData,
    player: PlayerData,
}

#[repr(C, packed)]
struct HomeTileBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 5],
    m_app_id: ParMemberStringData,
    m_tex_id: ParMemberStringData,
    m_enabled: ParMemberSimpleData,
    m_notif: ParMemberSimpleData,
    m_pulse: ParMemberSimpleData,
}

impl HomeTileBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 5,
            rel_offsets: [
                core::mem::offset_of!(Self, m_app_id) as u16,
                core::mem::offset_of!(Self, m_tex_id) as u16,
                core::mem::offset_of!(Self, m_enabled) as u16,
                core::mem::offset_of!(Self, m_notif) as u16,
                core::mem::offset_of!(Self, m_pulse) as u16,
            ],
            m_app_id: ParMemberStringData::hash32(HASH_CELLPHONE_APP_ID),
            m_tex_id: ParMemberStringData::hash64(HASH_APP_TILED_TEX_ID),
            m_enabled: ParMemberSimpleData::new(HASH_IS_APP_ENABLED, PAR_TYPE_INT32, 1.0),
            m_notif: ParMemberSimpleData::new(HASH_NOTIFICATION_VISIBLE, PAR_TYPE_BOOL, 0.0),
            m_pulse: ParMemberSimpleData::new(HASH_TRIGGER_PULSE_ANIM, PAR_TYPE_BOOL, 0.0),
        }
    }
}

#[repr(C, packed)]
struct HomeBannerBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 2],
    m_focused_label: ParMemberStringData,
    m_show_app_name: ParMemberSimpleData,
}

impl HomeBannerBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 2,
            rel_offsets: [
                core::mem::offset_of!(Self, m_focused_label) as u16,
                core::mem::offset_of!(Self, m_show_app_name) as u16,
            ],
            m_focused_label: ParMemberStringData::hash32(HASH_FOCUSED_APP_LABEL),
            m_show_app_name: ParMemberSimpleData::new(HASH_SHOW_APP_NAME, PAR_TYPE_BOOL, 1.0),
        }
    }
}

#[repr(C, packed)]
struct PlayerBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 4],
    m_tex: ParMemberStringData,
    m_txd: ParMemberStringData,
    m_txn: ParMemberStringData,
    m_volume_hint: ParMemberStringData,
}

impl PlayerBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 4,
            rel_offsets: [
                core::mem::offset_of!(Self, m_tex) as u16,
                core::mem::offset_of!(Self, m_txd) as u16,
                core::mem::offset_of!(Self, m_txn) as u16,
                core::mem::offset_of!(Self, m_volume_hint) as u16,
            ],
            m_tex: ParMemberStringData::hash64(HASH_PLAYER_TILED_TEX_ID),
            m_txd: ParMemberStringData::hash64(HASH_PLAYER_TXD),
            m_txn: ParMemberStringData::hash32(HASH_PLAYER_TXN),
            m_volume_hint: ParMemberStringData::hash32(HASH_VOLUME_HINT),
        }
    }
}

#[repr(C, packed)]
struct RootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 2],
    m_home_tile: ParMemberStructData,
    m_player: ParMemberStructData,
}

impl RootBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 2,
            rel_offsets: [core::mem::offset_of!(Self, m_home_tile) as u16, core::mem::offset_of!(Self, m_player) as u16],
            m_home_tile: ParMemberStructData::embedded(HASH_FIELD_HOME_TILE),
            m_player: ParMemberStructData::embedded(HASH_FIELD_PLAYER),
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<ParMemberSimpleData>() == 44);
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
    assert!(core::mem::size_of::<CParDataModelPropStub>() == 0x128);
    assert!(core::mem::offset_of!(CParDataModelPropStub, par_member) == 0xF8);
    assert!(core::mem::offset_of!(CParDataModelPropStub, data_ptr) == 0x100);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, hashes) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, count) == 0xD0);
    assert!(core::mem::offset_of!(PathDataContext, path) == 0x10);
    assert!(core::mem::offset_of!(UiItemDesc, data_context) == 0x18);
    assert!(core::mem::offset_of!(UiItemDesc, template_hash) == 0x20);
};

static ROOT_DATA: SyncCell<RootData> = SyncCell::new(RootData {
    home_tile: HomeTileData {
        cellphone_app_id: APP_ID,
        is_app_enabled: 1,
        app_tiled_tex_id: TEX_APP_ICON,
        notification_visible: 0,
        trigger_pulse_anim: 0,
        _pad: [0; 6],
    },
    player: PlayerData { tiled_tex_id: TEX_STATION_LOGO, txd: 0, txn: 0, volume_hint: TXT_VOLUME_HINT[0] },
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

static HOME_BANNER_DATA: SyncCell<HomeBannerData> =
    SyncCell::new(HomeBannerData { focused_app_label: TXT_APP_NAME, show_app_name: 1, _pad: [0; 3] });
static BANNER_LABEL_PROP: SyncCell<CParDataModelPropStub> = SyncCell::new(CParDataModelPropStub::zeroed());
static BANNER_SHOW_PROP: SyncCell<CParDataModelPropStub> = SyncCell::new(CParDataModelPropStub::zeroed());

static HOME_TILE_BLOB: SyncCell<HomeTileBlob> = SyncCell::new(HomeTileBlob::new());
static HOME_BANNER_BLOB: SyncCell<HomeBannerBlob> = SyncCell::new(HomeBannerBlob::new());
static PLAYER_BLOB: SyncCell<PlayerBlob> = SyncCell::new(PlayerBlob::new());
static ROOT_BLOB: SyncCell<RootBlob> = SyncCell::new(RootBlob::new());

static HOME_TILE_STATIC: SyncCell<ParStructureStaticData<5>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_HOME_TILE,
    struct_size: core::mem::size_of::<HomeTileData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(HomeTileData, cellphone_app_id) as u32,
        core::mem::offset_of!(HomeTileData, app_tiled_tex_id) as u32,
        core::mem::offset_of!(HomeTileData, is_app_enabled) as u32,
        core::mem::offset_of!(HomeTileData, notification_visible) as u32,
        core::mem::offset_of!(HomeTileData, trigger_pulse_anim) as u32,
    ],
});

static HOME_BANNER_STATIC: SyncCell<ParStructureStaticData<2>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_HOME_BANNER,
    struct_size: core::mem::size_of::<HomeBannerData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(HomeBannerData, focused_app_label) as u32,
        core::mem::offset_of!(HomeBannerData, show_app_name) as u32,
    ],
});

static PLAYER_STATIC: SyncCell<ParStructureStaticData<4>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_PLAYER,
    struct_size: core::mem::size_of::<PlayerData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(PlayerData, tiled_tex_id) as u32,
        core::mem::offset_of!(PlayerData, txd) as u32,
        core::mem::offset_of!(PlayerData, txn) as u32,
        core::mem::offset_of!(PlayerData, volume_hint) as u32,
    ],
});

static ROOT_STATIC: SyncCell<ParStructureStaticData<2>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT,
    struct_size: core::mem::size_of::<RootData>() as u32,
    flags: 0x0180,
    member_offsets: [core::mem::offset_of!(RootData, home_tile) as u32, core::mem::offset_of!(RootData, player) as u32],
});

fn is_cellphone_active(b: usize) -> bool {
    let Some(mgr) = read::<usize>(b + RVA_UIAPP_MGR_PTR).filter(|&p| is_pointer(p)) else {
        return false;
    };
    let Some(entries) = read::<usize>(mgr + 0x20).filter(|&p| is_pointer(p)) else {
        return false;
    };
    let count = read::<u16>(mgr + 0x28).unwrap_or(0).min(64) as usize;
    for i in 0..count {
        if read::<u32>(entries + i * 16) == Some(CELLPHONE_APP_HASH)
            && let Some(app) = read::<usize>(entries + i * 16 + 8).filter(|&p| is_pointer(p))
        {
            return read::<u8>(app + 0x3A) == Some(2);
        }
    }
    false
}

fn request_cellphone_transition(b: usize, trans_hash: u32) -> bool {
    let f: unsafe extern "win64" fn(u32, u32) -> u8 = unsafe { core::mem::transmute(b + RVA_REQUEST_UIAPP_TRANSITION) };
    unsafe { f(CELLPHONE_APP_HASH, trans_hash) != 0 }
}

fn ui_datamodel_mgr(b: usize) -> Option<usize> {
    let mgr = read::<usize>(b + RVA_UI_DATAMODEL_MGR_PTR)?;
    (is_pointer(mgr) && read::<u8>(mgr + 0x82B10) == Some(1)).then_some(mgr)
}

fn notify_property(b: usize, path: &[u32]) {
    let Some(ui_mgr) = ui_datamodel_mgr(b) else { return };
    let mut pair = [0u32; 2];
    unsafe {
        let build_path: unsafe extern "win64" fn(*mut [u32; 2], *const u32, usize) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_BUILD_PATH);
        build_path(&mut pair, path.as_ptr(), path.len());
        let notify: unsafe extern "win64" fn(usize, *const [u32; 2]) = core::mem::transmute(b + RVA_UI_DATAMODEL_NOTIFY_PROP);
        notify(ui_mgr, &pair);
    }
}

fn refresh_banner(b: usize) {
    notify_property(b, &[HASH_UI_HOMESCREEN_APP, HASH_SHOW_APP_NAME]);
    notify_property(b, &[HASH_UI_HOMESCREEN_APP, HASH_FOCUSED_APP_LABEL]);
}

unsafe fn read_node_path(node: usize) -> Option<(u32, u32, i32)> {
    if !is_pointer(node) {
        return None;
    }
    let vt = read::<usize>(node).filter(|&p| is_pointer(p))?;
    let get_path = read::<usize>(vt + 0x80).filter(|&p| is_pointer(p))?;
    let mut buf = UiDataModelPathBuf::new(&[]);
    let f: unsafe extern "win64" fn(usize, *mut UiDataModelPathBuf) = unsafe { core::mem::transmute(get_path) };
    unsafe { f(node, &mut buf) };
    match buf.count {
        c if c >= 2 => Some((buf.hashes[0], buf.hashes[1], c)),
        1 => Some((buf.hashes[0], 0, 1)),
        _ => None,
    }
}

unsafe fn query_target_container(b: usize, target_ui_obj: usize) -> Option<usize> {
    if !is_pointer(target_ui_obj) {
        return None;
    }
    let mut iface_id = 0u32;
    let get_iface: unsafe extern "win64" fn(*mut u32) = unsafe { core::mem::transmute(b + RVA_UI_GET_CONTAINER_IFACE_ID) };
    unsafe { get_iface(&mut iface_id) };
    let vt = read::<usize>(target_ui_obj).filter(|&p| is_pointer(p))?;
    let qi = read::<usize>(vt + 8).filter(|&p| is_pointer(p))?;
    let qi_fn: unsafe extern "win64" fn(usize, *const u32) -> usize = unsafe { core::mem::transmute(qi) };
    let container = unsafe { qi_fn(target_ui_obj, &iface_id) };
    is_pointer(container).then_some(container)
}

fn is_player_event(h: u32) -> bool {
    EV_PLAYER.iter().any(|n| joaat_exact(n) == h || joaat(n) == h)
}

fn is_exit(h: u32) -> bool {
    matches!(h, EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS)
}

fn set_app_name_label() {
    sdk::set_dynamic_label(TXT_APP_NAME, Some(crate::lang::t(crate::lang::Text::AppName)));
}

fn set_hint_labels(on: bool) {
    for (key, label) in HINT_LABELS {
        let text = on.then(|| crate::lang::t(label));
        sdk::set_dynamic_label(joaat_exact(key), text);
        sdk::set_dynamic_label(joaat_exact(&key.to_ascii_uppercase()), text);
    }
    SHOWN_VOL.store(u32::MAX, Ordering::Release);
    if on {
        refresh_volume_hint();
    }
}

fn refresh_volume_hint() {
    let pct = crate::radio::current_volume_pct() as u32;
    if SHOWN_VOL.swap(pct, Ordering::AcqRel) == pct {
        return;
    }
    let text = format!("{} ({pct}%)", crate::lang::t(crate::lang::Text::Volume));
    let slot = VOL_SLOT.fetch_xor(1, Ordering::AcqRel) as usize ^ 1;
    sdk::set_dynamic_label(TXT_VOLUME_HINT[slot], Some(&text));
    unsafe { (*ROOT_DATA.get()).player.volume_hint = TXT_VOLUME_HINT[slot] };
    let b = BASE.load(Ordering::Acquire);
    if b != 0 && REGISTERED.load(Ordering::Acquire) {
        notify_property(b, &[HASH_ROOT, HASH_FIELD_PLAYER, HASH_VOLUME_HINT]);
    }
}

fn shown_signature() -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::radio::active_station().hash(&mut h);
    let np = crate::radio::active_now_playing();
    if let Some(np) = &np {
        np.title.hash(&mut h);
        np.artist.hash(&mut h);
        np.playing.hash(&mut h);
    }
    crate::spotify_smtc::album_art_key().hash(&mut h);
    crate::spotify_smtc::album_art_cover().is_some().hash(&mut h);
    let (_, pos, dur) = crate::radio::active_timing_ms();
    if np.is_some_and(|np| np.playing) {
        (pos / 1000).hash(&mut h);
    }
    dur.hash(&mut h);
    crate::radio::current_volume_pct().hash(&mut h);
    crate::lang::language_hash().hash(&mut h);
    h.finish() | 1
}

pub fn shown_key() -> u64 {
    shown_signature()
}

fn refresh_tile_icon() {
    if crate::icons::icons_ready() {
        unsafe { (*ROOT_DATA.get()).home_tile.app_tiled_tex_id = crate::icons::CUSTOM_ICON_ID };
    }
}

fn update_player_image() {
    if !crate::icons::icons_ready() {
        return;
    }
    let slot = ART_SLOT.fetch_add(1, Ordering::AcqRel).wrapping_add(1) % crate::icons::PLAYER_ART_IDS.len();
    unsafe { (*ROOT_DATA.get()).player.tiled_tex_id = crate::icons::PLAYER_ART_IDS[slot] };
}

pub fn player_open() -> bool {
    OPEN.load(Ordering::Acquire)
}

pub fn note_input() {
    FORCE_REFRESH.store(true, Ordering::Release);
}

pub fn tick() {
    let b = BASE.load(Ordering::Acquire);
    if b == 0 || !REGISTERED.load(Ordering::Acquire) || !OPEN.load(Ordering::Acquire) {
        return;
    }
    refresh_volume_hint();
    let sig = shown_signature();
    let forced = FORCE_REFRESH.swap(false, Ordering::AcqRel);
    if sig != SHOWN_SIG.swap(sig, Ordering::AcqRel) || forced {
        update_player_image();
        notify_property(b, &[HASH_ROOT, HASH_FIELD_PLAYER, HASH_PLAYER_TILED_TEX_ID]);
    }
}

fn open_app(b: usize) -> bool {
    TILE_FOCUSED.store(false, Ordering::Release);
    SHOWN_SIG.store(0, Ordering::Release);
    refresh_tile_icon();
    update_player_image();
    set_hint_labels(true);
    OPEN.store(true, Ordering::Release);
    crate::phone_screen::arm();
    let ok = request_cellphone_transition(b, TRANS_TO_HOST_APP);
    tracing::info!("custom-radio phone: Radio player opened (to_app_weather ok={ok})");
    if !ok {
        close_app();
    }
    ok
}

fn close_app() {
    crate::phone_screen::disarm();
    TILE_FOCUSED.store(false, Ordering::Release);
    if OPEN.swap(false, Ordering::AcqRel) {
        CLOSED_AT.store(ms(), Ordering::Release);
        set_hint_labels(false);
        tracing::info!("custom-radio phone: Radio app closed");
    }
}

unsafe fn register_par_structure<const N: usize>(
    b: usize,
    static_data: *mut ParStructureStaticData<N>,
    blob_ptr: *mut u8,
    rw_attr_ptr: usize,
) -> Option<usize> {
    unsafe {
        let count = core::ptr::read_unaligned(blob_ptr.add(1) as *const u16) as usize;
        for i in 0..count {
            let rel_off = core::ptr::read_unaligned(blob_ptr.add(3 + i * 2) as *const u16) as usize;
            core::ptr::write_unaligned(blob_ptr.add(rel_off) as *mut u64, rw_attr_ptr as u64);
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*static_data).blob_ptr), blob_ptr as usize);
        let register_static: unsafe extern "win64" fn(usize, usize) -> usize = core::mem::transmute(b + RVA_PAR_REGISTER_STATIC);
        let ps = register_static(static_data as usize, 0);
        is_pointer(ps).then_some(ps)
    }
}

unsafe fn bind_and_register_root(b: usize, ui_mgr: usize, par_struct: usize) -> bool {
    unsafe {
        let create_node: unsafe extern "win64" fn(*mut SharedPtr16, *const u32) =
            core::mem::transmute(b + RVA_CREATE_PAR_DATAMODEL_NODE);
        let mut sp = SharedPtr16::default();
        let root_hash = HASH_ROOT;
        create_node(&mut sp, &root_hash);
        if !is_pointer(sp.ptr) || !is_pointer(sp.ctrl) {
            return false;
        }
        let bind: unsafe extern "win64" fn(usize, usize, usize, u32) = core::mem::transmute(b + RVA_PAR_DATAMODEL_BIND);
        bind(sp.ptr, ROOT_DATA.get() as usize, par_struct, 0);
        *OWN_ROOT_SP.get() = sp;
        (*((sp.ctrl + 8) as *const AtomicI32)).fetch_add(1, Ordering::AcqRel);
        let mut sp_iface = SharedPtr16 { ptr: sp.ptr + 8, ctrl: sp.ctrl };
        let register_root: unsafe extern "win64" fn(usize, *mut SharedPtr16) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_REGISTER_ROOT);
        register_root(ui_mgr, &mut sp_iface);
        true
    }
}

fn ensure_registered(b: usize) -> bool {
    if REGISTERED.load(Ordering::Acquire) {
        return true;
    }
    let Some(ui_mgr) = ui_datamodel_mgr(b) else { return false };
    if !read::<usize>(b + RVA_PAR_MANAGER_PTR).is_some_and(is_pointer) {
        return false;
    }
    let rw_attr_ptr = b + RVA_PAR_ATTR_BINDING_RW;
    if read::<usize>(rw_attr_ptr) != Some(b + RVA_PAR_ATTR_BINDING_RW_VTABLE) {
        if !REG_FAILED_LOGGED.swap(true, Ordering::Relaxed) {
            tracing::warn!("custom-radio phone: parAttribute vtable mismatch, app not registered");
        }
        return false;
    }
    if REGISTERING.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return false;
    }
    set_app_name_label();
    refresh_tile_icon();
    let ok = unsafe { register_all(b, ui_mgr, rw_attr_ptr) };
    if ok {
        REGISTERED.store(true, Ordering::Release);
        tracing::info!("custom-radio phone: registered the Radio app DataModel (app id {APP_ID:#010x})");
    } else if !REG_FAILED_LOGGED.swap(true, Ordering::Relaxed) {
        tracing::warn!("custom-radio phone: DataModel registration failed");
    }
    REGISTERING.store(false, Ordering::Release);
    ok
}

unsafe fn register_all(b: usize, ui_mgr: usize, rw_attr_ptr: usize) -> bool {
    unsafe {
        let Some(tile_ps) = register_par_structure(b, HOME_TILE_STATIC.get(), HOME_TILE_BLOB.get() as *mut u8, rw_attr_ptr)
        else {
            return false;
        };
        if let Some(banner_ps) =
            register_par_structure(b, HOME_BANNER_STATIC.get(), HOME_BANNER_BLOB.get() as *mut u8, rw_attr_ptr)
        {
            let members = read::<usize>(banner_ps + 0x20).unwrap_or(0);
            let m_count = read::<u16>(banner_ps + 0x28).unwrap_or(0);
            if is_pointer(members) && m_count >= 2 {
                let m_label = read::<usize>(members).unwrap_or(0);
                let m_show = read::<usize>(members + 8).unwrap_or(0);
                if is_pointer(m_label) && is_pointer(m_show) {
                    let data = HOME_BANNER_DATA.get();
                    let lp = &mut *BANNER_LABEL_PROP.get();
                    lp.vtable = b + RVA_CPAR_DATAMODEL_PROP_VTABLE;
                    lp.par_member = m_label;
                    lp.data_ptr = core::ptr::addr_of!((*data).focused_app_label) as usize;
                    let sp = &mut *BANNER_SHOW_PROP.get();
                    sp.vtable = b + RVA_CPAR_DATAMODEL_PROP_VTABLE;
                    sp.par_member = m_show;
                    sp.data_ptr = core::ptr::addr_of!((*data).show_app_name) as usize;
                    let build_path: unsafe extern "win64" fn(*mut [u32; 2], *const u32, usize) =
                        core::mem::transmute(b + RVA_UI_DATAMODEL_BUILD_PATH);
                    let mut pl = [0u32; 2];
                    let path_l = [HASH_UI_HOMESCREEN_APP, HASH_FOCUSED_APP_LABEL];
                    build_path(&mut pl, path_l.as_ptr(), 2);
                    let mut ps = [0u32; 2];
                    let path_s = [HASH_UI_HOMESCREEN_APP, HASH_SHOW_APP_NAME];
                    build_path(&mut ps, path_s.as_ptr(), 2);
                    PAIR_LABEL_SUB.store(pl[1], Ordering::Release);
                    PAIR_SHOW_SUB.store(ps[1], Ordering::Release);
                    BANNER_READY.store(true, Ordering::Release);
                }
            }
        }
        let Some(player_ps) = register_par_structure(b, PLAYER_STATIC.get(), PLAYER_BLOB.get() as *mut u8, rw_attr_ptr) else {
            return false;
        };
        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_home_tile.structure_ptr), tile_ps as u64);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_player.structure_ptr), player_ps as u64);
        let Some(root_ps) = register_par_structure(b, ROOT_STATIC.get(), rb as *mut u8, rw_attr_ptr) else {
            return false;
        };
        bind_and_register_root(b, ui_mgr, root_ps)
    }
}

unsafe extern "win64" fn hook_full_refresh(creator: usize, source_node: usize, target_ui_obj: usize) -> u32 {
    let orig = ORIG_FULL_REFRESH.load(Ordering::Acquire);
    let f: unsafe extern "win64" fn(usize, usize, usize) -> u32 = unsafe { core::mem::transmute(orig) };
    let ret = unsafe { f(creator, source_node, target_ui_obj) };
    if IN_REFRESH.with(|c| c.get()) || !app_available() {
        return ret;
    }
    let b = BASE.load(Ordering::Acquire);
    let Some((h0, h1, _)) = (unsafe { read_node_path(source_node) }) else { return ret };
    if h0 != HASH_UI_HOMESCREEN_APP || h1 != HASH_HOMESCREEN_DYNAMIC_APP_LIST {
        return ret;
    }
    TILE_FOCUSED.store(false, Ordering::Release);
    if !ensure_registered(b) {
        return ret;
    }
    refresh_tile_icon();
    let Some(container) = (unsafe { query_target_container(b, target_ui_obj) }) else { return ret };
    IN_REFRESH.with(|c| c.set(true));
    let count_before = read::<u32>(container + 0x16C).unwrap_or(0);
    let mut ctx = PathDataContext {
        vtable: b + RVA_UI_PATH_DATA_CONTEXT_VTABLE,
        refcount: 1,
        _pad: 0,
        path: UiDataModelPathBuf::new(&[HASH_ROOT, HASH_FIELD_HOME_TILE]),
    };
    ctx.path.fix_span_ptr();
    let desc = UiItemDesc {
        _unused: [0; 3],
        data_context: (&ctx as *const PathDataContext) as usize,
        template_hash: 0,
        _pad: 0,
        is_selected: 0,
        _pad2: [0; 7],
    };
    let create_item: unsafe extern "win64" fn(usize, usize, *const UiItemDesc, u32) =
        unsafe { core::mem::transmute(b + RVA_UI_ITEM_CREATOR_CREATE_ITEM) };
    unsafe { create_item(creator, container, &desc, count_before) };
    IN_REFRESH.with(|c| c.set(false));
    let count_after = read::<u32>(container + 0x16C).unwrap_or(0);
    if LOGGED.fetch_add(1, Ordering::Relaxed) < 6 {
        tracing::info!("custom-radio phone: Radio tile added to the home screen (count {count_before} -> {count_after})");
    }
    ret
}

fn is_player_prop(h: u32) -> bool {
    matches!(h, HASH_PLAYER_TILED_TEX_ID | HASH_PLAYER_TXD | HASH_PLAYER_TXN | HASH_VOLUME_HINT)
}

unsafe extern "win64" fn hook_path_canonicalize(path_ptr: usize) {
    if REGISTERED.load(Ordering::Acquire) && is_pointer(path_ptr) {
        let span_ptr = read::<usize>(path_ptr).unwrap_or(0);
        let span_len = read::<usize>(path_ptr + 8).unwrap_or(0);
        if span_len == 2
            && is_pointer(span_ptr)
            && read::<u32>(span_ptr) == Some(HASH_UI_CUSTOM_RADIO)
            && let Some(h1) = read::<u32>(span_ptr + 4)
            && is_player_prop(h1)
        {
            unsafe {
                let hashes = (path_ptr + 0x10) as *mut u32;
                hashes.write(HASH_ROOT);
                hashes.add(1).write(HASH_FIELD_PLAYER);
                hashes.add(2).write(h1);
                (path_ptr as *mut usize).write(hashes as usize);
                ((path_ptr + 0x08) as *mut usize).write(3);
                ((path_ptr + 0xD0) as *mut i32).write(3);
            }
        }
    }
    let orig = ORIG_PATH_CANONICALIZE.load(Ordering::Acquire);
    let f: unsafe extern "win64" fn(usize) = unsafe { core::mem::transmute(orig) };
    unsafe { f(path_ptr) };
}

unsafe extern "win64" fn hook_push_prop(
    group_count: u32,
    groups: usize,
    source_prop: usize,
    source_pair: *const [u32; 2],
    target_p0: u32,
    target_p1: u32,
) {
    let mut prop = source_prop;
    if TILE_FOCUSED.load(Ordering::Acquire) && BANNER_READY.load(Ordering::Acquire) && is_pointer(source_pair as usize) {
        let pair = unsafe { *source_pair };
        if pair[0] == HASH_UI_HOMESCREEN_APP {
            if pair[1] == PAIR_LABEL_SUB.load(Ordering::Acquire) {
                prop = BANNER_LABEL_PROP.get() as usize;
            } else if pair[1] == PAIR_SHOW_SUB.load(Ordering::Acquire) {
                prop = BANNER_SHOW_PROP.get() as usize;
            }
        }
    }
    let orig = ORIG_PUSH_PROP.load(Ordering::Acquire);
    let f: unsafe extern "win64" fn(u32, usize, usize, *const [u32; 2], u32, u32) = unsafe { core::mem::transmute(orig) };
    unsafe { f(group_count, groups, prop, source_pair, target_p0, target_p1) };
}

fn app_available() -> bool {
    crate::radio::is_enabled()
}

fn handle_event(b: usize, ev: &UiScriptEvent) -> bool {
    let (e, p) = (ev.event_hash, ev.hash_param);
    if !OPEN.load(Ordering::Acquire) {
        if !app_available() {
            TILE_FOCUSED.store(false, Ordering::Release);
            return false;
        }
        if e == EV_TYPE_ITEM_FOCUSED {
            let ours = p == APP_ID;
            let was = TILE_FOCUSED.swap(ours, Ordering::AcqRel);
            if ours || was {
                refresh_banner(b);
            }
            return false;
        }
        let launch =
            matches!(p, EV_LAUNCH_FOCUSED_CI | EV_LAUNCH_FOCUSED_CS) || matches!(e, EV_LAUNCH_FOCUSED_CI | EV_LAUNCH_FOCUSED_CS);
        let direct = e == EV_TYPE_ITEM_SELECTED && p == APP_ID;
        let settling = ms().saturating_sub(CLOSED_AT.load(Ordering::Acquire)) < 800;
        if ((launch && TILE_FOCUSED.load(Ordering::Acquire)) || direct) && REGISTERED.load(Ordering::Acquire) && !settling {
            return open_app(b);
        }
        return false;
    }

    if is_exit(p) || is_exit(e) {
        close_app();
        let ok = request_cellphone_transition(b, TRANS_EXIT_APP);
        tracing::info!("custom-radio phone: player exit event -> exit_app (ok={ok})");
        return true;
    }
    is_player_event(p)
        || is_player_event(e)
        || matches!(p, EV_ACCEPT_CI | EV_ACCEPT_CS)
        || matches!(e, EV_ACCEPT_CI | EV_ACCEPT_CS)
}

unsafe extern "win64" fn hook_event_push(mgr: usize, channel_hash: u32, event_ptr: usize) {
    let b = BASE.load(Ordering::Acquire);
    if REGISTERED.load(Ordering::Acquire)
        && (channel_hash == CHANNEL_CELLPHONE_CI || channel_hash == CHANNEL_CELLPHONE_CS)
        && is_pointer(event_ptr)
        && let Some(ev) = read::<UiScriptEvent>(event_ptr)
        && handle_event(b, &ev)
    {
        return;
    }
    let orig = ORIG_EVENT_PUSH.load(Ordering::Acquire);
    let f: unsafe extern "win64" fn(usize, u32, usize) = unsafe { core::mem::transmute(orig) };
    unsafe { f(mgr, channel_hash, event_ptr) };
}

pub fn install(base: usize) {
    if HOOKED.swap(true, Ordering::AcqRel) {
        return;
    }
    BASE.store(base, Ordering::Release);

    let called: [(&str, usize, &[u8]); 9] = [
        ("CreateAndInsertUIItem", RVA_UI_ITEM_CREATOR_CREATE_ITEM, ENTRY_UI_ITEM_CREATOR_CREATE_ITEM),
        ("GetUIContainerInterfaceId", RVA_UI_GET_CONTAINER_IFACE_ID, ENTRY_UI_GET_CONTAINER_IFACE_ID),
        ("parStructure::RegisterStatic", RVA_PAR_REGISTER_STATIC, ENTRY_PAR_REGISTER_STATIC),
        ("CreateParDataModelNode", RVA_CREATE_PAR_DATAMODEL_NODE, ENTRY_CREATE_PAR_DATAMODEL_NODE),
        ("CParDataModelNode::Bind", RVA_PAR_DATAMODEL_BIND, ENTRY_PAR_DATAMODEL_BIND),
        ("UIDataModelMgr::RegisterRoot", RVA_UI_DATAMODEL_REGISTER_ROOT, ENTRY_UI_DATAMODEL_REGISTER_ROOT),
        ("BuildPropertyPathKey", RVA_UI_DATAMODEL_BUILD_PATH, ENTRY_UI_DATAMODEL_BUILD_PATH),
        ("NotifyPropertyChanged", RVA_UI_DATAMODEL_NOTIFY_PROP, ENTRY_UI_DATAMODEL_NOTIFY_PROP),
        ("REQUEST_UIAPP_TRANSITION_BY_HASH", RVA_REQUEST_UIAPP_TRANSITION, ENTRY_REQUEST_UIAPP_TRANSITION),
    ];
    let missing: Vec<_> =
        called.iter().filter(|(_, rva, entry)| !is_function(base + rva, entry)).map(|(name, ..)| *name).collect();
    if !missing.is_empty() {
        tracing::warn!("no phone app, game functions not found: {}", missing.join(", "));
        return;
    }

    let hooks: [(&str, usize, &[u8], usize, &AtomicUsize); 4] = [
        (
            "OnFullRefresh",
            RVA_UI_ITEM_CREATOR_FULL_REFRESH,
            ENTRY_UI_ITEM_CREATOR_FULL_REFRESH,
            hook_full_refresh as *const () as usize,
            &ORIG_FULL_REFRESH,
        ),
        (
            "UIDataModelPath::Canonicalize",
            RVA_UI_DATAMODEL_PATH_CANONICALIZE,
            ENTRY_UI_DATAMODEL_PATH_CANONICALIZE,
            hook_path_canonicalize as *const () as usize,
            &ORIG_PATH_CANONICALIZE,
        ),
        (
            "PushPropertyToTarget",
            RVA_UI_DATAMODEL_PUSH_PROP,
            ENTRY_UI_DATAMODEL_PUSH_PROP,
            hook_push_prop as *const () as usize,
            &ORIG_PUSH_PROP,
        ),
        (
            "UIScriptEventMgr::PushEvent",
            RVA_UI_SCRIPT_EVENT_PUSH,
            ENTRY_UI_SCRIPT_EVENT_PUSH,
            hook_event_push as *const () as usize,
            &ORIG_EVENT_PUSH,
        ),
    ];
    for (name, rva, entry, hook, original) in hooks {
        unsafe { detour::install(name, base + rva, entry, hook, original) };
    }

    let _ = std::thread::Builder::new().name("custom-radio-phone".into()).spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if !is_cellphone_active(base) {
                close_app();
            } else if REGISTERED.load(Ordering::Acquire) {
                set_app_name_label();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_hashes_of_the_game() {
        assert_eq!(joaat_exact("UiHomeScreenApp"), HASH_UI_HOMESCREEN_APP);
        assert_eq!(joaat_exact("_homeScreenDynamicAppList"), HASH_HOMESCREEN_DYNAMIC_APP_LIST);
        assert_eq!(joaat_exact("exit_app"), TRANS_EXIT_APP);
        assert_eq!(joaat_exact("LaunchFocusedApp"), EV_LAUNCH_FOCUSED_CS);
        assert_eq!(joaat_exact("EXIT"), EV_EXIT_CS);
        assert_eq!(joaat_exact("exit"), EV_EXIT_CI);
        assert_eq!(joaat_exact("UiCustomRadio"), HASH_UI_CUSTOM_RADIO);
    }

    #[test]
    fn our_ids_do_not_collide_with_other_mods() {
        assert_ne!(APP_ID, 0x8E8B_4A97);
        assert_ne!(HASH_ROOT, 0x14B8_E63B);
        assert!(!(0xBEBE_5300..0xBEBE_5500).contains(&TXT_APP_NAME));
        assert!(TXT_VOLUME_HINT.iter().all(|t| !(0xBEBE_5300..0xBEBE_5500).contains(t)));
        assert!(!(0xBEBE_6000..=0xBEBE_60FF).contains(&TXT_APP_NAME));
        assert!(TXT_VOLUME_HINT.iter().all(|t| !(0xBEBE_6000..=0xBEBE_60FF).contains(t)));
    }

    #[test]
    fn our_screen_binds_our_props() {
        let screen = include_str!("../assets/phone_player_screen.xml");
        for p in ["UiCustomRadio._playerTiledTextureId", "UiCustomRadio._volumeHintLabel", "CR_PLAY", "EXIT"] {
            assert!(screen.contains(p), "{p}");
        }
    }
}
