//! Icons read by a process of its own (`pixelperch.exe --icons`), which ends a
//! few seconds after the last one. Windows' shell keeps every icon it has read
//! in the process that asked, 256 px large, and never lets go of them: the
//! icons of all apps took 50 MB and more here. This way they go with it.
//!
//! It is asked through its input and answers through its output:
//!
//! ```text
//! asked:  size (px), length, the source as UTF-8
//! answer: width, height, the pixels (premultiplied BGRA); 0, 0 for no icon
//! ```
//!
//! All numbers are 32 bits, the low byte first.

use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

use super::icons::icon_pixels;
use crate::log;

const ARG: &str = "--icons";
/// It ends this long after the last icon.
const IDLE: Duration = Duration::from_secs(3);
/// An icon that takes longer (on a drive that doesn't answer, say) is given up,
/// and the helper with it.
const PATIENCE: Duration = Duration::from_secs(4);
/// It has this long to end by itself.
const FAREWELL: Duration = Duration::from_millis(500);
/// No path or app ID is as long, and no icon as large.
const MOST_TEXT: u32 = 64 * 1024;
const MOST_PX: u32 = 1024;

/// An icon: width, height, pixels.
type Pixels = (u32, u32, Vec<u8>);

struct Helper {
    child: Child,
    ask: Option<ChildStdin>,
    /// What it says, read on a thread of its own: that can take for ever.
    answers: Receiver<std::io::Result<Option<Pixels>>>,
    used: Instant,
}

static HELPER: Mutex<Option<Helper>> = Mutex::new(None);
/// Whether a helper has ever answered: where none can run (a scanner may stop
/// it) the icons are read here.
static WORKS: AtomicBool = AtomicBool::new(false);

impl Drop for Helper {
    fn drop(&mut self) {
        // Nothing more is asked: it ends by itself, unless an icon holds it up.
        self.ask = None;
        let since = Instant::now();
        while matches!(self.child.try_wait(), Ok(None)) {
            if since.elapsed() >= FAREWELL {
                let _ = self.child.kill();
                let _ = self.child.wait();
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Helper {
    fn start() -> std::io::Result<Helper> {
        let mut child = Command::new(program()?)
            .arg(ARG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0)
            .spawn()?;
        let (ask, from) = (child.stdin.take(), child.stdout.take().ok_or(std::io::ErrorKind::BrokenPipe)?);
        Ok(Helper { child, ask, answers: listen(from), used: Instant::now() })
    }

    fn read(&mut self, source: &str, px: i32) -> std::io::Result<Option<Pixels>> {
        let ask = self.ask.as_mut().ok_or(std::io::ErrorKind::BrokenPipe)?;
        ask.write_all(&question(source, px))?;
        ask.flush()?;
        let icon = next_answer(&self.answers, PATIENCE)?;
        self.used = Instant::now();
        Ok(icon)
    }
}

fn listen(mut from: ChildStdout) -> Receiver<std::io::Result<Option<Pixels>>> {
    let (tx, answers) = channel();
    std::thread::spawn(move || {
        loop {
            let a = read_answer(&mut from);
            let over = a.is_err();
            if tx.send(a).is_err() || over {
                return;
            }
        }
    });
    answers
}

fn next_answer(answers: &Receiver<std::io::Result<Option<Pixels>>>, patience: Duration) -> std::io::Result<Option<Pixels>> {
    answers.recv_timeout(patience).unwrap_or_else(|e| match e {
        RecvTimeoutError::Timeout => Err(std::io::ErrorKind::TimedOut.into()),
        RecvTimeoutError::Disconnected => Err(std::io::ErrorKind::BrokenPipe.into()),
    })
}

/// This program. A test isn't it: NP_HELPER says where it is.
fn program() -> std::io::Result<std::path::PathBuf> {
    #[cfg(test)]
    return std::env::var_os("NP_HELPER").map(Into::into).ok_or(std::io::ErrorKind::NotFound.into());
    #[cfg(not(test))]
    std::env::current_exe()
}

fn question(source: &str, px: i32) -> Vec<u8> {
    let mut q = (px.max(1) as u32).to_le_bytes().to_vec();
    q.extend((source.len() as u32).to_le_bytes());
    q.extend(source.as_bytes());
    q
}

fn number(from: &mut impl Read) -> std::io::Result<u32> {
    let mut b = [0; 4];
    from.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// `None` at the end, when nothing more is asked.
fn read_question(from: &mut impl Read) -> Option<(String, i32)> {
    let (px, len) = (number(from).ok()?, number(from).ok()?);
    if px > MOST_PX || len > MOST_TEXT {
        return None;
    }
    let mut text = vec![0; len as usize];
    from.read_exact(&mut text).ok()?;
    Some((String::from_utf8(text).ok()?, px as i32))
}

fn answer(icon: Option<Pixels>) -> Vec<u8> {
    let (w, h, px) = icon.filter(|(w, h, px)| px.len() == (w * h * 4) as usize).unwrap_or_default();
    let mut a = w.to_le_bytes().to_vec();
    a.extend(h.to_le_bytes());
    a.extend(px);
    a
}

fn read_answer(from: &mut impl Read) -> std::io::Result<Option<Pixels>> {
    let (w, h) = (number(from)?, number(from)?);
    if w > MOST_PX || h > MOST_PX {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut px = vec![0; (w * h * 4) as usize];
    from.read_exact(&mut px)?;
    Ok((w * h > 0).then_some((w, h, px)))
}

/// Ends the helper once nobody has asked it for a while.
fn end_when_idle() {
    loop {
        std::thread::sleep(IDLE / 3);
        let mut now = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
        if now.as_ref().is_none_or(|h| h.used.elapsed() >= IDLE) {
            *now = None;
            return;
        }
    }
}

/// `icons::icon_pixels` by the helper; here when there is none. It takes a
/// moment: not for the thread of a window. COM must have been started on it.
pub fn icon_pixels_aside(source: &str, px: i32) -> Option<Pixels> {
    let mut now = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    if now.is_none() && start(&mut now) {
        std::thread::spawn(end_when_idle);
    }
    // One that ended while nobody asked is no reason to go without: again,
    // with a new one.
    for _ in 0..2 {
        let Some(h) = now.as_mut() else { break };
        match h.read(source, px) {
            Ok(icon) => {
                WORKS.store(true, Ordering::Relaxed);
                return icon;
            }
            Err(e) => {
                log::debug(&format!("the helper for icons: {e}"));
                let held_up = e.kind() == std::io::ErrorKind::TimedOut;
                *now = None;
                if held_up {
                    return None;
                }
                start(&mut now);
            }
        }
    }
    let works = WORKS.load(Ordering::Relaxed);
    if works && now.is_some() {
        // This icon ends every helper: it would end the app too.
        return None;
    }
    *now = None;
    drop(now);
    icon_pixels(source, px).ok()
}

fn start(now: &mut Option<Helper>) -> bool {
    match Helper::start() {
        Ok(h) => *now = Some(h),
        Err(e) => log::debug(&format!("no helper for icons: {e}")),
    }
    now.is_some()
}

/// Whether this process is the helper.
pub fn is_helper(args: &[String]) -> bool {
    args.get(1).is_some_and(|a| a == ARG)
}

/// The helper's whole life.
pub fn run() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let (mut from, mut to) = (std::io::stdin().lock(), std::io::stdout().lock());
    while let Some((source, px)) = read_question(&mut from) {
        let done = to.write_all(&answer(icon_pixels(&source, px).ok())).and_then(|()| to.flush());
        if done.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_and_answers_arrive_as_they_were_sent() {
        let q = question("shell:AppsFolder\\Ünï", 64);
        let mut two = q.repeat(2);
        two.extend([1, 2]);
        let mut from = two.as_slice();
        for _ in 0..2 {
            assert_eq!(read_question(&mut from), Some(("shell:AppsFolder\\Ünï".to_string(), 64)));
        }
        assert_eq!(read_question(&mut from), None, "cut short: the end");
        let icon = Some((2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]));
        assert_eq!(read_answer(&mut answer(icon.clone()).as_slice()).unwrap(), icon);
        assert_eq!(read_answer(&mut answer(None).as_slice()).unwrap(), None);
        // An icon that isn't whole is none.
        assert_eq!(read_answer(&mut answer(Some((9, 9, vec![0; 4]))).as_slice()).unwrap(), None);
    }

    #[test]
    fn an_icon_that_never_comes_is_given_up() {
        let (tx, answers) = channel();
        let since = Instant::now();
        assert_eq!(next_answer(&answers, Duration::from_millis(30)).unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        assert!(since.elapsed() < Duration::from_secs(2));
        tx.send(Ok(None)).unwrap();
        assert_eq!(next_answer(&answers, Duration::from_millis(30)).unwrap(), None);
        drop(tx);
        assert_eq!(next_answer(&answers, Duration::from_secs(5)).unwrap_err().kind(), std::io::ErrorKind::BrokenPipe, "it ended");
    }

    /// Run with NP_HELPER set to a built pixelperch.exe:
    /// cargo test live_the_helper -- --ignored --nocapture
    #[test]
    #[ignore = "needs a built program"]
    fn live_the_helper_reads_icons_ends_and_is_started_again() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let notepad = r"C:\Windows\notepad.exe";
        let t = Instant::now();
        let icon = icon_pixels_aside(notepad, 64);
        println!("the first icon took {} ms", t.elapsed().as_millis());
        // This test isn't told of large screens as the program is, and gets
        // the same drawing from another size.
        let (Some((w, h, a)), Ok((_, _, b))) = (icon, icon_pixels(notepad, 64)) else { panic!("no icon") };
        let apart = a.iter().zip(&b).map(|(x, y)| u64::from(x.abs_diff(*y))).sum::<u64>() as f32 / a.len() as f32;
        println!("on average {apart:.2} of 255 apart");
        if let Some(dir) = std::env::var_os("NP_SHOTS") {
            std::fs::write(std::path::Path::new(&dir).join(format!("icon-helper-{w}x{h}.raw")), &a).unwrap();
            std::fs::write(std::path::Path::new(&dir).join(format!("icon-here-{w}x{h}.raw")), &b).unwrap();
        }
        assert!(apart < 8.0);
        let t = Instant::now();
        for _ in 0..50 {
            assert!(icon_pixels_aside(notepad, 64).is_some());
        }
        println!("50 more took {} ms", t.elapsed().as_millis());
        // Killed while nobody asks: a new one answers.
        HELPER.lock().unwrap().as_mut().unwrap().child.kill().unwrap();
        assert!(icon_pixels_aside(notepad, 64).is_some());
        std::thread::sleep(IDLE * 2);
        assert!(HELPER.lock().unwrap().is_none(), "it ends when nobody asks");
    }

    #[test]
    fn nonsense_is_not_believed() {
        let huge = [u32::MAX.to_le_bytes(), 9u32.to_le_bytes()].concat();
        assert!(read_answer(&mut huge.as_slice()).is_err());
        assert_eq!(read_question(&mut [64u32.to_le_bytes(), u32::MAX.to_le_bytes()].concat().as_slice()), None);
        assert!(read_answer(&mut [1u8, 0].as_slice()).is_err(), "it ended in the middle");
    }

    #[test]
    fn only_its_own_word_makes_a_helper() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(is_helper(&args(&["pixelperch.exe", "--icons"])));
        assert!(!is_helper(&args(&["pixelperch.exe"])) && !is_helper(&args(&["pixelperch.exe", "--settings"])));
    }
}
