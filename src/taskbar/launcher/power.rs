//! What Start's power menu does. Windows asks open programs first, as when
//! its own Start is used, so unsaved work can still stop a shutdown.

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Lock,
    Sleep,
    Hibernate,
    ShutDown,
    Restart,
    SignOut,
}

impl Power {
    /// In English: translate it with `tr` where it is shown.
    pub fn name(self) -> &'static str {
        match self {
            Power::Lock => k!("Lock"),
            Power::Sleep => k!("Sleep"),
            Power::Hibernate => k!("Hibernate"),
            Power::ShutDown => k!("Shut down"),
            Power::Restart => k!("Restart"),
            Power::SignOut => k!("Sign out"),
        }
    }

    pub fn glyph(self) -> char {
        match self {
            Power::Lock => '\u{E72E}',
            Power::Sleep => '\u{E708}',
            Power::Hibernate => '\u{E823}',
            Power::ShutDown => '\u{E7E8}',
            Power::Restart => '\u{E777}',
            Power::SignOut => '\u{F3B1}',
        }
    }
}

/// What this PC can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Can {
    /// Sleeps the old way: everything but the memory goes off.
    pub sleep: bool,
    /// Sleeps the new way ("Modern Standby"): it does so whenever its screen
    /// is off.
    pub standby: bool,
    pub hibernate: bool,
}

pub fn can() -> Can {
    let mut c = SYSTEM_POWER_CAPABILITIES::default();
    // SAFETY: Windows fills in the struct it is given.
    if unsafe { GetPwrCapabilities(&mut c) } == 0 {
        return Can::default();
    }
    let on = |v: u8| v != 0;
    Can {
        sleep: on(c.SystemS1) || on(c.SystemS2) || on(c.SystemS3),
        standby: on(c.AoAc),
        hibernate: on(c.SystemS4) && on(c.HiberFilePresent),
    }
}

/// The menu's lines, in Windows' order.
pub fn offered(can: Can) -> Vec<Power> {
    let mut out = vec![Power::Lock];
    if can.sleep || can.standby {
        out.push(Power::Sleep);
    }
    if can.hibernate {
        out.push(Power::Hibernate);
    }
    out.extend([Power::ShutDown, Power::Restart]);
    out
}

/// Tests must never turn off the PC they run on.
#[cfg(test)]
pub fn run(p: Power, _hwnd: HWND) {
    panic!("a test asked for {p:?}");
}

/// Does it. `hwnd` is one of our windows, for turning the screen off.
#[cfg(not(test))]
pub fn run(p: Power, hwnd: HWND) {
    if let Err(e) = really::run(p, hwnd) {
        crate::log::debug(&format!("start: {p:?} failed: {e}"));
    }
}

#[cfg(not(test))]
mod really {
    use std::time::Duration;

    use windows::Win32::Foundation::{CloseHandle, ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE, HWND, LPARAM, WPARAM};
    use windows::Win32::Security::{AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY};
    use windows::Win32::System::Power::SetSuspendState;
    use windows::Win32::System::Shutdown::{
        EWX_HYBRID_SHUTDOWN, EWX_LOGOFF, EWX_POWEROFF, EWX_REBOOT, EWX_SHUTDOWN, EXIT_WINDOWS_FLAGS, ExitWindowsEx, LockWorkStation, SHTDN_REASON_FLAG_PLANNED,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND};
    use windows::core::{Error, Result};

    use super::Power;

    /// `SC_MONITORPOWER`: off, not only dimmed.
    const SCREEN_OFF: isize = 2;
    /// The click that asked for sleep is over by then: its end would turn the
    /// screen on again.
    const LET_GO: Duration = Duration::from_millis(700);

    pub fn run(p: Power, hwnd: HWND) -> Result<()> {
        match p {
            Power::Lock => unsafe { LockWorkStation() },
            Power::SignOut => leave(EWX_LOGOFF),
            Power::Restart => leave(EWX_REBOOT),
            // As Windows' own: a quick start next time, where that is on.
            Power::ShutDown => leave(EWX_SHUTDOWN | EWX_POWEROFF | EWX_HYBRID_SHUTDOWN),
            Power::Sleep if !super::can().sleep => stand_by(hwnd),
            Power::Sleep => suspend(false),
            Power::Hibernate => suspend(true),
        }
    }

    fn leave(how: EXIT_WINDOWS_FLAGS) -> Result<()> {
        // Signing out needs no permission.
        if how != EWX_LOGOFF {
            may_shut_down()?;
        }
        unsafe { ExitWindowsEx(how, SHTDN_REASON_FLAG_PLANNED) }
    }

    /// Returns once the PC is awake again, so not on the UI thread.
    fn suspend(hibernate: bool) -> Result<()> {
        may_shut_down()?;
        std::thread::spawn(move || {
            if unsafe { SetSuspendState(u8::from(hibernate), 0, 0) } == 0 {
                crate::log::debug(&format!("start: sleeping (hibernate {hibernate}) failed: {}", Error::from_thread()));
            }
        });
        Ok(())
    }

    /// Newer laptops have no call for sleep: they do so with the screen off.
    fn stand_by(hwnd: HWND) -> Result<()> {
        unsafe { LockWorkStation()? };
        let hwnd = hwnd.0 as isize;
        std::thread::spawn(move || {
            std::thread::sleep(LET_GO);
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), WM_SYSCOMMAND, WPARAM(SC_MONITORPOWER as usize), LPARAM(SCREEN_OFF)) };
        });
        Ok(())
    }

    /// Every user may shut down; a program has to switch that on for itself.
    fn may_shut_down() -> Result<()> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token)?;
            let mut p = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Attributes: SE_PRIVILEGE_ENABLED, ..Default::default() }] };
            let done = LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut p.Privileges[0].Luid).and_then(|_| AdjustTokenPrivileges(token, false, Some(&p), 0, None, None));
            // It also "succeeds" without having given anything.
            let given = done.and_then(|_| if GetLastError() == ERROR_NOT_ALL_ASSIGNED { Err(ERROR_NOT_ALL_ASSIGNED.into()) } else { Ok(()) });
            let _ = CloseHandle(token);
            given
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_has_only_what_this_pc_can_do() {
        use Power::*;
        assert_eq!(offered(Can { sleep: true, standby: false, hibernate: true }), [Lock, Sleep, Hibernate, ShutDown, Restart]);
        assert_eq!(offered(Can { sleep: false, standby: true, hibernate: false }), [Lock, Sleep, ShutDown, Restart]);
        // A desktop PC or a virtual one may not sleep at all.
        assert_eq!(offered(Can::default()), [Lock, ShutDown, Restart]);
    }

    #[test]
    #[should_panic(expected = "a test asked for ShutDown")]
    fn a_test_can_never_shut_the_pc_down() {
        run(Power::ShutDown, HWND::default());
    }

    /// Live check (run with --ignored): what this PC says it can do.
    #[test]
    #[ignore]
    fn live_what_this_pc_can_do() {
        println!("{:?}", can());
    }
}
