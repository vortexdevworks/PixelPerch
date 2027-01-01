//! Whose PC this is, for Start's account button: the name, the picture and,
//! for a Microsoft account, its address. Windows is asked each time Start
//! opens; nothing of it is kept or sent anywhere.

use windows::Win32::NetworkManagement::NetManagement::{NetApiBufferFree, NetUserGetInfo, USER_INFO_10, USER_INFO_24};
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, PSID, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::WindowsProgramming::GetUserNameW;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// What Start shows of the account.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub name: String,
    /// The address of a Microsoft account; none for one on this PC only.
    pub mail: Option<String>,
}

/// Its picture's largest side in Start (px).
const PICTURE_PX: u32 = 160;

/// The account's picture as pixels: width, height, premultiplied BGRA.
pub type Picture = (u32, u32, Vec<u8>);

/// Reads it: a few calls that can take a moment, so not on the UI thread.
pub fn read() -> (Account, Option<Picture>) {
    let login = login_name();
    let full = full_name(&login).or_else(display_name);
    let account = Account { name: shown_name(full, &login), mail: microsoft_address(&login) };
    (account, picture())
}

/// The full name, or the login name where none was given.
fn shown_name(full: Option<String>, login: &str) -> String {
    full.map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).unwrap_or_else(|| login.to_string())
}

fn login_name() -> String {
    let mut buf = [0u16; 257];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer is as long as it says.
    if unsafe { GetUserNameW(Some(PWSTR(buf.as_mut_ptr())), &mut len) }.is_err() {
        return String::new();
    }
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// The name a company's account has.
fn display_name() -> Option<String> {
    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    // SAFETY: the buffer is as long as it says; `len` comes back without the end.
    let ok = unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(buf.as_mut_ptr())), &mut len) } != 0;
    ok.then(|| String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())]))
}

/// What Windows keeps of `user` on this PC, at `level`, given to `f`.
fn user_info<T, R>(user: &str, level: u32, f: impl FnOnce(&T) -> R) -> Option<R> {
    let mut data: *mut u8 = std::ptr::null_mut();
    // SAFETY: Windows allocates a `T` for its level, freed below.
    unsafe {
        let code = NetUserGetInfo(PCWSTR::null(), &HSTRING::from(user), level, &mut data);
        if code != 0 || data.is_null() {
            return None;
        }
        let out = f(&*data.cast::<T>());
        NetApiBufferFree(Some(data.cast()));
        Some(out)
    }
}

fn text(p: PWSTR) -> Option<String> {
    // SAFETY: a string of Windows', or null.
    (!p.is_null()).then(|| unsafe { p.to_string() }.ok()).flatten().filter(|s| !s.is_empty())
}

fn full_name(login: &str) -> Option<String> {
    user_info(login, 10, |u: &USER_INFO_10| text(u.usri10_full_name)).flatten()
}

fn microsoft_address(login: &str) -> Option<String> {
    user_info(login, 24, |u: &USER_INFO_24| u.usri24_internet_identity.as_bool().then(|| text(u.usri24_internet_principal_name)).flatten()).flatten()
}

/// This user's id as text ("S-1-5-…"), under which their picture is kept.
fn own_sid() -> Option<String> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        // Aligned for the pointer it starts with.
        let mut buf = [0u64; 32];
        let mut len = 0u32;
        let read = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr().cast()), size_of_val(&buf) as u32, &mut len);
        let _ = CloseHandle(token);
        read.ok()?;
        // SAFETY: filled in by Windows; the id it points to is in `buf` too.
        let sid: PSID = (*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        let mut out = PWSTR::null();
        ConvertSidToStringSidW(sid, &mut out).ok()?;
        let s = out.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(out.0.cast())));
        s
    }
}

/// The picture chosen in Windows' settings, or `None` while there is none.
fn picture() -> Option<Picture> {
    let key = format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AccountPicture\\Users\\{}", own_sid()?);
    let path = [w!("Image192"), w!("Image240"), w!("Image448"), w!("Image96")].into_iter().find_map(|v| registry_text(&key, v).filter(|p| std::path::Path::new(p).is_file()))?;
    let bytes = std::fs::read(path).ok()?;
    crate::render::image::decode_pixels(&bytes, PICTURE_PX).ok()
}

fn registry_text(key: &str, value: PCWSTR) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut len = size_of_val(&buf) as u32;
    // SAFETY: the buffer is as long as it says.
    let got = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &HSTRING::from(key), value, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len)) };
    got.ok().ok()?;
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end])).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_without_a_full_name_shows_its_login() {
        assert_eq!(shown_name(Some(" Ada Lovelace ".into()), "ada"), "Ada Lovelace");
        assert_eq!(shown_name(Some("  ".into()), "ada"), "ada");
        assert_eq!(shown_name(None, "ada"), "ada");
    }

    /// Live check (run with --ignored). Says only what was found, never the
    /// words themselves.
    #[test]
    #[ignore]
    fn live_the_account_is_read() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        let t = std::time::Instant::now();
        let (a, p) = read();
        println!("name {} letters, address {}, picture {:?}, {} ms", a.name.chars().count(), a.mail.is_some(), p.map(|p| (p.0, p.1)), t.elapsed().as_millis());
        assert!(!a.name.is_empty());
    }
}
