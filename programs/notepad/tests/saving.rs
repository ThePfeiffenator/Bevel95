//! Notepad's save, as it writes a person's file (decisions.md, "Notepad", step 3): a file read and
//! saved unchanged is on the disk byte for byte as it was, in each encoding and line ending; an edit
//! keeps the file's encoding, mark and line endings; a save that fails (a read-only file, a file held
//! open by another program, a folder in the way) leaves the old file whole and no temporary file.
//! Everything in the tests' scratch folder.

use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;

use bevel_core::notepad::encoding::{Ansi, Encoding, LineEnd, decode, encode};
use bevel_winkit::document;

fn scratch(name: &str) -> PathBuf {
    let dir = bevel_winkit::log::data_dir().join("notepad-save-tests");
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

/// Reads `bytes` as Notepad does, saves them through the same writing of a person's document, reads the disk.
fn open_and_save(name: &str, bytes: &[u8]) -> Vec<u8> {
    let path = scratch(name);
    std::fs::write(&path, bytes).unwrap();
    let d = decode(&std::fs::read(&path).unwrap(), &Ansi::cp1252());
    assert!(d.faithful(), "{name}");
    document::write_document(&path, &encode(&d.lines, d.format, &Ansi::cp1252()).unwrap()).unwrap();
    assert_eq!(leftovers(&path), 0);
    std::fs::read(&path).unwrap()
}

#[test]
fn a_file_saved_unchanged_is_byte_for_byte_what_it_was() {
    let mut utf16 = vec![0xFF, 0xFE];
    "a\u{416}\r\nb\r\n".encode_utf16().for_each(|u| utf16.extend_from_slice(&u.to_le_bytes()));
    let samples: [(&str, Vec<u8>); 6] = [
        ("ansi.txt", b"caf\xe9 \x80\r\nline2".to_vec()),
        ("utf8.txt", "caf\u{e9} \u{fc} \u{20ac}\r\n".as_bytes().to_vec()),
        ("utf8bom.txt", [&[0xEF, 0xBB, 0xBF][..], "\u{fc}ber\n".as_bytes()].concat()),
        ("utf16.txt", utf16),
        ("lf.txt", b"unix\nlines\n".to_vec()),
        ("cr.txt", b"old mac\rlines".to_vec()),
    ];
    for (name, bytes) in samples {
        assert_eq!(open_and_save(name, &bytes), bytes, "{name}");
    }
    // 98's own saved file (T1.TXT), when the private files are here.
    let theirs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../private/probes/notepad/files/saved/win98/T1.TXT");
    if let Ok(theirs) = std::fs::read(theirs) {
        assert_eq!(open_and_save("t1.txt", &theirs), theirs);
    }
}

#[test]
fn an_edit_keeps_the_files_own_format() {
    let d = decode(b"one\ntwo\n", &Ansi::cp1252());
    assert_eq!(d.format.line_end, LineEnd::Lf);
    let mut lines = d.lines.clone();
    lines.insert(1, "\u{e9}dit".into());
    let out = encode(&lines, d.format, &Ansi::cp1252()).unwrap();
    assert_eq!(out, "one\n\u{e9}dit\ntwo\n".as_bytes(), "UTF-8, LF only, as it was");
    let d = decode(b"caf\xe9\r\n", &Ansi::cp1252());
    assert_eq!(d.format.encoding, Encoding::Ansi);
    assert_eq!(encode(&["\u{416}".to_string()], d.format, &Ansi::cp1252()).map_err(|e| e.0), Err('\u{416}'), "refused, never '?'");
}

#[test]
fn a_failed_save_leaves_the_old_file_whole() {
    let old = b"the old words".to_vec();
    let new = b"new words".to_vec();
    let path = scratch("read-only.txt");
    std::fs::write(&path, &old).unwrap();
    let mut p = std::fs::metadata(&path).unwrap().permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&path, p).unwrap();
    assert!(document::write_document(&path, &new).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), old);
    assert_eq!(leftovers(&path), 0);

    let path = scratch("held.txt");
    std::fs::write(&path, &old).unwrap();
    {
        let _held = std::fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert!(document::write_document(&path, &new).is_err());
        assert_eq!(leftovers(&path), 0, "the temporary file went");
    }
    assert_eq!(std::fs::read(&path).unwrap(), old);

    let path = scratch("folder.txt");
    std::fs::create_dir_all(&path).unwrap();
    assert!(document::write_document(&path, &new).is_err());
    assert!(path.is_dir());
    std::fs::remove_dir(&path).unwrap();
}
