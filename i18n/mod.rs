//! Languages: the words PixelPerch shows, in the language chosen in Settings
//! (`general.language`), or Windows' own when it is "system".
//!
//! # Marking a string
//!
//! The English text is the key. Every word the user sees goes through one
//! of these, always with a string literal, so the test in `keys` can find
//! it by reading the source:
//!
//! - `tr("Wi-Fi")` gives the text in the current language (`&'static str`
//!   for a literal). Use it where the text is drawn or made.
//! - `trf("Volume {}%", &[&pct])` fills each `{}` with the next value, in
//!   order. A translation may move the `{}` within its sentence, or write
//!   `{0}`, `{1}` to put them in another order.
//! - `k!("Thin line")` only marks a key and gives the literal back. Use it
//!   in tables, consts and statics, where a function can't be called; the
//!   code that draws the text translates it with `tr(value)`.
//!
//! Keys have no tab, no line break and no space at either end: a line of a
//! language file holds one. Text from Windows, apps, files and devices, the
//! product name, config keys and log messages are not translated.
//!
//! # Files
//!
//! `src/i18n/lang/<code>.txt`, UTF-8, one entry per line:
//! `English text<TAB>Translated text`. Lines starting with `#` are comments.
//! `keys.txt` lists every key, sorted; `NP_WRITE_KEYS=1 cargo test keys`
//! writes it again after strings change in the code.

/// `text` for comparing with what was typed: without case, and with the
/// Turkish i's as one. "İ" lowercases to "i" and a dot of its own, and "I" to
/// "i" where Turkish has "ı", so the same word would not match itself.
pub fn fold(text: &str) -> String {
    text.to_lowercase().replace("i\u{307}", "i").replace('ı', "i")
}

#[cfg(test)]
mod keys;
pub mod pack;

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// Marks `$s` as a key to translate later with `tr`; gives it back as it is.
macro_rules! k {
    ($s:literal) => {
        $s
    };
}

/// A language PixelPerch can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Lang {
    /// The keys themselves; the tests run in it.
    En,
    Tr,
    De,
    Es,
    Fr,
    He,
    Hi,
    Ja,
    Ko,
    PtBr,
    Ru,
    Vi,
    ZhCn,
    ZhTw,
}

impl Lang {
    /// Every language, in the order of the enum.
    pub const ALL: [Lang; 14] = [Lang::En, Lang::Tr, Lang::De, Lang::Es, Lang::Fr, Lang::He, Lang::Hi, Lang::Ja, Lang::Ko, Lang::PtBr, Lang::Ru, Lang::Vi, Lang::ZhCn, Lang::ZhTw];

    /// The name of its file, its model folder and its setting.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tr => "tr",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::He => "he",
            Lang::Hi => "hi",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::PtBr => "pt-BR",
            Lang::Ru => "ru",
            Lang::Vi => "vi",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// The locale DirectWrite is told.
    pub fn locale(self) -> &'static str {
        match self {
            Lang::En => "en-us",
            Lang::Tr => "tr-TR",
            Lang::De => "de-DE",
            Lang::Es => "es-ES",
            Lang::Fr => "fr-FR",
            Lang::He => "he-IL",
            Lang::Hi => "hi-IN",
            Lang::Ja => "ja-JP",
            Lang::Ko => "ko-KR",
            Lang::PtBr => "pt-BR",
            Lang::Ru => "ru-RU",
            Lang::Vi => "vi-VN",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// The language of a Windows language id (LANGID); English for the
    /// ones PixelPerch has no words for.
    pub fn from_langid(id: u16) -> Lang {
        match id & 0x3FF {
            0x04 if matches!(id, 0x0404 | 0x0C04 | 0x1404 | 0x7C04) => Lang::ZhTw,
            0x04 => Lang::ZhCn,
            0x07 => Lang::De,
            0x0A => Lang::Es,
            0x0C => Lang::Fr,
            0x0D => Lang::He,
            0x11 => Lang::Ja,
            0x12 => Lang::Ko,
            0x16 => Lang::PtBr,
            0x19 => Lang::Ru,
            0x1F => Lang::Tr,
            0x2A => Lang::Vi,
            0x39 => Lang::Hi,
            _ => Lang::En,
        }
    }
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    /// The language of Windows' own menus and windows.
    fn GetUserDefaultUILanguage() -> u16;
}

/// The value of `general.language` when it was never chosen.
pub const SYSTEM: &str = "system";

/// The language shown now. Read from any thread: errors and tips are made
/// on worker threads too.
static CURRENT: AtomicU8 = AtomicU8::new(Lang::En as u8);

pub fn current() -> Lang {
    Lang::ALL.get(usize::from(CURRENT.load(Ordering::Relaxed))).copied().unwrap_or(Lang::En)
}

/// Takes `general.language`: a language's code, or Windows' own when it is
/// "system" or unknown. Whether it is another one than before.
pub fn apply(setting: &str) -> bool {
    let chosen = Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(setting));
    // SAFETY: takes nothing and only returns a number.
    set(chosen.unwrap_or_else(|| Lang::from_langid(unsafe { GetUserDefaultUILanguage() })))
}

/// Only Hebrew reads right to left here.
pub fn rtl() -> bool {
    current() == Lang::He
}

/// Shows `lang` from now on; whether it is another one than before.
pub fn set(lang: Lang) -> bool {
    CURRENT.swap(lang as u8, Ordering::Relaxed) != lang as u8
}

/// The entries of a language file: English key to translation. Lines that
/// aren't `key<TAB>translation` are left out (the tests point them out).
pub fn parse(text: &str) -> HashMap<&str, &str> {
    text.strip_prefix('\u{FEFF}')
        .unwrap_or(text)
        .lines()
        .filter_map(entry)
        .collect()
}

/// One line of a language file as (key, translation).
fn entry(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_end_matches('\r');
    if line.starts_with('#') {
        return None;
    }
    let (key, text) = line.split_once('\t')?;
    (!key.is_empty() && !text.trim().is_empty() && !text.contains('\t')).then_some((key, text))
}

/// The words of `lang`. Built in packed (build.rs), unpacked when first shown.
fn table(lang: Lang) -> &'static HashMap<&'static str, &'static str> {
    static TABLES: [OnceLock<HashMap<&'static str, &'static str>>; 14] = [const { OnceLock::new() }; 14];
    TABLES[lang as usize].get_or_init(|| parse(words(lang)))
}

macro_rules! packed {
    ($code:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $code, ".packed"))
    };
}

fn words(lang: Lang) -> &'static str {
    let packed: &[u8] = match lang {
        Lang::En => return "",
        Lang::Tr => packed!("tr"),
        Lang::De => packed!("de"),
        Lang::Es => packed!("es"),
        Lang::Fr => packed!("fr"),
        Lang::He => packed!("he"),
        Lang::Hi => packed!("hi"),
        Lang::Ja => packed!("ja"),
        Lang::Ko => packed!("ko"),
        Lang::PtBr => packed!("pt-BR"),
        Lang::Ru => packed!("ru"),
        Lang::Vi => packed!("vi"),
        Lang::ZhCn => packed!("zh-CN"),
        Lang::ZhTw => packed!("zh-TW"),
    };
    match pack::unpack(packed).map(String::from_utf8) {
        Some(Ok(text)) => text.leak(),
        _ => {
            crate::log::debug("the translations can't be unpacked: English it is");
            ""
        }
    }
}

/// `key` in the current language; `key` itself when there is no translation.
pub fn tr(key: &str) -> &str {
    match current() {
        Lang::En => key,
        lang => table(lang).get(key).copied().unwrap_or(key),
    }
}

/// `key` in the current language with its `{}` filled by `args`, in order.
pub fn trf(key: &str, args: &[&dyn Display]) -> String {
    let words: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    fill(tr(key), &words)
}

/// `template` with each `{}` replaced by the next of `args`, and each
/// `{0}`, `{1}`… by that one. Other braces stay as they are.
pub fn fill(template: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(template.len() + args.iter().map(String::len).sum::<usize>());
    let mut next = 0;
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('}').filter(|&c| after[..c].bytes().all(|b| b.is_ascii_digit()));
        match close {
            Some(c) => {
                let index = if c == 0 {
                    next += 1;
                    next - 1
                } else {
                    after[..c].parse().unwrap_or(usize::MAX)
                };
                match args.get(index) {
                    Some(a) => out.push_str(a),
                    None => out.push_str(&rest[open..open + c + 2]),
                }
                rest = &after[c + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// How many values `text` takes: its `{}`, `{0}`, `{1}`…
pub fn placeholders(text: &str) -> usize {
    let mut n = 0;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(c) if after[..c].bytes().all(|b| b.is_ascii_digit()) => {
                n += 1;
                rest = &after[c + 1..];
            }
            _ => rest = after,
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_matches_itself_in_the_other_case_in_turkish_too() {
        for (upper, lower) in [("İPUÇLARI", "ipuçları"), ("IŞIK", "ışık"), ("İndirilenler", "indirilenler"), ("SETTINGS", "settings")] {
            assert_eq!(fold(upper), fold(lower), "{upper}");
        }
        assert_ne!(fold("Güç"), fold("Guc"), "other letters stay apart");
    }

    #[test]
    fn a_file_is_lines_of_key_tab_translation() {
        let t = parse("\u{FEFF}# comment\r\nWi-Fi\tWLAN\r\n\nNo tab here\nVolume {}%\tLautstärke {} %\n#Off\tAus\nEmpty\t \nTwo\ttabs\there\n\tNo key\n");
        assert_eq!(t.len(), 2, "{t:?}");
        assert_eq!(t.get("Wi-Fi"), Some(&"WLAN"));
        assert_eq!(t.get("Volume {}%"), Some(&"Lautstärke {} %"));
    }

    #[test]
    fn values_fill_the_placeholders_in_order_or_by_number() {
        let args = ["3".to_string(), "Music".to_string()];
        assert_eq!(fill("{} of {}", &args), "3 of Music");
        assert_eq!(fill("{1}: {0}", &args), "Music: 3");
        assert_eq!(fill("Volume {}%", &args[..1]), "Volume 3%");
        assert_eq!(fill("no values", &args), "no values");
        // Missing values and other braces stay as written.
        assert_eq!(fill("{} {} {}", &args), "3 Music {}");
        assert_eq!(fill("{x} {", &args), "{x} {");
        assert_eq!(fill("{5}", &args), "{5}");
    }

    #[test]
    fn placeholders_are_counted() {
        assert_eq!(placeholders("Volume {}%"), 1);
        assert_eq!(placeholders("{1} {0}"), 2);
        assert_eq!(placeholders("{x} {"), 0);
        assert_eq!(placeholders("none"), 0);
    }

    #[test]
    fn windows_language_picks_the_words() {
        for (id, lang) in [(0x041F, Lang::Tr), (0x0407, Lang::De), (0x0804, Lang::ZhCn), (0x0404, Lang::ZhTw), (0x0409, Lang::En), (0x0415, Lang::En)] {
            assert_eq!(Lang::from_langid(id), lang, "{id:#06x}");
        }
        assert!(Lang::ALL.iter().enumerate().all(|(i, l)| *l as usize == i));
    }

    #[test]
    fn english_is_the_key_itself() {
        // The tests run in English; the global is never set to another here.
        assert_eq!(current(), Lang::En);
        assert_eq!(tr("Wi-Fi"), "Wi-Fi");
        assert_eq!(trf("Volume {}%", &[&40]), "Volume 40%");
    }
}
