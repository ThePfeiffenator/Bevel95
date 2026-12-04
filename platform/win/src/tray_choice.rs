//! Which notification icons show (GitHub issue 13): the remembered list
//! (`bevel_core::tray_choice`) kept in `notification-icons.txt` in Bevel95's data folder, read once
//! and written whole through `state_file` (never replaced unread, never over a file that is not
//! Bevel95's list). It holds the names and paths of the person's programs: nothing of it is ever
//! logged, only counts.
//!
//! An icon's identity is its program's file (asked of Windows once per icon window and kept) and
//! its own id (`Identity::new`: its GUID, else its number).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use bevel_core::fb::Icon;
use bevel_core::tray_choice::{Choice, Choices, FILE, Identity};
use bevel_winkit::state_file::{self, Read};
use windows_sys::Win32::Foundation::HWND;

use crate::log::{data_dir, log};
use crate::tray::TrayIcon;

/// The list as last read or written, and whether it may be written (`false` while the file there
/// could not be read or is not Bevel95's list: it is kept as it is).
static LIST: Mutex<Option<(Choices, bool)>> = Mutex::new(None);
/// Each icon window's program file (asked of Windows once).
static PROGRAMS: Mutex<Option<HashMap<isize, String>>> = Mutex::new(None);

fn path() -> PathBuf {
    data_dir().join(FILE)
}

/// What a file's text holds: the list and whether it may be written over.
fn from_read(read: Read) -> (Choices, bool) {
    match read {
        Read::Missing => (Choices::default(), true),
        Read::Text(text) => match Choices::parse(&text) {
            Some(list) => (list, true),
            None => {
                log(&format!("{FILE} is not Bevel95's list of notification icons: it is kept as it is and not written"));
                (Choices::default(), false)
            }
        },
        // (state_file::load logged why.)
        Read::Unreadable(_) => (Choices::default(), false),
    }
}

fn with_list<T>(f: impl FnOnce(&mut (Choices, bool)) -> T) -> T {
    let mut list = LIST.lock().unwrap_or_else(|e| e.into_inner());
    let list = list.get_or_insert_with(|| {
        let read = from_read(state_file::load(&path()));
        log(&format!("notification icons: {} choices remembered", read.0.entries.len()));
        read
    });
    f(list)
}

/// The remembered list now.
pub fn choices() -> Choices {
    with_list(|(list, _)| list.clone())
}

/// The program file behind an icon's window ("" when Windows will not say).
pub fn program_of(hwnd: isize) -> String {
    let mut programs = PROGRAMS.lock().unwrap_or_else(|e| e.into_inner());
    let programs = programs.get_or_insert_with(HashMap::new);
    if let Some(p) = programs.get(&hwnd) {
        return p.clone();
    }
    let p = crate::window_list::program_path(hwnd as HWND);
    // (A window that is gone: forget what is known of windows that are gone now and then.)
    if programs.len() > 64 {
        programs.retain(|&h, _| crate::window_list::exists(h as HWND));
    }
    programs.insert(hwnd, p.clone());
    p
}

/// What an icon is (`None` when Windows does not say whose it is: such an icon keeps the look's
/// own rule and is not listed).
pub fn identity(icon: &TrayIcon) -> Option<Identity> {
    let program = program_of(icon.hwnd);
    (!program.is_empty()).then(|| Identity::new(&program, icon.guid, icon.uid))
}

/// The choice for an icon (`Default` for one without an identity).
pub fn choice_of(icon: &TrayIcon) -> Choice {
    identity(icon).map_or(Choice::Default, |who| with_list(|(list, _)| list.choice(&who)))
}

/// A program's name as Windows gives it: its file's description, else its file name without the
/// extension.
pub fn name_of(program: &str) -> String {
    crate::window_list::file_description(program).unwrap_or_else(|| {
        std::path::Path::new(program).file_stem().map_or_else(|| program.to_string(), |s| s.to_string_lossy().into_owned())
    })
}

/// Sets choices (each icon, its program's name, its choice) and writes the list whole. Refused
/// (false, logged) while the file there cannot be read or is not Bevel95's list. The bar is
/// painted again either way (what was set holds for this run).
pub fn set(changes: &[(Identity, String, Choice)]) -> bool {
    let saved = with_list(|(list, writable)| {
        for (who, name, choice) in changes {
            list.set(who, name, *choice);
        }
        if !*writable {
            return false;
        }
        // Read again first: a file put there meanwhile that is not the list is never replaced.
        if let Read::Text(text) = state_file::read(&path())
            && Choices::parse(&text).is_none()
        {
            *writable = false;
            log(&format!("{FILE} is not Bevel95's list of notification icons: it is kept as it is and not written"));
            return false;
        }
        match state_file::save(&path(), &list.text()) {
            Ok(()) => true,
            Err(e) => {
                if !state_file::already_logged(&e) {
                    log(&format!("{FILE} could not be saved"));
                }
                false
            }
        }
    });
    log(&format!("notification icons: {} choices changed{}", changes.len(), if saved { "" } else { " (for this run only)" }));
    crate::bar::repaint();
    saved
}

/// The icon with `key` (one of other programs, now present) set to `choice`: Windows 7's dragging
/// between the bar and the box (GitHub issue 13). Windows' volume icon is not among them.
pub fn set_for_key(key: crate::tray::Key, choice: Choice) -> bool {
    let Some(who) = crate::tray::shown().iter().find(|i| i.key() == key && !i.is_volume()).and_then(identity) else {
        return false;
    };
    let name = name_of(&who.program);
    set(&[(who, name, choice)])
}

/// One row of a list of icons: its identity, picture, program's name, whether its program runs
/// now, and its choice.
pub struct Listed {
    pub who: Identity,
    pub picture: Option<Icon>,
    pub name: String,
    pub running: bool,
    pub choice: Choice,
    /// The tooltip (XP's Customize Notifications names an icon by it; never logged).
    pub tip: String,
}

/// The icons of other programs now (Windows' own volume icon, drawn as Bevel95's speaker, is not
/// among them), then the remembered ones whose program is not running.
pub fn listed(era: bevel_core::theme::Era) -> Vec<Listed> {
    let list = choices();
    let mut rows: Vec<Listed> = Vec::new();
    for icon in crate::tray::shown().iter().filter(|i| !i.is_volume()) {
        let Some(who) = identity(icon) else { continue };
        if rows.iter().any(|r| r.who.same(&who)) {
            continue;
        }
        rows.push(Listed {
            choice: list.choice(&who),
            name: name_of(&who.program),
            picture: icon.picture.as_ref().map(|p| p.downscaled(16)),
            running: true,
            tip: icon.tip.clone(),
            who,
        });
    }
    let present: Vec<Identity> = rows.iter().map(|r| r.who.clone()).collect();
    for e in list.past(&present) {
        rows.push(Listed {
            who: e.who.clone(),
            picture: crate::start_menu::file_icon(era, &e.who.program),
            name: if e.name.is_empty() { name_of(&e.who.program) } else { e.name.clone() },
            running: false,
            choice: e.choice,
            tip: String::new(),
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An icon's identity on the platform (GitHub issue 13): its program's file, asked of Windows,
    /// and its own id. A program restarted (a new window of the same file) and a changed tooltip
    /// keep it; the second icon of a program is another one. Two windows of this test's own
    /// process stand for the program before and after its restart (never shown).
    #[test]
    fn an_icon_keeps_its_identity_across_a_restart_and_a_new_tooltip() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_POPUP};
        let class = crate::util::wide("STATIC");
        // SAFETY: two plain windows of a system class, never shown, destroyed at the end.
        let (first, second) = unsafe {
            let make = || CreateWindowExW(0, class.as_ptr(), std::ptr::null(), WS_POPUP, 0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
            (make(), make())
        };
        assert!(!first.is_null() && !second.is_null());
        let icon = |hwnd: HWND, uid: u32, tip: &str| TrayIcon {
            hwnd: hwnd as isize,
            uid,
            guid: [0; 16],
            callback: 0,
            version: 0,
            tip: tip.into(),
            show_tip: false,
            picture: None,
            hidden: false,
        };
        let before = identity(&icon(first, 1, "3 new messages")).expect("this test's own program file");
        assert!(before.program.to_lowercase().ends_with(".exe"));
        assert!(before.same(&identity(&icon(second, 1, "no new messages")).unwrap()), "restarted, another tooltip: the same icon");
        assert!(!before.same(&identity(&icon(first, 2, "3 new messages")).unwrap()), "its second icon is another one");
        // SAFETY: our own windows.
        unsafe {
            DestroyWindow(first);
            DestroyWindow(second);
        }
    }

    #[test]
    fn a_file_that_is_not_the_list_is_kept_and_not_written() {
        // (The data folder is the tests' scratch one: `test-scratch`.)
        let p = path();
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let other = "something that is not the list\n";
        std::fs::write(&p, other).unwrap();
        *LIST.lock().unwrap() = None;
        let who = Identity::new(r"C:\Test\test.exe", [0; 16], 1);
        assert!(!set(&[(who.clone(), "Test".into(), Choice::Hide)]), "refused");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), other, "kept as it was");
        assert_eq!(choices().choice(&who), Choice::Hide, "held for this run");
        // A list it can read is written whole and read back.
        std::fs::remove_file(&p).unwrap();
        *LIST.lock().unwrap() = None;
        assert!(set(&[(who.clone(), "Test".into(), Choice::Hide)]));
        *LIST.lock().unwrap() = None;
        assert_eq!(choices().choice(&who), Choice::Hide, "read back from the file");
        // An unreadable one (UTF-16) is kept too.
        std::fs::write(&p, [0xFF, 0xFE, b'h', 0]).unwrap();
        *LIST.lock().unwrap() = None;
        assert!(!set(&[(who, "Test".into(), Choice::Show)]));
        assert_eq!(std::fs::read(&p).unwrap(), [0xFF, 0xFE, b'h', 0]);
        std::fs::remove_file(&p).unwrap();
        *LIST.lock().unwrap() = None;
    }
}
