//! Paint's File menu on the Windows side: New, Open, Save, Save As, the recent files, Exit and the
//! window's X, and a file given on the command line (decisions.md, "Paint", step 5).
//!
//! - A changed picture is never left without 98's question "Save changes to untitled?" (Yes saves
//!   first and goes on only if the save worked; No goes on; Cancel, Esc and its X stay).
//! - Windows 11's own Open and Save As windows (`winkit::file_window`) and every file read or
//!   written run on a thread of their own (`winkit::off_thread`): Paint's window never freezes on
//!   a slow drive; it is disabled meanwhile, so nothing changes the picture under a save.
//! - Saving is writing a person's file: under a temporary name in the same folder, then put in
//!   place in one step (`state_file::write_whole`), so a failed save leaves the old file whole.
//!   Over an existing file only after Windows' own Save As window asked (or Save to the file
//!   already open). A file that could not be read never becomes a blank picture: the picture
//!   shown stays and a message says why.
//! - The log gets no file names (the log's rule).

use std::cell::{Cell, RefCell};
use std::path::Path;

use bevel_core::paint_app::question::{Answer, Part as QPart, SaveQuestion};
use bevel_core::paint_app::{bmp, file};
use bevel_winkit::confirm::{self, Place};
use bevel_winkit::file_window::{self, Ask};
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::log;
use bevel_winkit::picture_file::{self, Refused};
use bevel_winkit::{off_thread, state_file};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetForegroundWindow, SetWindowTextW};

use crate::Paint;

/// What comes after the picture is left (once saved or not).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum After {
    New,
    Open,
    OpenPath(String),
    Exit,
}

thread_local! {
    /// What waits for the open question's answer.
    static ASKED: RefCell<Option<After>> = const { RefCell::new(None) };
    /// A file window, a reading or a saving is under way: other file commands wait.
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// The question's window.
pub struct Asking {
    form: SaveQuestion,
}

impl Hosted for Asking {
    type F = SaveQuestion;
    fn form(&self) -> &SaveQuestion {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SaveQuestion {
        &mut self.form
    }
    fn activate(part: QPart) {
        let after = ASKED.with(|a| a.borrow_mut().take());
        kit::close::<Asking>();
        let Some(after) = after else { return };
        match part.answer() {
            Answer::Yes => save(Some(after)),
            Answer::No => go(after),
            Answer::Cancel => {}
        }
    }
    /// Gone without an answer (Alt+F4, Paint closing): nothing of it is done.
    fn closed(&mut self) {
        ASKED.with(|a| a.borrow_mut().take());
    }
}

fn hwnd() -> Option<HWND> {
    kit::hwnd::<Paint>()
}

/// The place for a question or message: over Paint, in the middle of its screen's work area.
fn place() -> Option<Place> {
    let owner = hwnd()?;
    let look = kit::look_of::<Paint>()?;
    let era = kit::with::<Paint, _>(|p| p.form.era)?;
    Some(Place { look, era, kind: Kind::Dialog { owner }, work: crate::work_area(&window_rect(owner)) })
}

fn window_rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    // SAFETY: our own window and a local out-rectangle.
    unsafe { GetWindowRect(hwnd, &mut r) };
    r
}

/// Paint's message box: the look's error picture, `text` and OK.
pub(crate) fn message(text: &str) {
    if let Some(place) = place() {
        confirm::show_message(place, "Paint", text);
    }
}

/// The window's own title follows the picture's name (the taskbar shows it).
pub fn show_title() {
    let (Some(hwnd), Some(title)) = (hwnd(), kit::with::<Paint, _>(|p| bevel_winkit::util::wide(bevel_core::kit::Form::title(&p.form)))) else {
        return;
    };
    // SAFETY: our own window and a NUL-terminated title.
    unsafe { SetWindowTextW(hwnd, title.as_ptr()) };
}

/// Paint's window takes no input while a file window, a reading or a saving runs.
fn hold(busy: bool) {
    BUSY.with(|b| b.set(busy));
    if let Some(hwnd) = hwnd() {
        // SAFETY: our own window.
        unsafe {
            EnableWindow(hwnd, i32::from(!busy));
            if !busy {
                SetForegroundWindow(hwnd);
            }
        }
    }
}

fn busy() -> bool {
    BUSY.with(Cell::get)
}

/// Leaves the picture for `after`: when it changed, 98's question first.
pub fn leave_then(after: After, by_keyboard: bool) {
    if busy() || !kit::windows::<Asking>().is_empty() {
        return;
    }
    let Some((modified, text)) = kit::with::<Paint, _>(|p| (p.form.modified(), p.form.save_question())) else { return };
    if !modified {
        go(after);
        return;
    }
    let Some(place) = place() else { return };
    let form = SaveQuestion::new(place.era, &text, by_keyboard);
    let work = place.work;
    ASKED.with(|a| *a.borrow_mut() = Some(after));
    let opened = kit::open_as(place.kind, Asking { form }, place.look, |w, h| {
        (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
    });
    if opened.is_none() {
        log("Paint: the question could not open; the picture stays");
        ASKED.with(|a| a.borrow_mut().take());
    }
}

/// Goes on to `after` (the picture saved, or not to be).
fn go(after: After) {
    match after {
        After::New => {
            kit::update::<Paint>(|p| p.form.new_picture());
            show_title();
        }
        After::Open => open_window(),
        After::OpenPath(path) => read(path),
        After::Exit => crate::really_close(),
    }
}

/// What the file windows ask: over Paint, in the last picture's folder.
fn ask(title: &str, kinds: &[(&str, &str)], name: &str, extension: Option<&str>) -> Option<Ask> {
    let owner = hwnd()?;
    let folder = kit::with::<Paint, _>(|p| p.settings.folder.clone()).flatten();
    Some(Ask {
        title: title.into(),
        kinds: kinds.iter().map(|&(a, b)| (a.into(), b.into())).collect(),
        folder,
        name: name.into(),
        extension: extension.map(Into::into),
        over: window_rect(owner),
    })
}

/// File > Open: Windows' Open window, then the file read.
fn open_window() {
    let Some(ask) = ask("Open", &file::OPEN_KINDS, "", None) else { return };
    hold(true);
    let started = off_thread::run("paint open window", move || file_window::open(&ask), |chosen| match chosen {
        Some(path) => read(path),
        None => hold(false),
    });
    if !started {
        hold(false);
    }
}

/// Reads the picture at `path` (Bevel95's reader: BMP, JPEG, PNG, GIF) on a thread of its own;
/// a picture larger than 4096 x 4096 or unreadable is refused with a plain message, and the
/// picture shown stays.
pub fn read(path: String) {
    read_as(path, false);
}

/// Edit > Paste From...: Windows' Open window, then the picture read and pasted as a floating
/// selection (Paint's own reader, its limits and messages as Open's).
pub fn paste_from() {
    if busy() {
        return;
    }
    let Some(ask) = ask("Paste From", &file::OPEN_KINDS, "", None) else { return };
    hold(true);
    let started = off_thread::run("paint paste-from window", move || file_window::open(&ask), |chosen| match chosen {
        Some(path) => read_as(path, true),
        None => hold(false),
    });
    if !started {
        hold(false);
    }
}

/// Edit > Copy To...: Windows' Save As window, then the selection written as 98's 24-bit bitmap
/// (through the same whole-file writing as Save); the picture's own file and title stay.
pub fn copy_to() {
    if busy() {
        return;
    }
    let Some(bytes) = kit::with::<Paint, _>(|p| p.form.selection_content().map(|s| bmp::write24(&s))).flatten() else { return };
    let Some(ask) = ask("Copy To", &file::SAVE_KINDS, "", Some("bmp")) else { return };
    hold(true);
    let started = off_thread::run("paint copy-to window", move || file_window::save(&ask), move |chosen| {
        let Some(path) = chosen else { return hold(false) };
        let path = file::with_extension(&path);
        let started = off_thread::run(
            "paint copy to",
            move || state_file::write_whole(Path::new(&path), &bytes).map_err(|e| e.raw_os_error()),
            |result| {
                hold(false);
                if let Err(code) = result {
                    log(&format!("Paint: a selection could not be saved (error {code:?}); the file on the disk is as it was"));
                    message(file::CANNOT_SAVE);
                }
            },
        );
        if !started {
            hold(false);
        }
    });
    if !started {
        hold(false);
    }
}

/// Reads the picture at `path`: opened as the picture, or (`paste`) pasted as a selection.
fn read_as(path: String, paste: bool) {
    hold(true);
    let reading = path.clone();
    let started = off_thread::run(
        "paint read",
        move || picture_file::load_file(Path::new(&reading)).and_then(|b| picture_file::read_owned(std::borrow::Cow::Owned(b))),
        move |result| {
            hold(false);
            let refused = match result {
                Ok(picture) => match file::canvas_of(picture.width, picture.height, &picture.pixels) {
                    Some(canvas) if paste => {
                        kit::update::<Paint>(|p| {
                            p.form.paste_picture(canvas);
                            p.settings.folder = file::folder_of(&path);
                        });
                        return;
                    }
                    Some(canvas) => {
                        kit::update::<Paint>(|p| {
                            p.form.opened(canvas, &path);
                            p.settings.folder = file::folder_of(&path);
                        });
                        show_title();
                        return;
                    }
                    None => Refused::TooLarge,
                },
                Err(why) => why,
            };
            match refused {
                Refused::TooLarge => {
                    log("Paint: a picture larger than Paint takes was not opened");
                    message(file::TOO_LARGE);
                }
                Refused::Unreadable => {
                    log("Paint: a file could not be read as a picture; the picture shown stays");
                    message(file::CANNOT_READ);
                }
            }
        },
    );
    if !started {
        hold(false);
    }
}

/// File > Save: to the picture's file, or through Save As when it has none; then `after`.
pub fn save(after: Option<After>) {
    if busy() {
        return;
    }
    match kit::with::<Paint, _>(|p| p.form.path.clone()).flatten() {
        Some(path) => write(path, after),
        None => save_as(after),
    }
}

/// File > Save As: Windows' Save As window (it asks itself before a file that exists is
/// chosen), `.bmp` added when no extension is typed; then the picture written, then `after`.
pub fn save_as(after: Option<After>) {
    if busy() {
        return;
    }
    let name = kit::with::<Paint, _>(|p| p.form.path.as_deref().map(file::title_name)).flatten().unwrap_or_default();
    let Some(ask) = ask("Save As", &file::SAVE_KINDS, &name, Some("bmp")) else { return };
    hold(true);
    let started = off_thread::run("paint save window", move || file_window::save(&ask), move |chosen| match chosen {
        Some(path) => write(file::with_extension(&path), after),
        None => hold(false),
    });
    if !started {
        hold(false);
    }
}

/// Writes the picture as 98's 24-bit bitmap to `path` (a temporary name, then put in place);
/// on success the title names it, it is unchanged from now on, and `after` follows; on a failure
/// the old file is as it was, a message says so, and `after` does not follow.
fn write(path: String, after: Option<After>) {
    // A floating selection is dropped first: the file has what the window shows.
    let Some(bytes) = kit::with::<Paint, _>(|p| {
        p.form.drop_selection();
        bmp::write24(&p.form.picture)
    }) else {
        return;
    };
    kit::update::<Paint>(|_| {});
    hold(true);
    let writing = path.clone();
    let started = off_thread::run(
        "paint save",
        move || state_file::write_whole(Path::new(&writing), &bytes).map_err(|e| e.raw_os_error()),
        move |result| {
            hold(false);
            match result {
                Ok(()) => {
                    kit::update::<Paint>(|p| {
                        p.form.saved_as(&path);
                        p.settings.folder = file::folder_of(&path);
                    });
                    show_title();
                    if let Some(after) = after {
                        go(after);
                    }
                }
                Err(code) => {
                    log(&format!("Paint: a picture could not be saved (error {code:?}); the file on the disk is as it was"));
                    message(file::CANNOT_SAVE);
                }
            }
        },
    );
    if !started {
        hold(false);
    }
}

/// A file given on the command line ("Open with", a double-click on a picture): opened at the start.
pub fn from_command_line() -> Option<String> {
    // A path that is not text is no path to keep (never a lossy one).
    std::env::args_os().skip(1).filter_map(|a| a.into_string().ok()).find(|a| !a.starts_with("--") && !a.is_empty())
}
