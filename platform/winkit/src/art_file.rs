//! Bevel95's shared art file at a program's start (decisions.md, "The shared art file"): the file
//! `bevel95.dat` beside the copy's `bevel95.exe` is read whole, closed at once and handed to the
//! core (`bevel_core::art_file::install`), which checks it against the fingerprint this program was
//! built with. Nothing keeps it open and nothing reads it again: an update may replace it while an
//! old program still runs, and that program never sees the new file.
//!
//! A file that is missing, cannot be read or does not fit ends the program with one plain message
//! in Windows' own box (`tell`: none of Bevel95's drawing, which needs the file), before anything is
//! written; the log is not written either. A build for the tests reads nothing: its pictures come
//! from bevel-art itself (`bevel_core::art_file::BUILT_IN`).

use std::path::{Path, PathBuf};

use bevel_core::art_file::{self as art, Facts, Problem};

/// Where the copy of the program `exe` keeps its art file: beside the copy's bevel95.exe (for a
/// companion in `programs\`, one folder up; in a flat copy, beside the program itself).
pub fn place_for(exe: &Path) -> PathBuf {
    crate::log::copy_folder(exe.parent().unwrap_or(Path::new("."))).join(art::FILE_NAME)
}

/// Reads the art file at `path` whole (closed again at once) and makes it this run's pictures,
/// once it checked. Nothing is written anywhere. A file whose length is not the one this program
/// expects is told from its header alone and never read whole (the review of 2026-12-03,
/// finding 6: a file of many gigabytes would be read into memory first).
pub fn load_from(path: &Path) -> Result<Facts, Problem> {
    use std::io::Read;
    let unreadable = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => Problem::Missing,
        _ => Problem::Unreadable(e.raw_os_error()),
    };
    let mut file = std::fs::File::open(path).map_err(unreadable)?;
    let len = file.metadata().map_err(unreadable)?.len();
    if len != art::EXPECTED.len {
        let mut head = Vec::with_capacity(art::format::HEADER);
        (&mut file).take(art::format::HEADER as u64).read_to_end(&mut head).map_err(unreadable)?;
        return Err(art::format::wrong_length(&head, len));
    }
    let mut data = Vec::with_capacity(len as usize);
    file.read_to_end(&mut data).map_err(unreadable)?;
    drop(file);
    // Kept for the whole run: the core's tables point into it (checked once, there; a file that
    // does not fit ends the program at once, so its bytes are not missed).
    art::install(Box::leak(data.into_boxed_slice()))
}

/// This run's art file, beside the running program's copy (`place_for`): read and handed over, or
/// what is wrong and where the file belongs. When it does not fit, the art file an update kept
/// beside it (`art::OLD_FILE_NAME`: this program was open during that update and was left as it
/// was) is tried, and used without a word when it fits; else the first file's problem is told.
/// A build for the tests reads nothing.
pub fn load_at_start() -> Result<(), (Problem, PathBuf)> {
    // Keeps the facts this program expects in its file, for the maker and the pack to read
    // (`art::expected_in`; the linker drops what nothing uses).
    std::hint::black_box(art::MARK.as_ptr());
    if art::BUILT_IN {
        return Ok(());
    }
    let path = std::env::current_exe().map(|exe| place_for(&exe)).unwrap_or_else(|_| PathBuf::from(art::FILE_NAME));
    load_either(&path)
}

/// The art file at `path`, else the old one beside it (`load_at_start`).
pub fn load_either(path: &Path) -> Result<(), (Problem, PathBuf)> {
    match load_from(path) {
        Ok(_) => Ok(()),
        Err(problem) => match load_from(&path.with_file_name(art::OLD_FILE_NAME)) {
            Ok(_) => Ok(()),
            Err(_) => Err((problem, path.to_path_buf())),
        },
    }
}

/// A program's start: its art file read (`load_at_start`), or, when it cannot be, the message
/// shown by `show` and false: the program ends then, having written nothing.
pub fn start_with(loaded: Result<(), (Problem, PathBuf)>, show: impl FnOnce(&str)) -> bool {
    match loaded {
        Ok(()) => true,
        Err((problem, path)) => {
            show(&words(&problem, &path));
            false
        }
    }
}

/// The message for `problem` with the art file at `path`.
pub fn words(problem: &Problem, path: &Path) -> String {
    let folder = path.parent().map(|d| d.display().to_string()).unwrap_or_default();
    art::message(problem, &folder)
}

/// The bar's message for `problem` with the art file at `path` (`art::message_for_bar`: it names
/// the way back to Windows' taskbar).
pub fn words_for_bar(problem: &Problem, path: &Path) -> String {
    let folder = path.parent().map(|d| d.display().to_string()).unwrap_or_default();
    art::message_for_bar(problem, &folder)
}

/// Shows `text` in Windows' own message box and waits for OK.
pub fn tell(text: &str) {
    let text = crate::util::wide(text);
    let title = crate::util::wide(bevel_core::about::NAME);
    // SAFETY: null-terminated strings; no owner window.
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW};
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR | MB_SETFOREGROUND);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file in `dir` with its bytes, to prove nothing was written.
    fn contents(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all: Vec<(PathBuf, Vec<u8>)> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).map(|p| {
            let bytes = std::fs::read(&p).unwrap_or_default();
            (p, bytes)
        }).collect();
        all.sort();
        all
    }

    /// A missing, cut, damaged, foreign-layout or other version's art file: each gives the
    /// message (once, with what is wrong and what to do) and false, and nothing is written in the
    /// copy's folder: no log, no file.
    #[test]
    fn a_bad_art_file_says_so_and_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("programs")).unwrap();
        std::fs::write(dir.join("bevel95.exe"), b"MZ stand-in").unwrap();
        // A companion in programs\ finds the file one folder up; a flat copy beside itself.
        assert_eq!(place_for(&dir.join("programs").join("minefield.exe")), dir.join("bevel95.dat"));
        assert_eq!(place_for(&dir.join("bevel95.exe")), dir.join("bevel95.dat"));
        let path = dir.join("bevel95.dat");
        let good = art::build("0.1.10 test 0");
        let mut damaged = good.clone();
        damaged[good.len() / 2] ^= 0x10;
        let mut layout = good.clone();
        layout[16] = 9;
        let other = art::format::file("0.1.10 test 0", 1, &art::format::contents(&[b"not this program's pictures"]));
        let cases: [(&str, Option<Vec<u8>>, Problem, &str); 5] = [
            ("missing", None, Problem::Missing, "is missing"),
            ("truncated", Some(good[..good.len() - 4096].to_vec()), Problem::Cut, "is incomplete"),
            ("wrong fingerprint", Some(damaged), Problem::Damaged, "is damaged"),
            ("wrong format number", Some(layout), Problem::Format(9), "another version"),
            ("another version", Some(other), Problem::OtherVersion, "another version"),
        ];
        for (name, bytes, problem, said) in cases {
            let _ = std::fs::remove_file(&path);
            if let Some(b) = &bytes {
                std::fs::write(&path, b).unwrap();
            }
            let before = contents(&dir);
            let got = load_from(&path);
            assert_eq!(got.as_ref().err(), Some(&problem), "{name}");
            let mut shown = Vec::new();
            let started = start_with(got.map(|_| ()).map_err(|p| (p, path.clone())), |text| shown.push(text.to_string()));
            assert!(!started, "{name}: the program does not go on");
            assert_eq!(shown.len(), 1, "{name}: one message");
            assert!(shown[0].contains(said) && shown[0].contains("Run the Bevel95 installer again to repair it."), "{name}: {}", shown[0]);
            assert!(shown[0].contains(&dir.display().to_string()), "{name}: says where the file belongs");
            assert_eq!(contents(&dir), before, "{name}: nothing was written");
        }
        // The good file is taken.
        std::fs::write(&path, &good).unwrap();
        assert_eq!(load_from(&path).map(|f| f.pictures), Ok(art::COUNT as usize));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file far longer than expected is told from its header (finding 6 of the review of
    /// 2026-12-03): set to four times the length without writing it, it is "damaged" at once.
    #[test]
    fn a_file_of_another_length_is_not_read_whole() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-length-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bevel95.dat");
        let good = art::build("0.1.10 test 0");
        std::fs::write(&path, &good[..art::format::HEADER]).unwrap();
        std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_len(art::EXPECTED.len * 4).unwrap();
        let started = std::time::Instant::now();
        assert_eq!(load_from(&path).err(), Some(Problem::Damaged));
        assert!(started.elapsed() < std::time::Duration::from_millis(200), "{:?}", started.elapsed());
        // A file of another program altogether, of any length: not ours.
        std::fs::write(&path, b"MZ another program").unwrap();
        assert_eq!(load_from(&path).err(), Some(Problem::NotOurs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A program left open during an update meets a new bevel95.dat that does not fit it: the old
    /// file kept beside it (bevel95.old.dat) is used without a word (finding 1 of the review of
    /// 2026-12-03); when neither fits, the first file's problem is told, at the first file's place.
    #[test]
    fn the_old_art_file_is_tried_when_the_new_one_does_not_fit() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-old-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bevel95.dat");
        let old = dir.join("bevel95.old.dat");
        let good = art::build("0.1.10 test 0");
        let other = art::format::file("0.1.11 test 0", 1, &art::format::contents(&[b"a newer version's pictures"]));
        // The new file another version's, the old one this program's: taken.
        std::fs::write(&path, &other).unwrap();
        std::fs::write(&old, &good).unwrap();
        assert_eq!(load_either(&path), Ok(()));
        // Neither fits: the new file's problem, at its place.
        std::fs::write(&old, &other).unwrap();
        assert_eq!(load_either(&path), Err((Problem::OtherVersion, path.clone())));
        // No old file: as before.
        std::fs::remove_file(&old).unwrap();
        assert_eq!(load_either(&path), Err((Problem::OtherVersion, path.clone())));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(load_either(&path), Err((Problem::Missing, path.clone())));
        // The new file missing and the old one fitting: taken too.
        std::fs::write(&old, &good).unwrap();
        assert_eq!(load_either(&path), Ok(()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
