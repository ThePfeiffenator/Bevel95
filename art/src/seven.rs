//! Windows 7 Basic's taskbar and Start menu pictures (used by `core::seven`), all from the
//! owner's own Windows 7 (brief 116): the Reference PC made from the owner's disc (Windows 7
//! Professional SP1, the Windows 7 Basic theme). Two kinds:
//!
//! - **Windows' own pictures**, taken as data from the PC's `aero.msstyles` (names ending `-pm`):
//!   **premultiplied**, as Windows stores them (the colour already times the see-through share;
//!   drawn with `dst = src + dst * (255 - a) / 255`), so a button's face is exact over any part of
//!   the bar.
//! - **Cuts from the PC's captures** (straight alpha, opaque) where Explorer draws in code, or a
//!   picture stands only on a background the capture shows: the bar's fade and end zone, the orb's
//!   states, Show desktop's and the hidden-icons arrow's states, the Start menu's search box and
//!   its magnifier (since brief 119 everything else of the menu is the theme's and explorer.exe's
//!   own pictures, at every scale).
//!
//! The cutting tool is `core/tests/seven_pc.rs` (`cut_seven_art`); the private list of where each
//! one came from is `private/art-inventory.md`. Until brief 116 a first pass from published
//! screenshots stood here; the bar's pictures among them equal the owner's PC pixel for pixel and
//! were cut again from it, the rest are gone.

use crate::{Art, Depth, Entry, Look};

const SEVEN: &[Look] = &[Look::Win7];

/// One entry of Windows 7's (True Color).
const fn seven(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: SEVEN, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

pub(crate) const ENTRIES: &[Entry] = &[
    // 40x40: column 0 is the bar's body (rows 0, 1 its two top lines), columns 1..39 the fade
    // toward the darker end zone (the theme's 841 under 1010).
    seven("seven/bar-fade", include_bytes!("../assets/seven/bar-fade.rgba")),
    // 1x40: a column of the end zones.
    seven("seven/bar-zone", include_bytes!("../assets/seven/bar-zone.rgba")),
    // 56x160: the orb on the left end zone, 40 rows each: normal, with the Start menu open, under
    // the pointer, pressed (its part inside the bar; Windows lets it overhang the bar by 7 rows).
    seven("seven/orb", include_bytes!("../assets/seven/orb.rgba")),
    // 60x400 premultiplied (TaskBand2 part 5, picture 1014): the task button's 10 states of 40:
    // running, under the pointer, pressed, in front, in front under the pointer, in front pressed,
    // flashing, and the pinned program's (not running) normal, under the pointer and pressed (the
    // owner's captures: a pinned slot under the pointer is state 9, pressed 10); sizing margins 3.
    seven("seven/task-button-pm", include_bytes!("../assets/seven/task-button-pm.rgba")),
    // 8x120 premultiplied (TaskBand2 part 13, picture 1022): the stack's edge, 3 states of 40
    // (2: two windows, 3: three or more).
    seven("seven/stack-edge-pm", include_bytes!("../assets/seven/stack-edge-pm.rgba")),
    // 8x120 premultiplied (TaskBand2 part 14, picture 1023): the stack's edge of the program in
    // front, 3 states of 40 (the owner's captures: a front stack's edge is this one).
    seven("seven/stack-edge-front-pm", include_bytes!("../assets/seven/stack-edge-front-pm.rgba")),
    // 24x120: the button with the arrow that shows the hidden notification icons, on the end zone,
    // 40 rows each: normal, under the pointer, pressed.
    seven("seven/tray-arrow-button", include_bytes!("../assets/seven/tray-arrow-button.rgba")),
    // The orb at 125%, 150% and 200% (explorer.exe's bitmaps 6806, 6807, 6808: 66, 81 and 106
    // square, 3 states each: normal, under the pointer, pressed), premultiplied when cut (each
    // colour times its alpha, rounded), laid over the bar's end zone overhanging it.
    seven("seven/orb-125-pm", include_bytes!("../assets/seven/orb-125-pm.rgba")),
    seven("seven/orb-150-pm", include_bytes!("../assets/seven/orb-150-pm.rgba")),
    seven("seven/orb-200-pm", include_bytes!("../assets/seven/orb-200-pm.rgba")),
    // The hidden-icons arrow at 120 and 144 DPI (TrayNotifyHoriz::Button, pictures 1063 25x72 and
    // 1064 29x84, 3 states each: normal, under the pointer, pressed), premultiplied as stored.
    seven("seven/tray-arrow-120-pm", include_bytes!("../assets/seven/tray-arrow-120-pm.rgba")),
    seven("seven/tray-arrow-144-pm", include_bytes!("../assets/seven/tray-arrow-144-pm.rgba")),
    // 17x80: the page arrows of a full bar (up in rows 0..19, down in 20..39; the fade's last 17
    // columns before the zone behind them), 40 rows each: normal, under the pointer (both light).
    seven("seven/page-arrows", include_bytes!("../assets/seven/page-arrows.rgba")),
    // 15x120: Show desktop at the bar's right end, 40 rows each: normal, under the pointer, pressed.
    seven("seven/show-desktop", include_bytes!("../assets/seven/show-desktop.rgba")),
    // 20x342 premultiplied (StartPanelPriv part 6, picture 781): the Start menu's left part (its
    // frame, the white pane, the two columns between the panes), sizing margins 12, 6, 11, 0.
    seven("seven/menu-left-pm", include_bytes!("../assets/seven/menu-left-pm.rgba")),
    // 9x373 premultiplied (StartPanelPriv part 9, picture 777): the right column with the right
    // edge, sizing margins 0, 8, 8, 0.
    seven("seven/menu-right-pm", include_bytes!("../assets/seven/menu-right-pm.rgba")),
    // 73x30 premultiplied (StartPanelPriv part 36, picture 803): a right-column entry under the
    // pointer, stretched with margins of 3 (exact at every scale with Windows' rounding for rows).
    seven("seven/menu-right-hot-pm", include_bytes!("../assets/seven/menu-right-hot-pm.rgba")),
    // The Start menu at every size (brief 119): the theme's own pictures, premultiplied as stored,
    // drawn as nine-grids by `core::seven::menu` (their sizing margins kept, the middles nearest).
    // 12x31 (StartPanelPriv part 2, 771): the left part's rows with All Programs, margins 9, 2, 30, 0.
    seven("seven/menu-all-programs-771-pm", include_bytes!("../assets/seven/menu-all-programs-771-pm.rgba")),
    // 44x54 (part 18, 783): the left part's bottom (the search band), margins 24, 19, 23, 29.
    seven("seven/menu-band-783-pm", include_bytes!("../assets/seven/menu-band-783-pm.rgba")),
    // 3x54 (part 14, 769): the right column's bottom, margins 0, 2, 0, 2.
    seven("seven/menu-band-right-769-pm", include_bytes!("../assets/seven/menu-band-right-769-pm.rgba")),
    // 232x1 (part 8, 766): the line above All Programs, drawn at its size.
    seven("seven/menu-line-766-pm", include_bytes!("../assets/seven/menu-line-766-pm.rgba")),
    // 133x2 (part 11, 762): a right-column separator, drawn at its size.
    seven("seven/menu-separator-762-pm", include_bytes!("../assets/seven/menu-separator-762-pm.rgba")),
    // 7x296 (part 29, 795): a program row under the pointer, 4 states of 74, margins 3.
    seven("seven/menu-row-hot-795-pm", include_bytes!("../assets/seven/menu-row-hot-795-pm.rgba")),
    // 5x115 (part 16, 756): All Programs' row, 5 states of 23 (1: under the pointer), margins 2, 2, 11, 6.
    seven("seven/menu-all-programs-hot-756-pm", include_bytes!("../assets/seven/menu-all-programs-hot-756-pm.rgba")),
    // 24x72 (part 37, 787): the Shut down button, 3 states of 24, margins 4, 3, 4, 4.
    seven("seven/menu-shutdown-787-pm", include_bytes!("../assets/seven/menu-shutdown-787-pm.rgba")),
    // 23x72 (part 23, 767): its arrow part, 3 states of 24, margins 1, 4, 4, 4.
    seven("seven/menu-shutdown-arrow-767-pm", include_bytes!("../assets/seven/menu-shutdown-arrow-767-pm.rgba")),
    // The arrow part's glyph at 96, 120 and 144 DPI (768 6x27, 789 7x33, 790 8x39; 3 states each).
    seven("seven/menu-shutdown-glyph-96-pm", include_bytes!("../assets/seven/menu-shutdown-glyph-96-pm.rgba")),
    seven("seven/menu-shutdown-glyph-120-pm", include_bytes!("../assets/seven/menu-shutdown-glyph-120-pm.rgba")),
    seven("seven/menu-shutdown-glyph-144-pm", include_bytes!("../assets/seven/menu-shutdown-glyph-144-pm.rgba")),
    // All Programs' arrow at 96, 120 and 144 DPI (part 4: 757 18x18, 758 23x23, 773 29x29).
    seven("seven/menu-all-programs-arrow-96-pm", include_bytes!("../assets/seven/menu-all-programs-arrow-96-pm.rgba")),
    seven("seven/menu-all-programs-arrow-120-pm", include_bytes!("../assets/seven/menu-all-programs-arrow-120-pm.rgba")),
    seven("seven/menu-all-programs-arrow-144-pm", include_bytes!("../assets/seven/menu-all-programs-arrow-144-pm.rgba")),
    // A program row's submenu arrow at 96 and 120 DPI (part 5: 775 4x7, 776 5x9).
    seven("seven/menu-submenu-arrow-96-pm", include_bytes!("../assets/seven/menu-submenu-arrow-96-pm.rgba")),
    seven("seven/menu-submenu-arrow-120-pm", include_bytes!("../assets/seven/menu-submenu-arrow-120-pm.rgba")),
    // The user tile's frame (explorer.exe's bitmaps 7013..7016: 64, 80, 96, 128 square),
    // premultiplied when cut; the user's picture shows through its middle.
    seven("seven/menu-tile-64-pm", include_bytes!("../assets/seven/menu-tile-64-pm.rgba")),
    seven("seven/menu-tile-80-pm", include_bytes!("../assets/seven/menu-tile-80-pm.rgba")),
    seven("seven/menu-tile-96-pm", include_bytes!("../assets/seven/menu-tile-96-pm.rgba")),
    seven("seven/menu-tile-128-pm", include_bytes!("../assets/seven/menu-tile-128-pm.rgba")),
    // The stock user picture of the owner's PC (user.bmp, the flower) at the tile's four sizes,
    // 48, 60, 72 and 96 square, shrunk by GDI+'s HighQualityBilinear (the nearest to the captures:
    // `private/probes/win7-pc/user-picture.ps1`), opaque.
    seven("seven/menu-user-picture-48", include_bytes!("../assets/seven/menu-user-picture-48.rgba")),
    seven("seven/menu-user-picture-60", include_bytes!("../assets/seven/menu-user-picture-60.rgba")),
    seven("seven/menu-user-picture-72", include_bytes!("../assets/seven/menu-user-picture-72.rgba")),
    seven("seven/menu-user-picture-96", include_bytes!("../assets/seven/menu-user-picture-96.rgba")),
    // The search box at 100..200% (cuts: Windows draws its border's gradients in code), 9 columns:
    // 4 of its left, 1 of its middle, 4 of its right; as high as the box with its light ring.
    seven("seven/menu-search-box-4", include_bytes!("../assets/seven/menu-search-box-4.rgba")),
    seven("seven/menu-search-box-5", include_bytes!("../assets/seven/menu-search-box-5.rgba")),
    seven("seven/menu-search-box-6", include_bytes!("../assets/seven/menu-search-box-6.rgba")),
    seven("seven/menu-search-box-7", include_bytes!("../assets/seven/menu-search-box-7.rgba")),
    seven("seven/menu-search-box-8", include_bytes!("../assets/seven/menu-search-box-8.rgba")),
    // Its magnifier at 96, 120 and 144 DPI (15, 18, 21 square, on the box's white; cuts).
    seven("seven/menu-search-glass-4", include_bytes!("../assets/seven/menu-search-glass-4.rgba")),
    seven("seven/menu-search-glass-5", include_bytes!("../assets/seven/menu-search-glass-5.rgba")),
    seven("seven/menu-search-glass-6", include_bytes!("../assets/seven/menu-search-glass-6.rgba")),
];
