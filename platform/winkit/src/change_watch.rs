//! Windows' own word that a folder changed, for readers that would otherwise read a folder again
//! every second while nothing happens (the audit of 2026-12-02, finding 8: the classic desktop and
//! every folder window read their folders once a second). Nothing here reads or writes a file.
//!
//! Since the review of the hardening round (2026-12-03, B1 and B2):
//! - **Only folders on fixed, built-in drives are watched** (`GetDriveTypeW` = DRIVE_FIXED, and the
//!   disk not on a bus a person unplugs: USB, FireWire, SD, MMC): a watch holds the folder open, and
//!   a USB stick or disk, a card, a CD or a network share shown in a window must stay free to be
//!   ejected or to go away; those keep their reader's timed reading.
//! - **The folder is opened by Bevel95 itself** (`CreateFileW` with FILE_LIST_DIRECTORY and
//!   `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`, FILE_FLAG_BACKUP_SEMANTICS as Windows
//!   documents for opening a folder), and changes are asked for with `ReadDirectoryChangesW`
//!   (overlapped, never waiting): with these sharing flags another program may rename, move or
//!   delete the watched folder itself (Windows refuses renaming a folder ABOVE an open folder
//!   whatever the flags: the reader drops the watch when its window goes elsewhere, is minimized or
//!   closes). `FindFirstChangeNotificationW` did not say how it shares the folder.
//! - **A watch that fails says so** (`Change::Failed`): the caller drops it and reads by time, so
//!   a watch that stays signalled or breaks can never make a reader spin; the pacing of every
//!   reading is `bevel_core::reread`'s (at most one a second).

use std::path::Path;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_IO_PENDING, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_ATTRIBUTES,
    FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDriveTypeW, OPEN_EXISTING, ReadDirectoryChangesW,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;

/// What a look at the watch found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Nothing,
    Changed,
    /// The watch broke (the folder went, the drive went, Windows refused): drop it and read by
    /// time.
    Failed,
}

/// The buffer Windows writes the changes into (only "something changed" is used).
const BUFFER: usize = 4096;

/// What Windows writes into while a request is out: kept at one place in memory (boxed) until the
/// request is cancelled and finished.
struct Pending {
    overlapped: OVERLAPPED,
    buffer: [u32; BUFFER / 4],
}

/// A watch on one folder (not its subfolders), until dropped.
pub struct ChangeWatch {
    dir: HANDLE,
    event: HANDLE,
    pending: Box<Pending>,
    /// A request is out (Windows may write into `pending`).
    armed: bool,
}

// SAFETY: the handles may be waited on and closed from any thread; `pending` is owned.
unsafe impl Send for ChangeWatch {}

/// Whether `folder` lies on a fixed drive (a local disk): the only folders watched. A network path,
/// a removable drive, a CD or anything Windows cannot tell is not.
pub fn on_fixed_drive(folder: &Path) -> bool {
    let text = folder.to_string_lossy();
    let mut c = text.chars();
    let (Some(d), Some(':')) = (c.next(), c.next()) else { return false };
    if !d.is_ascii_alphabetic() {
        return false;
    }
    let root = crate::util::wide(&format!("{d}:\\"));
    // SAFETY: a null-terminated root path.
    if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
        return false;
    }
    !plugged_in(d)
}

/// Whether drive `d`'s disk hangs on a bus a person unplugs (USB, FireWire, SD, MMC): an external
/// disk says "fixed" to `GetDriveTypeW` but must stay free to be ejected. Asked of the volume
/// itself (opened without any access, closed at once); a volume that does not answer is taken as
/// plugged in (not watched).
fn plugged_in(d: char) -> bool {
    use windows_sys::Win32::Storage::FileSystem::{BusType1394, BusTypeMmc, BusTypeSd, BusTypeUsb};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY, StorageDeviceProperty,
    };
    let volume = crate::util::wide(&format!("\\\\.\\{d}:"));
    // SAFETY: a null-terminated device path, no access asked; closed below.
    let h = unsafe {
        CreateFileW(volume.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut())
    };
    if h == INVALID_HANDLE_VALUE || h.is_null() {
        return true;
    }
    let query = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceProperty, QueryType: PropertyStandardQuery, ..Default::default() };
    // SAFETY: plain data; zero is an empty descriptor.
    let mut out: STORAGE_DEVICE_DESCRIPTOR = unsafe { std::mem::zeroed() };
    let mut bytes = 0u32;
    // SAFETY: the query and the out-buffer are ours and sized; synchronous call; the handle closed.
    let ok = unsafe {
        let ok = DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&query as *const STORAGE_PROPERTY_QUERY).cast(),
            std::mem::size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            (&mut out as *mut STORAGE_DEVICE_DESCRIPTOR).cast(),
            std::mem::size_of::<STORAGE_DEVICE_DESCRIPTOR>() as u32,
            &mut bytes,
            std::ptr::null_mut(),
        );
        CloseHandle(h);
        ok
    };
    ok == 0 || out.RemovableMedia || [BusTypeUsb, BusType1394, BusTypeSd, BusTypeMmc].contains(&out.BusType)
}

const WHAT: u32 =
    FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME | FILE_NOTIFY_CHANGE_ATTRIBUTES | FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_LAST_WRITE;

impl ChangeWatch {
    /// Watches `folder` for names, attributes, sizes and times that change. None when it is not on
    /// a fixed drive (`on_fixed_drive`) or Windows cannot watch it (gone, refused, not a folder):
    /// the caller reads it by time.
    pub fn new(folder: &Path) -> Option<ChangeWatch> {
        if !on_fixed_drive(folder) {
            return None;
        }
        let name = crate::util::wide(&folder.to_string_lossy());
        // SAFETY: a null-terminated path; the handle is closed by Drop (or below).
        let dir = unsafe {
            CreateFileW(
                name.as_ptr(),
                FILE_LIST_DIRECTORY,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if dir == INVALID_HANDLE_VALUE || dir.is_null() {
            return None;
        }
        // SAFETY: a manual-reset event, unnamed; closed by Drop.
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() {
            // SAFETY: our own handle.
            unsafe { CloseHandle(dir) };
            return None;
        }
        // SAFETY: OVERLAPPED is plain data; zero is its empty state.
        let overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        let mut w = ChangeWatch { dir, event, pending: Box::new(Pending { overlapped, buffer: [0; BUFFER / 4] }), armed: false };
        w.arm().then_some(w)
    }

    /// Asks Windows for the next change (never waits); false if it refused.
    fn arm(&mut self) -> bool {
        self.pending.overlapped = {
            // SAFETY: as in `new`.
            let mut o: OVERLAPPED = unsafe { std::mem::zeroed() };
            o.hEvent = self.event;
            o
        };
        let p = &mut *self.pending;
        // SAFETY: the buffer and the OVERLAPPED stay at their place (boxed) until the request is
        // finished or cancelled and waited for (Drop).
        let ok = unsafe {
            ReadDirectoryChangesW(
                self.dir,
                p.buffer.as_mut_ptr().cast(),
                BUFFER as u32,
                0,
                WHAT,
                std::ptr::null_mut(),
                &mut p.overlapped,
                None,
            )
        };
        // SAFETY: plain call.
        self.armed = ok != 0 || unsafe { GetLastError() } == ERROR_IO_PENDING;
        self.armed
    }

    /// Whether the folder changed since the last look (or since the watch began), or the watch
    /// broke. Never waits. After `Failed` the watch stays failed.
    pub fn look(&mut self) -> Change {
        if !self.armed {
            return Change::Failed;
        }
        // SAFETY: our own event.
        if unsafe { WaitForSingleObject(self.event, 0) } != WAIT_OBJECT_0 {
            return Change::Nothing;
        }
        let mut bytes = 0u32;
        // SAFETY: the finished request's own OVERLAPPED; does not wait.
        let ok = unsafe { GetOverlappedResult(self.dir, &self.pending.overlapped, &mut bytes, 0) };
        self.armed = false;
        if ok == 0 {
            return Change::Failed;
        }
        // (0 bytes: more changed than the buffer holds; a change all the same.)
        if self.arm() { Change::Changed } else { Change::Failed }
    }

    /// `look` as a yes or no for callers that treat a failure as a change (they read once more,
    /// then see `look` fail again): true for Changed and Failed.
    pub fn changed(&mut self) -> bool {
        self.look() != Change::Nothing
    }
}

impl Drop for ChangeWatch {
    fn drop(&mut self) {
        // SAFETY: our own handles. A request still out is cancelled and waited for before the
        // buffer it writes into goes.
        unsafe {
            if self.armed {
                CancelIoEx(self.dir, &self.pending.overlapped);
                let mut bytes = 0u32;
                GetOverlappedResult(self.dir, &self.pending.overlapped, &mut bytes, 1);
            }
            CloseHandle(self.dir);
            CloseHandle(self.event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bevel95-change-watch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn said(watch: &mut ChangeWatch, want: Change) -> bool {
        (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            watch.look() == want
        })
    }

    /// A watched scratch folder says nothing while nothing happens, and says so once a file comes.
    #[test]
    fn a_folder_says_when_it_changed() {
        let dir = scratch("said");
        if !on_fixed_drive(&dir) {
            return; // (a temporary folder on another kind of drive is not watched at all)
        }
        let mut watch = ChangeWatch::new(&dir).unwrap();
        assert_eq!(watch.look(), Change::Nothing, "nothing happened");
        std::fs::write(dir.join("new file"), b"x").unwrap();
        assert!(said(&mut watch, Change::Changed), "a new file is a change");
        assert!(ChangeWatch::new(&dir.join("not here")).is_none());
        drop(watch);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// While it is watched, the folder itself can be renamed and deleted from outside (the
    /// sharing flags), and the watch then says it failed or changed, never blocks.
    #[test]
    fn a_watched_folder_can_be_renamed_and_deleted() {
        let dir = scratch("rename");
        if !on_fixed_drive(&dir) {
            return;
        }
        std::fs::write(dir.join("a file"), b"x").unwrap();
        let mut watch = ChangeWatch::new(&dir).unwrap();
        let moved = dir.with_file_name(format!("{}-moved", dir.file_name().unwrap().to_string_lossy()));
        let _ = std::fs::remove_dir_all(&moved);
        std::fs::rename(&dir, &moved).expect("a watched folder can be renamed");
        std::fs::remove_dir_all(&moved).expect("and deleted");
        assert!(!moved.exists());
        // Whatever Windows says now, the watch never blocks and ends failed or changed.
        let mut seen = false;
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            if watch.look() != Change::Nothing {
                seen = true;
                break;
            }
        }
        assert!(seen, "the watch says something about its folder going");
        drop(watch);
    }

    /// Network paths and paths without a drive letter are never watched.
    #[test]
    fn only_fixed_drives_are_watched() {
        assert!(!on_fixed_drive(Path::new("\\\\server\\share\\folder")));
        assert!(!on_fixed_drive(Path::new("relative\\folder")));
        assert!(ChangeWatch::new(Path::new("\\\\server\\share\\folder")).is_none());
    }
}
