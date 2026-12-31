use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime};

use bbc_runtime::{folders, title};

use crate::{gamepad, starter};

pub const VK_LBUTTON: i32 = 0x01;
pub const VK_RBUTTON: i32 = 0x02;
pub const VK_MBUTTON: i32 = 0x04;
pub const VK_XBUTTON1: i32 = 0x05;
pub const VK_XBUTTON2: i32 = 0x06;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12;
pub const VK_WHEEL_UP: i32 = 0x101;
pub const VK_WHEEL_DOWN: i32 = 0x102;

#[inline]
pub const fn is_wheel_vk(vk: i32) -> bool {
    vk == VK_WHEEL_UP || vk == VK_WHEEL_DOWN
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    OpenModal,
    QuickStart,
    EndScene,
    SpendTime,
    SendHome,
    NextStage,
    PrevStage,
    NextPack,
    PrevPack,
    SpeedUp,
    SpeedDown,
    CycleCamera,
    CycleOutfit,
    Climax,
    MoveMod,
    CamYawLeft,
    CamYawRight,
    CamPitchUp,
    CamPitchDown,
    CamZoomIn,
    CamZoomOut,
    ErectDown,
    ErectUp,
    NudgeTarget,
    NudgeLeft,
    NudgeRight,
    NudgeForward,
    NudgeBack,
    NudgeDown,
    NudgeUp,
    NudgeRotLeft,
    NudgeRotRight,
    NudgeReset,
}

impl Action {
    pub const ALL: &'static [Action] = &[
        Action::OpenModal,
        Action::QuickStart,
        Action::EndScene,
        Action::SpendTime,
        Action::SendHome,
        Action::NextStage,
        Action::PrevStage,
        Action::NextPack,
        Action::PrevPack,
        Action::SpeedUp,
        Action::SpeedDown,
        Action::CycleCamera,
        Action::CycleOutfit,
        Action::Climax,
        Action::MoveMod,
        Action::CamYawLeft,
        Action::CamYawRight,
        Action::CamPitchUp,
        Action::CamPitchDown,
        Action::CamZoomIn,
        Action::CamZoomOut,
        Action::ErectDown,
        Action::ErectUp,
        Action::NudgeTarget,
        Action::NudgeLeft,
        Action::NudgeRight,
        Action::NudgeForward,
        Action::NudgeBack,
        Action::NudgeDown,
        Action::NudgeUp,
        Action::NudgeRotLeft,
        Action::NudgeRotRight,
        Action::NudgeReset,
    ];

    pub const fn ini_key(self) -> &'static str {
        match self {
            Self::OpenModal => "open_modal",
            Self::QuickStart => "quick_start",
            Self::EndScene => "end_scene",
            Self::SpendTime => "spend_time",
            Self::SendHome => "send_home",
            Self::NextStage => "next_stage",
            Self::PrevStage => "prev_stage",
            Self::NextPack => "next_pack",
            Self::PrevPack => "prev_pack",
            Self::SpeedUp => "speed_up",
            Self::SpeedDown => "speed_down",
            Self::CycleCamera => "cycle_camera",
            Self::CycleOutfit => "cycle_outfit",
            Self::Climax => "climax",
            Self::MoveMod => "kb_move_mod",
            Self::CamYawLeft => "cam_yaw_left",
            Self::CamYawRight => "cam_yaw_right",
            Self::CamPitchUp => "cam_pitch_up",
            Self::CamPitchDown => "cam_pitch_down",
            Self::CamZoomIn => "cam_zoom_in",
            Self::CamZoomOut => "cam_zoom_out",
            Self::ErectDown => "erect_down",
            Self::ErectUp => "erect_up",
            Self::NudgeTarget => "nudge_target",
            Self::NudgeLeft => "nudge_left",
            Self::NudgeRight => "nudge_right",
            Self::NudgeForward => "nudge_forward",
            Self::NudgeBack => "nudge_back",
            Self::NudgeDown => "nudge_down",
            Self::NudgeUp => "nudge_up",
            Self::NudgeRotLeft => "nudge_rot_left",
            Self::NudgeRotRight => "nudge_rot_right",
            Self::NudgeReset => "nudge_reset",
        }
    }

    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_ini_key(k: &str) -> Option<Self> {
        let low = k.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|a| a.ini_key() == low)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Default = 0,
    Tkl = 1,
    VodkaSafe = 2,
    VodkaTkl = 3,
    Custom = 4,
}

impl Preset {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Tkl => "tkl",
            Self::VodkaSafe => "vodka_safe",
            Self::VodkaTkl => "vodka_tkl",
            Self::Custom => "custom",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default (Full KB)",
            Self::Tkl => "TKL / 60% (No Numpad)",
            Self::VodkaSafe => "VODKA-Safe (No F7/F10)",
            Self::VodkaTkl => "VODKA + TKL",
            Self::Custom => "Custom (intimacy-keys.ini)",
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" => Some(Self::Default),
            "tkl" | "60" | "no_numpad" => Some(Self::Tkl),
            "vodka" | "vodka_safe" | "vodka-safe" => Some(Self::VodkaSafe),
            "vodka_tkl" | "vodka-tkl" => Some(Self::VodkaTkl),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn from_choice_idx(i: usize) -> Self {
        match i {
            0 => Self::Default,
            1 => Self::Tkl,
            2 => Self::VodkaSafe,
            3 => Self::VodkaTkl,
            _ => Self::Custom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub modifier: i32,
    pub key: i32,
}

impl KeyChord {
    pub const NONE: Self = Self { modifier: 0, key: 0 };

    pub const fn single(vk: i32) -> Self {
        Self { modifier: 0, key: vk }
    }

    pub const fn combo(modifier: i32, key: i32) -> Self {
        if key == 0 {
            Self::NONE
        } else if modifier == 0 || modifier == key || is_wheel_vk(modifier) {
            Self { modifier: 0, key }
        } else {
            Self { modifier, key }
        }
    }

    #[inline]
    pub const fn is_none(self) -> bool {
        self.key == 0
    }

    #[inline]
    pub const fn is_wheel(self) -> bool {
        is_wheel_vk(self.key)
    }

    pub fn format_ini(self) -> String {
        match (self.modifier, self.key) {
            (_, 0) => "None".to_owned(),
            (0, k) => vk_to_name(k),
            (m, k) => format!("{}+{}", vk_to_name(m), vk_to_name(k)),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("none") || t == "0" {
            return Some(Self::NONE);
        }
        if t != "+"
            && let Some((m_s, k_s)) = t.split_once('+')
            && !m_s.trim().is_empty()
            && !k_s.trim().is_empty()
        {
            let m = name_to_vk(m_s)?;
            let k = name_to_vk(k_s)?;
            if k == 0 {
                return Some(Self::NONE);
            }
            return Some(Self::combo(m, k));
        }
        let k = name_to_vk(t)?;
        Some(if k == 0 { Self::NONE } else { Self::single(k) })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPair(pub KeyChord, pub KeyChord);

impl KeyPair {
    pub const NONE: Self = Self(KeyChord::NONE, KeyChord::NONE);

    pub const fn single(vk: i32) -> Self {
        Self(KeyChord::single(vk), KeyChord::NONE)
    }

    pub const fn combo(modifier: i32, vk: i32) -> Self {
        Self(KeyChord::combo(modifier, vk), KeyChord::NONE)
    }

    pub const fn dual(a: i32, b: i32) -> Self {
        Self(KeyChord::single(a), KeyChord::single(b))
    }

    #[inline]
    pub const fn is_none(self) -> bool {
        self.0.is_none() && self.1.is_none()
    }

    #[inline]
    pub const fn uses_wheel(self) -> bool {
        self.0.is_wheel() || self.1.is_wheel()
    }

    pub fn format_ini(self) -> String {
        match (self.0.is_none(), self.1.is_none()) {
            (true, true) => "None".to_owned(),
            (false, true) => self.0.format_ini(),
            (true, false) => self.1.format_ini(),
            (false, false) => format!("{}, {}", self.0.format_ini(), self.1.format_ini()),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") || trimmed == "0" {
            return Some(Self::NONE);
        }
        if trimmed == "," {
            return Some(Self::single(0xBC));
        }
        let mut parts = trimmed.split(',').map(str::trim).filter(|s| !s.is_empty());
        let first = KeyChord::parse_ini(parts.next()?)?;
        let second = match parts.next() {
            Some(s) => KeyChord::parse_ini(s).unwrap_or(KeyChord::NONE),
            None => KeyChord::NONE,
        };
        if first.is_none() && !second.is_none() {
            Some(Self(second, KeyChord::NONE))
        } else if first == second {
            Some(Self(first, KeyChord::NONE))
        } else {
            Some(Self(first, second))
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KbModSet {
    vks: [i32; 16],
    len: usize,
}

impl KbModSet {
    pub const EMPTY: Self = Self { vks: [0; 16], len: 0 };

    #[inline]
    pub fn push(&mut self, vk: i32) {
        if vk <= 0 || is_wheel_vk(vk) || self.len >= self.vks.len() {
            return;
        }
        if !self.vks[..self.len].contains(&vk) {
            self.vks[self.len] = vk;
            self.len += 1;
        }
    }

    #[inline]
    pub fn push_pair_mods(&mut self, kp: KeyPair) {
        self.push(kp.0.modifier);
        self.push(kp.1.modifier);
    }

    #[inline]
    pub fn as_slice(&self) -> &[i32] {
        &self.vks[..self.len]
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadAction {
    SpendTime,
    SendHome,
    OpenModal,
    QuickStart,
    EndScene,
    NextStage,
    PrevStage,
    NextPack,
    PrevPack,
    SpeedUp,
    SpeedDown,
    CycleCamera,
    CycleOutfit,
    Climax,
    MoveMod,
    ResetPos,
    ErectUp,
    ErectDown,
}

impl PadAction {
    pub const ALL: &'static [PadAction] = &[
        PadAction::SpendTime,
        PadAction::SendHome,
        PadAction::OpenModal,
        PadAction::QuickStart,
        PadAction::EndScene,
        PadAction::NextStage,
        PadAction::PrevStage,
        PadAction::NextPack,
        PadAction::PrevPack,
        PadAction::SpeedUp,
        PadAction::SpeedDown,
        PadAction::CycleCamera,
        PadAction::CycleOutfit,
        PadAction::Climax,
        PadAction::MoveMod,
        PadAction::ResetPos,
        PadAction::ErectUp,
        PadAction::ErectDown,
    ];

    pub const fn ini_key(self) -> &'static str {
        match self {
            Self::SpendTime => "pad_spend_time",
            Self::SendHome => "pad_send_home",
            Self::OpenModal => "pad_open_modal",
            Self::QuickStart => "pad_quick_start",
            Self::EndScene => "pad_end_scene",
            Self::NextStage => "pad_next_stage",
            Self::PrevStage => "pad_prev_stage",
            Self::NextPack => "pad_next_pack",
            Self::PrevPack => "pad_prev_pack",
            Self::SpeedUp => "pad_speed_up",
            Self::SpeedDown => "pad_speed_down",
            Self::CycleCamera => "pad_cycle_camera",
            Self::CycleOutfit => "pad_cycle_outfit",
            Self::Climax => "pad_climax",
            Self::MoveMod => "pad_move_mod",
            Self::ResetPos => "pad_reset_pos",
            Self::ErectUp => "pad_erect_up",
            Self::ErectDown => "pad_erect_down",
        }
    }

    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn from_ini_key(k: &str) -> Option<Self> {
        let low = k.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().find(|a| a.ini_key() == low)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadBind {
    pub modifier: u32,
    pub button: u32,
}

impl PadBind {
    pub const NONE: Self = Self { modifier: 0, button: 0 };

    pub const fn single(button: u32) -> Self {
        Self { modifier: 0, button }
    }

    pub const fn combo(modifier: u32, button: u32) -> Self {
        Self { modifier, button }
    }

    pub fn format_ini(self) -> String {
        match (self.modifier, self.button) {
            (_, 0) => "None".to_owned(),
            (0, b) => pad_btn_to_name(b).to_owned(),
            (m, b) => format!("{}+{}", pad_btn_to_name(m), pad_btn_to_name(b)),
        }
    }

    pub fn format_display(self) -> String {
        match (self.modifier, self.button) {
            (_, 0) => "None".to_owned(),
            (0, b) => pad_btn_to_display_name(b).to_owned(),
            (m, b) => format!("{}+{}", pad_btn_to_display_name(m), pad_btn_to_display_name(b)),
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("none") || t == "0" {
            return Some(Self::NONE);
        }
        if let Some((m_s, b_s)) = t.split_once('+') {
            let m = name_to_pad_btn(m_s)?;
            let b = name_to_pad_btn(b_s)?;
            if b == 0 {
                return Some(Self::NONE);
            }
            if m == 0 || m == b {
                return Some(Self::single(b));
            }
            Some(Self::combo(m, b))
        } else {
            let b = name_to_pad_btn(t)?;
            Some(Self::single(b))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings {
    pub preset: Preset,
    pub controller_swap_modifiers: bool,
    pub keys: [KeyPair; Action::ALL.len()],
    pub pad: [PadBind; PadAction::ALL.len()],
}

impl Bindings {
    pub fn for_preset(preset: Preset) -> Self {
        let mut keys = [KeyPair::NONE; Action::ALL.len()];
        keys[Action::OpenModal.idx()] = KeyPair::single(0x76);
        keys[Action::QuickStart.idx()] = KeyPair::single(0x77);
        keys[Action::EndScene.idx()] = KeyPair::dual(0x08, 0x79);
        keys[Action::SpendTime.idx()] = KeyPair::NONE;
        keys[Action::SendHome.idx()] = KeyPair::NONE;
        keys[Action::NextStage.idx()] = KeyPair::dual(0xDD, 0x21);
        keys[Action::PrevStage.idx()] = KeyPair::dual(0xDB, 0x22);
        keys[Action::NextPack.idx()] = KeyPair::dual(0xDC, 0x2D);
        keys[Action::PrevPack.idx()] = KeyPair::single(0x2E);
        keys[Action::SpeedUp.idx()] = KeyPair::dual(0xBB, 0x6B);
        keys[Action::SpeedDown.idx()] = KeyPair::dual(0xBD, 0x6D);
        keys[Action::CycleCamera.idx()] = KeyPair::single(0x75);
        keys[Action::CycleOutfit.idx()] = KeyPair::single(0x78);
        keys[Action::Climax.idx()] = KeyPair::single(b'C' as i32);

        keys[Action::CamYawLeft.idx()] = KeyPair::single(b'J' as i32);
        keys[Action::CamYawRight.idx()] = KeyPair::single(b'L' as i32);
        keys[Action::CamPitchUp.idx()] = KeyPair::single(b'I' as i32);
        keys[Action::CamPitchDown.idx()] = KeyPair::single(b'K' as i32);
        keys[Action::CamZoomIn.idx()] = KeyPair::single(b'O' as i32);
        keys[Action::CamZoomOut.idx()] = KeyPair::single(b'P' as i32);

        keys[Action::ErectDown.idx()] = KeyPair::single(0x61);
        keys[Action::ErectUp.idx()] = KeyPair::single(0x63);
        keys[Action::NudgeTarget.idx()] = KeyPair::single(0x60);
        keys[Action::NudgeLeft.idx()] = KeyPair::single(0x64);
        keys[Action::NudgeRight.idx()] = KeyPair::single(0x66);
        keys[Action::NudgeForward.idx()] = KeyPair::single(0x68);
        keys[Action::NudgeBack.idx()] = KeyPair::single(0x62);
        keys[Action::NudgeDown.idx()] = KeyPair::single(0x67);
        keys[Action::NudgeUp.idx()] = KeyPair::single(0x69);
        keys[Action::NudgeRotLeft.idx()] = KeyPair::single(0x6F);
        keys[Action::NudgeRotRight.idx()] = KeyPair::single(0x6A);
        keys[Action::NudgeReset.idx()] = KeyPair::single(0x65);

        if matches!(preset, Preset::VodkaSafe | Preset::VodkaTkl) {
            keys[Action::OpenModal.idx()] = KeyPair::single(0x74);
            keys[Action::EndScene.idx()] = KeyPair::single(0x08);
        }

        if matches!(preset, Preset::Tkl | Preset::VodkaTkl) {
            keys[Action::NextPack.idx()] = KeyPair::single(0x2D);
            keys[Action::SpeedUp.idx()] = KeyPair::single(0xBB);
            keys[Action::SpeedDown.idx()] = KeyPair::single(0xBD);
            keys[Action::ErectDown.idx()] = KeyPair::single(0xBA);
            keys[Action::ErectUp.idx()] = KeyPair::single(0xDE);
            keys[Action::NudgeTarget.idx()] = KeyPair::single(0xDC);
            keys[Action::NudgeLeft.idx()] = KeyPair::single(0x25);
            keys[Action::NudgeRight.idx()] = KeyPair::single(0x27);
            keys[Action::NudgeForward.idx()] = KeyPair::single(0x26);
            keys[Action::NudgeBack.idx()] = KeyPair::single(0x28);
            keys[Action::NudgeDown.idx()] = KeyPair::single(0x23);
            keys[Action::NudgeUp.idx()] = KeyPair::single(0x24);
            keys[Action::NudgeRotLeft.idx()] = KeyPair::single(0xBC);
            keys[Action::NudgeRotRight.idx()] = KeyPair::single(0xBE);
            keys[Action::NudgeReset.idx()] = KeyPair::single(0xBF);
        }

        let effective = if preset == Preset::Custom { Preset::Default } else { preset };
        Self { preset: effective, controller_swap_modifiers: false, keys, pad: Self::pad_defaults(false) }
    }

    pub fn pad_defaults(swapped: bool) -> [PadBind; PadAction::ALL.len()] {
        let act = if swapped { gamepad::BTN_RB } else { gamepad::BTN_LB };
        let mv = if swapped { gamepad::BTN_LB } else { gamepad::BTN_RB };
        let mut pad = [PadBind::NONE; PadAction::ALL.len()];
        pad[PadAction::SpendTime.idx()] = PadBind::NONE;
        pad[PadAction::SendHome.idx()] = PadBind::NONE;
        pad[PadAction::OpenModal.idx()] = PadBind::NONE;
        pad[PadAction::QuickStart.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_UP);
        pad[PadAction::EndScene.idx()] = PadBind::combo(act, gamepad::BTN_B);
        pad[PadAction::NextStage.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_RIGHT);
        pad[PadAction::PrevStage.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_LEFT);
        pad[PadAction::NextPack.idx()] = PadBind::combo(act, gamepad::BTN_X);
        pad[PadAction::PrevPack.idx()] = PadBind::combo(act, gamepad::BTN_A);
        pad[PadAction::SpeedUp.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_UP);
        pad[PadAction::SpeedDown.idx()] = PadBind::combo(act, gamepad::BTN_DPAD_DOWN);
        pad[PadAction::CycleCamera.idx()] = PadBind::combo(act, mv);
        pad[PadAction::CycleOutfit.idx()] = PadBind::combo(act, gamepad::BTN_Y);
        pad[PadAction::Climax.idx()] = PadBind::combo(act, gamepad::BTN_RTHUMB);
        pad[PadAction::MoveMod.idx()] = PadBind::single(mv);
        pad[PadAction::ResetPos.idx()] = PadBind::combo(mv, gamepad::BTN_LTHUMB);
        pad[PadAction::ErectUp.idx()] = PadBind::NONE;
        pad[PadAction::ErectDown.idx()] = PadBind::NONE;
        pad
    }

    pub fn detect_pad_preset(&self) -> &'static str {
        if self.pad == Self::pad_defaults(false) {
            "standard"
        } else if self.pad == Self::pad_defaults(true) {
            "swapped"
        } else {
            "custom"
        }
    }

    pub fn detect_preset(&self) -> Preset {
        for p in [Preset::Default, Preset::Tkl, Preset::VodkaSafe, Preset::VodkaTkl] {
            if Self::for_preset(p).keys == self.keys {
                return p;
            }
        }
        Preset::Custom
    }

    #[inline]
    pub fn get(&self, action: Action) -> KeyPair {
        self.keys[action.idx()]
    }

    #[inline]
    pub fn get_pad(&self, action: PadAction) -> PadBind {
        self.pad[action.idx()]
    }

    #[inline]
    pub fn move_mod_mask(&self) -> u32 {
        let b = self.pad[PadAction::MoveMod.idx()];
        b.modifier | b.button
    }

    #[inline]
    pub fn crib_used_pad_modifiers(&self) -> u32 {
        self.pad[PadAction::SpendTime.idx()].modifier | self.pad[PadAction::SendHome.idx()].modifier
    }

    #[inline]
    pub fn scene_used_pad_modifiers(&self) -> u32 {
        let mut m = self.move_mod_mask();
        for &a in &[
            PadAction::EndScene,
            PadAction::NextStage,
            PadAction::PrevStage,
            PadAction::NextPack,
            PadAction::PrevPack,
            PadAction::SpeedUp,
            PadAction::SpeedDown,
            PadAction::CycleCamera,
            PadAction::CycleOutfit,
            PadAction::Climax,
            PadAction::ResetPos,
            PadAction::ErectUp,
            PadAction::ErectDown,
        ] {
            m |= self.pad[a.idx()].modifier;
        }
        m
    }

    #[inline]
    pub fn freeroam_used_pad_modifiers(&self) -> u32 {
        self.crib_used_pad_modifiers()
            | self.pad[PadAction::OpenModal.idx()].modifier
            | self.pad[PadAction::QuickStart.idx()].modifier
    }

    pub fn crib_used_kb_modifiers(&self) -> KbModSet {
        let mut s = KbModSet::EMPTY;
        s.push_pair_mods(self.keys[Action::SpendTime.idx()]);
        s.push_pair_mods(self.keys[Action::SendHome.idx()]);
        s
    }

    pub fn freeroam_used_kb_modifiers(&self) -> KbModSet {
        let mut s = self.crib_used_kb_modifiers();
        s.push_pair_mods(self.keys[Action::OpenModal.idx()]);
        s.push_pair_mods(self.keys[Action::QuickStart.idx()]);
        s
    }

    pub fn scene_used_kb_modifiers(&self) -> KbModSet {
        let mut s = KbModSet::EMPTY;
        let mv = self.keys[Action::MoveMod.idx()];
        s.push(mv.0.modifier);
        s.push(mv.0.key);
        s.push(mv.1.modifier);
        s.push(mv.1.key);
        for &a in &[
            Action::EndScene,
            Action::NextStage,
            Action::PrevStage,
            Action::NextPack,
            Action::PrevPack,
            Action::SpeedUp,
            Action::SpeedDown,
            Action::CycleCamera,
            Action::CycleOutfit,
            Action::Climax,
            Action::ErectUp,
            Action::ErectDown,
            Action::NudgeTarget,
            Action::NudgeLeft,
            Action::NudgeRight,
            Action::NudgeForward,
            Action::NudgeBack,
            Action::NudgeDown,
            Action::NudgeUp,
            Action::NudgeRotLeft,
            Action::NudgeRotRight,
            Action::NudgeReset,
        ] {
            s.push_pair_mods(self.keys[a.idx()]);
        }
        s
    }

    #[inline]
    pub fn any_action_mod_held(&self, pad: &gamepad::PadState) -> bool {
        pad.any_held(self.scene_used_pad_modifiers())
    }

    pub fn to_ini(&self) -> String {
        let mut s = String::from(
            "; Intimacy keys for keyboard, mouse and controller. Edit them here, in the BBC Continued launcher or in Pause Menu > Mod Settings > Intimacy.\r\n\
             ; Changes count at once, also while the game runs.\r\n\
             ; Keyboard & Mouse names: F1..F12, Backspace, Tab, Enter, Space, Insert, Delete, Home, End, PageUp, PageDown,\r\n\
             ; Left, Right, Up, Down, A..Z, 0..9, Numpad0..Numpad9, NumpadDiv, NumpadMul, NumpadAdd, NumpadSub,\r\n\
             ; LeftBracket, RightBracket, Plus, Minus, Semicolon, Quote, Comma, Period, Slash, Backslash, Tilde,\r\n\
             ; Shift, Ctrl, Alt, LMB, RMB, MMB, Mouse4, Mouse5, WheelUp, WheelDown, None.\r\n\
             ; KB+M combos use '+' (e.g. spend_time = Alt+E, send_home = Ctrl+G, next_stage = Alt+WheelUp). Comma separates 2 alternates.\r\n\
             ; Controller names: A, B, X, Y, LB, RB, LT, RT, L3, R3, DpadUp, DpadDown, DpadLeft, DpadRight, Start, Back, None.\r\n\
             ; Combos use '+' (e.g. pad_end_scene = LB+B). PlayStation names (L1/R1/L2/R2/Cross/Circle/Square/Triangle) also parse.\r\n\r\n",
        );
        s.push_str(&format!("preset = {}\r\n", self.detect_preset().id()));
        s.push_str(&format!("controller_swap_modifiers = {}\r\n\r\n", u8::from(self.controller_swap_modifiers)));
        for &a in Action::ALL {
            s.push_str(&format!("{} = {}\r\n", a.ini_key(), self.keys[a.idx()].format_ini()));
        }
        s.push_str("\r\n; Controller bindings\r\n");
        for &pa in PadAction::ALL {
            s.push_str(&format!("{} = {}\r\n", pa.ini_key(), self.pad[pa.idx()].format_ini()));
        }
        s
    }

    pub fn parse_ini(text: &str) -> Self {
        let mut preset_hint = Preset::Default;
        let mut swap_mod = false;
        let mut overrides: Vec<(Action, KeyPair)> = Vec::new();
        let mut pad_overrides: Vec<(PadAction, PadBind)> = Vec::new();

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("preset") {
                if let Some(p) = Preset::from_id(v) {
                    preset_hint = p;
                }
            } else if k.eq_ignore_ascii_case("controller_swap_modifiers") {
                swap_mod = v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("on");
            } else if let Some(pa) = PadAction::from_ini_key(k)
                && let Some(pb) = PadBind::parse_ini(v)
            {
                pad_overrides.push((pa, pb));
            } else if let Some(act) = Action::from_ini_key(k)
                && let Some(kp) = KeyPair::parse_ini(v)
            {
                overrides.push((act, kp));
            }
        }

        let mut b = Self::for_preset(preset_hint);
        b.controller_swap_modifiers = swap_mod;
        b.pad = Self::pad_defaults(swap_mod);
        for (act, kp) in overrides {
            b.keys[act.idx()] = kp;
        }
        for (pa, pb) in pad_overrides {
            b.pad[pa.idx()] = pb;
        }
        b.preset = b.detect_preset();
        if b.detect_pad_preset() == "swapped" {
            b.controller_swap_modifiers = true;
        } else if b.detect_pad_preset() == "standard" {
            b.controller_swap_modifiers = false;
        }
        b
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KbmIconMap {
    slots: [(u32, i32); 16],
}

impl KbmIconMap {
    pub const fn vodka_default() -> Self {
        Self {
            slots: [
                (gamepad::BTN_Y, b'F' as i32),
                (gamepad::BTN_X, 0x20),
                (gamepad::BTN_A, VK_SHIFT),
                (gamepad::BTN_B, b'R' as i32),
                (gamepad::BTN_LB, 0x09),
                (gamepad::BTN_RB, b'Q' as i32),
                (gamepad::BTN_LT, VK_RBUTTON),
                (gamepad::BTN_RT, VK_LBUTTON),
                (gamepad::BTN_LTHUMB, VK_CONTROL),
                (gamepad::BTN_RTHUMB, b'C' as i32),
                (gamepad::BTN_DPAD_RIGHT, b'E' as i32),
                (gamepad::BTN_DPAD_UP, 0x26),
                (gamepad::BTN_DPAD_DOWN, 0x28),
                (gamepad::BTN_DPAD_LEFT, 0x25),
                (gamepad::BTN_BACK, b'V' as i32),
                (gamepad::BTN_START, 0x1B),
            ],
        }
    }

    pub const fn larp_default() -> Self {
        Self {
            slots: [
                (gamepad::BTN_Y, b'Y' as i32),
                (gamepad::BTN_X, b'X' as i32),
                (gamepad::BTN_A, 0x0D),
                (gamepad::BTN_B, 0x08),
                (gamepad::BTN_LB, b'Q' as i32),
                (gamepad::BTN_RB, b'E' as i32),
                (gamepad::BTN_LT, b'Z' as i32),
                (gamepad::BTN_RT, b'C' as i32),
                (gamepad::BTN_LTHUMB, b'F' as i32),
                (gamepad::BTN_RTHUMB, b'H' as i32),
                (gamepad::BTN_DPAD_RIGHT, 0x27),
                (gamepad::BTN_DPAD_UP, 0x26),
                (gamepad::BTN_DPAD_DOWN, 0x28),
                (gamepad::BTN_DPAD_LEFT, 0x25),
                (gamepad::BTN_BACK, 0x09),
                (gamepad::BTN_START, 0x1B),
            ],
        }
    }

    fn is_labelable_keycap_vk(vk: i32) -> bool {
        matches!(
            vk,
            VK_LBUTTON
                | VK_RBUTTON
                | VK_MBUTTON
                | VK_XBUTTON1
                | VK_XBUTTON2
                | 0x08
                | 0x09
                | 0x0D
                | VK_SHIFT
                | VK_CONTROL
                | VK_MENU
                | 0x1B
                | 0x20
                | 0x25..=0x28
                | 0x30..=0x39
                | 0x41..=0x5A
        )
    }

    #[inline]
    fn normalize_mod_vk(vk: i32) -> i32 {
        match vk {
            0xA0 | 0xA1 => VK_SHIFT,
            0xA2 | 0xA3 => VK_CONTROL,
            0xA4 | 0xA5 => VK_MENU,
            other => other,
        }
    }

    fn set_slot(&mut self, pad_btn: u32, vk: i32) {
        for slot in &mut self.slots {
            if slot.0 == pad_btn {
                slot.1 = vk;
                return;
            }
        }
    }

    pub fn parse_bindings_ini(text: &str) -> Self {
        let mut map = Self::vodka_default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let pad_btn = match k.trim().to_ascii_lowercase().as_str() {
                "a" => gamepad::BTN_A,
                "b" => gamepad::BTN_B,
                "x" => gamepad::BTN_X,
                "y" => gamepad::BTN_Y,
                "lb" | "leftshoulder" => gamepad::BTN_LB,
                "rb" | "rightshoulder" => gamepad::BTN_RB,
                "lt" | "lefttrigger" => gamepad::BTN_LT,
                "rt" | "righttrigger" => gamepad::BTN_RT,
                "ls" | "leftstick" => gamepad::BTN_LTHUMB,
                "rs" | "rightstick" => gamepad::BTN_RTHUMB,
                "menu" | "start" => gamepad::BTN_START,
                "view" | "back" => gamepad::BTN_BACK,
                "dpadup" | "up" => gamepad::BTN_DPAD_UP,
                "dpaddown" | "down" => gamepad::BTN_DPAD_DOWN,
                "dpadleft" | "left" => gamepad::BTN_DPAD_LEFT,
                "dpadright" | "right" => gamepad::BTN_DPAD_RIGHT,
                _ => continue,
            };
            let first_vk = v
                .split(',')
                .filter_map(|tok| name_to_vk(tok.trim()).map(Self::normalize_mod_vk))
                .find(|&vk| Self::is_labelable_keycap_vk(vk))
                .unwrap_or(0);
            map.set_slot(pad_btn, first_vk);
        }
        map
    }

    pub fn vk_to_pad_btn(&self, vk: i32) -> u32 {
        let norm = Self::normalize_mod_vk(vk);
        if norm == 0 || is_wheel_vk(norm) {
            return 0;
        }
        for &(btn, slot_vk) in &self.slots {
            if slot_vk == norm {
                return btn;
            }
        }
        0
    }

    pub fn chord_to_icon_pad(&self, kp: KeyPair) -> Option<PadBind> {
        if kp.is_none() {
            return Some(PadBind::NONE);
        }
        let chord = if !kp.0.is_none() { kp.0 } else { kp.1 };
        let key_btn = self.vk_to_pad_btn(chord.key);
        if key_btn == 0 {
            return None;
        }
        if chord.modifier != 0 {
            let mod_btn = self.vk_to_pad_btn(chord.modifier);
            if mod_btn == 0 || mod_btn == key_btn {
                return None;
            }
            Some(PadBind::combo(mod_btn, key_btn))
        } else {
            Some(PadBind::single(key_btn))
        }
    }
}

/// The other starters are closer to VODKA, which uses F7 and F10 itself. Ports that have converted
/// the game are too, although some of them call it `larp.exe`.
fn running_in_larp() -> bool {
    let named_larp = |program: PathBuf| program.file_stem()?.to_str().map(|name| name.to_ascii_lowercase().starts_with("larp"));
    !title::is_the_program() && std::env::current_exe().ok().and_then(named_larp).unwrap_or(false)
}

fn load_kbm_icon_map() -> (KbmIconMap, Option<PathBuf>, Option<SystemTime>) {
    if let Some(path) = starter::bindings()
        && let Ok(Some(text)) = text_file::read(&path)
    {
        let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        let map = KbmIconMap::parse_bindings_ini(&text);
        tracing::info!("intimacy: loaded native keycap icon map from {}", path.display());
        return (map, Some(path), mtime);
    }
    let fallback = if running_in_larp() { KbmIconMap::larp_default() } else { KbmIconMap::vodka_default() };
    (fallback, None, None)
}

fn sanitize_crib_kb_binds(b: &mut Bindings, icon_map: &KbmIconMap) -> bool {
    let mut changed = false;
    for action in [Action::SpendTime, Action::SendHome] {
        let kp = b.keys[action.idx()];
        if !kp.is_none() && icon_map.chord_to_icon_pad(kp).is_none() {
            tracing::warn!(
                "intimacy: {} = '{}' has no native keycap icon in active bindings.ini; resetting to Game Prompt (None)",
                action.ini_key(),
                kp.format_ini()
            );
            b.keys[action.idx()] = KeyPair::NONE;
            changed = true;
        }
    }
    changed
}

struct State {
    bindings: Bindings,
    icon_map: KbmIconMap,
    bindings_ini_path: Option<PathBuf>,
    bindings_ini_mtime: Option<SystemTime>,
    last_check: Instant,
    last_mtime: Option<SystemTime>,
    initialized: bool,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            bindings: Bindings::for_preset(Preset::Default),
            icon_map: KbmIconMap::vodka_default(),
            bindings_ini_path: None,
            bindings_ini_mtime: None,
            last_check: Instant::now(),
            last_mtime: None,
            initialized: false,
        })
    })
}

pub fn ini_path() -> PathBuf {
    let other = std::env::var_os("BBC_INTIMACY_KEYS_INI").filter(|file| !file.is_empty());
    other.map_or_else(|| folders::root().join("intimacy-keys.ini"), PathBuf::from)
}

fn write_ini_atomic(path: &Path, text: &str) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp_path = PathBuf::from(tmp);
    fs::write(&tmp_path, text)?;
    if fs::rename(&tmp_path, path).is_err() {
        fs::write(path, text)?;
        let _ = fs::remove_file(&tmp_path);
    }
    Ok(())
}

pub fn init() {
    let Ok(mut g) = state().lock() else { return };
    if g.initialized {
        return;
    }
    g.initialized = true;
    g.last_check = Instant::now();
    let (icon_map, b_path, b_mtime) = load_kbm_icon_map();
    g.icon_map = icon_map;
    g.bindings_ini_path = b_path;
    g.bindings_ini_mtime = b_mtime;
    let path = ini_path();
    let saved = text_file::read(&path);
    if let Ok(Some(text)) = &saved {
        g.bindings = Bindings::parse_ini(text);
        let icon_map = g.icon_map;
        if sanitize_crib_kb_binds(&mut g.bindings, &icon_map) {
            save_locked(&mut g);
        } else {
            g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
        }
        tracing::info!(
            "intimacy: loaded keybinds from {} (preset={}, swap_mod={})",
            path.display(),
            g.bindings.preset.id(),
            g.bindings.controller_swap_modifiers
        );
    } else {
        let initial_preset = if running_in_larp() { Preset::Default } else { Preset::VodkaSafe };
        g.bindings = Bindings::for_preset(initial_preset);
        let text = g.bindings.to_ini();
        if saved.is_ok() && write_ini_atomic(&path, &text).is_ok() {
            g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
            tracing::info!("intimacy: wrote default keybinds ({}) to {}", initial_preset.id(), path.display());
        }
    }
}

pub fn current() -> Bindings {
    let Ok(mut g) = state().lock() else {
        return Bindings::for_preset(Preset::Default);
    };
    if !g.initialized {
        drop(g);
        init();
        return state().lock().map(|s| s.bindings.clone()).unwrap_or_else(|_| Bindings::for_preset(Preset::Default));
    }
    if g.last_check.elapsed().as_millis() >= 1500 {
        g.last_check = Instant::now();
        if let Some(ref bpath) = g.bindings_ini_path.clone()
            && let Ok(mtime) = fs::metadata(bpath).and_then(|m| m.modified())
            && g.bindings_ini_mtime != Some(mtime)
            && let Ok(Some(text)) = text_file::read_now(bpath)
        {
            g.icon_map = KbmIconMap::parse_bindings_ini(&text);
            g.bindings_ini_mtime = Some(mtime);
            tracing::info!("intimacy: hot-reloaded native keycap icon map from {}", bpath.display());
        }
        let path = ini_path();
        if let Ok(mtime) = fs::metadata(&path).and_then(|m| m.modified())
            && g.last_mtime != Some(mtime)
            && let Ok(Some(text)) = text_file::read_now(&path)
        {
            g.bindings = Bindings::parse_ini(&text);
            let icon_map = g.icon_map;
            if sanitize_crib_kb_binds(&mut g.bindings, &icon_map) {
                save_locked(&mut g);
            } else {
                g.last_mtime = Some(mtime);
            }
            tracing::info!(
                "intimacy: hot-reloaded keybinds from {} (preset={}, swap_mod={})",
                path.display(),
                g.bindings.preset.id(),
                g.bindings.controller_swap_modifiers
            );
        }
    }
    g.bindings.clone()
}

pub fn crib_kb_to_icon_pad(kp: KeyPair) -> Option<PadBind> {
    let _ = current();
    let Ok(g) = state().lock() else {
        return KbmIconMap::vodka_default().chord_to_icon_pad(kp);
    };
    g.icon_map.chord_to_icon_pad(kp)
}

fn save_locked(g: &mut State) {
    g.bindings.preset = g.bindings.detect_preset();
    let path = ini_path();
    if write_ini_atomic(&path, &g.bindings.to_ini()).is_ok() {
        g.last_mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
    }
}

pub fn apply_preset(preset: Preset) {
    if preset == Preset::Custom {
        return;
    }
    let Ok(mut g) = state().lock() else { return };
    let swap = g.bindings.controller_swap_modifiers;
    let pad = g.bindings.pad;
    g.bindings = Bindings::for_preset(preset);
    g.bindings.controller_swap_modifiers = swap;
    g.bindings.pad = pad;
    save_locked(&mut g);
    tracing::info!("intimacy: keybind preset -> {}", preset.label());
}

pub fn set_action_keys(action: Action, pair: KeyPair) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.keys[action.idx()] = pair;
    save_locked(&mut g);
    tracing::info!("intimacy: keybind {} -> {}", action.ini_key(), pair.format_ini());
}

pub fn set_pad_bind(action: PadAction, bind: PadBind) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.pad[action.idx()] = bind;
    let pp = g.bindings.detect_pad_preset();
    if pp == "swapped" {
        g.bindings.controller_swap_modifiers = true;
    } else if pp == "standard" {
        g.bindings.controller_swap_modifiers = false;
    }
    save_locked(&mut g);
    tracing::info!("intimacy: controller bind {} -> {}", action.ini_key(), bind.format_ini());
}

pub fn set_controller_swap(swap: bool) {
    let Ok(mut g) = state().lock() else { return };
    g.bindings.controller_swap_modifiers = swap;
    g.bindings.pad = Bindings::pad_defaults(swap);
    save_locked(&mut g);
    tracing::info!("intimacy: controller preset -> {}", if swap { "swapped" } else { "standard" });
}

pub fn choice_options_for(action: Action) -> &'static [KeyPair] {
    const SPEND_TIME: &[KeyPair] = &[
        KeyPair::NONE,
        KeyPair::single(b'E' as i32),
        KeyPair::single(b'F' as i32),
        KeyPair::combo(VK_CONTROL, b'E' as i32),
        KeyPair::combo(VK_CONTROL, b'F' as i32),
        KeyPair::combo(VK_SHIFT, b'E' as i32),
        KeyPair::combo(VK_SHIFT, b'F' as i32),
        KeyPair::combo(b'Q' as i32, b'E' as i32),
        KeyPair::combo(b'Q' as i32, b'F' as i32),
        KeyPair::combo(0x09, b'E' as i32),
        KeyPair::combo(0x09, b'F' as i32),
        KeyPair::single(b'V' as i32),
        KeyPair::single(b'C' as i32),
    ];
    const SEND_HOME: &[KeyPair] = &[
        KeyPair::NONE,
        KeyPair::combo(VK_CONTROL, b'R' as i32),
        KeyPair::combo(VK_CONTROL, 0x20),
        KeyPair::combo(VK_CONTROL, b'Q' as i32),
        KeyPair::combo(VK_SHIFT, b'R' as i32),
        KeyPair::combo(VK_SHIFT, 0x20),
        KeyPair::combo(b'Q' as i32, b'R' as i32),
        KeyPair::combo(0x09, b'R' as i32),
        KeyPair::combo(0x09, 0x20),
        KeyPair::single(b'R' as i32),
        KeyPair::single(b'C' as i32),
        KeyPair::single(b'V' as i32),
    ];
    const QUICK_START: &[KeyPair] = &[
        KeyPair::single(0x77),
        KeyPair::single(0x74),
        KeyPair::combo(VK_MENU, 0x77),
        KeyPair::combo(VK_CONTROL, 0x77),
        KeyPair::combo(VK_MENU, b'Q' as i32),
        KeyPair::single(VK_XBUTTON1),
        KeyPair::single(VK_XBUTTON2),
        KeyPair::single(0x7A),
        KeyPair::single(0x2D),
        KeyPair::NONE,
    ];
    const END_SCENE: &[KeyPair] = &[
        KeyPair::dual(0x08, 0x79),
        KeyPair::single(0x08),
        KeyPair::combo(VK_MENU, 0x08),
        KeyPair::combo(VK_MENU, b'X' as i32),
        KeyPair::single(VK_XBUTTON2),
        KeyPair::single(0x2E),
        KeyPair::single(0x23),
        KeyPair::single(0x79),
        KeyPair::single(0x7A),
    ];
    const OPEN_MODAL: &[KeyPair] = &[
        KeyPair::single(0x76),
        KeyPair::single(0x74),
        KeyPair::combo(VK_MENU, b'M' as i32),
        KeyPair::combo(VK_CONTROL, b'M' as i32),
        KeyPair::single(0x7A),
        KeyPair::single(0x7B),
        KeyPair::single(0x2D),
        KeyPair::NONE,
    ];
    const NEXT_STAGE: &[KeyPair] = &[
        KeyPair::dual(0xDD, 0x21),
        KeyPair::single(0xDD),
        KeyPair::single(0x21),
        KeyPair::combo(VK_MENU, 0x27),
        KeyPair::single(0x27),
        KeyPair::single(b'E' as i32),
        KeyPair::single(VK_XBUTTON1),
        KeyPair::single(VK_WHEEL_UP),
        KeyPair::combo(VK_MENU, VK_WHEEL_UP),
        KeyPair::NONE,
    ];
    const PREV_STAGE: &[KeyPair] = &[
        KeyPair::dual(0xDB, 0x22),
        KeyPair::single(0xDB),
        KeyPair::single(0x22),
        KeyPair::combo(VK_MENU, 0x25),
        KeyPair::single(0x25),
        KeyPair::single(b'Q' as i32),
        KeyPair::single(VK_XBUTTON2),
        KeyPair::single(VK_WHEEL_DOWN),
        KeyPair::combo(VK_MENU, VK_WHEEL_DOWN),
        KeyPair::NONE,
    ];
    const NEXT_PACK: &[KeyPair] = &[
        KeyPair::dual(0xDC, 0x2D),
        KeyPair::single(0xDC),
        KeyPair::single(0x2D),
        KeyPair::single(0x09),
        KeyPair::combo(VK_MENU, b'P' as i32),
        KeyPair::combo(VK_CONTROL, b'P' as i32),
        KeyPair::single(VK_MBUTTON),
        KeyPair::single(0x7A),
        KeyPair::NONE,
    ];
    const PREV_PACK: &[KeyPair] = &[
        KeyPair::single(0x2E),
        KeyPair::combo(VK_MENU, b'O' as i32),
        KeyPair::combo(VK_CONTROL, b'O' as i32),
        KeyPair::single(0x7B),
        KeyPair::NONE,
    ];
    const SPEED_UP: &[KeyPair] = &[
        KeyPair::dual(0xBB, 0x6B),
        KeyPair::single(0xBB),
        KeyPair::single(0x6B),
        KeyPair::combo(VK_MENU, 0x26),
        KeyPair::single(0x26),
        KeyPair::combo(VK_CONTROL, VK_WHEEL_UP),
        KeyPair::single(0x21),
        KeyPair::NONE,
    ];
    const SPEED_DOWN: &[KeyPair] = &[
        KeyPair::dual(0xBD, 0x6D),
        KeyPair::single(0xBD),
        KeyPair::single(0x6D),
        KeyPair::combo(VK_MENU, 0x28),
        KeyPair::single(0x28),
        KeyPair::combo(VK_CONTROL, VK_WHEEL_DOWN),
        KeyPair::single(0x22),
        KeyPair::NONE,
    ];
    const CYCLE_CAMERA: &[KeyPair] = &[
        KeyPair::single(0x75),
        KeyPair::single(0x74),
        KeyPair::single(b'C' as i32),
        KeyPair::single(b'V' as i32),
        KeyPair::combo(VK_MENU, b'C' as i32),
        KeyPair::single(VK_MBUTTON),
        KeyPair::single(VK_XBUTTON1),
        KeyPair::single(0x09),
        KeyPair::NONE,
    ];
    const CYCLE_OUTFIT: &[KeyPair] = &[
        KeyPair::single(0x78),
        KeyPair::single(0x74),
        KeyPair::single(b'U' as i32),
        KeyPair::combo(VK_MENU, b'U' as i32),
        KeyPair::combo(VK_CONTROL, b'U' as i32),
        KeyPair::single(VK_XBUTTON2),
        KeyPair::single(0x7A),
        KeyPair::NONE,
    ];
    const CLIMAX: &[KeyPair] = &[
        KeyPair::single(b'C' as i32),
        KeyPair::single(b'X' as i32),
        KeyPair::single(b'G' as i32),
        KeyPair::single(0x20),
        KeyPair::combo(VK_MENU, b'C' as i32),
        KeyPair::combo(VK_CONTROL, b'C' as i32),
        KeyPair::single(VK_MBUTTON),
        KeyPair::single(VK_XBUTTON1),
        KeyPair::NONE,
    ];
    const MOVE_MOD: &[KeyPair] = &[
        KeyPair::NONE,
        KeyPair::single(VK_MENU),
        KeyPair::single(VK_CONTROL),
        KeyPair::single(VK_SHIFT),
        KeyPair::single(VK_RBUTTON),
        KeyPair::single(VK_MBUTTON),
        KeyPair::single(VK_XBUTTON1),
        KeyPair::single(VK_XBUTTON2),
    ];
    const NUDGE_RESET: &[KeyPair] = &[
        KeyPair::single(0x65),
        KeyPair::single(0xBF),
        KeyPair::combo(VK_MENU, b'R' as i32),
        KeyPair::combo(VK_CONTROL, b'R' as i32),
        KeyPair::single(0x24),
        KeyPair::single(VK_MBUTTON),
        KeyPair::NONE,
    ];
    const ERECT_UP: &[KeyPair] = &[
        KeyPair::single(0x63),
        KeyPair::single(0xDE),
        KeyPair::combo(VK_MENU, 0x21),
        KeyPair::combo(VK_CONTROL, 0xBB),
        KeyPair::NONE,
    ];
    const ERECT_DOWN: &[KeyPair] = &[
        KeyPair::single(0x61),
        KeyPair::single(0xBA),
        KeyPair::combo(VK_MENU, 0x22),
        KeyPair::combo(VK_CONTROL, 0xBD),
        KeyPair::NONE,
    ];
    const NONE_ONLY: &[KeyPair] = &[KeyPair::NONE];

    match action {
        Action::SpendTime => SPEND_TIME,
        Action::SendHome => SEND_HOME,
        Action::QuickStart => QUICK_START,
        Action::EndScene => END_SCENE,
        Action::OpenModal => OPEN_MODAL,
        Action::NextStage => NEXT_STAGE,
        Action::PrevStage => PREV_STAGE,
        Action::NextPack => NEXT_PACK,
        Action::PrevPack => PREV_PACK,
        Action::SpeedUp => SPEED_UP,
        Action::SpeedDown => SPEED_DOWN,
        Action::CycleCamera => CYCLE_CAMERA,
        Action::CycleOutfit => CYCLE_OUTFIT,
        Action::Climax => CLIMAX,
        Action::MoveMod => MOVE_MOD,
        Action::NudgeReset => NUDGE_RESET,
        Action::ErectUp => ERECT_UP,
        Action::ErectDown => ERECT_DOWN,
        _ => NONE_ONLY,
    }
}

pub fn choice_values(action: Action) -> Vec<String> {
    let opts = choice_options_for(action);
    let cur = current().get(action);
    let is_prompt_action = matches!(action, Action::SpendTime | Action::SendHome);
    let fmt = |kp: KeyPair| {
        if is_prompt_action && kp == KeyPair::NONE { "Game Prompt (Default)".to_owned() } else { kp.format_ini() }
    };
    let mut vals: Vec<String> = opts.iter().map(|&kp| fmt(kp)).collect();
    if !opts.contains(&cur) {
        vals.push(format!("Custom ({})", cur.format_ini()));
    }
    vals
}

pub fn choice_get(action: Action) -> usize {
    let opts = choice_options_for(action);
    let cur = current().get(action);
    opts.iter().position(|&kp| kp == cur).unwrap_or(opts.len())
}

pub fn choice_set(action: Action, idx: usize) {
    let opts = choice_options_for(action);
    if let Some(&kp) = opts.get(idx) {
        set_action_keys(action, kp);
    }
}

pub fn pad_choice_options_for(action: PadAction) -> &'static [PadBind] {
    use gamepad::*;
    const SPEND_TIME: &[PadBind] = &[
        PadBind::NONE,
        PadBind::single(BTN_Y),
        PadBind::combo(BTN_LB, BTN_Y),
        PadBind::combo(BTN_RB, BTN_Y),
        PadBind::combo(BTN_LT, BTN_Y),
        PadBind::combo(BTN_RT, BTN_Y),
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::combo(BTN_LTHUMB, BTN_Y),
        PadBind::combo(BTN_LB, BTN_RTHUMB),
        PadBind::single(BTN_RTHUMB),
    ];
    const SEND_HOME: &[PadBind] = &[
        PadBind::NONE,
        PadBind::single(BTN_X),
        PadBind::single(BTN_Y),
        PadBind::combo(BTN_LB, BTN_X),
        PadBind::combo(BTN_RB, BTN_X),
        PadBind::combo(BTN_LT, BTN_X),
        PadBind::combo(BTN_RT, BTN_X),
        PadBind::combo(BTN_LTHUMB, BTN_X),
        PadBind::combo(BTN_LB, BTN_BACK),
        PadBind::combo(BTN_RB, BTN_BACK),
        PadBind::combo(BTN_LB, BTN_B),
    ];
    const OPEN_MODAL: &[PadBind] = &[
        PadBind::NONE,
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::combo(BTN_LT, BTN_A),
        PadBind::combo(BTN_LB, BTN_BACK),
        PadBind::combo(BTN_LB, BTN_LTHUMB),
        PadBind::combo(BTN_RB, BTN_LTHUMB),
    ];
    const QUICK_START: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_UP),
        PadBind::combo(BTN_RB, BTN_DPAD_UP),
        PadBind::combo(BTN_LT, BTN_DPAD_UP),
        PadBind::combo(BTN_LB, BTN_RTHUMB),
        PadBind::combo(BTN_RB, BTN_RTHUMB),
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::NONE,
    ];
    const END_SCENE: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_B),
        PadBind::combo(BTN_RB, BTN_B),
        PadBind::combo(BTN_LT, BTN_B),
        PadBind::combo(BTN_LB, BTN_BACK),
        PadBind::combo(BTN_RB, BTN_BACK),
        PadBind::single(BTN_B),
    ];
    const CYCLE_CAMERA: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_RB),
        PadBind::combo(BTN_RB, BTN_LB),
        PadBind::combo(BTN_LB, BTN_RTHUMB),
        PadBind::combo(BTN_RB, BTN_RTHUMB),
        PadBind::single(BTN_RTHUMB),
        PadBind::NONE,
    ];
    const CYCLE_OUTFIT: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_Y),
        PadBind::combo(BTN_RB, BTN_Y),
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::NONE,
    ];
    const CLIMAX: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::combo(BTN_LT, BTN_A),
        PadBind::combo(BTN_RT, BTN_A),
        PadBind::combo(BTN_LB, BTN_RTHUMB),
        PadBind::combo(BTN_RB, BTN_RTHUMB),
        PadBind::single(BTN_A),
        PadBind::NONE,
    ];
    const NEXT_PACK: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_X),
        PadBind::combo(BTN_RB, BTN_X),
        PadBind::combo(BTN_LB, BTN_LTHUMB),
        PadBind::combo(BTN_RB, BTN_LTHUMB),
        PadBind::NONE,
    ];
    const PREV_PACK: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::combo(BTN_LB, BTN_BACK),
        PadBind::combo(BTN_RB, BTN_BACK),
        PadBind::NONE,
    ];
    const MOVE_MOD: &[PadBind] =
        &[PadBind::single(BTN_RB), PadBind::single(BTN_LB), PadBind::single(BTN_LT), PadBind::single(BTN_RT), PadBind::NONE];
    const NEXT_STAGE: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_RIGHT),
        PadBind::combo(BTN_RB, BTN_DPAD_RIGHT),
        PadBind::single(BTN_DPAD_RIGHT),
        PadBind::combo(BTN_LB, BTN_A),
        PadBind::combo(BTN_RB, BTN_A),
        PadBind::NONE,
    ];
    const PREV_STAGE: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_LEFT),
        PadBind::combo(BTN_RB, BTN_DPAD_LEFT),
        PadBind::single(BTN_DPAD_LEFT),
        PadBind::combo(BTN_LB, BTN_X),
        PadBind::combo(BTN_RB, BTN_X),
        PadBind::NONE,
    ];
    const SPEED_UP: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_UP),
        PadBind::combo(BTN_RB, BTN_DPAD_UP),
        PadBind::single(BTN_DPAD_UP),
        PadBind::combo(BTN_LB, BTN_RT),
        PadBind::combo(BTN_RB, BTN_RT),
        PadBind::NONE,
    ];
    const SPEED_DOWN: &[PadBind] = &[
        PadBind::combo(BTN_LB, BTN_DPAD_DOWN),
        PadBind::combo(BTN_RB, BTN_DPAD_DOWN),
        PadBind::single(BTN_DPAD_DOWN),
        PadBind::combo(BTN_LB, BTN_LT),
        PadBind::combo(BTN_RB, BTN_LT),
        PadBind::NONE,
    ];
    const NONE_ONLY: &[PadBind] = &[PadBind::NONE];

    match action {
        PadAction::SpendTime => SPEND_TIME,
        PadAction::SendHome => SEND_HOME,
        PadAction::OpenModal => OPEN_MODAL,
        PadAction::QuickStart => QUICK_START,
        PadAction::EndScene => END_SCENE,
        PadAction::NextStage => NEXT_STAGE,
        PadAction::PrevStage => PREV_STAGE,
        PadAction::SpeedUp => SPEED_UP,
        PadAction::SpeedDown => SPEED_DOWN,
        PadAction::CycleCamera => CYCLE_CAMERA,
        PadAction::CycleOutfit => CYCLE_OUTFIT,
        PadAction::Climax => CLIMAX,
        PadAction::NextPack => NEXT_PACK,
        PadAction::PrevPack => PREV_PACK,
        PadAction::MoveMod => MOVE_MOD,
        _ => NONE_ONLY,
    }
}

pub fn pad_choice_values(action: PadAction) -> Vec<String> {
    let opts = pad_choice_options_for(action);
    let cur = current().get_pad(action);
    let is_prompt_action = matches!(action, PadAction::SpendTime | PadAction::SendHome);
    let fmt = |pb: PadBind| {
        if is_prompt_action && pb == PadBind::NONE { "Game Prompt (Default)".to_owned() } else { pb.format_display() }
    };
    let mut vals: Vec<String> = opts.iter().map(|&pb| fmt(pb)).collect();
    if !opts.contains(&cur) {
        vals.push(format!("Custom ({})", cur.format_display()));
    }
    vals
}

pub fn pad_choice_get(action: PadAction) -> usize {
    let opts = pad_choice_options_for(action);
    let cur = current().get_pad(action);
    opts.iter().position(|&pb| pb == cur).unwrap_or(opts.len())
}

pub fn pad_choice_set(action: PadAction, idx: usize) {
    let opts = pad_choice_options_for(action);
    if let Some(&pb) = opts.get(idx) {
        set_pad_bind(action, pb);
    }
}

const NAMED_PAD_BTNS: &[(&str, u32)] = &[
    ("None", 0),
    ("A", gamepad::BTN_A),
    ("B", gamepad::BTN_B),
    ("X", gamepad::BTN_X),
    ("Y", gamepad::BTN_Y),
    ("LB", gamepad::BTN_LB),
    ("RB", gamepad::BTN_RB),
    ("LT", gamepad::BTN_LT),
    ("RT", gamepad::BTN_RT),
    ("L3", gamepad::BTN_LTHUMB),
    ("R3", gamepad::BTN_RTHUMB),
    ("DpadUp", gamepad::BTN_DPAD_UP),
    ("DpadDown", gamepad::BTN_DPAD_DOWN),
    ("DpadLeft", gamepad::BTN_DPAD_LEFT),
    ("DpadRight", gamepad::BTN_DPAD_RIGHT),
    ("Start", gamepad::BTN_START),
    ("Back", gamepad::BTN_BACK),
];

pub fn pad_btn_to_name(mask: u32) -> &'static str {
    for &(name, code) in NAMED_PAD_BTNS {
        if code == mask {
            return name;
        }
    }
    "None"
}

pub fn pad_btn_to_display_name(mask: u32) -> &'static str {
    match mask {
        0 => "None",
        gamepad::BTN_A => "Cross/A",
        gamepad::BTN_B => "Circle/B",
        gamepad::BTN_X => "Square/X",
        gamepad::BTN_Y => "Triangle/Y",
        gamepad::BTN_LB => "L1/LB",
        gamepad::BTN_RB => "R1/RB",
        gamepad::BTN_LT => "L2/LT",
        gamepad::BTN_RT => "R2/RT",
        gamepad::BTN_START => "Options/Start",
        gamepad::BTN_BACK => "Create/Back",
        _ => pad_btn_to_name(mask),
    }
}

pub fn name_to_pad_btn(name: &str) -> Option<u32> {
    let t = name.trim();
    if t.is_empty() {
        return None;
    }
    for &(n, code) in NAMED_PAD_BTNS {
        if n.eq_ignore_ascii_case(t) {
            return Some(code);
        }
    }
    match t.to_ascii_lowercase().as_str() {
        "cross" => Some(gamepad::BTN_A),
        "circle" => Some(gamepad::BTN_B),
        "square" => Some(gamepad::BTN_X),
        "triangle" => Some(gamepad::BTN_Y),
        "l1" | "leftbumper" | "leftshoulder" => Some(gamepad::BTN_LB),
        "r1" | "rightbumper" | "rightshoulder" => Some(gamepad::BTN_RB),
        "l2" | "lefttrigger" => Some(gamepad::BTN_LT),
        "r2" | "righttrigger" => Some(gamepad::BTN_RT),
        "ls" | "lthumb" | "leftstick" => Some(gamepad::BTN_LTHUMB),
        "rs" | "rthumb" | "rightstick" => Some(gamepad::BTN_RTHUMB),
        "up" | "dpad_up" => Some(gamepad::BTN_DPAD_UP),
        "down" | "dpad_down" => Some(gamepad::BTN_DPAD_DOWN),
        "left" | "dpad_left" => Some(gamepad::BTN_DPAD_LEFT),
        "right" | "dpad_right" => Some(gamepad::BTN_DPAD_RIGHT),
        "options" | "menu" => Some(gamepad::BTN_START),
        "view" | "select" | "share" | "touchpad" => Some(gamepad::BTN_BACK),
        _ => None,
    }
}

const NAMED_VKS: &[(&str, i32)] = &[
    ("None", 0),
    ("LMB", VK_LBUTTON),
    ("RMB", VK_RBUTTON),
    ("MMB", VK_MBUTTON),
    ("Mouse4", VK_XBUTTON1),
    ("Mouse5", VK_XBUTTON2),
    ("WheelUp", VK_WHEEL_UP),
    ("WheelDown", VK_WHEEL_DOWN),
    ("Backspace", 0x08),
    ("Tab", 0x09),
    ("Enter", 0x0D),
    ("Shift", VK_SHIFT),
    ("Ctrl", VK_CONTROL),
    ("Alt", VK_MENU),
    ("Space", 0x20),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("Numpad0", 0x60),
    ("Numpad1", 0x61),
    ("Numpad2", 0x62),
    ("Numpad3", 0x63),
    ("Numpad4", 0x64),
    ("Numpad5", 0x65),
    ("Numpad6", 0x66),
    ("Numpad7", 0x67),
    ("Numpad8", 0x68),
    ("Numpad9", 0x69),
    ("NumpadMul", 0x6A),
    ("NumpadAdd", 0x6B),
    ("NumpadSub", 0x6D),
    ("NumpadDec", 0x6E),
    ("NumpadDiv", 0x6F),
    ("F1", 0x70),
    ("F2", 0x71),
    ("F3", 0x72),
    ("F4", 0x73),
    ("F5", 0x74),
    ("F6", 0x75),
    ("F7", 0x76),
    ("F8", 0x77),
    ("F9", 0x78),
    ("F10", 0x79),
    ("F11", 0x7A),
    ("F12", 0x7B),
    ("Semicolon", 0xBA),
    ("Plus", 0xBB),
    ("Comma", 0xBC),
    ("Minus", 0xBD),
    ("Period", 0xBE),
    ("Slash", 0xBF),
    ("Tilde", 0xC0),
    ("LeftBracket", 0xDB),
    ("Backslash", 0xDC),
    ("RightBracket", 0xDD),
    ("Quote", 0xDE),
];

pub fn vk_to_name(vk: i32) -> String {
    for &(name, code) in NAMED_VKS {
        if code == vk {
            return name.to_owned();
        }
    }
    if (b'A' as i32..=b'Z' as i32).contains(&vk) || (b'0' as i32..=b'9' as i32).contains(&vk) {
        return ((vk as u8) as char).to_string();
    }
    format!("0x{vk:02X}")
}

pub fn name_to_vk(name: &str) -> Option<i32> {
    let t = name.trim();
    if t.is_empty() {
        return None;
    }
    for &(n, code) in NAMED_VKS {
        if n.eq_ignore_ascii_case(t) {
            return Some(code);
        }
    }
    let low = t.to_ascii_lowercase();
    match low.as_str() {
        "mouse1" | "leftclick" | "lclick" | "mouseleft" => return Some(VK_LBUTTON),
        "mouse2" | "rightclick" | "rclick" | "mouseright" => return Some(VK_RBUTTON),
        "mouse3" | "middleclick" | "mclick" | "mousemiddle" => return Some(VK_MBUTTON),
        "xbutton1" | "mouseback" | "mb4" | "m4" => return Some(VK_XBUTTON1),
        "xbutton2" | "mouseforward" | "mb5" | "m5" => return Some(VK_XBUTTON2),
        "scrollup" | "mwheelup" | "mousewheelup" => return Some(VK_WHEEL_UP),
        "scrolldown" | "mwheeldown" | "mousewheeldown" => return Some(VK_WHEEL_DOWN),
        "control" | "lctrl" | "rctrl" | "ctrl" => return Some(VK_CONTROL),
        "menu" | "lalt" | "ralt" | "alt" => return Some(VK_MENU),
        "lshift" | "rshift" | "shift" => return Some(VK_SHIFT),
        "esc" | "escape" => return Some(0x1B),
        "bksp" | "back" => return Some(0x08),
        "pgup" => return Some(0x21),
        "pgdn" | "pgdown" => return Some(0x22),
        "ins" => return Some(0x2D),
        "del" => return Some(0x2E),
        "arrowleft" => return Some(0x25),
        "arrowup" => return Some(0x26),
        "arrowright" => return Some(0x27),
        "arrowdown" => return Some(0x28),
        "[" | "bracketleft" => return Some(0xDB),
        "]" | "bracketright" => return Some(0xDD),
        "=" | "+" | "equal" => return Some(0xBB),
        "-" | "dash" => return Some(0xBD),
        ";" => return Some(0xBA),
        "'" => return Some(0xDE),
        "," => return Some(0xBC),
        "." => return Some(0xBE),
        "/" => return Some(0xBF),
        "\\" => return Some(0xDC),
        "`" | "~" | "backquote" => return Some(0xC0),
        "numpad*" | "multiply" => return Some(0x6A),
        "numpad/" | "divide" => return Some(0x6F),
        "numpad+" | "add" => return Some(0x6B),
        "numpad-" | "subtract" => return Some(0x6D),
        _ => {}
    }
    if t.len() == 1 {
        let ch = t.as_bytes()[0].to_ascii_uppercase();
        if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
            return Some(ch as i32);
        }
    }
    if let Some(hex) = low.strip_prefix("0x")
        && let Ok(v) = i32::from_str_radix(hex, 16)
        && (0..=0xFE).contains(&v)
    {
        return Some(v);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_round_trip_through_ini_and_detect_custom() {
        for p in [Preset::Default, Preset::Tkl, Preset::VodkaSafe, Preset::VodkaTkl] {
            let b = Bindings::for_preset(p);
            assert_eq!(b.detect_preset(), p);
            let ini = b.to_ini();
            let parsed = Bindings::parse_ini(&ini);
            assert_eq!(parsed, b, "preset {p:?} failed roundtrip");
        }

        let tkl = Bindings::for_preset(Preset::Tkl);
        for &a in Action::ALL {
            let kp = tkl.get(a);
            assert!(!(0x60..=0x6F).contains(&kp.0.key), "TKL {a:?} used numpad {}", kp.0.key);
            assert!(!(0x60..=0x6F).contains(&kp.1.key), "TKL {a:?} used numpad {}", kp.1.key);
        }

        let vs = Bindings::for_preset(Preset::VodkaSafe);
        for &a in Action::ALL {
            let kp = vs.get(a);
            assert!(kp.0.key != 0x76 && kp.1.key != 0x76, "VODKA-Safe bound F7 on {a:?}");
            assert!(kp.0.key != 0x79 && kp.1.key != 0x79, "VODKA-Safe bound F10 on {a:?}");
        }

        let mut custom = Bindings::for_preset(Preset::Default);
        custom.keys[Action::QuickStart.idx()] = KeyPair::single(0x7A);
        custom.keys[Action::SpendTime.idx()] = KeyPair::combo(VK_MENU, b'E' as i32);
        custom.keys[Action::SendHome.idx()] = KeyPair::single(VK_XBUTTON2);
        custom.keys[Action::NextStage.idx()] = KeyPair::combo(VK_CONTROL, VK_WHEEL_UP);
        custom.keys[Action::MoveMod.idx()] = KeyPair::single(VK_RBUTTON);
        custom.pad[PadAction::EndScene.idx()] = PadBind::combo(gamepad::BTN_RB, gamepad::BTN_BACK);
        custom.pad[PadAction::SpendTime.idx()] = PadBind::combo(gamepad::BTN_LB, gamepad::BTN_Y);
        let parsed = Bindings::parse_ini(&custom.to_ini());
        assert_eq!(parsed.preset, Preset::Custom);
        assert_eq!(parsed.detect_pad_preset(), "custom");
        assert_eq!(parsed.get(Action::QuickStart), KeyPair::single(0x7A));
        assert_eq!(parsed.get(Action::SpendTime), KeyPair::combo(VK_MENU, b'E' as i32));
        assert_eq!(parsed.get(Action::SendHome), KeyPair::single(VK_XBUTTON2));
        assert_eq!(parsed.get(Action::NextStage), KeyPair::combo(VK_CONTROL, VK_WHEEL_UP));
        assert_eq!(parsed.get(Action::MoveMod), KeyPair::single(VK_RBUTTON));
        assert_eq!(parsed.get_pad(PadAction::EndScene), PadBind::combo(gamepad::BTN_RB, gamepad::BTN_BACK));
        assert_eq!(parsed.get_pad(PadAction::SpendTime), PadBind::combo(gamepad::BTN_LB, gamepad::BTN_Y));
        assert_eq!(PadBind::parse_ini("L1+Triangle"), Some(PadBind::combo(gamepad::BTN_LB, gamepad::BTN_Y)));
        assert_eq!(PadBind::parse_ini("R2+Circle"), Some(PadBind::combo(gamepad::BTN_RT, gamepad::BTN_B)));
    }

    #[test]
    fn key_name_aliases_and_hex_parse_cleanly() {
        assert_eq!(name_to_vk("F8"), Some(0x77));
        assert_eq!(name_to_vk("backspace"), Some(0x08));
        assert_eq!(name_to_vk("ArrowUp"), Some(0x26));
        assert_eq!(name_to_vk("PgUp"), Some(0x21));
        assert_eq!(name_to_vk("]"), Some(0xDD));
        assert_eq!(name_to_vk("None"), Some(0));
        assert_eq!(name_to_vk("0x7B"), Some(0x7B));
        assert_eq!(name_to_vk("Mouse4"), Some(VK_XBUTTON1));
        assert_eq!(name_to_vk("Mouse5"), Some(VK_XBUTTON2));
        assert_eq!(name_to_vk("MMB"), Some(VK_MBUTTON));
        assert_eq!(name_to_vk("RMB"), Some(VK_RBUTTON));
        assert_eq!(name_to_vk("WheelUp"), Some(VK_WHEEL_UP));
        assert_eq!(name_to_vk("WheelDown"), Some(VK_WHEEL_DOWN));
        assert_eq!(KeyPair::parse_ini("Backspace, F10"), Some(KeyPair::dual(0x08, 0x79)));
        assert_eq!(KeyPair::parse_ini("Alt+E"), Some(KeyPair::combo(VK_MENU, b'E' as i32)));
        assert_eq!(KeyPair::parse_ini("Ctrl+Mouse4"), Some(KeyPair::combo(VK_CONTROL, VK_XBUTTON1)));
        assert_eq!(KeyPair::parse_ini("Shift+WheelUp"), Some(KeyPair::combo(VK_SHIFT, VK_WHEEL_UP)));
        assert_eq!(KeyPair::parse_ini("Alt++"), Some(KeyPair::combo(VK_MENU, 0xBB)));
        assert_eq!(KeyPair::parse_ini("+"), Some(KeyPair::single(0xBB)));
        assert_eq!(KeyPair::parse_ini("None"), Some(KeyPair::NONE));
    }

    #[test]
    fn kbm_icon_map_parses_vodka_bindings_and_maps_crib_chords() {
        let sample = r#"
            # VODKA bindings.ini
            RT = Mouse1
            LT = Mouse2
            A = Shift, Enter
            B = R, Backspace
            X = Space, X
            Y = F
            LB = Tab
            RB = Q, Mouse5
            LS = Ctrl
            RS = C, Mouse3
            Menu = Esc
            View = V
            DpadUp = Up
            DpadDown = Down
            DpadLeft = Left
            DpadRight = E, Right
        "#;
        let map = KbmIconMap::parse_bindings_ini(sample);
        assert_eq!(map.chord_to_icon_pad(KeyPair::NONE), Some(PadBind::NONE));
        assert_eq!(
            map.chord_to_icon_pad(KeyPair::combo(VK_CONTROL, b'E' as i32)),
            Some(PadBind::combo(gamepad::BTN_LTHUMB, gamepad::BTN_DPAD_RIGHT))
        );
        assert_eq!(
            map.chord_to_icon_pad(KeyPair::combo(VK_CONTROL, b'R' as i32)),
            Some(PadBind::combo(gamepad::BTN_LTHUMB, gamepad::BTN_B))
        );
        assert_eq!(map.chord_to_icon_pad(KeyPair::single(b'F' as i32)), Some(PadBind::single(gamepad::BTN_Y)));
        assert_eq!(map.chord_to_icon_pad(KeyPair::single(0x08)), None);
        assert_eq!(map.chord_to_icon_pad(KeyPair::single(VK_XBUTTON2)), None);
        assert_eq!(map.chord_to_icon_pad(KeyPair::combo(VK_MENU, b'E' as i32)), None);
        assert_eq!(map.chord_to_icon_pad(KeyPair::combo(VK_MENU, b'G' as i32)), None);

        for action in [Action::SpendTime, Action::SendHome] {
            for &kp in choice_options_for(action) {
                assert!(
                    map.chord_to_icon_pad(kp).is_some(),
                    "{action:?} Pause Menu option '{}' missing native keycap in VODKA bindings.ini",
                    kp.format_ini()
                );
            }
        }
    }

    #[test]
    fn pad_bind_display_names_show_dualsense_and_xbox_while_ini_stays_canonical() {
        let combo = PadBind::combo(gamepad::BTN_LB, gamepad::BTN_B);
        assert_eq!(combo.format_display(), "L1/LB+Circle/B");
        assert_eq!(combo.format_ini(), "LB+B");
        assert_eq!(PadBind::combo(gamepad::BTN_LT, gamepad::BTN_RT).format_display(), "L2/LT+R2/RT");
        assert_eq!(PadBind::single(gamepad::BTN_LTHUMB).format_display(), "L3");
        assert_eq!(PadBind::NONE.format_display(), "None");
    }
}
