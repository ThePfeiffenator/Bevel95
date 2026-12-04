//! Notepad's pictures (used by `core::notepad`): the notepad of Windows 98's NOTEPAD.EXE 4.10.1998
//! (`private/probes/notepad/files/win98/NOTEPAD.EXE.ico`), R G B A, 16x16 then 32x32: icon group 1's
//! 4-bit images (the program's file, the Start menu, Quick Search) and group 2's 8-bit images (the
//! window's caption and taskbar button: equal to the capture's caption). 98's and 2000's are the same.
//! Windows 95's NOTEPAD.EXE 4.00.950 has its own (`files/win95/NOTEPAD.EXE.ico`, 4-bit only): group 1
//! the cyan notepad (the program), group 2 a page of text (the caption, as 95's capture shows it).

use crate::Depth::TrueColor;
use crate::Look::{Win98, Win2000, Win95};
use crate::{Art, Entry};

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    Entry { what: "notepad/program", looks: &[Win98, Win2000], depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/program.rgba")) },
    Entry { what: "notepad/window", looks: &[Win98, Win2000], depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/window.rgba")) },
    Entry { what: "notepad/program-95", looks: &[Win95], depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/program-95.rgba")) },
    Entry { what: "notepad/window-95", looks: &[Win95], depth: TrueColor, art: Art::Bytes(include_bytes!("../assets/notepad/window-95.rgba")) },
];
