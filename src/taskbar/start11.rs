//! Start menus of other programs, and Windows' own when it is left-aligned,
//! open at the screen's left edge, far from the dock. When one appears on a
//! monitor with our dock, it is moved to the middle, against the dock. An
//! out-of-context event hook, so nothing is polled.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, FindWindowExW, GetClassNameW, GetWindowRect, IsWindowVisible, OBJID_WINDOW, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    SetWindowPos, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
};
use windows::core::PCWSTR;

/// How near the left edge a menu counts as not yet moved. Its flyouts open
/// further right and are left alone.
const LEFT_EDGE: i32 = 60;

/// Listens for the menu. Call once, on a thread with a message loop.
pub fn watch() {
    for event in [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_SHOW] {
        let hook = unsafe { SetWinEventHook(event, event, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) };
        if hook.is_invalid() {
            crate::log::debug("taskbar: Start menu hook failed");
        }
    }
}

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, _: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object == OBJID_WINDOW.0 && child == 0 && !hwnd.is_invalid() {
        place(hwnd);
    }
}

fn place(hwnd: HWND) {
    let mut menu = RECT::default();
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { GetWindowRect(hwnd, &mut menu) }.is_err() {
        return;
    }
    let (w, h) = (menu.right - menu.left, menu.bottom - menu.top);
    // The cheap checks come first: most shown windows end here.
    if !is_menu_sized(w, h) {
        return;
    }
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return;
    }
    let screen = info.rcMonitor;
    // StartAllBack's and Open-Shell's classic menus are centred wherever they
    // open; others only from the left edge.
    let class = class_of(hwnd);
    let classic = class == "DV2ControlHost" || class == "OpenShell.CMenuContainer";
    if (!classic && menu.left - screen.left >= LEFT_EDGE) || !is_start_menu(&crate::taskbar::winwatch::process_of(hwnd).1, &class) {
        return;
    }
    // No dock on this monitor: the menu's own place stays.
    let Some(dock) = dock_on(screen) else { return };
    let (x, y) = position((w, h), screen, dock);
    let _ = unsafe { SetWindowPos(hwnd, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
}

fn dock_on(screen: RECT) -> Option<RECT> {
    let mut after = None;
    while let Ok(bar) = unsafe { FindWindowExW(None, after, crate::taskbar::bar::CLASS, PCWSTR::null()) } {
        after = Some(bar);
        let mut r = RECT::default();
        if unsafe { IsWindowVisible(bar) }.as_bool() && unsafe { GetWindowRect(bar, &mut r) }.is_ok() {
            let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            if cx >= screen.left && cx < screen.right && cy >= screen.top && cy < screen.bottom {
                return Some(r);
            }
        }
    }
    None
}

fn is_menu_sized(w: i32, h: i32) -> bool {
    (350..=1200).contains(&w) && h >= 400
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) }.max(0) as usize;
    String::from_utf16_lossy(&buf[..len])
}

/// Windows' own menu, Start11's (without its settings window), or one that
/// lives in Explorer and is known by its window class: Open-Shell's, and the
/// classic menu StartAllBack and StartIsBack are expected to use.
pub(super) fn is_start_menu(path: &str, class: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or_default().to_ascii_lowercase();
    name == "startmenuexperiencehost.exe"
        || ((name.starts_with("start11") || name.starts_with("start10")) && !name.contains("config"))
        || class == "OpenShell.CMenuContainer"
        || class == "DV2ControlHost"
}

/// Centred on the screen, above a bottom dock or below a top one.
fn position((w, h): (i32, i32), screen: RECT, dock: RECT) -> (i32, i32) {
    let x = screen.left + (screen.right - screen.left - w) / 2;
    let bottom_dock = dock.top + dock.bottom > screen.top + screen.bottom;
    let y = if bottom_dock { dock.top - h } else { dock.bottom };
    (x, y.min(screen.bottom - h).max(screen.top))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };

    #[test]
    fn menu_stands_on_a_bottom_dock() {
        let dock = RECT { left: 760, top: 1022, right: 1160, bottom: 1080 };
        assert_eq!(position((478, 590), SCREEN, dock), (721, 432));
    }

    #[test]
    fn menu_hangs_from_a_top_dock() {
        let dock = RECT { left: 760, top: 0, right: 1160, bottom: 58 };
        assert_eq!(position((478, 590), SCREEN, dock), (721, 58));
    }

    #[test]
    fn only_start_menus_count() {
        assert!(is_start_menu(r"C:\Program Files (x86)\Stardock\Start11\Start11_64.exe", ""));
        assert!(is_start_menu(r"C:\Windows\SystemApps\x\StartMenuExperienceHost.exe", ""));
        assert!(is_start_menu(r"C:\Windows\explorer.exe", "OpenShell.CMenuContainer"));
        assert!(is_start_menu(r"C:\Windows\explorer.exe", "DV2ControlHost"));
        assert!(!is_start_menu(r"C:\Program Files (x86)\Stardock\Start11\Start11Config.exe", ""));
        assert!(!is_start_menu(r"C:\Windows\explorer.exe", "CabinetWClass"));
    }
}
