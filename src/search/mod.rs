//! Quick search: apps, Windows' settings pages and files by name, as you
//! type. Everything is looked up on this PC; only "Search the web" goes
//! out, and only when it is picked.

pub mod calc;
pub mod index;
pub mod pages;
pub mod panel;
pub mod recent;
pub mod running;
pub mod shell;

use std::collections::HashMap;

use crate::events::AppEvent;
use crate::i18n::{Lang, fold, tr, trf};
use pages::{PAGES, TOOLS};

/// An app from Windows' Applications folder.
#[derive(Clone, Debug, PartialEq)]
pub struct AppItem {
    pub name: String,
    pub id: String,
}

/// What a result opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    App(String),
    /// The address of a settings page or of one of Windows' tools.
    Page(&'static str),
    /// A file's or folder's path.
    File(String),
    /// The words to look for on the web.
    Web(String),
    /// The answer to a typed sum, to copy.
    Answer(String),
    /// An open window of the app above it.
    Window(isize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// A settings page's in English (see `shown_name`).
    pub name: String,
    /// What it is: "App", "Settings", "Windows tool" (in English, see `shown_detail`), or
    /// the folder a file is in.
    pub detail: String,
    pub target: Target,
}

impl Found {
    /// The name as shown: a settings page's in the current language.
    pub fn shown_name(&self) -> &str {
        match self.target {
            Target::Page(_) => tr(&self.name),
            Target::Window(_) if self.name.is_empty() => tr("Untitled window"),
            _ => &self.name,
        }
    }

    /// What it is, as shown: a file's folder as it is, "App" and
    /// "Settings" in the current language.
    pub fn shown_detail(&self) -> &str {
        match self.target {
            Target::File(_) => &self.detail,
            _ => tr(&self.detail),
        }
    }
}

/// Whom the news is for: the island's Search or the dock's.
pub type Tell = fn(News) -> AppEvent;

/// News from the background.
#[derive(Clone, Debug)]
pub enum News {
    Apps(Vec<AppItem>),
    /// Paths for question number `asked`, newest first; `None` when Windows'
    /// search can't be asked.
    Files { asked: u64, paths: Option<Vec<String>> },
    /// The open windows of apps, by app id.
    Windows(Vec<(String, running::Open)>),
    /// What entries of the dock's list of pins are called, as Start shows them.
    Names(Vec<(String, String)>),
    /// For the dock's Start: the ids of the apps installed lately.
    Added(Vec<String>),
    /// For the dock's Start: whose PC this is.
    Account { account: crate::taskbar::launcher::account::Account, picture: Option<crate::taskbar::launcher::account::Picture> },
    /// For the dock's Start: the desktop's picture, when it is another one.
    Scenery { seen: crate::taskbar::launcher::scenery::Seen, picture: crate::taskbar::launcher::account::Picture },
    /// Icons that were read soon after one another.
    Icons(Vec<IconRead>),
}

/// An icon's pixels (premultiplied BGRA), by what it belongs to.
#[derive(Clone, Debug)]
pub struct IconRead {
    pub of: String,
    pub size: (u32, u32),
    pub pixels: Vec<u8>,
}

/// Most results kept.
const MOST: usize = 14;
/// Where a file stands against an app that matches as well.
const PAGE_AFTER: u32 = 2;
const FILE_AFTER: u32 = 4;
/// Files of one name shown at most.
const SAME_NAME: usize = 2;

/// How well `name` answers `query`, lower being better; `None`: not at all.
pub fn score(name: &str, query: &str) -> Option<u32> {
    let (name, query) = (fold(name), fold(query.trim()));
    if query.is_empty() {
        return None;
    }
    if name == query {
        return Some(0);
    }
    if name.starts_with(&query) {
        return Some(10);
    }
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let asked: Vec<&str> = query.split_whitespace().collect();
    if asked.iter().all(|q| words.iter().any(|w| w.starts_with(q))) {
        return Some(20);
    }
    let initials: String = words.iter().filter_map(|w| w.chars().next()).collect();
    if query.chars().count() > 1 && initials.starts_with(&query) {
        return Some(30);
    }
    // One or two letters inside a word match nearly everything.
    (query.chars().count() > 2 && asked.iter().all(|q| name.contains(q))).then_some(50)
}

/// The same for an app: its name, or its program's name typed from the start
/// ("regedit", "services.msc"), which counts a little less.
fn app_score(app: &AppItem, query: &str) -> Option<u32> {
    let program = app.id.rsplit_once('\\').map(|(_, file)| file);
    let typed = program.and_then(|file| score(file, query)).filter(|s| *s <= 10).map(|s| s + 5);
    score(&app.name, query).into_iter().chain(typed).min()
}

/// A path's last part, and the folder it is in.
pub fn split_path(path: &str) -> (&str, &str) {
    path.rsplit_once('\\').map_or((path, ""), |(dir, name)| (name, dir))
}

/// The path that was typed or pasted, as "C:\folder\name", or `None` when it is
/// no path. "Copy as path" in Explorer puts quotes around it.
///
/// Only paths on a drive: just looking whether "\\server\file" is there would
/// sign in to that server.
pub fn typed_path(text: &str) -> Option<String> {
    let path = text.trim().trim_matches('"').trim().replace('/', "\\");
    let b = path.as_bytes();
    if !(b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
        return None;
    }
    let rest = path[3..].trim_end_matches('\\');
    // What no file's name can have.
    if rest.contains(|c: char| c.is_control() || "<>:\"|?*".contains(c)) {
        return None;
    }
    Some(format!("{}{rest}", &path[..3]))
}

/// What a typed path opens.
fn found_at(path: &str) -> Found {
    let (name, dir) = match split_path(path) {
        // A whole drive.
        ("", _) => (path, ""),
        both => both,
    };
    Found { name: name.into(), detail: short_folder(dir), target: Target::File(path.into()) }
}

/// A folder with its middle left out: the drive and the last two names.
fn short_folder(dir: &str) -> String {
    let parts: Vec<&str> = dir.split('\\').collect();
    match parts.as_slice() {
        [drive, _, .., a, b] => format!("{drive}\\…\\{a}\\{b}"),
        _ => dir.to_string(),
    }
}

/// Common requests in the UI language. Use exact phrases so a short
/// fragment does not crowd apps or files out of the list.
fn local_page(lang: Lang, query: &str) -> Option<&'static str> {
    if lang == Lang::En {
        return None;
    }
    let mut q = query.trim().to_lowercase();
    if lang == Lang::Tr {
        q = q.replace("i\u{307}", "i");
    }
    match (lang, q.as_str()) {
        (Lang::Tr, "program kaldır") => Some("Installed apps"),
        (Lang::Tr, "ekran çözünürlüğü") => Some("Display"),
        (Lang::Tr, "koyu mod") => Some("Colors"),
        (Lang::Tr, "duvar kağıdı") => Some("Background"),
        (Lang::Tr, "ses çıkışı") => Some("Sound"),
        (Lang::Tr, "kablosuz ağ") => Some("Wi-Fi"),
        (Lang::Tr, "pil tasarrufu") => Some("Power and battery"),
        (Lang::Tr, "yazı boyutu") => Some("Text size"),
        (Lang::Tr, "saat dilimi") => Some("Date and time"),
        _ => None,
    }
}

/// The results for `query`, the best first. `files` are paths that already
/// match, the newest first.
pub fn rank(apps: &[AppItem], files: &[String], query: &str) -> Vec<Found> {
    rank_in(apps, files, query, crate::i18n::current())
}

fn rank_in(apps: &[AppItem], files: &[String], query: &str, lang: Lang) -> Vec<Found> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    // A path is that file or nothing: no guesses, and no row that would send
    // it to the web.
    if let Some(path) = typed_path(query) {
        return files.iter().filter(|f| **f == path).map(|f| found_at(f)).collect();
    }
    let of_apps = apps.iter().filter_map(|a| {
        let s = app_score(a, query)?;
        Some((s, Found { name: a.name.clone(), detail: k!("App").into(), target: Target::App(a.id.clone()) }))
    });
    let local = local_page(lang, query);
    let of_pages = PAGES.iter().filter_map(|p| {
        // What it is also called counts a little less than its name.
        // Its name in the language shown, or in English.
        let named = score(tr(p.name), query).into_iter().chain(score(p.name, query)).min();
        let alias = if local == Some(p.name) { Some(5) } else { None };
        let s = named.into_iter().chain(alias).min()
            .or_else(|| p.also.split(',').filter_map(|w| score(w, query)).min().map(|s| s + 5))?;
        Some((s + PAGE_AFTER, Found { name: p.name.into(), detail: k!("Settings").into(), target: Target::Page(p.address) }))
    });
    let of_tools = TOOLS.iter().filter_map(|p| {
        let named = score(tr(p.name), query).into_iter().chain(score(p.name, query)).min();
        let s = named.or_else(|| p.also.split(',').filter_map(|w| score(w, query)).min().map(|s| s + 5))?;
        // Looked for last: some are missing from some Windows.
        pages::tool_path(p.address)?;
        Some((s + PAGE_AFTER, Found { name: p.name.into(), detail: k!("Windows tool").into(), target: Target::Page(p.address) }))
    });
    let mut seen: HashMap<String, usize> = HashMap::new();
    let of_files = files.iter().filter_map(|path| {
        let (name, dir) = split_path(path);
        let times = seen.entry(name.to_lowercase()).or_default();
        *times += 1;
        // A file's whole name is no better than the start of an app's.
        let s = score(name, query).unwrap_or(40).max(10);
        (*times <= SAME_NAME).then(|| (s + FILE_AFTER, Found { name: name.into(), detail: short_folder(dir), target: Target::File(path.clone()) }))
    });
    let mut all: Vec<(u32, Found)> = of_apps.chain(of_pages).chain(of_tools).chain(of_files).collect();
    // Equals keep their order (files: the newest first).
    all.sort_by_key(|(s, _)| *s);
    let web = Found { name: trf("Search the web for “{}”", &[&query]), detail: String::new(), target: Target::Web(query.into()) };
    let answer = calc::answer(query).map(|a| Found { name: format!("= {a}"), detail: k!("Copy").into(), target: Target::Answer(a) });
    answer.into_iter().chain(all.into_iter().map(|(_, f)| f).take(MOST)).chain([web]).collect()
}

/// `found` with each app's open windows below it.
pub fn with_windows(found: Vec<Found>, windows: &HashMap<String, running::Open>) -> Vec<Found> {
    let mut out = Vec::with_capacity(found.len());
    for f in found {
        let open = match &f.target {
            Target::App(id) => windows.get(id),
            _ => None,
        };
        out.push(f);
        let rows = open.into_iter().flat_map(|o| &o.listed);
        out.extend(rows.map(|(h, title)| Found { name: title.clone(), detail: String::new(), target: Target::Window(*h) }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> AppItem {
        AppItem { name: name.into(), id: format!("id-{name}") }
    }

    #[test]
    fn turkish_names_are_found_typed_in_either_case() {
        for (name, typed) in [("İpuçları", "ipuçları"), ("IŞIK", "ışık"), ("Işık", "IŞIK"), ("ısı", "ISI")] {
            assert_eq!(score(name, typed), Some(0), "{name} {typed}");
        }
        assert_eq!(score("İş Bankası", "iş"), Some(10));
        assert_eq!(rank(&[app("İpuçları")], &[], "ipuç")[0].name, "İpuçları");
    }

    #[test]
    fn the_closer_the_name_the_better_the_score() {
        let s = |q| score("Visual Studio Code", q);
        assert_eq!(s("visual studio code"), Some(0));
        assert!(s("vis") < s("code") && s("code") < s("vsc") && s("vsc") < s("udio"));
        assert!(s("stu co").is_some());
        assert_eq!((s("xyz"), s(""), s("  ")), (None, None, None));
        // Two letters somewhere inside are no match.
        assert_eq!(s("di"), None);
    }

    #[test]
    fn a_sum_is_answered_first_and_words_are_not() {
        let r = rank(&[app("Calculator")], &[], "6*7");
        assert_eq!((r[0].name.as_str(), &r[0].target), ("= 42", &Target::Answer("42".into())));
        assert!(rank(&[app("Calculator")], &[], "calc").iter().all(|f| !matches!(f.target, Target::Answer(_))));
    }

    #[test]
    fn letters_beyond_english_match_too() {
        assert_eq!(score("Éditeur", "éd"), Some(10));
        assert_eq!(score("ক্যালকুলেটর", "ক্যাল"), Some(10));
    }

    #[test]
    fn an_app_stands_before_a_file_of_the_same_name_and_the_web_is_last() {
        let files = ["D:\\a\\notes.txt".to_string(), "D:\\b\\Notepad guide.pdf".to_string()];
        let r = rank(&[app("Paint"), app("Notepad")], &files, "note");
        let kinds: Vec<&str> = r.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(kinds, ["Notepad", "notes.txt", "Notepad guide.pdf", "Search the web for “note”"]);
        assert_eq!(r[1].detail, "D:\\a");
    }

    #[test]
    fn files_of_one_name_dont_push_out_the_settings_page() {
        let files: Vec<String> = (0..20).map(|i| format!("D:\\{i}\\Bluetooth")).collect();
        let r = rank(&[], &files, "bluetooth");
        assert_eq!(r[0].target, Target::Page("ms-settings:bluetooth"));
        assert_eq!(r.iter().filter(|f| f.name == "Bluetooth").count(), 2);
    }

    #[test]
    fn long_folders_keep_their_ends() {
        assert_eq!(short_folder("D:\\a"), "D:\\a");
        assert_eq!(short_folder("D:\\a\\b"), "D:\\a\\b");
        assert_eq!(short_folder("D:\\a\\b\\c\\d"), "D:\\…\\c\\d");
    }

    #[test]
    fn settings_pages_are_found_by_what_people_call_them() {
        let first = |q: &str| rank(&[], &[], q)[0].target.clone();
        assert_eq!(first("bluetooth"), Target::Page("ms-settings:bluetooth"));
        assert_eq!(first("wifi"), Target::Page("ms-settings:network-wifi"));
        assert_eq!(first("uninstall"), Target::Page("ms-settings:appsfeatures"));
        assert_eq!(first("microphone"), Target::Page(crate::taskbar::tray::MIC_SETTINGS));
    }

    #[test]
    fn windows_tools_are_found_by_name_and_by_what_people_type() {
        let first = |q: &str| rank_in(&[], &[], q, Lang::En)[0].clone();
        for (typed, address) in [
            ("device manager", "devmgmt.msc"),
            ("devmgmt", "devmgmt.msc"),
            ("disk management", "diskmgmt.msc"),
            ("environment variables", "SystemPropertiesAdvanced.exe"),
            ("windows features", "OptionalFeatures.exe"),
            ("add or remove programs", "ms-settings:appsfeatures"),
            ("ncpa.cpl", "ncpa.cpl"),
        ] {
            assert_eq!(first(typed).target, Target::Page(address), "{typed}");
        }
        assert_eq!(first("device manager").detail, "Windows tool");
    }

    #[test]
    fn an_app_is_found_by_its_programs_name() {
        let regedit = AppItem { name: "Registry Editor".into(), id: r"{F38BF404}\regedit.exe".into() };
        let store = AppItem { name: "Photos".into(), id: "Microsoft.Photos_8wek!App".into() };
        let apps = [regedit, store];
        assert_eq!(rank_in(&apps, &[], "regedit", Lang::En)[0].name, "Registry Editor");
        assert_eq!(app_score(&apps[0], "exe"), None, "not by what every program has");
        assert_eq!(app_score(&apps[1], "wek"), None);
    }

    #[test]
    fn nothing_typed_finds_nothing_and_long_lists_are_cut() {
        assert!(rank(&[app("Paint")], &[], " ").is_empty());
        let many: Vec<AppItem> = (0..40).map(|i| app(&format!("Paint {i}"))).collect();
        assert_eq!(rank(&many, &[], "paint").len(), MOST + 1);
    }

    #[test]
    fn a_path_is_known_however_it_was_copied() {
        let same = Some("C:\\My files\\a.pdf".to_string());
        for typed in ["C:\\My files\\a.pdf", "C:/My files/a.pdf", " \"C:\\My files\\a.pdf\" ", "C:\\My files\\a.pdf\\"] {
            assert_eq!(typed_path(typed), same, "{typed}");
        }
        assert_eq!(typed_path("d:/"), Some("d:\\".into()));
    }

    #[test]
    fn other_words_and_other_computers_are_no_path() {
        for typed in ["", "c", "C:", "C:a.txt", "report.pdf", "6/2", "\\\\server\\a.txt", "//server/a.txt", "\\\\?\\C:\\a.txt", "\\\\.\\C:", "https://a.com/b", "file:///C:/a.txt", "C:\\a.txt C:\\b.txt", "C:\\a*.txt"] {
            assert_eq!(typed_path(typed), None, "{typed}");
        }
    }

    #[test]
    fn a_typed_path_finds_that_file_alone_and_never_the_web() {
        let path = "C:\\a\\b\\c\\report.pdf".to_string();
        let r = rank(&[app("Report")], std::slice::from_ref(&path), "\"C:/a/b/c/report.pdf\"");
        assert_eq!(r, [Found { name: "report.pdf".into(), detail: "C:\\…\\b\\c".into(), target: Target::File(path) }]);
        assert_eq!(rank(&[app("Report")], &[], "C:\\a\\report.pdf"), []);
        assert_eq!(rank(&[], &["C:\\".into()], "C:\\")[0].name, "C:\\");
    }

    #[test]
    fn a_path_splits_into_name_and_folder() {
        assert_eq!(split_path("C:\\a\\b.txt"), ("b.txt", "C:\\a"));
        assert_eq!(split_path("b.txt"), ("b.txt", ""));
    }

    #[test]
    fn tr_phrases_open_the_expected_settings_pages() {
        let page = |q| rank_in(&[], &[], q, Lang::Tr)[0].target.clone();
        assert_eq!(page("program kaldır"), Target::Page("ms-settings:appsfeatures"));
        assert_eq!(page("ekran çözünürlüğü"), Target::Page("ms-settings:display"));
        assert_eq!(page("saat dilimi"), Target::Page("ms-settings:dateandtime"));
    }

    #[test]
    fn an_exact_app_match_stays_ahead_of_a_local_settings_alias() {
        let r = rank_in(&[app("Koyu Mod")], &[], "  KOYU MOD ", Lang::Tr);
        assert!(matches!(r[0].target, Target::App(_)));
        assert_eq!(r[1].target, Target::Page("ms-settings:colors"));
        assert_eq!(r.last().unwrap().target, Target::Web("KOYU MOD".into()));
        assert_eq!(local_page(Lang::En, "koyu mod"), None);
        assert_eq!(local_page(Lang::Tr, "koyu"), None);
        assert_eq!(local_page(Lang::Tr, "SAAT DİLİMİ"), Some("Date and time"));
    }
}
