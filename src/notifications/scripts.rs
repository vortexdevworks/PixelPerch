//! Lets scripts and terminals reach the island: puts the `adada` tools into
//! `%LOCALAPPDATA%\Adada`. They send ordinary Windows notifications, which the
//! listener already reads.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::log;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

macro_rules! tool {
    ($name:literal) => {
        ($name, include_bytes!(concat!("../../res/adada/", $name)).as_slice())
    };
}

const TOOLS: [(&str, &[u8]); 7] = [
    tool!("adada.ps1"),
    tool!("adada.cmd"),
    tool!("adada-calistir.cmd"),
    tool!("adada.py"),
    tool!("kanca.ps1"),
    tool!("kur.ps1"),
    tool!("kaldir.ps1"),
];

/// What was last asked for. Held while working, so two never run at once.
static LAST: Mutex<Option<bool>> = Mutex::new(None);

fn folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Adada"))
}

/// Installs or removes the tools in the background, when the choice changes.
pub fn sync(on: bool) {
    // Tests never touch this PC, and a Store package's writes stay private.
    if cfg!(test) || crate::store::STORE {
        return;
    }
    std::thread::spawn(move || {
        let Ok(mut last) = LAST.lock() else { return };
        if *last == Some(on) {
            return;
        }
        *last = Some(on);
        if on { install() } else { remove() }
    });
}

fn install() {
    let Some(dir) = folder() else { return };
    if let Err(e) = write_tools(&dir) {
        return log::debug(&format!("script tools: {e}"));
    }
    run(&dir.join("kur.ps1"));
}

fn write_tools(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (name, bytes) in TOOLS {
        std::fs::write(dir.join(name), bytes)?;
    }
    Ok(())
}

/// Takes the tools back, and waits for it: the uninstaller calls this too.
pub fn remove() {
    if cfg!(test) || crate::store::STORE {
        return;
    }
    let Some(script) = folder().map(|d| d.join("kaldir.ps1")) else { return };
    if script.is_file() {
        run(&script);
    }
}

fn run(script: &Path) {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let exe = PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let done = Command::new(exe)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    if let Err(e) = done {
        log::debug(&format!("script tools: {e}"));
    }
}
