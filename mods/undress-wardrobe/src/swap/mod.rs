mod hook;
pub mod settings;
mod wears;

const GROUP: &str = "Undress";

pub fn lucia_plays_as() -> u64 {
    settings::character(0).key
}

pub fn wear_vicki_nude_base() {
    wears::wear_outfit(0);
}

pub fn load_mandy_nipple_files() {
    wears::load_mandy_nipple_files(0);
}

pub fn load_vicki_genital_files() {
    wears::load_vicki_genital_files(0);
}

pub fn load_own_look_files(lead: usize) {
    wears::load_own_look_files(lead);
}

pub fn load_wardrobe_pack(pack: u8) {
    wears::load_wardrobe_pack(pack);
}

fn names(lead: usize) -> Vec<String> {
    settings::roster(lead).iter().map(|c| c.name.to_string()).collect()
}

pub fn install(base: usize) {
    settings::reload();
    if let Err(e) = wears::install(base) {
        tracing::warn!("character swap is off: {e}");
        return;
    }
    use mod_settings::switches::{Choice, register_choice};
    let help_lead = "Play as this character: their face, body and hair, with the lead's own moves, phone and missions. They wear the lead's clothes from the wardrobe and shops; Undress takes them off.";
    register_choice(Choice {
        group: GROUP,
        key: "swap.lucia",
        label: "Lucia plays as",
        help: help_lead,
        values: || names(0),
        get: || settings::character_index(0),
        set: |i| settings::set_character(0, i),
    });
    settings::set_character(1, 0);
    let _ = std::thread::Builder::new().name("character-swap".into()).spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            settings::reload();
        }
    });
}
