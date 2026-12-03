//! Windows' own word that a folder changed (FindFirstChangeNotificationW), for readers that would
//! otherwise read a folder again every second while nothing happens (the audit of 2026-12-02,
//! finding 8: the classic desktop and every folder window read their folders once a second).
//! Nothing here reads or writes a file.

use std::path::Path;

use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_ATTRIBUTES, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
    FILE_NOTIFY_CHANGE_SIZE, FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows_sys::Win32::System::Threading::WaitForSingleObject;

/// A watch on one folder (not its subfolders), until dropped.
pub struct ChangeWatch(HANDLE);

// SAFETY: a change notification handle may be waited on and closed from any thread.
unsafe impl Send for ChangeWatch {}

impl ChangeWatch {
    /// Watches `folder` for names, attributes, sizes and times that change. None when Windows
    /// cannot watch it (gone, refused, a place that is not a folder): the caller reads it as before.
    pub fn new(folder: &Path) -> Option<ChangeWatch> {
        let name = crate::util::wide(&folder.to_string_lossy());
        let what = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_ATTRIBUTES
            | FILE_NOTIFY_CHANGE_SIZE
            | FILE_NOTIFY_CHANGE_LAST_WRITE;
        // SAFETY: a null-terminated path; the handle is closed by Drop.
        let h = unsafe { FindFirstChangeNotificationW(name.as_ptr(), 0, what) };
        (h != INVALID_HANDLE_VALUE && !h.is_null()).then_some(ChangeWatch(h))
    }

    /// Whether the folder changed since the last call (or since the watch began); arms the watch
    /// again. Never waits.
    pub fn changed(&self) -> bool {
        // SAFETY: our own handle.
        unsafe {
            if WaitForSingleObject(self.0, 0) != WAIT_OBJECT_0 {
                return false;
            }
            FindNextChangeNotification(self.0);
        }
        true
    }
}

impl Drop for ChangeWatch {
    fn drop(&mut self) {
        // SAFETY: our own handle, closed once.
        unsafe { FindCloseChangeNotification(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A watched scratch folder says nothing while nothing happens, and says so once a file comes.
    #[test]
    fn a_folder_says_when_it_changed() {
        let dir = std::env::temp_dir().join(format!("bevel95-change-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let watch = ChangeWatch::new(&dir).unwrap();
        assert!(!watch.changed(), "nothing happened");
        std::fs::write(dir.join("new file"), b"x").unwrap();
        let said = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            watch.changed()
        });
        assert!(said, "a new file is a change");
        assert!(ChangeWatch::new(&dir.join("not here")).is_none());
        drop(watch);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
