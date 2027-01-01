//! Start with Windows: a task that runs at sign-in, ahead of the programs in
//! "Run", which Windows holds back for a while. Where the task can't be made,
//! a per-user "Run" entry pointing at this exe.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegDeleteKeyValueW, RegDeleteValueW,
    RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::{PCWSTR, w};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const VALUE: PCWSTR = w!("PixelPerch");
const TASK: &str = "PixelPerch";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The Run value for `exe`: the quoted path and a flag to distinguish sign-in from a click.
pub fn run_command(exe: &Path) -> String {
    format!("\"{}\" {}", exe.display(), crate::launch::SIGN_IN)
}

/// Whether the Run entry must change to match `want` (None = no entry).
pub fn needs_update(current: &Option<String>, want: &Option<String>) -> bool {
    current != want
}

/// Makes Windows start this exe at sign-in, or stop doing so. `schtasks` takes
/// a moment, so it runs on a thread of its own.
pub fn apply(enabled: bool) -> windows::core::Result<()> {
    if crate::store::STORE {
        crate::store::start_with_windows(enabled);
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
    std::thread::Builder::new()
        .name("autostart".into())
        .spawn(move || {
            let task = if enabled {
                create_task(&exe)
            } else {
                delete_task();
                false
            };
            // One of the two starts it, never both.
            if let Err(e) = set_run(enabled && !task, &exe) {
                crate::log::debug(&format!("autostart: {e}"));
            }
        })
        .map(|_| ())
        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))
}

/// Writes only when it differs, so moving the exe re-points it.
fn set_run(enabled: bool, exe: &Path) -> windows::core::Result<()> {
    let want = enabled.then(|| run_command(exe));
    let current = read();
    if !needs_update(&current, &want) {
        return Ok(());
    }
    unsafe {
        let mut key = HKEY::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_SET_VALUE | KEY_QUERY_VALUE, &mut key).ok()?;
        let res = match &want {
            Some(cmd) => {
                let wide: Vec<u8> = cmd.encode_utf16().chain([0]).flat_map(|u| u.to_le_bytes()).collect();
                RegSetValueExW(key, VALUE, None, REG_SZ, Some(&wide)).ok()
            }
            None => RegDeleteValueW(key, VALUE).ok(),
        };
        let _ = RegCloseKey(key);
        res
    }
}

fn schtasks(args: &[&str]) -> bool {
    Command::new("schtasks").args(args).creation_flags(CREATE_NO_WINDOW).output().is_ok_and(|o| o.status.success())
}

/// The task is for this user alone, and runs elevated as the app itself does.
fn create_task(exe: &Path) -> bool {
    let (Ok(domain), Ok(name)) = (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) else { return false };
    let xml = task_xml(exe, &format!("{domain}\\{name}"));
    // schtasks reads UTF-16, which keeps Turkish letters in paths.
    let bytes: Vec<u8> = std::iter::once(0xFEFF).chain(xml.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    let file = std::env::temp_dir().join("pixelperch-task.xml");
    let Some(path) = file.to_str() else { return false };
    let made = std::fs::write(&file, bytes).is_ok() && schtasks(&["/Create", "/F", "/TN", TASK, "/XML", path]);
    let _ = std::fs::remove_file(&file);
    made
}

fn delete_task() {
    schtasks(&["/Delete", "/F", "/TN", TASK]);
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// No delay, ordinary priority (a task's own default is lower), on battery
/// too, and never ended for running long.
fn task_xml(exe: &Path, user: &str) -> String {
    let (user, exe, flag) = (escape(user), escape(&exe.display().to_string()), crate::launch::SIGN_IN);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers><LogonTrigger><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command><Arguments>{flag}</Arguments></Exec></Actions>
</Task>"#
    )
}

const WINLOGON: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon");
const USERINIT: PCWSTR = w!("Userinit");

/// `Userinit` with our entry added or taken out; Windows' own entries stay.
/// `None`: not a value we understand, so leave it alone.
fn userinit_with(current: &str, ours: Option<&str>) -> Option<String> {
    let mut parts: Vec<&str> =
        current.split(',').filter(|p| !p.trim().is_empty() && !p.to_ascii_lowercase().contains("pixelperch")).collect();
    if !parts.iter().any(|p| p.to_ascii_lowercase().contains("userinit.exe")) {
        return None;
    }
    parts.extend(ours);
    Some(parts.join(",") + ",")
}

/// Adds or removes the early start. Writes only when it differs.
pub fn apply_early(enabled: bool) -> windows::core::Result<()> {
    let fail = |m: &str| windows::core::Error::new(windows::core::HRESULT(-1), m);
    let exe = std::env::current_exe().map_err(|e| fail(&e.to_string()))?;
    let path = exe.display().to_string();
    if enabled && path.contains(',') {
        return Err(fail("the path has a comma"));
    }
    let mut buf = [0u16; 2048];
    let mut len = (buf.len() * 2) as u32;
    unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, WINLOGON, USERINIT, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len)) }.ok()?;
    let current = String::from_utf16_lossy(&buf[..(len as usize / 2).saturating_sub(1)]);
    let ours = format!("{} {}", run_command(&exe), crate::launch::EARLY);
    // Not ours to touch when off and never set.
    if !enabled && !current.to_ascii_lowercase().contains("pixelperch") {
        return Ok(());
    }
    let want = userinit_with(&current, enabled.then_some(ours.as_str())).ok_or_else(|| fail("unexpected Userinit"))?;
    if want == current {
        return Ok(());
    }
    let wide: Vec<u8> = want.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    unsafe {
        let mut key = HKEY::default();
        RegOpenKeyExW(HKEY_LOCAL_MACHINE, WINLOGON, None, KEY_SET_VALUE, &mut key).ok()?;
        let res = RegSetValueExW(key, USERINIT, None, REG_SZ, Some(&wide)).ok();
        let _ = RegCloseKey(key);
        res?;
    }
    // Turned on anew: forget an earlier failed try.
    if enabled {
        let _ = std::fs::remove_file(crate::config::data_dir().join("early-start.guard"));
    }
    Ok(())
}

/// When the app is removed from this PC.
pub fn remove() -> windows::core::Result<()> {
    if !crate::store::STORE {
        if let Err(e) = apply_early(false) {
            crate::log::debug(&format!("early start: {e}"));
        }
        delete_task();
    }
    if read().is_none() {
        return Ok(());
    }
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE) }.ok()
}

fn read() -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len))
    };
    if r.is_err() {
        return None;
    }
    let n = (len as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..n]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_command_quotes_the_path_and_marks_the_launch_as_sign_in() {
        assert_eq!(run_command(Path::new(r"E:\My Apps\pixelperch.exe")), r#""E:\My Apps\pixelperch.exe" --startup"#);
    }

    #[test]
    fn an_enabled_entry_written_by_the_older_version_is_updated() {
        let path = Path::new(r"E:\My Apps\pixelperch.exe");
        let old = Some(format!("\"{}\"", path.display()));
        let new = Some(run_command(path));
        assert!(needs_update(&old, &new));
        assert!(!needs_update(&new, &new));
    }

    #[test]
    fn needs_update_only_when_entry_differs() {
        let want = Some("\"a\"".to_string());
        assert!(!needs_update(&want, &want));
        assert!(needs_update(&None, &want));
        assert!(needs_update(&Some("\"old\"".into()), &want));
        assert!(needs_update(&want, &None));
        assert!(!needs_update(&None, &None));
    }
}
