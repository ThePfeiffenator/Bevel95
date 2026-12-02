//! The Desktop Icons window that Bevel95 Settings' Desktop page opens (GitHub issue 18):
//! `bevel_core::own_icons` draws it and handles its keys and mouse (`DesktopIconsWindow`, a window
//! of the control kit); this module opens it over Bevel95 Settings with what the desktop shows now
//! (`desktop::own_icons`) and hands OK's and Apply's changes to the desktop's thread
//! (`desktop::change_own_icons`), which keeps them in desktop.txt.

use bevel_core::own_icons::{DesktopIconsWindow, Part, Row};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::properties_window::SettingsHost;

/// The window, while it is open (one at a time).
pub struct OwnIconsHost {
    form: DesktopIconsWindow,
}

impl Hosted for OwnIconsHost {
    type F = DesktopIconsWindow;
    fn form(&self) -> &DesktopIconsWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut DesktopIconsWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        activate(part);
    }
}

/// Opens the window over Bevel95 Settings, which waits until it is closed. Nothing opens while
/// Bevel95's desktop is not there (the page's button is grayed while it is switched off).
pub fn open() {
    let Some(owner) = kit::hwnd::<SettingsHost>() else {
        return;
    };
    let Some(era) = with_app(|app| app.era) else {
        return;
    };
    let Some(now) = crate::desktop::own_icons() else {
        log("Desktop Icons: Bevel95's desktop is not there; the window was not opened");
        return;
    };
    let rows: Vec<(Row, bool)> = now.into_iter().map(|(system, shown, available)| (Row { system, available }, shown)).collect();
    let count = rows.len();
    let form = DesktopIconsWindow::new(era, rows, false);
    if kit::open_dialog(owner, OwnIconsHost { form }, |w, h| place(owner, w, h)).is_some() {
        log(&format!("opened Desktop Icons ({count} icons)"));
    }
}

/// Where the window goes: as Remove Shortcuts/Folders over Taskbar Properties, 33 to the right
/// of and 50 below the owner's top-left corner (PROVISIONAL), kept on the screen.
fn place(owner: HWND, w: i32, h: i32) -> (i32, i32) {
    let mut at = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: a valid place for the answer; the window is our own.
    if unsafe { GetWindowRect(owner, &mut at) } == 0 {
        log("Desktop Icons: GetWindowRect(Bevel95 Settings) failed");
    }
    with_app(|app| {
        let (s, m) = (app.scale, app.monitor);
        let x = (at.left + s.len(33)).min(m.right - w).max(m.left);
        let y = (at.top + s.len(50)).min(m.bottom - h).max(m.top);
        (x, y)
    })
    .unwrap_or((at.left, at.top))
}

/// Closes the window (Bevel95 Settings can be used again).
pub fn close() {
    kit::close::<OwnIconsHost>();
}

/// The bar's look or size changed: the window, if open, closes (its list belongs to the old look;
/// Desktop Icons... opens it again in the new one).
pub fn look_changed() {
    if kit::hwnd::<OwnIconsHost>().is_some() {
        log("Desktop Icons closed: the look or size changed");
        close();
    }
}

/// Hands the boxes changed since the last Apply to the desktop.
fn apply() {
    let Some((back, off)) = kit::with::<OwnIconsHost, _>(|h| h.form.changes()) else {
        return;
    };
    crate::desktop::change_own_icons(true, back);
    crate::desktop::change_own_icons(false, off);
    kit::update::<OwnIconsHost>(|h| h.form.applied_now());
}

/// Carries out a push button (or the title bar's X).
fn activate(part: Part) {
    match part {
        Part::Ok => {
            apply();
            close();
        }
        Part::Apply => apply(),
        Part::Cancel | Part::TitleClose => close(),
        Part::Row(_) => {}
    }
}
