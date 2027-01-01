//! The apps installed lately. Windows doesn't say when an app came, so it is
//! read from what an installation leaves: a program's shortcut in the Start
//! menu's folders, and the folder a Store app keeps its data in (its package
//! is dated anew with each update).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

use crate::i18n::fold;
use crate::search::AppItem;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// This long an app counts as new.
const NEW_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// As many are kept.
const MOST: usize = 6;
/// Folders in folders, no deeper: a link that leads back would never end.
const DEEPEST: usize = 4;

/// The ids of the apps that came lately, the newest first. Reads a few
/// hundred file dates: not on the UI thread.
pub fn read(apps: &[AppItem]) -> Vec<String> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let mut shortcuts = HashMap::new();
    for root in [env("ProgramData"), env("APPDATA")].into_iter().flatten() {
        note_shortcuts(&root.join("Microsoft\\Windows\\Start Menu\\Programs"), DEEPEST, &mut shortcuts);
    }
    let packages = env("LOCALAPPDATA").map(|p| p.join("Packages"));
    let since = |app: &AppItem| match app.id.split_once('!') {
        Some((family, _)) => created(&packages.as_ref()?.join(family)),
        None => shortcuts.get(&fold(&app.name)).copied(),
    };
    newest(apps, since, SystemTime::now(), windows_installed())
}

fn created(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.created().ok()
}

/// The names of the shortcuts below `dir`, and when each was made.
fn note_shortcuts(dir: &Path, deeper: usize, out: &mut HashMap<String, SystemTime>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(kind) = e.file_type() else { continue };
        let path = e.path();
        if kind.is_dir() && deeper > 0 {
            note_shortcuts(&path, deeper - 1, out);
        } else if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
            && let (Some(name), Ok(at)) = (path.file_stem(), e.metadata().and_then(|m| m.created()))
        {
            out.insert(fold(&name.to_string_lossy()), at);
        }
    }
}

/// When Windows itself was installed: everything that came with it is as new.
fn windows_installed() -> SystemTime {
    let (mut at, mut len) = (0u32, 4u32);
    let read = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"), w!("InstallDate"), RRF_RT_REG_DWORD, None, Some((&raw mut at).cast()), Some(&mut len)) };
    if read.is_err() { UNIX_EPOCH } else { UNIX_EPOCH + Duration::from_secs(at.into()) }
}

/// Installers also leave links to websites and to their own removal.
fn is_app(app: &AppItem) -> bool {
    let name = fold(&app.name);
    !app.id.starts_with("http") && !["uninstall", "readme", "release notes", "website", "manual"].iter().any(|w| name.contains(w))
}

fn newest(apps: &[AppItem], since: impl Fn(&AppItem) -> Option<SystemTime>, now: SystemTime, windows: SystemTime) -> Vec<String> {
    let first = (now - NEW_FOR).max(windows + DAY);
    let mut found: Vec<(SystemTime, &AppItem)> = apps.iter().filter(|a| is_app(a)).filter_map(|a| Some((since(a)?, a))).filter(|(at, _)| *at >= first).collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().take(MOST).map(|(_, a)| a.id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> AppItem {
        AppItem { name: name.into(), id: name.to_lowercase() }
    }

    #[test]
    fn the_newest_come_first_and_old_ones_not_at_all() {
        let now = UNIX_EPOCH + DAY * 20_000;
        let ages = HashMap::from([("Editor", 3), ("Game", 1), ("Old", 90), ("Uninstall Game", 1)]);
        let since = |a: &AppItem| ages.get(a.name.as_str()).map(|d| now - DAY * *d);
        let apps = ["Editor", "Old", "Game", "Uninstall Game", "Unknown"].map(app);
        assert_eq!(newest(&apps, since, now, UNIX_EPOCH), ["game", "editor"]);
        // On a PC set up five days ago, only what came after that day is new.
        let ages = HashMap::from([("Editor", 5), ("Game", 2)]);
        let since = |a: &AppItem| ages.get(a.name.as_str()).map(|d| now - DAY * *d);
        assert_eq!(newest(&apps, since, now, now - DAY * 5), ["game"]);
        let many: Vec<AppItem> = (0..20).map(|i| app(&format!("a{i}"))).collect();
        assert_eq!(newest(&many, |_| Some(now), now, UNIX_EPOCH).len(), MOST);
    }

    /// Live check (run with --ignored): how many, and how long it takes.
    #[test]
    #[ignore]
    fn live_new_apps_are_found() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        let apps: Vec<AppItem> = crate::search::shell::app_list().into_iter().map(|(name, id)| AppItem { name, id }).collect();
        let t = std::time::Instant::now();
        let new = read(&apps);
        println!("{} of {} apps are new, in {} ms", new.len(), apps.len(), t.elapsed().as_millis());
    }
}
