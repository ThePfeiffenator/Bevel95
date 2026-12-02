//! Notepad's File menu on the Windows side: New, Open, Save, Save As, Exit and the window's X, and a
//! file given on the command line (decisions.md, "Notepad", step 3). A text editor holds a person's
//! words and writes their files, so:
//!
//! - A file is never changed on disk unless the person chose Save (or Save As and a name).
//! - Saving writes under a temporary name in the same folder and then puts it in place in one step
//!   (`state_file::write_whole`): a failed save leaves the old file whole, and says so.
//! - Save writes the file back in its own encoding, line endings and mark (`notepad::encoding`); a
//!   file whose bytes would not come back exactly was opened read-only and Save never writes over
//!   it; a character the file's encoding cannot hold is never replaced: Save refuses and says why.
//! - Save does not write over a file another program changed since it was read or saved.
//! - Changed text is never left without 98's question (New, Open, Exit, the X, Alt+F4, the taskbar's
//!   Close, Windows ending).
//! - Reading and writing run on a thread of their own (`winkit::off_thread`): the window stays alive
//!   (its title says it is reading), the text shown stays until the new one is read.
//! - The log gets no file names and no text (the log's rule).

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::time::SystemTime;

use bevel_core::notepad::encoding::{self, Ansi, Decoded, Encoding, Format, Unfaithful};
use bevel_core::paint_app::question::{Answer, Part as QPart, SaveQuestion};
use bevel_winkit::confirm::Place;
use bevel_winkit::file_window::{self, Ask};
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::log;
use bevel_winkit::{off_thread, state_file};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Globalization::{CPINFO, GetACP, GetCPInfo, MB_ERR_INVALID_CHARS, MultiByteToWideChar};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SetForegroundWindow, SetWindowTextW};

use crate::Notepad;

/// 98's file kinds in Open and Save As.
const KINDS: [(&str, &str); 2] = [("Text Documents (*.txt)", "*.txt"), ("All Files (*.*)", "*.*")];

/// A file's size and last change, as read or saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
}

fn stamp_of(path: &str) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    Some(Stamp { len: m.len(), modified: m.modified().ok() })
}

/// What comes after the text is left (once saved or not).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum After {
    New,
    Open,
    Exit,
}

thread_local! {
    static ASKED: RefCell<Option<After>> = const { RefCell::new(None) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static ANSI: RefCell<Option<Ansi>> = const { RefCell::new(None) };
}

/// The PC's ANSI code page as a table (read once): 1252 on a Western Windows; another single-byte
/// code page byte by byte from Windows; for a code page of several bytes a character (Chinese,
/// Japanese, Korean Windows) 1252, which gives every byte back as it was (PROVISIONAL: such a file
/// shows as 1252's letters).
fn pc_ansi() -> Ansi {
    if let Some(a) = ANSI.with(|a| a.borrow().clone()) {
        return a;
    }
    // SAFETY: plain queries; the out-structures are local and sized as Windows expects.
    let table = unsafe {
        let cp = GetACP();
        let mut info = CPINFO::default();
        if cp == 1252 || GetCPInfo(cp, &mut info) == 0 || info.MaxCharSize != 1 {
            if cp != 1252 {
                log(&format!("Notepad: the PC's code page {cp} is not one byte a character; ANSI files are read as code page 1252"));
            }
            Ansi::cp1252()
        } else {
            let mut chars = [None; 256];
            for (b, slot) in chars.iter_mut().enumerate() {
                let byte = b as u8;
                let mut w = [0u16; 2];
                let n = MultiByteToWideChar(cp, MB_ERR_INVALID_CHARS, &byte, 1, w.as_mut_ptr(), 2);
                if n == 1 {
                    *slot = char::from_u32(u32::from(w[0]));
                }
            }
            Ansi { number: cp, chars }
        }
    };
    ANSI.with(|a| *a.borrow_mut() = Some(table.clone()));
    table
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
    fn closed(&mut self) {
        ASKED.with(|a| a.borrow_mut().take());
    }
}

fn hwnd() -> Option<HWND> {
    kit::hwnd::<Notepad>()
}

fn place() -> Option<Place> {
    let owner = hwnd()?;
    let look = kit::look_of::<Notepad>()?;
    let era = kit::with::<Notepad, _>(|p| p.form.era)?;
    Some(Place { look, era, kind: Kind::Dialog { owner }, work: crate::work_area(&window_rect(owner)) })
}

fn window_rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    // SAFETY: our own window and a local out-rectangle.
    unsafe { GetWindowRect(hwnd, &mut r) };
    r
}

/// Notepad's message box: title Notepad, the warning picture, the text in lines (98's messages have
/// line breaks: Windows' own message box did them), OK.
pub(crate) fn message(text: &str) {
    let Some(place) = place() else { return };
    let form = SaveQuestion::message(place.era, text, "Notepad");
    let work = place.work;
    let opened = kit::open_another(place.kind, Telling { form }, place.look, |w, h| {
        (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
    });
    if opened.is_none() {
        log("Notepad: a message could not be shown");
    }
}

/// A message's window: any answer closes it.
pub struct Telling {
    form: SaveQuestion,
}

impl Hosted for Telling {
    type F = SaveQuestion;
    fn form(&self) -> &SaveQuestion {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SaveQuestion {
        &mut self.form
    }
    fn activate(_part: QPart) {
        kit::close::<Telling>();
    }
}

/// The window's own title follows the file's name (the taskbar shows it).
pub fn show_title() {
    let (Some(hwnd), Some(title)) = (hwnd(), kit::with::<Notepad, _>(|p| bevel_winkit::util::wide(bevel_core::kit::Form::title(&p.form)))) else {
        return;
    };
    // SAFETY: our own window and a NUL-terminated title.
    unsafe { SetWindowTextW(hwnd, title.as_ptr()) };
}

/// The window takes no input while a file window, a reading or a saving runs.
fn hold(busy: bool) {
    BUSY.with(|b| b.set(busy));
    if let Some(hwnd) = hwnd() {
        // SAFETY: our own window.
        unsafe {
            EnableWindow(hwnd, i32::from(!busy));
            if !busy {
                SetForegroundWindow(hwnd);
                // Disabling took the keyboard away from the window; it gets it back (else no key
                // reaches it until it is activated again).
                SetFocus(hwnd);
            }
        }
    }
}

fn busy() -> bool {
    BUSY.with(Cell::get)
}

/// Leaves the text for `after`: when it changed, 98's question first.
pub fn leave_then(after: After, by_keyboard: bool) {
    if busy() || !kit::windows::<Asking>().is_empty() {
        return;
    }
    let Some((modified, text)) = kit::with::<Notepad, _>(|p| (p.form.modified(), p.form.save_question())) else { return };
    if !modified {
        go(after);
        return;
    }
    let Some(place) = place() else { return };
    let form = SaveQuestion::new(place.era, &text, by_keyboard).titled("Notepad");
    let work = place.work;
    ASKED.with(|a| *a.borrow_mut() = Some(after));
    let opened = kit::open_as(place.kind, Asking { form }, place.look, |w, h| {
        (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
    });
    if opened.is_none() {
        log("Notepad: the question could not open; the text stays");
        ASKED.with(|a| a.borrow_mut().take());
    }
}

fn go(after: After) {
    match after {
        After::New => {
            kit::update::<Notepad>(|p| {
                p.form.new_text();
                p.stamp = None;
            });
            show_title();
        }
        After::Open => open_window(),
        After::Exit => crate::really_close(),
    }
}

fn ask(title: &str, name: &str, extension: Option<&str>) -> Option<Ask> {
    let owner = hwnd()?;
    let folder = kit::with::<Notepad, _>(|p| p.settings.folder.clone()).flatten();
    Some(Ask {
        title: title.into(),
        kinds: KINDS.iter().map(|&(a, b)| (a.into(), b.into())).collect(),
        folder,
        name: name.into(),
        extension: extension.map(Into::into),
        over: window_rect(owner),
    })
}

fn folder_of(path: &str) -> Option<String> {
    Path::new(path).parent().map(|p| p.to_string_lossy().into_owned()).filter(|s| !s.is_empty())
}

/// File > Open: Windows' Open window, then the file read.
fn open_window() {
    let Some(ask) = ask("Open", "", None) else { return };
    hold(true);
    let started = off_thread::run("notepad open window", move || file_window::open(&ask), |chosen| match chosen {
        Some(path) => read(path),
        None => hold(false),
    });
    if !started {
        hold(false);
    }
}

/// Why a file was not opened.
enum NotRead {
    TooLarge,
    Missing,
    Unreadable(Option<i32>),
}

/// Reads the whole file and decodes it, on the reading thread.
fn read_file(path: &str, ansi: &Ansi) -> Result<(Decoded, Option<Stamp>), NotRead> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { NotRead::Missing } else { NotRead::Unreadable(e.raw_os_error()) })?;
    let len = f.metadata().map_err(|e| NotRead::Unreadable(e.raw_os_error()))?.len();
    if len > bevel_core::notepad::MAX_FILE {
        return Err(NotRead::TooLarge);
    }
    let mut bytes = Vec::new();
    // What cannot be held in memory is refused, never a crash.
    bytes.try_reserve_exact(len as usize + 1).map_err(|_| NotRead::TooLarge)?;
    f.read_to_end(&mut bytes).map_err(|e| NotRead::Unreadable(e.raw_os_error()))?;
    if bytes.len() as u64 > bevel_core::notepad::MAX_FILE {
        return Err(NotRead::TooLarge);
    }
    let stamp = stamp_of(path);
    Ok((encoding::decode(&bytes, ansi), stamp))
}

/// Why a read-only file is read-only, in plain words.
fn read_only_message(path: &str, why: Unfaithful) -> String {
    let what = match why {
        Unfaithful::Nul => "contains characters that are not text (it may be a program's file)",
        Unfaithful::Undecodable => "contains bytes that are not text in its encoding",
        Unfaithful::MixedLineEnds => "ends its lines in more than one way",
    };
    format!("The {path} file {what}.\n\nNotepad could not save it without changing those parts, so it is opened read-only: it can be read and copied, not changed.")
}

/// Reads the file at `path` on a thread of its own; refused or unreadable, the text shown stays.
pub fn read(path: String) {
    if busy() {
        return;
    }
    hold(true);
    kit::update::<Notepad>(|p| p.form.set_reading(true));
    show_title();
    let ansi = pc_ansi();
    let reading = path.clone();
    let started = off_thread::run("notepad read", move || read_file(&reading, &ansi), move |result| {
        hold(false);
        match result {
            Ok((decoded, stamp)) => {
                let read_only = decoded.unfaithful;
                kit::update::<Notepad>(|p| {
                    p.form.opened(decoded, &path);
                    p.stamp = stamp;
                    p.settings.folder = folder_of(&path);
                });
                show_title();
                if let Some(why) = read_only {
                    log("Notepad: a file whose bytes would not come back exactly was opened read-only");
                    message(&read_only_message(&path, why));
                }
            }
            Err(why) => {
                kit::update::<Notepad>(|p| p.form.set_reading(false));
                show_title();
                match why {
                    NotRead::TooLarge => {
                        log("Notepad: a file over the size limit (or more than memory holds) was not opened");
                        message(&bevel_core::notepad::too_large(&path));
                    }
                    NotRead::Missing => message(&format!("Cannot find the {path} file.")),
                    NotRead::Unreadable(code) => {
                        log(&format!("Notepad: a file could not be read (error {code:?}); the text shown stays"));
                        message(&format!("Cannot open the {path} file.\n\nMake sure a disk is in the drive you specified."));
                    }
                }
            }
        }
    });
    if !started {
        hold(false);
        kit::update::<Notepad>(|p| p.form.set_reading(false));
    }
}

/// File > Save: to the file's own path in its own format, or through Save As when it has none.
pub fn save(after: Option<After>) {
    if busy() {
        return;
    }
    let Some((path, read_only, stamp)) = kit::with::<Notepad, _>(|p| (p.form.path.clone(), p.form.read_only, p.stamp)) else { return };
    let Some(path) = path else { return save_as(after) };
    if read_only.is_some() {
        message(&format!("The {path} file was opened read-only, so Notepad does not save over it.\n\nUse Save As to save the text under another name."));
        return;
    }
    // Another program changed the file since it was read or saved: not written over.
    if stamp.is_some() && stamp_of(&path) != stamp {
        log("Notepad: the file changed on the disk since it was read; Save did not write over it");
        message(&format!("The {path} file has been changed by another program since Notepad read it.\n\nTo keep both, use Save As to save this text under another name."));
        return;
    }
    let Some(format) = kit::with::<Notepad, _>(|p| p.form.format) else { return };
    match encode(format) {
        Ok(bytes) => write(path, bytes, format, after),
        Err(c) => {
            let _ = c;
            message(&format!(
                "The {path} file is saved as {}, which cannot hold some of the characters in the text.\n\nUse Save As to save it under another name as UTF-8.",
                format.encoding.name()
            ));
        }
    }
}

/// The text's bytes in `format` (the window's own thread: about 60 ms for 100 MB).
fn encode(format: Format) -> Result<Vec<u8>, encoding::CannotHold> {
    let ansi = pc_ansi();
    kit::with::<Notepad, _>(|p| {
        let mut out = Vec::with_capacity(p.form.text.bytes());
        encoding::encode_into(p.form.text.lines(), format, &ansi, &mut out).map(|()| out)
    })
    .unwrap_or_else(|| Ok(Vec::new()))
}

/// File > Save As: Windows' Save As window (it asks itself before a file that exists is chosen),
/// ".txt" added when no extension is typed; the text in its own format when that can hold it, else
/// UTF-8 (a read-only file's text: UTF-8, never over the file it came from).
pub fn save_as(after: Option<After>) {
    if busy() {
        return;
    }
    let name = kit::with::<Notepad, _>(|p| p.form.path.as_deref().and_then(|s| Path::new(s).file_name().map(|n| n.to_string_lossy().into_owned()))).flatten();
    let Some(ask) = ask("Save As", &name.unwrap_or_else(|| "*.txt".into()), Some("txt")) else { return };
    hold(true);
    let started = off_thread::run("notepad save window", move || file_window::save(&ask), move |chosen| {
        hold(false);
        let Some(path) = chosen else { return };
        let Some((format, read_only, own)) = kit::with::<Notepad, _>(|p| (p.form.format, p.form.read_only, p.form.path.clone())) else { return };
        if read_only.is_some() && own.as_deref().is_some_and(|o| bevel_core::text::same_name(o, &path)) {
            message(&format!("The {path} file was opened read-only, so Notepad does not save over it.\n\nChoose another name."));
            return;
        }
        let utf8 = Format { encoding: Encoding::Utf8 { mark: false }, line_end: format.line_end };
        let format = if read_only.is_some() { utf8 } else { format };
        match encode(format) {
            Ok(bytes) => write(path, bytes, format, after),
            Err(_) => match encode(utf8) {
                Ok(bytes) => write(path, bytes, utf8, after),
                Err(_) => message("Notepad could not save this text."),
            },
        }
    });
    if !started {
        hold(false);
    }
}

/// Writes `bytes` to `path` (a temporary name, then put in place); on success the title names it,
/// the text is unchanged from now on, and `after` follows; on a failure the old file is as it was,
/// a message says so, and `after` does not follow.
fn write(path: String, bytes: Vec<u8>, format: Format, after: Option<After>) {
    hold(true);
    let writing = path.clone();
    let started = off_thread::run(
        "notepad save",
        move || state_file::write_whole(Path::new(&writing), &bytes).map_err(|e| e.raw_os_error()),
        move |result| {
            hold(false);
            match result {
                Ok(()) => {
                    let stamp = stamp_of(&path);
                    kit::update::<Notepad>(|p| {
                        p.form.saved_as(&path, format);
                        p.stamp = stamp;
                        p.settings.folder = folder_of(&path);
                    });
                    show_title();
                    if let Some(after) = after {
                        go(after);
                    }
                }
                Err(code) => {
                    log(&format!("Notepad: a file could not be saved (error {code:?}); the file on the disk is as it was"));
                    message(&format!("Cannot create the {path} file.\n\nMake sure that the path and filename are correct. The file on the disk has not been changed."));
                }
            }
        },
    );
    if !started {
        hold(false);
    }
}

/// A file given on the command line: opened at the start (arguments starting with `--` are
/// Bevel95's own).
pub fn from_command_line() -> Option<String> {
    std::env::args_os().skip(1).filter_map(|a| a.into_string().ok()).find(|a| !a.starts_with("--") && !a.is_empty())
}
