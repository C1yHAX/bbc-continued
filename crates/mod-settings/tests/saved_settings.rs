use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use mod_settings::switches::{self, Switch};

static FIGHTS: AtomicBool = AtomicBool::new(true);

#[test]
fn a_file_in_an_old_encoding_keeps_its_settings() {
    let file = std::env::temp_dir().join(format!("mods-{}.ini", std::process::id()));
    fs::write(&file, b"; f\xfcr mich\r\nfights.on = 0\r\nother_mod.on = 0\r\nother_mod.volume = 35\r\n").unwrap();
    unsafe { std::env::set_var("BBC_MODS_INI", &file) };
    switches::register(Switch {
        group: "Fights",
        key: "fights.on",
        label: "",
        help: "",
        get: || FIGHTS.load(Ordering::Relaxed),
        set: |on| FIGHTS.store(on, Ordering::Relaxed),
    });
    assert!(!FIGHTS.load(Ordering::Relaxed), "the saved value was not read");

    switches::set("fights.on", true);
    let start = Instant::now();
    let is_saved = || fs::read_to_string(&file).is_ok_and(|text| text.contains("fights.on = 1"));
    while !is_saved() && start.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(50));
    }
    thread::sleep(Duration::from_millis(50));
    let saved = fs::read_to_string(&file).unwrap();
    fs::remove_file(&file).unwrap();
    assert!(saved.contains("fights.on = 1\n") && saved.ends_with("other_mod.on = 0\nother_mod.volume = 35\n"), "{saved}");
}
