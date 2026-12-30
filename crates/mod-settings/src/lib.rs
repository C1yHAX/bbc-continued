pub mod frame;
pub mod lang;
pub mod lang_table;
pub mod native_screen;
pub mod pause_entries;
pub mod switches;

use std::sync::atomic::{AtomicBool, Ordering};

static CLUB_STAGE_UNLOCK: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn set_club_stage_unlock(active: bool) {
    CLUB_STAGE_UNLOCK.store(active, Ordering::Release);
}

#[inline]
pub fn club_stage_unlock_active() -> bool {
    CLUB_STAGE_UNLOCK.load(Ordering::Acquire)
}
