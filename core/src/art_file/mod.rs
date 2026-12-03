//! Bevel95's shared art file, `bevel95.dat` (decisions.md, "The shared art file"): the large
//! pictures and letters all or several programs draw with, kept once beside `bevel95.exe` instead
//! of inside each of the ten programs. Which pictures it holds is decided by their names, in one
//! table (`bevel_art::IN_FILE`); every other picture stays inside the programs as before.
//!
//! The Windows side reads the file whole at a program's start (`bevel_winkit::art_file`) and hands
//! the bytes here once (`install`), checked against the fingerprint this program was built with
//! (`FINGERPRINT`, worked out by `core/build.rs` from the same pictures). The core's tables name
//! such a picture by its place in the file (`Pic`); its bytes are looked up when drawn.
//!
//! The tests need no file: a build for them (the feature `builtin-art`, switched on only by the
//! dev-dependencies, as `bevel-winkit`'s `test-scratch`) takes the pictures from bevel-art itself.

pub mod format;

pub use format::Problem;

use std::sync::OnceLock;

// `FINGERPRINT` and `COUNT`: what this program expects of the file (`core/build.rs`).
include!(concat!(env!("OUT_DIR"), "/art_file_expected.rs"));

/// The file's name, beside `bevel95.exe` (a companion in `programs\` finds it one folder up).
pub const FILE_NAME: &str = "bevel95.dat";

/// Whether this build takes the pictures from bevel-art itself (a build for the tests).
pub const BUILT_IN: bool = cfg!(feature = "builtin-art");

/// A picture kept as a file's bytes: inside the program, or in the art file by its place there.
#[derive(Clone, Copy, Debug)]
pub struct Pic(Kept);

#[derive(Clone, Copy, Debug)]
enum Kept {
    Here(&'static [u8]),
    /// Its place in the file and its length.
    File(usize, usize),
}

impl Pic {
    /// A picture kept inside the program (for the core's lookups, `art::pic`).
    pub const fn here(bytes: &'static [u8]) -> Pic {
        Pic(Kept::Here(bytes))
    }

    /// The picture at `place` in the art file, `len` bytes long (for the core's lookups).
    pub const fn in_file(place: usize, len: usize) -> Pic {
        Pic(Kept::File(place, len))
    }

    /// Its bytes (from the art file read at the start, for one of the file's).
    pub fn bytes(self) -> &'static [u8] {
        match self.0 {
            Kept::Here(b) => b,
            Kept::File(place, _) => pictures()[place],
        }
    }

    /// Its length, known while the program is built.
    pub const fn len(self) -> usize {
        match self.0 {
            Kept::Here(b) => b.len(),
            Kept::File(_, len) => len,
        }
    }

    /// Whether it has no bytes (none has).
    pub const fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl std::ops::Deref for Pic {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.bytes()
    }
}

impl AsRef<[u8]> for Pic {
    fn as_ref(&self) -> &[u8] {
        self.bytes()
    }
}

/// The art file's pictures, once handed over (`install`).
static PICTURES: OnceLock<Vec<&'static [u8]>> = OnceLock::new();

/// The art file's pictures. A program draws none of them before its start has read the file
/// (`bevel_winkit::art_file`); the ways that run without it (Setup before anything is installed,
/// `--restore`, the messages) draw only the classic looks, which need none (`available`).
fn pictures() -> &'static [&'static [u8]] {
    #[cfg(feature = "builtin-art")]
    {
        if DENIED.with(std::cell::Cell::get) {
            panic!("a picture of {FILE_NAME} was drawn while the file is not there (a way that must work without it)");
        }
        PICTURES.get_or_init(|| bevel_art::file_entries().map(entry_bytes).collect())
    }
    #[cfg(not(feature = "builtin-art"))]
    match PICTURES.get() {
        Some(p) => p,
        None => panic!("a picture of {FILE_NAME} was drawn before the file was read (a mistake in the program)"),
    }
}

fn entry_bytes(e: &'static bevel_art::Entry) -> &'static [u8] {
    match e.art {
        bevel_art::Art::Bytes(b) => b,
        _ => unreachable!("the art file holds only files"),
    }
}

/// Whether the art file's pictures can be drawn: the file was read (or this is a build for the
/// tests). Without it, a window under the XP style is drawn in the classic 2000 look instead
/// (`bevel_winkit::look`), so Setup can always show.
pub fn available() -> bool {
    #[cfg(feature = "builtin-art")]
    {
        !DENIED.with(std::cell::Cell::get)
    }
    #[cfg(not(feature = "builtin-art"))]
    {
        PICTURES.get().is_some()
    }
}

/// What a good art file said of itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The build stamp it was made with.
    pub stamp: String,
    /// How many pictures it holds.
    pub pictures: usize,
}

/// Checks `data` as this program's art file, without keeping it.
pub fn check(data: &[u8]) -> Result<Facts, Problem> {
    let read = format::read(data, FINGERPRINT, COUNT)?;
    Ok(Facts { stamp: read.stamp, pictures: read.pictures.len() })
}

/// Takes `data`, the art file read whole, as this run's pictures, once it checked. A second call
/// keeps the first file (a run never changes its pictures: an update replacing the file while a
/// program runs is never seen by it).
pub fn install(data: &'static [u8]) -> Result<Facts, Problem> {
    let read = format::read(data, FINGERPRINT, COUNT)?;
    let facts = Facts { stamp: read.stamp, pictures: read.pictures.len() };
    let _ = PICTURES.set(read.pictures);
    Ok(facts)
}

/// The whole art file for this source, with the bar's build `stamp` in its header (the same source
/// and stamp give the same bytes). For the one place that makes it (`core/examples/artfile.rs`)
/// and the tests; no program calls it (it would put every picture inside that program).
pub fn build(stamp: &str) -> Vec<u8> {
    let pictures: Vec<&[u8]> = bevel_art::file_entries().map(entry_bytes).collect();
    format::file(stamp, pictures.len() as u32, &format::contents(&pictures))
}

/// The plain words for a program that cannot start because of its art file `problem`; `folder` is
/// where the file belongs.
pub fn message(problem: &Problem, folder: &str) -> String {
    let what = match problem {
        Problem::Missing => format!("the file {FILE_NAME} is missing."),
        Problem::Unreadable(Some(n)) => format!("the file {FILE_NAME} could not be read (Windows' error number {n})."),
        Problem::Unreadable(None) => format!("the file {FILE_NAME} could not be read."),
        Problem::NotOurs | Problem::Damaged => format!("the file {FILE_NAME} is damaged."),
        Problem::Cut => format!("the file {FILE_NAME} is incomplete."),
        Problem::Format(_) | Problem::OtherVersion => format!("the file {FILE_NAME} belongs to another version of {}.", crate::about::NAME),
    };
    format!(
        "{name} cannot start: {what}\n\nIt holds the pictures and letters {name}'s programs draw with, and belongs next to bevel95.exe in\n{folder}\n\nRun the {name} installer again to repair it. Nothing was changed.",
        name = crate::about::NAME
    )
}

#[cfg(feature = "builtin-art")]
thread_local! {
    /// Set by `without_file` on this thread: every picture of the file is refused.
    static DENIED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` on this thread as if the art file were not there (a build for the tests only): a
/// picture of the file drawn meanwhile fails the test, and `available` says false. Proves that a
/// way that must work without the file (Setup's windows, its messages) never needs it.
#[cfg(feature = "builtin-art")]
pub fn without_file<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            DENIED.with(|d| d.set(self.0));
        }
    }
    let _back = Back(DENIED.with(|d| d.replace(true)));
    f()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// XXH64's published answers (the empty input, "abc").
    #[test]
    fn the_fingerprint_is_xxh64() {
        assert_eq!(format::fingerprint(b""), 0xEF46_DB37_51D8_E999);
        assert_eq!(format::fingerprint(b"abc"), 0x44BC_2CF5_AD77_0999);
        let long: Vec<u8> = (0..1000u32).map(|i| (i * 7) as u8).collect();
        let mut other = long.clone();
        other[999] ^= 1;
        assert_ne!(format::fingerprint(&long), format::fingerprint(&other));
    }

    /// The one place that makes the file gives the same bytes for the same source and stamp, and
    /// what it makes is what every program expects (`core/build.rs` worked it out the same way).
    #[test]
    fn the_file_is_made_the_same_every_time_and_fits_this_program() {
        let a = build("0.1.10 abcdef0 1764600000");
        let b = build("0.1.10 abcdef0 1764600000");
        assert!(a == b, "the same source gives the same bytes");
        let facts = check(&a).expect("the file made here fits this program");
        assert_eq!(facts.stamp, "0.1.10 abcdef0 1764600000");
        assert_eq!(facts.pictures, COUNT as usize);
        assert_eq!(facts.pictures, bevel_art::file_entries().count());
        assert!(a.len() > 5_000_000, "the large pictures are in it ({} bytes)", a.len());
        // Another stamp changes the header only.
        let c = build("0.1.11 1234567 1764700000");
        assert_eq!(a[format::HEADER..], c[format::HEADER..]);
        assert_eq!(check(&c).map(|f| f.pictures), Ok(COUNT as usize));
    }

    /// A file cut short, damaged, of another layout or of another version is refused, each with
    /// its own reason.
    #[test]
    fn a_bad_file_is_refused() {
        let good = build("x");
        assert_eq!(check(&good[..good.len() - 1]), Err(Problem::Cut));
        assert_eq!(check(&good[..format::HEADER - 1]), Err(Problem::Cut));
        assert_eq!(check(&good[..10]), Err(Problem::NotOurs));
        assert_eq!(check(b"MZ not an art file at all, a program perhaps, long enough to have a header of its own............................................................."), Err(Problem::NotOurs));
        let mut damaged = good.clone();
        let last = damaged.len() - 1;
        damaged[last] ^= 0x55;
        assert_eq!(check(&damaged), Err(Problem::Damaged));
        let mut longer = good.clone();
        longer.push(0);
        assert_eq!(check(&longer), Err(Problem::Damaged));
        let mut format = good.clone();
        format[16] = 2;
        assert_eq!(check(&format), Err(Problem::Format(2)));
        // Another version: a whole, sound file with other pictures.
        let other = format::file("x", 1, &format::contents(&[b"another picture"]));
        assert_eq!(check(&other), Err(Problem::OtherVersion));
    }

    /// The messages say what is wrong and what to do.
    #[test]
    fn the_messages_say_what_to_do() {
        for p in [Problem::Missing, Problem::Unreadable(Some(5)), Problem::Unreadable(None), Problem::NotOurs, Problem::Cut, Problem::Damaged, Problem::Format(2), Problem::OtherVersion] {
            let m = message(&p, r"C:\Some\Folder");
            assert!(m.contains("bevel95.dat") && m.contains(r"C:\Some\Folder") && m.contains("Run the Bevel95 installer again to repair it."), "{m}");
        }
        assert!(message(&Problem::Missing, "x").contains("is missing"));
        assert!(message(&Problem::OtherVersion, "x").contains("another version"));
        assert!(message(&Problem::Unreadable(Some(5)), "x").contains("error number 5"));
    }

    /// Every picture named by the table is a file, the classic letters stay in every program, and
    /// the file holds what was measured to be large and shared.
    #[test]
    fn the_table_decides_by_name() {
        assert!(bevel_art::in_file("xp4/window/caption-active"));
        assert!(bevel_art::in_file("letters/segoe-ui-24px-cleartype"));
        assert!(!bevel_art::in_file("letters/tahoma-11px"), "the 2000 look's letters stay in every program");
        assert!(!bevel_art::in_file("letters/ms-sans-serif-11px-bold"));
        assert!(!bevel_art::in_file("start/programs"));
        for e in bevel_art::file_entries() {
            assert!(matches!(e.art, bevel_art::Art::Bytes(_)), "{}", e.what);
        }
        for (place, e) in bevel_art::file_entries().enumerate() {
            for &look in e.looks {
                assert_eq!(bevel_art::file_place(e.what, look, e.depth).map(|(p, _)| p), Some(place), "{}", e.what);
            }
        }
    }

    /// A picture of the file is refused on a thread that acts as if the file were not there.
    #[test]
    fn without_the_file_its_pictures_are_refused() {
        let pic = crate::art::pic("xp4/window/caption-active", crate::art::Look::WinXp);
        assert!(available());
        assert!(!pic.bytes().is_empty());
        let refused = std::panic::catch_unwind(|| without_file(|| pic.bytes().len()));
        assert!(refused.is_err());
        assert!(!without_file(available));
        assert!(available(), "only for the closure");
        // A picture kept in the program is drawn as ever.
        assert_eq!(without_file(|| crate::text::stored("Tahoma", 11, false).map(|f| f.height)), crate::text::stored("Tahoma", 11, false).map(|f| f.height));
    }
}
