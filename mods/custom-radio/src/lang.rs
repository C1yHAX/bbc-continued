use std::sync::atomic::{AtomicU8, AtomicU32, AtomicUsize, Ordering};

use bbc_runtime::hash::joaat_exact;
use bbc_runtime::language;
use bbc_runtime::memory::{read, starts_with};

#[derive(Clone, Copy)]
pub enum Text {
    HeadphonesOn,
    HeadphonesOff,
    VolumePrefix,
    Volume,
    AppName,
    HintPlayPause,
    HintTrack,
    HintStation,
    HintExit,
    NoStation,
    Paused,
    Play,
    Pause,
    SkipPad,
    SkipKeyboard,
}

const COUNT: usize = Text::SkipKeyboard as usize + 1;

const EN: [&str; COUNT] = [
    "Headphones on\nRB + Left / Right: track\nRB + Down: pause\nRB + R3: volume",
    "Headphones off: radio paused.",
    "Volume: ",
    "Volume",
    "Music",
    "Play / Pause",
    "Track",
    "Station",
    "Exit",
    "No station",
    "Paused",
    "Play",
    "Pause",
    "LT/RT Skip",
    "PgUp/Dn Skip",
];

const FR: [&str; COUNT] = [
    "Écouteurs activés\nRB + gauche / droite : morceau\nRB + bas : pause\nRB + R3 : volume",
    "Écouteurs retirés : radio en pause.",
    "Volume : ",
    "Volume",
    "Musique",
    "Lecture / Pause",
    "Morceau",
    "Station",
    "Quitter",
    "Aucune station",
    "En pause",
    "Lecture",
    "Pause",
    "LT/RT Morceau",
    "PgUp/Dn Morceau",
];

const DE: [&str; COUNT] = [
    "Kopfhörer an\nRB + Links / Rechts: Titel\nRB + Unten: Pause\nRB + R3: Lautstärke",
    "Kopfhörer ab: Radio pausiert.",
    "Lautstärke: ",
    "Lautstärke",
    "Musik",
    "Wiedergabe / Pause",
    "Titel",
    "Sender",
    "Beenden",
    "Kein Sender",
    "Pausiert",
    "Wiedergabe",
    "Pause",
    "LT/RT Titel",
    "PgUp/Dn Titel",
];

const IT: [&str; COUNT] = [
    "Cuffie attivate\nRB + Sinistra / Destra: brano\nRB + Giù: pausa\nRB + R3: volume",
    "Cuffie disattivate: radio in pausa.",
    "Volume: ",
    "Volume",
    "Musica",
    "Riproduci / Pausa",
    "Brano",
    "Stazione",
    "Esci",
    "Nessuna stazione",
    "In pausa",
    "Riproduci",
    "Pausa",
    "LT/RT Brano",
    "PgUp/Dn Brano",
];

const ES: [&str; COUNT] = [
    "Auriculares puestos\nRB + Izquierda / Derecha: canción\nRB + Abajo: pausa\nRB + R3: volumen",
    "Auriculares quitados: radio en pausa.",
    "Volumen: ",
    "Volumen",
    "Música",
    "Reproducir / Pausa",
    "Canción",
    "Emisora",
    "Salir",
    "Ninguna emisora",
    "En pausa",
    "Reproducir",
    "Pausa",
    "LT/RT Canción",
    "PgUp/Dn Canción",
];

const ES_MX: [&str; COUNT] = [
    "Audífonos puestos\nRB + Izquierda / Derecha: canción\nRB + Abajo: pausa\nRB + R3: volumen",
    "Audífonos quitados: radio en pausa.",
    "Volumen: ",
    "Volumen",
    "Música",
    "Reproducir / Pausa",
    "Canción",
    "Estación",
    "Salir",
    "Ninguna estación",
    "En pausa",
    "Reproducir",
    "Pausa",
    "LT/RT Canción",
    "PgUp/Dn Canción",
];

const PT_BR: [&str; COUNT] = [
    "Fones de ouvido ligados\nRB + Esquerda / Direita: faixa\nRB + Baixo: pausa\nRB + R3: volume",
    "Fones de ouvido desligados: rádio pausado.",
    "Volume: ",
    "Volume",
    "Música",
    "Reproduzir / Pausar",
    "Faixa",
    "Estação",
    "Sair",
    "Nenhuma estação",
    "Pausado",
    "Reproduzir",
    "Pausar",
    "LT/RT Faixa",
    "PgUp/Dn Faixa",
];

const RU: [&str; COUNT] = [
    "Наушники включены\nRB + влево / вправо: трек\nRB + вниз: пауза\nRB + R3: громкость",
    "Наушники выключены: радио на паузе.",
    "Громкость: ",
    "Громкость",
    "Музыка",
    "Воспроизведение / Пауза",
    "Трек",
    "Станция",
    "Выход",
    "Нет станции",
    "Пауза",
    "Воспроизвести",
    "Пауза",
    "LT/RT Трек",
    "PgUp/Dn Трек",
];

const PL: [&str; COUNT] = [
    "Słuchawki włączone\nRB + lewo / prawo: utwór\nRB + dół: pauza\nRB + R3: głośność",
    "Słuchawki wyłączone: radio wstrzymane.",
    "Głośność: ",
    "Głośność",
    "Muzyka",
    "Odtwórz / Pauza",
    "Utwór",
    "Stacja",
    "Wyjdź",
    "Brak stacji",
    "Wstrzymano",
    "Odtwórz",
    "Pauza",
    "LT/RT Utwór",
    "PgUp/Dn Utwór",
];

const KO: [&str; COUNT] = [
    "헤드폰 켜짐\nRB + 왼쪽 / 오른쪽: 트랙\nRB + 아래: 일시정지\nRB + R3: 볼륨",
    "헤드폰 꺼짐: 라디오 일시정지.",
    "볼륨: ",
    "볼륨",
    "음악",
    "재생 / 일시정지",
    "트랙",
    "방송국",
    "나가기",
    "방송국 없음",
    "일시정지됨",
    "재생",
    "일시정지",
    "LT/RT 트랙",
    "PgUp/Dn 트랙",
];

const ZH_CN: [&str; COUNT] = [
    "耳机已开启\nRB + 左 / 右：切换曲目\nRB + 下：暂停\nRB + R3：音量",
    "耳机已关闭：电台已暂停。",
    "音量：",
    "音量",
    "音乐",
    "播放 / 暂停",
    "曲目",
    "电台",
    "退出",
    "无电台",
    "已暂停",
    "播放",
    "暂停",
    "LT/RT 曲目",
    "PgUp/Dn 曲目",
];

const ZH_TW: [&str; COUNT] = [
    "耳機已開啟\nRB + 左 / 右：切換曲目\nRB + 下：暫停\nRB + R3：音量",
    "耳機已關閉：電台已暫停。",
    "音量：",
    "音量",
    "音樂",
    "播放 / 暫停",
    "曲目",
    "電台",
    "離開",
    "無電台",
    "已暫停",
    "播放",
    "暫停",
    "LT/RT 曲目",
    "PgUp/Dn 曲目",
];

const LANGUAGES: &[(&str, &[&str; COUNT])] = &[
    ("en", &EN),
    ("fr", &FR),
    ("de", &DE),
    ("it", &IT),
    ("es", &ES),
    ("es-mx", &ES_MX),
    ("pt", &PT_BR),
    ("ru", &RU),
    ("pl", &PL),
    ("ko", &KO),
    ("zh-hans", &ZH_CN),
    ("zh-hant", &ZH_TW),
];

pub fn t(text: Text) -> &'static str {
    refresh();
    LANGUAGES[CURRENT.load(Ordering::Acquire)].1[text as usize]
}

const RVA_LANG_SET_READ: usize = 0x0221_7510;
const ENTRY_LANG_SET_READ: &[u8] = &[0x8B, 0x05, 0x5A, 0x17, 0xFA, 0x04, 0x89, 0x01, 0xC3];
const RVA_LANG_SET: usize = 0x071B_8C70;
const RVA_LANG_SYSTEM_CMP: usize = 0x0221_7538;
const ENTRY_LANG_SYSTEM_CMP: &[u8] = &[0x3B, 0x05, 0x36, 0x17, 0xFA, 0x04, 0x74, 0x06, 0x89, 0x05, 0x2E, 0x17, 0xFA, 0x04];
const RVA_LANG_SYSTEM: usize = 0x071B_8C74;
const LANG_EN: u32 = 0x0865_9ED8;

static BASE: AtomicUsize = AtomicUsize::new(0);
static STATE: AtomicU8 = AtomicU8::new(0);
static LANGUAGE: AtomicU32 = AtomicU32::new(0);
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn install(base: usize) {
    BASE.store(base, Ordering::Release);
}

pub fn language_hash() -> u32 {
    LANGUAGE.load(Ordering::Acquire)
}

fn language_override(mode: u8) -> Option<u32> {
    match mode {
        1 => Some(joaat_exact("zh-hans")),
        2 => Some(LANG_EN),
        _ => None,
    }
}

#[test]
fn automatic_mode_respects_all_native_radio_languages() {
    assert_eq!(language_override(0), None);
    assert_eq!(language_override(1), Some(joaat_exact("zh-hans")));
    assert_eq!(language_override(2), Some(LANG_EN));
    assert_eq!(language_override(255), None);
}

fn select(lang: u32) {
    if LANGUAGE.swap(lang, Ordering::AcqRel) == lang {
        return;
    }
    let idx = LANGUAGES.iter().position(|(code, _)| joaat_exact(code) == lang);
    CURRENT.store(idx.unwrap_or(0), Ordering::Release);
    tracing::info!("custom-radio: game language = {lang:#010x}, mod texts in {}", LANGUAGES[idx.unwrap_or(0)].0);
}

fn refresh() {
    if let Some(lang) = language_override(language::mode()) {
        select(lang);
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    if base == 0 || STATE.load(Ordering::Acquire) == 2 {
        return;
    }
    if STATE.load(Ordering::Acquire) == 0 {
        if !starts_with(base + RVA_LANG_SET_READ, ENTRY_LANG_SET_READ)
            || !starts_with(base + RVA_LANG_SYSTEM_CMP, ENTRY_LANG_SYSTEM_CMP)
        {
            tracing::warn!("custom-radio: the game's language is not where 1.0.2.1 keeps it; texts stay in English");
            STATE.store(2, Ordering::Release);
            return;
        }
        STATE.store(1, Ordering::Release);
    }
    let set = read::<u32>(base + RVA_LANG_SET).unwrap_or(0);
    let lang = if set != 0 { set } else { read::<u32>(base + RVA_LANG_SYSTEM).filter(|&h| h != 0).unwrap_or(LANG_EN) };
    select(lang);
}

pub fn current() -> u32 {
    refresh();
    LANGUAGE.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes_match_the_game_hashes() {
        assert_eq!(joaat_exact("en"), 0x0865_9ED8);
        assert_eq!(joaat_exact("fr"), 0xAA17_6149);
        assert_eq!(joaat_exact("zh-hans"), 0xB451_36C5);
        assert_eq!(joaat_exact("zh-hant"), 0x1A5A_82DA);
    }

    #[test]
    fn language_codes_are_distinct() {
        for (i, (a, _)) in LANGUAGES.iter().enumerate() {
            assert!(LANGUAGES[i + 1..].iter().all(|(b, _)| joaat_exact(a) != joaat_exact(b)), "{a}");
        }
    }

    #[test]
    fn every_table_is_filled() {
        for (code, texts) in LANGUAGES {
            assert!(texts.iter().all(|s| !s.is_empty()), "{code}");
        }
    }
}
