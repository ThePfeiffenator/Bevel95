//! Paint's pictures (used by `core::paint_app`), cut from Windows 98's MSPAINT.EXE 5.00.1740.1 on
//! the owner's Reference PC (`private/probes/paint/cutart.ps1`): the tool strip (bitmap 859: 28
//! cells of 16x16, the 16 tools first; FF0000 is see-through), the Magnifier's zoom levels (862),
//! the opaque and transparent pictures of the select and text tools (863; 800000 see-through), the
//! three airbrush sprays (864), raw R G B; and two icons (R G B A, 16x16 then 32x32): the picture
//! page the window's caption shows (group 3, 8-bit, as the capture shows it) and the pencil cup of
//! the program's file (group 2, its 4-bit pictures). The tool strip and option pictures are the same in 95, 98, 2000 and XP; 98's and
//! 2000's icons are the same.

use crate::Depth::TrueColor;
use crate::{Art, EVERY_LOOK, Entry};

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
];
