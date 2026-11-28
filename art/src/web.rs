//! The pictures of Internet Explorer 4.01 SP1 (Windows 98) and 5.01 SP4 (Windows 2000), used by
//! `core::web`: the toolbar's Back, Forward, Stop, Refresh and Home plain, under the pointer and
//! (Back and Forward) grayed, the logo's animation frames, the page's picture in the address bar
//! and the status bar, and the zone pictures. Taken from the owner's Reference PCs: the plain and
//! hot pictures and the logo strips are the browsers' own bitmaps (Windows 98's shdocvw.dll 265,
//! 266 and 309; Windows 2000's browseui.dll 267, 268 and 306), the grayed buttons and the small
//! pictures cut from the captures `private/reference/refs/vm/<era>-truecolor-ie-*.png` (by
//! `private/probes/ie/built/cut/cut.ps1` from the specs `spec98.txt` and `spec2000.txt` there).
//!
//! The sheets (`assets/win98-web.rgba`, `assets/win2000-web.rgba`) hold each picture's pixels one
//! after the other, 4 bytes each (red, green, blue, alpha); the tables say where each begins and
//! how big it is. The logo is one strip of 22x22 frames, frame 0 (at rest) first.

use crate::{Art, Depth, Entry, Look, Place};

#[rustfmt::skip]
const TABLE_98: &[Place] = &[
    ("back_cold", 0, 22, 20),
    ("forward_cold", 1760, 22, 20),
    ("stop_cold", 3520, 22, 20),
    ("refresh_cold", 5280, 22, 20),
    ("home_cold", 7040, 22, 20),
    ("back_hot", 8800, 22, 20),
    ("forward_hot", 10560, 22, 20),
    ("stop_hot", 12320, 22, 20),
    ("refresh_hot", 14080, 22, 20),
    ("home_hot", 15840, 22, 20),
    // Grayed: 23x21, the etched white copy one pixel down and right of the gray.
    ("back_gray", 17600, 23, 21),
    ("forward_gray", 19532, 23, 21),
    ("logo", 21464, 22, 946),
    ("s_page", 104712, 16, 16),
    ("st_page", 105736, 16, 16),
    ("z_mycomputer", 106760, 16, 16),
    ("z_internet", 107784, 16, 16),
    ("title", 108808, 16, 16),
];

#[rustfmt::skip]
const TABLE_2000: &[Place] = &[
    ("back_cold", 0, 16, 16),
    ("forward_cold", 1024, 16, 16),
    ("stop_cold", 2048, 16, 16),
    ("refresh_cold", 3072, 16, 16),
    ("home_cold", 4096, 16, 16),
    ("back_hot", 5120, 16, 16),
    ("forward_hot", 6144, 16, 16),
    ("stop_hot", 7168, 16, 16),
    ("refresh_hot", 8192, 16, 16),
    ("home_hot", 9216, 16, 16),
    ("back_gray", 10240, 16, 16),
    ("forward_gray", 11264, 16, 16),
    ("logo", 12288, 22, 902),
    ("s_page", 91664, 16, 16),
    ("st_page", 92688, 16, 16),
    ("z_mycomputer", 93712, 16, 16),
    ("title", 94736, 16, 16),
];

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    Entry { what: "web/sheet", looks: &[Look::Win98], depth: Depth::TrueColor, art: Art::Bytes(include_bytes!("../assets/win98-web.rgba")) },
    Entry { what: "web/sheet", looks: &[Look::Win2000], depth: Depth::TrueColor, art: Art::Bytes(include_bytes!("../assets/win2000-web.rgba")) },
    Entry { what: "web/places", looks: &[Look::Win98], depth: Depth::TrueColor, art: Art::Places(TABLE_98) },
    Entry { what: "web/places", looks: &[Look::Win2000], depth: Depth::TrueColor, art: Art::Places(TABLE_2000) },
];
