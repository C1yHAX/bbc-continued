use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

mod cbbe_calib_table;
pub mod cbbe_import;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CharacterSlot {
    Mandy,
    Vicky,
    Lucia,
    Jason,
}

impl CharacterSlot {
    pub const ALL: [CharacterSlot; 4] = [CharacterSlot::Mandy, CharacterSlot::Vicky, CharacterSlot::Lucia, CharacterSlot::Jason];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Mandy => "mandy",
            Self::Vicky => "vicky",
            Self::Lucia => "lucia",
            Self::Jason => "jason",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Mandy => "Mandy",
            Self::Vicky => "Vicky",
            Self::Lucia => "Lucia",
            Self::Jason => "Jason",
        }
    }

    pub const fn is_male(self) -> bool {
        matches!(self, Self::Jason)
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "mandy" => Some(Self::Mandy),
            "vicky" | "vicki" => Some(Self::Vicky),
            "lucia" => Some(Self::Lucia),
            "jason" => Some(Self::Jason),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BodyGender {
    Female,
    Male,
    Universal,
}

impl BodyGender {
    pub const fn matches_slot(self, slot: CharacterSlot) -> bool {
        match self {
            Self::Female => !slot.is_male(),
            Self::Male => slot.is_male(),
            Self::Universal => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NormalTier {
    #[default]
    Auto,
    Smooth,
    Athletic,
    SixPackAbs,
    Ripped,
    Bodybuilder,
    Heavy,
}

impl NormalTier {
    pub const ALL: [NormalTier; 7] = [
        NormalTier::Auto,
        NormalTier::Smooth,
        NormalTier::Athletic,
        NormalTier::SixPackAbs,
        NormalTier::Ripped,
        NormalTier::Bodybuilder,
        NormalTier::Heavy,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (From Sliders)",
            Self::Smooth => "Smooth / Vanilla",
            Self::Athletic => "Athletic / Toned",
            Self::SixPackAbs => "Shredded Six-Pack Abs",
            Self::Ripped => "Ripped / Shredded (Lv4)",
            Self::Bodybuilder => "Bodybuilder / Steroid (Lv5)",
            Self::Heavy => "Soft / Heavy Curves",
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Self::Auto)
    }

    pub fn to_index(self) -> usize {
        Self::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StretchmarksStyle {
    #[default]
    Off,
    HipsThighs,
    HipsButt,
    FullBody,
}

impl StretchmarksStyle {
    pub const ALL: [Self; 4] = [Self::Off, Self::HipsThighs, Self::HipsButt, Self::FullBody];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::HipsThighs => "Hips & Thighs",
            Self::HipsButt => "Hips & Butt",
            Self::FullBody => "Full Body (Belly+Hips)",
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::HipsThighs => 1,
            Self::HipsButt => 2,
            Self::FullBody => 3,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::HipsThighs,
            2 => Self::HipsButt,
            3 => Self::FullBody,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TanlinesStyle {
    #[default]
    Off,
    Bikini,
    HalterBikini,
    TankShorts,
    CropBikini,
    SunburnBikini,
}

impl TanlinesStyle {
    pub const ALL: [Self; 6] =
        [Self::Off, Self::Bikini, Self::HalterBikini, Self::TankShorts, Self::CropBikini, Self::SunburnBikini];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Bikini => "Bikini",
            Self::HalterBikini => "Halter Bikini",
            Self::TankShorts => "Tank & Shorts",
            Self::CropBikini => "Crop & Bikini",
            Self::SunburnBikini => "Sunburn Bikini",
        }
    }

    pub const fn label_for_gender(self, is_male: bool) -> &'static str {
        if is_male {
            match self {
                Self::Off => "Off",
                Self::Bikini => "Swim Trunks",
                Self::HalterBikini => "Boardshorts",
                Self::TankShorts => "Tank & Shorts",
                Self::CropBikini => "T-Shirt (Farmer's)",
                Self::SunburnBikini => "Beach Sunburn",
            }
        } else {
            self.label()
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Bikini => 1,
            Self::HalterBikini => 2,
            Self::TankShorts => 3,
            Self::CropBikini => 4,
            Self::SunburnBikini => 5,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Bikini,
            2 => Self::HalterBikini,
            3 => Self::TankShorts,
            4 => Self::CropBikini,
            5 => Self::SunburnBikini,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PubicHairStyle {
    #[default]
    Default,
    Shaved,
    Light,
    Natural,
    FullBush,
}

impl PubicHairStyle {
    pub const ALL: [Self; 5] = [Self::Default, Self::Shaved, Self::Light, Self::Natural, Self::FullBush];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Stock)",
            Self::Shaved => "Shaved / Bare",
            Self::Light => "Light Trimmed",
            Self::Natural => "Natural Bush",
            Self::FullBush => "Full Thick Bush",
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Default => 0,
            Self::Shaved => 1,
            Self::Light => 2,
            Self::Natural => 3,
            Self::FullBush => 4,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Shaved,
            2 => Self::Light,
            3 => Self::Natural,
            4 => Self::FullBush,
            _ => Self::Default,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmpitHairStyle {
    #[default]
    Default,
    Shaved,
    Stubble,
    Light,
    Regular,
    Thick,
}

impl ArmpitHairStyle {
    pub const ALL: [Self; 6] = [Self::Default, Self::Shaved, Self::Stubble, Self::Light, Self::Regular, Self::Thick];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Stock)",
            Self::Shaved => "Shaved / Smooth",
            Self::Stubble => "Light Stubble",
            Self::Light => "Light Hair",
            Self::Regular => "Natural Hairy",
            Self::Thick => "Full Thick Hair",
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Default => 0,
            Self::Shaved => 1,
            Self::Stubble => 2,
            Self::Light => 3,
            Self::Regular => 4,
            Self::Thick => 5,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Shaved,
            2 => Self::Stubble,
            3 => Self::Light,
            4 => Self::Regular,
            5 => Self::Thick,
            _ => Self::Default,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HairColorChoice {
    #[default]
    MatchHead,
    JetBlack,
    NaturalBlack,
    DarkBrown,
    Chestnut,
    AshBrown,
    Copper,
    Auburn,
    Burgundy,
    Ginger,
    DarkBlonde,
    GoldenBlonde,
    BleachBlonde,
    Platinum,
    Silver,
    White,
    Pink,
    RosePink,
    NeonRed,
    Blue,
    Purple,
    NeonGreen,
}

impl HairColorChoice {
    pub const ALL: [Self; 22] = [
        Self::MatchHead,
        Self::JetBlack,
        Self::NaturalBlack,
        Self::DarkBrown,
        Self::Chestnut,
        Self::AshBrown,
        Self::Copper,
        Self::Auburn,
        Self::Burgundy,
        Self::Ginger,
        Self::DarkBlonde,
        Self::GoldenBlonde,
        Self::BleachBlonde,
        Self::Platinum,
        Self::Silver,
        Self::White,
        Self::Pink,
        Self::RosePink,
        Self::NeonRed,
        Self::Blue,
        Self::Purple,
        Self::NeonGreen,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::MatchHead => "Match Head Hair",
            Self::JetBlack => "Jet Black",
            Self::NaturalBlack => "Natural Black",
            Self::DarkBrown => "Dark Brown",
            Self::Chestnut => "Chestnut Brown",
            Self::AshBrown => "Ash Brown",
            Self::Copper => "Copper Brown",
            Self::Auburn => "Auburn Red",
            Self::Burgundy => "Burgundy Red",
            Self::Ginger => "Ginger / Orange",
            Self::DarkBlonde => "Dark Blonde",
            Self::GoldenBlonde => "Golden Blonde",
            Self::BleachBlonde => "Bleach Blonde",
            Self::Platinum => "Platinum",
            Self::Silver => "Silver / Gray",
            Self::White => "White",
            Self::Pink => "Hot Pink",
            Self::RosePink => "Rose Pink",
            Self::NeonRed => "Neon Red",
            Self::Blue => "Electric Blue",
            Self::Purple => "Purple",
            Self::NeonGreen => "Neon Green",
        }
    }

    pub const fn color_set_hash(self) -> u32 {
        match self {
            Self::MatchHead => 0,
            Self::JetBlack => 0x2F94_D443,
            Self::NaturalBlack => 0x3F54_FB32,
            Self::DarkBrown => 0xCBD4_7BDB,
            Self::Chestnut => 0xD08C_7B6F,
            Self::AshBrown => 0xF74E_CC63,
            Self::Copper => 0xC91D_C6D8,
            Self::Auburn => 0x9827_5927,
            Self::Burgundy => 0xB0F3_EB99,
            Self::Ginger => 0xD202_974C,
            Self::DarkBlonde => 0x4C5C_EDD0,
            Self::GoldenBlonde => 0x882D_570B,
            Self::BleachBlonde => 0xFDFF_39D6,
            Self::Platinum => 0x2CEA_4222,
            Self::Silver => 0xA5DF_4FB1,
            Self::White => 0xC3D8_F03F,
            Self::Pink => 0x700E_0A1D,
            Self::RosePink => 0xC765_F108,
            Self::NeonRed => 0x080F_4654,
            Self::Blue => 0xF64E_B9E9,
            Self::Purple => 0x82EF_241D,
            Self::NeonGreen => 0xFC6D_6A23,
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::MatchHead => 0,
            Self::JetBlack => 1,
            Self::NaturalBlack => 2,
            Self::DarkBrown => 3,
            Self::Chestnut => 4,
            Self::AshBrown => 5,
            Self::Copper => 6,
            Self::Auburn => 7,
            Self::Burgundy => 8,
            Self::Ginger => 9,
            Self::DarkBlonde => 10,
            Self::GoldenBlonde => 11,
            Self::BleachBlonde => 12,
            Self::Platinum => 13,
            Self::Silver => 14,
            Self::White => 15,
            Self::Pink => 16,
            Self::RosePink => 17,
            Self::NeonRed => 18,
            Self::Blue => 19,
            Self::Purple => 20,
            Self::NeonGreen => 21,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::JetBlack,
            2 => Self::NaturalBlack,
            3 => Self::DarkBrown,
            4 => Self::Chestnut,
            5 => Self::AshBrown,
            6 => Self::Copper,
            7 => Self::Auburn,
            8 => Self::Burgundy,
            9 => Self::Ginger,
            10 => Self::DarkBlonde,
            11 => Self::GoldenBlonde,
            12 => Self::BleachBlonde,
            13 => Self::Platinum,
            14 => Self::Silver,
            15 => Self::White,
            16 => Self::Pink,
            17 => Self::RosePink,
            18 => Self::NeonRed,
            19 => Self::Blue,
            20 => Self::Purple,
            21 => Self::NeonGreen,
            _ => Self::MatchHead,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacepaintMaskChannel {
    Alpha,
    Red,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacepaintMaskLayer {
    pub mask_hash: u64,
    pub mask_channel: FacepaintMaskChannel,
    pub uv_transform: [f32; 4],
    pub default_srgb: [u8; 3],
    pub custom_scale: f32,
}

pub const FACEPAINT_UV_IDENTITY: [f32; 4] = [1.0, 1.0, 0.0, 0.0];

pub const FACEPAINT_UV0_TO_UV1: [f32; 4] = [1.041_385, 1.130_116, -0.020_693, 0.024_359];

pub const FACEPAINT_UV_SOLID_FACE_OVAL: [f32; 4] = [0.856_634, 0.819_227, 0.089_261, 0.140_299];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FacepaintStyle {
    #[default]
    Off,
    #[serde(alias = "white_full_face")]
    FullFaceLipSafe,
    #[serde(alias = "magenta_full_face")]
    FullFaceSmeared,
    FullFaceMask,
    #[serde(alias = "white_v_stripe", alias = "blue_v_stripe", alias = "teal_v_stripe")]
    VStripe,
    #[serde(alias = "white_war_paint", alias = "blue_war_paint", alias = "teal_war_paint")]
    WarPaint,
    #[serde(alias = "white_tribal", alias = "blue_tribal", alias = "teal_tribal")]
    Tribal,
    #[serde(alias = "white_eye_stripes", alias = "blue_eye_stripes", alias = "teal_eye_stripes")]
    EyeStripes,
    #[serde(alias = "white_nose_stripe", alias = "blue_nose_stripe", alias = "teal_nose_stripe")]
    NoseStripe,
    #[serde(alias = "white_nose_zinc", alias = "blue_nose_zinc", alias = "teal_nose_zinc")]
    NoseZinc,
    #[serde(alias = "white_lower_face", alias = "magenta_lower_face")]
    LowerFace,
    #[serde(alias = "black_jaw_paint")]
    JawPaint,
    #[serde(alias = "black_full_face")]
    SootFullFace,
    CamoFull,
    BloodSplatter,
    MudPark,
}

impl FacepaintStyle {
    pub const ALL: [Self; 16] = [
        Self::Off,
        Self::FullFaceLipSafe,
        Self::FullFaceSmeared,
        Self::FullFaceMask,
        Self::VStripe,
        Self::WarPaint,
        Self::Tribal,
        Self::EyeStripes,
        Self::NoseStripe,
        Self::NoseZinc,
        Self::LowerFace,
        Self::JawPaint,
        Self::SootFullFace,
        Self::CamoFull,
        Self::BloodSplatter,
        Self::MudPark,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "None",
            Self::FullFaceLipSafe => "Full Face (Lip-Safe)",
            Self::FullFaceSmeared => "Full Face (Smeared)",
            Self::FullFaceMask => "Full-Face Mask",
            Self::VStripe => "Cheek V-Stripe",
            Self::WarPaint => "War Paint",
            Self::Tribal => "Tribal Face",
            Self::EyeStripes => "Under-Eye Stripes",
            Self::NoseStripe => "Nose Bridge Stripe",
            Self::NoseZinc => "Beach Nose Zinc",
            Self::LowerFace => "Lower Face",
            Self::JawPaint => "Jaw & Chin",
            Self::SootFullFace => "Soot / Grunge Face",
            Self::CamoFull => "Tactical Camo",
            Self::BloodSplatter => "Blood Splatter",
            Self::MudPark => "Mud Splatter",
        }
    }

    pub const fn layers(self) -> &'static [FacepaintMaskLayer] {
        match self {
            Self::Off => &[],
            Self::FullFaceLipSafe => &[FacepaintMaskLayer {
                mask_hash: 0x5420_5BFD_8BBB_99E8,
                mask_channel: FacepaintMaskChannel::Alpha,
                uv_transform: FACEPAINT_UV_IDENTITY,
                default_srgb: [250, 250, 250],
                custom_scale: 1.0,
            }],
            Self::FullFaceSmeared => &[FacepaintMaskLayer {
                mask_hash: 0x3270_AC16_B7F5_7364,
                mask_channel: FacepaintMaskChannel::Alpha,
                uv_transform: FACEPAINT_UV_IDENTITY,
                default_srgb: [250, 250, 250],
                custom_scale: 1.0,
            }],
            Self::FullFaceMask => &[FacepaintMaskLayer {
                mask_hash: 0x26EA_BBCC_EAD6_F953,
                mask_channel: FacepaintMaskChannel::Alpha,
                uv_transform: FACEPAINT_UV_SOLID_FACE_OVAL,
                default_srgb: [250, 250, 250],
                custom_scale: 1.0,
            }],
            Self::VStripe => &[FacepaintMaskLayer {
                mask_hash: 0xD4D8_4E81_9AA1_CE86,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [244, 236, 236],
                custom_scale: 1.0,
            }],
            Self::WarPaint => &[FacepaintMaskLayer {
                mask_hash: 0x9D4C_1B97_011D_FC3B,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [200, 176, 176],
                custom_scale: 1.0,
            }],
            Self::Tribal => &[FacepaintMaskLayer {
                mask_hash: 0x9E0D_74E3_0B33_5537,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [244, 236, 236],
                custom_scale: 1.0,
            }],
            Self::EyeStripes => &[FacepaintMaskLayer {
                mask_hash: 0x4ECD_0195_178C_1E70,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [244, 236, 236],
                custom_scale: 1.0,
            }],
            Self::NoseStripe => &[FacepaintMaskLayer {
                mask_hash: 0x8AAC_9197_0718_D304,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [244, 236, 236],
                custom_scale: 1.0,
            }],
            Self::NoseZinc => &[FacepaintMaskLayer {
                mask_hash: 0x0DD8_B58F_AA28_45E0,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [244, 236, 236],
                custom_scale: 1.0,
            }],
            Self::LowerFace => &[FacepaintMaskLayer {
                mask_hash: 0xE2D5_ED3D_A293_4104,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [250, 250, 250],
                custom_scale: 1.0,
            }],
            Self::JawPaint => &[FacepaintMaskLayer {
                mask_hash: 0x9252_E94F_DB9F_FA38,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [20, 20, 24],
                custom_scale: 1.0,
            }],
            Self::SootFullFace => &[
                FacepaintMaskLayer {
                    mask_hash: 0xF2B0_C361_B134_807D,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [24, 24, 26],
                    custom_scale: 1.0,
                },
                FacepaintMaskLayer {
                    mask_hash: 0x4D5D_7517_D897_A6B9,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [16, 16, 18],
                    custom_scale: 0.70,
                },
            ],
            Self::CamoFull => &[
                FacepaintMaskLayer {
                    mask_hash: 0x9536_CF2D_CD8D_7EED,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [44, 58, 40],
                    custom_scale: 1.0,
                },
                FacepaintMaskLayer {
                    mask_hash: 0x56A8_F6E4_555C_31BD,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [22, 28, 20],
                    custom_scale: 0.72,
                },
                FacepaintMaskLayer {
                    mask_hash: 0xD28A_3F95_BDC3_82B2,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [92, 68, 30],
                    custom_scale: 1.15,
                },
                FacepaintMaskLayer {
                    mask_hash: 0x9A15_C518_EBE7_B810,
                    mask_channel: FacepaintMaskChannel::Red,
                    uv_transform: FACEPAINT_UV0_TO_UV1,
                    default_srgb: [28, 40, 24],
                    custom_scale: 0.55,
                },
            ],
            Self::BloodSplatter => &[FacepaintMaskLayer {
                mask_hash: 0x76BA_2682_4AF7_F1CE,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [140, 10, 14],
                custom_scale: 1.0,
            }],
            Self::MudPark => &[FacepaintMaskLayer {
                mask_hash: 0x8F1E_0EE6_B91E_F8C8,
                mask_channel: FacepaintMaskChannel::Red,
                uv_transform: FACEPAINT_UV0_TO_UV1,
                default_srgb: [74, 52, 34],
                custom_scale: 1.0,
            }],
        }
    }

    pub const fn preset_hash(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::FullFaceLipSafe => 0xCD4F_7E49,
            Self::FullFaceSmeared => 0xCD4F_7E49,
            Self::FullFaceMask => 0x245E_9F05,
            Self::VStripe => 0x8068_015D,
            Self::WarPaint => 0x73BD_E805,
            Self::Tribal => 0x5B96_B7B7,
            Self::EyeStripes => 0x9CD3_3A33,
            Self::NoseStripe => 0x903C_A102,
            Self::NoseZinc => 0x8612_8CAE,
            Self::LowerFace => 0x9AB7_991A,
            Self::JawPaint => 0x014A_D5E4,
            Self::SootFullFace => 0x062B_10EE,
            Self::CamoFull => 0xFD5E_07C6,
            Self::BloodSplatter => 0xE828_2AFE,
            Self::MudPark => 0x1034_938F,
        }
    }

    pub const fn extra_stream_hash(self) -> Option<u32> {
        match self {
            Self::FullFaceLipSafe => Some(0x245E_9F05),
            _ => None,
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::FullFaceLipSafe => 1,
            Self::FullFaceSmeared => 2,
            Self::FullFaceMask => 3,
            Self::VStripe => 4,
            Self::WarPaint => 5,
            Self::Tribal => 6,
            Self::EyeStripes => 7,
            Self::NoseStripe => 8,
            Self::NoseZinc => 9,
            Self::LowerFace => 10,
            Self::JawPaint => 11,
            Self::SootFullFace => 12,
            Self::CamoFull => 13,
            Self::BloodSplatter => 14,
            Self::MudPark => 15,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::FullFaceLipSafe,
            2 => Self::FullFaceSmeared,
            3 => Self::FullFaceMask,
            4 => Self::VStripe,
            5 => Self::WarPaint,
            6 => Self::Tribal,
            7 => Self::EyeStripes,
            8 => Self::NoseStripe,
            9 => Self::NoseZinc,
            10 => Self::LowerFace,
            11 => Self::JawPaint,
            12 => Self::SootFullFace,
            13 => Self::CamoFull,
            14 => Self::BloodSplatter,
            15 => Self::MudPark,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FacepaintColor {
    #[default]
    Default,
    White,
    Porcelain,
    JetBlack,
    Charcoal,
    CrimsonRed,
    BloodRed,
    HotPink,
    PastelPink,
    NeonOrange,
    Gold,
    Yellow,
    LimeGreen,
    Emerald,
    Teal,
    Cyan,
    RoyalBlue,
    NavyBlue,
    Purple,
    Magenta,
    Silver,
}

impl FacepaintColor {
    pub const ALL: [Self; 21] = [
        Self::Default,
        Self::White,
        Self::Porcelain,
        Self::JetBlack,
        Self::Charcoal,
        Self::CrimsonRed,
        Self::BloodRed,
        Self::HotPink,
        Self::PastelPink,
        Self::NeonOrange,
        Self::Gold,
        Self::Yellow,
        Self::LimeGreen,
        Self::Emerald,
        Self::Teal,
        Self::Cyan,
        Self::RoyalBlue,
        Self::NavyBlue,
        Self::Purple,
        Self::Magenta,
        Self::Silver,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Preset)",
            Self::White => "Pure White",
            Self::Porcelain => "Porcelain / Pale",
            Self::JetBlack => "Jet Black",
            Self::Charcoal => "Charcoal",
            Self::CrimsonRed => "Crimson Red",
            Self::BloodRed => "Dark Blood Red",
            Self::HotPink => "Hot Pink",
            Self::PastelPink => "Pastel Pink",
            Self::NeonOrange => "Neon Orange",
            Self::Gold => "Gold",
            Self::Yellow => "Bright Yellow",
            Self::LimeGreen => "Lime Green",
            Self::Emerald => "Emerald Green",
            Self::Teal => "Teal",
            Self::Cyan => "Electric Cyan",
            Self::RoyalBlue => "Royal Blue",
            Self::NavyBlue => "Navy Blue",
            Self::Purple => "Deep Purple",
            Self::Magenta => "Magenta",
            Self::Silver => "Silver",
        }
    }

    pub const fn rgb(self) -> Option<[u8; 3]> {
        match self {
            Self::Default => None,
            Self::White => Some([250, 250, 250]),
            Self::Porcelain => Some([235, 224, 215]),
            Self::JetBlack => Some([16, 16, 18]),
            Self::Charcoal => Some([56, 58, 64]),
            Self::CrimsonRed => Some([200, 22, 32]),
            Self::BloodRed => Some([125, 14, 18]),
            Self::HotPink => Some([236, 48, 140]),
            Self::PastelPink => Some([242, 162, 198]),
            Self::NeonOrange => Some([245, 110, 20]),
            Self::Gold => Some([228, 178, 42]),
            Self::Yellow => Some([245, 224, 48]),
            Self::LimeGreen => Some([104, 224, 46]),
            Self::Emerald => Some([24, 152, 76]),
            Self::Teal => Some([28, 172, 160]),
            Self::Cyan => Some([36, 214, 240]),
            Self::RoyalBlue => Some([34, 92, 224]),
            Self::NavyBlue => Some([22, 42, 118]),
            Self::Purple => Some([128, 36, 196]),
            Self::Magenta => Some([196, 28, 168]),
            Self::Silver => Some([188, 194, 204]),
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Default => 0,
            Self::White => 1,
            Self::Porcelain => 2,
            Self::JetBlack => 3,
            Self::Charcoal => 4,
            Self::CrimsonRed => 5,
            Self::BloodRed => 6,
            Self::HotPink => 7,
            Self::PastelPink => 8,
            Self::NeonOrange => 9,
            Self::Gold => 10,
            Self::Yellow => 11,
            Self::LimeGreen => 12,
            Self::Emerald => 13,
            Self::Teal => 14,
            Self::Cyan => 15,
            Self::RoyalBlue => 16,
            Self::NavyBlue => 17,
            Self::Purple => 18,
            Self::Magenta => 19,
            Self::Silver => 20,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::White,
            2 => Self::Porcelain,
            3 => Self::JetBlack,
            4 => Self::Charcoal,
            5 => Self::CrimsonRed,
            6 => Self::BloodRed,
            7 => Self::HotPink,
            8 => Self::PastelPink,
            9 => Self::NeonOrange,
            10 => Self::Gold,
            11 => Self::Yellow,
            12 => Self::LimeGreen,
            13 => Self::Emerald,
            14 => Self::Teal,
            15 => Self::Cyan,
            16 => Self::RoyalBlue,
            17 => Self::NavyBlue,
            18 => Self::Purple,
            19 => Self::Magenta,
            20 => Self::Silver,
            _ => Self::Default,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FacepaintFinish {
    #[default]
    Glossy,
    WetGloss,
    Satin,
    Matte,
}

impl FacepaintFinish {
    pub const ALL: [Self; 4] = [Self::Glossy, Self::WetGloss, Self::Satin, Self::Matte];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Glossy => "Glossy",
            Self::WetGloss => "Wet Gloss",
            Self::Satin => "Satin",
            Self::Matte => "Matte",
        }
    }

    pub const fn const_extra_1(self) -> u32 {
        match self {
            Self::Glossy => 0xFF_FF_24_00,
            Self::WetGloss => 0xFF_FF_0A_00,
            Self::Satin => 0xFF_FF_5A_00,
            Self::Matte => 0xFF_FF_D2_00,
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Glossy => 0,
            Self::WetGloss => 1,
            Self::Satin => 2,
            Self::Matte => 3,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::WetGloss,
            2 => Self::Satin,
            3 => Self::Matte,
            _ => Self::Glossy,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EyeColor {
    #[default]
    Default,
    DeepEspresso,
    DarkChestnut,
    WarmChocolate,
    MediumBrown,
    LightBrown,
    AmberHoney,
    Hazel,
    EmeraldGreen,
    AquaSeaGreen,
    SageGreyGreen,
    SlateGrey,
    IceBlue,
    OceanBlue,
}

impl EyeColor {
    pub const ALL: [Self; 14] = [
        Self::Default,
        Self::DeepEspresso,
        Self::DarkChestnut,
        Self::WarmChocolate,
        Self::MediumBrown,
        Self::LightBrown,
        Self::AmberHoney,
        Self::Hazel,
        Self::EmeraldGreen,
        Self::AquaSeaGreen,
        Self::SageGreyGreen,
        Self::SlateGrey,
        Self::IceBlue,
        Self::OceanBlue,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Stock)",
            Self::DeepEspresso => "Deep Espresso",
            Self::DarkChestnut => "Dark Chestnut",
            Self::WarmChocolate => "Warm Chocolate",
            Self::MediumBrown => "Medium Brown",
            Self::LightBrown => "Light Brown",
            Self::AmberHoney => "Amber / Honey",
            Self::Hazel => "Hazel",
            Self::EmeraldGreen => "Emerald Green",
            Self::AquaSeaGreen => "Aqua / Sea Green",
            Self::SageGreyGreen => "Sage Grey-Green",
            Self::SlateGrey => "Slate Grey",
            Self::IceBlue => "Ice Blue",
            Self::OceanBlue => "Ocean Blue",
        }
    }

    pub const fn albedo_hash(self) -> u64 {
        match self {
            Self::Default => 0,
            Self::DeepEspresso => 0x8BD4_4F83_1A9C_0AF5,
            Self::DarkChestnut => 0x794F_6D1C_8C26_9F94,
            Self::WarmChocolate => 0x306F_BB5E_6201_2AF7,
            Self::MediumBrown => 0x047A_0CCD_9EC5_3D59,
            Self::LightBrown => 0x4294_53B7_A2EB_9980,
            Self::AmberHoney => 0xBEE1_8885_7A5F_BF11,
            Self::Hazel => 0x242B_967B_64E4_E425,
            Self::EmeraldGreen => 0xACFB_3BEC_EBE4_FFA9,
            Self::AquaSeaGreen => 0x39E2_3C8D_94A8_E2A1,
            Self::SageGreyGreen => 0x8328_E89D_3833_A52B,
            Self::SlateGrey => 0x1955_D5C1_BB8A_433B,
            Self::IceBlue => 0x84A8_90B1_C490_6038,
            Self::OceanBlue => 0xF484_0EF4_2714_D070,
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Default => 0,
            Self::DeepEspresso => 1,
            Self::DarkChestnut => 2,
            Self::WarmChocolate => 3,
            Self::MediumBrown => 4,
            Self::LightBrown => 5,
            Self::AmberHoney => 6,
            Self::Hazel => 7,
            Self::EmeraldGreen => 8,
            Self::AquaSeaGreen => 9,
            Self::SageGreyGreen => 10,
            Self::SlateGrey => 11,
            Self::IceBlue => 12,
            Self::OceanBlue => 13,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::DeepEspresso,
            2 => Self::DarkChestnut,
            3 => Self::WarmChocolate,
            4 => Self::MediumBrown,
            5 => Self::LightBrown,
            6 => Self::AmberHoney,
            7 => Self::Hazel,
            8 => Self::EmeraldGreen,
            9 => Self::AquaSeaGreen,
            10 => Self::SageGreyGreen,
            11 => Self::SlateGrey,
            12 => Self::IceBlue,
            13 => Self::OceanBlue,
            _ => Self::Default,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadEthnicity {
    #[default]
    Default,
    African,
    EastAsian,
    Caucasian,
    HispanicLatino,
    MiddleEastern,
    SouthAsian,
}

impl HeadEthnicity {
    pub const ALL: [Self; 7] = [
        Self::Default,
        Self::African,
        Self::EastAsian,
        Self::Caucasian,
        Self::HispanicLatino,
        Self::MiddleEastern,
        Self::SouthAsian,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Stock)",
            Self::African => "African",
            Self::EastAsian => "East Asian",
            Self::Caucasian => "Caucasian",
            Self::HispanicLatino => "Hispanic / Latino",
            Self::MiddleEastern => "Middle Eastern",
            Self::SouthAsian => "South Asian",
        }
    }

    pub const fn textures(self, is_male: bool) -> Option<(u64, u64)> {
        if is_male {
            match self {
                Self::Default => None,
                Self::African => Some((0x37EB_2DB4_3BA4_2DD8, 0xE8F4_7D63_E120_C1F0)),
                Self::EastAsian => Some((0x3B56_D0C7_1F9D_1120, 0xBD01_CF30_A8D3_621F)),
                Self::Caucasian => Some((0x1043_9131_511E_5871, 0x03F5_3CF2_F9B3_C01E)),
                Self::HispanicLatino => Some((0x5061_0265_18F4_0C1C, 0x72D5_8286_4A70_8C01)),
                Self::MiddleEastern => Some((0x810C_81B3_2FD8_7187, 0x72BE_2EEE_2578_0F1C)),
                Self::SouthAsian => Some((0xED51_2113_39BF_1216, 0x82B3_60ED_E2E3_57E7)),
            }
        } else {
            match self {
                Self::Default => None,
                Self::African => Some((0x4AED_B007_F2B1_CA3D, 0x7742_FFA7_E241_BD32)),
                Self::EastAsian => Some((0xDDB7_5181_B9EF_9DFC, 0x1794_73E0_CE00_DEF0)),
                Self::Caucasian => Some((0x1892_0204_FBDD_2191, 0x0BC6_94C7_8110_B1D7)),
                Self::HispanicLatino => Some((0x3DCB_B342_3840_4DD1, 0x9AB1_9831_F970_B772)),
                Self::MiddleEastern => Some((0x7EEB_5CC7_4738_59E8, 0x8352_EE0F_9495_4254)),
                Self::SouthAsian => Some((0x72A6_0281_3C6E_513E, 0xBCB2_0067_CAD0_02BC)),
            }
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Default => 0,
            Self::African => 1,
            Self::EastAsian => 2,
            Self::Caucasian => 3,
            Self::HispanicLatino => 4,
            Self::MiddleEastern => 5,
            Self::SouthAsian => 6,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::African,
            2 => Self::EastAsian,
            3 => Self::Caucasian,
            4 => Self::HispanicLatino,
            5 => Self::MiddleEastern,
            6 => Self::SouthAsian,
            _ => Self::Default,
        }
    }

    pub const fn default_skin_tone_item(self) -> u32 {
        match self {
            Self::Default => 0,
            Self::African => 0xA5A8_3897,
            Self::EastAsian => 0x55A0_8B23,
            Self::Caucasian => 0x244D_C378,
            Self::HispanicLatino => 0x989C_4868,
            Self::MiddleEastern => 0xCD9B_F9A9,
            Self::SouthAsian => 0x10DB_4714,
        }
    }

    pub const fn default_body_skin_shade(self) -> Option<BodySkinShade> {
        match self {
            Self::Default => None,
            Self::African => Some(BodySkinShade::RichBrown),
            Self::EastAsian => Some(BodySkinShade::WarmGolden),
            Self::Caucasian => Some(BodySkinShade::Light),
            Self::HispanicLatino => Some(BodySkinShade::OliveMedium),
            Self::MiddleEastern => Some(BodySkinShade::OliveMedium),
            Self::SouthAsian => Some(BodySkinShade::OliveMedium),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodySkinShade {
    #[default]
    MatchEthnicity,
    PorcelainFair,
    Light,
    WarmGolden,
    OliveMedium,
    RichBrown,
    DeepEbony,
}

impl BodySkinShade {
    pub const ALL: [Self; 7] = [
        Self::MatchEthnicity,
        Self::PorcelainFair,
        Self::Light,
        Self::WarmGolden,
        Self::OliveMedium,
        Self::RichBrown,
        Self::DeepEbony,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::MatchEthnicity => "Match Ethnicity",
            Self::PorcelainFair => "Porcelain Fair",
            Self::Light => "Light",
            Self::WarmGolden => "Warm Golden",
            Self::OliveMedium => "Olive / Medium",
            Self::RichBrown => "Rich Brown",
            Self::DeepEbony => "Deep Ebony",
        }
    }

    pub const fn upper_albedo(self, is_male: bool) -> Option<(u64, u64)> {
        if is_male {
            match self {
                Self::MatchEthnicity => None,
                Self::PorcelainFair => Some((0x0004_0662_DAF8_3665, 0x8E98_C5FB_0689_057F)),
                Self::Light => Some((0x371C_B920_4FBA_243A, 0x0BEE_707E_0B75_23EF)),
                Self::WarmGolden => Some((0xE556_BF33_9DDD_2221, 0xB966_7B40_E0D3_54D3)),
                Self::OliveMedium => Some((0x2061_A740_C819_46D2, 0x73B0_ADCA_2DE5_8BEB)),
                Self::RichBrown => Some((0xDA27_41DA_BFC8_C76D, 0xFAC2_D727_2F69_8768)),
                Self::DeepEbony => Some((0x2A8C_B6BB_F72B_14E5, 0x9400_D0B4_D1BC_8F1B)),
            }
        } else {
            match self {
                Self::MatchEthnicity => None,
                Self::PorcelainFair => Some((0xEA09_699E_6BF9_66D8, 0x5E25_4997_3F2E_4663)),
                Self::Light => Some((0xD226_1FF5_75ED_0C50, 0xD226_1FF5_75ED_0C50)),
                Self::WarmGolden => Some((0xE142_8006_16F9_56B4, 0x09A5_7311_DDDE_C1FA)),
                Self::OliveMedium => Some((0xCB95_198F_8A74_CB70, 0x96F2_C7A5_94E9_A3E5)),
                Self::RichBrown => Some((0xD9B0_7C74_70E9_753D, 0xD130_1A55_92BF_22B6)),
                Self::DeepEbony => Some((0xD563_89DE_3FA0_27E5, 0x958E_810A_A52A_64B2)),
            }
        }
    }

    pub const fn lower_albedo(self, is_male: bool) -> Option<(u64, u64)> {
        if is_male {
            match self {
                Self::MatchEthnicity => None,
                Self::PorcelainFair => Some((0x4FE0_EE16_0BB4_0956, 0xB341_689E_AFCC_C45A)),
                Self::Light => Some((0xB5B1_7003_B6FD_F6CA, 0x149F_4A09_284A_AAA8)),
                Self::WarmGolden => Some((0xF84D_1B58_F8C4_4CC9, 0x337D_40A9_E3C8_7A70)),
                Self::OliveMedium => Some((0xD1A5_58C7_FA70_219A, 0xE9F8_57CA_3A44_37AA)),
                Self::RichBrown => Some((0x56AD_5C05_AB16_B81B, 0x7E4A_D11F_38C0_F381)),
                Self::DeepEbony => Some((0x5FC8_BFFD_8039_9189, 0xB713_EDAF_1DA4_1D7C)),
            }
        } else {
            match self {
                Self::MatchEthnicity => None,
                Self::PorcelainFair => Some((0x58BB_F89C_48A2_B1F6, 0xCCED_B4AE_4A2C_1A73)),
                Self::Light => Some((0x02C1_B093_0D8C_1F3F, 0x613A_8007_2ABE_54C4)),
                Self::WarmGolden => Some((0xC5C2_52F1_0374_46B3, 0x53DA_AD3C_B9E2_3528)),
                Self::OliveMedium => Some((0xF108_6533_87CD_FDDD, 0x06C4_F867_D482_A5BF)),
                Self::RichBrown => Some((0x41FC_F2D8_DB95_7998, 0xB5FF_6900_16FC_006B)),
                Self::DeepEbony => Some((0x89C9_F975_701C_0845, 0xAA2E_E03D_CE7B_9668)),
            }
        }
    }

    pub const fn male_genitals_albedo(self) -> Option<u64> {
        match self {
            Self::MatchEthnicity => None,
            Self::PorcelainFair => Some(0xD275_9993_9E20_342F),
            Self::Light => Some(0xBCE4_D91D_A236_89C7),
            Self::WarmGolden => Some(0x270A_1487_560E_55CE),
            Self::OliveMedium => Some(0x0A5E_0AE4_E524_948B),
            Self::RichBrown => Some(0x3559_8434_4645_41B0),
            Self::DeepEbony => Some(0x4642_4E1F_6976_5C64),
        }
    }

    pub const fn to_u8(self) -> u8 {
        match self {
            Self::MatchEthnicity => 0,
            Self::PorcelainFair => 1,
            Self::Light => 2,
            Self::WarmGolden => 3,
            Self::OliveMedium => 4,
            Self::RichBrown => 5,
            Self::DeepEbony => 6,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::PorcelainFair,
            2 => Self::Light,
            3 => Self::WarmGolden,
            4 => Self::OliveMedium,
            5 => Self::RichBrown,
            6 => Self::DeepEbony,
            _ => Self::MatchEthnicity,
        }
    }

    pub const fn default_skin_tone_item(self) -> u32 {
        match self {
            Self::MatchEthnicity => 0,
            Self::PorcelainFair => 0x244D_C378,
            Self::Light => 0x244D_C378,
            Self::WarmGolden => 0x55A0_8B23,
            Self::OliveMedium => 0x989C_4868,
            Self::RichBrown => 0xA5A8_3897,
            Self::DeepEbony => 0xA5A8_3897,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BodyDetails {
    pub cellulite: f32,
    pub stretchmarks_style: StretchmarksStyle,
    pub stretchmarks: f32,
    pub tanlines_style: TanlinesStyle,
    pub tanlines: f32,
    pub pubic_hair_style: PubicHairStyle,
    pub pubic_hair_color: HairColorChoice,
    pub armpit_hair_style: ArmpitHairStyle,
    pub armpit_hair_color: HairColorChoice,
    pub eyebrow_color: HairColorChoice,
    pub body_oil: f32,
    pub body_sweat: f32,
    pub facepaint_style: FacepaintStyle,
    pub facepaint_color: FacepaintColor,
    pub facepaint_finish: FacepaintFinish,
    pub facepaint_opacity: f32,
    pub head_ethnicity: HeadEthnicity,
    pub body_skin_shade: BodySkinShade,
    pub eye_color: EyeColor,
    pub chest_hair_removed: bool,
    pub arm_hair_removed: bool,
    pub leg_hair_removed: bool,
    pub full_body_hair_removed: bool,
}

impl BodyDetails {
    #[inline]
    pub const fn effective_body_skin_shade(&self) -> Option<BodySkinShade> {
        match self.body_skin_shade {
            BodySkinShade::MatchEthnicity => self.head_ethnicity.default_body_skin_shade(),
            explicit => Some(explicit),
        }
    }

    #[inline]
    pub fn is_default(&self) -> bool {
        self.cellulite < 0.005
            && (matches!(self.stretchmarks_style, StretchmarksStyle::Off) || self.stretchmarks < 0.005)
            && (matches!(self.tanlines_style, TanlinesStyle::Off) || self.tanlines < 0.005)
            && matches!(self.pubic_hair_style, PubicHairStyle::Default)
            && matches!(self.pubic_hair_color, HairColorChoice::MatchHead)
            && matches!(self.armpit_hair_style, ArmpitHairStyle::Default)
            && matches!(self.armpit_hair_color, HairColorChoice::MatchHead)
            && matches!(self.eyebrow_color, HairColorChoice::MatchHead)
            && self.body_oil < 0.005
            && self.body_sweat < 0.005
            && (matches!(self.facepaint_style, FacepaintStyle::Off) || self.facepaint_opacity < 0.005)
            && matches!(self.head_ethnicity, HeadEthnicity::Default)
            && matches!(self.body_skin_shade, BodySkinShade::MatchEthnicity)
            && matches!(self.eye_color, EyeColor::Default)
            && !self.chest_hair_removed
            && !self.arm_hair_removed
            && !self.leg_hair_removed
            && !self.full_body_hair_removed
    }

    pub fn pack_u64(&self) -> u64 {
        let cell = (self.cellulite.clamp(0.0, 1.0) * 100.0).round() as u64;
        let sm_style = self.stretchmarks_style.to_u8() as u64;
        let sm_pct = (self.stretchmarks.clamp(0.0, 1.0) * 100.0).round() as u64;
        let tan_style = self.tanlines_style.to_u8() as u64;
        let tan_pct = (self.tanlines.clamp(0.0, 1.0) * 100.0).round() as u64;
        let pub_style = self.pubic_hair_style.to_u8() as u64;
        let pub_col = self.pubic_hair_color.to_u8() as u64;
        let arm_style = self.armpit_hair_style.to_u8() as u64;
        let arm_col = self.armpit_hair_color.to_u8() as u64;
        let oil_pct = (self.body_oil.clamp(0.0, 1.0) * 100.0).round() as u64;
        let sweat_pct = (self.body_sweat.clamp(0.0, 1.0) * 100.0).round() as u64;
        let brow_col = self.eyebrow_color.to_u8() as u64;
        (cell & 0x7F)
            | ((sm_style & 0x7) << 7)
            | ((sm_pct & 0x7F) << 10)
            | ((tan_style & 0x7) << 17)
            | ((tan_pct & 0x7F) << 20)
            | ((pub_style & 0x7) << 27)
            | ((pub_col & 0x1F) << 30)
            | ((arm_style & 0x7) << 35)
            | ((arm_col & 0x1F) << 38)
            | ((oil_pct & 0x7F) << 43)
            | ((sweat_pct & 0x7F) << 50)
            | ((brow_col & 0x1F) << 57)
    }

    #[inline]
    pub fn pack_facepaint_u32(&self) -> u32 {
        let style = self.facepaint_style.to_u8() as u32;
        let op = (self.facepaint_opacity.clamp(0.0, 1.0) * 100.0).round() as u32;
        let col = self.facepaint_color.to_u8() as u32;
        let fin = self.facepaint_finish.to_u8() as u32;
        if style == 0 || op == 0 {
            0
        } else {
            (style & 0xFF) | ((op.min(100) & 0xFF) << 8) | ((col & 0xFF) << 16) | ((fin & 0x0F) << 24)
        }
    }

    #[inline]
    pub fn pack_appearance_u32(&self) -> u32 {
        (self.eye_color.to_u8() as u32)
            | ((self.head_ethnicity.to_u8() as u32) << 8)
            | ((self.body_skin_shade.to_u8() as u32) << 16)
            | ((self.chest_hair_removed as u32) << 24)
            | ((self.leg_hair_removed as u32) << 25)
            | ((self.full_body_hair_removed as u32) << 26)
            | ((self.arm_hair_removed as u32) << 27)
    }

    pub fn unpack_u64(bits: u64) -> Self {
        Self::unpack_all(bits, 0, 0)
    }

    pub fn unpack_parts(bits: u64, fp_bits: u32) -> Self {
        Self::unpack_all(bits, fp_bits, 0)
    }

    pub fn unpack_all(bits: u64, fp_bits: u32, app_bits: u32) -> Self {
        let cell = (bits & 0x7F).min(100) as f32 / 100.0;
        let sm_style = StretchmarksStyle::from_u8(((bits >> 7) & 0x7) as u8);
        let sm_pct = ((bits >> 10) & 0x7F).min(100) as f32 / 100.0;
        let tan_style = TanlinesStyle::from_u8(((bits >> 17) & 0x7) as u8);
        let tan_pct = ((bits >> 20) & 0x7F).min(100) as f32 / 100.0;
        let pub_style = PubicHairStyle::from_u8(((bits >> 27) & 0x7) as u8);
        let pub_col = HairColorChoice::from_u8(((bits >> 30) & 0x1F) as u8);
        let arm_style = ArmpitHairStyle::from_u8(((bits >> 35) & 0x7) as u8);
        let arm_col = HairColorChoice::from_u8(((bits >> 38) & 0x1F) as u8);
        let oil_pct = ((bits >> 43) & 0x7F).min(100) as f32 / 100.0;
        let sweat_pct = ((bits >> 50) & 0x7F).min(100) as f32 / 100.0;
        let brow_col = HairColorChoice::from_u8(((bits >> 57) & 0x1F) as u8);
        let fp_style = FacepaintStyle::from_u8((fp_bits & 0xFF) as u8);
        let fp_op = ((fp_bits >> 8) & 0xFF).min(100) as f32 / 100.0;
        let fp_col = FacepaintColor::from_u8(((fp_bits >> 16) & 0xFF) as u8);
        let fp_fin = FacepaintFinish::from_u8(((fp_bits >> 24) & 0x0F) as u8);
        let eye_color = EyeColor::from_u8((app_bits & 0xFF) as u8);
        let head_ethnicity = HeadEthnicity::from_u8(((app_bits >> 8) & 0xFF) as u8);
        let body_skin_shade = BodySkinShade::from_u8(((app_bits >> 16) & 0xFF) as u8);
        let chest_hair_removed = ((app_bits >> 24) & 1) != 0;
        let leg_hair_removed = ((app_bits >> 25) & 1) != 0;
        let full_body_hair_removed = ((app_bits >> 26) & 1) != 0;
        let arm_hair_removed = ((app_bits >> 27) & 1) != 0;
        Self {
            cellulite: cell,
            stretchmarks_style: sm_style,
            stretchmarks: sm_pct,
            tanlines_style: tan_style,
            tanlines: tan_pct,
            pubic_hair_style: pub_style,
            pubic_hair_color: pub_col,
            armpit_hair_style: arm_style,
            armpit_hair_color: arm_col,
            eyebrow_color: brow_col,
            body_oil: oil_pct,
            body_sweat: sweat_pct,
            facepaint_style: fp_style,
            facepaint_color: fp_col,
            facepaint_finish: fp_fin,
            facepaint_opacity: fp_op,
            head_ethnicity,
            body_skin_shade,
            eye_color,
            chest_hair_removed,
            arm_hair_removed,
            leg_hair_removed,
            full_body_hair_removed,
        }
    }

    #[inline]
    pub fn skin_overlay_sig(&self) -> u64 {
        let bits = self.pack_u64();
        let fp = self.pack_facepaint_u32() as u64;
        (bits & 0x07FF_FFFF) | (((bits >> 43) & 0x7F) << 27) | ((fp & 0x0FFF_FFFF) << 34)
    }

    #[inline]
    pub fn body_hair_sig(&self) -> u32 {
        let bits = self.pack_u64();
        let removed_bits = (self.pack_appearance_u32() >> 24) & 0xF;
        (((bits >> 27) & 0xFFFF) as u32) | ((((bits >> 57) & 0x1F) as u32) << 16) | (removed_bits << 21)
    }

    #[inline]
    pub fn appearance_sig(&self) -> u32 {
        self.pack_appearance_u32() & 0x00FF_FFFF
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LipShapePreset {
    #[default]
    Natural,
    FullPlump,
    PoutyDoll,
    CupidsBow,
    WideFull,
    HeartShaped,
    SubtleThin,
    HeavyFiller,
}

impl LipShapePreset {
    pub const ALL: [Self; 8] = [
        Self::Natural,
        Self::FullPlump,
        Self::PoutyDoll,
        Self::CupidsBow,
        Self::WideFull,
        Self::HeartShaped,
        Self::SubtleThin,
        Self::HeavyFiller,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Natural => "Natural (Stock)",
            Self::FullPlump => "Full & Plump",
            Self::PoutyDoll => "Pouty / Doll",
            Self::CupidsBow => "Cupid's Bow",
            Self::WideFull => "Wide & Full",
            Self::HeartShaped => "Heart-Shaped",
            Self::SubtleThin => "Subtle / Thin",
            Self::HeavyFiller => "Heavy Filler",
        }
    }

    pub const fn values(self, is_male: bool) -> (f32, f32, f32, f32, f32) {
        if is_male {
            match self {
                Self::Natural => (0.0, 0.0, 0.0, 0.0, 0.0),
                Self::FullPlump => (0.45, 0.30, 0.45, 0.10, 0.0),
                Self::PoutyDoll => (0.35, 0.35, 0.40, -0.15, 0.05),
                Self::CupidsBow => (0.25, 0.45, 0.15, 0.0, 0.10),
                Self::WideFull => (0.30, 0.20, 0.30, 0.55, 0.10),
                Self::HeartShaped => (0.30, 0.35, 0.35, -0.25, 0.15),
                Self::SubtleThin => (-0.50, -0.35, -0.35, 0.15, 0.0),
                Self::HeavyFiller => (0.75, 0.60, 0.70, 0.05, 0.0),
            }
        } else {
            match self {
                Self::Natural => (0.0, 0.0, 0.0, 0.0, 0.0),
                Self::FullPlump => (0.65, 0.45, 0.65, 0.10, 0.10),
                Self::PoutyDoll => (0.75, 0.60, 0.80, -0.25, 0.15),
                Self::CupidsBow => (0.45, 0.75, 0.35, 0.05, 0.20),
                Self::WideFull => (0.50, 0.35, 0.45, 0.70, 0.20),
                Self::HeartShaped => (0.60, 0.65, 0.55, -0.35, 0.25),
                Self::SubtleThin => (-0.60, -0.45, -0.45, 0.15, 0.0),
                Self::HeavyFiller => (1.00, 0.90, 1.00, -0.05, 0.10),
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LipSculpt {
    pub preset: LipShapePreset,
    pub fullness: f32,
    pub upper_lip: f32,
    pub lower_lip: f32,
    pub width: f32,
    pub corners: f32,
}

impl LipSculpt {
    #[inline]
    pub fn is_neutral(&self) -> bool {
        self.fullness.abs() < 0.005
            && self.upper_lip.abs() < 0.005
            && self.lower_lip.abs() < 0.005
            && self.width.abs() < 0.005
            && self.corners.abs() < 0.005
    }

    pub fn apply_preset(&mut self, preset: LipShapePreset, is_male: bool) {
        self.preset = preset;
        let (f, u, l, w, c) = preset.values(is_male);
        self.fullness = f;
        self.upper_lip = u;
        self.lower_lip = l;
        self.width = w;
        self.corners = c;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SliderCategory {
    BreastsChest,
    ButtHips,
    WaistAbs,
    LegsArms,
    TorsoProportions,
    MaleAnatomy,
    HyperBones,
}

impl SliderCategory {
    pub const ALL: [SliderCategory; 7] = [
        SliderCategory::BreastsChest,
        SliderCategory::ButtHips,
        SliderCategory::WaistAbs,
        SliderCategory::LegsArms,
        SliderCategory::TorsoProportions,
        SliderCategory::MaleAnatomy,
        SliderCategory::HyperBones,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::BreastsChest => "Breasts & Chest",
            Self::ButtHips => "Butt & Hips",
            Self::WaistAbs => "Waist, Belly & Abs",
            Self::LegsArms => "Legs & Arms",
            Self::TorsoProportions => "Torso & Proportions",
            Self::MaleAnatomy => "Male Anatomy (Jason)",
            Self::HyperBones => "Hyper Bone Sculpt (Extra)",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NativeMorphChannel {
    pub id: &'static str,
    pub label: &'static str,
    pub category: SliderCategory,
    pub female: bool,
    pub male: bool,
    pub expr_hash: u32,
    pub pos_rig_hash: u32,
    pub neg_rig_hash: Option<u32>,
    pub std_min: f32,
    pub std_max: f32,
    pub ext_min: f32,
    pub ext_max: f32,
}

pub const NATIVE_MORPH_CHANNELS: &[NativeMorphChannel] = &[
    NativeMorphChannel {
        id: "gcbreasts",
        label: "Breast Size",
        category: SliderCategory::BreastsChest,
        female: true,
        male: false,
        expr_hash: 0x70B0_D600,
        pos_rig_hash: 0x377B_0101,
        neg_rig_hash: Some(0x48F9_0678),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.2,
    },
    NativeMorphChannel {
        id: "gcbreastheight",
        label: "Breast Height (Perk / Sag)",
        category: SliderCategory::BreastsChest,
        female: true,
        male: false,
        expr_hash: 0xB51B_08C2,
        pos_rig_hash: 0xF9BC_636E,
        neg_rig_hash: Some(0x12B6_DD5F),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.5,
        ext_max: 1.5,
    },
    NativeMorphChannel {
        id: "gcbreastspacing",
        label: "Breast Spacing (Close / Wide)",
        category: SliderCategory::BreastsChest,
        female: true,
        male: false,
        expr_hash: 0x2651_EB30,
        pos_rig_hash: 0xB3E7_142F,
        neg_rig_hash: Some(0x36C8_00C8),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.5,
        ext_max: 1.5,
    },
    NativeMorphChannel {
        id: "gccleavage",
        label: "Cleavage / Push-Up",
        category: SliderCategory::BreastsChest,
        female: true,
        male: false,
        expr_hash: 0x046F_C973,
        pos_rig_hash: 0xF9DC_7B4C,
        neg_rig_hash: Some(0xC771_7EDF),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcplasticbreasts",
        label: "Breast Roundness / Implants",
        category: SliderCategory::BreastsChest,
        female: true,
        male: false,
        expr_hash: 0xB0EA_E798,
        pos_rig_hash: 0x8A7D_0C78,
        neg_rig_hash: Some(0xB2EF_CB7F),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcchestheight",
        label: "Chest Height",
        category: SliderCategory::BreastsChest,
        female: true,
        male: true,
        expr_hash: 0xBD1A_803C,
        pos_rig_hash: 0xA064_C82B,
        neg_rig_hash: Some(0x9B89_A2B0),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.4,
        ext_max: 1.4,
    },
    NativeMorphChannel {
        id: "gcweightchest",
        label: "Chest Fullness / Volume",
        category: SliderCategory::BreastsChest,
        female: true,
        male: true,
        expr_hash: 0x4C36_E931,
        pos_rig_hash: 0xFBC1_8785,
        neg_rig_hash: Some(0x4716_4EB7),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.0,
    },
    NativeMorphChannel {
        id: "gcmusclechest",
        label: "Chest / Pecs Muscle",
        category: SliderCategory::BreastsChest,
        female: true,
        male: true,
        expr_hash: 0xACC9_E540,
        pos_rig_hash: 0xF8CA_1901,
        neg_rig_hash: Some(0xDBA5_F186),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcbutt",
        label: "Butt Shape / Projection",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x6771_D74B,
        pos_rig_hash: 0x5A50_2AE2,
        neg_rig_hash: Some(0xCCD0_4271),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.2,
    },
    NativeMorphChannel {
        id: "gcweightbutt",
        label: "Butt Size / Fullness",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x7D60_5FDC,
        pos_rig_hash: 0xB65F_7951,
        neg_rig_hash: Some(0x1D70_BFC2),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.2,
    },
    NativeMorphChannel {
        id: "gcmusclebutt",
        label: "Glute Muscle / Lift",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x1342_F586,
        pos_rig_hash: 0x2267_FEEB,
        neg_rig_hash: Some(0xC9A0_21C1),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gchipwidth",
        label: "Hip Width",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x7081_0061,
        pos_rig_hash: 0x6C83_D62B,
        neg_rig_hash: Some(0x5FEE_9DBE),
        std_min: -0.5,
        std_max: 1.0,
        ext_min: -1.0,
        ext_max: 2.0,
    },
    NativeMorphChannel {
        id: "gchipheight",
        label: "Hip Height",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x6D8A_C802,
        pos_rig_hash: 0xA64A_2B22,
        neg_rig_hash: Some(0xEE16_A69C),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.4,
        ext_max: 1.4,
    },
    NativeMorphChannel {
        id: "gcweighthip",
        label: "Hip Curves / Volume",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x15D0_A4A8,
        pos_rig_hash: 0x0978_BF99,
        neg_rig_hash: Some(0x596B_89F1),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.2,
    },
    NativeMorphChannel {
        id: "gcmusclehip",
        label: "Hip Muscle",
        category: SliderCategory::ButtHips,
        female: true,
        male: true,
        expr_hash: 0x2BAE_83F2,
        pos_rig_hash: 0xFC1A_AED3,
        neg_rig_hash: Some(0xD480_A9EE),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.6,
    },
    NativeMorphChannel {
        id: "gcweightmuffin",
        label: "Waist Width (Neg=Snatched)",
        category: SliderCategory::WaistAbs,
        female: true,
        male: true,
        expr_hash: 0xDE96_EAB6,
        pos_rig_hash: 0xB0C8_1E7F,
        neg_rig_hash: Some(0x9FFE_C641),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.6,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightbelly",
        label: "Belly (Neg=Flat, Pos=Full)",
        category: SliderCategory::WaistAbs,
        female: true,
        male: true,
        expr_hash: 0x3CE4_43F0,
        pos_rig_hash: 0xEFC8_58C0,
        neg_rig_hash: Some(0x74A5_940E),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.4,
        ext_max: 2.0,
    },
    NativeMorphChannel {
        id: "gcmusclebelly",
        label: "Abs / Core Sculpt",
        category: SliderCategory::WaistAbs,
        female: true,
        male: true,
        expr_hash: 0x9E38_A73E,
        pos_rig_hash: 0x860A_629A,
        neg_rig_hash: Some(0x561A_14CC),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmusclemuffin",
        label: "Obliques / Side Abs",
        category: SliderCategory::WaistAbs,
        female: true,
        male: true,
        expr_hash: 0x020F_BAE0,
        pos_rig_hash: 0x3F08_8CD7,
        neg_rig_hash: Some(0x0CCC_E700),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightthigh",
        label: "Thigh Thickness / Curves",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x8AB1_6CDE,
        pos_rig_hash: 0x525A_6395,
        neg_rig_hash: Some(0x7636_CA63),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.0,
    },
    NativeMorphChannel {
        id: "gcmusclethigh",
        label: "Thigh / Quad Muscle",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x5E04_6BF7,
        pos_rig_hash: 0x9E37_DC2E,
        neg_rig_hash: Some(0xEE5E_FE7C),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightcalf",
        label: "Calf Volume",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x04C1_466F,
        pos_rig_hash: 0x4C92_B04A,
        neg_rig_hash: Some(0xB392_5C52),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 2.2,
    },
    NativeMorphChannel {
        id: "gcmusclecalf",
        label: "Calf Muscle",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x38E8_3680,
        pos_rig_hash: 0x798A_A11F,
        neg_rig_hash: Some(0xE678_1BB4),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 2.5,
    },
    NativeMorphChannel {
        id: "gcweightupperarm",
        label: "Upper Arm Fullness",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x488A_AFC9,
        pos_rig_hash: 0xC8A4_1369,
        neg_rig_hash: Some(0x5A70_29E5),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmuscleupperarm",
        label: "Upper Arm Muscle",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x7F76_781D,
        pos_rig_hash: 0x3765_7A6B,
        neg_rig_hash: Some(0x7C25_E2B8),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmusclebiceps",
        label: "Biceps Peak",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0xC88F_0058,
        pos_rig_hash: 0xC0FD_5915,
        neg_rig_hash: Some(0x6DB5_E9A1),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmuscletriceps",
        label: "Triceps Definition",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x0C63_8D39,
        pos_rig_hash: 0xA981_E727,
        neg_rig_hash: Some(0x0D3E_1127),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightforearm",
        label: "Forearm Fullness",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0xD58E_F471,
        pos_rig_hash: 0x7E5F_130B,
        neg_rig_hash: Some(0x49C5_AC98),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmuscleforearm",
        label: "Forearm Muscle",
        category: SliderCategory::LegsArms,
        female: true,
        male: true,
        expr_hash: 0x10E5_DBA7,
        pos_rig_hash: 0x33C4_E1EA,
        neg_rig_hash: Some(0xA4B7_8DE6),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightshoulder",
        label: "Shoulder Width / Mass",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0x4FA3_7EEA,
        pos_rig_hash: 0x6D82_64CA,
        neg_rig_hash: Some(0xFB03_9566),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmuscleshoulder",
        label: "Shoulder / Deltoid Muscle",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0xF499_2B1F,
        pos_rig_hash: 0xAB82_DA7B,
        neg_rig_hash: Some(0xD986_861D),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightback",
        label: "Back Fullness",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0x8D9F_6ACF,
        pos_rig_hash: 0x722B_3991,
        neg_rig_hash: Some(0xE794_22CF),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcmuscleback",
        label: "Back / Lats Muscle",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0x9CE1_3CA4,
        pos_rig_hash: 0x083E_8443,
        neg_rig_hash: Some(0x54E5_2E85),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcweightneck",
        label: "Neck Thickness",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0x9CED_FC34,
        pos_rig_hash: 0x3346_33C1,
        neg_rig_hash: Some(0xEFC4_DBFF),
        std_min: -1.0,
        std_max: 1.0,
        ext_min: -1.2,
        ext_max: 1.6,
    },
    NativeMorphChannel {
        id: "gcmuscleneck",
        label: "Neck / Traps Muscle",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: true,
        expr_hash: 0xAF12_3D68,
        pos_rig_hash: 0x97D1_11CF,
        neg_rig_hash: Some(0x260C_5EFD),
        std_min: 0.0,
        std_max: 1.0,
        ext_min: 0.0,
        ext_max: 1.8,
    },
    NativeMorphChannel {
        id: "gcheadscale",
        label: "Head Scale",
        category: SliderCategory::TorsoProportions,
        female: true,
        male: false,
        expr_hash: 0xE7B0_939B,
        pos_rig_hash: 0x9C97_8205,
        neg_rig_hash: None,
        std_min: -0.5,
        std_max: 0.5,
        ext_min: -0.8,
        ext_max: 0.8,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoneSculpt {
    pub penis_length: f32,
    pub penis_girth: f32,
    pub penis_head: f32,
    pub scrotum_size: f32,
    pub breast_bone_scale: f32,
    pub butt_bone_scale: f32,
    pub waist_bone_scale: f32,
    pub thigh_bone_scale: f32,
    pub calf_bone_scale: f32,
}

impl Default for BoneSculpt {
    fn default() -> Self {
        Self {
            penis_length: 1.0,
            penis_girth: 1.0,
            penis_head: 1.0,
            scrotum_size: 1.0,
            breast_bone_scale: 1.0,
            butt_bone_scale: 1.0,
            waist_bone_scale: 1.0,
            thigh_bone_scale: 1.0,
            calf_bone_scale: 1.0,
        }
    }
}

impl BoneSculpt {
    pub fn is_neutral(&self) -> bool {
        (self.penis_length - 1.0).abs() < 0.005
            && (self.penis_girth - 1.0).abs() < 0.005
            && (self.penis_head - 1.0).abs() < 0.005
            && (self.scrotum_size - 1.0).abs() < 0.005
            && (self.breast_bone_scale - 1.0).abs() < 0.005
            && (self.butt_bone_scale - 1.0).abs() < 0.005
            && (self.waist_bone_scale - 1.0).abs() < 0.005
            && (self.thigh_bone_scale - 1.0).abs() < 0.005
            && (self.calf_bone_scale - 1.0).abs() < 0.005
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BodyPreset {
    pub schema_version: u32,
    pub name: String,
    pub author: String,
    pub gender: BodyGender,
    pub description: String,
    pub uncapped: bool,
    pub normal_tier: NormalTier,
    pub skin_wetness: f32,
    pub normal_strength: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_skin_normal: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cbbe_sliders: BTreeMap<String, f32>,
    pub morphs: BTreeMap<String, f32>,
    pub bones: BoneSculpt,
    #[serde(default)]
    pub details: BodyDetails,
    #[serde(default)]
    pub lips: LipSculpt,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grooming: BTreeMap<String, String>,
}

impl Default for BodyPreset {
    fn default() -> Self {
        Self::stock("Vanilla Stock", BodyGender::Universal)
    }
}

impl BodyPreset {
    pub fn stock(name: impl Into<String>, gender: BodyGender) -> Self {
        Self {
            schema_version: 1,
            name: name.into(),
            author: "VI Body Studio".into(),
            gender,
            description: "Neutral baseline — preserves character stock shape.".into(),
            uncapped: false,
            normal_tier: NormalTier::Auto,
            skin_wetness: 0.0,
            normal_strength: 1.0,
            custom_skin_normal: None,
            cbbe_sliders: BTreeMap::new(),
            morphs: BTreeMap::new(),
            bones: BoneSculpt::default(),
            details: BodyDetails::default(),
            lips: LipSculpt::default(),
            grooming: BTreeMap::new(),
        }
    }

    pub fn vanilla_character(slot: CharacterSlot) -> Self {
        let gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
        let mut p = Self::stock(format!("{} Stock (Look 0)", slot.display_name()), gender);
        p.author = "Rockstar GTA VI Look 0".into();
        match slot {
            CharacterSlot::Mandy => {
                p.description = "Literal GTA VI Mandy Look 0 (0xde172cc1) native body-shape preset.".into();
                p.set_morph("gchipwidth", 0.60);
                p.set_morph("gcbreasts", 0.40);
                p.set_morph("gcmusclebutt", 0.40);
                p.set_morph("gcweightbutt", 0.20);
                p.set_morph("gcchestheight", -0.60);
                p.set_morph("gcbreastheight", -0.40);
                p.set_morph("gcweightcalf", 0.20);
                p.set_morph("gcweighthip", 0.20);
                p.set_morph("gcweightthigh", 0.40);
                for id in [
                    "gcmusclechest",
                    "gcmusclehip",
                    "gcmusclebelly",
                    "gcmusclemuffin",
                    "gcmuscleupperarm",
                    "gcmusclebiceps",
                    "gcmuscletriceps",
                    "gcmuscleforearm",
                    "gcmuscleshoulder",
                    "gcmuscleback",
                    "gcmuscleneck",
                ] {
                    p.set_morph(id, 0.20);
                }
            }
            CharacterSlot::Vicky => {
                p.description = "Literal GTA VI Vicky Look 0 (0x4858a4fc) native body-shape preset.".into();
                p.set_morph("gcbreasts", 0.70);
                p.set_morph("gcweightbutt", 0.40);
                p.set_morph("gcweighthip", -0.40);
                p.set_morph("gcweightmuffin", -0.40);
                p.set_morph("gcchestheight", -0.40);
                p.set_morph("gcweightupperarm", -0.20);
                p.set_morph("gcweightforearm", -0.20);
                p.set_morph("gcbreastspacing", 0.20);
                p.set_morph("gcheadscale", 0.08);
            }
            CharacterSlot::Lucia => {
                p.description = "Literal GTA VI Lucia Look 0 (0x04ae0608) native fr1 (1.72m) reference shape.".into();
            }
            CharacterSlot::Jason => {
                p.description = "Literal GTA VI Jason Look 0 (0xd9d8598e) native mr1 (1.82m) reference shape.".into();
            }
        }
        p
    }

    pub fn get_morph(&self, id: &str) -> f32 {
        self.morphs.get(id).copied().unwrap_or(0.0)
    }

    pub fn set_morph(&mut self, id: &str, value: f32) {
        if !value.is_finite() || value.abs() < 1e-4 {
            self.morphs.remove(id);
        } else {
            self.morphs.insert(id.to_owned(), (value * 1000.0).round() / 1000.0);
        }
    }

    pub fn resolved_normal_tier(&self) -> NormalTier {
        match self.normal_tier {
            NormalTier::Auto => {
                let abs = self.get_morph("gcmusclebelly").max(self.get_morph("gcmusclechest"));
                let avg_muscle = (self.get_morph("gcmusclebelly")
                    + self.get_morph("gcmusclechest")
                    + self.get_morph("gcmuscleback")
                    + self.get_morph("gcmuscleupperarm"))
                    * 0.25;
                let fat =
                    (self.get_morph("gcweightbelly") + self.get_morph("gcweightmuffin") + self.get_morph("gcweightchest")) / 3.0;
                if fat >= 0.65 && abs < 0.65 {
                    NormalTier::Heavy
                } else if avg_muscle >= 0.95 {
                    NormalTier::Bodybuilder
                } else if avg_muscle >= 0.80 {
                    NormalTier::Ripped
                } else if abs >= 0.70 || avg_muscle >= 0.65 {
                    NormalTier::SixPackAbs
                } else if abs >= 0.35 || avg_muscle >= 0.35 {
                    NormalTier::Athletic
                } else {
                    NormalTier::Smooth
                }
            }
            explicit => explicit,
        }
    }

    pub fn has_any_face_data(&self) -> bool {
        (!matches!(self.details.facepaint_style, FacepaintStyle::Off) && self.details.facepaint_opacity >= 0.005)
            || !matches!(self.details.eyebrow_color, HairColorChoice::MatchHead)
            || !matches!(self.details.head_ethnicity, HeadEthnicity::Default)
            || !matches!(self.details.body_skin_shade, BodySkinShade::MatchEthnicity)
            || !matches!(self.details.eye_color, EyeColor::Default)
            || !self.lips.is_neutral()
            || !self.grooming.is_empty()
    }

    pub fn apply_body_only_from(&mut self, src: &BodyPreset) {
        self.name = src.name.clone();
        self.author = src.author.clone();
        self.description = src.description.clone();
        self.uncapped = src.uncapped;
        self.normal_tier = src.normal_tier;
        self.skin_wetness = src.skin_wetness;
        self.normal_strength = src.normal_strength;
        self.custom_skin_normal = src.custom_skin_normal.clone();
        self.cbbe_sliders = src.cbbe_sliders.clone();
        self.morphs = src.morphs.clone();
        self.bones = src.bones;
        self.details.cellulite = src.details.cellulite;
        self.details.stretchmarks_style = src.details.stretchmarks_style;
        self.details.stretchmarks = src.details.stretchmarks;
        self.details.tanlines_style = src.details.tanlines_style;
        self.details.tanlines = src.details.tanlines;
        self.details.pubic_hair_style = src.details.pubic_hair_style;
        self.details.pubic_hair_color = src.details.pubic_hair_color;
        self.details.armpit_hair_style = src.details.armpit_hair_style;
        self.details.armpit_hair_color = src.details.armpit_hair_color;
        self.details.body_oil = src.details.body_oil;
        self.details.body_sweat = src.details.body_sweat;
        self.details.chest_hair_removed = src.details.chest_hair_removed;
        self.details.arm_hair_removed = src.details.arm_hair_removed;
        self.details.leg_hair_removed = src.details.leg_hair_removed;
        self.details.full_body_hair_removed = src.details.full_body_hair_removed;
    }

    pub fn clear_body_to_stock(&mut self) {
        let stock = Self::stock("Vanilla Stock", self.gender);
        self.apply_body_only_from(&stock);
    }

    pub fn apply_face_from(&mut self, face: &FacePreset) {
        self.details.facepaint_style = face.facepaint_style;
        self.details.facepaint_color = face.facepaint_color;
        self.details.facepaint_finish = face.facepaint_finish;
        self.details.facepaint_opacity = face.facepaint_opacity;
        self.details.eyebrow_color = face.eyebrow_color;
        self.details.head_ethnicity = face.head_ethnicity;
        self.details.body_skin_shade = face.body_skin_shade;
        self.details.eye_color = face.eye_color;
        self.lips = face.lips;
        self.grooming = face.grooming.clone();
    }

    pub fn clear_face_to_stock(&mut self) {
        self.details.facepaint_style = FacepaintStyle::Off;
        self.details.facepaint_color = FacepaintColor::Default;
        self.details.facepaint_finish = FacepaintFinish::Glossy;
        self.details.facepaint_opacity = 0.0;
        self.details.eyebrow_color = HairColorChoice::MatchHead;
        self.details.head_ethnicity = HeadEthnicity::Default;
        self.details.body_skin_shade = BodySkinShade::MatchEthnicity;
        self.details.eye_color = EyeColor::Default;
        self.lips = LipSculpt::default();
        self.grooming.clear();
    }

    pub fn is_vanilla_passthrough(&self) -> bool {
        self.morphs.is_empty()
            && self.bones.is_neutral()
            && self.lips.is_neutral()
            && self.details.is_default()
            && self.grooming.is_empty()
            && matches!(self.normal_tier, NormalTier::Auto)
    }

    pub fn is_body_vanilla_passthrough(&self) -> bool {
        let mut copy = self.clone();
        copy.clear_face_to_stock();
        copy.is_vanilla_passthrough()
    }

    pub fn is_compatible_with_gender(&self, is_male: bool) -> bool {
        match self.gender {
            BodyGender::Female => !is_male,
            BodyGender::Male => is_male,
            BodyGender::Universal => {
                let has_male_bones = (self.bones.penis_length - 1.0).abs() >= 0.005
                    || (self.bones.penis_girth - 1.0).abs() >= 0.005
                    || (self.bones.penis_head - 1.0).abs() >= 0.005
                    || (self.bones.scrotum_size - 1.0).abs() >= 0.005;
                let lower = self.name.trim().to_ascii_lowercase();
                let named_male = lower.starts_with("jason ") || lower == "jason" || lower.contains("himbo");
                if has_male_bones || named_male {
                    return is_male;
                }
                let has_female_chest = self.get_morph("gcbreasts").abs() >= 0.005
                    || self.get_morph("gccleavage").abs() >= 0.005
                    || self.get_morph("gcplasticbreasts").abs() >= 0.005
                    || (self.bones.breast_bone_scale - 1.0).abs() >= 0.005;
                if has_female_chest {
                    return !is_male;
                }
                true
            }
        }
    }

    #[inline]
    pub fn is_compatible_with(&self, slot: CharacterSlot) -> bool {
        self.is_compatible_with_gender(slot.is_male())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FacePreset {
    pub schema_version: u32,
    pub name: String,
    pub author: String,
    pub gender: BodyGender,
    pub description: String,
    pub facepaint_style: FacepaintStyle,
    pub facepaint_color: FacepaintColor,
    pub facepaint_finish: FacepaintFinish,
    pub facepaint_opacity: f32,
    pub eyebrow_color: HairColorChoice,
    pub head_ethnicity: HeadEthnicity,
    pub body_skin_shade: BodySkinShade,
    pub eye_color: EyeColor,
    pub lips: LipSculpt,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub grooming: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_face_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_hair_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_body_key: Option<String>,
}

impl Default for FacePreset {
    fn default() -> Self {
        Self::stock("Default Face", BodyGender::Universal)
    }
}

impl FacePreset {
    pub fn stock(name: impl Into<String>, gender: BodyGender) -> Self {
        Self {
            schema_version: 1,
            name: name.into(),
            author: "VI Body Studio".into(),
            gender,
            description: "Custom face & head look preset.".into(),
            facepaint_style: FacepaintStyle::Off,
            facepaint_color: FacepaintColor::Default,
            facepaint_finish: FacepaintFinish::Glossy,
            facepaint_opacity: 0.0,
            eyebrow_color: HairColorChoice::MatchHead,
            head_ethnicity: HeadEthnicity::Default,
            body_skin_shade: BodySkinShade::MatchEthnicity,
            eye_color: EyeColor::Default,
            lips: LipSculpt::default(),
            grooming: BTreeMap::new(),
            char_face_key: None,
            char_hair_key: None,
            char_body_key: None,
        }
    }

    pub fn from_draft(
        name: impl Into<String>,
        slot: CharacterSlot,
        draft: &BodyPreset,
        grooming: BTreeMap<String, String>,
    ) -> Self {
        let gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
        Self {
            schema_version: 1,
            name: name.into(),
            author: "Custom (In-Game)".into(),
            gender,
            description: format!("Custom face preset created in-game for {}.", slot.display_name()),
            facepaint_style: draft.details.facepaint_style,
            facepaint_color: draft.details.facepaint_color,
            facepaint_finish: draft.details.facepaint_finish,
            facepaint_opacity: draft.details.facepaint_opacity,
            eyebrow_color: draft.details.eyebrow_color,
            head_ethnicity: draft.details.head_ethnicity,
            body_skin_shade: draft.details.body_skin_shade,
            eye_color: draft.details.eye_color,
            lips: draft.lips,
            grooming,
            char_face_key: None,
            char_hair_key: None,
            char_body_key: None,
        }
    }

    pub fn is_neutral(&self) -> bool {
        (matches!(self.facepaint_style, FacepaintStyle::Off) || self.facepaint_opacity < 0.005)
            && matches!(self.eyebrow_color, HairColorChoice::MatchHead)
            && matches!(self.head_ethnicity, HeadEthnicity::Default)
            && matches!(self.body_skin_shade, BodySkinShade::MatchEthnicity)
            && matches!(self.eye_color, EyeColor::Default)
            && self.lips.is_neutral()
            && self.grooming.is_empty()
            && self.char_face_key.is_none()
            && self.char_hair_key.is_none()
            && self.char_body_key.is_none()
    }

    #[inline]
    pub fn is_compatible_with_gender(&self, is_male: bool) -> bool {
        match self.gender {
            BodyGender::Female => !is_male,
            BodyGender::Male => is_male,
            BodyGender::Universal => true,
        }
    }

    #[inline]
    pub fn is_compatible_with(&self, slot: CharacterSlot) -> bool {
        self.is_compatible_with_gender(slot.is_male())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CharacterAssignments {
    pub schema_version: u32,
    pub enabled: bool,
    pub apply_to_npcs: bool,
    pub revision: u64,
    pub characters: BTreeMap<String, String>,
    #[serde(default)]
    pub face_presets: BTreeMap<String, String>,
}

impl Default for CharacterAssignments {
    fn default() -> Self {
        let mut characters = BTreeMap::new();
        let mut face_presets = BTreeMap::new();
        for c in CharacterSlot::ALL {
            characters.insert(c.id().to_owned(), String::new());
            face_presets.insert(c.id().to_owned(), String::new());
        }
        Self { schema_version: 1, enabled: true, apply_to_npcs: true, revision: 1, characters, face_presets }
    }
}

impl CharacterAssignments {
    pub fn preset_for(&self, slot: CharacterSlot) -> &str {
        self.characters.get(slot.id()).map(String::as_str).unwrap_or("")
    }

    pub fn set_preset(&mut self, slot: CharacterSlot, slug: impl Into<String>) {
        self.characters.insert(slot.id().to_owned(), slug.into());
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn face_preset_for(&self, slot: CharacterSlot) -> &str {
        self.face_presets.get(slot.id()).map(String::as_str).unwrap_or("")
    }

    pub fn set_face_preset(&mut self, slot: CharacterSlot, slug: impl Into<String>) {
        self.face_presets.insert(slot.id().to_owned(), slug.into());
        self.revision = self.revision.wrapping_add(1);
    }
}

pub fn slugify(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_us = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_us = false;
        } else if !prev_us && !out.is_empty() {
            out.push('_');
            prev_us = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() { "custom_preset".into() } else { out }
}

pub fn builtin_starter_presets() -> Vec<(String, BodyPreset)> {
    let mut out = Vec::new();

    {
        let mut p = BodyPreset::stock("CBBE Curvy Hourglass", BodyGender::Female);
        p.description = "Classic CBBE curvy silhouette: fuller bust, snatched waist, wide hips & lifted glutes.".into();
        p.normal_tier = NormalTier::Auto;
        p.set_morph("gcbreasts", 0.85);
        p.set_morph("gcplasticbreasts", 0.25);
        p.set_morph("gcbreastheight", 0.20);
        p.set_morph("gcbreastspacing", -0.20);
        p.set_morph("gccleavage", 0.45);
        p.set_morph("gcbutt", 0.05);
        p.set_morph("gcweightbutt", 0.40);
        p.set_morph("gcmusclebutt", 0.85);
        p.set_morph("gchipwidth", 0.80);
        p.set_morph("gcweighthip", 0.65);
        p.set_morph("gcweightthigh", 0.60);
        p.set_morph("gcweightmuffin", -0.20);
        p.set_morph("gcweightbelly", -0.45);
        p.set_morph("gcmusclebelly", 0.25);
        out.push(("cbbe_curvy_hourglass".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Fit Athletic Six-Pack", BodyGender::Female);
        p.description = "Toned athletic physique with defined six-pack abs, firm glutes & lean waist.".into();
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcbreasts", 0.45);
        p.set_morph("gcbreastheight", 0.40);
        p.set_morph("gcbutt", 0.25);
        p.set_morph("gcmusclebutt", 0.90);
        p.set_morph("gchipwidth", 0.35);
        p.set_morph("gcweightmuffin", -0.50);
        p.set_morph("gcweightbelly", -0.70);
        p.set_morph("gcmusclebelly", 0.95);
        p.set_morph("gcmusclemuffin", 0.85);
        p.set_morph("gcmusclethigh", 0.75);
        p.set_morph("gcmusclecalf", 0.65);
        p.set_morph("gcmuscleupperarm", 0.55);
        p.set_morph("gcmusclebiceps", 0.60);
        p.set_morph("gcmuscleshoulder", 0.55);
        p.set_morph("gcmuscleback", 0.65);
        out.push(("fit_athletic_sixpack".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Lucia Steroid Bodybuilder (Lv5)", BodyGender::Female);
        p.author = "Rockstar GTA VI (Lv5 Steroid Kit)".into();
        p.description = "Exact retail GTA VI Chapter 4 'Making Gainz' Muscle Level 5 steroid physique (kit 0x60b2aa8f) + native 0x88b37d85 Bodybuilder vascular normal maps.".into();
        p.normal_tier = NormalTier::Bodybuilder;
        p.set_morph("gcbreasts", -0.30);
        p.set_morph("gcbreastheight", 0.40);
        p.set_morph("gcweightbutt", 0.08);
        p.set_morph("gcweighthip", 0.20);
        p.set_morph("gcweightthigh", 0.10);
        p.set_morph("gcweightupperarm", -0.40);
        p.set_morph("gcmuscleback", 1.00);
        p.set_morph("gcmusclebelly", 1.00);
        p.set_morph("gcmusclemuffin", 1.00);
        p.set_morph("gcmusclecalf", 1.00);
        p.set_morph("gcmusclethigh", 0.70);
        p.set_morph("gcmusclebutt", 0.60);
        p.set_morph("gcmuscleneck", 0.60);
        p.set_morph("gcmuscleupperarm", 0.60);
        p.set_morph("gcmuscleshoulder", 0.50);
        p.set_morph("gcmuscleforearm", 0.50);
        p.set_morph("gcmusclechest", 0.25);
        out.push(("lucia_steroid_bodybuilder_lv5".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Female Jacked Bodybuilder", BodyGender::Female);
        p.description = "Extreme buff female bodybuilder silhouette: massive cut quads, wide delts & lats, thick muscular arms, razor-sharp six-pack abs & Lv5 vascularity.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Bodybuilder;
        p.set_morph("gcbreasts", 0.35);
        p.set_morph("gcbreastheight", 0.30);
        p.set_morph("gcmusclechest", 0.85);
        p.set_morph("gcmuscleshoulder", 1.25);
        p.set_morph("gcweightshoulder", 0.60);
        p.set_morph("gcmuscleback", 1.25);
        p.set_morph("gcweightback", 0.35);
        p.set_morph("gcmuscleneck", 0.90);
        p.set_morph("gcweightneck", 0.25);
        p.set_morph("gcmuscleupperarm", 1.30);
        p.set_morph("gcweightupperarm", 0.30);
        p.set_morph("gcmuscletriceps", 1.00);
        p.set_morph("gcmuscleforearm", 1.05);
        p.set_morph("gcweightforearm", 0.25);
        p.set_morph("gcmusclebelly", 1.15);
        p.set_morph("gcmusclemuffin", 1.10);
        p.set_morph("gcweightbelly", -0.30);
        p.set_morph("gcweightmuffin", -0.30);
        p.set_morph("gcmusclebutt", 1.05);
        p.set_morph("gcweightbutt", 0.30);
        p.set_morph("gchipwidth", 0.40);
        p.set_morph("gcmusclethigh", 1.35);
        p.set_morph("gcweightthigh", 0.55);
        p.set_morph("gcmusclecalf", 1.10);
        p.set_morph("gcweightcalf", 0.30);
        out.push(("female_jacked_bodybuilder".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Bombshell Voluptuous", BodyGender::Female);
        p.description =
            "Ultra-curvy bombshell preset pushing the game's native rig cleanly without pelvis shelf distortion.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Auto;
        p.set_morph("gcbreasts", 1.10);
        p.set_morph("gcplasticbreasts", 0.40);
        p.set_morph("gcbreastheight", 0.25);
        p.set_morph("gcbreastspacing", -0.25);
        p.set_morph("gccleavage", 0.70);
        p.set_morph("gcbutt", 0.10);
        p.set_morph("gcweightbutt", 0.50);
        p.set_morph("gcmusclebutt", 1.00);
        p.set_morph("gchipwidth", 1.00);
        p.set_morph("gcweighthip", 0.90);
        p.set_morph("gcweightthigh", 0.85);
        p.set_morph("gcweightmuffin", -0.15);
        p.set_morph("gcweightbelly", -0.40);
        p.bones.breast_bone_scale = 1.03;
        p.bones.butt_bone_scale = 1.00;
        out.push(("bombshell_voluptuous".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Slim Petite", BodyGender::Female);
        p.description = "Slender, petite frame with light curves and narrow waist.".into();
        p.normal_tier = NormalTier::Smooth;
        p.set_morph("gcbreasts", 0.15);
        p.set_morph("gcbreastheight", 0.35);
        p.set_morph("gcweightbutt", -0.20);
        p.set_morph("gcweighthip", -0.25);
        p.set_morph("gcweightthigh", -0.35);
        p.set_morph("gcweightmuffin", -0.60);
        p.set_morph("gcweightbelly", -0.65);
        p.set_morph("gcweightupperarm", -0.35);
        p.set_morph("gcweightshoulder", -0.30);
        out.push(("slim_petite".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Thick & Soft Curves", BodyGender::Female);
        p.description = "Full-figured curvy preset using the game's heavy female morphs & normal maps cleanly.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcbreasts", 1.05);
        p.set_morph("gcweightchest", 0.80);
        p.set_morph("gcbutt", 0.25);
        p.set_morph("gcweightbutt", 0.90);
        p.set_morph("gchipwidth", 0.90);
        p.set_morph("gcweighthip", 1.05);
        p.set_morph("gcweightthigh", 1.05);
        p.set_morph("gcweightcalf", 0.80);
        p.set_morph("gcweightbelly", 0.75);
        p.set_morph("gcweightmuffin", 0.75);
        p.set_morph("gcweightupperarm", 0.65);
        p.set_morph("gcweightback", 0.80);
        out.push(("thick_soft_curves".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Raina (Plus-Size XXL-Fit)", BodyGender::Female);
        p.author = "VI Body Studio (fr1 Plus-Size Fit)".into();
        p.description = "Plus-size XXL female proportions inspired by Raina (cs_raina_koleva) built on Lucia's fr1 rig with Heavy normal maps so 100% of regular Wardrobe clothes refit cleanly.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcbreasts", 1.35);
        p.set_morph("gcweightchest", 1.20);
        p.set_morph("gcbutt", 0.45);
        p.set_morph("gcweightbutt", 1.30);
        p.set_morph("gchipwidth", 1.15);
        p.set_morph("gcweighthip", 1.35);
        p.set_morph("gcweightthigh", 1.35);
        p.set_morph("gcweightcalf", 1.10);
        p.set_morph("gcweightbelly", 1.25);
        p.set_morph("gcweightmuffin", 1.20);
        p.set_morph("gcweightupperarm", 1.05);
        p.set_morph("gcweightforearm", 0.90);
        p.set_morph("gcweightback", 1.15);
        p.set_morph("gcweightshoulder", 0.90);
        p.set_morph("gcweightneck", 0.85);
        out.push(("lucia_npc_raina_plus_size".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Fit Fantasy Body v3 - Preset", BodyGender::Female);
        p.author = "Imported from Skyrim (CBBE 3BBB Body Amazing)".into();
        p.description =
            "Calibrated 1:1 from Skyrim BodySlide XML preset 'Fit Fantasy Body v3 - Preset' (set: CBBE 3BBB Body Amazing)."
                .into();
        p.normal_tier = NormalTier::Auto;
        p.set_morph("gcbreastheight", 0.206);
        p.set_morph("gcbreasts", 0.756);
        p.set_morph("gcbreastspacing", 0.053);
        p.set_morph("gcchestheight", -0.074);
        p.set_morph("gchipheight", -0.036);
        p.set_morph("gcmusclebiceps", 0.16);
        p.set_morph("gcmusclebutt", 0.658);
        p.set_morph("gcmuscletriceps", 0.11);
        p.set_morph("gcmuscleupperarm", 0.14);
        p.set_morph("gcplasticbreasts", 0.394);
        p.set_morph("gcweightback", 0.035);
        p.set_morph("gcweightbelly", 0.039);
        p.set_morph("gcweightbutt", 0.286);
        p.set_morph("gcweightcalf", 0.359);
        p.set_morph("gcweightchest", 0.2);
        p.set_morph("gcweighthip", 0.414);
        p.set_morph("gcweightmuffin", -0.45);
        p.set_morph("gcweightshoulder", 0.369);
        p.set_morph("gcweightthigh", 0.238);
        p.set_morph("gcweightupperarm", 0.155);
        out.push(("fit_fantasy_body_v3_preset".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Vicky Custom", BodyGender::Female);
        p.description =
            "Ultra-curvy bombshell preset pushing the game's native rig cleanly without pelvis shelf distortion.".into();
        p.normal_tier = NormalTier::Smooth;
        p.set_morph("gcbreastheight", 0.35);
        p.set_morph("gcbreasts", 1.9);
        p.set_morph("gcbreastspacing", -0.15);
        p.set_morph("gcbutt", 1.5);
        p.set_morph("gccleavage", 0.9);
        p.set_morph("gchipwidth", 0.1);
        p.set_morph("gcmusclebelly", 1.0);
        p.set_morph("gcmusclebutt", 1.0);
        p.set_morph("gcplasticbreasts", 0.4);
        p.set_morph("gcweightbelly", -0.4);
        p.set_morph("gcweightbutt", 0.5);
        p.set_morph("gcweightchest", -0.1);
        p.set_morph("gcweighthip", 0.9);
        p.set_morph("gcweightmuffin", -0.15);
        p.set_morph("gcweightthigh", 0.85);
        p.bones.breast_bone_scale = 1.03;
        out.push(("vicky_custom".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Shredded Athletic", BodyGender::Male);
        p.description =
            "Chiseled athletic physique for Jason: defined six-pack abs, sculpted pecs, broad delts & lean waist.".into();
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcmusclechest", 0.85);
        p.set_morph("gcmuscleshoulder", 0.80);
        p.set_morph("gcweightshoulder", 0.25);
        p.set_morph("gcmuscleback", 0.85);
        p.set_morph("gcmuscleneck", 0.55);
        p.set_morph("gcmuscleupperarm", 0.80);
        p.set_morph("gcmusclebiceps", 0.85);
        p.set_morph("gcmuscletriceps", 0.80);
        p.set_morph("gcmuscleforearm", 0.65);
        p.set_morph("gcmusclebelly", 0.95);
        p.set_morph("gcmusclemuffin", 0.85);
        p.set_morph("gcweightbelly", -0.55);
        p.set_morph("gcweightmuffin", -0.55);
        p.set_morph("gcmusclebutt", 0.70);
        p.set_morph("gcmusclethigh", 0.75);
        p.set_morph("gcmusclecalf", 0.65);
        out.push(("jason_shredded_athletic".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Muscular Bulk", BodyGender::Male);
        p.description =
            "Heavy gym / bodybuilder mass for Jason: thick pecs, wide lats & traps, big arms and strong quads.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcmusclechest", 1.20);
        p.set_morph("gcweightchest", 0.40);
        p.set_morph("gcmuscleshoulder", 1.15);
        p.set_morph("gcweightshoulder", 0.55);
        p.set_morph("gcmuscleback", 1.15);
        p.set_morph("gcweightback", 0.35);
        p.set_morph("gcmuscleneck", 0.90);
        p.set_morph("gcweightneck", 0.30);
        p.set_morph("gcmuscleupperarm", 1.15);
        p.set_morph("gcweightupperarm", 0.35);
        p.set_morph("gcmusclebiceps", 1.20);
        p.set_morph("gcmuscletriceps", 1.10);
        p.set_morph("gcmuscleforearm", 0.95);
        p.set_morph("gcweightforearm", 0.25);
        p.set_morph("gcmusclebelly", 0.85);
        p.set_morph("gcmusclemuffin", 0.75);
        p.set_morph("gcweightbelly", -0.20);
        p.set_morph("gcweightmuffin", -0.25);
        p.set_morph("gcmusclebutt", 0.85);
        p.set_morph("gcmusclethigh", 1.05);
        p.set_morph("gcweightthigh", 0.35);
        p.set_morph("gcmusclecalf", 0.90);
        out.push(("jason_muscular_bulk".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Lean Runner", BodyGender::Male);
        p.description = "Slim, wiry athletic build for Jason with clean tone and zero excess bulk.".into();
        p.normal_tier = NormalTier::Athletic;
        p.set_morph("gcmusclechest", 0.40);
        p.set_morph("gcweightchest", -0.35);
        p.set_morph("gcmuscleshoulder", 0.35);
        p.set_morph("gcweightshoulder", -0.25);
        p.set_morph("gcmuscleback", 0.40);
        p.set_morph("gcmusclebiceps", 0.35);
        p.set_morph("gcweightupperarm", -0.35);
        p.set_morph("gcmusclebelly", 0.55);
        p.set_morph("gcmusclemuffin", 0.45);
        p.set_morph("gcweightbelly", -0.65);
        p.set_morph("gcweightmuffin", -0.65);
        p.set_morph("gcweightthigh", -0.30);
        p.set_morph("gcmusclethigh", 0.45);
        p.set_morph("gcmusclecalf", 0.50);
        out.push(("jason_lean_runner".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Heavy Brawler", BodyGender::Male);
        p.description = "Thick powerlifter / brawler frame for Jason using the game's native heavy male normal maps.".into();
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcmusclechest", 0.70);
        p.set_morph("gcweightchest", 0.75);
        p.set_morph("gcmuscleshoulder", 0.80);
        p.set_morph("gcweightshoulder", 0.75);
        p.set_morph("gcmuscleback", 0.75);
        p.set_morph("gcweightback", 0.75);
        p.set_morph("gcmuscleneck", 0.65);
        p.set_morph("gcweightneck", 0.55);
        p.set_morph("gcmuscleupperarm", 0.70);
        p.set_morph("gcweightupperarm", 0.65);
        p.set_morph("gcmusclebiceps", 0.60);
        p.set_morph("gcweightforearm", 0.50);
        p.set_morph("gcweightbelly", 0.75);
        p.set_morph("gcweightmuffin", 0.65);
        p.set_morph("gcweighthip", 0.45);
        p.set_morph("gcweightthigh", 0.65);
        p.set_morph("gcmusclethigh", 0.60);
        p.set_morph("gcweightcalf", 0.55);
        out.push(("jason_heavy_brawler".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Hung Alpha", BodyGender::Male);
        p.description =
            "Sculpted athletic physique for Jason paired with enhanced male anatomy bone scaling (works on top of Intimacy)."
                .into();
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcmusclechest", 0.90);
        p.set_morph("gcmuscleshoulder", 0.85);
        p.set_morph("gcweightshoulder", 0.30);
        p.set_morph("gcmuscleback", 0.90);
        p.set_morph("gcmuscleneck", 0.65);
        p.set_morph("gcmuscleupperarm", 0.85);
        p.set_morph("gcmusclebiceps", 0.90);
        p.set_morph("gcmuscletriceps", 0.85);
        p.set_morph("gcmuscleforearm", 0.70);
        p.set_morph("gcmusclebelly", 0.95);
        p.set_morph("gcmusclemuffin", 0.85);
        p.set_morph("gcweightbelly", -0.50);
        p.set_morph("gcweightmuffin", -0.50);
        p.set_morph("gcmusclebutt", 0.75);
        p.set_morph("gcmusclethigh", 0.80);
        p.set_morph("gcmusclecalf", 0.70);
        p.bones.penis_length = 1.35;
        p.bones.penis_girth = 1.25;
        p.bones.penis_head = 1.15;
        p.bones.scrotum_size = 1.20;
        out.push(("jason_hung_alpha".into(), p));
    }

    {
        let mut p = BodyPreset::stock("Jason Steroid Bodybuilder (Lv5)", BodyGender::Male);
        p.author = "VI Body Studio (Male mr1 Lv5 Steroid)".into();
        p.description = "Male-proportioned Level 5 Steroid Bodybuilder physique for Jason (mr1): massive vascular pecs, wide delts & lats, thick traps/arms, razor-cut six-pack abs & striated quads using Rockstar's native 0x9fa193c9 male bodybuilder normal maps.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Bodybuilder;
        p.set_morph("gcmusclechest", 1.55);
        p.set_morph("gcweightchest", 0.45);
        p.set_morph("gcchestheight", 0.20);
        p.set_morph("gcmuscleshoulder", 1.50);
        p.set_morph("gcweightshoulder", 0.70);
        p.set_morph("gcmuscleback", 1.55);
        p.set_morph("gcweightback", 0.40);
        p.set_morph("gcmuscleneck", 1.25);
        p.set_morph("gcweightneck", 0.35);
        p.set_morph("gcmuscleupperarm", 1.55);
        p.set_morph("gcweightupperarm", 0.40);
        p.set_morph("gcmusclebiceps", 1.65);
        p.set_morph("gcmuscletriceps", 1.50);
        p.set_morph("gcmuscleforearm", 1.35);
        p.set_morph("gcweightforearm", 0.35);
        p.set_morph("gcmusclebelly", 1.35);
        p.set_morph("gcmusclemuffin", 1.25);
        p.set_morph("gcweightbelly", -0.35);
        p.set_morph("gcweightmuffin", -0.45);
        p.set_morph("gcmusclebutt", 1.15);
        p.set_morph("gcweightbutt", 0.15);
        p.set_morph("gcmusclehip", 1.00);
        p.set_morph("gchipwidth", 0.20);
        p.set_morph("gcmusclethigh", 1.55);
        p.set_morph("gcweightthigh", 0.50);
        p.set_morph("gcmusclecalf", 1.35);
        p.set_morph("gcweightcalf", 0.30);
        p.bones.thigh_bone_scale = 1.05;
        p.bones.calf_bone_scale = 1.04;
        out.push(("jason_steroid_bodybuilder_lv5".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Manny Muscles (Jacked)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_manny_muscles)".into();
        p.description = "Exact retail body shape of Manny Muscles (cs_manny_muscles / cs_big_mike, preset 0xe23f1bf0): maxed 1.0 across all 12 male muscle groups + vascular Lv5 male normal maps.".into();
        p.normal_tier = NormalTier::Bodybuilder;
        p.set_morph("gcmuscleback", 1.00);
        p.set_morph("gcmusclebelly", 1.00);
        p.set_morph("gcmusclebutt", 1.00);
        p.set_morph("gcmusclecalf", 1.00);
        p.set_morph("gcmusclechest", 1.00);
        p.set_morph("gcmuscleforearm", 1.00);
        p.set_morph("gcmusclehip", 1.00);
        p.set_morph("gcmusclemuffin", 1.00);
        p.set_morph("gcmuscleneck", 1.00);
        p.set_morph("gcmuscleshoulder", 1.00);
        p.set_morph("gcmusclethigh", 1.00);
        p.set_morph("gcmuscleupperarm", 1.00);
        p.set_morph("gcmusclebiceps", 1.00);
        p.set_morph("gcmuscletriceps", 0.85);
        out.push(("jason_npc_manny_muscles".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Mr. Mangrove / Bush (Giant)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_mister_mangrove / cs_bush)".into();
        p.description = "Exact retail body shape of Mr. Mangrove & Bush (shape 0x75df4852): massive heavyweight jacked frame (M=+12.2, W=+3.6) + bulky Lv4 male powerlifter normal maps.".into();
        p.normal_tier = NormalTier::Ripped;
        p.set_morph("gcmuscleneck", 1.00);
        p.set_morph("gcmuscleshoulder", 1.00);
        p.set_morph("gcmuscleupperarm", 1.00);
        p.set_morph("gcmusclebiceps", 1.00);
        p.set_morph("gcmusclechest", 0.80);
        p.set_morph("gcmuscleback", 1.00);
        p.set_morph("gcmusclebelly", 0.80);
        p.set_morph("gcmusclemuffin", 1.00);
        p.set_morph("gcmusclehip", 1.00);
        p.set_morph("gcmusclebutt", 1.00);
        p.set_morph("gcmusclethigh", 1.00);
        p.set_morph("gcmusclecalf", 1.00);
        p.set_morph("gcmuscleforearm", 0.60);
        p.set_morph("gcweightchest", 0.40);
        p.set_morph("gcweightback", 0.50);
        p.set_morph("gcweightneck", 0.20);
        p.set_morph("gcweightupperarm", 0.40);
        p.set_morph("gcweightforearm", 0.80);
        p.set_morph("gcweightbelly", 0.30);
        p.set_morph("gcweightmuffin", 0.30);
        p.set_morph("gcweighthip", 0.50);
        p.set_morph("gcweightcalf", 0.20);
        p.set_morph("gchipheight", 0.40);
        p.set_morph("gcbutt", 0.50);
        out.push(("jason_npc_mister_mangrove".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Bones (Shredded Cut)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_bones)".into();
        p.description = "Exact retail body shape of Bones (cs_bones): ultra-lean low-bodyfat cut musculature (M=+11.4, W=-3.7) with vascular Lv5 male normal maps.".into();
        p.normal_tier = NormalTier::Bodybuilder;
        p.set_morph("gcmusclechest", 1.00);
        p.set_morph("gcmuscleback", 1.00);
        p.set_morph("gcmusclebelly", 1.00);
        p.set_morph("gcmusclethigh", 1.00);
        p.set_morph("gcmusclehip", 1.00);
        p.set_morph("gcmuscleshoulder", 0.80);
        p.set_morph("gcmuscleupperarm", 0.80);
        p.set_morph("gcmusclebiceps", 0.80);
        p.set_morph("gcmuscletriceps", 0.80);
        p.set_morph("gcmuscleforearm", 0.80);
        p.set_morph("gcmusclemuffin", 0.80);
        p.set_morph("gcmusclecalf", 0.80);
        p.set_morph("gcmuscleneck", 0.40);
        p.set_morph("gcmusclebutt", 0.40);
        p.set_morph("gcchestheight", 0.80);
        p.set_morph("gchipheight", 0.40);
        p.set_morph("gcweightneck", -0.40);
        p.set_morph("gcweightshoulder", -0.50);
        p.set_morph("gcweightupperarm", -0.50);
        p.set_morph("gcweightforearm", -0.30);
        p.set_morph("gcweightchest", -0.10);
        p.set_morph("gcweightback", -0.40);
        p.set_morph("gcweightbelly", 0.20);
        p.set_morph("gcweightmuffin", -0.10);
        p.set_morph("gcweightbutt", -0.60);
        p.set_morph("gcweightthigh", -0.40);
        p.set_morph("gcweightcalf", -0.60);
        out.push(("jason_npc_bones_shredded".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Bledar / Erjon (Fighter)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_bledar / cs_erjon)".into();
        p.description = "Exact retail body shape of Bledar & Erjon (cs_bledar / cs_erjon): tight waist, high-muscle fighter build (M=+11.2, W=-3.4).".into();
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcmuscleback", 0.90);
        p.set_morph("gcmusclebelly", 0.90);
        p.set_morph("gcmusclebutt", 0.90);
        p.set_morph("gcmusclecalf", 0.90);
        p.set_morph("gcmuscleforearm", 0.90);
        p.set_morph("gcmusclehip", 0.90);
        p.set_morph("gcmusclemuffin", 0.90);
        p.set_morph("gcmuscleshoulder", 0.90);
        p.set_morph("gcmusclethigh", 0.90);
        p.set_morph("gcmuscleupperarm", 0.90);
        p.set_morph("gcmusclechest", 0.80);
        p.set_morph("gcmuscleneck", 0.60);
        p.set_morph("gcmusclebiceps", 0.40);
        p.set_morph("gcmuscletriceps", 0.40);
        p.set_morph("gcweightback", -0.10);
        p.set_morph("gcweightchest", -0.10);
        p.set_morph("gcweightforearm", -0.10);
        p.set_morph("gcweightneck", -0.10);
        p.set_morph("gcweightshoulder", -0.10);
        p.set_morph("gcweightupperarm", 0.10);
        p.set_morph("gcweightbelly", -0.30);
        p.set_morph("gcweightmuffin", -0.70);
        p.set_morph("gcweighthip", -0.90);
        p.set_morph("gcweightbutt", -0.20);
        p.set_morph("gcweightthigh", -0.30);
        p.set_morph("gcweightcalf", -0.60);
        p.set_morph("gchipheight", 0.20);
        p.set_morph("gcbutt", 0.10);
        out.push(("jason_npc_bledar_fighter".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Castro / Dardan (V-Taper)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_castro / cs_dardan)".into();
        p.description = "Exact retail body shape of Castro, Dardan & Jasir: lean 0.9 full-body athletic muscle with clean V-taper (M=+10.8, W=-1.8).".into();
        p.normal_tier = NormalTier::SixPackAbs;
        p.set_morph("gcmuscleback", 0.90);
        p.set_morph("gcmusclebelly", 0.90);
        p.set_morph("gcmusclebutt", 0.90);
        p.set_morph("gcmusclecalf", 0.90);
        p.set_morph("gcmusclechest", 0.90);
        p.set_morph("gcmuscleforearm", 0.90);
        p.set_morph("gcmusclehip", 0.90);
        p.set_morph("gcmusclemuffin", 0.90);
        p.set_morph("gcmuscleneck", 0.90);
        p.set_morph("gcmuscleshoulder", 0.90);
        p.set_morph("gcmusclethigh", 0.90);
        p.set_morph("gcmuscleupperarm", 0.90);
        p.set_morph("gcchestheight", 0.20);
        p.set_morph("gcweightback", -0.40);
        p.set_morph("gcweightchest", -0.40);
        p.set_morph("gcweightupperarm", -0.30);
        p.set_morph("gcweightshoulder", -0.30);
        p.set_morph("gcweightbelly", -0.20);
        p.set_morph("gcweightneck", -0.20);
        out.push(("jason_npc_castro_vtaper".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Boobie Ike (Heavy Boss)", BodyGender::Male);
        p.author = "Rockstar GTA VI (cs_boobie_ike)".into();
        p.description = "Exact retail body shape of Boobie Ike (cs_boobie_ike): broad, heavy, imposing boss build with bulky male Lv4 normal maps.".into();
        p.normal_tier = NormalTier::Ripped;
        p.set_morph("gcweightback", 0.70);
        p.set_morph("gcweightchest", 0.60);
        p.set_morph("gcweightshoulder", 0.60);
        p.set_morph("gcweightneck", 0.60);
        p.set_morph("gcweightupperarm", 0.50);
        p.set_morph("gcweightforearm", 0.60);
        p.set_morph("gcweightbelly", 0.50);
        p.set_morph("gcweightmuffin", 0.50);
        p.set_morph("gcweighthip", 0.60);
        p.set_morph("gcweightbutt", 0.60);
        p.set_morph("gcweightthigh", 0.40);
        p.set_morph("gcweightcalf", 0.30);
        p.set_morph("gcmusclechest", 0.40);
        p.set_morph("gcmuscleupperarm", 0.20);
        p.set_morph("gcmuscleback", 0.20);
        p.set_morph("gcmusclebiceps", 0.20);
        p.set_morph("gcchestheight", -0.20);
        p.set_morph("gchipheight", 0.40);
        out.push(("jason_npc_boobie_ike".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Linebacker (Powerhouse)", BodyGender::Male);
        p.author = "Rockstar GTA VI (PED_BODYSHAPE_LINEBACKERMALE)".into();
        p.description = "Exact retail PED_BODYSHAPE_LINEBACKERMALE powerhouse build: maxed 1.0 muscle + 0.75 heavy athletic mass across every male group + bulky Lv4 male normal maps.".into();
        p.normal_tier = NormalTier::Ripped;
        p.set_morph("gcmuscleback", 1.00);
        p.set_morph("gcmusclebelly", 1.00);
        p.set_morph("gcmusclebutt", 1.00);
        p.set_morph("gcmusclecalf", 1.00);
        p.set_morph("gcmusclechest", 1.00);
        p.set_morph("gcmuscleforearm", 1.00);
        p.set_morph("gcmusclehip", 1.00);
        p.set_morph("gcmusclemuffin", 1.00);
        p.set_morph("gcmuscleneck", 1.00);
        p.set_morph("gcmuscleshoulder", 1.00);
        p.set_morph("gcmusclethigh", 1.00);
        p.set_morph("gcmuscleupperarm", 1.00);
        p.set_morph("gcmusclebiceps", 0.90);
        p.set_morph("gcmuscletriceps", 0.85);
        p.set_morph("gcweightback", 0.75);
        p.set_morph("gcweightbelly", 0.75);
        p.set_morph("gcweightbutt", 0.75);
        p.set_morph("gcweightcalf", 0.75);
        p.set_morph("gcweightchest", 0.75);
        p.set_morph("gcweightforearm", 0.75);
        p.set_morph("gcweighthip", 0.75);
        p.set_morph("gcweightmuffin", 0.75);
        p.set_morph("gcweightneck", 0.75);
        p.set_morph("gcweightshoulder", 0.75);
        p.set_morph("gcweightthigh", 0.75);
        p.set_morph("gcweightupperarm", 0.75);
        p.set_morph("gcbutt", 0.25);
        out.push(("jason_npc_linebacker_male".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Heavy Extreme (Plus-Size)", BodyGender::Male);
        p.author = "Rockstar GTA VI (PED_BODYSHAPE_HEAVY_EXTREME)".into();
        p.description = "Exact retail PED_BODYSHAPE_HEAVY_EXTREME build (1.0 across all 12 weight channels + Heavy normal maps) on Jason's mr1 rig — fits 100% of regular Wardrobe clothes.".into();
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcweightback", 1.00);
        p.set_morph("gcweightbelly", 1.00);
        p.set_morph("gcweightbutt", 1.00);
        p.set_morph("gcweightcalf", 1.00);
        p.set_morph("gcweightchest", 1.00);
        p.set_morph("gcweightforearm", 1.00);
        p.set_morph("gcweighthip", 1.00);
        p.set_morph("gcweightmuffin", 1.00);
        p.set_morph("gcweightneck", 1.00);
        p.set_morph("gcweightshoulder", 1.00);
        p.set_morph("gcweightthigh", 1.00);
        p.set_morph("gcweightupperarm", 1.00);
        out.push(("jason_npc_heavy_extreme".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Nate (Heavy XXL-Fit)", BodyGender::Male);
        p.author = "VI Body Studio (mr1 Nate XXL-Fit)".into();
        p.description = "Soft, broad XXL proportions inspired by Nate Bozer (cs_nate_bozer) built on Jason's mr1 rig with Heavy normal maps so 100% of regular Wardrobe clothes refit cleanly.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcweightbelly", 1.45);
        p.set_morph("gcweightmuffin", 1.35);
        p.set_morph("gcweightchest", 1.30);
        p.set_morph("gcweightback", 1.30);
        p.set_morph("gcweightshoulder", 1.15);
        p.set_morph("gcweightneck", 1.15);
        p.set_morph("gcweightupperarm", 1.25);
        p.set_morph("gcweightforearm", 1.15);
        p.set_morph("gcweighthip", 1.30);
        p.set_morph("gcweightbutt", 1.25);
        p.set_morph("gcweightthigh", 1.30);
        p.set_morph("gcweightcalf", 1.15);
        p.set_morph("gcmuscleshoulder", 0.15);
        p.set_morph("gcmuscleback", 0.15);
        p.set_morph("gcchestheight", -0.25);
        out.push(("jason_npc_nate_heavy".into(), p));
    }

    {
        let mut p = BodyPreset::stock("NPC: Francisco (Big Stocky-Fit)", BodyGender::Male);
        p.author = "VI Body Studio (mr1 Francisco Big-Fit)".into();
        p.description = "Thick, wide-shouldered stocky heavy build inspired by Francisco Delgado (cs_francisco_delgado) built on Jason's mr1 rig with Heavy normal maps so 100% of regular Wardrobe clothes refit cleanly.".into();
        p.uncapped = true;
        p.normal_tier = NormalTier::Heavy;
        p.set_morph("gcweightbelly", 1.30);
        p.set_morph("gcweightmuffin", 1.20);
        p.set_morph("gcweightchest", 1.25);
        p.set_morph("gcweightback", 1.30);
        p.set_morph("gcweightshoulder", 1.30);
        p.set_morph("gcweightneck", 1.25);
        p.set_morph("gcweightupperarm", 1.20);
        p.set_morph("gcweightforearm", 1.15);
        p.set_morph("gcweighthip", 1.15);
        p.set_morph("gcweightbutt", 1.15);
        p.set_morph("gcweightthigh", 1.20);
        p.set_morph("gcweightcalf", 1.10);
        p.set_morph("gcmuscleshoulder", 0.50);
        p.set_morph("gcmuscleback", 0.50);
        p.set_morph("gcmusclechest", 0.45);
        p.set_morph("gcmuscleupperarm", 0.45);
        p.set_morph("gcmuscleneck", 0.55);
        p.set_morph("gcmusclethigh", 0.45);
        out.push(("jason_npc_francisco_heavy".into(), p));
    }

    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GarmentRefitConfig {
    pub schema_version: u32,
    pub enabled: bool,
    pub clearance_mm: f32,
    pub smooth_iters: u32,
    pub chest_push: f32,
    pub butt_push: f32,
    pub waist_push: f32,
    pub thigh_push: f32,
}

impl Default for GarmentRefitConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            enabled: true,
            clearance_mm: 2.5,
            smooth_iters: 3,
            chest_push: 0.0,
            butt_push: 0.0,
            waist_push: 0.0,
            thigh_push: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObodyConfig {
    pub schema_version: u32,
    pub enabled: bool,
    pub kb_key_vk: i32,
    pub kb_modifier_vk: i32,
    pub pad_modifier: u16,
    pub pad_button: u16,
    pub hold_npc_still: bool,
    pub max_target_dist_m: f32,
    pub auto_distribute: bool,
    pub auto_distribute_blacklist: Vec<String>,
    pub npc_model_assignments: BTreeMap<String, String>,
}

impl Default for ObodyConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            enabled: true,
            kb_key_vk: 0x4F,
            kb_modifier_vk: 0,
            pad_modifier: 0x0100,
            pad_button: 0x0002,
            hold_npc_still: true,
            max_target_dist_m: 12.0,
            auto_distribute: false,
            auto_distribute_blacklist: Vec::new(),
            npc_model_assignments: BTreeMap::new(),
        }
    }
}

impl ObodyConfig {
    #[inline]
    pub fn format_model_key(model_key: u64) -> String {
        format!("{model_key:#018x}")
    }

    pub fn preset_for_model(&self, model_key: u64) -> Option<&str> {
        let k = Self::format_model_key(model_key);
        self.npc_model_assignments.get(&k).map(String::as_str).filter(|s| !s.is_empty())
    }

    pub fn set_preset_for_model(&mut self, model_key: u64, slug: Option<String>) {
        let k = Self::format_model_key(model_key);
        match slug {
            Some(s) if !s.trim().is_empty() => {
                self.npc_model_assignments.insert(k, slugify(&s));
            }
            _ => {
                self.npc_model_assignments.remove(&k);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct BodyStore {
    root: PathBuf,
}

impl BodyStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn presets_dir(&self) -> PathBuf {
        self.root.join("presets")
    }

    pub fn face_presets_dir(&self) -> PathBuf {
        self.root.join("face_presets")
    }

    pub fn assignments_path(&self) -> PathBuf {
        self.root.join("assignments.json")
    }

    pub fn live_preview_path(&self) -> PathBuf {
        self.root.join("live_preview.json")
    }

    pub fn garment_refit_path(&self) -> PathBuf {
        self.root.join("garment_refit.json")
    }

    pub fn obody_config_path(&self) -> PathBuf {
        self.root.join("obody.json")
    }

    pub fn load_obody_config(&self) -> ObodyConfig {
        fs::read_to_string(self.obody_config_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save_obody_config(&self, cfg: &ObodyConfig) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("mkdir: {e}"))?;
        write_json_atomic(&self.obody_config_path(), cfg)
    }

    pub fn load_garment_refit(&self) -> GarmentRefitConfig {
        fs::read_to_string(self.garment_refit_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save_garment_refit(&self, cfg: &GarmentRefitConfig) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("mkdir: {e}"))?;
        write_json_atomic(&self.garment_refit_path(), cfg)
    }

    pub fn ensure_initialized(&self) -> Result<(), String> {
        fs::create_dir_all(self.presets_dir()).map_err(|e| format!("create presets dir: {e}"))?;
        let _ = fs::create_dir_all(self.face_presets_dir());
        let existing = self.load_all_presets();
        let has_female = existing.values().any(|p| p.gender == BodyGender::Female);
        let has_male = existing.values().any(|p| p.gender == BodyGender::Male);
        let jason_npc_marker = self.root.join(".seeded_jason_npcs_v1");
        let need_jason_npcs = !jason_npc_marker.is_file();
        let heavy_npc_marker = self.root.join(".seeded_heavy_npcs_v1");
        let need_heavy_npcs = !heavy_npc_marker.is_file();
        if !has_female || !has_male || need_jason_npcs || need_heavy_npcs {
            const JASON_NPC_SLUGS: &[&str] = &[
                "jason_steroid_bodybuilder_lv5",
                "jason_npc_manny_muscles",
                "jason_npc_mister_mangrove",
                "jason_npc_bones_shredded",
                "jason_npc_bledar_fighter",
                "jason_npc_castro_vtaper",
                "jason_npc_boobie_ike",
                "jason_npc_linebacker_male",
            ];
            const HEAVY_NPC_SLUGS: &[&str] =
                &["jason_npc_heavy_extreme", "jason_npc_nate_heavy", "jason_npc_francisco_heavy", "lucia_npc_raina_plus_size"];
            for (slug, preset) in builtin_starter_presets() {
                let want = (preset.gender == BodyGender::Female && !has_female)
                    || (preset.gender == BodyGender::Male && !has_male)
                    || (need_jason_npcs && JASON_NPC_SLUGS.contains(&slug.as_str()))
                    || (need_heavy_npcs && HEAVY_NPC_SLUGS.contains(&slug.as_str()));
                if want && !existing.contains_key(&slug) {
                    let _ = self.save_preset(&slug, &preset);
                }
            }
            if need_jason_npcs {
                let _ = fs::write(&jason_npc_marker, "1\n");
            }
            if need_heavy_npcs {
                let _ = fs::write(&heavy_npc_marker, "1\n");
            }
        }
        if !self.assignments_path().is_file() {
            let _ = self.save_assignments(&CharacterAssignments::default());
        }
        Ok(())
    }

    pub fn list_preset_slugs(&self) -> Vec<String> {
        let Ok(rd) = fs::read_dir(self.presets_dir()) else {
            return Vec::new();
        };
        let mut slugs: Vec<String> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")) {
                    p.file_stem().map(|s| s.to_string_lossy().into_owned())
                } else {
                    None
                }
            })
            .collect();
        slugs.sort();
        slugs
    }

    pub fn load_all_presets(&self) -> BTreeMap<String, BodyPreset> {
        let mut map = BTreeMap::new();
        for slug in self.list_preset_slugs() {
            if let Ok(p) = self.load_preset(&slug) {
                map.insert(slug, p);
            }
        }
        map
    }

    pub fn preset_path(&self, slug: &str) -> PathBuf {
        self.presets_dir().join(format!("{}.json", slugify(slug)))
    }

    pub fn load_preset(&self, slug: &str) -> Result<BodyPreset, String> {
        let path = self.preset_path(slug);
        let text = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
    }

    pub fn save_preset(&self, slug: &str, preset: &BodyPreset) -> Result<PathBuf, String> {
        fs::create_dir_all(self.presets_dir()).map_err(|e| format!("mkdir: {e}"))?;
        let path = self.preset_path(slug);
        write_json_atomic(&path, preset)?;
        Ok(path)
    }

    pub fn delete_preset(&self, slug: &str) -> Result<(), String> {
        let path = self.preset_path(slug);
        if path.is_file() {
            fs::remove_file(&path).map_err(|e| format!("delete {}: {e}", path.display()))?;
        }
        Ok(())
    }

    pub fn list_face_preset_slugs(&self) -> Vec<String> {
        let Ok(rd) = fs::read_dir(self.face_presets_dir()) else {
            return Vec::new();
        };
        let mut slugs: Vec<String> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")) {
                    p.file_stem().map(|s| s.to_string_lossy().into_owned())
                } else {
                    None
                }
            })
            .collect();
        slugs.sort();
        slugs
    }

    pub fn load_all_face_presets(&self) -> BTreeMap<String, FacePreset> {
        let mut map = BTreeMap::new();
        for slug in self.list_face_preset_slugs() {
            if let Ok(p) = self.load_face_preset(&slug) {
                map.insert(slug, p);
            }
        }
        map
    }

    pub fn face_preset_path(&self, slug: &str) -> PathBuf {
        self.face_presets_dir().join(format!("{}.json", slugify(slug)))
    }

    pub fn load_face_preset(&self, slug: &str) -> Result<FacePreset, String> {
        let path = self.face_preset_path(slug);
        let text = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))
    }

    pub fn save_face_preset(&self, slug: &str, preset: &FacePreset) -> Result<PathBuf, String> {
        fs::create_dir_all(self.face_presets_dir()).map_err(|e| format!("mkdir: {e}"))?;
        let path = self.face_preset_path(slug);
        write_json_atomic(&path, preset)?;
        Ok(path)
    }

    pub fn delete_face_preset(&self, slug: &str) -> Result<(), String> {
        let path = self.face_preset_path(slug);
        if path.is_file() {
            fs::remove_file(&path).map_err(|e| format!("delete {}: {e}", path.display()))?;
        }
        Ok(())
    }

    pub fn load_assignments(&self) -> CharacterAssignments {
        let path = self.assignments_path();
        fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save_assignments(&self, a: &CharacterAssignments) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("mkdir: {e}"))?;
        write_json_atomic(&self.assignments_path(), a)
    }

    pub fn fingerprint(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x0100_0000_01b3);
        };
        let mut hash_file = |p: &Path| {
            if let Ok(m) = fs::metadata(p) {
                mix(m.len());
                if let Ok(t) = m.modified() {
                    if let Ok(d) = t.duration_since(std::time::UNIX_EPOCH) {
                        mix(d.as_secs());
                        mix(u64::from(d.subsec_nanos()));
                    }
                }
            }
        };
        hash_file(&self.assignments_path());
        hash_file(&self.live_preview_path());
        hash_file(&self.garment_refit_path());
        hash_file(&self.obody_config_path());
        if let Ok(rd) = fs::read_dir(self.presets_dir()) {
            let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")) {
                    hash_file(&p);
                }
            }
        }
        if let Ok(rd) = fs::read_dir(self.face_presets_dir()) {
            let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")) {
                    hash_file(&p);
                }
            }
        }
        h
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LivePreviewPayload {
    pub active: bool,
    pub target: CharacterSlot,
    pub revision: u64,
    pub preset: BodyPreset,
}

impl BodyStore {
    pub fn write_live_preview(&self, payload: &LivePreviewPayload) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("mkdir: {e}"))?;
        write_json_atomic(&self.live_preview_path(), payload)
    }

    pub fn clear_live_preview(&self) {
        let _ = fs::remove_file(self.live_preview_path());
    }

    pub fn load_live_preview(&self) -> Option<LivePreviewPayload> {
        let text = fs::read_to_string(self.live_preview_path()).ok()?;
        let p: LivePreviewPayload = serde_json::from_str(&text).ok()?;
        p.active.then_some(p)
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| format!("serialize: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("write tmp: {e}"))?;
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    }
    Ok(())
}

pub fn find_morph_channel(id: &str) -> Option<&'static NativeMorphChannel> {
    NATIVE_MORPH_CHANNELS.iter().find(|c| c.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_channel_ids_and_hashes() {
        let mut ids = std::collections::HashSet::new();
        let mut exprs = std::collections::HashSet::new();
        for ch in NATIVE_MORPH_CHANNELS {
            assert!(ids.insert(ch.id), "duplicate id {}", ch.id);
            assert!(exprs.insert(ch.expr_hash), "duplicate expr {:#x}", ch.expr_hash);
            assert!(ch.std_min <= ch.std_max);
            assert!(ch.ext_min <= ch.std_min && ch.ext_max >= ch.std_max);
        }
        assert!(NATIVE_MORPH_CHANNELS.len() >= 35);
    }

    #[test]
    fn preset_roundtrip_and_auto_tier() {
        let presets = builtin_starter_presets();
        assert!(presets.len() >= 7);
        for (slug, p) in &presets {
            let s = serde_json::to_string(p).unwrap();
            let back: BodyPreset = serde_json::from_str(&s).unwrap();
            assert_eq!(p, &back, "roundtrip mismatch for {slug}");
        }
        let mut auto_abs = BodyPreset::stock("Abs Test", BodyGender::Female);
        auto_abs.set_morph("gcmusclebelly", 0.9);
        assert_eq!(auto_abs.resolved_normal_tier(), NormalTier::SixPackAbs);

        let mut auto_heavy = BodyPreset::stock("Heavy Test", BodyGender::Female);
        auto_heavy.set_morph("gcweightbelly", 0.9);
        auto_heavy.set_morph("gcweightmuffin", 0.8);
        auto_heavy.set_morph("gcweightchest", 0.8);
        assert_eq!(auto_heavy.resolved_normal_tier(), NormalTier::Heavy);

        let mut auto_ripped = BodyPreset::stock("Ripped Test", BodyGender::Female);
        for id in ["gcmusclebelly", "gcmusclechest", "gcmuscleback", "gcmuscleupperarm"] {
            auto_ripped.set_morph(id, 0.85);
        }
        assert_eq!(auto_ripped.resolved_normal_tier(), NormalTier::Ripped);

        let mut auto_bb = BodyPreset::stock("Bodybuilder Test", BodyGender::Female);
        for id in ["gcmusclebelly", "gcmusclechest", "gcmuscleback", "gcmuscleupperarm"] {
            auto_bb.set_morph(id, 1.0);
        }
        assert_eq!(auto_bb.resolved_normal_tier(), NormalTier::Bodybuilder);

        assert!(presets.iter().any(|(s, p)| s == "lucia_steroid_bodybuilder_lv5"
            && p.normal_tier == NormalTier::Bodybuilder
            && p.is_compatible_with(CharacterSlot::Lucia)
            && !p.is_compatible_with(CharacterSlot::Jason)));
        assert!(presets.iter().any(|(s, p)| s == "female_jacked_bodybuilder"
            && p.normal_tier == NormalTier::Bodybuilder
            && p.uncapped
            && p.is_compatible_with(CharacterSlot::Lucia)
            && !p.is_compatible_with(CharacterSlot::Jason)));

        let fem = presets.iter().find(|(_, p)| p.gender == BodyGender::Female).unwrap();
        let mal = presets.iter().find(|(_, p)| p.gender == BodyGender::Male).unwrap();
        assert!(fem.1.is_compatible_with(CharacterSlot::Lucia));
        assert!(fem.1.is_compatible_with(CharacterSlot::Mandy));
        assert!(fem.1.is_compatible_with(CharacterSlot::Vicky));
        assert!(!fem.1.is_compatible_with(CharacterSlot::Jason));
        assert!(mal.1.is_compatible_with(CharacterSlot::Jason));
        assert!(!mal.1.is_compatible_with(CharacterSlot::Lucia));
        assert!(!mal.1.is_compatible_with(CharacterSlot::Mandy));
        assert!(!mal.1.is_compatible_with(CharacterSlot::Vicky));

        let fem_only: &[&str] = &["gcbreasts", "gcbreastheight", "gcbreastspacing", "gccleavage", "gcplasticbreasts"];
        for req_slug in [
            "jason_steroid_bodybuilder_lv5",
            "jason_npc_manny_muscles",
            "jason_npc_mister_mangrove",
            "jason_npc_bones_shredded",
            "jason_npc_bledar_fighter",
            "jason_npc_castro_vtaper",
            "jason_npc_boobie_ike",
            "jason_npc_linebacker_male",
        ] {
            let (_, p) =
                presets.iter().find(|(s, _)| s == req_slug).unwrap_or_else(|| panic!("missing male starter preset {req_slug}"));
            assert_eq!(p.gender, BodyGender::Male, "{req_slug} must be Male");
            assert!(p.is_compatible_with(CharacterSlot::Jason));
            assert!(!p.is_compatible_with(CharacterSlot::Lucia));
            for fc in fem_only {
                assert_eq!(p.get_morph(fc), 0.0, "male preset {req_slug} must not set female-only channel {fc}");
            }
        }
    }

    #[test]
    fn facepaint_style_roundtrip_and_details_sig() {
        let mut keys = std::collections::HashSet::new();
        for (idx, &st) in FacepaintStyle::ALL.iter().enumerate() {
            assert_eq!(st.to_u8() as usize, idx);
            assert_eq!(FacepaintStyle::from_u8(st.to_u8()), st);
            if st == FacepaintStyle::Off {
                assert_eq!(st.preset_hash(), 0);
            } else {
                assert_ne!(st.preset_hash(), 0);
                assert!(
                    keys.insert((st.preset_hash(), st.extra_stream_hash())),
                    "duplicate facepaint (hash, extra_stream) for {st:?}"
                );
            }
        }
        for (idx, &col) in FacepaintColor::ALL.iter().enumerate() {
            assert_eq!(col.to_u8() as usize, idx);
            assert_eq!(FacepaintColor::from_u8(col.to_u8()), col);
            if col == FacepaintColor::Default {
                assert!(col.rgb().is_none());
            } else {
                assert!(col.rgb().is_some());
            }
        }
        for (raw, expect) in [
            ("\"white_full_face\"", FacepaintStyle::FullFaceLipSafe),
            ("\"magenta_full_face\"", FacepaintStyle::FullFaceSmeared),
            ("\"blue_v_stripe\"", FacepaintStyle::VStripe),
            ("\"teal_war_paint\"", FacepaintStyle::WarPaint),
            ("\"white_tribal\"", FacepaintStyle::Tribal),
            ("\"blue_eye_stripes\"", FacepaintStyle::EyeStripes),
            ("\"teal_nose_stripe\"", FacepaintStyle::NoseStripe),
            ("\"white_nose_zinc\"", FacepaintStyle::NoseZinc),
            ("\"magenta_lower_face\"", FacepaintStyle::LowerFace),
            ("\"black_jaw_paint\"", FacepaintStyle::JawPaint),
            ("\"black_full_face\"", FacepaintStyle::SootFullFace),
        ] {
            let parsed: FacepaintStyle = serde_json::from_str(raw).unwrap();
            assert_eq!(parsed, expect, "legacy alias {raw}");
        }

        let mut d = BodyDetails::default();
        assert_eq!(d.pack_facepaint_u32(), 0);
        d.facepaint_style = FacepaintStyle::FullFaceLipSafe;
        d.facepaint_color = FacepaintColor::CrimsonRed;
        d.facepaint_opacity = 0.85;
        assert!(!d.is_default());
        let sig1 = d.skin_overlay_sig();
        assert_ne!(sig1, 0);
        let fp_bits = d.pack_facepaint_u32();
        let u = BodyDetails::unpack_parts(d.pack_u64(), fp_bits);
        assert_eq!(u.facepaint_style, FacepaintStyle::FullFaceLipSafe);
        assert_eq!(u.facepaint_color, FacepaintColor::CrimsonRed);
        assert!((u.facepaint_opacity - 0.85).abs() < 1e-4);

        d.facepaint_color = FacepaintColor::Purple;
        assert_ne!(d.skin_overlay_sig(), sig1);
    }

    #[test]
    fn ensure_initialized_seeds_missing_male_starters_additively() {
        let dir = std::env::temp_dir().join(format!("vi_body_core_additive_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = BodyStore::new(dir.clone());
        fs::create_dir_all(store.presets_dir()).unwrap();

        let mut custom = BodyPreset::stock("My Lucia Custom", BodyGender::Female);
        custom.set_morph("gcbreasts", 0.77);
        store.save_preset("my_lucia_custom", &custom).unwrap();

        store.ensure_initialized().unwrap();

        let loaded = store.load_all_presets();
        assert_eq!(loaded.get("my_lucia_custom").unwrap().get_morph("gcbreasts"), 0.77);
        let male_count = loaded.values().filter(|p| p.gender == BodyGender::Male).count();
        assert!(male_count >= 5, "should seed all male starter presets additively");
        assert!(loaded.contains_key("jason_shredded_athletic"));
        assert!(loaded.contains_key("jason_hung_alpha"));
        assert!(loaded.contains_key("jason_npc_nate_heavy"));
        assert!(loaded.contains_key("jason_npc_francisco_heavy"));
        assert!(loaded.contains_key("jason_npc_heavy_extreme"));
        assert!(loaded.contains_key("lucia_npc_raina_plus_size"));
        assert_eq!(
            loaded.values().filter(|p| p.gender == BodyGender::Female).count(),
            2,
            "should preserve custom female preset and add only the additive plus-size NPC starter without re-seeding old female starters"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn body_details_sweat_and_oil_pack_and_signatures() {
        let mut d = BodyDetails::default();
        assert!(d.is_default());
        assert_eq!(d.pack_u64(), 0);
        assert_eq!(d.skin_overlay_sig(), 0);

        d.body_sweat = 0.75;
        assert!(!d.is_default());
        assert_eq!(d.skin_overlay_sig(), 0);
        let u1 = BodyDetails::unpack_u64(d.pack_u64());
        assert!((u1.body_sweat - 0.75).abs() < 1e-4);
        assert_eq!(u1.body_oil, 0.0);

        d.body_oil = 0.85;
        d.cellulite = 0.40;
        d.tanlines_style = TanlinesStyle::Bikini;
        d.tanlines = 0.60;
        d.pubic_hair_style = PubicHairStyle::Natural;
        d.armpit_hair_color = HairColorChoice::Auburn;
        let bits = d.pack_u64();
        let u2 = BodyDetails::unpack_u64(bits);
        assert!((u2.body_oil - 0.85).abs() < 1e-4);
        assert!((u2.body_sweat - 0.75).abs() < 1e-4);
        assert!((u2.cellulite - 0.40).abs() < 1e-4);
        assert_eq!(u2.tanlines_style, TanlinesStyle::Bikini);
        assert!((u2.tanlines - 0.60).abs() < 1e-4);
        assert_eq!(u2.pubic_hair_style, PubicHairStyle::Natural);
        assert_eq!(u2.armpit_hair_color, HairColorChoice::Auburn);
        assert_ne!(d.skin_overlay_sig(), 0);

        let mut d_more_sweat = d;
        d_more_sweat.body_sweat = 1.0;
        assert_eq!(d.skin_overlay_sig(), d_more_sweat.skin_overlay_sig());
        let mut d_more_oil = d;
        d_more_oil.body_oil = 0.30;
        assert_ne!(d.skin_overlay_sig(), d_more_oil.skin_overlay_sig());
    }

    #[test]
    fn obody_config_roundtrip_and_model_keys() {
        let mut cfg = ObodyConfig::default();
        assert_eq!(cfg.kb_key_vk, 0x4F);
        assert_eq!(cfg.pad_modifier, 0x0100);
        assert_eq!(cfg.pad_button, 0x0002);
        assert!(!cfg.auto_distribute);
        cfg.set_preset_for_model(0x60C2_ED33_168C_A0AB, Some("CBBE Curvy Hourglass".into()));
        assert_eq!(cfg.preset_for_model(0x60C2_ED33_168C_A0AB), Some("cbbe_curvy_hourglass"));
        let json = serde_json::to_string(&cfg).unwrap();
        let back: ObodyConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, back);
        cfg.set_preset_for_model(0x60C2_ED33_168C_A0AB, None);
        assert_eq!(cfg.preset_for_model(0x60C2_ED33_168C_A0AB), None);
    }

    #[test]
    fn facepaint_finish_pack_layers_and_sig() {
        assert!(FacepaintStyle::Off.layers().is_empty());
        for &style in &FacepaintStyle::ALL[1..] {
            let layers = style.layers();
            assert!(!layers.is_empty(), "{style:?} must have at least 1 BC4 mask layer");
            assert!(layers.len() <= 4, "{style:?} exceeds 4-layer cap");
            for l in layers {
                assert_ne!(l.mask_hash, 0, "{style:?} has zero mask_hash");
            }
        }
        assert_eq!(FacepaintStyle::CamoFull.layers().len(), 4);
        assert_eq!(FacepaintStyle::SootFullFace.layers().len(), 2);

        let mut d = BodyDetails::default();
        assert_eq!(d.facepaint_finish, FacepaintFinish::Glossy);
        d.facepaint_style = FacepaintStyle::FullFaceMask;
        d.facepaint_color = FacepaintColor::HotPink;
        d.facepaint_opacity = 0.85;
        let sig_gloss = d.skin_overlay_sig();

        for fin in FacepaintFinish::ALL {
            d.facepaint_finish = fin;
            let fp = d.pack_facepaint_u32();
            let unpacked = BodyDetails::unpack_parts(d.pack_u64(), fp);
            assert_eq!(unpacked.facepaint_style, FacepaintStyle::FullFaceMask);
            assert_eq!(unpacked.facepaint_color, FacepaintColor::HotPink);
            assert_eq!(unpacked.facepaint_finish, fin);
            assert!((unpacked.facepaint_opacity - 0.85).abs() < 1e-4);
        }

        d.facepaint_finish = FacepaintFinish::WetGloss;
        assert_ne!(d.skin_overlay_sig(), sig_gloss);
        d.facepaint_finish = FacepaintFinish::Matte;
        assert_ne!(d.skin_overlay_sig(), sig_gloss);
    }

    #[test]
    fn face_preset_separation_and_store_roundtrip() {
        let mut active = BodyPreset::stock("Curvy", BodyGender::Female);
        active.set_morph("gcbreasts", 0.9);
        active.details.body_oil = 0.5;
        active.details.facepaint_style = FacepaintStyle::FullFaceMask;
        active.details.facepaint_color = FacepaintColor::White;
        active.details.facepaint_finish = FacepaintFinish::Glossy;
        active.details.facepaint_opacity = 0.95;
        active.details.eyebrow_color = HairColorChoice::JetBlack;
        active.lips.apply_preset(LipShapePreset::FullPlump, false);
        active.grooming.insert("0x11111111".into(), "0x22222222:0x33333333".into());

        let mut new_body = BodyPreset::stock("Athletic", BodyGender::Female);
        new_body.set_morph("gcmusclebelly", 0.85);
        new_body.normal_tier = NormalTier::SixPackAbs;
        new_body.details.cellulite = 0.25;
        new_body.details.body_oil = 0.0;

        active.apply_body_only_from(&new_body);
        assert_eq!(active.name, "Athletic");
        assert_eq!(active.get_morph("gcbreasts"), 0.0);
        assert_eq!(active.get_morph("gcmusclebelly"), 0.85);
        assert_eq!(active.normal_tier, NormalTier::SixPackAbs);
        assert_eq!(active.details.cellulite, 0.25);
        assert_eq!(active.details.body_oil, 0.0);
        assert_eq!(active.details.facepaint_style, FacepaintStyle::FullFaceMask);
        assert_eq!(active.details.facepaint_color, FacepaintColor::White);
        assert_eq!(active.details.facepaint_opacity, 0.95);
        assert_eq!(active.details.eyebrow_color, HairColorChoice::JetBlack);
        assert_eq!(active.lips.preset, LipShapePreset::FullPlump);
        assert_eq!(active.grooming.get("0x11111111").map(String::as_str), Some("0x22222222:0x33333333"));

        let mut face = FacePreset::stock("Goth Look", BodyGender::Female);
        face.facepaint_style = FacepaintStyle::FullFaceLipSafe;
        face.facepaint_color = FacepaintColor::Porcelain;
        face.facepaint_opacity = 0.80;
        face.eyebrow_color = HairColorChoice::Platinum;
        face.lips.apply_preset(LipShapePreset::PoutyDoll, false);
        face.grooming.insert("0xaaaaaaaa".into(), "0xbbbbbbbb:0xcccccccc".into());

        active.apply_face_from(&face);
        assert_eq!(active.name, "Athletic");
        assert_eq!(active.get_morph("gcmusclebelly"), 0.85);
        assert_eq!(active.normal_tier, NormalTier::SixPackAbs);
        assert_eq!(active.details.facepaint_style, FacepaintStyle::FullFaceLipSafe);
        assert_eq!(active.details.facepaint_color, FacepaintColor::Porcelain);
        assert_eq!(active.details.eyebrow_color, HairColorChoice::Platinum);
        assert_eq!(active.lips.preset, LipShapePreset::PoutyDoll);
        assert_eq!(active.grooming.get("0xaaaaaaaa").map(String::as_str), Some("0xbbbbbbbb:0xcccccccc"));

        active.clear_body_to_stock();
        assert!(active.is_body_vanilla_passthrough());
        assert!(active.has_any_face_data());
        assert!(!active.is_vanilla_passthrough());

        let legacy_json =
            r#"{"schema_version":1,"enabled":true,"apply_to_npcs":true,"revision":3,"characters":{"lucia":"goth_lucia"}}"#;
        let mut assign: CharacterAssignments = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(assign.preset_for(CharacterSlot::Lucia), "goth_lucia");
        assert_eq!(assign.face_preset_for(CharacterSlot::Lucia), "");
        assign.set_face_preset(CharacterSlot::Lucia, "goth_look");
        assert_eq!(assign.face_preset_for(CharacterSlot::Lucia), "goth_look");

        let dir = std::env::temp_dir().join(format!("vi_body_face_preset_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let store = BodyStore::new(dir.clone());
        store.ensure_initialized().unwrap();
        let fp_before = store.fingerprint();
        store.save_face_preset("goth_look", &face).unwrap();
        let loaded = store.load_face_preset("goth_look").unwrap();
        assert_eq!(loaded, face);
        assert_eq!(store.list_face_preset_slugs(), vec!["goth_look".to_owned()]);
        assert_ne!(store.fingerprint(), fp_before);
        store.delete_face_preset("goth_look").unwrap();
        assert!(store.list_face_preset_slugs().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn eye_color_and_head_ethnicity_pack_roundtrip_and_face_isolation() {
        let mut eye_hashes = std::collections::HashSet::new();
        for eye in EyeColor::ALL {
            assert_eq!(EyeColor::from_u8(eye.to_u8()), eye);
            let h = eye.albedo_hash();
            if eye == EyeColor::Default {
                assert_eq!(h, 0);
            } else {
                assert_ne!(h, 0);
                assert!(eye_hashes.insert(h), "duplicate eye hash for {eye:?}");
            }
        }
        assert_eq!(eye_hashes.len(), 13);

        let mut head_albs = std::collections::HashSet::new();
        for eth in HeadEthnicity::ALL {
            assert_eq!(HeadEthnicity::from_u8(eth.to_u8()), eth);
            for is_male in [false, true] {
                let tex = eth.textures(is_male);
                if eth == HeadEthnicity::Default {
                    assert!(tex.is_none());
                } else {
                    let (alb, nrm) = tex.expect("non-default ethnicity must have textures");
                    assert_ne!(alb, 0);
                    assert_ne!(nrm, 0);
                    assert!(head_albs.insert((is_male, alb)), "duplicate head albedo for {eth:?} male={is_male}");
                }
            }
        }

        let mut body_up = std::collections::HashSet::new();
        let mut body_lo = std::collections::HashSet::new();
        let mut male_gen = std::collections::HashSet::new();
        for shade in BodySkinShade::ALL {
            assert_eq!(BodySkinShade::from_u8(shade.to_u8()), shade);
            let mg = shade.male_genitals_albedo();
            if shade == BodySkinShade::MatchEthnicity {
                assert!(mg.is_none());
            } else {
                let mh = mg.expect("male genitals albedo");
                assert_ne!(mh, 0);
                assert!(male_gen.insert(mh), "duplicate male genitals albedo for {shade:?}");
            }
            for is_male in [false, true] {
                let up = shade.upper_albedo(is_male);
                let lo = shade.lower_albedo(is_male);
                if shade == BodySkinShade::MatchEthnicity {
                    assert!(up.is_none() && lo.is_none());
                } else {
                    let (ua, uc) = up.expect("upper body albedo");
                    let (la, lc) = lo.expect("lower body albedo");
                    assert!(ua != 0 && uc != 0 && la != 0 && lc != 0);
                    assert!(body_up.insert((is_male, ua)), "duplicate upper alias for {shade:?} male={is_male}");
                    assert!(body_lo.insert((is_male, la)), "duplicate lower alias for {shade:?} male={is_male}");
                }
            }
        }
        for eth in HeadEthnicity::ALL {
            let def = eth.default_body_skin_shade();
            if eth == HeadEthnicity::Default {
                assert!(def.is_none());
            } else {
                assert!(def.is_some());
            }
        }

        let d = BodyDetails {
            eye_color: EyeColor::EmeraldGreen,
            head_ethnicity: HeadEthnicity::EastAsian,
            body_skin_shade: BodySkinShade::DeepEbony,
            ..Default::default()
        };
        assert!(!d.is_default());
        assert_ne!(d.appearance_sig(), 0);
        assert_eq!(d.effective_body_skin_shade(), Some(BodySkinShade::DeepEbony));
        let d_match = BodyDetails { head_ethnicity: HeadEthnicity::African, ..Default::default() };
        assert_eq!(d_match.effective_body_skin_shade(), Some(BodySkinShade::RichBrown));
        let d2 = BodyDetails::unpack_all(d.pack_u64(), d.pack_facepaint_u32(), d.pack_appearance_u32());
        assert_eq!(d2.eye_color, EyeColor::EmeraldGreen);
        assert_eq!(d2.head_ethnicity, HeadEthnicity::EastAsian);
        assert_eq!(d2.body_skin_shade, BodySkinShade::DeepEbony);

        let mut active = BodyPreset::stock("Curvy", BodyGender::Female);
        active.details.eye_color = EyeColor::OceanBlue;
        active.details.head_ethnicity = HeadEthnicity::African;
        active.details.body_skin_shade = BodySkinShade::DeepEbony;
        let new_body = BodyPreset::stock("Athletic", BodyGender::Female);
        active.apply_body_only_from(&new_body);
        assert_eq!(active.details.eye_color, EyeColor::OceanBlue);
        assert_eq!(active.details.head_ethnicity, HeadEthnicity::African);
        assert_eq!(active.details.body_skin_shade, BodySkinShade::DeepEbony);

        let face = FacePreset::from_draft("Blue Eyes", CharacterSlot::Lucia, &active, BTreeMap::new());
        assert_eq!(face.eye_color, EyeColor::OceanBlue);
        assert_eq!(face.head_ethnicity, HeadEthnicity::African);
        assert_eq!(face.body_skin_shade, BodySkinShade::DeepEbony);
        assert!(!face.is_neutral());
        active.clear_face_to_stock();
        assert_eq!(active.details.eye_color, EyeColor::Default);
        assert_eq!(active.details.head_ethnicity, HeadEthnicity::Default);
        assert_eq!(active.details.body_skin_shade, BodySkinShade::MatchEthnicity);
        active.apply_face_from(&face);
        assert_eq!(active.details.eye_color, EyeColor::OceanBlue);
        assert_eq!(active.details.head_ethnicity, HeadEthnicity::African);
        assert_eq!(active.details.body_skin_shade, BodySkinShade::DeepEbony);
    }

    #[test]
    fn male_body_hair_removed_flags_and_tanline_gender_labels() {
        let legacy: BodyDetails = serde_json::from_str(r#"{"cellulite": 0.25}"#).expect("legacy json");
        assert!(!legacy.chest_hair_removed);
        assert!(!legacy.arm_hair_removed);
        assert!(!legacy.leg_hair_removed);
        assert!(!legacy.full_body_hair_removed);

        let mut d = BodyDetails::default();
        assert!(d.is_default());
        assert_eq!(d.body_hair_sig(), 0);
        assert_eq!(d.appearance_sig(), 0);
        d.arm_hair_removed = true;
        assert!(!d.is_default());
        let arm_only_sig = d.body_hair_sig();
        assert_ne!(arm_only_sig, 0);
        assert_eq!(d.appearance_sig(), 0);
        d.chest_hair_removed = true;
        assert_ne!(d.body_hair_sig(), arm_only_sig);
        d.leg_hair_removed = true;
        d.eye_color = EyeColor::IceBlue;
        d.full_body_hair_removed = true;
        let round = BodyDetails::unpack_all(d.pack_u64(), d.pack_facepaint_u32(), d.pack_appearance_u32());
        assert!(round.chest_hair_removed);
        assert!(round.arm_hair_removed);
        assert!(round.leg_hair_removed);
        assert!(round.full_body_hair_removed);
        assert_eq!(round.eye_color, EyeColor::IceBlue);

        assert_eq!(TanlinesStyle::Bikini.label_for_gender(false), "Bikini");
        assert_eq!(TanlinesStyle::Bikini.label_for_gender(true), "Swim Trunks");
        assert_eq!(TanlinesStyle::HalterBikini.label_for_gender(true), "Boardshorts");
        assert_eq!(TanlinesStyle::TankShorts.label_for_gender(true), "Tank & Shorts");
        assert_eq!(TanlinesStyle::CropBikini.label_for_gender(true), "T-Shirt (Farmer's)");
        assert_eq!(TanlinesStyle::SunburnBikini.label_for_gender(true), "Beach Sunburn");
        for st in TanlinesStyle::ALL {
            assert!(!st.label_for_gender(true).to_ascii_lowercase().contains("bikini"));
        }
    }
}
