use std::collections::BTreeMap;

use serde::Serialize;

use crate::files;
use crate::host::Host;

type Binds = BTreeMap<String, String>;

const KEYS: &[(&str, &str)] = &[
    ("open_modal", "F7"),
    ("quick_start", "F8"),
    ("end_scene", "Backspace, F10"),
    ("spend_time", "None"),
    ("send_home", "None"),
    ("next_stage", "RightBracket, PageUp"),
    ("prev_stage", "LeftBracket, PageDown"),
    ("next_pack", "Backslash, Insert"),
    ("prev_pack", "Delete"),
    ("speed_up", "Plus, NumpadAdd"),
    ("speed_down", "Minus, NumpadSub"),
    ("cycle_camera", "F6"),
    ("cycle_outfit", "F9"),
    ("kb_move_mod", "None"),
    ("cam_yaw_left", "J"),
    ("cam_yaw_right", "L"),
    ("cam_pitch_up", "I"),
    ("cam_pitch_down", "K"),
    ("cam_zoom_in", "O"),
    ("cam_zoom_out", "P"),
    ("erect_down", "Numpad1"),
    ("erect_up", "Numpad3"),
    ("nudge_target", "Numpad0"),
    ("nudge_left", "Numpad4"),
    ("nudge_right", "Numpad6"),
    ("nudge_forward", "Numpad8"),
    ("nudge_back", "Numpad2"),
    ("nudge_down", "Numpad7"),
    ("nudge_up", "Numpad9"),
    ("nudge_rot_left", "NumpadDiv"),
    ("nudge_rot_right", "NumpadMul"),
    ("nudge_reset", "Numpad5"),
];

/// Changes for keyboards without a number pad.
const COMPACT: &[(&str, &str)] = &[
    ("next_pack", "Insert"),
    ("speed_up", "Plus"),
    ("speed_down", "Minus"),
    ("erect_down", "Semicolon"),
    ("erect_up", "Quote"),
    ("nudge_target", "Backslash"),
    ("nudge_left", "Left"),
    ("nudge_right", "Right"),
    ("nudge_forward", "Up"),
    ("nudge_back", "Down"),
    ("nudge_down", "End"),
    ("nudge_up", "Home"),
    ("nudge_rot_left", "Comma"),
    ("nudge_rot_right", "Period"),
    ("nudge_reset", "Slash"),
];

/// VODKA and the starters made from it use F7 and F10 themselves.
const VODKA: &[(&str, &str)] = &[("open_modal", "F5"), ("end_scene", "Backspace")];

const KEY_PRESETS: [&str; 4] = ["default", "tkl", "vodka_safe", "vodka_tkl"];

const PAD: &[(&str, &str)] = &[
    ("pad_spend_time", "None"),
    ("pad_send_home", "None"),
    ("pad_open_modal", "None"),
    ("pad_quick_start", "LB+DpadUp"),
    ("pad_end_scene", "LB+B"),
    ("pad_next_stage", "LB+DpadRight"),
    ("pad_prev_stage", "LB+DpadLeft"),
    ("pad_next_pack", "LB+X"),
    ("pad_prev_pack", "LB+A"),
    ("pad_speed_up", "LB+DpadUp"),
    ("pad_speed_down", "LB+DpadDown"),
    ("pad_cycle_camera", "LB+RB"),
    ("pad_cycle_outfit", "LB+Y"),
    ("pad_move_mod", "RB"),
    ("pad_reset_pos", "RB+L3"),
    ("pad_erect_up", "None"),
    ("pad_erect_down", "None"),
];

/// Actions shown as a key icon in the game, which only knows the keys of `bindings.ini`.
const PROMPTS: [&str; 2] = ["spend_time", "send_home"];

const HEADER: &str = "; Scene keys, also found under pause menu > Mod Settings > Intimacy. Changes apply while the game runs.\r\n\
; Combine keys with +, separate alternatives with a comma, None switches a key off.\r\n";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Keybinds {
    pub preset: String,
    pub pad_preset: String,
    pub keys: Binds,
    pub pad: Binds,
    pub prompt_keys: Vec<String>,
}

fn table(entries: &[(&str, &str)]) -> Binds {
    entries.iter().map(|&(action, bind)| (action.to_owned(), bind.to_owned())).collect()
}

fn key_preset(name: &str) -> Binds {
    let mut keys = table(KEYS);
    if name.starts_with("vodka") {
        keys.extend(table(VODKA));
    }
    if name.ends_with("tkl") {
        keys.extend(table(COMPACT));
    }
    keys
}

fn pad_preset(name: &str) -> Binds {
    let mut pad = table(PAD);
    if name == "swapped" {
        for bind in pad.values_mut() {
            *bind = bind.replace("LB", "?").replace("RB", "LB").replace('?', "RB");
        }
    }
    pad
}

fn preset_of(binds: &Binds, names: &[&str], preset: fn(&str) -> Binds) -> String {
    names.iter().find(|name| preset(name) == *binds).map_or("custom", |name| *name).to_owned()
}

fn ini(host: &Host) -> std::path::PathBuf {
    host.settings().join("intimacy-keys.ini")
}

/// For showing them. While the file cannot be read, these are the presets.
pub fn read(host: &Host) -> Keybinds {
    load(host).unwrap_or_else(|_| parse(host, None))
}

fn load(host: &Host) -> Result<Keybinds, String> {
    Ok(parse(host, files::read_text(&ini(host))?))
}

fn parse(host: &Host, saved: Option<String>) -> Keybinds {
    let fallback = if host.is_larp() { "default" } else { "vodka_safe" };
    let text = saved.unwrap_or_else(|| format!("preset = {fallback}"));
    let values: Binds = text
        .lines()
        .filter(|line| !line.trim_start().starts_with([';', '#']))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let swapped = values.get("controller_swap_modifiers").is_some_and(|v| ["1", "true", "on"].contains(&v.as_str()));
    let mut keys = key_preset(values.get("preset").map_or("default", String::as_str));
    let mut pad = pad_preset(if swapped { "swapped" } else { "standard" });
    for (action, bind) in keys.iter_mut().chain(&mut pad) {
        if let Some(value) = values.get(action) {
            let off = value.is_empty() || value == "0" || value.eq_ignore_ascii_case("none");
            *bind = if off { "None".into() } else { value.clone() };
        }
    }
    Keybinds {
        preset: preset_of(&keys, &KEY_PRESETS, key_preset),
        pad_preset: preset_of(&pad, &["standard", "swapped"], pad_preset),
        keys,
        pad,
        prompt_keys: prompt_keys(host),
    }
}

fn write(host: &Host, binds: &Keybinds) -> Result<(), String> {
    let swapped = u8::from(preset_of(&binds.pad, &["standard", "swapped"], pad_preset) == "swapped");
    let mut text = format!(
        "{HEADER}\r\npreset = {}\r\ncontroller_swap_modifiers = {swapped}\r\n\r\n",
        preset_of(&binds.keys, &KEY_PRESETS, key_preset)
    );
    let order = KEYS.iter().map(|(a, _)| (a, &binds.keys)).chain(PAD.iter().map(|(a, _)| (a, &binds.pad)));
    for (action, binds) in order {
        text += &format!("{action} = {}\r\n", binds[*action]);
    }
    files::write_atomic(&ini(host), text.as_bytes())
}

pub fn set(host: &Host, action: &str, bind: &str) -> Result<(), String> {
    let mut binds = load(host)?;
    let bind = if bind.trim().is_empty() { "None" } else { bind.trim() };
    if PROMPTS.contains(&action) && bind != "None" {
        let known = |part: &str| binds.prompt_keys.iter().any(|key| key.eq_ignore_ascii_case(part));
        if bind.split('+').count() > 2 || !bind.split('+').all(known) {
            return Err("error.prompt_key".into());
        }
    }
    let slot = binds.keys.get_mut(action).or(binds.pad.get_mut(action)).ok_or("error.unknown_key")?;
    *slot = bind.into();
    write(host, &binds)
}

pub fn use_preset(host: &Host, name: &str) -> Result<(), String> {
    let mut binds = load(host)?;
    match name {
        "standard" | "swapped" => binds.pad = pad_preset(name),
        name if KEY_PRESETS.contains(&name) => binds.keys = key_preset(name),
        _ => return Err("error.unknown_key".into()),
    }
    write(host, &binds)
}

fn prompt_keys(host: &Host) -> Vec<String> {
    const BUTTONS: [&str; 15] =
        ["y", "x", "a", "b", "lb", "rb", "lt", "rt", "ls", "rs", "dpadright", "dpadup", "dpaddown", "dpadleft", "view"];
    let defaults = if host.is_larp() {
        ["Y", "X", "Enter", "Backspace", "Q", "E", "Z", "C", "F", "H", "Right", "Up", "Down", "Left", "Tab"]
    } else {
        ["F", "Space", "Shift", "R", "Tab", "Q", "RMB", "LMB", "Ctrl", "C", "E", "Up", "Down", "Left", "V"]
    };
    let mut keys: Vec<Option<String>> = defaults.map(|key| Some(key.to_owned())).into();
    let text = files::read_text(&host.home.join("bindings.ini")).ok().flatten().unwrap_or_default();
    for (button, value) in text.lines().filter_map(|line| line.split_once('=')) {
        let button = button.trim().to_ascii_lowercase();
        if let Some(slot) = BUTTONS.iter().position(|b| *b == button) {
            keys[slot] = value.split(',').find_map(key_name);
        }
    }
    let mut unique = Vec::new();
    for key in keys.into_iter().flatten() {
        if !unique.contains(&key) {
            unique.push(key);
        }
    }
    unique
}

fn key_name(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let name = match raw.to_ascii_lowercase().as_str() {
        "mouse1" | "lmb" => "LMB",
        "mouse2" | "rmb" => "RMB",
        "mouse3" | "mmb" => "MMB",
        "mouse4" | "xbutton1" => "Mouse4",
        "mouse5" | "xbutton2" => "Mouse5",
        "backspace" => "Backspace",
        "tab" => "Tab",
        "enter" | "return" => "Enter",
        "shift" | "lshift" | "rshift" => "Shift",
        "ctrl" | "control" | "lctrl" | "rctrl" => "Ctrl",
        "alt" | "lalt" | "ralt" => "Alt",
        "space" => "Space",
        "left" => "Left",
        "up" => "Up",
        "right" => "Right",
        "down" => "Down",
        single if single.len() == 1 && single.as_bytes()[0].is_ascii_alphanumeric() => {
            return Some(single.to_ascii_uppercase());
        }
        _ => return None,
    };
    Some(name.into())
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;
    use std::time::Duration;
    use std::{fs, thread};

    use super::*;
    use crate::host::tests::fake;

    #[test]
    fn presets_and_single_keys_survive_a_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        assert_eq!(read(&host).preset, "vodka_safe");
        use_preset(&host, "vodka_tkl").unwrap();
        use_preset(&host, "swapped").unwrap();
        let binds = read(&host);
        assert_eq!((binds.preset.as_str(), binds.pad_preset.as_str()), ("vodka_tkl", "swapped"));
        assert_eq!(binds.pad["pad_cycle_camera"], "RB+LB");

        set(&host, "next_stage", "Alt+WheelUp").unwrap();
        set(&host, "pad_end_scene", "").unwrap();
        let binds = read(&host);
        assert_eq!((binds.preset.as_str(), binds.pad_preset.as_str()), ("custom", "custom"));
        assert_eq!((binds.keys["next_stage"].as_str(), binds.pad["pad_end_scene"].as_str()), ("Alt+WheelUp", "None"));
        assert!(set(&host, "spend_time", "F9").is_err());
        set(&host, "spend_time", "Ctrl+E").unwrap();
    }

    #[test]
    fn a_file_that_is_locked_for_a_moment_keeps_the_other_keys() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        set(&host, "next_stage", "K").unwrap();
        let lock = fs::OpenOptions::new().read(true).share_mode(0).open(ini(&host)).unwrap();
        let freed = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            drop(lock);
        });
        set(&host, "prev_stage", "J").unwrap();
        freed.join().unwrap();
        let keys = read(&host).keys;
        assert_eq!((keys["next_stage"].as_str(), keys["prev_stage"].as_str()), ("K", "J"));
    }

    #[test]
    fn prompt_keys_are_read_in_any_encoding() {
        let dir = tempfile::tempdir().unwrap();
        let host = fake(dir.path(), &["vodka-continued.exe"]);
        let plain = "; mine\r\nx = P\r\n";
        fs::write(host.home.join("bindings.ini"), plain).unwrap();
        let expected = read(&host).prompt_keys;
        assert!(expected.contains(&"P".to_owned()), "{expected:?}");
        fs::write(host.home.join("bindings.ini"), plain.replace("mine", "f\u{fc}r").chars().map(|c| c as u8).collect::<Vec<_>>())
            .unwrap();
        assert_eq!(read(&host).prompt_keys, expected);
    }
}
