//! The check for a new version on the Windows side (brief 125; docs/decisions.md, "The check
//! for a new version"): the bar's one own request to the internet. What is asked and what an
//! answer means is the core's (`bevel_core::update`); this module makes the request with WinHTTP,
//! on a thread of its own, a little after the bar starts and then once a day, and keeps what was
//! found for the bar's menus and About Bevel95.
//!
//! Only the bar starts it (`start`, from the bar's own start): never the other programs, Setup,
//! `--restore`, `--uninstall` or the watchdog, and never in a test build. Switched off
//! (`update_check = no`), no request is ever made and a remembered newer version is forgotten.

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use bevel_core::update::{self, Outcome};
use bevel_winkit::state_file;
use windows_sys::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
    WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH, WINHTTP_DISABLE_AUTHENTICATION, WINHTTP_DISABLE_COOKIES, WINHTTP_DISABLE_KEEP_ALIVE,
    WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_AUTOLOGON_POLICY, WINHTTP_OPTION_DISABLE_FEATURE,
    WINHTTP_OPTION_MAX_RESPONSE_HEADER_SIZE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts,
};

use crate::log::{data_dir, log};
use crate::util::wide;

/// The check is switched on (settings.txt's `update_check`).
static ENABLED: AtomicBool = AtomicBool::new(false);
/// The newer version known (found by this run, or remembered from the last).
static NEWER: Mutex<Option<String>> = Mutex::new(None);
/// The check's thread was started (once a run).
static STARTED: AtomicBool = AtomicBool::new(false);
/// Wakes the thread (the switch turned on); it otherwise sleeps.
static WAKE: (Mutex<()>, Condvar) = (Mutex::new(()), Condvar::new());

/// The newer version known now, if any (the bar's menu, the desktop's Bevel95 menu, About).
pub fn newer() -> Option<String> {
    NEWER.lock().ok().and_then(|n| n.clone())
}

/// Whether the check is switched on.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

fn path() -> std::path::PathBuf {
    data_dir().join(update::STATE_FILE)
}

/// The bar starts: what the last run found is remembered (while it is still newer than this
/// version), and, switched on, the thread starts; its first request comes a little later, so
/// the bar's start is never delayed.
pub fn start(on: bool) {
    ENABLED.store(on, Ordering::SeqCst);
    let text = state_file::load(&path()).text().unwrap_or_default();
    let kept = update::remembered(&text, bevel_core::about::VERSION).filter(|_| on);
    let had = text.lines().any(|l| l.trim_start().starts_with("newer"));
    if let Ok(mut n) = NEWER.lock() {
        n.clone_from(&kept);
    }
    if had && kept.is_none() {
        // No longer newer than this version, or switched off: forgotten.
        save(None);
    }
    if cfg!(test) || std::env::var_os("BEVEL95_NO_UPDATE_CHECK").is_some() {
        return;
    }
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Err(e) = std::thread::Builder::new().name("update check".into()).spawn(run) {
        STARTED.store(false, Ordering::SeqCst);
        log(&format!("update check: could not start its thread: {e}"));
    }
}

/// Bevel95 Settings switched the check on or off. Off: no request is made from now on, and a
/// remembered newer version is forgotten. On: the thread is woken (a check that is due runs).
pub fn set_enabled(on: bool) {
    let was = ENABLED.swap(on, Ordering::SeqCst);
    if !on {
        if let Ok(mut n) = NEWER.lock() {
            *n = None;
        }
        save(None);
    } else if !was {
        let guard = WAKE.0.lock();
        WAKE.1.notify_all();
        drop(guard);
    }
}

/// The state file, written whole (`state_file`): the newer version, or nothing.
fn save(newer: Option<&str>) {
    let text = update::state_text(newer);
    if let Err(e) = state_file::change(&path(), "", |_| text)
        && !state_file::already_logged(&e)
    {
        log(&format!("update check: could not save {}: {e}", update::STATE_FILE));
    }
}

/// The thread: the first check `FIRST_AFTER_SECS` after the start, then every `EVERY_SECS`. It
/// wakes once a minute (or when switched on) to see whether a check is due and switched on.
fn run() {
    let mut due = Instant::now() + Duration::from_secs(update::FIRST_AFTER_SECS);
    loop {
        let now = Instant::now();
        if now >= due && enabled() {
            let outcome = update::check(true, bevel_core::about::VERSION, &mut || fetch_from(update::HOST, update::PATH));
            if let Some(outcome) = outcome {
                found(outcome);
            }
            due = Instant::now() + Duration::from_secs(update::EVERY_SECS);
            continue;
        }
        let wait = if now >= due { Duration::from_secs(60) } else { (due - now).min(Duration::from_secs(60)) };
        if let Ok(guard) = WAKE.0.lock() {
            drop(WAKE.1.wait_timeout(guard, wait));
        }
    }
}

/// What a check found: logged in fixed words; a newer version remembered (here and in the state
/// file); "current" forgets one remembered; no answer changes nothing. Nothing shows on the
/// screen by itself: the menus and About read `newer` when they open.
fn found(outcome: Outcome) {
    log(&update::log_line(&outcome));
    if !enabled() {
        return; // switched off while the request ran: nothing is kept
    }
    match outcome {
        Outcome::Newer(v) => {
            let changed = NEWER.lock().map(|mut n| n.replace(v.clone()).as_deref() != Some(v.as_str())).unwrap_or(false);
            if changed {
                save(Some(&v));
            }
        }
        Outcome::Current => {
            let had = NEWER.lock().map(|mut n| n.take().is_some()).unwrap_or(false);
            if had {
                save(None);
            }
        }
        Outcome::NoAnswer => {}
    }
}

/// A WinHTTP handle, closed when dropped.
struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: a handle WinHTTP gave and nothing else closes.
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// Sets a 32-bit option on a handle.
fn set_u32(h: &Handle, option: u32, value: u32) -> bool {
    // SAFETY: a live handle and a u32 that lives through the call.
    unsafe { WinHttpSetOption(h.0, option, (&raw const value).cast(), 4) != 0 }
}

/// The one request: HEAD `https://<host><path>`, redirects not followed, no cookies, no
/// credentials, no keep-alive, the system's proxy settings, short timeouts, Windows checking the
/// certificate as always. The answer: its Location header (at most `MAX_LOCATION` characters)
/// when it is a redirect; `None` for anything else, any failure included (nothing is said on
/// the screen; the caller logs fixed words).
fn fetch_from(host: &str, path: &str) -> Option<String> {
    let agent = wide(update::USER_AGENT);
    // SAFETY: NUL-terminated strings that live through the call; no proxy names (the system's).
    let session = Handle(unsafe { WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0) });
    let session = if session.0.is_null() {
        // Before Windows 8.1 there is no automatic proxy: WinHTTP's own setting.
        // SAFETY: as above.
        Handle(unsafe { WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0) })
    } else {
        session
    };
    if session.0.is_null() {
        return None;
    }
    // SAFETY: a live session handle.
    unsafe { WinHttpSetTimeouts(session.0, update::RESOLVE_MS, update::CONNECT_MS, update::SEND_MS, update::RECEIVE_MS) };
    set_u32(&session, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER);
    set_u32(&session, WINHTTP_OPTION_MAX_RESPONSE_HEADER_SIZE, 16 * 1024);
    let host = wide(host);
    // SAFETY: a live session handle and a NUL-terminated host name.
    let connect = Handle(unsafe { WinHttpConnect(session.0, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0) });
    if connect.0.is_null() {
        return None;
    }
    let (verb, object) = (wide("HEAD"), wide(path));
    // SAFETY: a live connection; HTTP/1.1, no referrer, no accept types, over TLS.
    let request = Handle(unsafe { WinHttpOpenRequest(connect.0, verb.as_ptr(), object.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE) });
    if request.0.is_null() {
        return None;
    }
    // Nothing kept or sent beyond the request: no cookies, no redirects, no authentication (and
    // never the Windows sign-in), no connection kept open.
    set_u32(&request, WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_AUTHENTICATION | WINHTTP_DISABLE_KEEP_ALIVE);
    set_u32(&request, WINHTTP_OPTION_AUTOLOGON_POLICY, WINHTTP_AUTOLOGON_SECURITY_LEVEL_HIGH);
    // SAFETY: a live request; no extra headers, no body.
    let sent = unsafe { WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) } != 0;
    // SAFETY: a live request that was sent.
    if !sent || unsafe { WinHttpReceiveResponse(request.0, null_mut()) } == 0 {
        return None;
    }
    let mut status: u32 = 0;
    let mut len = 4u32;
    // SAFETY: a live request; a u32 buffer of `len` bytes.
    let ok = unsafe {
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), (&raw mut status).cast(), &mut len, null_mut())
    } != 0;
    if !ok || !matches!(status, 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let mut buf = vec![0u16; update::MAX_LOCATION + 1];
    let mut bytes = (buf.len() * 2) as u32;
    // SAFETY: a live request; a buffer of `bytes` bytes. A longer header fails (too small a
    // buffer) and counts as no answer: the length is capped here.
    let ok = unsafe { WinHttpQueryHeaders(request.0, WINHTTP_QUERY_LOCATION, null(), buf.as_mut_ptr().cast(), &mut bytes, null_mut()) } != 0;
    if !ok {
        return None;
    }
    let n = (bytes as usize / 2).min(update::MAX_LOCATION);
    String::from_utf16(&buf[..n]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_build_starts_no_check_and_off_forgets() {
        // The tests never contact the network: `start` starts no thread in a test build, and
        // the state file is the scratch folder's (`test-scratch`).
        start(true);
        assert!(!STARTED.load(Ordering::SeqCst), "no thread in a test build");
        save(Some("9.9"));
        start(true);
        assert_eq!(newer().as_deref(), Some("9.9"), "remembered at the start, newer than this version");
        set_enabled(false);
        assert_eq!(newer(), None, "off: forgotten");
        assert_eq!(update::remembered(&state_file::load(&path()).text().unwrap_or_default(), "0.0.1"), None, "and gone from the file");
        save(Some("0.0.1"));
        start(true);
        assert_eq!(newer(), None, "an older one is forgotten at the start");
        set_enabled(true);
    }

    /// The live try (brief 125), run by hand only: ONE request to github.com, and one to a name
    /// that does not exist (no answer). Nothing is saved.
    #[test]
    #[ignore = "contacts github.com; a live try run by hand: cargo test -p bevel95 --bin bevel95 live_try -- --ignored --nocapture"]
    fn live_try_one_request() {
        let answer = fetch_from(update::HOST, update::PATH);
        let outcome = update::outcome(answer.as_deref(), bevel_core::about::VERSION);
        println!("github.com: {}", update::log_line(&outcome));
        let none = fetch_from("bevel95-no-such-host.invalid", update::PATH);
        println!("a name that does not exist: {}", update::log_line(&update::outcome(none.as_deref(), bevel_core::about::VERSION)));
        assert!(none.is_none());
    }
}
