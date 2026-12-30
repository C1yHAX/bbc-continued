//! Tells the wheel and the wardrobe when a menu field changes, and runs both once per script frame.

use std::arch::naked_asm;
use std::sync::atomic::AtomicUsize;

use bbc_runtime::{detour, memory};

use crate::{undress, wardrobe};

const RVA_FIELD: usize = 0x056B_6B10;
const ENTRY_FIELD: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53];
const RVA_OBJECT: usize = 0x0230_C540;
const ENTRY_OBJECT: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];

static REFRESH_FIELD: AtomicUsize = AtomicUsize::new(0);
static REFRESH_OBJECT: AtomicUsize = AtomicUsize::new(0);

macro_rules! report_and_go_on {
    ($name:ident, $object:literal, $original:ident) => {
        #[unsafe(naked)]
        unsafe extern "C" fn $name() {
            naked_asm!(
                "push rcx", "push rdx", "push r8", "push r9", "push rax", "push r10", "push r11",
                "sub rsp, 0x60",
                "movups [rsp + 0x20], xmm0", "movups [rsp + 0x30], xmm1",
                "movups [rsp + 0x40], xmm2", "movups [rsp + 0x50], xmm3",
                "mov ecx, {object}",
                "call {refreshed}",
                "movups xmm0, [rsp + 0x20]", "movups xmm1, [rsp + 0x30]",
                "movups xmm2, [rsp + 0x40]", "movups xmm3, [rsp + 0x50]",
                "add rsp, 0x60",
                "pop r11", "pop r10", "pop rax", "pop r9", "pop r8", "pop rdx", "pop rcx",
                "jmp qword ptr [rip + {original}]",
                object = const $object, refreshed = sym refreshed, original = sym $original,
            )
        }
    };
}
report_and_go_on!(field_refreshed, 0, REFRESH_FIELD);
report_and_go_on!(object_refreshed, 1, REFRESH_OBJECT);

extern "C" fn refreshed(object: u32, root: usize, address: usize) {
    match memory::read::<u32>(root) {
        Some(undress::WHEEL_ROOT) => undress::on_wheel_refresh(object != 0, address),
        Some(wardrobe::SHOP_ROOT) => wardrobe::on_shop_refresh(object != 0, address),
        _ => {}
    }
}

extern "C" fn script_frame() {
    undress::tick();
    wardrobe::tick();
}

pub fn install(base: usize) {
    unsafe {
        detour::install("menu fields", base + RVA_FIELD, ENTRY_FIELD, field_refreshed as *const () as usize, &REFRESH_FIELD);
        detour::install("menu objects", base + RVA_OBJECT, ENTRY_OBJECT, object_refreshed as *const () as usize, &REFRESH_OBJECT);
    }
    mod_settings::frame::subscribe(script_frame);
}
