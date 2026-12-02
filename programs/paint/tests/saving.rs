//! Paint's save, as it writes a person's file (decisions.md, "Paint", step 5): the bytes on the
//! disk are 98's 24-bit bitmap, and a save that fails (a read-only file, a file held open by
//! another program) leaves the old file whole and no temporary file behind. Everything in the
//! tests' scratch folder.

use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;

use bevel_core::paint_app::bmp;
use bevel_core::paint_app::picture::Picture;
use bevel_winkit::state_file;

fn scratch(name: &str) -> PathBuf {
    let dir = bevel_winkit::log::data_dir().join("paint-save-tests");
    assert!(!dir.to_string_lossy().contains("AppData\\Local\\Bevel95\\"), "a scratch data folder");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    if path.is_dir() {
        std::fs::remove_dir(&path).unwrap();
    } else if path.exists() {
        let mut p = std::fs::metadata(&path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&path, p).unwrap();
        std::fs::remove_file(&path).unwrap();
    }
    path
}

fn drawing() -> Picture {
    let mut p = Picture::new(7, 3, 0xFFFFFF);
    p.set(1, 1, 0xFF0000);
    p.set(5, 2, 0x0080FF);
    p
}

fn leftovers(path: &std::path::Path) -> usize {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(&name) && n.ends_with(".tmp")
        })
        .count()
}

#[test]
fn a_save_writes_98s_bitmap_byte_for_byte() {
    let path = scratch("saved.bmp");
    let bytes = bmp::write24(&drawing());
    state_file::write_whole(&path, &bytes).unwrap();
    let on_disk = std::fs::read(&path).unwrap();
    assert_eq!(on_disk, bytes);
    assert_eq!(on_disk.len(), 126, "7 x 3 at 24 bits: 98's 126 bytes");
    assert_eq!(bmp::read24(&on_disk).unwrap(), drawing());
    // 98's own file of the same size, when the private files are here.
    let theirs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../private/probes/paint/files/saved/win98/p24.bmp");
    if let Ok(theirs) = std::fs::read(theirs) {
        let picture = bmp::read24(&theirs).unwrap();
        let again = scratch("again.bmp");
        state_file::write_whole(&again, &bmp::write24(&picture)).unwrap();
        assert_eq!(std::fs::read(&again).unwrap(), theirs, "written to the disk as 98 wrote it");
    }
    assert_eq!(leftovers(&path), 0);
}

#[test]
fn a_failed_save_leaves_the_old_file_whole() {
    let old = b"the old drawing".to_vec();
    let new = bmp::write24(&drawing());

    // A read-only file: refused, the old file as it was.
    let path = scratch("read-only.bmp");
    std::fs::write(&path, &old).unwrap();
    let mut p = std::fs::metadata(&path).unwrap().permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&path, p).unwrap();
    assert!(state_file::write_whole(&path, &new).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), old);
    assert_eq!(leftovers(&path), 0);

    // A file another program holds open without sharing: the rename is refused, the old file whole.
    let path = scratch("held.bmp");
    std::fs::write(&path, &old).unwrap();
    {
        let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert!(state_file::write_whole(&path, &new).is_err());
        assert_eq!(leftovers(&path), 0, "the temporary file went");
    }
    assert_eq!(std::fs::read(&path).unwrap(), old);

    // A folder where the file should be: nothing harmed.
    let path = scratch("folder.bmp");
    std::fs::create_dir_all(&path).unwrap();
    assert!(state_file::write_whole(&path, &new).is_err());
    assert!(path.is_dir());
    std::fs::remove_dir(&path).unwrap();
}
