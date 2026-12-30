//! Labels in the language chosen in Mod Settings.

use std::borrow::Cow;
use std::sync::OnceLock;

use crate::sdk::export;

type Language = extern "C" fn() -> u8;
type Translate = unsafe extern "C" fn(*const u8, usize, *mut u8, usize) -> usize;

const CHINESE: u8 = 1;

fn host() -> Option<(Language, Translate)> {
    static HOST: OnceLock<Option<(Language, Translate)>> = OnceLock::new();
    *HOST.get_or_init(|| unsafe { Some((export(c"bbc_sdk_ui_language")?, export(c"bbc_sdk_translate_utf8")?)) })
}

/// 0 follows the game, 1 is Chinese, 2 is English.
pub fn mode() -> u8 {
    host().map_or(0, |(mode, _)| mode())
}

pub fn is_chinese() -> bool {
    mode() == CHINESE
}

/// The label in the chosen language, or as it is if there is no translation.
pub fn tr(text: &str) -> Cow<'_, str> {
    translate(text).map_or(Cow::Borrowed(text), Cow::Owned)
}

fn translate(text: &str) -> Option<String> {
    const LONGEST: usize = 64 * 1024;
    let (_, translate) = host().filter(|_| is_chinese())?;
    let write = |buffer: &mut [u8]| unsafe { translate(text.as_ptr(), text.len(), buffer.as_mut_ptr(), buffer.len()) };
    let mut buffer = vec![0; 512];
    let mut length = write(&mut buffer);
    if length > buffer.len() {
        buffer.resize(length.min(LONGEST), 0);
        length = write(&mut buffer);
    }
    buffer.truncate(length);
    (1..=buffer.len()).contains(&length).then(|| String::from_utf8(buffer).ok())?
}
