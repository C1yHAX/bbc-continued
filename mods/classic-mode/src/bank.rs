//! A bank account that holds 999 million dollars in every chapter of the story.
//!
//! The account has four parts, which the story unlocks one after the other. The game's table of items says
//! how much fits into each part, and a save is cut to that when it loads. Only the first part exists in every
//! chapter, so its limit is the one that is raised. Nothing is ever lowered.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::time::Duration;

use bbc_runtime::memory::read;

use crate::game::{BASE, Placed, place_all};

const LOAD_INVENTORIES_RVA: usize = 0x0288_7580;
const LOAD_INVENTORIES_ENTRY: [u8; 13] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x80, 0xb9, 0x04, 0x5a, 0x00, 0x00, 0x01];
const FIND_ITEM_RVA: usize = 0x00b1_ed80;
const ITEM_TABLE_RVA: usize = 0x0abb_75a0;

const ITEM_LIMITS_OFF: usize = 0x40;
const ITEM_LIMIT_COUNT_OFF: usize = 0x48;
const LIMIT_SIZE: usize = 0x10;
const LIMIT_PART_OFF: usize = 0x08;

const SAVED_COUNT_OFF: usize = 0x0c;
const SAVED_INVENTORIES_OFF: usize = 0x10;
const SAVED_INVENTORY_SIZE: usize = 0x448;
const SAVED_INVENTORIES_MAX: u32 = 21;
/// A saved inventory has five lists of items.
const SAVED_LISTS: [usize; 5] = [0x18, 0x80, 0x1b8, 0x2a0, 0x318];
const LIST_COUNT_OFF: usize = 0x08;
const LIST_ITEMS_OFF: usize = 0x20;
const LIST_PARTS_OFF: usize = 0x30;
const LIST_AMOUNTS_OFF: usize = 0x40;

const MONEY: u32 = 0x7c40_7083;
const FIRST_PART: u32 = 0x0068_54cf;
const UNLIMITED: i64 = -1;
/// With the 85,000 of the second part, which most saves have, the account holds 999 million.
const RAISED_LIMIT: i64 = 998_915_000;

pub static BANK_LIMIT_ON: AtomicBool = AtomicBool::new(false);
static LOAD_INVENTORIES: AtomicUsize = AtomicUsize::new(0);

/// Where the limit of the first part is, once the game has loaded its items.
fn first_limit(base: usize) -> Option<usize> {
    let table: usize = read(base + ITEM_TABLE_RVA).filter(|table| *table != 0)?;
    let find_item: extern "C" fn(usize, u32) -> usize = unsafe { std::mem::transmute(base + FIND_ITEM_RVA) };
    limit_in(find_item(table, MONEY))
}

fn limit_in(item: usize) -> Option<usize> {
    let limits: usize = read(item + ITEM_LIMITS_OFF)?;
    let count: u16 = read(item + ITEM_LIMIT_COUNT_OFF)?;
    let mut limits = (0..usize::from(count)).map(|n| limits + n * LIMIT_SIZE);
    limits.find(|limit| read(limit + LIMIT_PART_OFF) == Some(FIRST_PART))
}

/// What the first part should hold if `saved` dollars are about to go into it.
fn limit_for(now: i64, saved: i64, on: bool) -> i64 {
    if now != UNLIMITED && (on || saved > now) { now.max(saved).max(RAISED_LIMIT) } else { now }
}

/// False if the game has not loaded its items yet.
pub fn raise_limit(saved: i64) -> bool {
    let place = first_limit(BASE.load(Ordering::Acquire));
    let Some((place, now)) = place.and_then(|place| Some((place, read(place)?))) else { return false };
    let limit = limit_for(now, saved, BANK_LIMIT_ON.load(Ordering::Acquire));
    if limit != now {
        unsafe { AtomicI64::from_ptr(place as *mut i64) }.fetch_max(limit, Ordering::AcqRel);
        tracing::info!("classic-mode: bank limit raised from {now} to {limit}, {saved} saved");
    }
    true
}

/// The money that a save has in the first part, the only one that can hold more than the game allows.
fn saved_money(save: usize) -> Option<i64> {
    let count = read::<u32>(save + SAVED_COUNT_OFF)?.min(SAVED_INVENTORIES_MAX);
    let inventories = (0..count as usize).map(|n| save + SAVED_INVENTORIES_OFF + n * SAVED_INVENTORY_SIZE);
    inventories.flat_map(|inventory| SAVED_LISTS.map(|list| inventory + list)).filter_map(money_in).max()
}

fn money_in(list: usize) -> Option<i64> {
    let count: u16 = read(list + LIST_COUNT_OFF)?;
    let items: usize = read(list + LIST_ITEMS_OFF)?;
    let parts: usize = read(list + LIST_PARTS_OFF)?;
    let amounts: usize = read(list + LIST_AMOUNTS_OFF)?;
    let is_ours = |n: &usize| read(items + n * 4) == Some(MONEY) && read(parts + n * 4) == Some(FIRST_PART);
    (0..usize::from(count)).filter(is_ours).filter_map(|n| read(amounts + n * 8)).max()
}

extern "C" fn hook_load_inventories(save: usize) {
    raise_limit(saved_money(save).unwrap_or(0));
    let original: extern "C" fn(usize) = unsafe { std::mem::transmute(LOAD_INVENTORIES.load(Ordering::Acquire)) };
    original(save);
}

pub fn install(base: usize) -> Placed {
    // A new game loads no save.
    let wait_for_items = || {
        while !raise_limit(0) {
            std::thread::sleep(Duration::from_millis(500));
        }
    };
    if let Err(e) = std::thread::Builder::new().name("bbc-bank".into()).spawn(wait_for_items) {
        tracing::warn!("classic-mode: no thread for the bank limit: {e}");
    }
    let hook = (
        "LoadInventories",
        LOAD_INVENTORIES_RVA,
        &LOAD_INVENTORIES_ENTRY[..],
        hook_load_inventories as *const (),
        &LOAD_INVENTORIES,
    );
    place_all(base, &[hook])
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND_PART: u32 = 0x81cc_2559;

    #[test]
    fn the_limit_is_only_raised() {
        assert_eq!(limit_for(15_000, 0, true), RAISED_LIMIT);
        assert_eq!(limit_for(25_000_000, 0, true), RAISED_LIMIT);
        assert_eq!(limit_for(i64::from(i32::MAX), 0, true), i64::from(i32::MAX));
        assert_eq!(limit_for(UNLIMITED, 5_000, true), UNLIMITED);
    }

    #[test]
    fn without_the_switch_no_money_is_lost() {
        assert_eq!(limit_for(15_000, 15_000, false), 15_000);
        assert_eq!(limit_for(15_000, 15_001, false), RAISED_LIMIT);
        assert_eq!(limit_for(15_000, 1_500_000_000, false), 1_500_000_000);
        assert_eq!(limit_for(UNLIMITED, 5_000, false), UNLIMITED);
    }

    #[test]
    fn the_limit_of_the_first_part_is_found() {
        let limits =
            [(85_000i64, u64::from(SECOND_PART)), (15_000, u64::from(FIRST_PART))].map(|(limit, part)| [limit as u64, part]);
        let mut item = [0u64; 10];
        item[ITEM_LIMITS_OFF / 8] = limits.as_ptr() as u64;
        item[ITEM_LIMIT_COUNT_OFF / 8] = 2;
        assert_eq!(limit_in(item.as_ptr() as usize), Some(limits[1].as_ptr() as usize));
        item[ITEM_LIMIT_COUNT_OFF / 8] = 1;
        assert_eq!(limit_in(item.as_ptr() as usize), None);
        assert_eq!(limit_in(0), None);
    }

    #[test]
    fn saved_money_is_found_in_every_list() {
        let (items, parts, amounts) = ([7, MONEY, MONEY], [FIRST_PART, SECOND_PART, FIRST_PART], [1i64, 2, 76_024]);
        for list in SAVED_LISTS {
            let mut save = vec![0u64; (SAVED_INVENTORIES_OFF + 2 * SAVED_INVENTORY_SIZE) / 8];
            save[SAVED_COUNT_OFF / 8] = 2 << 32;
            let second = (SAVED_INVENTORIES_OFF + SAVED_INVENTORY_SIZE + list) / 8;
            save[second + LIST_COUNT_OFF / 8] = 3;
            save[second + LIST_ITEMS_OFF / 8] = items.as_ptr() as u64;
            save[second + LIST_PARTS_OFF / 8] = parts.as_ptr() as u64;
            save[second + LIST_AMOUNTS_OFF / 8] = amounts.as_ptr() as u64;
            assert_eq!(saved_money(save.as_ptr() as usize), Some(76_024));
            save[second + LIST_COUNT_OFF / 8] = 2;
            assert_eq!(saved_money(save.as_ptr() as usize), None);
        }
    }
}
