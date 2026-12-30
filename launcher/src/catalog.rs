use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const BUILT_IN: &str = include_str!("../catalog.json");

/// One text per language code.
pub type Text = BTreeMap<String, String>;

/// What a release offers: the mod package, the launcher itself and the list of mods with their switches.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Catalog {
    pub version: String,
    #[serde(default)]
    pub news: Vec<Text>,
    #[serde(default)]
    pub launcher: Option<Asset>,
    #[serde(default)]
    pub package: Option<Asset>,
    pub mods: Vec<ModInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Asset {
    pub version: String,
    pub file: String,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub adult: bool,
    /// Plugin file in `mods\`. Mods without one live inside `bbc_mods.dll`.
    #[serde(default)]
    pub file: Option<String>,
    pub description: Text,
    #[serde(default)]
    pub switches: Vec<Switch>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Switch {
    pub key: String,
    pub label: Text,
    pub help: Text,
    /// Only has an effect while one of these switches is on.
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub on: bool,
}

pub fn built_in() -> Catalog {
    serde_json::from_str(BUILT_IN).expect("catalog.json is valid")
}

pub fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.parse().ok());
    Some((parts.next()??, parts.next()??, parts.next().flatten().unwrap_or(0)))
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    parse_version(candidate).zip(parse_version(current)).is_some_and(|(a, b)| a > b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_catalog_is_complete() {
        let catalog = built_in();
        let switches: Vec<&Switch> = catalog.mods.iter().flat_map(|m| &m.switches).collect();
        let texts = catalog.news.iter().chain(catalog.mods.iter().map(|m| &m.description));
        let texts = texts.chain(switches.iter().flat_map(|s| [&s.label, &s.help]));
        assert!(texts.into_iter().all(|text| text.keys().eq(["de", "en", "zh"])));
        for switch in &switches {
            assert!(switch.needs.iter().all(|key| switches.iter().any(|s| s.key == *key)), "{}", switch.key);
        }
        assert!(switches.iter().any(|s| s.key == "classic_mode.steal_armored" && !s.on));
        assert_eq!(catalog.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn versions_are_compared_by_number() {
        assert!(is_newer("1.10.0", "1.9.3") && is_newer("v2.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0") && !is_newer("?", "1.0.0"));
    }
}
