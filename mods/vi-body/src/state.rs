use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use bbc_runtime::folders;
use body_core::{
    BodyGender, BodyPreset, BodyStore, CharacterAssignments, CharacterSlot, FacePreset, GarmentRefitConfig, LivePreviewPayload,
    ObodyConfig,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcOverride {
    Preset(String),
    ForceVanilla,
}

#[derive(Clone, Debug)]
struct ObodyLivePreview {
    key: (usize, u32),
    preset: Option<BodyPreset>,
    slug: String,
}

struct RuntimeState {
    store: BodyStore,
    presets: BTreeMap<String, BodyPreset>,
    face_presets: BTreeMap<String, FacePreset>,
    assignments: CharacterAssignments,
    garment_refit: GarmentRefitConfig,
    obody_config: ObodyConfig,
    live_preview: Option<LivePreviewPayload>,
    ingame_draft: Option<(CharacterSlot, BodyPreset)>,
    obody_preview: Option<ObodyLivePreview>,
    npc_overrides: HashMap<(usize, u32), NpcOverride>,
    last_fingerprint: u64,
}

static STATE: OnceLock<Mutex<RuntimeState>> = OnceLock::new();
static GENERATION: AtomicU64 = AtomicU64::new(1);
static ENABLED: AtomicBool = AtomicBool::new(true);
static APPLY_TO_NPCS: AtomicBool = AtomicBool::new(true);
static JASON_BODY_ENABLED: AtomicBool = AtomicBool::new(true);

fn default_body_root() -> PathBuf {
    if let Ok(p) = std::env::var("VI_BODY_STUDIO_DIR") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    folders::data("body_studio")
}

pub fn store_root() -> PathBuf {
    if let Some(m) = STATE.get() {
        if let Ok(st) = m.lock() {
            return st.store.root().to_path_buf();
        }
    }
    default_body_root()
}

pub fn init() -> PathBuf {
    let root = default_body_root();
    let store = BodyStore::new(root.clone());
    if let Err(e) = store.ensure_initialized() {
        tracing::warn!("vi_body: store init warning: {e}");
    }
    let presets = store.load_all_presets();
    let face_presets = store.load_all_face_presets();
    let assignments = store.load_assignments();
    let garment_refit = store.load_garment_refit();
    let obody_config = store.load_obody_config();
    let live_preview = store.load_live_preview();
    let fp = store.fingerprint();

    ENABLED.store(assignments.enabled, Ordering::Release);
    APPLY_TO_NPCS.store(assignments.apply_to_npcs, Ordering::Release);

    let _ = STATE.set(Mutex::new(RuntimeState {
        store,
        presets,
        face_presets,
        assignments,
        garment_refit,
        obody_config,
        live_preview,
        ingame_draft: None,
        obody_preview: None,
        npc_overrides: HashMap::new(),
        last_fingerprint: fp,
    }));
    bump_generation();
    root
}

#[inline]
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

#[inline]
pub fn bump_generation() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
}

#[inline]
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Acquire)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Release);
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        st.assignments.enabled = on;
        let _ = st.store.save_assignments(&st.assignments);
        st.last_fingerprint = st.store.fingerprint();
    }
    bump_generation();
}

#[inline]
pub fn apply_to_npcs() -> bool {
    APPLY_TO_NPCS.load(Ordering::Acquire)
}

pub fn set_apply_to_npcs(on: bool) {
    APPLY_TO_NPCS.store(on, Ordering::Release);
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        st.assignments.apply_to_npcs = on;
        let _ = st.store.save_assignments(&st.assignments);
        st.last_fingerprint = st.store.fingerprint();
    }
    bump_generation();
}

pub fn jason_body_enabled() -> bool {
    JASON_BODY_ENABLED.load(Ordering::Acquire)
}

pub fn set_jason_body_enabled(on: bool) {
    if JASON_BODY_ENABLED.swap(on, Ordering::AcqRel) != on {
        bump_generation();
    }
}

pub fn poll_hot_reload() -> bool {
    let Some(m) = STATE.get() else { return false };
    let Ok(mut st) = m.try_lock() else { return false };
    let fp = st.store.fingerprint();
    if fp == st.last_fingerprint {
        return false;
    }
    st.last_fingerprint = fp;
    st.presets = st.store.load_all_presets();
    st.face_presets = st.store.load_all_face_presets();
    st.assignments = st.store.load_assignments();
    st.garment_refit = st.store.load_garment_refit();
    st.obody_config = st.store.load_obody_config();
    st.live_preview = st.store.load_live_preview();
    ENABLED.store(st.assignments.enabled, Ordering::Release);
    APPLY_TO_NPCS.store(st.assignments.apply_to_npcs, Ordering::Release);
    bump_generation();
    tracing::info!(
        "vi_body: hot-reloaded {} body presets, {} face presets (live_preview={})",
        st.presets.len(),
        st.face_presets.len(),
        st.live_preview.is_some()
    );
    true
}

pub fn garment_refit() -> GarmentRefitConfig {
    let Some(m) = STATE.get() else {
        return GarmentRefitConfig::default();
    };
    m.lock().map(|st| st.garment_refit.clone()).unwrap_or_default()
}

fn merge_slot_preset(st: &RuntimeState, slot: CharacterSlot, is_male: bool) -> Option<BodyPreset> {
    let body_slug = st.assignments.preset_for(slot);
    let body = (!body_slug.is_empty())
        .then(|| st.presets.get(body_slug).filter(|p| p.is_compatible_with_gender(is_male)).cloned())
        .flatten();
    let face_slug = st.assignments.face_preset_for(slot);
    let face = (!face_slug.is_empty())
        .then(|| st.face_presets.get(face_slug).filter(|f| f.is_compatible_with_gender(is_male)))
        .flatten();

    match (body, face) {
        (Some(mut b), Some(f)) => {
            b.apply_face_from(f);
            Some(b)
        }
        (Some(b), None) => Some(b),
        (None, Some(f)) => {
            let mut b = BodyPreset::stock("Vanilla Stock", if is_male { BodyGender::Male } else { BodyGender::Female });
            b.apply_face_from(f);
            Some(b)
        }
        (None, None) => None,
    }
}

pub fn effective_preset(slot: CharacterSlot) -> Option<BodyPreset> {
    if !is_enabled() {
        return None;
    }
    let st = STATE.get()?.lock().unwrap_or_else(|e| e.into_inner());
    resolve_slot_preset(&st, slot)
}

pub fn render_preset(slot: CharacterSlot) -> Option<BodyPreset> {
    if !is_enabled() {
        return None;
    }
    let st = STATE.get()?.lock().unwrap_or_else(|e| e.into_inner());
    render_slot_preset(&st, slot, jason_body_enabled())
}

fn render_slot_preset(st: &RuntimeState, slot: CharacterSlot, jason_enabled: bool) -> Option<BodyPreset> {
    let mut preset = resolve_slot_preset(st, slot)?;
    if slot == CharacterSlot::Jason && !jason_enabled {
        preset.clear_body_to_stock();
    }
    (!preset.is_vanilla_passthrough()).then_some(preset)
}

fn resolve_slot_preset(st: &RuntimeState, slot: CharacterSlot) -> Option<BodyPreset> {
    if let Some((draft_slot, ref p)) = st.ingame_draft {
        if draft_slot == slot && p.is_compatible_with(slot) {
            return Some(p.clone());
        }
    }
    if let Some(ref lp) = st.live_preview {
        if lp.active && lp.target == slot && lp.preset.is_compatible_with(slot) {
            return Some(lp.preset.clone());
        }
    }
    merge_slot_preset(st, slot, slot.is_male())
}

pub fn preset_list_for_slot(slot: CharacterSlot) -> Vec<(String, String)> {
    let mut out = vec![(String::new(), "Vanilla Stock (Off)".to_owned())];
    if let Some(m) = STATE.get() {
        let st = m.lock().unwrap_or_else(|e| e.into_inner());
        for (slug, p) in &st.presets {
            if p.is_compatible_with(slot) {
                out.push((slug.clone(), p.name.clone()));
            }
        }
    }
    out
}

pub fn assigned_slug(slot: CharacterSlot) -> String {
    STATE
        .get()
        .map(|m| {
            let st = m.lock().unwrap_or_else(|e| e.into_inner());
            st.assignments.preset_for(slot).to_owned()
        })
        .unwrap_or_default()
}

pub fn load_preset_by_slug(slug: &str) -> Option<BodyPreset> {
    let m = STATE.get()?;
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    st.presets.get(slug).cloned()
}

pub fn assign_preset_slug(slot: CharacterSlot, slug: String) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        if !slug.is_empty() {
            if let Some(p) = st.presets.get(&slug) {
                if !p.is_compatible_with(slot) {
                    tracing::warn!(
                        "vi_body [blocked]: refused incompatible preset {slug:?} ({:?}) for {}",
                        p.gender,
                        slot.display_name()
                    );
                    return;
                }
            }
        }
        st.assignments.set_preset(slot, slug.clone());
        if let Err(e) = st.store.save_assignments(&st.assignments) {
            tracing::warn!("vi_body: failed to save assignments.json: {e}");
        } else {
            tracing::info!("vi_body [saved]: slot={} preset_slug={slug:?}", slot.display_name());
        }
        st.last_fingerprint = st.store.fingerprint();
    }
    bump_generation();
}

pub fn clear_ingame_draft_for(slot: CharacterSlot) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        if st.ingame_draft.as_ref().is_some_and(|(s, _)| *s == slot) {
            st.ingame_draft = None;
        }
    }
    bump_generation();
}

pub fn set_ingame_draft(draft: Option<(CharacterSlot, BodyPreset)>) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        st.ingame_draft = draft;
    }
    bump_generation();
}

pub fn get_ingame_draft() -> Option<(CharacterSlot, BodyPreset)> {
    STATE.get().and_then(|m| {
        let st = m.lock().unwrap_or_else(|e| e.into_inner());
        st.ingame_draft.clone()
    })
}

pub fn is_starter_slug(slug: &str) -> bool {
    if slug.is_empty() {
        return true;
    }
    body_core::builtin_starter_presets().iter().any(|(s, _)| s == slug)
}

pub fn save_and_assign_preset(slot: CharacterSlot, preset: &BodyPreset) -> Result<String, String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    let mut to_save = preset.clone();
    to_save.gender = if slot.is_male() { body_core::BodyGender::Male } else { body_core::BodyGender::Female };
    let slug = body_core::slugify(&to_save.name);
    commit_preset(&mut st, PresetFile::Body(Some(&to_save)), None, &slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok(slug)
}

pub fn sanitize_preset_name(raw: &str) -> String {
    let cleaned: String = raw.chars().filter(|&c| !c.is_control() && !matches!(c, '<' | '>' | '~' | '\0')).collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(32).collect()
}

fn available_name(base: &str, old: Option<&str>, taken: impl Fn(&str) -> bool) -> Result<(String, String), String> {
    for n in 1..=999 {
        let name = if n == 1 { base.to_owned() } else { format!("{base} {n}") };
        let key = body_core::slugify(&name);
        if !key.is_empty() && (Some(key.as_str()) == old || !taken(&key)) {
            return Ok((name, key));
        }
    }
    Err("All numbered names are taken. Choose a different preset name.".to_owned())
}

enum PresetFile<'a> {
    Body(Option<&'a BodyPreset>),
    Face(Option<&'a FacePreset>),
}

fn commit_preset(
    st: &mut RuntimeState,
    file: PresetFile<'_>,
    old: Option<&str>,
    new: &str,
    slot: Option<CharacterSlot>,
    model: Option<u64>,
) -> Result<(), String> {
    let face = matches!(file, PresetFile::Face(_));
    let replace = old.filter(|s| *s != new);
    let mut assignments = st.assignments.clone();
    let mut config = st.obody_config.clone();
    let mut write_config = false;
    let mut write_assignments = false;
    if let Some(from) = old {
        let exists = if face { st.face_presets.contains_key(from) } else { st.presets.contains_key(from) };
        if !exists {
            return Err(format!("Preset {from:?} no longer exists"));
        }
    }
    if let Some(from) = replace {
        for target in CharacterSlot::ALL {
            if face && assignments.face_preset_for(target) == from {
                assignments.set_face_preset(target, new.to_owned());
                write_assignments = true;
            } else if !face && assignments.preset_for(target) == from {
                assignments.set_preset(target, new.to_owned());
                write_assignments = true;
            }
        }
        if !face {
            config.npc_model_assignments.retain(|_, slug| {
                if slug != from {
                    return true;
                }
                write_config = true;
                if new.is_empty() {
                    return false;
                }
                *slug = new.to_owned();
                true
            });
            config.auto_distribute_blacklist.retain_mut(|slug| {
                if !slug.eq_ignore_ascii_case(from) {
                    return true;
                }
                write_config = true;
                if new.is_empty() {
                    return false;
                }
                *slug = new.to_owned();
                true
            });
        }
    }
    if let Some(slot) = slot {
        if face {
            assignments.set_face_preset(slot, new.to_owned());
        } else {
            assignments.set_preset(slot, new.to_owned());
        }
        write_assignments = true;
    }
    if let Some(model) = model {
        if model == 0 {
            return Err("No persistent model key for this target".into());
        }
        config.set_preset_for_model(model, Some(new.to_owned()));
        write_config = true;
    }
    let remove = |key: &str| -> Result<(), String> {
        if face {
            st.store.delete_face_preset(key)?;
        } else {
            st.store.delete_preset(key)?;
        }
        Ok(())
    };
    match file {
        PresetFile::Body(Some(p)) => {
            st.store.save_preset(new, p)?;
        }
        PresetFile::Face(Some(p)) => {
            st.store.save_face_preset(new, p)?;
        }
        _ => debug_assert!(new.is_empty()),
    }
    let mut config_saved = false;
    let mut assignments_saved = false;
    let commit = (|| -> Result<(), String> {
        if write_config {
            st.store.save_obody_config(&config)?;
            config_saved = true;
        }
        if write_assignments {
            st.store.save_assignments(&assignments)?;
            assignments_saved = true;
        }
        if let Some(from) = replace {
            remove(from)?;
        }
        Ok(())
    })();
    if let Err(error) = commit {
        let mut failures = Vec::new();
        if assignments_saved {
            if let Err(e) = st.store.save_assignments(&st.assignments) {
                failures.push(e);
            }
        }
        if config_saved {
            if let Err(e) = st.store.save_obody_config(&st.obody_config) {
                failures.push(e);
            }
        }
        if !new.is_empty() && failures.is_empty() {
            let cleanup = match file {
                PresetFile::Body(_) if st.presets.contains_key(new) => st.store.save_preset(new, &st.presets[new]).map(|_| ()),
                PresetFile::Face(_) if st.face_presets.contains_key(new) => {
                    st.store.save_face_preset(new, &st.face_presets[new]).map(|_| ())
                }
                _ => remove(new),
            };
            if let Err(e) = cleanup {
                failures.push(e);
            }
        }
        return if failures.is_empty() {
            Err(error)
        } else {
            Err(format!("{error}. Rollback incomplete: {}", failures.join(", ")))
        };
    }

    st.assignments = assignments;
    st.obody_config = config;
    if let Some(from) = replace {
        if face {
            st.face_presets.remove(from);
        } else {
            st.presets.remove(from);
            st.npc_overrides.retain(|_, ov| {
                if let NpcOverride::Preset(slug) = ov {
                    if slug == from {
                        if new.is_empty() {
                            return false;
                        }
                        *slug = new.to_owned();
                    }
                }
                true
            });
            if st.obody_preview.as_ref().is_some_and(|p| p.slug == from) {
                st.obody_preview = None;
            }
        }
    }
    match file {
        PresetFile::Body(Some(p)) => {
            st.presets.insert(new.to_owned(), p.clone());
        }
        PresetFile::Face(Some(p)) => {
            st.face_presets.insert(new.to_owned(), p.clone());
        }
        _ => {}
    }
    st.last_fingerprint = st.store.fingerprint();
    Ok(())
}

pub fn save_named_new_preset_and_assign(
    slot: CharacterSlot,
    requested_name: &str,
    preset: &BodyPreset,
) -> Result<(String, String), String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());

    let clean = sanitize_preset_name(requested_name);
    let base_name = if clean.is_empty() || body_core::slugify(&clean).is_empty() {
        let prefix = format!("{} Preset", slot.display_name());
        let mut fallback = format!("{prefix} 1");
        for n in 1..=999u32 {
            let cand = format!("{prefix} {n}");
            let cand_slug = body_core::slugify(&cand);
            if !st.presets.contains_key(&cand_slug) && !is_starter_slug(&cand_slug) {
                fallback = cand;
                break;
            }
        }
        fallback
    } else {
        clean
    };

    let (new_name, slug) = available_name(&base_name, None, |key| is_starter_slug(key) || st.presets.contains_key(key))?;
    let mut to_save = preset.clone();
    to_save.name = new_name.clone();
    to_save.author = "Custom (In-Game)".to_owned();
    to_save.gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
    if to_save.description.trim().is_empty() || to_save.description.starts_with("Neutral baseline") {
        to_save.description = format!("Custom body preset created in-game for {}.", slot.display_name());
    }
    commit_preset(&mut st, PresetFile::Body(Some(&to_save)), None, &slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok((slug, new_name))
}

pub fn save_new_preset_and_assign(slot: CharacterSlot, preset: &BodyPreset) -> Result<(String, String), String> {
    save_named_new_preset_and_assign(slot, "", preset)
}

pub fn save_named_new_preset_for_target(
    story_slot: Option<CharacterSlot>,
    model_key: u64,
    target_label: &str,
    requested_name: &str,
    preset: &BodyPreset,
) -> Result<(String, String), String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());

    let clean = sanitize_preset_name(requested_name);
    let base_name = if clean.is_empty() || body_core::slugify(&clean).is_empty() {
        let raw_prefix = story_slot.map(|s| s.display_name().to_owned()).unwrap_or_else(|| target_label.replace(" (You)", ""));
        let prefix_clean = sanitize_preset_name(&raw_prefix);
        let prefix = if prefix_clean.is_empty() { "OBody Preset".to_owned() } else { format!("{prefix_clean} Preset") };
        let mut fallback = format!("{prefix} 1");
        for n in 1..=999u32 {
            let cand = format!("{prefix} {n}");
            let cand_slug = body_core::slugify(&cand);
            if !st.presets.contains_key(&cand_slug) && !is_starter_slug(&cand_slug) {
                fallback = cand;
                break;
            }
        }
        fallback
    } else {
        clean
    };

    let (new_name, slug) = available_name(&base_name, None, |key| is_starter_slug(key) || st.presets.contains_key(key))?;
    let is_male = story_slot.is_some_and(|s| s.is_male());
    let mut to_save = preset.clone();
    to_save.name = new_name.clone();
    to_save.author = "Custom (OBody)".to_owned();
    to_save.gender = if is_male { BodyGender::Male } else { BodyGender::Female };
    if to_save.description.trim().is_empty() || to_save.description.starts_with("Neutral baseline") {
        to_save.description = format!("Custom body preset saved in-game via VI OBody for {target_label}.");
    }

    commit_preset(&mut st, PresetFile::Body(Some(&to_save)), None, &slug, story_slot, story_slot.is_none().then_some(model_key))?;
    if let Some(slot) = story_slot {
        if st.ingame_draft.as_ref().is_some_and(|(s, _)| *s == slot) {
            st.ingame_draft = None;
        }
    }
    drop(st);
    bump_generation();
    Ok((slug, new_name))
}

pub fn rename_custom_preset(
    old_slug: &str,
    requested_name: &str,
    slot: CharacterSlot,
    updated_preset: Option<&BodyPreset>,
) -> Result<(String, String), String> {
    if old_slug.is_empty() || is_starter_slug(old_slug) {
        return Err("built-in starter presets cannot be renamed".to_owned());
    }
    let clean = sanitize_preset_name(requested_name);
    if clean.is_empty() || body_core::slugify(&clean).is_empty() {
        return Err("preset name cannot be empty".to_owned());
    }
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    let mut preset = updated_preset
        .cloned()
        .or_else(|| st.presets.get(old_slug).cloned())
        .ok_or_else(|| format!("preset {old_slug:?} not found"))?;

    let (new_name, new_slug) =
        available_name(&clean, Some(old_slug), |key| is_starter_slug(key) || st.presets.contains_key(key))?;
    preset.name = new_name.clone();
    preset.gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
    commit_preset(&mut st, PresetFile::Body(Some(&preset)), Some(old_slug), &new_slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok((new_slug, new_name))
}

pub fn delete_custom_preset(slug: &str) -> Result<bool, String> {
    if slug.is_empty() || is_starter_slug(slug) {
        return Ok(false);
    }
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    if !st.presets.contains_key(slug) {
        return Ok(false);
    }
    commit_preset(&mut st, PresetFile::Body(None), Some(slug), "", None, None)?;
    drop(st);
    bump_generation();
    Ok(true)
}

pub fn face_preset_list_for_slot(slot: CharacterSlot) -> Vec<(String, String)> {
    let mut out = vec![(String::new(), "None (Keep Current)".to_owned())];
    if let Some(m) = STATE.get() {
        let st = m.lock().unwrap_or_else(|e| e.into_inner());
        for (slug, fp) in &st.face_presets {
            if fp.is_compatible_with(slot) {
                out.push((slug.clone(), fp.name.clone()));
            }
        }
    }
    out
}

pub fn assigned_face_slug(slot: CharacterSlot) -> String {
    STATE
        .get()
        .map(|m| {
            let st = m.lock().unwrap_or_else(|e| e.into_inner());
            st.assignments.face_preset_for(slot).to_owned()
        })
        .unwrap_or_default()
}

pub fn assigned_face_grooming(slot: CharacterSlot) -> BTreeMap<String, String> {
    let Some(m) = STATE.get() else {
        return BTreeMap::new();
    };
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    let slug = st.assignments.face_preset_for(slot);
    if slug.is_empty() {
        return BTreeMap::new();
    }
    let Some(fp) = st.face_presets.get(slug) else {
        return BTreeMap::new();
    };
    if !fp.is_compatible_with_gender(slot.is_male()) {
        return BTreeMap::new();
    }
    fp.grooming.clone()
}

pub fn assigned_face_char_mix(slot: CharacterSlot) -> (Option<String>, Option<String>, Option<String>) {
    let Some(m) = STATE.get() else {
        return (None, None, None);
    };
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    let slug = st.assignments.face_preset_for(slot);
    if slug.is_empty() {
        return (None, None, None);
    }
    let Some(fp) = st.face_presets.get(slug) else {
        return (None, None, None);
    };
    if !fp.is_compatible_with_gender(slot.is_male()) {
        return (None, None, None);
    }
    (fp.char_face_key.clone(), fp.char_hair_key.clone(), fp.char_body_key.clone())
}

pub fn assigned_face_skin_tone(slot: CharacterSlot) -> Option<(u32, u32)> {
    let parse_hex = |s: &str| -> Option<u32> {
        let t = s.trim();
        let hex = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
        u32::from_str_radix(hex, 16).ok()
    };
    let m = STATE.get()?;
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    let slug = st.assignments.face_preset_for(slot);
    if slug.is_empty() {
        return None;
    }
    let fp = st.face_presets.get(slug)?;
    if !fp.is_compatible_with_gender(slot.is_male()) {
        return None;
    }
    for (k, v) in &fp.grooming {
        if parse_hex(k) == Some(crate::body_details::SLOT_SKINTONE) {
            let mut parts = v.split(':');
            let item = parts.next().and_then(parse_hex)?;
            if item == 0 {
                return None;
            }
            let var = parts.next().and_then(parse_hex).filter(|&x| x != 0).unwrap_or(0x44E2_1C90);
            return Some((item, var));
        }
    }
    None
}

pub fn load_face_preset_by_slug(slug: &str) -> Option<FacePreset> {
    if slug.is_empty() {
        return None;
    }
    let m = STATE.get()?;
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    st.face_presets.get(slug).cloned()
}

pub fn assign_face_preset_slug(slot: CharacterSlot, slug: String) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        if !slug.is_empty() {
            if let Some(fp) = st.face_presets.get(&slug) {
                if !fp.is_compatible_with(slot) {
                    tracing::warn!(
                        "vi_body [blocked]: refused incompatible face preset {slug:?} ({:?}) for {}",
                        fp.gender,
                        slot.display_name()
                    );
                    return;
                }
            }
        }
        st.assignments.set_face_preset(slot, slug.clone());
        if let Err(e) = st.store.save_assignments(&st.assignments) {
            tracing::warn!("vi_body: failed to save assignments.json: {e}");
        } else {
            tracing::info!("vi_body [saved]: slot={} face_preset_slug={slug:?}", slot.display_name());
        }
        st.last_fingerprint = st.store.fingerprint();
    }
    bump_generation();
}

pub fn save_and_assign_face_preset(slot: CharacterSlot, face: &FacePreset) -> Result<String, String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    let mut to_save = face.clone();
    to_save.gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
    let slug = body_core::slugify(&to_save.name);
    commit_preset(&mut st, PresetFile::Face(Some(&to_save)), None, &slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok(slug)
}

pub fn save_named_new_face_preset_and_assign(
    slot: CharacterSlot,
    requested_name: &str,
    face: &FacePreset,
) -> Result<(String, String), String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());

    let clean = sanitize_preset_name(requested_name);
    let base_name = if clean.is_empty() || body_core::slugify(&clean).is_empty() {
        let prefix = format!("{} Face", slot.display_name());
        let mut fallback = format!("{prefix} 1");
        for n in 1..=999u32 {
            let cand = format!("{prefix} {n}");
            let cand_slug = body_core::slugify(&cand);
            if !st.face_presets.contains_key(&cand_slug) {
                fallback = cand;
                break;
            }
        }
        fallback
    } else {
        clean
    };

    let (new_name, slug) = available_name(&base_name, None, |key| st.face_presets.contains_key(key))?;
    let mut to_save = face.clone();
    to_save.name = new_name.clone();
    to_save.author = "Custom (In-Game)".to_owned();
    to_save.gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
    if to_save.description.trim().is_empty() {
        to_save.description = format!("Custom face preset created in-game for {}.", slot.display_name());
    }
    commit_preset(&mut st, PresetFile::Face(Some(&to_save)), None, &slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok((slug, new_name))
}

pub fn rename_face_preset(
    old_slug: &str,
    requested_name: &str,
    slot: CharacterSlot,
    updated_face: Option<&FacePreset>,
) -> Result<(String, String), String> {
    if old_slug.is_empty() {
        return Err("no face preset selected".to_owned());
    }
    let clean = sanitize_preset_name(requested_name);
    if clean.is_empty() || body_core::slugify(&clean).is_empty() {
        return Err("face preset name cannot be empty".to_owned());
    }
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    let mut face = updated_face
        .cloned()
        .or_else(|| st.face_presets.get(old_slug).cloned())
        .ok_or_else(|| format!("face preset {old_slug:?} not found"))?;

    let (new_name, new_slug) = available_name(&clean, Some(old_slug), |key| st.face_presets.contains_key(key))?;
    face.name = new_name.clone();
    face.gender = if slot.is_male() { BodyGender::Male } else { BodyGender::Female };
    commit_preset(&mut st, PresetFile::Face(Some(&face)), Some(old_slug), &new_slug, Some(slot), None)?;
    drop(st);
    bump_generation();
    Ok((new_slug, new_name))
}

pub fn delete_face_preset(slug: &str) -> Result<bool, String> {
    if slug.is_empty() {
        return Ok(false);
    }
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    if !st.face_presets.contains_key(slug) {
        return Ok(false);
    }
    commit_preset(&mut st, PresetFile::Face(None), Some(slug), "", None, None)?;
    drop(st);
    bump_generation();
    Ok(true)
}

pub fn obody_config() -> ObodyConfig {
    let Some(m) = STATE.get() else {
        return ObodyConfig::default();
    };
    m.lock().map(|st| st.obody_config.clone()).unwrap_or_default()
}

pub fn update_obody_config(mut f: impl FnMut(&mut ObodyConfig)) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut st.obody_config);
        if let Err(e) = st.store.save_obody_config(&st.obody_config) {
            tracing::warn!("vi_body: failed to save obody.json: {e}");
        }
        st.last_fingerprint = st.store.fingerprint();
    }
    bump_generation();
}

pub fn female_preset_list() -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(m) = STATE.get() {
        let st = m.lock().unwrap_or_else(|e| e.into_inner());
        for (slug, p) in &st.presets {
            if p.is_compatible_with_gender(false) {
                out.push((slug.clone(), p.name.clone()));
            }
        }
    }
    out
}

pub fn pick_auto_distribute_slug(
    handle: u32,
    model_key: u64,
    presets: &BTreeMap<String, BodyPreset>,
    blacklist: &[String],
) -> Option<String> {
    let eligible: Vec<&String> = presets
        .iter()
        .filter(|(slug, p)| {
            p.is_compatible_with_gender(false)
                && !p.is_vanilla_passthrough()
                && !blacklist.iter().any(|b| b.eq_ignore_ascii_case(slug))
        })
        .map(|(slug, _)| slug)
        .collect();
    if eligible.is_empty() {
        return None;
    }
    let mut z = model_key ^ ((handle as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    let idx = (z as usize) % eligible.len();
    Some(eligible[idx].clone())
}

pub fn clear_obody_preview() {
    let changed = if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        st.obody_preview.take().is_some()
    } else {
        false
    };
    if changed {
        bump_generation();
    }
}

pub fn set_npc_instance_override(key: (usize, u32), slug: Option<String>) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        match slug {
            Some(s) if !s.is_empty() => {
                st.npc_overrides.insert(key, NpcOverride::Preset(s));
            }
            _ => {
                st.npc_overrides.insert(key, NpcOverride::ForceVanilla);
            }
        }
    }
    bump_generation();
}

pub fn restore_npc_instance_override(key: (usize, u32), prev: Option<NpcOverride>) {
    if let Some(m) = STATE.get() {
        let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
        match prev {
            Some(v) => {
                st.npc_overrides.insert(key, v);
            }
            None => {
                st.npc_overrides.remove(&key);
            }
        }
    }
    bump_generation();
}

pub fn retain_live_npc_overrides(live_keys: &[(usize, u32)]) {
    if let Some(m) = STATE.get() {
        if let Ok(mut st) = m.try_lock() {
            if !st.npc_overrides.is_empty() {
                st.npc_overrides.retain(|k, _| live_keys.contains(k));
            }
        }
    }
}

pub fn save_preset_for_target(story_slot: Option<CharacterSlot>, model_key: u64, slug: Option<String>) -> Result<(), String> {
    let m = STATE.get().ok_or_else(|| "state not initialized".to_owned())?;
    let mut st = m.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(key) = slug.as_deref().filter(|key| !key.is_empty()) {
        let preset = st.presets.get(key).ok_or_else(|| "Preset no longer available".to_owned())?;
        if !preset.is_compatible_with_gender(story_slot.is_some_and(|s| s.is_male())) {
            return Err("Preset incompatible with this character".into());
        }
    }
    if let Some(slot) = story_slot {
        let mut assignments = st.assignments.clone();
        assignments.set_preset(slot, slug.unwrap_or_default());
        st.store.save_assignments(&assignments)?;
        st.assignments = assignments;
        if st.ingame_draft.as_ref().is_some_and(|(s, _)| *s == slot) {
            st.ingame_draft = None;
        }
    } else {
        if model_key == 0 {
            return Err("No persistent model key for this target".into());
        }
        let mut config = st.obody_config.clone();
        config.set_preset_for_model(model_key, slug);
        st.store.save_obody_config(&config)?;
        st.obody_config = config;
    }
    st.last_fingerprint = st.store.fingerprint();
    drop(st);
    bump_generation();
    Ok(())
}

pub fn active_slug_for_ped(
    ped: usize,
    handle: u32,
    model_key: u64,
    is_male: bool,
    is_player: bool,
    story_slot: Option<CharacterSlot>,
) -> String {
    let Some(m) = STATE.get() else {
        return String::new();
    };
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    let key = (ped, handle);
    if let Some(ref pv) = st.obody_preview {
        if pv.key == key {
            return pv.slug.clone();
        }
    }
    if let Some(ov) = st.npc_overrides.get(&key).filter(|_| !is_player || story_slot.is_none()) {
        return match ov {
            NpcOverride::Preset(s) => s.clone(),
            NpcOverride::ForceVanilla => String::new(),
        };
    }
    if let Some(slot) = story_slot {
        let s = st.assignments.preset_for(slot);
        if !s.is_empty() && st.presets.get(s).is_some_and(|p| p.is_compatible_with_gender(is_male)) {
            return s.to_owned();
        }
        return String::new();
    }
    if let Some(s) = st.obody_config.preset_for_model(model_key) {
        if st.presets.get(s).is_some_and(|p| p.is_compatible_with_gender(is_male)) {
            return s.to_owned();
        }
    }
    if !is_male && !is_player && story_slot.is_none() && st.obody_config.auto_distribute {
        if let Some(s) = pick_auto_distribute_slug(handle, model_key, &st.presets, &st.obody_config.auto_distribute_blacklist) {
            return s;
        }
    }
    String::new()
}

pub fn saved_slug_for_target(story_slot: Option<CharacterSlot>, model_key: u64) -> String {
    let Some(m) = STATE.get() else {
        return String::new();
    };
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(slot) = story_slot {
        return st.assignments.preset_for(slot).to_owned();
    }
    st.obody_config.preset_for_model(model_key).unwrap_or("").to_owned()
}

pub fn effective_preset_for_ped(
    ped: usize,
    handle: u32,
    model_key: u64,
    is_male: bool,
    is_player_or_preview: bool,
    story_slot: Option<CharacterSlot>,
) -> Option<BodyPreset> {
    if !is_enabled() {
        return None;
    }
    let m = STATE.get()?;
    let st = m.lock().unwrap_or_else(|e| e.into_inner());
    let key = (ped, handle);
    if story_slot == Some(CharacterSlot::Jason) && !jason_body_enabled() {
        if !is_player_or_preview && !apply_to_npcs() {
            return None;
        }
        return render_slot_preset(&st, CharacterSlot::Jason, false);
    }

    if let Some(ref pv) = st.obody_preview {
        if pv.key == key {
            return pv.preset.clone().filter(|p| p.is_compatible_with_gender(is_male) && !p.is_vanilla_passthrough());
        }
    }

    if let Some(slot) = story_slot {
        if is_player_or_preview {
            return render_slot_preset(&st, slot, true);
        }
        if let Some((draft_slot, ref p)) = st.ingame_draft {
            if draft_slot == slot && p.is_compatible_with_gender(is_male) {
                return (!p.is_vanilla_passthrough()).then(|| p.clone());
            }
        }
        if let Some(ref lp) = st.live_preview {
            if lp.active && lp.target == slot && lp.preset.is_compatible_with_gender(is_male) {
                return (!lp.preset.is_vanilla_passthrough()).then(|| lp.preset.clone());
            }
        }
    }

    if let Some(ov) = st.npc_overrides.get(&key) {
        return match ov {
            NpcOverride::Preset(slug) => {
                st.presets.get(slug).filter(|p| p.is_compatible_with_gender(is_male) && !p.is_vanilla_passthrough()).cloned()
            }
            NpcOverride::ForceVanilla => None,
        };
    }

    if !is_player_or_preview && !apply_to_npcs() {
        return None;
    }

    if let Some(slot) = story_slot {
        return merge_slot_preset(&st, slot, is_male).filter(|p| !p.is_vanilla_passthrough());
    }

    if model_key != 0 {
        if let Some(slug) = st.obody_config.preset_for_model(model_key) {
            return st.presets.get(slug).filter(|p| p.is_compatible_with_gender(is_male) && !p.is_vanilla_passthrough()).cloned();
        }
    }

    if !is_male && !is_player_or_preview && st.obody_config.auto_distribute {
        if let Some(slug) = pick_auto_distribute_slug(handle, model_key, &st.presets, &st.obody_config.auto_distribute_blacklist)
        {
            return st.presets.get(&slug).filter(|p| p.is_compatible_with_gender(false) && !p.is_vanilla_passthrough()).cloned();
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jason_can_keep_game_muscle_with_a_face_preset_and_custom_lucia() {
        use CharacterSlot::{Jason, Lucia};
        let mut st = RuntimeState {
            store: BodyStore::new(PathBuf::new()),
            presets: BTreeMap::new(),
            face_presets: BTreeMap::new(),
            assignments: CharacterAssignments::default(),
            garment_refit: GarmentRefitConfig::default(),
            obody_config: ObodyConfig::default(),
            live_preview: None,
            ingame_draft: None,
            obody_preview: None,
            npc_overrides: HashMap::new(),
            last_fingerprint: 0,
        };
        let mut lucia = BodyPreset::stock("Lucia", BodyGender::Female);
        lucia.set_morph("gcweightbelly", -0.4);
        st.presets.insert("lucia".into(), lucia.clone());
        st.assignments.set_preset(Lucia, "lucia");
        let mut face = FacePreset::stock("Jason face", BodyGender::Male);
        face.lips.fullness = 0.45;
        st.face_presets.insert("face".into(), face);
        st.assignments.set_face_preset(Jason, "face");
        let stock = render_slot_preset(&st, Jason, true).unwrap();
        assert!(!crate::morphs::has_shape_morphs(&stock, true));
        assert_eq!(stock.lips.fullness, 0.45);

        let mut jason = BodyPreset::stock("Jason", BodyGender::Male);
        jason.set_morph("gcmuscleback", 0.95);
        jason.bones.calf_bone_scale = 1.25;
        jason.normal_tier = body_core::NormalTier::Ripped;
        jason.details.chest_hair_removed = true;
        st.presets.insert("jason".into(), jason);
        st.assignments.set_preset(Jason, "jason");
        let saved = render_slot_preset(&st, Jason, true).unwrap();
        assert!(crate::morphs::has_shape_morphs(&saved, true));
        assert_eq!(render_slot_preset(&st, Jason, false), Some(stock.clone()));
        assert_eq!(render_slot_preset(&st, Lucia, false), Some(lucia));
        st.ingame_draft = Some((Jason, saved.clone()));
        assert_eq!(render_slot_preset(&st, Jason, false), Some(stock));
        assert_eq!(resolve_slot_preset(&st, Jason), Some(saved.clone()));
        st.ingame_draft = None;
        assert_eq!(render_slot_preset(&st, Jason, true), Some(saved));
        assert_eq!(st.assignments.preset_for(Jason), "jason");
    }

    #[test]
    fn rename_and_delete_update_the_real_store_and_live_links() {
        let root = std::env::temp_dir().join(format!(
            "preset-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let store = BodyStore::new(root.clone());
        store.ensure_initialized().unwrap();
        let mut st = RuntimeState {
            assignments: store.load_assignments(),
            garment_refit: store.load_garment_refit(),
            obody_config: store.load_obody_config(),
            presets: store.load_all_presets(),
            face_presets: store.load_all_face_presets(),
            last_fingerprint: store.fingerprint(),
            store,
            live_preview: None,
            ingame_draft: None,
            obody_preview: None,
            npc_overrides: HashMap::new(),
        };
        let slot = CharacterSlot::Lucia;
        let old = BodyPreset::stock("Old", BodyGender::Female);
        let new = BodyPreset::stock("New", BodyGender::Female);
        commit_preset(&mut st, PresetFile::Body(Some(&old)), None, "old", Some(slot), None).unwrap();
        st.obody_config.set_preset_for_model(44, Some("old".into()));
        st.obody_config.auto_distribute_blacklist.push("old".into());
        st.store.save_obody_config(&st.obody_config).unwrap();
        st.npc_overrides.insert((10, 20), NpcOverride::Preset("old".into()));
        st.npc_overrides.insert((30, 40), NpcOverride::ForceVanilla);

        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(root.join("presets/old.json")).unwrap();
            let result = commit_preset(&mut st, PresetFile::Body(Some(&new)), Some("old"), "new", Some(slot), None);
            drop(held);
            assert!(result.is_err(), "rename must report a blocked delete");
            assert!(st.store.load_all_presets().contains_key("old"));
            assert!(!st.store.load_all_presets().contains_key("new"));
            assert_eq!(st.store.load_assignments().preset_for(slot), "old");
            assert_eq!(st.store.load_obody_config().preset_for_model(44), Some("old"));
            assert_eq!(st.npc_overrides[&(10, 20)], NpcOverride::Preset("old".into()));
        }

        commit_preset(&mut st, PresetFile::Body(Some(&new)), Some("old"), "new", Some(slot), None).unwrap();
        assert_eq!(st.store.load_assignments().preset_for(slot), "new");
        assert_eq!(st.store.load_obody_config().preset_for_model(44), Some("new"));
        assert!(st.store.load_all_presets().contains_key("new"));
        assert!(!st.store.load_all_presets().contains_key("old"));
        assert_eq!(st.npc_overrides[&(10, 20)], NpcOverride::Preset("new".into()));
        assert!(st.obody_config.auto_distribute_blacklist.contains(&"new".into()));
        commit_preset(&mut st, PresetFile::Body(None), Some("new"), "", None, None).unwrap();
        assert_eq!(st.store.load_assignments().preset_for(slot), "");
        assert_eq!(st.store.load_obody_config().preset_for_model(44), None);
        assert!(!st.npc_overrides.contains_key(&(10, 20)));
        assert_eq!(st.npc_overrides[&(30, 40)], NpcOverride::ForceVanilla);

        let f = FacePreset::from_draft("My Face".to_owned(), slot, &new, BTreeMap::new());
        commit_preset(&mut st, PresetFile::Face(Some(&f)), None, "first", Some(slot), None).unwrap();
        commit_preset(&mut st, PresetFile::Face(Some(&f)), Some("first"), "second", Some(slot), None).unwrap();
        assert_eq!(st.store.load_assignments().face_preset_for(slot), "second");
        assert!(!st.store.load_all_face_presets().contains_key("first"));
        assert!(st.store.load_all_face_presets().contains_key("second"));
    }

    #[test]
    fn pick_auto_distribute_is_deterministic_and_respects_blacklist() {
        let mut presets = BTreeMap::new();
        let mut curvy = BodyPreset::stock("Curvy", BodyGender::Female);
        curvy.set_morph("gcbreasts", 0.7);
        let mut athletic = BodyPreset::stock("Athletic", BodyGender::Female);
        athletic.set_morph("gcmusclebelly", 0.8);
        let male = BodyPreset::stock("MaleOnly", BodyGender::Male);
        let vanilla = BodyPreset::stock("Vanilla", BodyGender::Female);

        presets.insert("curvy".to_owned(), curvy);
        presets.insert("athletic".to_owned(), athletic);
        presets.insert("male_only".to_owned(), male);
        presets.insert("vanilla".to_owned(), vanilla);

        let p1 = pick_auto_distribute_slug(42, 0x1234_5678, &presets, &[]);
        let p2 = pick_auto_distribute_slug(42, 0x1234_5678, &presets, &[]);
        assert_eq!(p1, p2);
        assert!(matches!(p1.as_deref(), Some("curvy" | "athletic")));

        let only_athletic = pick_auto_distribute_slug(42, 0x1234_5678, &presets, &["curvy".to_owned()]);
        assert_eq!(only_athletic.as_deref(), Some("athletic"));

        let none_left = pick_auto_distribute_slug(42, 0x1234_5678, &presets, &["curvy".to_owned(), "athletic".to_owned()]);
        assert_eq!(none_left, None);
    }
}
