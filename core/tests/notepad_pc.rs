//! Notepad against the owner's Windows 98 Reference PC (2026-12-01; the survey
//! `private/probes/notepad/notes.md`, captures `private/reference/refs/vm/win98-truecolor-notepad-*`).
//! Ignored: it needs the private captures. Reports every differing pixel and fails on any.
//!
//!     cargo test -p bevel-core --test notepad_pc -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;
use bevel_core::notepad::{self, CELL_H, CELL_W};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("notepad").exists()).expect("the private folder")
}

fn png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize].chunks(step).map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

pub fn capture(name: &str) -> Framebuffer {
    png(&private().join("reference").join("refs").join("vm").join(format!("win98-truecolor-notepad-{name}.png")))
}

/// The survey's test file `name` (the floppy's).
fn floppy(name: &str) -> Vec<u8> {
    std::fs::read(private().join("probes").join("notepad").join("floppy").join(name)).unwrap()
}

/// Notepad's window as Bevel95 draws it for a capture: `file` opened (or a new text), Word Wrap as
/// given, at 98's first-start size; the caption's icon is the program's (step 3) and left out.
fn ours(file: Option<&str>, wrap: bool, icon: bevel_core::fb::Icon) -> Framebuffer {
    use bevel_core::kit::Form;
    use bevel_core::notepad::NotepadWindow;
    use bevel_core::notepad::encoding::{Ansi, decode};
    let r = bevel_core::text::stored("MS Sans Serif", 11, false).unwrap();
    let b = bevel_core::text::stored("MS Sans Serif", 11, true).unwrap();
    let fonts = bevel_core::text::Fonts { regular: &r, bold: &b };
    let mut w = NotepadWindow::new(bevel_core::theme::Era::Win98, icon);
    w.layout(&fonts);
    if wrap {
        w.set_wrap(true);
    }
    if let Some(f) = file {
        // 98 showed an 8.3 name in capitals as "Long"; Windows 11 gives names in their own case.
        let shown = f[..1].to_string() + &f[1..].to_lowercase();
        w.opened(decode(&floppy(f), &Ansi::cp1252()), &format!("A:\\{shown}"));
    }
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    w.paint(&mut fb, &bevel_core::theme::WIN98, &fonts);
    fb
}

/// Compares our window with 98's capture (the window at (4, 0)), leaving out the caption's icon
/// and the caret's cell; returns (compared, differing) and prints the first differences.
pub fn compare_window(ours: &Framebuffer, theirs: &Framebuffer, skip: &[bevel_core::fb::Rect]) -> (usize, usize) {
    let (mut n, mut bad) = (0, 0);
    let mut shown = 0;
    for y in 0..ours.height {
        for x in 0..ours.width {
            if skip.iter().any(|r| r.contains(x, y)) {
                continue;
            }
            n += 1;
            let (a, b) = (ours.get(x, y) & 0xFF_FFFF, theirs.get(x + 4, y) & 0xFF_FFFF);
            if a != b {
                bad += 1;
                if shown < 6 {
                    println!("  ({x},{y}) ours {a:06X} 98's {b:06X}");
                    shown += 1;
                }
            }
        }
    }
    (n, bad)
}

/// The whole first-start window and windows with the survey's files, against 98's captures.
#[test]
#[ignore = "needs the private captures"]
fn the_window_is_98s() {
    use bevel_core::fb::Rect;
    let icon = || bevel_core::fb::Icon { width: 16, height: 16, pixels: vec![0; 256] };
    let skip = [Rect::new(6, 5, 16, 16), Rect::new(7, 45, 2, 15)];
    let cases: [(&str, Option<&str>, bool); 5] = [
        ("first-start-window", None, false),
        ("long-line", Some("LONG.TXT"), false),
        ("long-line-word-wrap", Some("LONG.TXT"), true),
        ("many-lines-wrap-on-2", Some("MANY.TXT"), true),
        ("all-chars-opened", Some("ALL.TXT"), false),
    ];
    let mut total_bad = 0;
    for (capture_name, file, wrap) in cases {
        let (o, t) = (ours(file, wrap, icon()), capture(capture_name));
        // BEVEL95_NOTEPAD_SHOW=x,y,w,h prints that area of the first case, ours beside 98's.
        if let Ok(v) = std::env::var("BEVEL95_NOTEPAD_SHOW")
            && capture_name == std::env::var("BEVEL95_NOTEPAD_CASE").unwrap_or_else(|_| "first-start-window".into())
        {
            let n: Vec<i32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            let key = |c: u32| match c & 0xFF_FFFF {
                0xFFFFFF => '.',
                0x000000 => '#',
                0xC0C0C0 => '-',
                0x808080 => 'o',
                0xDFDFDF => 'l',
                _ => '?',
            };
            for y in n[1]..n[1] + n[3] {
                let a: String = (n[0]..n[0] + n[2]).map(|x| key(o.get(x, y))).collect();
                let b: String = (n[0]..n[0] + n[2]).map(|x| key(t.get(x + 4, y))).collect();
                println!("{y:4} {a}   {b}");
            }
        }
        let (n, bad) = compare_window(&o, &t, &skip);
        println!("{capture_name}: {n} pixels compared, {bad} differ");
        total_bad += bad;
    }
    assert_eq!(total_bad, 0);
}

/// Where 98's Notepad put its first cell on the screen (`first-start-window`: the edit area's
/// corner at (10, 44), the text one pixel in).
const TEXT_X: i32 = 11;
const TEXT_Y: i32 = 45;

/// Every character Fixedsys has, opened from the survey's ALL.TXT (14 lines: "20 " and the bytes
/// 0x20..0x2F, ... "F0 " and 0xF0..0xFF), drawn with the stored letters exactly as 98 drew them
/// (`all-chars-opened`): 0 pixels differ but the caret's (2 x 15 at the first cell).
#[test]
#[ignore = "needs the private captures"]
fn every_fixedsys_letter_is_98s() {
    let theirs = capture("all-chars-opened");
    let font = notepad::fixedsys();
    let (mut compared, mut differ) = (0, 0);
    for row in 0..14u8 {
        let head = 0x20 + row * 0x10;
        let mut line: Vec<char> = format!("{:X}0 ", head >> 4).chars().collect();
        line.extend((head..=head + 0x0F).map(notepad::encoding::cp1252_char));
        let mut ours = Framebuffer::new(line.len() as i32 * CELL_W, CELL_H, 0xFFFF_FFFF);
        for (k, &ch) in line.iter().enumerate() {
            font.draw(&mut ours, k as i32 * CELL_W, 0, &ch.to_string(), 0xFF00_0000);
        }
        for y in 0..CELL_H {
            for x in 0..ours.width {
                let (sx, sy) = (TEXT_X + x, TEXT_Y + i32::from(row) * CELL_H + y);
                if row == 0 && x < 2 {
                    continue; // the caret
                }
                compared += 1;
                if ours.get(x, y) & 0xFF_FFFF != theirs.get(sx, sy) & 0xFF_FFFF {
                    differ += 1;
                }
            }
        }
    }
    println!("all characters: {compared} pixels compared, {differ} differ");
    assert_eq!(compared, 31_890);
    assert_eq!(differ, 0);
}
