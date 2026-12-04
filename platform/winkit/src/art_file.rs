//! Bevel95's shared art file at a program's start (decisions.md, "The shared art file"): the file
//! `bevel95.dat` beside the copy's `bevel95.exe` is mapped read-only (`Mapped`: both handles
//! closed at once, the view kept for the whole run) and handed to the core
//! (`bevel_core::art_file::install`), which checks it against the fingerprint this program was
//! built with. Windows shares the file's pages between all programs and reads only what is
//! touched. A mapped file cannot be overwritten, but it can be renamed: an update renames it aside
//! (`bevel_core::art_file::old_file_name`) and puts the new one in its place, and a running
//! program keeps reading its own old bytes and never sees the new file. On a drive that can go
//! away while the program runs (a USB stick, a card, a CD, a network share) the file is read whole
//! instead (`source_for`): a mapped file there would end the program at its next picture once the
//! drive is gone.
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

/// Opens `path` for reading, shared with every other reader and writer and with renaming and
/// deleting (`FILE_SHARE_DELETE`: an update renames the file aside while programs have it mapped).
pub fn open_shared(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use windows_sys::Win32::Foundation::{GENERIC_READ, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: a null-terminated path; no security attributes, no template.
    let h = unsafe {
        CreateFileW(wide.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, std::ptr::null(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, std::ptr::null_mut())
    };
    if h == INVALID_HANDLE_VALUE {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: a handle just opened and owned by nobody else; the File closes it.
    Ok(unsafe { std::fs::File::from_raw_handle(h) })
}

/// A whole file mapped read-only into this program (decisions.md, "The shared art file": mapped,
/// not read). Windows shares its pages between every program that maps the same file and reads
/// only what is touched. Neither the file nor the mapping keeps a handle open: the view alone
/// holds the file, which can still be renamed (never overwritten or deleted for good) while it is
/// mapped. Dropped: unmapped.
pub struct Mapped {
    at: *const u8,
    len: usize,
}

impl Mapped {
    /// Maps the first `len` bytes of `file` (its whole length, checked by the caller). Fails when
    /// the file is shorter than `len` now (never a view past its end).
    pub fn of(file: &std::fs::File, len: u64) -> std::io::Result<Mapped> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_READ, MapViewOfFile, PAGE_READONLY};
        let size = usize::try_from(len).map_err(|_| std::io::Error::other("too large to map"))?;
        if size == 0 {
            return Err(std::io::Error::other("an empty file cannot be mapped"));
        }
        // SAFETY: an open file handle; the mapping's handle is closed at once (the view keeps the
        // mapping and the file for as long as it stays).
        unsafe {
            let map = CreateFileMappingW(file.as_raw_handle(), std::ptr::null(), PAGE_READONLY, (len >> 32) as u32, len as u32, std::ptr::null());
            if map.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let view = MapViewOfFile(map, FILE_MAP_READ, 0, 0, size);
            let failed = std::io::Error::last_os_error();
            CloseHandle(map);
            if view.Value.is_null() {
                return Err(failed);
            }
            Ok(Mapped { at: view.Value as *const u8, len: size })
        }
    }

    /// The whole file at `path`, mapped (`of`).
    pub fn open(path: &Path) -> std::io::Result<Mapped> {
        let file = open_shared(path)?;
        let len = file.metadata()?.len();
        Mapped::of(&file, len)
    }

    /// Its bytes.
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: a read-only view of `len` bytes, valid until it is unmapped (`Drop`).
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }

    /// Kept for the whole run: its bytes as `'static` (never unmapped).
    pub fn keep(self) -> &'static [u8] {
        let me = std::mem::ManuallyDrop::new(self);
        // SAFETY: never unmapped now, so the view is valid until the program ends.
        unsafe { std::slice::from_raw_parts(me.at, me.len) }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Memory::{MEMORY_MAPPED_VIEW_ADDRESS, UnmapViewOfFile};
        // SAFETY: the view this value mapped, unmapped once.
        unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: self.at as *mut _ }) };
    }
}

/// Maps the art file at `path` read-only (decisions.md, "The shared art file": both handles closed
/// at once, the view kept for the whole run) and makes it this run's pictures, once it checked.
/// Nothing is written anywhere. A file whose length is not the one this program expects is told
/// from its header alone and never mapped (the review of 2026-12-03, finding 6). A file that does
/// not fit is unmapped again. On a drive that can go away (`source_for`) the file is read whole
/// instead, with the same checks.
pub fn load_from(path: &Path) -> Result<Facts, Problem> {
    use std::io::Read;
    let unreadable = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => Problem::Missing,
        _ => Problem::Unreadable(e.raw_os_error()),
    };
    let mut file = open_shared(path).map_err(unreadable)?;
    let len = file.metadata().map_err(unreadable)?.len();
    if len != art::EXPECTED.len {
        let mut head = Vec::with_capacity(art::format::HEADER);
        (&mut file).take(art::format::HEADER as u64).read_to_end(&mut head).map_err(unreadable)?;
        return Err(art::format::wrong_length(&head, len));
    }
    if source_for(path) == Source::ReadWhole {
        return read_whole(file, len);
    }
    let mapped = Mapped::of(&file, len).map_err(unreadable)?;
    drop(file);
    // SAFETY of the lifetime: `install` keeps the bytes only when they fit, and then the view is
    // kept for the whole run (`keep`); when they do not, it keeps nothing and the view goes.
    let bytes: &'static [u8] = unsafe { std::slice::from_raw_parts(mapped.at, mapped.len) };
    let facts = art::install(bytes)?;
    if art::BUILT_IN {
        // A build for the tests keeps bevel-art's pictures (`install` keeps nothing then).
        drop(mapped);
    } else {
        mapped.keep();
    }
    Ok(facts)
}

/// How the art file at a place is taken in (decisions.md, "The shared art file", "On a drive that
/// can go away").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Mapped (the file stays the program's for the whole run): a fixed, built-in drive.
    Map,
    /// Read whole into the program's memory, as before the mapped file: a drive that can go away
    /// while the program runs (a USB stick or disk, a card, a CD, a network share, or anything
    /// Windows cannot tell). A mapped file there would end the program the first time it draws a
    /// picture not read yet after the drive went (Windows cannot read the page in).
    ReadWhole,
}

/// How the art file at `path` is taken in: mapped only on a volume that stays
/// (`change_watch::stays_put`: the volume of the file's final path, through mount points, junctions
/// and links, is fixed, its disk not on a bus a person unplugs, over a network or in a file, and not
/// hot-pluggable by Windows' word: the review of 2026-12-03, finding 7); everywhere else, and
/// wherever Windows cannot tell, read whole.
pub fn source_for(path: &Path) -> Source {
    if crate::change_watch::stays_put(path) { Source::Map } else { Source::ReadWhole }
}

/// The art file read whole from `file` (`len` bytes, as this program expects) and made this run's
/// pictures once it checked: the same checks as a mapped file's, nothing kept when it does not fit.
fn read_whole(file: std::fs::File, len: u64) -> Result<Facts, Problem> {
    use std::io::Read;
    let mut bytes = Vec::with_capacity(usize::try_from(len).unwrap_or(0));
    file.take(len).read_to_end(&mut bytes).map_err(|e| Problem::Unreadable(e.raw_os_error()))?;
    let facts = art::check(&bytes)?;
    if art::BUILT_IN {
        // A build for the tests keeps bevel-art's pictures (`install` keeps nothing then).
        return Ok(facts);
    }
    art::install(Box::leak(bytes.into_boxed_slice()))
}

/// This run's art file, beside the running program's copy (`place_for`): mapped and handed over,
/// or what is wrong and where the file belongs. When it does not fit, the art file an update kept
/// beside it with this program's own fingerprint (`art::old_file_name`: this program was open
/// during that update and was left as it was) is tried, and used without a word when it fits;
/// else the first file's problem is told. A build for the tests reads nothing.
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

/// The art file at `path`, else the old one beside it with this program's fingerprint
/// (`load_at_start`).
pub fn load_either(path: &Path) -> Result<(), (Problem, PathBuf)> {
    match load_from(path) {
        Ok(_) => Ok(()),
        Err(problem) => match load_from(&path.with_file_name(art::old_file_name(art::EXPECTED.fingerprint))) {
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
/// the way back to Windows' taskbar: the exit shortcut, by its name for this PC's Windows).
pub fn words_for_bar(problem: &Problem, path: &Path) -> String {
    let folder = path.parent().map(|d| d.display().to_string()).unwrap_or_default();
    let build = crate::start_facts::windows_version().map(|(_, _, build)| build);
    art::message_for_bar(problem, &folder, &bevel_core::own_shortcuts::exit_name(build))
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

    /// What Windows allows with a mapped file (decisions.md, "The shared art file", the mapped file
    /// of 2026-12-03), on this PC's disk: it is mapped whole and reads its bytes; it can be renamed
    /// aside and a new file put in its place, and the view keeps the old bytes; overwriting it (as a
    /// copy over it would) is refused; once unmapped, nothing of it holds the folder.
    #[test]
    fn a_mapped_file_is_renamed_aside_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-map-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (dat, aside, new) = (dir.join("bevel95.dat"), dir.join("bevel95.old.1.dat"), dir.join("bevel95.dat.1.tmp"));
        let old_bytes: Vec<u8> = (0..70_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&dat, &old_bytes).unwrap();
        let view = Mapped::open(&dat).unwrap();
        assert!(view.bytes() == old_bytes.as_slice());
        // A copy over it is refused (Windows' error 1224: a user-mapped section is open).
        assert_eq!(std::fs::write(&dat, b"new").unwrap_err().raw_os_error(), Some(1224));
        // Renamed aside, the new one put in place: the view still reads the old bytes.
        std::fs::rename(&dat, &aside).unwrap();
        std::fs::write(&new, b"the new version's pictures").unwrap();
        std::fs::rename(&new, &dat).unwrap();
        assert_eq!(std::fs::read(&dat).unwrap(), b"the new version's pictures");
        assert!(view.bytes() == old_bytes.as_slice(), "the running program keeps its own bytes");
        assert_eq!(std::fs::read(&aside).unwrap(), old_bytes);
        // Mapped twice (two programs) and put back over the new one (a roll-back).
        let second = Mapped::open(&aside).unwrap();
        let newer = Mapped::open(&dat).unwrap();
        std::fs::rename(&aside, &dat).unwrap();
        assert_eq!(std::fs::read(&dat).unwrap(), old_bytes);
        assert_eq!(newer.bytes(), b"the new version's pictures");
        assert!(view.bytes() == second.bytes());
        // A file shorter than asked is not mapped past its end; an empty one not at all.
        let file = open_shared(&dat).unwrap();
        assert!(Mapped::of(&file, old_bytes.len() as u64 + 4096).is_err());
        assert!(Mapped::of(&file, 0).is_err());
        drop(file);
        drop((view, second, newer));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The art file mapped by `load_from` fits this program, and a file that does not fit is not
    /// kept mapped: it can be deleted at once.
    #[test]
    fn a_file_that_does_not_fit_is_not_kept_mapped() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-unmap-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bevel95.dat");
        let mut damaged = art::build("0.1.10 test 0");
        let last = damaged.len() - 1;
        damaged[last] ^= 1;
        std::fs::write(&path, &damaged).unwrap();
        assert_eq!(load_from(&path).err(), Some(Problem::Damaged));
        // Not mapped any more: a copy over it is not refused.
        std::fs::write(&path, b"x").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// On a drive that can go away the art file is read whole, never mapped (decisions.md, "The
    /// shared art file", on a drive that can go away): a network path, and a path Windows cannot
    /// tell, are read whole; this PC's own disk (the temporary folder) is mapped. The file read whole
    /// gives the same answers as a mapped one (a good file taken, a damaged one refused) and holds
    /// nothing afterwards: it can be written over at once.
    #[test]
    fn a_drive_that_can_go_away_reads_the_file_whole() {
        assert_eq!(source_for(Path::new(r"\\server\share\Bevel95\bevel95.dat")), Source::ReadWhole, "a network share");
        assert_eq!(source_for(Path::new("bevel95.dat")), Source::ReadWhole, "a place Windows cannot tell");
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-whole-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bevel95.dat");
        assert_eq!(source_for(&path), Source::Map, "this PC's own disk");
        let good = art::build("0.1.10 test 0");
        std::fs::write(&path, &good).unwrap();
        let file = open_shared(&path).unwrap();
        assert_eq!(read_whole(file, good.len() as u64).map(|f| f.pictures), Ok(art::COUNT as usize));
        std::fs::write(&path, b"x").expect("nothing holds the file once it was read");
        let mut damaged = good.clone();
        damaged[good.len() / 3] ^= 4;
        std::fs::write(&path, &damaged).unwrap();
        let file = open_shared(&path).unwrap();
        assert_eq!(read_whole(file, damaged.len() as u64).err(), Some(Problem::Damaged));
        // A file shorter than it should be when read: cut.
        std::fs::write(&path, &good[..good.len() - 100]).unwrap();
        let file = open_shared(&path).unwrap();
        assert_eq!(read_whole(file, good.len() as u64).err(), Some(Problem::Cut));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A program left open during an update meets a new bevel95.dat that does not fit it: the old
    /// file kept beside it with its own fingerprint (`old_file_name`) is used without a word
    /// (finding 1 of the review of 2026-12-03); an old file of another fingerprint is never tried;
    /// when neither fits, the first file's problem is told, at the first file's place.
    #[test]
    fn the_old_art_file_is_tried_when_the_new_one_does_not_fit() {
        let dir = std::env::temp_dir().join(format!("bevel95-art-file-old-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bevel95.dat");
        let old = dir.join(art::old_file_name(art::EXPECTED.fingerprint));
        // The single old name of the builds that read the file whole is not tried.
        std::fs::write(dir.join("bevel95.old.dat"), art::build("0.1.10 test 0")).unwrap();
        assert_eq!(load_either(&path), Err((Problem::Missing, path.clone())));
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
