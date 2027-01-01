//! What the settings files of the programs that start the game tell.

use std::fs;
use std::path::{Path, PathBuf};

const FILES: [&str; 5] = ["launcher-config.json", "lmb.toml", "config.json", "config.toml", "launcher/config.json"];

/// The folders of the game named by the files in `folder`.
pub fn games(folder: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(folder.join("game-dir.txt")).unwrap_or_default();
    let named = first_line(&text).map(|game| folder.join(game));
    named.into_iter().chain(["gameDir", "game_dir", "game"].into_iter().flat_map(|key| paths(folder, key))).collect()
}

/// The paths with this key in the files in `folder`.
pub fn paths(folder: &Path, key: &str) -> Vec<PathBuf> {
    let texts = FILES.iter().filter_map(|name| fs::read_to_string(folder.join(name)).ok());
    texts.filter_map(|text| Some(folder.join(value(&text, key)?))).collect()
}

/// The first text with this key in JSON or TOML.
fn value(text: &str, key: &str) -> Option<String> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut places = text.match_indices(key).filter(|(at, _)| !text[..*at].ends_with(is_word));
    places.find_map(|(at, _)| {
        let rest = &text[at + key.len()..];
        let rest = rest.strip_prefix('"').unwrap_or(rest).trim_start().strip_prefix([':', '='])?.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let text = unquoted(&rest[1..], quote)?;
        (!text.trim().is_empty()).then(|| text.trim().into())
    })
}

fn unquoted(text: &str, quote: char) -> Option<String> {
    let mut out = String::new();
    let mut letters = text.chars();
    loop {
        match letters.next()? {
            letter if letter == quote => return Some(out),
            '\\' if quote == '"' => match letters.next()? {
                'u' => {
                    let code: String = letters.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                }
                letter => out.push(letter),
            },
            letter => out.push(letter),
        }
    }
}

fn first_line(text: &str) -> Option<&str> {
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim);
    let line = lines.find(|line| !line.is_empty() && !line.starts_with('#'))?.trim_matches('"');
    (!line.is_empty()).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_found_in_json_and_toml() {
        let json = r#"{ "lastGameDir": "X:\\old", "gameDir": "D:\\My Games\\Gr\u00f6\u00dfe", "bindings": "" }"#;
        assert_eq!(value(json, "gameDir").as_deref(), Some(r"D:\My Games\Größe"));
        assert_eq!(value(json, "bindings"), None);
        assert_eq!(value("[meta]\ngame_dir = 'E:\\Games\\VI'\n", "game_dir").as_deref(), Some(r"E:\Games\VI"));
        assert_eq!(value("game_dir = 5", "game_dir"), None);
        assert_eq!(value("game_mode = \"on\"\ngame = 'D:\\Games\\VI'\n", "game").as_deref(), Some(r"D:\Games\VI"));
        assert_eq!(value("\"gameDir\": \"cut", "gameDir"), None);
    }

    #[test]
    fn first_line_skips_comments_and_quotes() {
        assert_eq!(first_line("\u{feff}# launcher\r\n\r\n  \"D:\\My Games\\Game\"  \r\n"), Some(r"D:\My Games\Game"));
        assert_eq!(first_line("  # no game\r\n"), None);
        assert_eq!(first_line("\"\""), None);
    }

    #[test]
    fn every_file_can_name_the_game() {
        let folder = std::env::temp_dir().join(format!("starter-settings-{}", std::process::id()));
        fs::create_dir_all(folder.join("launcher")).unwrap();
        assert!(games(&folder).is_empty());
        fs::write(folder.join("game-dir.txt"), "game").unwrap();
        fs::write(folder.join("launcher/config.json"), r#"{ "game_dir": "D:\\Suspect" }"#).unwrap();
        assert_eq!(games(&folder), [folder.join("game"), r"D:\Suspect".into()]);
        fs::remove_dir_all(folder).unwrap();
    }
}
