use std::sync::OnceLock;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct XInputGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_lx: i16,
    pub thumb_ly: i16,
    pub thumb_rx: i16,
    pub thumb_ry: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

pub const BTN_DPAD_UP: u32 = 0x0001;
pub const BTN_DPAD_DOWN: u32 = 0x0002;
pub const BTN_DPAD_LEFT: u32 = 0x0004;
pub const BTN_DPAD_RIGHT: u32 = 0x0008;
pub const BTN_START: u32 = 0x0010;
pub const BTN_BACK: u32 = 0x0020;
pub const BTN_LTHUMB: u32 = 0x0040;
pub const BTN_RTHUMB: u32 = 0x0080;
pub const BTN_LB: u32 = 0x0100;
pub const BTN_RB: u32 = 0x0200;
pub const BTN_A: u32 = 0x1000;
pub const BTN_B: u32 = 0x2000;
pub const BTN_X: u32 = 0x4000;
pub const BTN_Y: u32 = 0x8000;
pub const BTN_LT: u32 = 0x0001_0000;
pub const BTN_RT: u32 = 0x0002_0000;

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut std::ffi::c_void;
    fn GetProcAddress(module: *mut std::ffi::c_void, proc: *const u8) -> *const std::ffi::c_void;
}

static XINPUT_FN: OnceLock<Option<XInputGetStateFn>> = OnceLock::new();

fn get_fn() -> Option<XInputGetStateFn> {
    *XINPUT_FN.get_or_init(|| {
        for dll in [b"xinput1_4.dll\0".as_slice(), b"xinput1_3.dll\0", b"xinput9_1_0.dll\0"] {
            unsafe {
                let h = LoadLibraryA(dll.as_ptr());
                if !h.is_null() {
                    let p = GetProcAddress(h, b"XInputGetState\0".as_ptr());
                    if !p.is_null() {
                        return Some(std::mem::transmute::<*const std::ffi::c_void, XInputGetStateFn>(p));
                    }
                }
            }
        }
        None
    })
}

#[inline]
fn stick_reach_sq(x: i16, y: i16) -> i64 {
    let xi = x as i64;
    let yi = y as i64;
    xi * xi + yi * yi
}

pub(crate) fn merge_gamepads(a: XInputGamepad, b: XInputGamepad) -> XInputGamepad {
    let (thumb_lx, thumb_ly) = if stick_reach_sq(b.thumb_lx, b.thumb_ly) > stick_reach_sq(a.thumb_lx, a.thumb_ly) {
        (b.thumb_lx, b.thumb_ly)
    } else {
        (a.thumb_lx, a.thumb_ly)
    };
    let (thumb_rx, thumb_ry) = if stick_reach_sq(b.thumb_rx, b.thumb_ry) > stick_reach_sq(a.thumb_rx, a.thumb_ry) {
        (b.thumb_rx, b.thumb_ry)
    } else {
        (a.thumb_rx, a.thumb_ry)
    };
    XInputGamepad {
        buttons: a.buttons | b.buttons,
        left_trigger: a.left_trigger.max(b.left_trigger),
        right_trigger: a.right_trigger.max(b.right_trigger),
        thumb_lx,
        thumb_ly,
        thumb_rx,
        thumb_ry,
    }
}

pub struct PadState {
    prev_mask: u32,
    cur_mask: u32,
    cur: XInputGamepad,
    connected: bool,
}

impl PadState {
    pub const fn new() -> Self {
        Self {
            prev_mask: 0,
            cur_mask: 0,
            cur: XInputGamepad {
                buttons: 0,
                left_trigger: 0,
                right_trigger: 0,
                thumb_lx: 0,
                thumb_ly: 0,
                thumb_rx: 0,
                thumb_ry: 0,
            },
            connected: false,
        }
    }

    #[inline]
    fn compute_mask(gp: &XInputGamepad) -> u32 {
        let mut m = gp.buttons as u32;
        if gp.left_trigger > 90 {
            m |= BTN_LT;
        }
        if gp.right_trigger > 90 {
            m |= BTN_RT;
        }
        m
    }

    pub fn poll(&mut self, suppress_iopad: bool, foreground: bool) {
        self.prev_mask = self.cur_mask;
        let mut merged: Option<XInputGamepad> = None;
        if let Some(f) = get_fn() {
            for idx in 0..4u32 {
                let mut st = XInputState::default();
                let err = unsafe { f(idx, &mut st) };
                if err == 0 {
                    merged = Some(match merged {
                        Some(cur) => merge_gamepads(cur, st.gamepad),
                        None => st.gamepad,
                    });
                }
            }
        }
        if suppress_iopad {
            crate::dualsense::drain_latched_edges();
        } else if let Some(ds_gp) = crate::dualsense::read_iopad_gamepad(foreground) {
            merged = Some(match merged {
                Some(cur) => merge_gamepads(cur, ds_gp),
                None => ds_gp,
            });
        }
        if let Some(gp) = merged {
            self.cur = gp;
            self.cur_mask = Self::compute_mask(&gp);
            self.connected = true;
            return;
        }
        self.connected = false;
        self.cur = XInputGamepad::default();
        self.cur_mask = 0;
    }

    #[inline]
    pub fn connected(&self) -> bool {
        self.connected
    }

    #[inline]
    pub fn held(&self, mask: u32) -> bool {
        self.connected && mask != 0 && (self.cur_mask & mask) == mask
    }

    #[inline]
    pub fn any_held(&self, mask: u32) -> bool {
        self.connected && mask != 0 && (self.cur_mask & mask) != 0
    }

    #[inline]
    pub fn prev_any_held(&self, mask: u32) -> bool {
        self.connected && mask != 0 && (self.prev_mask & mask) != 0
    }

    #[inline]
    pub fn any_button_held(&self) -> bool {
        self.connected && self.cur_mask != 0
    }

    #[inline]
    pub fn prev_any_button_held(&self) -> bool {
        self.connected && self.prev_mask != 0
    }

    #[inline]
    pub fn any_input_active(&self) -> bool {
        self.connected
            && (self.cur_mask != 0
                || self.cur.thumb_lx.unsigned_abs() > 7500
                || self.cur.thumb_ly.unsigned_abs() > 7500
                || self.cur.thumb_rx.unsigned_abs() > 7500
                || self.cur.thumb_ry.unsigned_abs() > 7500
                || self.cur.left_trigger > 30
                || self.cur.right_trigger > 30)
    }

    #[inline]
    pub fn pressed(&self, btn: u32) -> bool {
        self.bind_pressed_ex(0, btn, BTN_LB | BTN_RB)
    }

    #[inline]
    pub fn bind_pressed(&self, modifier: u32, btn: u32) -> bool {
        self.bind_pressed_ex(modifier, btn, BTN_LB | BTN_RB)
    }

    #[inline]
    pub fn bind_pressed_ex(&self, modifier: u32, btn: u32, exclude_mods: u32) -> bool {
        if !self.connected || btn == 0 {
            return false;
        }
        if modifier != 0 {
            let both = modifier | btn;
            (self.cur_mask & both) == both && (self.prev_mask & both) != both
        } else {
            let exclude = exclude_mods & !btn;
            (self.cur_mask & exclude) == 0 && (self.cur_mask & btn) == btn && (self.prev_mask & btn) == 0
        }
    }

    #[cfg(test)]
    pub(crate) fn from_masks(prev_mask: u32, cur_mask: u32) -> Self {
        Self { prev_mask, cur_mask, cur: XInputGamepad::default(), connected: true }
    }

    pub fn left_stick(&self) -> (f32, f32) {
        if !self.connected {
            return (0.0, 0.0);
        }
        let mut x = (self.cur.thumb_lx as f32 / 32767.0).clamp(-1.0, 1.0);
        let mut y = (self.cur.thumb_ly as f32 / 32767.0).clamp(-1.0, 1.0);
        if x.abs() < 0.22 {
            x = 0.0;
        }
        if y.abs() < 0.22 {
            y = 0.0;
        }
        (x, y)
    }

    pub fn right_stick(&self) -> (f32, f32) {
        if !self.connected {
            return (0.0, 0.0);
        }
        let mut x = (self.cur.thumb_rx as f32 / 32767.0).clamp(-1.0, 1.0);
        let mut y = (self.cur.thumb_ry as f32 / 32767.0).clamp(-1.0, 1.0);
        if x.abs() < 0.22 {
            x = 0.0;
        }
        if y.abs() < 0.22 {
            y = 0.0;
        }
        (x, y)
    }

    pub fn triggers(&self) -> (f32, f32) {
        if !self.connected {
            return (0.0, 0.0);
        }
        let lt = if self.cur.left_trigger > 30 { (self.cur.left_trigger - 30) as f32 / 225.0 } else { 0.0 };
        let rt = if self.cur.right_trigger > 30 { (self.cur.right_trigger - 30) as f32 / 225.0 } else { 0.0 };
        (lt, rt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(prev_mask: u32, cur_mask: u32) -> PadState {
        PadState { prev_mask, cur_mask, cur: XInputGamepad::default(), connected: true }
    }

    #[test]
    fn combo_and_singular_binds_coexist_cleanly_for_any_modifier() {
        assert!(!state(0, BTN_X).bind_pressed_ex(BTN_LT, BTN_X, BTN_LT));
        assert!(!state(0, BTN_LT).bind_pressed_ex(BTN_LT, BTN_X, BTN_LT));
        assert!(state(BTN_LT, BTN_LT | BTN_X).bind_pressed_ex(BTN_LT, BTN_X, BTN_LT));
        assert!(!state(BTN_LT | BTN_X, BTN_LT | BTN_X).bind_pressed_ex(BTN_LT, BTN_X, BTN_LT));
        assert!(state(0, BTN_Y).bind_pressed_ex(0, BTN_Y, BTN_LT));
        assert!(!state(BTN_LT, BTN_LT | BTN_Y).bind_pressed_ex(0, BTN_Y, BTN_LT));
        assert!(state(0, BTN_LB).bind_pressed_ex(0, BTN_LB, BTN_LB | BTN_RB));
    }

    #[test]
    fn merge_gamepads_combines_idle_xinput_with_active_iopad() {
        let idle_xinput = XInputGamepad::default();
        let dualsense = XInputGamepad {
            buttons: BTN_A as u16,
            left_trigger: 180,
            right_trigger: 240,
            thumb_lx: -12000,
            thumb_ly: 25000,
            thumb_rx: 9000,
            thumb_ry: -4000,
        };
        let combined = merge_gamepads(idle_xinput, dualsense);
        assert_eq!(combined.buttons, BTN_A as u16);
        assert_eq!(combined.left_trigger, 180);
        assert_eq!(combined.right_trigger, 240);
        assert_eq!((combined.thumb_lx, combined.thumb_ly), (-12000, 25000));
        assert_eq!((combined.thumb_rx, combined.thumb_ry), (9000, -4000));
    }
}
