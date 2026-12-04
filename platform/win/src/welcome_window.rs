//! The first-launch welcome over the running bar (`bevel_core::welcome`; decisions.md, "The
//! first-launch welcome"): opened by the bar at a first start (no settings.txt of Bevel95's, or a
//! fresh portable copy's), one of the bar's own windows (above the others, no taskbar button, not
//! modal), in the bar's look; it follows the bar when the look, size or desktop changes.
//!
//! **The hold**: from the first start until the welcome's OK every save of settings.txt the bar
//! makes (the Theme, Size and desktop paths the welcome's clicks go through, Bevel95 Settings, the
//! clock) changes a text kept in memory (`hold_change`), never the file. OK writes the file once,
//! through the settings' own safe write; a bar that ends before OK has written nothing, so the
//! welcome shows again at the next start. Start with Windows' Run entry is written only at OK.
//!
//! The owner's trial (`bevel95.exe --welcome`, `WM_BAR_WELCOME` 1): the same window over the
//! settings in force, the hold starting from the file as it is; OK saves as at a first start, the
//! title's X and Esc put the look, size and desktop back and save nothing.

use std::sync::Mutex;

use bevel_core::config;
use bevel_core::scale::Scale;
use bevel_core::theme::{BarStyle, Era};
use bevel_core::welcome::{self, Answers, Change, Part, Welcome, WelcomeWindow};
use bevel_winkit::state_file;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

use crate::bar::{BAR_HWND, WM_BAR_COMMAND, WM_BAR_SIZE, WM_BAR_THEME, with_app};
use crate::kit::{self, Hosted};
use crate::log::{data_dir, log};
use crate::util::take_focus;

/// The settings held in memory while the welcome is to show or open (None: saves go to the file).
static HELD: Mutex<Option<String>> = Mutex::new(None);

fn held_text() -> std::sync::MutexGuard<'static, Option<String>> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether the bar's saves are held now.
pub fn held() -> bool {
    held_text().is_some()
}

/// A save of settings.txt (`bar::change_settings`): while held, `f` changes the held text and None
/// is returned (nothing to write); else `f` comes back to be written as ever.
pub fn hold_change<F: FnOnce(&str) -> String>(f: F) -> Option<F> {
    let mut held = held_text();
    match held.as_mut() {
        Some(text) => {
            *text = f(text);
            None
        }
        None => Some(f),
    }
}

/// At the bar's start: whether this is a first start (`welcome::wanted` on `path`, the bar's
/// settings.txt). Then the hold begins with the settings the bar starts on (the welcome's look),
/// returned; else None and nothing is held. A file that cannot be read is never a first start.
pub fn first_start(path: &std::path::Path) -> Option<String> {
    let text = match state_file::load(path) {
        state_file::Read::Text(text) => Some(text),
        state_file::Read::Missing => None,
        state_file::Read::Unreadable(_) => return None,
    };
    if !welcome::wanted(text.as_deref()) {
        return None;
    }
    let start = welcome::starting_text(text.as_deref().unwrap_or(config::DEFAULT_FILE));
    *held_text() = Some(start.clone());
    Some(start)
}

/// The welcome's OK: the held settings with `answers` in written to `path` once (the hold ends,
/// whatever the write's outcome: later saves go to the file as ever). The text written, or the
/// error.
fn write_held(path: &std::path::Path, answers: &Answers) -> Result<String, std::io::Error> {
    let Some(held) = held_text().take() else {
        return Err(std::io::Error::other("nothing was held"));
    };
    let text = welcome::settings_text(answers, &held);
    state_file::change_settings(path, |_| text.clone()).map(|_| text)
}

/// The hold ends and its text is dropped (the owner's trial closed without OK).
fn drop_held() {
    held_text().take();
}

/// The window, while it is open.
pub struct WelcomeHost {
    form: WelcomeWindow,
    /// The owner's trial: the look, the bar style, the size and the desktop as they were.
    before: Option<(Era, BarStyle, Scale, bool)>,
}

impl Hosted for WelcomeHost {
    type F = WelcomeWindow;
    fn form(&self) -> &WelcomeWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut WelcomeWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Ok => finish(true),
            Part::Cancel => finish(false),
            // (The title's X comes as OK or Cancel: `WelcomeWindow::release`.)
            Part::TitleClose => {}
            part => {
                let change = kit::with::<WelcomeHost, _>(|h| h.form.welcome.change_of(part)).flatten();
                if let Some(change) = change {
                    ask_bar(change);
                }
            }
        }
    }
    /// Alt+F4: as the title's X.
    fn request_close() {
        let trial = kit::with::<WelcomeHost, _>(|h| h.form.welcome.trial).unwrap_or(false);
        finish(!trial);
    }
}

/// Sends the bar the message its menu sends for the same choice (posted: the bar carries it out
/// as it would the menu's, then the window follows it, `look_changed`).
fn ask_bar(change: Change) {
    let bar = BAR_HWND.load(std::sync::atomic::Ordering::SeqCst) as HWND;
    let (message, wparam, lparam) = match change {
        Change::Look(index) => (WM_BAR_THEME.id(), index, 0),
        Change::Size(size) => {
            let (wparam, lparam) = crate::bar::size_message(size);
            (WM_BAR_SIZE.id(), wparam, lparam)
        }
        Change::Desktop(command) => (WM_BAR_COMMAND.id(), command.code(), 0),
    };
    // SAFETY: posting to our own bar window.
    unsafe { PostMessageW(bar, message, wparam, lparam) };
}

/// Opens the welcome: at a first start (`trial` false: only while the first start's hold is on),
/// or the owner's trial over the settings in force (`trial` true). An open one comes forward.
pub fn open(trial: bool) {
    if let Some(hwnd) = kit::hwnd::<WelcomeHost>() {
        take_focus(hwnd);
        return;
    }
    let Some((era, style, scale, desktop)) = crate::bar::shown_look() else {
        return;
    };
    let path = data_dir().join("settings.txt");
    let (welcome, before) = if trial {
        // The hold starts from the file as it is; one that cannot be read is not tried on.
        let text = match state_file::load(&path) {
            state_file::Read::Text(text) => text,
            state_file::Read::Missing => config::DEFAULT_FILE.to_string(),
            state_file::Read::Unreadable(_) => {
                log("welcome: the trial was not opened (settings.txt cannot be read)");
                return;
            }
        };
        if held() {
            return;
        }
        let settings = config::parse(&text).0;
        *held_text() = Some(text);
        let answers = Answers {
            era: settings.era,
            style,
            desktop,
            windows_key: with_app(|app| app.windows_key).unwrap_or(settings.windows_key),
            start_with_windows: crate::autostart::is_on(),
            update_check: crate::update_check::enabled(),
        };
        (Welcome::trial(answers, scale), Some((era, style, scale, desktop)))
    } else {
        if !held() {
            return;
        }
        let answers = Answers { era: if style.is_later() { welcome::START_ERA } else { era }, style, desktop, ..Answers::default() };
        (Welcome::new(answers, scale), None)
    };
    let Some(form) = with_app(|app| WelcomeWindow::new(welcome, &app.fonts().regular.clone())) else {
        return;
    };
    if let Some(hwnd) = kit::open(WelcomeHost { form, before }, middle) {
        take_focus(hwnd);
        log(if trial { "welcome: opened (the owner's trial: nothing is saved unless OK is pressed)" } else { "welcome: opened" });
    } else {
        // Never stuck holding: without its window the settings are written as they stand.
        log("welcome: its window could not be opened; the settings are written as they stand");
        if !trial {
            let _ = write_held(&path, &Answers::default());
        } else {
            drop_held();
        }
    }
}

/// In the middle of the bar's screen.
fn middle(w: i32, h: i32) -> (i32, i32) {
    with_app(|app| {
        let m = app.monitor;
        (m.left + (m.right - m.left - w) / 2, m.top + (m.bottom - m.top - h) / 2)
    })
    .unwrap_or((0, 0))
}

/// OK (`ok`), or the owner's trial closed without it.
fn finish(ok: bool) {
    let Some((answers, before)) = kit::with::<WelcomeHost, _>(|h| (h.form.welcome.answers, h.before)) else {
        return;
    };
    kit::close::<WelcomeHost>();
    if !ok {
        if let Some((era, style, scale, desktop)) = before {
            crate::bar::put_back_look(era, style, scale, desktop);
        }
        drop_held();
        log("welcome: the owner's trial closed without OK; everything put back, nothing saved");
        return;
    }
    crate::bar::set_windows_key(answers.windows_key);
    if crate::update_check::enabled() != answers.update_check {
        crate::update_check::set_enabled(answers.update_check);
    }
    let path = data_dir().join("settings.txt");
    match write_held(&path, &answers) {
        Ok(_) => log(&format!(
            "welcome: OK; settings.txt written (look {}, style {}, desktop {}, Windows key {}, update check {})",
            answers.era.setting(),
            answers.style.setting(),
            if answers.desktop { "yes" } else { "no" },
            answers.windows_key.setting(),
            if answers.update_check { "yes" } else { "no" }
        )),
        Err(e) => {
            if !state_file::already_logged(&e) {
                log(&format!("welcome: settings.txt could not be written ({e})"));
            }
            crate::confirm_window::message(
                bevel_core::about::NAME,
                concat!(
                    bevel_core::product_name!(),
                    " could not save your choices in its settings.txt. They hold until ",
                    bevel_core::product_name!(),
                    " ends; Bevel95 Settings can set them again."
                ),
            );
        }
    }
    // Start with Windows' Run entry: only now.
    if crate::autostart::is_on() != answers.start_with_windows {
        crate::autostart::set(answers.start_with_windows);
    }
    // Bevel95's other programs read the look from settings.txt: now it is there.
    kit::tell_programs_look_changed();
}

/// The bar's look, size or desktop changed: the open welcome shows it, in the new look, in the
/// middle of the screen.
pub fn look_changed() {
    if kit::hwnd::<WelcomeHost>().is_none() {
        return;
    }
    let Some((era, style, scale, desktop)) = crate::bar::shown_look() else {
        return;
    };
    kit::update::<WelcomeHost>(|h| h.form.welcome.follow(era, style, scale, desktop));
    kit::retheme::<WelcomeHost>(middle);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing is written before OK: a first start holds every save; the bar ending before OK
    /// (the hold dropped) leaves no settings.txt, so the next start is a first start again; OK
    /// writes the held settings with the answers once.
    #[test]
    fn ending_before_ok_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("Bevel95 test welcome {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.txt");
        let start = first_start(&path).expect("no settings.txt: a first start");
        assert_eq!(config::parse(&start).0.era, Era::Win98, "the bar starts in the welcome's look");
        // The bar's own saves (a size, the desktop) are held, not written.
        assert!(hold_change(|t: &str| config::with_setting(t, "scale", "3")).is_none());
        assert!(hold_change(|t: &str| config::with_setting(t, "desktop", "no")).is_none());
        assert!(!path.exists(), "nothing written while held");
        // The bar ends before OK.
        drop_held();
        assert!(!path.exists());
        assert!(hold_change(|t: &str| t.to_string()).is_some(), "saves go to the file again");
        // The next start is a first start again; this time OK.
        first_start(&path).expect("again a first start");
        assert!(hold_change(|t: &str| config::with_setting(t, "scale", "3")).is_none());
        let answers = Answers::default();
        let written = write_held(&path, &answers).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), written);
        assert!(!held());
        let settings = config::parse(&written).0;
        assert_eq!((settings.era, settings.scale), (Era::Win98, Some(Scale::whole(3))));
        assert!(first_start(&path).is_none(), "never again after OK");
        // A fresh portable copy's file: the welcome shows; OK takes its line away.
        std::fs::write(&path, welcome::portable_file()).unwrap();
        first_start(&path).expect("a fresh portable copy");
        write_held(&path, &answers).unwrap();
        assert!(first_start(&path).is_none());
        assert!(!std::fs::read_to_string(&path).unwrap().contains("welcome"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
