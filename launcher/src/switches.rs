use std::collections::BTreeMap;
use std::path::Path;

use crate::files;

const HEADER: &str = "; Mod Settings (pause menu > Mod Settings). 1 = on, 0 = off. Written by the game.";

fn entry(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with([';', '#']) {
        return None;
    }
    line.split_once('=').map(|(key, value)| (key.trim(), value.trim()))
}

pub fn read(ini: &Path) -> BTreeMap<String, bool> {
    let text = files::read_text(ini).ok().flatten().unwrap_or_default();
    text.lines()
        .filter_map(entry)
        .map(|(key, value)| {
            let on = value.eq_ignore_ascii_case("on")
                || value.eq_ignore_ascii_case("true")
                || value.parse::<i64>().is_ok_and(|n| n != 0);
            (key.to_owned(), on)
        })
        .collect()
}

pub fn write(ini: &Path, group: &str, key: &str, on: bool) -> Result<(), String> {
    let text = files::read_text(ini)?.unwrap_or_else(|| HEADER.to_owned());
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let line = format!("{key} = {}", u8::from(on));
    let mut found = false;
    for existing in &mut lines {
        if entry(existing).is_some_and(|(k, _)| k == key) {
            existing.clone_from(&line);
            found = true;
        }
    }
    if !found {
        let header = format!("; {group}");
        if let Some(start) = lines.iter().position(|l| l.trim() == header) {
            let length = lines[start + 1..].iter().take_while(|l| entry(l).is_some()).count();
            lines.insert(start + 1 + length, line);
        } else {
            lines.extend([String::new(), header, line]);
        }
    }
    files::write_atomic(ini, (lines.join("\n") + "\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn keeps_other_lines_and_groups() {
        let dir = tempfile::tempdir().unwrap();
        let ini = dir.path().join("mods.ini");
        write(&ini, "Classic Mode", "classic.a", true).unwrap();
        write(&ini, "Camera", "camera.b", false).unwrap();
        write(&ini, "Classic Mode", "classic.c", true).unwrap();
        write(&ini, "Classic Mode", "classic.a", false).unwrap();
        let text = fs::read_to_string(&ini).unwrap();
        assert!(text.contains("; Classic Mode\nclassic.a = 0\nclassic.c = 1\n\n; Camera\ncamera.b = 0\n"), "{text}");
        assert_eq!(read(&ini)["classic.c"], true);
    }

    #[test]
    fn other_encodings_keep_all_settings() {
        let dir = tempfile::tempdir().unwrap();
        let ini = dir.path().join("mods.ini");
        let text = "; für mich\r\nclassic.a = 1\r\nown.key = 7\r\n";
        let ansi = text.chars().map(|c| c as u8).collect();
        let wide = [0xfeff].into_iter().chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        for bytes in [ansi, wide, format!("\u{feff}{text}").into_bytes()] as [Vec<u8>; 3] {
            fs::write(&ini, bytes).unwrap();
            write(&ini, "Classic Mode", "classic.a", false).unwrap();
            assert_eq!(fs::read_to_string(&ini).unwrap(), "; für mich\nclassic.a = 0\nown.key = 7\n");
        }
        fs::remove_file(&ini).unwrap();
        fs::create_dir(&ini).unwrap();
        write(&ini, "Classic Mode", "classic.a", true).unwrap_err();
    }
}
