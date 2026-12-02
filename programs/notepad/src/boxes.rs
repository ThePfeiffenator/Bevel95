//! Notepad's small windows: the Find window (98's common Find dialog as a kit form, it stays open
//! beside Notepad) and the shell's About box, as the other programs have it.

use bevel_core::calculator::dialogs::{About, Part as AboutPart};
use bevel_core::notepad::find::{FindDialog, Part, Search};
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::log;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetForegroundWindow};

use crate::Notepad;

pub struct Finding {
    form: FindDialog,
}

impl Hosted for Finding {
    type F = FindDialog;
    fn form(&self) -> &FindDialog {
        &self.form
    }
    fn form_mut(&mut self) -> &mut FindDialog {
        &mut self.form
    }
    fn request_close() {
        kit::close::<Finding>();
    }
    fn activate(part: Part) {
        match part {
            Part::FindNext => {
                if let Some(search) = kit::with::<Finding, _>(|f| f.form.search()) {
                    search_for(&search);
                }
            }
            Part::Cancel | Part::Close => kit::close::<Finding>(),
            _ => {}
        }
    }
}

/// Looks for `search` in Notepad's text; not found: 98's "Cannot find" message.
fn search_for(search: &Search) {
    let found = kit::with::<Notepad, _>(|p| p.form.find_next(search)).unwrap_or(false);
    kit::update::<Notepad>(|_| {});
    if !found {
        crate::files::message(&bevel_core::notepad::cannot_find(&search.what));
    }
}

fn near_notepad(w: i32, h: i32) -> (i32, i32) {
    let mut r = RECT::default();
    if let Some(hwnd) = kit::hwnd::<Notepad>() {
        // SAFETY: our own window and a local rectangle.
        unsafe { GetWindowRect(hwnd, &mut r) };
    }
    let scale = kit::look_of::<Notepad>().map(|l| l.scale).unwrap_or_default();
    crate::on_screen((r.left + scale.at(50), r.top + scale.at(162)), w, h)
}

/// Search > Find...: the Find window (brought forward when it is open already).
pub fn find() {
    if let Some(&hwnd) = kit::windows::<Finding>().first() {
        // SAFETY: our own window.
        unsafe { SetForegroundWindow(hwnd) };
        return;
    }
    let (Some(owner), Some(look)) = (kit::hwnd::<Notepad>(), kit::look_of::<Notepad>()) else { return };
    let Some(form) = kit::with::<Notepad, _>(|p| FindDialog::new(p.form.era, &p.form.last_search)) else { return };
    if kit::open_as(Kind::Owned { owner }, Finding { form }, look, near_notepad).is_none() {
        log("Notepad: the Find window could not be shown");
    }
}

/// Search > Find Next (F3): the last search again; with none yet, the Find window (98's).
pub fn find_next() {
    let Some(last) = kit::with::<Notepad, _>(|p| p.form.last_search.clone()) else { return };
    if last.what.is_empty() {
        return find();
    }
    search_for(&last);
}

pub struct AboutBox {
    form: About,
}

impl Hosted for AboutBox {
    type F = About;
    fn form(&self) -> &About {
        &self.form
    }
    fn form_mut(&mut self) -> &mut About {
        &mut self.form
    }
    fn request_close() {
        kit::close::<AboutBox>();
    }
    fn activate(part: AboutPart) {
        if matches!(part, AboutPart::Ok | AboutPart::Close) {
            kit::close::<AboutBox>();
        }
    }
}

/// Help > About Notepad: the shell's About box, as the other programs'.
pub fn about() {
    let (Some(owner), Some(look), Some(era)) = (kit::hwnd::<Notepad>(), kit::look_of::<Notepad>(), kit::with::<Notepad, _>(|p| p.form.era)) else { return };
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure's size is set and the buffer is writable.
    let kib = (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullTotalPhys / 1024);
    let form = About::for_program(era, kib, "Notepad", "About Notepad", bevel_core::notepad::icon(32));
    if kit::open_as(Kind::Dialog { owner }, AboutBox { form }, look, near_notepad).is_none() {
        log("Notepad: About could not be shown");
    }
}
