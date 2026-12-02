//! Notepad with a 100 MB made-up file (the owner: "For notepad, why have any mb limit at all?"):
//! how long opening takes, the memory the text holds, and a key, Page Down, Word Wrap, Find from
//! the top, Select All + Copy and the bytes of a save at that size. Ignored and timed: run it with
//!
//!     cargo test --release -p bevel-core --test notepad_big -- --ignored --nocapture
//!
//! Nothing is asserted about time; what is asserted is that the text comes back byte for byte.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use bevel_core::kit::{Form, Key, Mods};
use bevel_core::notepad::NotepadWindow;
use bevel_core::notepad::encoding::{Ansi, decode, encode_into};
use bevel_core::notepad::find::Search;

/// Counts the bytes held on the heap (the test's own allocator).
struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = HELD.fetch_add(l.size(), Ordering::Relaxed) + l.size();
        PEAK.fetch_max(now, Ordering::Relaxed);
        // SAFETY: passed on to the system's allocator unchanged.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Ordering::Relaxed);
        // SAFETY: as above.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn mb(n: usize) -> f64 {
    n as f64 / 1_048_576.0
}

#[test]
#[ignore = "timed: 100 MB in memory"]
fn a_100_mb_file() {
    // 100 MB of lines of 50 to 79 characters, words and tabs, CRLF.
    let target = 100 * 1024 * 1024;
    let mut bytes = Vec::with_capacity(target + 100);
    let mut n = 0u64;
    while bytes.len() < target {
        n += 1;
        let len = 50 + (n * 7919 % 30) as usize;
        let line: String = format!("{n:08}\tsome words of a made-up line {}", "abcdefghij".repeat(6));
        bytes.extend_from_slice(&line.as_bytes()[..len.min(line.len())]);
        bytes.extend_from_slice(b"\r\n");
    }
    bytes.extend_from_slice(b"the last line");
    println!("file: {:.1} MB, {} lines", mb(bytes.len()), n + 1);
    let base = HELD.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);

    let t = Instant::now();
    let decoded = decode(&bytes, &Ansi::cp1252());
    let t_decode = t.elapsed();
    assert!(decoded.faithful());
    let icon = bevel_core::fb::Icon { width: 16, height: 16, pixels: vec![0; 256] };
    let mut w = NotepadWindow::new(bevel_core::theme::Era::Win98, icon);
    let t = Instant::now();
    w.opened(decoded, "C:\\big.txt");
    let t_open = t.elapsed();
    let held = HELD.load(Ordering::Relaxed) - base;
    let peak = PEAK.load(Ordering::Relaxed) - base;
    println!("reading (decode, check byte for byte, cut into lines): {t_decode:.2?}; into the window: {t_open:.2?}");
    println!("memory the text holds: {:.0} MB (the file is {:.0} MB); the peak while reading: {:.0} MB", mb(held), mb(bytes.len()), mb(peak));

    let k = |w: &mut NotepadWindow, key: Key, ctrl: bool| {
        let t = Instant::now();
        w.key(key, Mods { shift: false, ctrl });
        t.elapsed()
    };
    println!("Ctrl+End: {:.2?}", k(&mut w, Key::End, true));
    let t = Instant::now();
    w.typed('x');
    println!("a letter typed at the end: {:.2?}", t.elapsed());
    println!("Page Up at the end: {:.2?}; Page Down: {:.2?}", k(&mut w, Key::PageUp, false), k(&mut w, Key::PageDown, false));
    println!("Ctrl+Home: {:.2?}; a letter typed at the start: {:.2?}", k(&mut w, Key::Home, true), {
        let t = Instant::now();
        w.typed('y');
        t.elapsed()
    });
    println!("Enter at the start: {:.2?}", {
        let t = Instant::now();
        w.typed('\r');
        t.elapsed()
    });
    let mut fb = bevel_core::fb::Framebuffer::new(600, 411, 0);
    let r = bevel_core::text::stored("MS Sans Serif", 11, false).unwrap();
    let b = bevel_core::text::stored("MS Sans Serif", 11, true).unwrap();
    let fonts = bevel_core::text::Fonts { regular: &r, bold: &b };
    w.layout(&fonts);
    let t = Instant::now();
    w.paint(&mut fb, &bevel_core::theme::WIN98, &fonts);
    println!("painting the whole window: {:.2?}", t.elapsed());

    let t = Instant::now();
    w.set_wrap(true);
    let t_wrap_on = t.elapsed();
    let t = Instant::now();
    let mut passes = 0;
    while w.text.measure_some(2 * 1024 * 1024) {
        passes += 1;
    }
    println!("Word Wrap on: shown at once in {t_wrap_on:.2?}; the rest measured in the background in {:.2?} ({passes} passes of 2 MB)", t.elapsed());
    println!("with Word Wrap, Ctrl+End: {:.2?}; Page Up: {:.2?}", k(&mut w, Key::End, true), k(&mut w, Key::PageUp, false));
    w.set_wrap(false);

    let t = Instant::now();
    w.select(Default::default(), Default::default());
    let found = w.find_next(&Search { what: "not in the file".into(), match_case: false, down: true });
    println!("Find from the top, not found (the whole text read): {:.2?}", t.elapsed());
    assert!(!found);
    let t = Instant::now();
    w.find_next(&Search { what: "the last line".into(), match_case: true, down: true });
    println!("Find from the top, Match case, found at the end: {:.2?}", t.elapsed());

    let t = Instant::now();
    w.select_all();
    let copied = w.selected_text();
    println!("Select All + Copy (the text for the clipboard): {:.2?}, {:.0} MB", t.elapsed(), mb(copied.len()));
    drop(copied);

    // Undo the three changes: the text is the file again, byte for byte.
    while w.undo() {}
    let t = Instant::now();
    let mut out = Vec::with_capacity(bytes.len());
    encode_into(w.text.lines(), w.format, &Ansi::cp1252(), &mut out).unwrap();
    println!("the bytes of a save: {:.2?}", t.elapsed());
    assert!(out == bytes, "byte for byte");
}
