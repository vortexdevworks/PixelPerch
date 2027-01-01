//! "Hide Windows' banners": turns `ShowBanner` off for every app Windows knows
//! while PixelPerch runs, and puts it back. What was there before is written to
//! `data\banners.json` first, so a run that ended badly loses nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_ENUMERATE_SUB_KEYS, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use crate::controls::registry::{read_number, write_number};
use crate::{kept, log};

const SETTINGS: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";

/// App id to the `ShowBanner` it had (None: no value, which means on).
type Record = BTreeMap<String, Option<u32>>;

fn record_file(data: &Path) -> PathBuf {
    data.join("banners.json")
}

/// Whether this app's banners are off because of us, not the person.
pub fn hidden_by_us(aumid: &str) -> bool {
    kept::try_load::<Record>(&record_file(&crate::config::data_dir())).is_ok_and(|r| r.contains_key(aumid))
}

/// Hides every app's banners, or gives them back.
pub fn sync(hide: bool) {
    // Tests never touch this PC's settings.
    if cfg!(test) {
        return;
    }
    let data = crate::config::data_dir();
    if hide { hide_all(&data) } else { restore(&data) }
}

fn hide_all(data: &Path) {
    let file = record_file(data);
    let mut record: Record = match kept::try_load(&file) {
        Ok(r) => r,
        // Without the old values nothing is changed.
        Err(e) => return log::debug(&format!("banners: {e}")),
    };
    let mut off = Vec::new();
    let mut grew = false;
    for app in apps() {
        let now = show_banner(&app);
        if now == Some(0) {
            continue;
        }
        if !record.contains_key(&app) {
            record.insert(app.clone(), now);
            grew = true;
        }
        off.push(app);
    }
    if grew && let Err(e) = kept::save(&file, &record) {
        return log::debug(&format!("banners: {e}"));
    }
    for app in off {
        set(&app, 0);
    }
}

/// Puts back what `hide_all` changed, from the record in this data folder.
pub fn restore(data: &Path) {
    let file = record_file(data);
    if !file.exists() {
        return;
    }
    let Ok(record) = kept::try_load::<Record>(&file) else { return };
    let mut all = true;
    for (app, before) in &record {
        // Still ours to undo only while it is off.
        if show_banner(app) == Some(0) {
            all &= set(app, before.unwrap_or(1));
        }
    }
    if all {
        let _ = std::fs::remove_file(file);
    }
}

fn key_of(app: &str) -> HSTRING {
    HSTRING::from(format!(r"{SETTINGS}\{app}"))
}

fn show_banner(app: &str) -> Option<u32> {
    let key = key_of(app);
    read_number(PCWSTR(key.as_ptr()), w!("ShowBanner"))
}

fn set(app: &str, value: u32) -> bool {
    let key = key_of(app);
    write_number(PCWSTR(key.as_ptr()), w!("ShowBanner"), value).map_err(|e| log::debug(&format!("banners: {app}: {e}"))).is_ok()
}

/// The apps Windows keeps notification settings for.
fn apps() -> Vec<String> {
    let mut out = Vec::new();
    let root_name = HSTRING::from(SETTINGS);
    let mut root = HKEY::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(root_name.as_ptr()), None, KEY_ENUMERATE_SUB_KEYS, &mut root) } != ERROR_SUCCESS {
        return out;
    }
    for i in 0.. {
        let mut name = [0u16; 256];
        let mut len = name.len() as u32;
        if unsafe { RegEnumKeyExW(root, i, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) } != ERROR_SUCCESS {
            break;
        }
        let app = String::from_utf16_lossy(&name[..len as usize]);
        if crate::taskbar::pins::valid_app_id(&app) {
            out.push(app);
        }
    }
    unsafe {
        let _ = RegCloseKey(root);
    }
    out
}
