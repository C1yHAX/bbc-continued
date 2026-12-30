use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use crate::rva::{ActiveProtagonist, is_valid_ptr, rd};

pub static ORIG_UI_EVENT_DISPATCH: AtomicUsize = AtomicUsize::new(0);

pub const TXT_KITCHEN_TITLE: u32 = 0xBEBE_5000;
pub const TXT_KITCHEN_BODY: u32 = 0xBEBE_5001;
pub const TXT_CHOICE_BIKINI: u32 = 0xBEBE_5002;
pub const TXT_CHOICE_NUDE: u32 = 0xBEBE_5003;
pub const TXT_CHOICE_DECLINE: u32 = 0xBEBE_5004;
pub const TXT_CRIB_BODY: u32 = 0xBEBE_5005;
pub const TXT_ESCORT_TITLE: u32 = 0xBEBE_5006;
pub const TXT_ESCORT_BODY: u32 = 0xBEBE_5007;
pub const TXT_CHOICE_KEEP_OUTFIT: u32 = 0xBEBE_5008;
pub const TXT_CHOICE_KEEP_OUTFITS_MALE: u32 = 0xBEBE_5009;
pub const TXT_STREET_TITLE: u32 = 0xBEBE_500A;
pub const TXT_STREET_BODY: u32 = 0xBEBE_500B;
pub const TXT_STREET_KEEP_OUTFIT: u32 = 0xBEBE_500C;
pub const TXT_STREET_NAKED: u32 = 0xBEBE_500D;
pub const TXT_STREET_DECLINE: u32 = 0xBEBE_500E;
pub const TXT_FLIRT_TITLE: u32 = 0xBEBE_5010;
pub const TXT_FLIRT_BODY: u32 = 0xBEBE_5011;
pub const TXT_FLIRT_SMOOTH: u32 = 0xBEBE_5012;
pub const TXT_FLIRT_BOLD: u32 = 0xBEBE_5013;
pub const TXT_FLIRT_BACK: u32 = 0xBEBE_5014;
pub const TXT_CLUB_CLOCKIN_TITLE: u32 = 0xBEBE_5020;
pub const TXT_CLUB_CLOCKIN_BODY: u32 = 0xBEBE_5021;
pub const TXT_CLUB_CLOCKIN_LINGERIE: u32 = 0xBEBE_5022;
pub const TXT_CLUB_CLOCKIN_KEEP: u32 = 0xBEBE_5023;
pub const TXT_CLUB_CLOCKIN_CANCEL: u32 = 0xBEBE_5024;
pub const TXT_CLUB_OFFER_TITLE: u32 = 0xBEBE_5025;
pub const TXT_CLUB_OFFER_BODY: u32 = 0xBEBE_5026;
pub const TXT_CLUB_OFFER_LAP: u32 = 0xBEBE_5027;
pub const TXT_CLUB_OFFER_VIP: u32 = 0xBEBE_5028;
pub const TXT_CLUB_OFFER_CANCEL: u32 = 0xBEBE_5029;
pub const TXT_CLUB_UPSELL_TITLE: u32 = 0xBEBE_502A;
pub const TXT_CLUB_UPSELL_BODY: u32 = 0xBEBE_502B;
pub const TXT_CLUB_UPSELL_HAPPY: u32 = 0xBEBE_502C;
pub const TXT_CLUB_UPSELL_STRIP: u32 = 0xBEBE_502D;
pub const TXT_CLUB_UPSELL_CANCEL: u32 = 0xBEBE_502E;
pub const TXT_LUCIA_LISTING_TITLE: u32 = 0xBEBE_5030;
pub const TXT_LUCIA_LISTING_BODY: u32 = 0xBEBE_5031;
pub const TXT_LUCIA_LISTING_STD: u32 = 0xBEBE_5032;
pub const TXT_LUCIA_LISTING_VIP: u32 = 0xBEBE_5033;
pub const TXT_LUCIA_LISTING_PAUSE: u32 = 0xBEBE_5034;
pub const TXT_INCALL_COUCH_TITLE: u32 = 0xBEBE_5035;
pub const TXT_INCALL_COUCH_BODY: u32 = 0xBEBE_5036;
pub const TXT_INCALL_COUCH_LAP: u32 = 0xBEBE_5037;
pub const TXT_INCALL_COUCH_VIP: u32 = 0xBEBE_5038;
pub const TXT_INCALL_COUCH_CANCEL: u32 = 0xBEBE_5039;
pub const TXT_INCALL_STAND_TITLE: u32 = 0xBEBE_5040;
pub const TXT_INCALL_STAND_BODY: u32 = 0xBEBE_5041;
pub const TXT_INCALL_STAND_DANCE: u32 = 0xBEBE_5042;
pub const TXT_INCALL_STAND_VIP: u32 = 0xBEBE_5043;
pub const TXT_INCALL_STAND_CANCEL: u32 = 0xBEBE_5044;

const UI_CHANNEL_FEED: u32 = 0;
const HASH_FEED_ACCEPT: u32 = 0x9840_1679;
const HASH_FEED_OPTION: u32 = 0x13AC_F073;
const HASH_FEED_BACK: u32 = 0xE925_4527;

const CHOICE_NONE: u8 = 0;
const CHOICE_BIKINI: u8 = 1;
const CHOICE_NUDE: u8 = 2;
const CHOICE_DECLINE: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitchenChoice {
    Bikini,
    Nude,
    Decline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlirtApproach {
    Smooth,
    Bold,
    WalkAway,
}

const MODAL_KIND_CRIB: u8 = 0;
const MODAL_KIND_MISSION: u8 = 1;
const MODAL_KIND_STREET: u8 = 2;
const MODAL_KIND_FLIRT: u8 = 3;
const MODAL_KIND_CLUB_CLOCKIN: u8 = 4;
const MODAL_KIND_CLUB_OFFER: u8 = 5;
const MODAL_KIND_CLUB_UPSELL: u8 = 6;
const MODAL_KIND_LUCIA_LISTING: u8 = 7;
const MODAL_KIND_INCALL_COUCH: u8 = 8;
const MODAL_KIND_INCALL_STANDING: u8 = 9;
const MODAL_KIND_GUESTS: u8 = 10;
const TXT_GUESTS: u32 = 0xBEBE_5050;
const TXT_GUEST_BODY: u32 = 0xBEBE_5051;
const TXT_PAIR: u32 = 0xBEBE_5052;
const TXT_TRIO: u32 = 0xBEBE_5053;
const TXT_CANCEL: u32 = 0xBEBE_5054;

static MODAL_HANDLE: AtomicU32 = AtomicU32::new(0);
static MODAL_PENDING_OPEN: AtomicBool = AtomicBool::new(false);
static MODAL_FROM_MISSION: AtomicBool = AtomicBool::new(false);
static CHOICE_TARGET: AtomicU32 = AtomicU32::new(0);
static MODAL_KIND: AtomicU8 = AtomicU8::new(MODAL_KIND_CRIB);
static PENDING_CHOICE: AtomicU8 = AtomicU8::new(CHOICE_NONE);

pub fn register_labels() {
    mod_settings::pause_entries::set_label(TXT_GUESTS, Some(c"INVITED GUESTS"));
    mod_settings::pause_entries::set_label(TXT_PAIR, Some(c"Pair"));
    mod_settings::pause_entries::set_label(TXT_TRIO, Some(c"Trio"));
    mod_settings::pause_entries::set_label(TXT_CANCEL, Some(c"Cancel"));
    mod_settings::pause_entries::set_label(TXT_KITCHEN_TITLE, Some(c"MANDY"));
    mod_settings::pause_entries::set_label(
        TXT_KITCHEN_BODY,
        Some(c"Mandy opens the cigar box in the kitchen and leans in close. How do you want to spend time with her?"),
    );
    mod_settings::pause_entries::set_label(TXT_CRIB_BODY, Some(c"Mandy leans in close. How do you want to spend time with her?"));
    mod_settings::pause_entries::set_label(TXT_CHOICE_BIKINI, Some(c"Have Sex (Her Bikini)"));
    mod_settings::pause_entries::set_label(TXT_CHOICE_KEEP_OUTFIT, Some(c"Have Sex (Her Outfit)"));
    mod_settings::pause_entries::set_label(TXT_CHOICE_KEEP_OUTFITS_MALE, Some(c"Have Sex (Keep Outfits)"));
    mod_settings::pause_entries::set_label(TXT_CHOICE_NUDE, Some(c"Have Sex (Completely Nude)"));
    mod_settings::pause_entries::set_label(TXT_CHOICE_DECLINE, Some(c"Not Now"));
    mod_settings::pause_entries::set_label(TXT_ESCORT_TITLE, Some(c"FAPPAGES"));
    mod_settings::pause_entries::set_label(TXT_ESCORT_BODY, Some(c"She leans in close. How do you want to spend time with her?"));
    mod_settings::pause_entries::set_label(TXT_STREET_TITLE, Some(c"STREET CLIENT"));
    mod_settings::pause_entries::set_label(
        TXT_STREET_BODY,
        Some(c"The driver rolls down his window and asks what you're offering. Set your rate:"),
    );
    mod_settings::pause_entries::set_label(TXT_STREET_KEEP_OUTFIT, Some(c"Car Session (Keep Outfit) - $200"));
    mod_settings::pause_entries::set_label(TXT_STREET_NAKED, Some(c"Car Session (Naked) - $350"));
    mod_settings::pause_entries::set_label(TXT_STREET_DECLINE, Some(c"Wave Him Off"));
    mod_settings::pause_entries::set_label(TXT_FLIRT_TITLE, Some(c"FLIRT"));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BODY, Some(c"She catches your eye. How do you play it?"));
    mod_settings::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(c"Smooth Flirt (Safer)"));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BOLD, Some(c"Bold Invite Home (Riskier)"));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BACK, Some(c"Walk Away"));
    mod_settings::pause_entries::set_label(TXT_CLUB_CLOCKIN_TITLE, Some(c"THE JACK OF HEARTS"));
    mod_settings::pause_entries::set_label(
        TXT_CLUB_CLOCKIN_BODY,
        Some(c"Ready to clock in for your stripper shift? Choose your stage outfit:"),
    );
    mod_settings::pause_entries::set_label(TXT_CLUB_CLOCKIN_LINGERIE, Some(c"Clock In (Stage Lingerie)"));
    mod_settings::pause_entries::set_label(TXT_CLUB_CLOCKIN_KEEP, Some(c"Clock In (Keep Current Outfit)"));
    mod_settings::pause_entries::set_label(TXT_CLUB_CLOCKIN_CANCEL, Some(c"Not Now"));
    mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_TITLE, Some(c"PRIVATE DANCE"));
    mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_BODY, Some(c"Invite this patron to a VIP booth? Set your offer:"));
    mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_LAP, Some(c"Standard Lap Dance - $150"));
    mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_VIP, Some(c"VIP Happy Ending - $400"));
    mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_CANCEL, Some(c"Never Mind"));
    mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_TITLE, Some(c"VIP BOOTH"));
    mod_settings::pause_entries::set_label(
        TXT_CLUB_UPSELL_BODY,
        Some(c"He's hooked on your dance. Take it further right here in the VIP booth?"),
    );
    mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_HAPPY, Some(c"Offer Happy Ending (+$250)"));
    mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_STRIP, Some(c"Strip / Tease Layer"));
    mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_CANCEL, Some(c"Keep Dancing"));
    mod_settings::pause_entries::set_label(TXT_LUCIA_LISTING_TITLE, Some(c"FAPPAGES — MY ESCORT LISTING"));
    mod_settings::pause_entries::set_label(
        TXT_LUCIA_LISTING_BODY,
        Some(c"Manage your Lucia incall listing on Fappages. Clients will message you for private apartment pole shows, couch lap dances, and full VIP sessions."),
    );
    mod_settings::pause_entries::set_label(TXT_LUCIA_LISTING_STD, Some(c"Go Online — Standard Rates ($250-$450)"));
    mod_settings::pause_entries::set_label(TXT_LUCIA_LISTING_VIP, Some(c"Go Online — VIP Rates ($400-$750)"));
    mod_settings::pause_entries::set_label(TXT_LUCIA_LISTING_PAUSE, Some(c"Pause My Listing (Offline)"));
    mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_TITLE, Some(c"APARTMENT CLIENT"));
    mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_CANCEL, Some(c"Not Now"));
    mod_settings::pause_entries::set_label(TXT_INCALL_STAND_TITLE, Some(c"APARTMENT CLIENT"));
    mod_settings::pause_entries::set_label(TXT_INCALL_STAND_CANCEL, Some(c"Not Now"));
}

#[inline]
pub(crate) fn map_feed_event_hash(hash: u32) -> Option<KitchenChoice> {
    match hash {
        HASH_FEED_ACCEPT => Some(KitchenChoice::Bikini),
        HASH_FEED_OPTION => Some(KitchenChoice::Nude),
        HASH_FEED_BACK => Some(KitchenChoice::Decline),
        _ => None,
    }
}

pub fn is_modal_open() -> bool {
    MODAL_HANDLE.load(Ordering::Acquire) != 0 || MODAL_PENDING_OPEN.load(Ordering::Acquire) || crate::notice::occupied()
}

pub fn has_unconsumed_choice() -> bool {
    PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
}

pub fn open_guest_choice(first: &'static str, second: &'static str) -> bool {
    if is_modal_open() {
        return false;
    }
    let body = format!("Spend time with {first} alone or invite {second} to join?");
    mod_settings::pause_entries::set_dynamic_label(TXT_GUEST_BODY, Some(&body));
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_GUESTS, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(TXT_GUESTS, TXT_GUEST_BODY, TXT_PAIR, TXT_TRIO, TXT_CANCEL);
    true
}

pub fn take_guest_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_GUESTS)
}

pub fn open_kitchen_choice_modal(handle: u32) {
    let from_mission = true;
    if is_modal_open() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    CHOICE_TARGET.store(handle, Ordering::Release);
    MODAL_FROM_MISSION.store(from_mission, Ordering::Release);
    MODAL_KIND.store(if from_mission { MODAL_KIND_MISSION } else { MODAL_KIND_CRIB }, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_KITCHEN_TITLE,
        TXT_KITCHEN_BODY,
        TXT_CHOICE_BIKINI,
        TXT_CHOICE_NUDE,
        TXT_CHOICE_DECLINE,
    );
    tracing::info!("intimacy: queued native in-game modal choice dialog (from_mission={from_mission})");
}

pub(crate) fn open_companion_crib_choice_modal(identity: crate::choice::Target) {
    open_companion_choice(identity, None);
}

static PAIR_SELECTION: std::sync::Mutex<Option<crate::bootycall::GuestSelection>> = std::sync::Mutex::new(None);

pub(crate) fn open_companion_choice(identity: crate::choice::Target, selection: Option<crate::bootycall::GuestSelection>) {
    if is_modal_open() {
        return;
    }
    let Ok(mut pair) = PAIR_SELECTION.lock() else { return };
    *pair = selection;
    drop(pair);
    let (display_name, is_male_partner) = (identity.name, identity.male);
    if identity.mandy {
        open_crib_choice_modal(identity);
        return;
    }
    if let Ok(title) = std::ffi::CString::new(display_name.to_uppercase()) {
        mod_settings::pause_entries::set_label(TXT_ESCORT_TITLE, Some(Box::leak(title.into_boxed_c_str())));
    }
    let pronoun = if is_male_partner { "him" } else { "her" };
    if let Ok(body) =
        std::ffi::CString::new(format!("{display_name} leans in close. How do you want to spend time with {pronoun}?"))
    {
        mod_settings::pause_entries::set_label(TXT_ESCORT_BODY, Some(Box::leak(body.into_boxed_c_str())));
    }
    let accept_lbl = if is_male_partner { TXT_CHOICE_KEEP_OUTFITS_MALE } else { TXT_CHOICE_KEEP_OUTFIT };
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    CHOICE_TARGET.store(identity.handle, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(TXT_ESCORT_TITLE, TXT_ESCORT_BODY, accept_lbl, TXT_CHOICE_NUDE, TXT_CHOICE_DECLINE);
    tracing::info!("intimacy: queued native in-game companion crib modal choice dialog ({display_name}, male={is_male_partner})");
}

pub fn open_street_escort_modal(keep_outfit_usd: u32, naked_usd: u32, walk_up: bool) {
    if is_modal_open() {
        return;
    }
    let body = if walk_up {
        c"He walks up to you with an offer. Set your rate."
    } else {
        c"The driver rolls down his window and asks what you're offering. Set your rate:"
    };
    mod_settings::pause_entries::set_label(TXT_STREET_BODY, Some(body));
    let session = if walk_up { "Session" } else { "Car Session" };
    if let Ok(a) = std::ffi::CString::new(format!("{session} (Keep Outfit) - ${keep_outfit_usd}")) {
        mod_settings::pause_entries::set_label(TXT_STREET_KEEP_OUTFIT, Some(Box::leak(a.into_boxed_c_str())));
    }
    if let Ok(o) = std::ffi::CString::new(format!("{session} (Naked) - ${naked_usd}")) {
        mod_settings::pause_entries::set_label(TXT_STREET_NAKED, Some(Box::leak(o.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_STREET, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_STREET_TITLE,
        TXT_STREET_BODY,
        TXT_STREET_KEEP_OUTFIT,
        TXT_STREET_NAKED,
        TXT_STREET_DECLINE,
    );
    tracing::info!("intimacy: queued native in-game street escort negotiation modal (${keep_outfit_usd} / ${naked_usd})");
}

pub fn open_flirt_choice_modal(is_club: bool, club_name: Option<&str>, flirter: ActiveProtagonist, approached: bool) {
    if is_modal_open() {
        return;
    }
    let title_cstr: &'static std::ffi::CStr = match (is_club, club_name) {
        (true, Some("Jack of Hearts")) => c"JACK OF HEARTS",
        (true, Some("Delights Cabaret")) => c"DELIGHTS CABARET",
        (true, Some("NINE1NINE")) => c"NINE1NINE",
        (true, Some("The Vault")) => c"THE VAULT",
        (true, Some("Doigt d'Or")) => c"DOIGT D'OR",
        (true, Some("Malibu Club")) => c"MALIBU CLUB",
        (true, Some("Vice Strip Club")) => c"VICE STRIP CLUB",
        (true, Some("Shore Club")) => c"SHORE CLUB",
        (true, Some("The Rusty Anchor")) => c"THE RUSTY ANCHOR",
        (true, Some("Thirty Wolf")) => c"THIRTY WOLF",
        (true, Some("Jacob's Tavern")) => c"JACOB'S TAVERN",
        (true, _) => c"CLUB FLIRT",
        (false, _) => c"VICE CITY FLIRT",
    };
    let (body_cstr, smooth_cstr, bold_cstr): (&'static std::ffi::CStr, &'static std::ffi::CStr, &'static std::ffi::CStr) =
        match (flirter, is_club) {
            (ActiveProtagonist::Jason, true) if approached => (
                c"She walks up to you with a smile. How do you respond?",
                c"Play It Smooth — Offer Her a Drink",
                c"Be Bold — Invite Her Back to Yours",
            ),
            (ActiveProtagonist::Jason, true) => (
                c"She catches your eye across the club floor. How do you make your move?",
                c"Smooth Line — Offer a Drink & Invite Her Out",
                c"Bold Move — Ask to Take Her Straight Home",
            ),
            (ActiveProtagonist::Jason, false) => (
                c"You catch her eye on the street. Shoot your shot:",
                c"Smooth Compliment — Spit Game & Invite Her",
                c"Bold Move — Invite Her Straight Back to Yours",
            ),
            (ActiveProtagonist::Lucia, true) => (
                c"He catches your eye across the club floor. How do you make your move?",
                c"Smooth Line — Let Him Buy You a Drink & Invite Him Out",
                c"Bold Move — Ask Him to Come Straight Home With You",
            ),
            (ActiveProtagonist::Lucia, false) => (
                c"You catch his eye on the street. Shoot your shot:",
                c"Smooth Compliment — Flirt a Little & Invite Him",
                c"Bold Move — Invite Him Straight Back to Yours",
            ),
        };
    mod_settings::pause_entries::set_label(TXT_FLIRT_TITLE, Some(title_cstr));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BODY, Some(body_cstr));
    mod_settings::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(smooth_cstr));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BOLD, Some(bold_cstr));
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_FLIRT, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(TXT_FLIRT_TITLE, TXT_FLIRT_BODY, TXT_FLIRT_SMOOTH, TXT_FLIRT_BOLD, TXT_FLIRT_BACK);
    tracing::info!(
        "intimacy: queued native in-game flirt modal choice dialog (is_club={is_club}, club={club_name:?}, flirter={flirter:?})"
    );
}

pub fn open_flirt_chat_modal(
    title: &'static std::ffi::CStr,
    target_line: &'static std::ffi::CStr,
    accept: &'static std::ffi::CStr,
    option: &'static std::ffi::CStr,
) {
    if is_modal_open() {
        return;
    }
    mod_settings::pause_entries::set_label(TXT_FLIRT_TITLE, Some(title));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BODY, Some(target_line));
    mod_settings::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(accept));
    mod_settings::pause_entries::set_label(TXT_FLIRT_BOLD, Some(option));
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_FLIRT, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(TXT_FLIRT_TITLE, TXT_FLIRT_BODY, TXT_FLIRT_SMOOTH, TXT_FLIRT_BOLD, TXT_FLIRT_BACK);
}

pub fn open_club_clockin_modal(club_name: &str) {
    if is_modal_open() {
        return;
    }
    if let Ok(t) = std::ffi::CString::new(club_name.to_uppercase()) {
        mod_settings::pause_entries::set_label(TXT_CLUB_CLOCKIN_TITLE, Some(Box::leak(t.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_CLUB_CLOCKIN, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_CLUB_CLOCKIN_TITLE,
        TXT_CLUB_CLOCKIN_BODY,
        TXT_CLUB_CLOCKIN_LINGERIE,
        TXT_CLUB_CLOCKIN_KEEP,
        TXT_CLUB_CLOCKIN_CANCEL,
    );
    tracing::info!("intimacy[club]: queued native clock-in modal for '{club_name}'");
}

pub fn open_club_offer_modal(lap_usd: u32, vip_usd: u32) {
    if is_modal_open() {
        return;
    }
    if let Ok(a) = std::ffi::CString::new(format!("Standard Lap Dance - ${lap_usd}")) {
        mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_LAP, Some(Box::leak(a.into_boxed_c_str())));
    }
    if let Ok(o) = std::ffi::CString::new(format!("VIP Happy Ending - ${vip_usd}")) {
        mod_settings::pause_entries::set_label(TXT_CLUB_OFFER_VIP, Some(Box::leak(o.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_CLUB_OFFER, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_CLUB_OFFER_TITLE,
        TXT_CLUB_OFFER_BODY,
        TXT_CLUB_OFFER_LAP,
        TXT_CLUB_OFFER_VIP,
        TXT_CLUB_OFFER_CANCEL,
    );
    tracing::info!("intimacy[club]: queued native private dance offer modal (${lap_usd} / ${vip_usd})");
}

pub fn open_club_upsell_modal(bonus_usd: u32, strip_label: &str) {
    if is_modal_open() {
        return;
    }
    if let Ok(a) = std::ffi::CString::new(format!("Offer Happy Ending (+${bonus_usd})")) {
        mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_HAPPY, Some(Box::leak(a.into_boxed_c_str())));
    }
    if let Ok(o) = std::ffi::CString::new(strip_label) {
        mod_settings::pause_entries::set_label(TXT_CLUB_UPSELL_STRIP, Some(Box::leak(o.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_CLUB_UPSELL, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_CLUB_UPSELL_TITLE,
        TXT_CLUB_UPSELL_BODY,
        TXT_CLUB_UPSELL_HAPPY,
        TXT_CLUB_UPSELL_STRIP,
        TXT_CLUB_UPSELL_CANCEL,
    );
    tracing::info!("intimacy[club]: queued native VIP booth upsell modal (+${bonus_usd}, strip='{strip_label}')");
}

pub fn open_lucia_listing_modal(status_summary: &str) {
    if is_modal_open() {
        return;
    }
    if let Ok(b) = std::ffi::CString::new(format!(
        "Current status: {status_summary}. Choose your Fappages incall rates or pause incoming requests:"
    )) {
        mod_settings::pause_entries::set_label(TXT_LUCIA_LISTING_BODY, Some(Box::leak(b.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_LUCIA_LISTING, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_LUCIA_LISTING_TITLE,
        TXT_LUCIA_LISTING_BODY,
        TXT_LUCIA_LISTING_STD,
        TXT_LUCIA_LISTING_VIP,
        TXT_LUCIA_LISTING_PAUSE,
    );
    tracing::info!("intimacy/fappages: queued native Lucia listing modal ({status_summary})");
}

pub fn open_incall_couch_modal(client_name: &str, rate_usd: u32, already_paid_base: bool, upsell_usd: u32) {
    if is_modal_open() {
        return;
    }
    if let Ok(t) = std::ffi::CString::new(client_name.to_uppercase()) {
        mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_TITLE, Some(Box::leak(t.into_boxed_c_str())));
    }
    if let Ok(b) = std::ffi::CString::new(format!(
        "{client_name} is ready on your couch. Give him a private lap dance or jump straight into a full VIP session:"
    )) {
        mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_BODY, Some(Box::leak(b.into_boxed_c_str())));
    }
    let lap_str = if already_paid_base {
        "Give Private Lap Dance (Bonus Show)".to_owned()
    } else {
        format!("Give Private Lap Dance (+${rate_usd})")
    };
    let vip_str = if already_paid_base {
        format!("Full VIP Session (+${upsell_usd} Upsell)")
    } else {
        format!("Full VIP Session (+${rate_usd})")
    };
    if let Ok(l) = std::ffi::CString::new(lap_str) {
        mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_LAP, Some(Box::leak(l.into_boxed_c_str())));
    }
    if let Ok(v) = std::ffi::CString::new(vip_str) {
        mod_settings::pause_entries::set_label(TXT_INCALL_COUCH_VIP, Some(Box::leak(v.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_INCALL_COUCH, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_INCALL_COUCH_TITLE,
        TXT_INCALL_COUCH_BODY,
        TXT_INCALL_COUCH_LAP,
        TXT_INCALL_COUCH_VIP,
        TXT_INCALL_COUCH_CANCEL,
    );
    tracing::info!(
        "intimacy[incall]: queued apartment couch modal for '{client_name}' (rate=${rate_usd}, paid_base={already_paid_base})"
    );
}

pub fn open_incall_standing_modal(client_name: &str, rate_usd: u32, already_paid_base: bool, upsell_usd: u32) {
    if is_modal_open() {
        return;
    }
    if let Ok(t) = std::ffi::CString::new(client_name.to_uppercase()) {
        mod_settings::pause_entries::set_label(TXT_INCALL_STAND_TITLE, Some(Box::leak(t.into_boxed_c_str())));
    }
    if let Ok(b) = std::ffi::CString::new(format!(
        "{client_name} is ready for a private show at your place. Twerk & strip for cash tips, or start a full VIP session:"
    )) {
        mod_settings::pause_entries::set_label(TXT_INCALL_STAND_BODY, Some(Box::leak(b.into_boxed_c_str())));
    }
    let dance_str = if already_paid_base {
        "Private Twerk & Strip Show (+3D Tips)".to_owned()
    } else {
        format!("Private Twerk & Strip Show (+${rate_usd} + Tips)")
    };
    let vip_str = if already_paid_base {
        format!("Full VIP Session (+${upsell_usd} Upsell)")
    } else {
        format!("Full VIP Session (+${rate_usd})")
    };
    if let Ok(d) = std::ffi::CString::new(dance_str) {
        mod_settings::pause_entries::set_label(TXT_INCALL_STAND_DANCE, Some(Box::leak(d.into_boxed_c_str())));
    }
    if let Ok(v) = std::ffi::CString::new(vip_str) {
        mod_settings::pause_entries::set_label(TXT_INCALL_STAND_VIP, Some(Box::leak(v.into_boxed_c_str())));
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_INCALL_STANDING, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_INCALL_STAND_TITLE,
        TXT_INCALL_STAND_BODY,
        TXT_INCALL_STAND_DANCE,
        TXT_INCALL_STAND_VIP,
        TXT_INCALL_STAND_CANCEL,
    );
    tracing::info!(
        "intimacy[incall]: queued apartment standing show modal for '{client_name}' (rate=${rate_usd}, paid_base={already_paid_base})"
    );
}

fn open_crib_choice_modal(identity: crate::choice::Target) {
    if is_modal_open() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    CHOICE_TARGET.store(identity.handle, Ordering::Release);
    MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    crate::undress::request_open_modal(TXT_KITCHEN_TITLE, TXT_CRIB_BODY, TXT_CHOICE_BIKINI, TXT_CHOICE_NUDE, TXT_CHOICE_DECLINE);
    tracing::info!("intimacy: queued native in-game crib hangout modal choice dialog");
}

pub(crate) fn on_modal_posted(handle: u32) {
    if handle != 0 {
        MODAL_HANDLE.store(handle, Ordering::Release);
        tracing::info!("intimacy: native in-game modal choice dialog opened (handle={handle})");
        if MODAL_FROM_MISSION.load(Ordering::Acquire) {
            crate::mandy_sink::acquire_modal_pause_token();
        }
    } else {
        if matches!(MODAL_KIND.load(Ordering::Acquire), MODAL_KIND_GUESTS | MODAL_KIND_CRIB) {
            PENDING_CHOICE.store(CHOICE_DECLINE, Ordering::Release);
        }
        tracing::warn!("intimacy: post_modal_dialog_locked returned 0 (feed manager not ready)");
    }
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
}

pub fn dismiss_kitchen_choice_modal() {
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    crate::mandy_sink::release_modal_pause_token();
    let handle = MODAL_HANDLE.swap(0, Ordering::AcqRel);
    if handle != 0 {
        crate::undress::request_dismiss_modal(handle);
        tracing::info!("intimacy: queued dismiss for native modal (handle={handle})");
    }
}

pub fn take_choice() -> Option<(KitchenChoice, bool, u32, Option<crate::bootycall::GuestSelection>)> {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    if kind != MODAL_KIND_CRIB && kind != MODAL_KIND_MISSION {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    let choice = match raw {
        CHOICE_BIKINI => KitchenChoice::Bikini,
        CHOICE_NUDE => KitchenChoice::Nude,
        CHOICE_DECLINE => KitchenChoice::Decline,
        _ => return None,
    };
    let mission = MODAL_FROM_MISSION.load(Ordering::Acquire);
    let selection = PAIR_SELECTION.lock().ok()?.take().filter(|_| !mission);
    Some((choice, mission, CHOICE_TARGET.swap(0, Ordering::AcqRel), selection))
}

pub fn take_flirt_choice() -> Option<FlirtApproach> {
    if MODAL_KIND.load(Ordering::Acquire) != MODAL_KIND_FLIRT {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    match raw {
        CHOICE_BIKINI => Some(FlirtApproach::Smooth),
        CHOICE_NUDE => Some(FlirtApproach::Bold),
        CHOICE_DECLINE => Some(FlirtApproach::WalkAway),
        _ => None,
    }
}

fn take_choice_for_kind(expected_kind: u8) -> Option<KitchenChoice> {
    if MODAL_KIND.load(Ordering::Acquire) != expected_kind {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    match raw {
        CHOICE_BIKINI => Some(KitchenChoice::Bikini),
        CHOICE_NUDE => Some(KitchenChoice::Nude),
        CHOICE_DECLINE => Some(KitchenChoice::Decline),
        _ => None,
    }
}

pub(super) fn cancel_offer_modal(street: bool) {
    let expected = if street { MODAL_KIND_STREET } else { MODAL_KIND_FLIRT };
    if MODAL_KIND.load(Ordering::Acquire) == expected {
        dismiss_kitchen_choice_modal();
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    }
}

pub fn take_street_escort_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_STREET)
}

pub fn take_club_clockin_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_CLOCKIN)
}

pub fn take_club_offer_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_OFFER)
}

pub fn take_club_upsell_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_UPSELL)
}

pub fn take_lucia_listing_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_LUCIA_LISTING)
}

pub fn take_incall_couch_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_INCALL_COUCH)
}

pub fn take_incall_standing_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_INCALL_STANDING)
}

pub extern "system" fn hook_ui_event_dispatch(bus: usize, event: usize) {
    let script_dialog = crate::notice::occupied();
    if (script_dialog || MODAL_HANDLE.load(Ordering::Acquire) != 0 || MODAL_PENDING_OPEN.load(Ordering::Acquire))
        && is_valid_ptr(event)
    {
        let channel = unsafe { rd::<u32>(event + 0x08) }.unwrap_or(u32::MAX);
        if channel == UI_CHANNEL_FEED {
            let data = unsafe { rd::<usize>(event + 0x18) }.unwrap_or(0);
            if is_valid_ptr(data) {
                let hash = unsafe { rd::<u32>(data + 0x08) }.unwrap_or(0);
                if script_dialog {
                    let button = match hash {
                        HASH_FEED_ACCEPT => 1,
                        HASH_FEED_OPTION => 2,
                        HASH_FEED_BACK => 3,
                        _ => 0,
                    };
                    if crate::notice::input(button) {
                        return;
                    }
                } else if let Some(choice) = map_feed_event_hash(hash) {
                    let code = match choice {
                        KitchenChoice::Bikini => CHOICE_BIKINI,
                        KitchenChoice::Nude => CHOICE_NUDE,
                        KitchenChoice::Decline => CHOICE_DECLINE,
                    };
                    PENDING_CHOICE.store(code, Ordering::Release);
                    dismiss_kitchen_choice_modal();
                    tracing::info!("intimacy: native modal choice received -> {choice:?} (hash={hash:#010x})");
                    return;
                }
            }
        }
    }

    let orig_addr = ORIG_UI_EVENT_DISPATCH.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "system" fn(usize, usize) = unsafe { std::mem::transmute(orig_addr) };
        orig(bus, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_native_feed_event_hashes() {
        assert_eq!(map_feed_event_hash(HASH_FEED_ACCEPT), Some(KitchenChoice::Bikini));
        assert_eq!(map_feed_event_hash(HASH_FEED_OPTION), Some(KitchenChoice::Nude));
        assert_eq!(map_feed_event_hash(HASH_FEED_BACK), Some(KitchenChoice::Decline));
        assert_eq!(map_feed_event_hash(0xDEAD_BEEF), None);
    }
}
