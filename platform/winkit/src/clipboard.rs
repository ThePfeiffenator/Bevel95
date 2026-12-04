//! The person's clipboard: plain text (CF_UNICODETEXT) for Bevel95's text fields (brief 95), and
//! pictures (CF_DIB) for Paint's Cut, Copy and Paste.
//!
//! The clipboard is the person's own: Bevel95 writes it only when the person presses Cut or Copy,
//! and its text is never written to the log, a test's output or anywhere else; a failed call is
//! logged by its name only (and counted). Opening it can fail while another program holds it: a
//! few short tries, then it gives up quietly, never a hang and never a panic.
//!
//! **No test reaches the real clipboard**: in a build for tests (this crate's own, or any crate's
//! with the feature `test-scratch`, which every crate using the kit adds for its tests) every
//! call answers "nothing there" / "not done" without touching Windows' clipboard
//! (`tests::tests_never_reach_the_real_clipboard`). Tests use `bevel_core::edit::Memory`.

use std::ptr::null_mut;
use std::sync::atomic::AtomicU32;

use windows_sys::Win32::Foundation::{GlobalFree, HWND};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows_sys::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};

use crate::log::counted;

/// A build for tests never touches the real clipboard.
const IN_TESTS: bool = cfg!(any(test, feature = "test-scratch"));

/// How often, and how long apart, opening the clipboard is tried while another program holds it.
const TRIES: u32 = 5;
const PAUSE_MS: u64 = 10;

static OPEN_FAILED: AtomicU32 = AtomicU32::new(0);
static SET_FAILED: AtomicU32 = AtomicU32::new(0);

/// Opens the clipboard for `owner` (null: no window), a few short tries. False: given up (logged
/// by name, counted).
fn open(owner: HWND) -> bool {
    for i in 0..TRIES {
        // SAFETY: a plain call; closed by the caller when it succeeded.
        if unsafe { OpenClipboard(owner) } != 0 {
            return true;
        }
        if i + 1 < TRIES {
            std::thread::sleep(std::time::Duration::from_millis(PAUSE_MS));
        }
    }
    counted(&OPEN_FAILED, "OpenClipboard failed (another program held the clipboard)");
    false
}

/// The clipboard's plain text, if it holds any.
pub fn text() -> Option<String> {
    if IN_TESTS || !has_text() || !open(null_mut()) {
        return None;
    }
    // SAFETY: the clipboard is open; the locked memory is read as the UTF-16 text Windows documents
    // for CF_UNICODETEXT, never further than the block is long (`GlobalSize`: text from another
    // program without its ending NUL is not read past its end; brief 97), unlocked and closed here.
    unsafe {
        let handle = GetClipboardData(u32::from(CF_UNICODETEXT));
        let text = if handle.is_null() {
            None
        } else {
            let units = GlobalSize(handle) / 2;
            let p = GlobalLock(handle) as *const u16;
            let text = (!p.is_null()).then(|| {
                let all = std::slice::from_raw_parts(p, units);
                let len = all.iter().position(|&u| u == 0).unwrap_or(units);
                String::from_utf16_lossy(&all[..len])
            });
            GlobalUnlock(handle);
            text
        };
        CloseClipboard();
        text
    }
}

/// Whether the clipboard holds plain text (a field's menu greys Paste when not).
pub fn has_text() -> bool {
    // SAFETY: a plain query.
    !IN_TESTS && unsafe { IsClipboardFormatAvailable(u32::from(CF_UNICODETEXT)) } != 0
}

/// Whether the clipboard holds a picture (CF_DIB, which Windows also offers for another program's
/// CF_BITMAP; Paint's Edit menu greys Paste when not).
pub fn has_picture() -> bool {
    // SAFETY: a plain query.
    !IN_TESTS && unsafe { IsClipboardFormatAvailable(u32::from(CF_DIB)) } != 0
}

/// Puts `text` on the clipboard for window `owner` (Cut, Copy). False: not done (logged by name).
pub fn set_text(owner: HWND, text: &str) -> bool {
    let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    set_block(owner, u32::from(CF_UNICODETEXT), &bytes)
}

/// A picture on the clipboard as a device-independent bitmap (CF_DIB: Windows makes it from
/// another program's CF_BITMAP or CF_DIBV5 too), its bytes as they are; `None` when there is none.
pub fn dib() -> Option<Vec<u8>> {
    // SAFETY: a plain query.
    if IN_TESTS || unsafe { IsClipboardFormatAvailable(u32::from(CF_DIB)) } == 0 || !open(null_mut()) {
        return None;
    }
    // SAFETY: the clipboard is open; the locked block is read no further than it is long
    // (`GlobalSize`), unlocked and closed here.
    unsafe {
        let handle = GetClipboardData(u32::from(CF_DIB));
        let bytes = if handle.is_null() {
            None
        } else {
            let len = GlobalSize(handle);
            let p = GlobalLock(handle) as *const u8;
            let bytes = (!p.is_null()).then(|| std::slice::from_raw_parts(p, len).to_vec());
            GlobalUnlock(handle);
            bytes
        };
        CloseClipboard();
        bytes
    }
}

/// Puts a picture (CF_DIB bytes) on the clipboard for window `owner` (Paint's Cut and Copy).
pub fn set_dib(owner: HWND, dib: &[u8]) -> bool {
    set_block(owner, u32::from(CF_DIB), dib)
}

/// Puts `bytes` on the clipboard as `format` for window `owner`. False: not done (logged).
fn set_block(owner: HWND, format: u32, bytes: &[u8]) -> bool {
    if IN_TESTS {
        return false;
    }
    // The block is made and filled first, and only then is the clipboard opened and emptied: a
    // failure never leaves the person's clipboard empty (brief 97).
    // SAFETY: a moveable global block of the bytes' size, locked, filled and unlocked here.
    let block = unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
        if !block.is_null() {
            let p = GlobalLock(block) as *mut u8;
            if p.is_null() {
                GlobalFree(block);
                null_mut()
            } else {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
                GlobalUnlock(block);
                block
            }
        } else {
            block
        }
    };
    if block.is_null() {
        counted(&SET_FAILED, "GlobalAlloc failed (the clipboard was left as it was)");
        return false;
    }
    if !open(owner) {
        // SAFETY: the block was never handed over.
        unsafe { GlobalFree(block) };
        return false;
    }
    // SAFETY: the clipboard is open; the clipboard owns the block once set (freed here if it was
    // not taken).
    let done = unsafe {
        EmptyClipboard();
        let done = !SetClipboardData(format, block).is_null();
        if !done {
            GlobalFree(block);
        }
        CloseClipboard();
        done
    };
    if !done {
        counted(&SET_FAILED, "SetClipboardData failed");
    }
    done
}

/// The real clipboard as `bevel_core::edit::Clipboard`, for window `owner`.
pub struct System(pub HWND);

impl bevel_core::edit::Clipboard for System {
    fn text(&mut self) -> Option<String> {
        text()
    }
    fn set_text(&mut self, text: &str) -> bool {
        set_text(self.0, text)
    }
    fn has_text(&mut self) -> bool {
        has_text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The guard of brief 95: a build for tests answers without touching Windows' clipboard, so
    /// no test under `cargo test` can read or overwrite the person's clipboard.
    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn tests_never_reach_the_real_clipboard() {
        assert!(IN_TESTS);
        assert!(!set_text(null_mut(), "a test's words"));
        assert!(!set_dib(null_mut(), &[0; 44]));
        assert_eq!(dib(), None);
        assert_eq!(text(), None);
        assert!(!has_text());
    }
}
