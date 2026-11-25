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
//!   states, Show desktop's and the hidden-icons arrow's states, the Start menu's fixed bottom parts
//!   (letters taken out: the face's own column carried across them), its Shut down button's states,
//!   the user's picture, the two arrows.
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
    // 261x84: the left part's bottom (the line, All Programs' row, the search band and box, the
    // frame's bottom), letters out.
    seven("seven/menu-bottom-left", include_bytes!("../assets/seven/menu-bottom-left.rgba")),
    // 150x54: the right column's bottom with the Shut down button, letters out.
    seven("seven/menu-bottom-right", include_bytes!("../assets/seven/menu-bottom-right.rgba")),
    // 100x104: the Shut down button (x 264, 45 rows above the menu's bottom), 26 rows each: normal,
    // under the pointer, pressed, its arrow under the pointer; letters out.
    seven("seven/menu-shutdown", include_bytes!("../assets/seven/menu-shutdown.rgba")),
    // 250x38: a program row under the pointer (x 9, from 3 rows above its picture), its picture
    // and name taken out.
    seven("seven/menu-row-hot", include_bytes!("../assets/seven/menu-row-hot.rgba")),
    // 261x30: the left part's 30 rows from 84 above the bottom with All Programs under the
    // pointer, letters out.
    seven("seven/menu-all-programs-hot", include_bytes!("../assets/seven/menu-all-programs-hot.rgba")),
    // 73x30 premultiplied (StartPanelPriv part 36, picture 803): a right-column entry under the
    // pointer, stretched with margins of 3 (PROVISIONAL: 94% of its pixels found exact).
    seven("seven/menu-right-hot-pm", include_bytes!("../assets/seven/menu-right-hot-pm.rgba")),
    // 124x2 premultiplied: a right-column separator, a black of 0x26 over a white of 0x1A, solved
    // from the owner's menu (its two rows over the column's known colours).
    seven("seven/menu-separator-pm", include_bytes!("../assets/seven/menu-separator-pm.rgba")),
    // 72x70: the user's picture in its frame (the stock flower the owner's PC shows).
    seven("seven/menu-user-tile", include_bytes!("../assets/seven/menu-user-tile.rgba")),
    // 4x7: the arrow of a program row with a submenu, on white.
    seven("seven/menu-submenu-arrow", include_bytes!("../assets/seven/menu-submenu-arrow.rgba")),
    // 7x11: All Programs' arrow, on white.
    seven("seven/menu-all-programs-arrow", include_bytes!("../assets/seven/menu-all-programs-arrow.rgba")),
];
