//! Paint's pictures (used by `core::paint_app`), cut from Windows 98's MSPAINT.EXE 5.00.1740.1 on
//! the owner's Reference PC (`private/probes/paint/cutart.ps1`): the tool strip (bitmap 859: 28
//! cells of 16x16, the 16 tools first; FF0000 is see-through), the Magnifier's zoom levels (862),
//! the opaque and transparent pictures of the select and text tools (863; 800000 see-through), the
//! three airbrush sprays (864), raw R G B; and two icons (R G B A, 16x16 then 32x32): the picture
//! page the window's caption shows (group 3, 8-bit, as the capture shows it) and the pencil cup of
//! the program's file (group 2, its 4-bit pictures). The tool strip and option pictures are the same in 95, 98, 2000 and XP; 98's and
//! 2000's icons are the same.

use crate::Depth::TrueColor;
use crate::{Art, EVERY_LOOK, Entry, Rows};

macro_rules! file {
    ($what:literal, $file:literal) => {
        Entry { what: $what, looks: EVERY_LOOK, depth: TrueColor, art: Art::Bytes(include_bytes!(concat!("../assets/paint/", $file))) }
    };
}

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    file!("paint/tools", "tools.rgb"),
    file!("paint/zoom", "zoom.rgb"),
    file!("paint/opaque", "opaque.rgb"),
    file!("paint/airbrush", "airbrush.rgb"),
    file!("paint/fonts-bar", "fonts-bar.rgb"),
    file!("paint/document", "document.rgba"),
    file!("paint/program", "program.rgba"),
    // Windows 95's MSPAINT.EXE 4.00.950 has its own (4-bit only): group 1 the paint bucket with
    // brushes (the program), group 2 its picture page (the caption, as 95's capture shows it).
    file!("paint/program-95", "program-95.rgba"),
    file!("paint/document-95", "document-95.rgba"),
    // Windows 95's status bar pictures before the pointer's place and a size (bitmaps 3551 and 3550 of
    // its MSPAINT.EXE, `private/probes/paint/files/win95/bmp`; `#` black, `.` the bar's face): 98 has
    // them in its file but shows none.
    Entry { what: "paint/status-position-95", looks: EVERY_LOOK, depth: TrueColor, art: Art::Rows(&POSITION_95) },
    Entry { what: "paint/status-size-95", looks: EVERY_LOOK, depth: TrueColor, art: Art::Rows(&SIZE_95) },
];

#[rustfmt::skip]
const POSITION_95: Rows = Rows { w: 15, h: 15, palette: &[], rows: &[
    "....#..........",
    "....#..........",
    "....#..........",
    "...............",
    "###.#.###.#.#.#",
    "...............",
    "....#.........#",
    "....#..........",
    "....#.........#",
    "...............",
    "....#.........#",
    "...............",
    "....#.........#",
    "...............",
    "....#.#.#.#.#.#",
] };

#[rustfmt::skip]
const SIZE_95: Rows = Rows { w: 15, h: 15, palette: &[], rows: &[
    "......#....#..#",
    "......#.....#.#",
    "......#.#######",
    "......#.....#.#",
    "......#....#..#",
    "...............",
    "#####.#.#.#.#.#",
    "...............",
    "..#...#.......#",
    "..#............",
    "..#...#.......#",
    "#.#.#..........",
    ".###..#.......#",
    "..#............",
    "#####.#.#.#.#.#",
] };
