//! Notepad (2026-12-01; the owner: "we should get agents tracing basic notepad (single font / size,
//! single format)"): Windows 98's NOTEPAD.EXE 4.10.1998, measured on the owner's Reference PC
//! (`private/probes/notepad/notes.md`). One font at one size, the look's own: Fixedsys 8 x 15.

use std::sync::LazyLock;

use crate::text::Font;

pub mod encoding;

/// Notepad's letters: Fixedsys, 8 x 15, code page 1252's 224 letters (`text::stored`).
pub fn fixedsys() -> &'static Font {
    static FONT: LazyLock<Font> = LazyLock::new(|| crate::text::stored(FACE, CELL_H, false).expect("the stored Fixedsys letters"));
    &FONT
}

/// The face's name among the stored letters.
pub const FACE: &str = "Fixedsys";
/// One cell: 8 pixels wide, 15 high (every letter of Fixedsys).
pub const CELL_W: i32 = 8;
pub const CELL_H: i32 = 15;
