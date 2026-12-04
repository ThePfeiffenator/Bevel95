//! What XP's task pane's links open that the folder window's menus have no command for
//! (`bevel_core::folder::xp_tasks`; decisions.md, "XP folder windows", the task pane): each through
//! Windows' documented means, nothing of its own done to a file.
//!
//! - Move / Copy: Windows' own folder picker (`SHBrowseForFolderW`, the very window XP's "Move
//!   Items" was), then the folder program's existing move and copy (`file_ops::drop_files`: Windows'
//!   file machinery, its questions, Undo), on the items picked before the picker opened, if they are
//!   still in the window.
//! - Share: the folder's Properties at its Sharing page (`SHObjectProperties`).
//! - E-mail: the default mail program's new message with the files attached (Simple MAPI,
//!   `MAPISendMailW` in mapi32.dll); without a mail program that takes it, Settings' Default apps.
//! - Print: the file's own Print command (`ShellExecuteExW`, verb "print").

use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use bevel_winkit::log::log;
use bevel_winkit::util::wide;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Shell::{
    ASSOCSTR_COMMAND, AssocQueryStringW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SEE_MASK_NOASYNC, SHBrowseForFolderW, SHELLEXECUTEINFOW,
    SHGetPathFromIDListW, SHOP_FILEPATH, SHObjectProperties, ShellExecuteExW,
};

/// Whether a file of this name has Windows' Print command (XP showed "Print this file" only
/// then). Asked of Windows' file associations once per ending.
pub fn printable(name: &str) -> bool {
    thread_local! {
        static KNOWN: std::cell::RefCell<std::collections::HashMap<String, bool>> = Default::default();
    }
    let Some(ending) = Path::new(name).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())) else { return false };
    if let Some(known) = KNOWN.with(|k| k.borrow().get(&ending).copied()) {
        return known;
    }
    let (assoc, verb) = (wide(&ending), wide("print"));
    let mut len = 0u32;
    // SAFETY: null-terminated strings; a null out-buffer asks only for the length.
    let hr = unsafe { AssocQueryStringW(0, ASSOCSTR_COMMAND, assoc.as_ptr(), verb.as_ptr(), null_mut(), &mut len) };
    let has = hr >= 0 && len > 0;
    KNOWN.with(|k| k.borrow_mut().insert(ending, has));
    has
}

/// Windows' folder picker over `owner` with XP's words; the folder picked.
pub fn pick_folder(owner: HWND, moving: bool, what: &str) -> Option<PathBuf> {
    let title = wide(&format!("Select the place where you want to {} '{what}'. Then click the {} button.", if moving { "move" } else { "copy" }, if moving { "Move" } else { "Copy" }));
    let info = BROWSEINFOW {
        hwndOwner: owner,
        pidlRoot: null_mut(),
        pszDisplayName: null_mut(),
        lpszTitle: title.as_ptr(),
        ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
        lpfn: None,
        lParam: 0,
        iImage: 0,
    };
    // SAFETY: a filled structure; the list it gives back is freed here.
    unsafe {
        bevel_winkit::com::init();
        let list = SHBrowseForFolderW(&info);
        if list.is_null() {
            return None;
        }
        let mut path = [0u16; 32768];
        let ok = SHGetPathFromIDListW(list, path.as_mut_ptr()) != 0;
        CoTaskMemFree(list as *const _);
        if !ok {
            log("folders: the picked place is not a folder on a disk");
            return None;
        }
        let n = path.iter().position(|&c| c == 0).unwrap_or(0);
        // (the name as Windows gave it, never changed by a lossy reading)
        use std::os::windows::ffi::OsStringExt;
        Some(PathBuf::from(std::ffi::OsString::from_wide(&path[..n])))
    }
}

/// Why the picked place is not taken (the review of 2026-11-30, finding 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not a folder that exists now (a .zip the picker offered, a file, a folder gone meanwhile).
    NotAFolder,
    /// A drop there would do nothing: into an item itself or a folder inside it, or a move into the
    /// folder the items already lie in (`drag::drop_acts`: a drop does nothing then, and says
    /// nothing).
    DropWouldNot,
}

impl Refusal {
    pub fn log(self) -> &'static str {
        match self {
            Refusal::NotAFolder => "the picked place is not an existing folder",
            Refusal::DropWouldNot => "a drop there would do nothing",
        }
    }

    /// The message shown, if any (as a drop, none when a drop would do nothing).
    pub fn words(self, moving: bool) -> Option<(&'static str, String)> {
        match self {
            Refusal::NotAFolder => Some((
                if moving { "Error Moving File or Folder" } else { "Error Copying File or Folder" },
                format!("Cannot {} to the place you picked: it is not a folder. Pick a folder and try again.", if moving { "move" } else { "copy" }),
            )),
            Refusal::DropWouldNot => None,
        }
    }
}

/// Whether `sources` may go into the picked place `dest` by `effect`: `dest` a folder that exists
/// now (not a file, not a .zip, followed as Windows follows a folder's link), and a drop there
/// would act (`drag::drop_acts`, the drop's own rule). Asked right before the job starts.
pub fn picked_destination(sources: &[String], dest: &Path, effect: bevel_core::drag::Effect) -> Result<(), Refusal> {
    picked_with(sources, dest, effect, |p| std::fs::metadata(p).is_ok_and(|m| m.is_dir()))
}

fn picked_with(sources: &[String], dest: &Path, effect: bevel_core::drag::Effect, is_dir: impl Fn(&Path) -> bool) -> Result<(), Refusal> {
    if !dest.is_absolute() || !is_dir(dest) {
        return Err(Refusal::NotAFolder);
    }
    if !bevel_core::drag::drop_acts(effect, sources, &dest.to_string_lossy()) {
        return Err(Refusal::DropWouldNot);
    }
    Ok(())
}

/// The folder's Properties at its Sharing page.
pub fn share(owner: HWND, folder: &Path) {
    let (path, page) = (wide(&folder.to_string_lossy()), wide("Sharing"));
    // SAFETY: null-terminated strings; Windows shows its own window.
    if unsafe { SHObjectProperties(owner, SHOP_FILEPATH as u32, path.as_ptr(), page.as_ptr()) } == 0 {
        log("folders: Share this folder: Windows' Properties did not open");
    }
}

/// The file's own Print command, on a thread of its own with COM (a program that prints through
/// DDE must never hold the window: the review of 2026-11-30, finding 8). Not owned by the window
/// (the window may close meanwhile).
pub fn print(_owner: HWND, file: PathBuf) {
    // (No file operation: counted, no mark for Setup: the review of 2026-12-03, finding 2.)
    bevel_winkit::file_ops::on_thread_not_files("folders print", move || {
        let (verb, path) = (wide("print"), wide(&file.to_string_lossy()));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC,
            hwnd: null_mut(),
            lpVerb: verb.as_ptr(),
            lpFile: path.as_ptr(),
            nShow: 1,
            ..unsafe { std::mem::zeroed() }
        };
        // SAFETY: a filled structure with null-terminated strings.
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            log("folders: Print this file: Windows' Print command did not start");
        }
    });
}

/// "E-mail this folder's files": at most this many files, of at most this many bytes together
/// (the review of 2026-11-30, finding 4); more and nothing is attached, a message says why.
pub const MAIL_MOST_FILES: usize = 100;
pub const MAIL_MOST_BYTES: u64 = 25 * 1024 * 1024;

/// What is attached for `items` (selected files and folders): a file as it is; a folder its plain
/// files directly in it that a folder window shows (Windows' hidden-files switches, as the
/// listing: `seen`), never a link or junction (a reparse point), never what is inside a subfolder.
/// `Err` with the count and size when over the limits.
pub fn attachments(items: &[(PathBuf, bool)], seen: impl Fn(&Path) -> Vec<bevel_winkit::shell::Seen>) -> Result<Vec<PathBuf>, (usize, u64)> {
    const REPARSE_POINT: u32 = 0x400;
    let mut files: Vec<(PathBuf, u64)> = Vec::new();
    for (p, folder) in items {
        if *folder {
            files.extend(seen(p).into_iter().filter(|s| !s.folder && s.attributes & REPARSE_POINT == 0).map(|s| (s.path, s.size)));
        } else {
            let size = std::fs::symlink_metadata(p).map(|m| m.len()).unwrap_or(0);
            files.push((p.clone(), size));
        }
    }
    let total: u64 = files.iter().map(|f| f.1).sum();
    if files.len() > MAIL_MOST_FILES || total > MAIL_MOST_BYTES {
        return Err((files.len(), total));
    }
    Ok(files.into_iter().map(|f| f.0).collect())
}

/// A new message of the default mail program with the attachments of `items` (`attachments`;
/// Simple MAPI), on a counted job's thread of its own with COM (the compose window may wait for
/// the person; the program does not end under it: the review of 2026-11-30, finding 5). Without a
/// mail program Settings' Default apps; another answer of the mail program a plain message.
pub fn email(items: Vec<PathBuf>) {
    // (No file operation: counted, but no mark: Setup does not wait on a message being written,
    // nor tell it as a copy: the review of 2026-12-03, finding 2.)
    bevel_winkit::file_ops::on_thread_not_files("folders e-mail", move || {
        let items: Vec<(PathBuf, bool)> = items.into_iter().map(|p| {
            let folder = std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir());
            (p, folder)
        }).collect();
        let files = match attachments(&items, |dir| bevel_winkit::shell::list_folder(dir).map(|l| l.0).unwrap_or_default()) {
            Ok(f) => f,
            Err((n, bytes)) => {
                log("folders: E-mail: over the limit of files or size: nothing attached");
                message(&format!(
                    "These are {n} files of {:.1} MB together. Bevel95 attaches at most {MAIL_MOST_FILES} files of {} MB together to one message. Select fewer files and try again.",
                    bytes as f64 / 1048576.0,
                    MAIL_MOST_BYTES / 1048576
                ));
                return;
            }
        };
        match send_mail(&files) {
            Mail::Taken => {}
            Mail::NoProgram => {
                log("folders: E-mail: no mail program; Settings' Default apps opened");
                open("ms-settings:defaultapps");
            }
            Mail::Failed(code) => {
                log(&format!("folders: E-mail: the mail program answered {code}"));
                message("Your mail program could not make the message with these files. A file may be open in another program, or have been moved.");
            }
        }
    });
}

/// Windows' own message box with fixed words (from a job's thread, which has no window of the kit).
fn message(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MessageBoxW};
    let (text, title) = (wide(text), wide("E-mail"));
    // SAFETY: null-terminated strings; no owner.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND) };
}

#[repr(C)]
struct MapiFileDescW {
    reserved: u32,
    flags: u32,
    position: u32,
    path_name: *const u16,
    file_name: *const u16,
    file_type: *const core::ffi::c_void,
}

#[repr(C)]
struct MapiMessageW {
    reserved: u32,
    subject: *const u16,
    note_text: *const u16,
    message_type: *const u16,
    date_received: *const u16,
    conversation_id: *const u16,
    flags: u32,
    originator: *const core::ffi::c_void,
    recip_count: u32,
    recips: *const core::ffi::c_void,
    file_count: u32,
    files: *const MapiFileDescW,
}

type SendMailW = unsafe extern "system" fn(usize, usize, *const MapiMessageW, u32, u32) -> u32;
const MAPI_LOGON_UI: u32 = 0x1;
/// The compose window always shows: nothing is ever sent without the person seeing it and
/// pressing Send (the review of 2026-11-30 checked it; `the_message_is_always_shown_first`).
const MAPI_DIALOG: u32 = 0x8;
const SEND_FLAGS: u32 = MAPI_LOGON_UI | MAPI_DIALOG;

/// What the mail program answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mail {
    /// Sent, or closed by the person (SUCCESS_SUCCESS 0, MAPI_USER_ABORT 1).
    Taken,
    /// No mail program: mapi32 or MAPISendMailW missing, or MAPI_E_FAILURE (2),
    /// MAPI_E_LOGIN_FAILURE (3), MAPI_E_NOT_SUPPORTED (26).
    NoProgram,
    /// Any other answer (a locked or moved file, too many files, memory ...).
    Failed(u32),
}

/// A mail program's answer as `Mail` (the review of 2026-11-30, finding 6).
pub fn mail_answer(r: u32) -> Mail {
    match r {
        0 | 1 => Mail::Taken,
        2 | 3 | 26 => Mail::NoProgram,
        r => Mail::Failed(r),
    }
}

/// Simple MAPI's MAPISendMailW (Windows 8 and later's mapi32.dll, documented).
fn send_mail(files: &[PathBuf]) -> Mail {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    let paths: Vec<Vec<u16>> = files.iter().map(|f| wide(&f.to_string_lossy())).collect();
    let names: Vec<Vec<u16>> = files.iter().map(|f| wide(&f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())).collect();
    let descs: Vec<MapiFileDescW> = paths
        .iter()
        .zip(&names)
        .map(|(p, n)| MapiFileDescW { reserved: 0, flags: 0, position: u32::MAX, path_name: p.as_ptr(), file_name: n.as_ptr(), file_type: null() })
        .collect();
    let message = MapiMessageW {
        reserved: 0,
        subject: null(),
        note_text: null(),
        message_type: null(),
        date_received: null(),
        conversation_id: null(),
        flags: 0,
        originator: null(),
        recip_count: 0,
        recips: null(),
        file_count: descs.len() as u32,
        files: descs.as_ptr(),
    };
    // SAFETY: Windows' own mapi32.dll by its whole path; the documented signature of
    // MAPISendMailW; every string and the file list live until it returns.
    unsafe {
        let dll = wide(&bevel_winkit::shell::system_program("mapi32.dll"));
        let lib = LoadLibraryW(dll.as_ptr());
        if lib.is_null() {
            return Mail::NoProgram;
        }
        let Some(f) = GetProcAddress(lib, c"MAPISendMailW".as_ptr().cast()) else { return Mail::NoProgram };
        let send: SendMailW = std::mem::transmute(f);
        mail_answer(send(0, 0, &message, SEND_FLAGS, 0))
    }
}

/// Windows' own page or program (a shell name or a Settings page).
pub fn open(target: &str) {
    let (verb, file) = (wide("open"), wide(target));
    // SAFETY: null-terminated strings.
    let r = unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(null_mut(), verb.as_ptr(), file.as_ptr(), null(), null(), 1) };
    if r as usize <= 32 {
        log(&format!("folders: could not open a task's page ({})", r as usize));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevel_core::drag::Effect;

    #[test]
    fn the_message_is_always_shown_first() {
        assert_eq!(SEND_FLAGS & MAPI_DIALOG, MAPI_DIALOG);
    }

    #[test]
    fn only_no_mail_program_opens_default_apps() {
        assert_eq!(mail_answer(0), Mail::Taken);
        assert_eq!(mail_answer(1), Mail::Taken);
        for r in [2, 3, 26] {
            assert_eq!(mail_answer(r), Mail::NoProgram);
        }
        for r in [5, 9, 11, 12, 17] {
            assert_eq!(mail_answer(r), Mail::Failed(r));
        }
    }

    /// The picked place: an existing folder only, and only where a drop would act.
    #[test]
    fn the_picked_place_follows_the_drops_rules() {
        let dirs = ["C:\\T", "C:\\T\\Sub", "C:\\Other"];
        let is_dir = |p: &Path| dirs.iter().any(|d| Path::new(d) == p);
        let one = vec!["C:\\T\\Sub".to_string()];
        let file = vec!["C:\\T\\a.txt".to_string()];
        // A file, a .zip, a place gone: refused.
        assert_eq!(picked_with(&file, Path::new("C:\\T\\pack.zip"), Effect::Copy, is_dir), Err(Refusal::NotAFolder));
        assert_eq!(picked_with(&file, Path::new("C:\\Gone"), Effect::Move, is_dir), Err(Refusal::NotAFolder));
        assert_eq!(picked_with(&file, Path::new("relative"), Effect::Move, |_| true), Err(Refusal::NotAFolder));
        // Into itself or its own subfolder: what a drop does (nothing).
        assert_eq!(picked_with(&one, Path::new("C:\\T\\Sub"), Effect::Copy, |_| true), Err(Refusal::DropWouldNot));
        assert_eq!(picked_with(&one, Path::new("C:\\T\\Sub\\Deeper"), Effect::Move, |_| true), Err(Refusal::DropWouldNot));
        // Moved into the folder it is in: nothing; copied there: a copy, as a drop.
        assert_eq!(picked_with(&file, Path::new("C:\\T"), Effect::Move, is_dir), Err(Refusal::DropWouldNot));
        assert_eq!(picked_with(&file, Path::new("C:\\T"), Effect::Copy, is_dir), Ok(()));
        assert_eq!(picked_with(&file, Path::new("C:\\Other"), Effect::Move, is_dir), Ok(()));
        assert!(Refusal::NotAFolder.words(true).is_some() && Refusal::DropWouldNot.words(false).is_none());
    }

    /// E-mail attaches only plain files the window shows, never links, never a subfolder's files,
    /// and nothing over the limits.
    #[test]
    fn e_mail_attaches_only_what_the_window_shows() {
        use bevel_winkit::shell::Seen;
        let seen = |p: &str, folder: bool, size: u64, attributes: u32| Seen { path: PathBuf::from(p), folder, size, modified: 0, attributes };
        let listing = |_: &Path| vec![seen("C:\\F\\a.txt", false, 10, 0), seen("C:\\F\\Sub", true, 0, 0x10), seen("C:\\F\\link.txt", false, 0, 0x400)];
        let got = attachments(&[(PathBuf::from("C:\\F"), true)], listing).unwrap();
        assert_eq!(got, vec![PathBuf::from("C:\\F\\a.txt")]);
        let many = |_: &Path| (0..=MAIL_MOST_FILES).map(|k| seen(&format!("C:\\F\\{k}.txt"), false, 1, 0)).collect();
        assert_eq!(attachments(&[(PathBuf::from("C:\\F"), true)], many), Err((MAIL_MOST_FILES + 1, MAIL_MOST_FILES as u64 + 1)));
        let big = |_: &Path| vec![seen("C:\\F\\big.iso", false, MAIL_MOST_BYTES + 1, 0)];
        assert!(attachments(&[(PathBuf::from("C:\\F"), true)], big).is_err());
    }
}
