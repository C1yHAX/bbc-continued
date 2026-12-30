use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::lang_table::{TEMPLATES, TEXTS};

const AUTO: u8 = 0;
const ZH: u8 = 1;
const EN: u8 = 2;
static LANG: AtomicU8 = AtomicU8::new(AUTO);

pub fn mode() -> u8 {
    LANG.load(Ordering::Relaxed)
}

pub fn is_zh() -> bool {
    mode() == ZH
}

fn lang_file() -> Option<PathBuf> {
    Some(crate::switches::file().with_file_name("bbc-language.txt"))
}

fn parse_mode(s: &str) -> u8 {
    match s.trim().to_ascii_lowercase().as_str() {
        "en" => EN,
        "zh" => ZH,
        _ => AUTO,
    }
}

pub fn load() {
    let choice = lang_file().and_then(|p| std::fs::read_to_string(p).ok());
    LANG.store(parse_mode(choice.as_deref().unwrap_or_default()), Ordering::Relaxed);
}

fn save(index: usize) {
    let (mode, contents) = match index {
        1 => (ZH, "zh\n"),
        2 => (EN, "en\n"),
        _ => (AUTO, "auto\n"),
    };
    LANG.store(mode, Ordering::Relaxed);
    if let Some(path) = lang_file()
        && let Err(e) = std::fs::write(&path, contents)
    {
        tracing::warn!("Could not save interface language: {e}");
    }
}

fn exact_map() -> &'static HashMap<&'static str, &'static str> {
    static M: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    M.get_or_init(|| TEXTS.iter().copied().collect())
}

struct Template {
    source: Vec<&'static str>,
    target: Vec<&'static str>,
}

fn split_template(t: &'static str) -> Vec<&'static str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{'
            && let Some(rel) = t[i..].find('}')
        {
            parts.push(&t[start..i]);
            i += rel + 1;
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(&t[start..]);
    parts
}

fn templates() -> &'static Vec<Template> {
    static T: OnceLock<Vec<Template>> = OnceLock::new();
    T.get_or_init(|| {
        TEMPLATES.iter().map(|(en, zh)| Template { source: split_template(en), target: split_template(zh) }).collect()
    })
}

fn template_zh(input: &str) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    for t in templates() {
        let source = &t.source;
        let target = &t.target;
        if source.len() != target.len() || source.len() < 2 {
            continue;
        }
        let mut rest = input;
        if !rest.starts_with(source[0]) || !rest.ends_with(source[source.len() - 1]) {
            continue;
        }
        let mut captures: Vec<&str> = Vec::with_capacity(source.len() - 1);
        rest = &rest[source[0].len()..];
        let mut ok = true;
        for idx in 1..source.len() {
            let part = source[idx];
            if idx == source.len() - 1 {
                if !rest.ends_with(part) {
                    ok = false;
                    break;
                }
                captures.push(&rest[..rest.len() - part.len()]);
            } else if part.is_empty() {
                captures.push("");
            } else if let Some(pos) = rest.find(part) {
                captures.push(&rest[..pos]);
                rest = &rest[pos + part.len()..];
            } else {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        let literal_len: usize = source.iter().map(|p| p.len()).sum();
        if best.as_ref().is_some_and(|(len, _)| *len >= literal_len) {
            continue;
        }
        let mut out = String::new();
        out.push_str(target[0]);
        for (i, cap) in captures.iter().enumerate() {
            out.push_str(cap);
            if i + 1 < target.len() {
                out.push_str(target[i + 1]);
            }
        }
        best = Some((literal_len, out));
    }
    best.map(|(_, s)| s)
}

fn translate(s: &str) -> Cow<'_, str> {
    if let Some(&zh) = exact_map().get(s) {
        Cow::Borrowed(zh)
    } else if let Some(zh) = template_zh(s) {
        Cow::Owned(zh)
    } else {
        Cow::Borrowed(s)
    }
}

pub fn tr(s: &str) -> Cow<'_, str> {
    if is_zh() { translate(s) } else { Cow::Borrowed(s) }
}

fn static_map() -> &'static HashMap<&'static str, CString> {
    static MAP: OnceLock<HashMap<&'static str, CString>> = OnceLock::new();
    MAP.get_or_init(|| exact_map().iter().filter_map(|(&en, &zh)| CString::new(zh).ok().map(|cs| (en, cs))).collect())
}

pub fn static_label(s: &'static CStr) -> &'static CStr {
    if is_zh()
        && let Ok(key) = s.to_str()
        && let Some(value) = static_map().get(key)
    {
        return value.as_c_str();
    }
    s
}

pub fn register_choice() {
    crate::switches::register_choice(crate::switches::Choice {
        group: "Language",
        key: "bbc.language",
        label: "Interface Language",
        help: "Choose the interface language. Default keeps the radio in the game language.",
        values: || vec!["Default (English, radio follows game)".into(), "简体中文".into(), "English".into()],
        get: || mode() as usize,
        set: save,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_overrides_are_explicit() {
        assert_eq!(parse_mode(""), AUTO);
        assert_eq!(parse_mode("unknown"), AUTO);
        assert_eq!(parse_mode("en\r\n"), EN);
        assert_eq!(parse_mode("ZH\n"), ZH);
    }

    #[test]
    fn dynamic_text_does_not_grow_static_storage() {
        let count = static_map().len();
        assert_eq!(translate("Interface Language"), "界面语言");
        assert_eq!(translate("Hold for Happy Ending (+$150)"), "按住接受特殊服务（+$150）");
        for i in 0..2048 {
            let title = format!("Test artist 🎶 {i}");
            assert_eq!(translate(&title), title);
        }
        assert_eq!(static_map().len(), count);
        assert_eq!(count, TEXTS.len());
    }
}
