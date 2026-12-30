use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};

use bbc_runtime::folders;

#[derive(Clone, Copy)]
pub struct Switch {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub get: fn() -> bool,
    pub set: fn(bool),
}

#[derive(Clone, Copy)]
pub enum SwitchKind {
    Rust { get: fn() -> bool, set: fn(bool) },
    C { get: extern "C" fn() -> bool, set: extern "C" fn(bool) },
}

#[derive(Clone, Copy)]
pub struct SwitchEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: SwitchKind,
}

impl SwitchEntry {
    pub fn get(self) -> bool {
        match self.kind {
            SwitchKind::Rust { get, .. } => get(),
            SwitchKind::C { get, .. } => get(),
        }
    }

    pub fn set(self, v: bool) {
        match self.kind {
            SwitchKind::Rust { set, .. } => set(v),
            SwitchKind::C { set, .. } => set(v),
        }
    }
}

static SWITCHES: Mutex<Vec<SwitchEntry>> = Mutex::new(Vec::new());

#[derive(Clone, Copy)]
pub struct Slider {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub suffix: &'static str,
    pub legacy_on: Option<i32>,
    pub get: fn() -> i32,
    pub set: fn(i32),
}

#[derive(Clone, Copy)]
pub enum SliderKind {
    Rust { get: fn() -> i32, set: fn(i32) },
    C { get: extern "C" fn() -> i32, set: extern "C" fn(i32) },
}

#[derive(Clone, Copy)]
pub struct SliderEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub suffix: &'static str,
    pub legacy_on: Option<i32>,
    pub kind: SliderKind,
}

impl SliderEntry {
    fn step(self) -> i64 {
        i64::from(self.step.max(1))
    }

    pub(crate) fn max_steps(self) -> usize {
        let span = i64::from(self.max.max(self.min)) - i64::from(self.min);
        (span / self.step()).min(i64::from(i32::MAX)) as usize
    }

    pub fn value_at(self, index: usize) -> i32 {
        (i64::from(self.min) + index.min(self.max_steps()) as i64 * self.step()) as i32
    }

    pub fn index_of(self, value: i32) -> usize {
        let offset = i64::from(value.max(self.min)) - i64::from(self.min);
        let nearest = (offset + self.step() / 2) / self.step();
        (nearest as usize).min(self.max_steps())
    }

    pub fn get(self) -> i32 {
        match self.kind {
            SliderKind::Rust { get, .. } => get(),
            SliderKind::C { get, .. } => get(),
        }
    }

    pub fn set(self, value: i32) {
        match self.kind {
            SliderKind::Rust { set, .. } => set(value),
            SliderKind::C { set, .. } => set(value),
        }
    }

    fn normalize(self, value: i32) -> i32 {
        self.value_at(self.index_of(value))
    }
}

static SLIDERS: Mutex<Vec<SliderEntry>> = Mutex::new(Vec::new());

#[derive(Clone, Copy)]
pub struct Choice {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub values: fn() -> Vec<String>,
    pub get: fn() -> usize,
    pub set: fn(usize),
}

pub type CValuesPush = extern "C" fn(ctx: *mut c_void, ptr: *const u8, len: usize);
pub type CValuesFn = extern "C" fn(ctx: *mut c_void, push: CValuesPush);

#[derive(Clone, Copy)]
pub enum ChoiceKind {
    Rust { values: fn() -> Vec<String>, get: fn() -> usize, set: fn(usize) },
    C { values: CValuesFn, get: extern "C" fn() -> usize, set: extern "C" fn(usize) },
}

#[derive(Clone, Copy)]
pub struct ChoiceEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: ChoiceKind,
}

impl ChoiceEntry {
    pub fn values(self) -> Vec<String> {
        match self.kind {
            ChoiceKind::Rust { values, .. } => values(),
            ChoiceKind::C { values, .. } => {
                extern "C" fn push_str(ctx: *mut c_void, ptr: *const u8, len: usize) {
                    if ctx.is_null() || ptr.is_null() {
                        return;
                    }
                    let out = unsafe { &mut *(ctx as *mut Vec<String>) };
                    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
                    if let Ok(s) = std::str::from_utf8(bytes) {
                        out.push(s.to_owned());
                    }
                }
                let mut out: Vec<String> = Vec::new();
                values((&mut out as *mut Vec<String>).cast(), push_str);
                out
            }
        }
    }

    pub fn get(self) -> usize {
        match self.kind {
            ChoiceKind::Rust { get, .. } => get(),
            ChoiceKind::C { get, .. } => get(),
        }
    }

    pub fn set(self, idx: usize) {
        match self.kind {
            ChoiceKind::Rust { set, .. } => set(idx),
            ChoiceKind::C { set, .. } => set(idx),
        }
    }
}

static CHOICES: Mutex<Vec<ChoiceEntry>> = Mutex::new(Vec::new());
static ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn note_group(group: &'static str) {
    let mut order = ORDER.lock().unwrap_or_else(|e| e.into_inner());
    if !order.contains(&group) {
        order.push(group);
    }
}

pub fn register_choice(choice: Choice) {
    register_choice_entry(ChoiceEntry {
        group: choice.group,
        key: choice.key,
        label: choice.label,
        help: choice.help,
        kind: ChoiceKind::Rust { values: choice.values, get: choice.get, set: choice.set },
    });
}

pub fn register_c_choice(
    group: &'static str,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    values: CValuesFn,
    get: extern "C" fn() -> usize,
    set: extern "C" fn(usize),
) {
    register_choice_entry(ChoiceEntry { group, key, label, help, kind: ChoiceKind::C { values, get, set } });
}

fn register_choice_entry(entry: ChoiceEntry) {
    note_group(entry.group);
    let mut list = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|c| c.key == entry.key) {
        list.push(entry);
    }
}

pub fn tabs() -> Vec<(&'static str, Vec<SwitchEntry>, Vec<ChoiceEntry>, Vec<SliderEntry>)> {
    let order = ORDER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let switches = switches().clone();
    let choices = CHOICES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let sliders = SLIDERS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    order
        .into_iter()
        .map(|g| {
            (
                g,
                switches.iter().filter(|s| s.group == g).copied().collect(),
                choices.iter().filter(|c| c.group == g).copied().collect(),
                sliders.iter().filter(|s| s.group == g).copied().collect(),
            )
        })
        .collect()
}

pub fn set_slider_index(key: &str, index: usize) -> bool {
    let found = SLIDERS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.key == key).copied();
    let Some(s) = found else {
        return false;
    };
    if index > s.max_steps() {
        return false;
    }
    let value = s.value_at(index);
    if s.get() != value {
        s.set(value);
        tracing::info!("mod settings: {key} = {value}{}", s.suffix);
        wake_saver();
    }
    true
}

pub fn register_slider(slider: Slider) {
    register_slider_entry(SliderEntry {
        group: slider.group,
        key: slider.key,
        label: slider.label,
        help: slider.help,
        min: slider.min,
        max: slider.max,
        step: slider.step,
        suffix: slider.suffix,
        legacy_on: slider.legacy_on,
        kind: SliderKind::Rust { get: slider.get, set: slider.set },
    });
}

#[allow(clippy::too_many_arguments)]
pub fn register_c_slider(
    group: &'static str,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    min: i32,
    max: i32,
    step: i32,
    suffix: &'static str,
    legacy_on: Option<i32>,
    get: extern "C" fn() -> i32,
    set: extern "C" fn(i32),
) {
    register_slider_entry(SliderEntry {
        group,
        key,
        label,
        help,
        min,
        max,
        step,
        suffix,
        legacy_on,
        kind: SliderKind::C { get, set },
    });
}

fn register_slider_entry(entry: SliderEntry) {
    note_group(entry.group);
    if let Some(raw) = saved_raw_value(entry.key) {
        entry.set(parse_slider_value(&raw, entry));
    }
    let mut list = SLIDERS.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|s| s.key == entry.key) {
        list.push(entry);
    }
    drop(list);
    start_saver();
}

pub fn set_choice(key: &str, index: usize) -> bool {
    let found = CHOICES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.key == key).copied();
    let Some(c) = found else {
        return false;
    };
    if index >= c.values().len() {
        return false;
    }
    if c.get() != index {
        c.set(index);
        tracing::info!("mod settings: {key} = {index}");
    }
    true
}

fn switches() -> std::sync::MutexGuard<'static, Vec<SwitchEntry>> {
    SWITCHES.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(switch: Switch) {
    register_entry(SwitchEntry {
        group: switch.group,
        key: switch.key,
        label: switch.label,
        help: switch.help,
        kind: SwitchKind::Rust { get: switch.get, set: switch.set },
    });
}

pub fn register_c_switch(
    group: &'static str,
    key: &'static str,
    label: &'static str,
    help: &'static str,
    get: extern "C" fn() -> bool,
    set: extern "C" fn(bool),
) {
    register_entry(SwitchEntry { group, key, label, help, kind: SwitchKind::C { get, set } });
}

fn register_entry(entry: SwitchEntry) {
    note_group(entry.group);
    if let Some(on) = saved_value(entry.key) {
        entry.set(on);
    }
    let mut list = switches();
    if !list.iter().any(|s| s.key == entry.key) {
        list.push(entry);
    }
    start_saver();
}

pub fn groups() -> Vec<(&'static str, Vec<SwitchEntry>)> {
    let mut out: Vec<(&'static str, Vec<SwitchEntry>)> = Vec::new();
    for s in switches().iter() {
        match out.iter_mut().find(|(g, _)| *g == s.group) {
            Some((_, v)) => v.push(*s),
            None => out.push((s.group, vec![*s])),
        }
    }
    out
}

pub fn set(key: &str, on: bool) -> bool {
    let found = switches().iter().find(|s| s.key == key).copied();
    let Some(s) = found else {
        return false;
    };
    if s.get() != on {
        s.set(on);
        tracing::info!("mod settings: {key} = {}", if on { "on" } else { "off" });
        wake_saver();
    }
    true
}

/// The settings file, `mods.ini`.
pub fn file() -> PathBuf {
    let chosen = std::env::var_os("BBC_MODS_INI").filter(|path| !path.is_empty());
    chosen.map_or_else(|| folders::root().join("mods.ini"), PathBuf::from)
}

fn entries(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let lines = text.lines().filter(|line| !line.trim_start().starts_with([';', '#']));
    lines.filter_map(|line| line.split_once('=')).map(|(key, value)| (key.trim(), value.trim()))
}

fn saved_raw_value(key: &str) -> Option<String> {
    let text = text_file::read(&file()).ok()??;
    entries(&text).find(|(k, _)| *k == key).map(|(_, value)| value.to_owned())
}

/// The new file. Values of mods that are not loaded are taken over from the `saved` one.
fn text(saved: &str) -> String {
    let mut out = String::from("; Mod Settings (pause menu > Mod Settings). Switches: 1 = on, 0 = off.\n");
    let mut known = Vec::new();
    for (group, switches, _, sliders) in tabs() {
        let switches = switches.iter().map(|s| (s.key, i32::from(s.get())));
        let values: Vec<_> = switches.chain(sliders.iter().map(|s| (s.key, s.get()))).collect();
        if !values.is_empty() {
            out.push_str(&format!("\n; {group}\n"));
        }
        for (key, value) in values {
            out.push_str(&format!("{key} = {value}\n"));
            known.push(key);
        }
    }
    let others: Vec<_> = entries(saved).filter(|(key, _)| !known.contains(key)).collect();
    if !others.is_empty() {
        out.push_str("\n; Mods that are not loaded\n");
    }
    for (key, value) in others {
        out.push_str(&format!("{key} = {value}\n"));
    }
    out
}

fn saved_value(key: &str) -> Option<bool> {
    let v = saved_raw_value(key)?;
    Some(v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"))
}

fn parse_slider_value(raw: &str, entry: SliderEntry) -> i32 {
    let raw = raw.trim();
    if let Some(legacy_on) = entry.legacy_on {
        if raw == "1" || raw.eq_ignore_ascii_case("on") || raw.eq_ignore_ascii_case("true") {
            return entry.normalize(legacy_on);
        }
        if raw == "0" || raw.eq_ignore_ascii_case("off") || raw.eq_ignore_ascii_case("false") {
            return entry.normalize(entry.min);
        }
    }
    raw.parse::<i32>().map(|v| entry.normalize(v)).unwrap_or_else(|_| entry.normalize(entry.get()))
}

struct Saver {
    dirty: Mutex<bool>,
    wake: Condvar,
}

static SAVER: OnceLock<&'static Saver> = OnceLock::new();

fn start_saver() {
    SAVER.get_or_init(|| {
        let saver: &'static Saver = Box::leak(Box::new(Saver { dirty: Mutex::new(false), wake: Condvar::new() }));
        let _ = std::thread::Builder::new().name("bbc-mods-save".into()).spawn(move || {
            loop {
                let mut dirty = saver.dirty.lock().unwrap_or_else(|e| e.into_inner());
                while !*dirty {
                    dirty = saver.wake.wait(dirty).unwrap_or_else(|e| e.into_inner());
                }
                *dirty = false;
                drop(dirty);
                std::thread::sleep(std::time::Duration::from_millis(300));
                let path = file();
                let saved = text_file::read(&path).map(Option::unwrap_or_default);
                if let Err(e) = saved.and_then(|saved| std::fs::write(&path, text(&saved))) {
                    tracing::warn!("{} not saved: {e}", path.display());
                }
            }
        });
        saver
    });
}

fn wake_saver() {
    if let Some(saver) = SAVER.get() {
        if let Ok(mut d) = saver.dirty.try_lock() {
            *d = true;
            saver.wake.notify_one();
        } else {
            let _ = std::thread::Builder::new().name("bbc-mods-mark".into()).spawn(|| {
                if let Some(s) = SAVER.get() {
                    *s.dirty.lock().unwrap_or_else(|e| e.into_inner()) = true;
                    s.wake.notify_one();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_roundtrips_steps_and_maps_legacy_bool_settings() {
        fn get() -> i32 {
            100
        }
        fn set(_: i32) {}
        let entry = SliderEntry {
            group: "Test",
            key: "test.jiggle",
            label: "Jiggle",
            help: "",
            min: 0,
            max: 200,
            step: 5,
            suffix: "%",
            legacy_on: Some(100),
            kind: SliderKind::Rust { get, set },
        };
        assert_eq!(entry.max_steps(), 40);
        for index in 0..=40 {
            assert_eq!(entry.value_at(index), index as i32 * 5);
            assert_eq!(entry.index_of(entry.value_at(index)), index);
        }
        assert_eq!(entry.normalize(i32::MIN), 0);
        assert_eq!(entry.normalize(i32::MAX), 200);
        assert_eq!(entry.index_of(100), 20);
        assert_eq!(entry.value_at(20), 100);
        assert_eq!(entry.index_of(57), 11);
        assert_eq!(entry.value_at(999), 200);
        assert_eq!(parse_slider_value("1", entry), 100);
        assert_eq!(parse_slider_value("on", entry), 100);
        assert_eq!(parse_slider_value("true", entry), 100);
        assert_eq!(parse_slider_value("0", entry), 0);
        assert_eq!(parse_slider_value("off", entry), 0);
        assert_eq!(parse_slider_value("150", entry), 150);
        assert_eq!(parse_slider_value("157", entry), 155);
    }

    #[test]
    fn values_of_mods_that_are_not_loaded_survive() {
        let new = text("; old\nchainsaw.enabled = 0\n# off = 1\nradio.volume=80\n");
        assert_eq!(
            entries(&new).filter(|(k, _)| k.contains('.')).collect::<Vec<_>>(),
            [("chainsaw.enabled", "0"), ("radio.volume", "80")]
        );
        assert_eq!(text(&new), new);
    }
}
