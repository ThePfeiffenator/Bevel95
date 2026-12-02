//! Windows 11's own Open and Save As windows (`GetOpenFileNameW`, `GetSaveFileNameW`), a stand-in
//! until Bevel95 has each look's own file windows (Paint's first version, the owner's choice;
//! Display Properties' Browse... is the same stand-in, `wallpaper_browse.rs` in the bar).
//!
//! Each call blocks until the person answers: it is meant for a thread of its own
//! (`off_thread::run`), so a file window held up by the shell (a slow drive, a shell extension)
//! holds up only that thread. Its owner is a hidden window of that thread over the program's
//! window, so the two threads' input is never joined; the program disables its own window while
//! the file window is open. Nothing of a file's name or path is logged here.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_DONTADDTORECENT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GW_ENABLEDPOPUP, GetWindow, SetForegroundWindow, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::log::log;
use crate::util::wide;

/// What a file window asks.
#[derive(Clone)]
pub struct Ask {
    /// The window's title ("Open", "Save As").
    pub title: String,
    /// The kinds offered: (name, patterns), e.g. ("Bitmap Files (*.bmp)", "*.bmp").
    pub kinds: Vec<(String, String)>,
    /// The folder it opens in (None: Windows' choice).
    pub folder: Option<String>,
    /// The name it starts with (Save As).
    pub name: String,
    /// The extension added when none is typed (Save As: "bmp").
    pub extension: Option<String>,
    /// The program's window on the screen: the file window comes over it.
    pub over: RECT,
}

/// The Open window; the chosen file's full path, or None (Cancel, or a path that is not text).
pub fn open(ask: &Ask) -> Option<String> {
    run(ask, false)
}

/// The Save As window; Windows itself asks before a file that exists is chosen
/// (OFN_OVERWRITEPROMPT). The chosen full path, or None.
pub fn save(ask: &Ask) -> Option<String> {
    run(ask, true)
}

/// The filter string Windows wants: name, NUL, patterns, NUL, ..., NUL.
fn filter(kinds: &[(String, String)]) -> Vec<u16> {
    let mut s = String::new();
    for (name, patterns) in kinds {
        s.push_str(name);
        s.push('\0');
        s.push_str(patterns);
        s.push('\0');
    }
    s.push('\0');
    s.encode_utf16().collect()
}

/// The hidden owner of the file window open now (0: none).
static OWNER: AtomicUsize = AtomicUsize::new(0);

/// Brings the open file window forward (the program's own window, disabled meanwhile, was clicked:
/// the review of 2026-12-01, finding 15). Nothing when no file window is open.
pub fn bring_forward() {
    let owner = OWNER.load(Ordering::SeqCst) as HWND;
    if owner.is_null() {
        return;
    }
    // SAFETY: plain calls on a window handle Windows checks itself (a gone one fails harmlessly).
    unsafe {
        let popup = GetWindow(owner, GW_ENABLEDPOPUP);
        if !popup.is_null() {
            SetForegroundWindow(popup);
        }
    }
}

fn run(ask: &Ask, saving: bool) -> Option<String> {
    crate::com::init();
    let class = wide("Static");
    let over = ask.over;
    // SAFETY: a system class; the window is this thread's own and destroyed below.
    let owner = unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), null(), WS_POPUP, over.left, over.top, 0, 0, null_mut(), null_mut(), null_mut(), null())
    };
    OWNER.store(owner as usize, Ordering::SeqCst);
    let title = wide(&ask.title);
    let filter = filter(&ask.kinds);
    let folder = ask.folder.as_deref().map(wide);
    let extension = ask.extension.as_deref().map(wide);
    // Room for the longest path Windows has, the starting name first.
    let mut file = vec![0u16; 32_768];
    for (i, c) in ask.name.encode_utf16().take(file.len() - 1).enumerate() {
        file[i] = c;
    }
    let mut flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_DONTADDTORECENT;
    flags |= if saving { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST };
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        lpstrInitialDir: folder.as_ref().map_or(null(), |f| f.as_ptr()),
        lpstrTitle: title.as_ptr(),
        lpstrDefExt: extension.as_ref().map_or(null(), |e| e.as_ptr()),
        Flags: flags,
        ..Default::default()
    };
    // SAFETY: a fully initialized struct whose buffers outlive the call.
    let chosen = unsafe { if saving { GetSaveFileNameW(&mut ofn) } else { GetOpenFileNameW(&mut ofn) } } != 0;
    OWNER.store(0, Ordering::SeqCst);
    if !owner.is_null() {
        // SAFETY: this thread's own window.
        unsafe { DestroyWindow(owner) };
    }
    if !chosen {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(0);
    // Never a lossy path: one Windows cannot give back as text is no path to keep.
    let path = String::from_utf16(&file[..len]).ok();
    if path.is_none() {
        log("file window: the chosen file's name is not text Bevel95 can keep");
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kinds_become_windows_filter() {
        let f = filter(&[("Bitmap Files (*.bmp)".into(), "*.bmp".into()), ("All Files".into(), "*.*".into())]);
        assert_eq!(String::from_utf16(&f).unwrap(), "Bitmap Files (*.bmp)\0*.bmp\0All Files\0*.*\0\0");
    }
}
