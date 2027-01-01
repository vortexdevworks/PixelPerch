//! "All apps": Windows' apps by name, under their first letters.

use std::cmp::Ordering;

use windows::Win32::Globalization::{COMPARE_STRING_FLAGS, CompareStringEx, FoldStringW, LINGUISTIC_IGNORECASE, MAP_COMPOSITE};
use windows::core::PCWSTR;

use crate::i18n::fold;
use crate::search::AppItem;

/// Names that start with a digit or a sign stand under this, first.
pub const DIGITS: char = '#';
/// Chinese characters have no short alphabet: they share one heading.
const HAN: char = '文';
/// The consonants Korean syllables start with, in their order.
const JAMO: [char; 19] = ['ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ', 'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'];
const PER_JAMO: u32 = 21 * 28;

/// A Latin letter without its accents ("é" is "e").
fn plain(c: char) -> char {
    const LATIN_END: u32 = 0x0250;
    if c.is_ascii() || u32::from(c) >= LATIN_END {
        return c;
    }
    let (mut from, mut to) = ([0u16; 2], [0u16; 8]);
    // SAFETY: both buffers are as long as they say.
    let n = unsafe { FoldStringW(MAP_COMPOSITE, c.encode_utf16(&mut from), Some(&mut to)) };
    if n < 1 { c } else { char::from_u32(u32::from(to[0])).unwrap_or(c) }
}

/// The heading `name` stands under.
pub fn letter_of(name: &str) -> char {
    let Some(first) = fold(name.trim()).chars().next().map(plain) else { return DIGITS };
    match u32::from(first) {
        n @ 0xAC00..=0xD7A3 => JAMO[((n - 0xAC00) / PER_JAMO) as usize],
        0x3400..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF => HAN,
        _ if first.is_alphabetic() => first.to_uppercase().next().unwrap_or(first),
        _ => DIGITS,
    }
}

/// As the user's language sorts names, whatever their case.
fn by_name(a: &str, b: &str) -> Ordering {
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    // SAFETY: plain comparison of two strings; null means the user's language.
    let r = unsafe { CompareStringEx(PCWSTR::null(), COMPARE_STRING_FLAGS(LINGUISTIC_IGNORECASE.0), &wide(a), &wide(b), None, None, None) }.0;
    match r {
        1 => Ordering::Less,
        2 => Ordering::Equal,
        3 => Ordering::Greater,
        // Windows couldn't: by their characters then.
        _ => a.cmp(b),
    }
}

/// The heading of the apps that came lately, before all others.
pub const NEW: char = '★';

/// One heading and the apps below it, as places in the list they came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub letter: char,
    pub apps: Vec<usize>,
}

pub fn sections(apps: &[AppItem]) -> Vec<Section> {
    let mut order: Vec<usize> = (0..apps.len()).collect();
    order.sort_by(|a, b| by_name(&apps[*a].name, &apps[*b].name));
    let mut out: Vec<Section> = Vec::new();
    for i in order {
        let letter = letter_of(&apps[i].name);
        match out.iter_mut().find(|s| s.letter == letter) {
            Some(s) => s.apps.push(i),
            None => out.push(Section { letter, apps: vec![i] }),
        }
    }
    // Digits and signs sort on both sides of the letters.
    out.sort_by_key(|s| s.letter != DIGITS);
    out
}

/// The same with the apps that came lately (their ids) on top.
pub fn with_new(apps: &[AppItem], new: &[String]) -> Vec<Section> {
    let lately: Vec<usize> = new.iter().filter_map(|id| apps.iter().position(|a| a.id == *id)).collect();
    let top = (!lately.is_empty()).then_some(Section { letter: NEW, apps: lately });
    top.into_iter().chain(sections(apps)).collect()
}

/// A line of the list: a heading (its section), or a row of that section's
/// apps, from place `from` in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Letter(usize),
    Apps { section: usize, from: usize },
}

/// How many apps stand in a row, and the heights of the lines (DIP).
pub const ACROSS: usize = 3;
pub const LETTER_H: f32 = 36.0;
pub const APP_H: f32 = 48.0;

/// Every line and where it starts, and how tall they all are.
pub fn lines(sections: &[Section]) -> (Vec<(Line, f32)>, f32) {
    let mut y = 0.0;
    let mut out = Vec::new();
    for (section, s) in sections.iter().enumerate() {
        out.push((Line::Letter(section), y));
        y += LETTER_H;
        for from in (0..s.apps.len()).step_by(ACROSS) {
            out.push((Line::Apps { section, from }, y));
            y += APP_H;
        }
    }
    (out, y)
}

/// The height of `line`.
pub fn height(line: Line) -> f32 {
    match line {
        Line::Letter(_) => LETTER_H,
        Line::Apps { .. } => APP_H,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> AppItem {
        AppItem { name: name.into(), id: name.to_lowercase() }
    }

    #[test]
    fn a_name_stands_under_its_first_letter_in_any_language() {
        assert_eq!(letter_of("notepad"), 'N');
        assert_eq!(letter_of("Éditeur"), 'E');
        assert_eq!(letter_of("7-Zip"), DIGITS);
        assert_eq!(letter_of("(old) thing"), DIGITS);
        assert_eq!(letter_of(""), DIGITS);
        assert_eq!(letter_of("Проводник"), 'П');
        assert_eq!(letter_of("계산기"), 'ㄱ');
        assert_eq!(letter_of("하늘"), 'ㅎ');
        assert_eq!(letter_of("计算器"), '文');
    }

    #[test]
    fn apps_are_sorted_under_letters_with_digits_first() {
        let list = [app("Zoom"), app("paint"), app("7-Zip"), app("Photos"), app("Editor"), app("édition")];
        let s = sections(&list);
        assert_eq!(s.iter().map(|s| s.letter).collect::<String>(), "#EPZ");
        let names = |k: usize| s[k].apps.iter().map(|i| list[*i].name.as_str()).collect::<Vec<_>>();
        assert_eq!(names(1), ["édition", "Editor"]);
        assert_eq!(names(2), ["paint", "Photos"]);
        assert!(sections(&[]).is_empty());
    }

    #[test]
    fn new_apps_stand_on_top_and_under_their_letter() {
        let list = [app("Zoom"), app("Paint")];
        let s = with_new(&list, &["zoom".into(), "gone".into()]);
        assert_eq!(s.iter().map(|s| s.letter).collect::<String>(), "★PZ");
        assert_eq!(s[0].apps, [0]);
        assert_eq!(with_new(&list, &[]).len(), 2);
    }

    #[test]
    fn the_lines_stand_one_under_the_other() {
        let s = sections(&[app("b"), app("a1"), app("a2"), app("a3"), app("a4")]);
        let (l, h) = lines(&s);
        assert_eq!(l.iter().map(|x| x.1).collect::<Vec<_>>(), [0.0, 36.0, 84.0, 132.0, 168.0]);
        assert_eq!(l[0].0, Line::Letter(0));
        assert_eq!(l[2].0, Line::Apps { section: 0, from: 3 }, "the fourth is in a row of its own");
        assert_eq!(h, 216.0);
    }
}
