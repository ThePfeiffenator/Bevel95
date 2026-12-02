//! Notepad's pictures (used by `core::notepad`): the notepad of Windows 98's NOTEPAD.EXE 4.10.1998
//! (`private/probes/notepad/files/win98/NOTEPAD.EXE.ico`), R G B A, 16x16 then 32x32: icon group 1's
//! 4-bit images (the program's file, the Start menu, Quick Search) and group 2's 8-bit images (the
//! window's caption and taskbar button: equal to the capture's caption). 98's and 2000's are the same.

use crate::Depth::TrueColor;
use crate::{Art, EVERY_LOOK, Entry};

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    Entry { what: "notepad/program", looks: EVERY_LOOK, depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/program.rgba")) },
    Entry { what: "notepad/window", looks: EVERY_LOOK, depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/window.rgba")) },
];
