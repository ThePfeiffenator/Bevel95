//! Notepad (2026-12-01; the owner: "we should get agents tracing basic notepad (single font / size,
//! single format)"): Windows 98's NOTEPAD.EXE 4.10.1998, measured on the owner's Reference PC
//! (`private/probes/notepad/notes.md`). One font at one size, the look's own: Fixedsys 8 x 15
//! (`fixedsys`); one format (`encoding`); the text in blocks of lines (`text`); the window, its keys,
//! mouse, scroll bars and menus (`window`, `menus`); the Find window (`find`).

use std::sync::LazyLock;

use crate::text::Font;

pub mod encoding;
pub mod find;
pub mod menus;
pub mod settings;
pub mod text;
pub mod window;

pub use window::{NotepadWindow, Part};

/// Notepad's letters: Fixedsys, 8 x 15, code page 1252's 224 letters (`text::stored`).
pub fn fixedsys() -> &'static Font {
    static FONT: LazyLock<Font> = LazyLock::new(|| crate::text::stored(FACE, CELL_H, false).expect("the stored Fixedsys letters"));
    &FONT
}

/// 98's notepad pictures, 16x16 then 32x32, R G B A: icon group 1 (4-bit) and group 2 (8-bit).
const PROGRAM: &[u8] = crate::art::bytes("notepad/program", crate::art::ANY);
const WINDOW: &[u8] = crate::art::bytes("notepad/window", crate::art::ANY);

/// Notepad's picture at 16 or 32 for its file, the Start menu and Quick Search (group 1).
pub fn icon(size: i32) -> crate::fb::Icon {
    icon_from(PROGRAM, size)
}

/// The window's caption and taskbar button (group 2's 8-bit pictures, as 98's caption shows).
pub fn window_icon(size: i32) -> crate::fb::Icon {
    icon_from(WINDOW, size)
}

fn icon_from(data: &[u8], size: i32) -> crate::fb::Icon {
    const SMALL: usize = 16 * 16 * 4;
    let (width, rgba) = if size == 32 { (32, &data[SMALL..]) } else { (16, &data[..SMALL]) };
    let pixels = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    crate::fb::Icon { width, height: width, pixels }
}

/// The face's name among the stored letters.
pub const FACE: &str = "Fixedsys";
/// One cell: 8 pixels wide, 15 high (every letter of Fixedsys).
pub const CELL_W: i32 = 8;
pub const CELL_H: i32 = 15;

/// The largest file Notepad opens: a safety net against something absurd, not a design limit (98's
/// own limit was about 50 KB; the text here is kept in blocks and nothing per key grows with the
/// file: decisions.md, "Notepad").
pub const MAX_FILE: u64 = 512 * 1024 * 1024;

/// 98's message for a file over the limit (its string 18, the file's whole path in it).
pub fn too_large(path: &str) -> String {
    format!("The {path} file is too large for Notepad.\n\nUse another editor to edit the file.")
}

/// 98's "Cannot find" message (string 16).
pub fn cannot_find(what: &str) -> String {
    format!("Cannot find \"{what}\"")
}
