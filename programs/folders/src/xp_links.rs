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
        Some(PathBuf::from(String::from_utf16_lossy(&path[..n])))
    }
}

/// The folder's Properties at its Sharing page.
pub fn share(owner: HWND, folder: &Path) {
    let (path, page) = (wide(&folder.to_string_lossy()), wide("Sharing"));
    // SAFETY: null-terminated strings; Windows shows its own window.
    if unsafe { SHObjectProperties(owner, SHOP_FILEPATH as u32, path.as_ptr(), page.as_ptr()) } == 0 {
        log("folders: Share this folder: Windows' Properties did not open");
    }
}

/// The file's own Print command.
pub fn print(owner: HWND, file: &Path) {
    let (verb, path) = (wide("print"), wide(&file.to_string_lossy()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        hwnd: owner,
        lpVerb: verb.as_ptr(),
        lpFile: path.as_ptr(),
        nShow: 1,
        ..unsafe { std::mem::zeroed() }
    };
    // SAFETY: a filled structure with null-terminated strings.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        log("folders: Print this file: Windows' Print command did not start");
    }
}

/// A new message of the default mail program with `files` attached (Simple MAPI), on a thread of
/// its own (the mail program's window may wait for the person); without a mail program that takes
/// it, Settings' Default apps (logged).
pub fn email(items: Vec<PathBuf>) {
    let spawned = std::thread::Builder::new().name("folders e-mail".into()).spawn(move || {
        // A folder gives the files directly in it ("E-mail this folder's files").
        let mut files = Vec::new();
        for p in items {
            if p.is_dir() {
                if let Ok(list) = std::fs::read_dir(&p) {
                    files.extend(list.flatten().map(|e| e.path()).filter(|e| e.is_file()));
                }
            } else if p.is_file() {
                files.push(p);
            }
        }
        if !send_mail(&files) {
            log("folders: E-mail: no mail program took the message; Settings' Default apps opened");
            open("ms-settings:defaultapps");
        }
    });
    if let Err(e) = spawned {
        log(&format!("folders: could not start the e-mail: {e}"));
    }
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
const MAPI_DIALOG: u32 = 0x8;

/// Simple MAPI's MAPISendMailW (Windows 8 and later's mapi32.dll, documented): true when a mail
/// program took the message (sent, or closed by the person).
fn send_mail(files: &[PathBuf]) -> bool {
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
            return false;
        }
        let Some(f) = GetProcAddress(lib, c"MAPISendMailW".as_ptr().cast()) else { return false };
        let send: SendMailW = std::mem::transmute(f);
        let r = send(0, 0, &message, MAPI_LOGON_UI | MAPI_DIALOG, 0);
        // SUCCESS_SUCCESS 0, MAPI_USER_ABORT 1: a mail program answered.
        if r > 1 {
            log(&format!("folders: MAPISendMailW answered {r}"));
        }
        r <= 1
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
