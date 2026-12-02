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
