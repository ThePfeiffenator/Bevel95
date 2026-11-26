//! Windows 7 Basic's Start menu: its layout and its painting at every scale Bevel95 offers, by
//! Windows 7's own rule (brief 119; `private/probes/win7-pc/scales.md`, "The general rule"): laid
//! out anew at the scale, the letters drawn at their size, Windows' own picture where one exists for
//! the scale (the largest not above it, drawn at its size: the user tile's frame, the arrows and the
//! Shut down glyph), every other part ONE 100% theme picture as a nine-grid (its sizing margins
//! copied 1:1, its middle stretched nearest neighbour), so every line stays one pixel wide.
//!
//! The assembly, found on the owner's Windows 7 at 100, 125, 150, 175 and 200% and at the two
//! heights seen at 100% (476 and a published screenshot's 485 rows):
//!
//! - the left part (x 0 .. `left_w`: the frame, the white pane, the two columns between the panes)
//!   is the theme's 781 down to the line above All Programs (its last row is that line's row), 771
//!   for All Programs' rows below it, and 783 for the search band at the bottom;
//! - the right part (`left_w` .. the menu's width: the right column and the right edge) is 777 down
//!   to the search band's top and 769 beside the band;
//! - over them: the line (766, at its size), the right column's separators (762, at its size), the
//!   user tile (explorer.exe's frame for the scale over the stock user picture), a program row under
//!   the pointer (795), All Programs under the pointer (756), a right-column entry under the pointer
//!   (803), the Shut down button (787) and its arrow part (767) with the glyph for the scale, the
//!   search box (PROVISIONAL: a cut per measured scale, as Windows draws its border's gradients in
//!   code) with its magnifier (a cut per DPI).
//!
//! Columns are taken from the source column under each one's centre, rows by Windows' own rounding
//! for rows (`(k * sn + (sn - 1) / 2) / dn`; found on the hover pictures, which shrink).
//!
//! PROVISIONAL: the letters (plain Tahoma standing in for Segoe UI 9 pt with ClearType; the search
//! hint upright, as the core has no italic), their colours; past 200% every measured length goes on
//! by its last step; the user's picture shrunk by GDI+ (about 95% of its pixels as Windows's).

use super::Dpi;
use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::text::Font;

/// The menu's width and its height on the owner's PC at 100% (ten programs, no Games line).
pub const W: i32 = 411;
pub const MEASURED_H: i32 = 476;
/// The left pane starts here at every scale (the frame's 9 columns).
pub const PANE_X: i32 = 9;
/// The first program row's top and the right column's first entry's when the user tile does not
/// show (at every scale).
pub const FIRST_ROW: i32 = 11;
/// A program row's picture: 2 in from its row's left and top.
pub const ROW_ICON_IN: i32 = 2;
/// Colors: the bottom border, the letters (PROVISIONAL: Windows smooths them; these are the plain
/// colors they are drawn in).
pub const BORDER: u32 = 0xFF3A_434D;
/// The program names' ink (the theme's StartPanelPriv part 6: 282828, as the captures show),
/// All Programs' (part 2: black).
pub const PANE_TEXT: u32 = 0xFF28_2828;
pub const ALL_TEXT: u32 = 0xFF00_0000;
pub const RIGHT_TEXT: u32 = 0xFFFF_FFFF;
pub const HINT_TEXT: u32 = 0xFF6D_6D6D;
pub const SHUT_TEXT: u32 = 0xFFFF_FFFF;

/// A value measured at 100..200% (`table[q - 4]`), carried on past 200% by its last step.
const fn measured(q: i32, table: [i32; 5]) -> i32 {
    if q <= 8 { table[(q - 4) as usize] } else { table[4] + (table[4] - table[3]) * (q - 8) }
}

/// Every length of the menu at a scale, in the screen's own pixels. Formulas where the five
/// measured scales show one (marked), tables for what follows Segoe UI's own widths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geo {
    pub dpi: Dpi,
    /// The left part (frame, pane, the two columns between the panes): 261 at 100% (formula:
    /// 261 × the scale, rounded down: 326, 391, 456, 522 measured).
    pub left_w: i32,
    /// The right part (the right column and its 2-column edge): 150 × the scale, rounded down.
    pub right_w: i32,
    pub width: i32,
    /// The white pane's width (the left part less the frame's 9 and the 2 between the panes).
    pub pane_w: i32,
    /// A program's picture (Windows' large icon: 8 per quarter) and the left rows' pitch (+6).
    pub icon: i32,
    pub pitch: i32,
    /// The right column's entries' pitch (8 per quarter + 3).
    pub entry_pitch: i32,
    /// All Programs' rows below the line (30 + 7.5 per quarter, rounded down: 37, 45, 52, 60).
    pub all_h: i32,
    /// The search box and the Shut down button (22 + 13.5 per quarter, rounded down: 35, 49, 62, 76);
    /// the search band is it and 32 (12 above, 20 below).
    pub box_h: i32,
    pub band_h: i32,
}

impl Geo {
    pub const fn of(dpi: Dpi) -> Geo {
        let q = dpi.quarters();
        let left_w = 261 * q / 4;
        let right_w = 150 * q / 4;
        let box_h = 22 + 27 * (q - 4) / 2;
        Geo {
            dpi,
            left_w,
            right_w,
            width: left_w + right_w,
            pane_w: left_w - 11,
            icon: dpi.icon(),
            pitch: dpi.icon() + 6,
            entry_pitch: dpi.icon() + 3,
            all_h: 30 + 15 * (q - 4) / 2,
            box_h,
            band_h: box_h + 32,
        }
    }

    /// The pane's last column.
    pub const fn pane_last(&self) -> i32 {
        PANE_X + self.pane_w - 1
    }

    /// The menu's own height: Windows' room for ten programs (476 at 100%).
    pub const fn natural_height(&self) -> i32 {
        FIRST_ROW + 10 * self.pitch + 1 + self.all_h + self.band_h
    }

    /// The user tile's frame side: explorer.exe's 64, 80, 96, 128, the largest not above the scale.
    pub const fn tile(&self) -> i32 {
        match self.dpi.quarters() {
            8.. => 128,
            6 | 7 => 96,
            5 => 80,
            _ => 64,
        }
    }

    /// The right column's first entry's top while the tile shows (75 at 100%, 93 and 112 at 125
    /// and 150% measured; 18.5 per quarter, rounded down, PROVISIONAL past 150%: Windows at 175
    /// and 200% had no room for the tile on the owner's screen).
    pub const fn first_entry(&self) -> i32 {
        75 + 37 * (self.dpi.quarters() - 4) / 2
    }

    /// The Shut down button's width with its frame (787) and its arrow part's (767): measured
    /// (Windows fits the button to "Shut down" in Segoe UI at the scale).
    pub const fn shut_widths(&self) -> (i32, i32) {
        let q = self.dpi.quarters();
        (measured(q, [73, 87, 105, 120, 138]), measured(q, [23, 29, 35, 40, 46]))
    }
}

/// A program row of the left pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramRow {
    pub name: String,
    /// Its picture (the scale's size; a smaller one is centred).
    pub icon: Option<Icon>,
    /// It has a submenu (its recent files: the arrow at the right).
    pub submenu: bool,
}

/// An entry of the right column, below the user's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RightEntry {
    Item(String),
    Separator,
}

/// The part under the pointer or chosen by keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hot {
    Program(usize),
    AllPrograms,
    Search,
    /// The user's name is entry 0; the right column's entries follow, separators counted.
    Right(usize),
    ShutDown,
    ShutDownArrow,
}

/// What the menu holds: everything the platform fills.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SevenMenu {
    pub programs: Vec<ProgramRow>,
    pub all_programs: String,
    /// All Programs opened in the left pane (not painted in this version).
    pub all_programs_open: bool,
    pub search_hint: String,
    pub user: String,
    pub right: Vec<RightEntry>,
    pub shut_down: String,
    pub hot: Option<Hot>,
    /// The part under the pointer is held down.
    pub pressed: bool,
    /// The menu's height in rows (the owner's at 100%: [`MEASURED_H`]).
    pub height: i32,
    /// The scale it is drawn for.
    pub dpi: Dpi,
    /// The user tile shows above the right column (Windows leaves it out when the column has no
    /// room for it: the owner's 175% and 200%).
    pub tile: bool,
}

impl Default for SevenMenu {
    fn default() -> SevenMenu {
        SevenMenu {
            programs: Vec::new(),
            all_programs: "All Programs".into(),
            all_programs_open: false,
            search_hint: "Search programs and files".into(),
            user: String::new(),
            right: Vec::new(),
            shut_down: "Shut down".into(),
            hot: None,
            pressed: false,
            height: MEASURED_H,
            dpi: Dpi::P100,
            tile: true,
        }
    }
}

/// Where the menu and its parts are. Parts are in the menu's own coordinates; `place` is the
/// menu on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuLayout {
    pub place: Rect,
    pub geo: Geo,
    /// Each program row: its picture, and its row (the part for pointing and its frame under the
    /// pointer: 2 in from the pane's sides, its pitch less 2 high).
    pub program_icons: Vec<Rect>,
    pub program_rows: Vec<Rect>,
    /// The line above All Programs (its row), All Programs' rows (771), the search band's top.
    pub line_row: i32,
    pub all_rows: Rect,
    pub band_top: i32,
    /// All Programs for pointing and its frame under the pointer.
    pub all_programs: Rect,
    /// The search box (its 1-pixel border; a light ring round it).
    pub search_box: Rect,
    /// The user's name and each entry: its row (for pointing and its frame under the pointer).
    pub entry_rows: Vec<Rect>,
    /// Each separator's first row.
    pub separators: Vec<i32>,
    /// The user tile's frame (empty when it does not show).
    pub tile: Rect,
    /// The Shut down button's picture (787: the button with a ring round it) and its arrow part's
    /// (767), as tall as the search box and its ring.
    pub shut_down: Rect,
    pub shut_down_arrow: Rect,
}

/// The rows an entry list of the right column takes: each entry's row and each separator's first
/// row, from `first`.
fn entries_from(g: &Geo, right: &[RightEntry], first: i32) -> (Vec<Rect>, Vec<i32>) {
    let x = g.left_w + 7;
    let (w, h) = (g.right_w - 13, g.entry_pitch - 2);
    let mut rows = vec![Rect::new(x, first, w, h)];
    let mut separators = Vec::new();
    let mut next = first + g.entry_pitch;
    for e in right {
        match e {
            RightEntry::Item(_) => {
                rows.push(Rect::new(x, next, w, h));
                next += g.entry_pitch;
            }
            RightEntry::Separator => {
                separators.push(next);
                next += 3;
            }
        }
    }
    (rows, separators)
}

/// The layout of `menu` standing on a taskbar whose top row is `bar_top`.
pub fn layout(menu: &SevenMenu, bar_top: i32) -> MenuLayout {
    let g = Geo::of(menu.dpi);
    let h = menu.height;
    let band_top = h - g.band_h;
    let line_row = band_top - g.all_h - 1;
    let program_rows: Vec<Rect> =
        (0..menu.programs.len() as i32).map(|k| Rect::new(PANE_X + 2, FIRST_ROW + g.pitch * k, g.pane_w - 4, g.pitch - 2)).collect();
    let program_icons = program_rows.iter().map(|r| Rect::new(r.x + ROW_ICON_IN, r.y + ROW_ICON_IN, g.icon, g.icon)).collect();
    let first = if menu.tile { g.first_entry() } else { FIRST_ROW };
    let (entry_rows, separators) = entries_from(&g, &menu.right, first);
    let t = g.tile();
    let tile = if menu.tile { Rect::new(g.left_w + (g.right_w - t) / 2, (70 * menu.dpi.quarters() / 4 - t) / 2, t, t) } else { Rect::default() };
    let (shut_w, arrow_w) = g.shut_widths();
    let shut_x = g.left_w + 5;
    MenuLayout {
        place: Rect::new(0, bar_top - h, g.width, h),
        geo: g,
        program_icons,
        program_rows,
        line_row,
        all_rows: Rect::new(0, line_row + 1, g.left_w, g.all_h),
        band_top,
        all_programs: Rect::new(PANE_X + 2, line_row + 4, g.pane_w - 4, g.all_h - 7),
        search_box: Rect::new(21, band_top + 12, g.pane_w - 28, g.box_h),
        entry_rows,
        separators,
        tile,
        shut_down: Rect::new(shut_x, band_top + 11, shut_w, g.box_h + 2),
        shut_down_arrow: Rect::new(shut_x + shut_w, band_top + 11, arrow_w, g.box_h + 2),
    }
}

/// The menu's height and how many programs and right-column lines it keeps, and whether the user
/// tile shows, for `programs` and the right column `right` in a room `max_h` rows high: its own
/// height ([`Geo::natural_height`]) while that fits; shorter, the programs that do not fit go
/// (Windows 7's own way on the owner's screen at 175 and 200%); the user tile goes when the right
/// column does not fit with it (Windows' way too: its entries then start at the top), then the
/// right column's lines from its bottom (Bevel95's rule: never off the screen). All Programs, the
/// search box and Shut down always stay.
pub fn fit(dpi: Dpi, programs: usize, right: &[RightEntry], max_h: i32) -> (i32, usize, usize, bool) {
    let g = Geo::of(dpi);
    let least = FIRST_ROW + g.entry_pitch + 1 + g.all_h + g.band_h;
    let h = max_h.clamp(least, g.natural_height());
    let line = h - g.band_h - g.all_h - 1;
    let p = programs.min(((line - FIRST_ROW).max(0) / g.pitch) as usize);
    let band_top = h - g.band_h;
    let fits = |first: i32, r: usize| {
        let list = trimmed(right, r);
        let (rows, _) = entries_from(&g, &list, first);
        rows.last().is_none_or(|e| e.bottom() <= band_top)
    };
    if fits(g.first_entry(), right.len()) {
        return (h, p, right.len(), true);
    }
    let mut r = right.len();
    while r > 0 && !fits(FIRST_ROW, r) {
        r -= 1;
    }
    (h, p, r, false)
}

/// The first `r` entries of `right`, without separators left at the end.
pub fn trimmed(right: &[RightEntry], r: usize) -> Vec<RightEntry> {
    let mut list: Vec<RightEntry> = right.iter().take(r).cloned().collect();
    while list.last() == Some(&RightEntry::Separator) {
        list.pop();
    }
    list
}

// ---- the pictures ----

/// A picture as stored in bevel-art: its width, one state's height and its bytes (premultiplied
/// for the theme's and explorer.exe's, straight and opaque for the cuts).
#[derive(Clone, Copy)]
struct Pic {
    w: i32,
    h: i32,
    bytes: &'static [u8],
}

impl Pic {
    const fn new(w: i32, h: i32, bytes: &'static [u8]) -> Pic {
        Pic { w, h, bytes }
    }

    fn px(&self, x: i32, y: i32) -> u32 {
        px(self.bytes, self.w, x, y)
    }
}

const LEFT: Pic = Pic::new(20, 342, crate::art::exactly::<{ 20 * 342 * 4 }>("seven/menu-left-pm", Look::Win7));
const RIGHT: Pic = Pic::new(9, 373, crate::art::exactly::<{ 9 * 373 * 4 }>("seven/menu-right-pm", Look::Win7));
const ALL: Pic = Pic::new(12, 31, crate::art::exactly::<{ 12 * 31 * 4 }>("seven/menu-all-programs-771-pm", Look::Win7));
const BAND: Pic = Pic::new(44, 54, crate::art::exactly::<{ 44 * 54 * 4 }>("seven/menu-band-783-pm", Look::Win7));
const BAND_RIGHT: Pic = Pic::new(3, 54, crate::art::exactly::<{ 3 * 54 * 4 }>("seven/menu-band-right-769-pm", Look::Win7));
const LINE: Pic = Pic::new(232, 1, crate::art::exactly::<{ 232 * 4 }>("seven/menu-line-766-pm", Look::Win7));
const SEPARATOR: Pic = Pic::new(133, 2, crate::art::exactly::<{ 133 * 2 * 4 }>("seven/menu-separator-762-pm", Look::Win7));
const ROW_HOT: Pic = Pic::new(7, 74, crate::art::exactly::<{ 7 * 296 * 4 }>("seven/menu-row-hot-795-pm", Look::Win7));
const ALL_HOT: Pic = Pic::new(5, 23, crate::art::exactly::<{ 5 * 115 * 4 }>("seven/menu-all-programs-hot-756-pm", Look::Win7));
const RIGHT_HOT: Pic = Pic::new(73, 30, crate::art::exactly::<{ 73 * 30 * 4 }>("seven/menu-right-hot-pm", Look::Win7));
const SHUT: Pic = Pic::new(24, 24, crate::art::exactly::<{ 24 * 72 * 4 }>("seven/menu-shutdown-787-pm", Look::Win7));
const SHUT_ARROW: Pic = Pic::new(23, 24, crate::art::exactly::<{ 23 * 72 * 4 }>("seven/menu-shutdown-arrow-767-pm", Look::Win7));
const GLYPHS: [Pic; 3] = [
    Pic::new(6, 9, crate::art::exactly::<{ 6 * 27 * 4 }>("seven/menu-shutdown-glyph-96-pm", Look::Win7)),
    Pic::new(7, 11, crate::art::exactly::<{ 7 * 33 * 4 }>("seven/menu-shutdown-glyph-120-pm", Look::Win7)),
    Pic::new(8, 13, crate::art::exactly::<{ 8 * 39 * 4 }>("seven/menu-shutdown-glyph-144-pm", Look::Win7)),
];
const ALL_ARROWS: [Pic; 3] = [
    Pic::new(18, 18, crate::art::exactly::<{ 18 * 18 * 4 }>("seven/menu-all-programs-arrow-96-pm", Look::Win7)),
    Pic::new(23, 23, crate::art::exactly::<{ 23 * 23 * 4 }>("seven/menu-all-programs-arrow-120-pm", Look::Win7)),
    Pic::new(29, 29, crate::art::exactly::<{ 29 * 29 * 4 }>("seven/menu-all-programs-arrow-144-pm", Look::Win7)),
];
const SUBMENU_ARROWS: [Pic; 2] = [
    Pic::new(4, 7, crate::art::exactly::<{ 4 * 7 * 4 }>("seven/menu-submenu-arrow-96-pm", Look::Win7)),
    Pic::new(5, 9, crate::art::exactly::<{ 5 * 9 * 4 }>("seven/menu-submenu-arrow-120-pm", Look::Win7)),
];
const TILES: [Pic; 4] = [
    Pic::new(64, 64, crate::art::exactly::<{ 64 * 64 * 4 }>("seven/menu-tile-64-pm", Look::Win7)),
    Pic::new(80, 80, crate::art::exactly::<{ 80 * 80 * 4 }>("seven/menu-tile-80-pm", Look::Win7)),
    Pic::new(96, 96, crate::art::exactly::<{ 96 * 96 * 4 }>("seven/menu-tile-96-pm", Look::Win7)),
    Pic::new(128, 128, crate::art::exactly::<{ 128 * 128 * 4 }>("seven/menu-tile-128-pm", Look::Win7)),
];
const USER_PICTURES: [Pic; 4] = [
    Pic::new(48, 48, crate::art::exactly::<{ 48 * 48 * 4 }>("seven/menu-user-picture-48", Look::Win7)),
    Pic::new(60, 60, crate::art::exactly::<{ 60 * 60 * 4 }>("seven/menu-user-picture-60", Look::Win7)),
    Pic::new(72, 72, crate::art::exactly::<{ 72 * 72 * 4 }>("seven/menu-user-picture-72", Look::Win7)),
    Pic::new(96, 96, crate::art::exactly::<{ 96 * 96 * 4 }>("seven/menu-user-picture-96", Look::Win7)),
];
const SEARCH_BOXES: [Pic; 5] = [
    Pic::new(9, 24, crate::art::exactly::<{ 9 * 24 * 4 }>("seven/menu-search-box-4", Look::Win7)),
    Pic::new(9, 37, crate::art::exactly::<{ 9 * 37 * 4 }>("seven/menu-search-box-5", Look::Win7)),
    Pic::new(9, 51, crate::art::exactly::<{ 9 * 51 * 4 }>("seven/menu-search-box-6", Look::Win7)),
    Pic::new(9, 64, crate::art::exactly::<{ 9 * 64 * 4 }>("seven/menu-search-box-7", Look::Win7)),
    Pic::new(9, 78, crate::art::exactly::<{ 9 * 78 * 4 }>("seven/menu-search-box-8", Look::Win7)),
];
const GLASSES: [Pic; 3] = [
    Pic::new(15, 15, crate::art::exactly::<{ 15 * 15 * 4 }>("seven/menu-search-glass-4", Look::Win7)),
    Pic::new(18, 18, crate::art::exactly::<{ 18 * 18 * 4 }>("seven/menu-search-glass-5", Look::Win7)),
    Pic::new(21, 21, crate::art::exactly::<{ 21 * 21 * 4 }>("seven/menu-search-glass-6", Look::Win7)),
];

/// Windows' own picture for the scale among those made for 96, 120 and 144 DPI (the largest not
/// above it).
fn by_dpi<T: Copy>(dpi: Dpi, pics: &[T]) -> T {
    pics[((dpi.quarters() - 4) as usize).min(pics.len() - 1)]
}

fn px(rgba: &[u8], w: i32, x: i32, y: i32) -> u32 {
    let i = ((y * w + x) * 4) as usize;
    u32::from_be_bytes([rgba[i + 3], rgba[i], rgba[i + 1], rgba[i + 2]])
}

/// A premultiplied pixel over an opaque one, rounded as Windows does.
fn over(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    let ch = |s: u32| (((src >> s) & 0xFF) + (((dst >> s) & 0xFF) * (255 - a) + 127) / 255).min(255);
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// The source column of a nine-grid (margins `a` and `b` kept) for destination column `d` of `dn`:
/// the source column under its centre (Windows' columns; equal to its rows' rule for every stretch
/// the menu makes wider).
pub fn col_of(d: i32, dn: i32, sn: i32, a: i32, b: i32) -> i32 {
    super::stretch_index(d, dn, sn, a, b)
}

/// The source row of a nine-grid (margins `a` and `b` kept) for destination row `d` of `dn`:
/// `(k * sm + (sm - 1) / 2) / dm` in the middle (Windows' rounding for rows: found on the hover
/// pictures, which shrink, at 100% and on every scale's).
pub fn row_of(d: i32, dn: i32, sn: i32, a: i32, b: i32) -> i32 {
    if d < a {
        d
    } else if d >= dn - b {
        sn - (dn - d)
    } else {
        let (sm, dm, k) = (i64::from(sn - a - b), i64::from((dn - a - b).max(1)), i64::from(d - a));
        a + ((k * sm + (sm - 1) / 2) / dm).clamp(0, sm - 1) as i32
    }
}

/// Lays state `state` of `pic` as a nine-grid (margins left, right, top, bottom) over `r` of `fb`.
fn nine(fb: &mut Framebuffer, pic: Pic, state: i32, r: Rect, m: (i32, i32, i32, i32)) {
    for y in 0..r.h {
        let sy = state * pic.h + row_of(y, r.h, pic.h, m.2, m.3);
        for x in 0..r.w {
            let sx = col_of(x, r.w, pic.w, m.0, m.1);
            fb.over_premultiplied(r.x + x, r.y + y, pic.px(sx, sy));
        }
    }
}

/// Lays state `state` of `pic` at its own size with its top left at (x, y).
fn at_size(fb: &mut Framebuffer, pic: Pic, state: i32, x: i32, y: i32) {
    for sy in 0..pic.h {
        for sx in 0..pic.w {
            fb.over_premultiplied(x + sx, y + sy, pic.px(sx, state * pic.h + sy));
        }
    }
}

/// The menu behind its letters and pictures at (x, y) of a menu `h` rows high at scale `g`: the
/// left part 781 / 771 / 783, the right part 777 / 769 (see the module's notes); the rounded
/// corners' see-through pixels stand over the border colour (PROVISIONAL: Windows shows the desktop
/// there).
pub fn background(g: &Geo, x: i32, y: i32, h: i32) -> u32 {
    let band_top = h - g.band_h;
    let all_top = band_top - g.all_h;
    let (pic, m, x0, w, y0, ph) = if x < g.left_w {
        if y >= band_top {
            (BAND, (24, 19, 23, 29), 0, g.left_w, band_top, g.band_h)
        } else if y >= all_top {
            (ALL, (9, 2, 30, 0), 0, g.left_w, all_top, g.all_h)
        } else {
            (LEFT, (12, 6, 11, 0), 0, g.left_w, 0, all_top)
        }
    } else if y >= band_top {
        (BAND_RIGHT, (0, 2, 0, 2), g.left_w, g.right_w, band_top, g.band_h)
    } else {
        (RIGHT, (0, 8, 8, 0), g.left_w, g.right_w, 0, band_top)
    };
    let sx = col_of(x - x0, w, pic.w, m.0, m.1);
    let sy = row_of(y - y0, ph, pic.h, m.2, m.3);
    over(BORDER, pic.px(sx, sy))
}

/// The row in a font's cell where capital letters start, and how tall they are.
fn capitals(font: &Font) -> (i32, i32) {
    let g = font.glyph('H');
    let rows: Vec<i32> = (0..font.height).filter(|&row| (0..g.ink_w).any(|c| g.ink[(row * g.ink_w + c) as usize])).collect();
    (rows.first().copied().unwrap_or(0), rows.len() as i32)
}

/// Paints `text` with its capitals centred in the rows of `r` (the odd row below), from column `x`
/// (at 100% the rows measured on the owner's PC).
fn text_in(fb: &mut Framebuffer, font: &Font, x: i32, r: Rect, s: &str, color: u32) {
    let (top, cap) = capitals(font);
    font.draw(fb, x, r.y + (r.h - cap - 1) / 2 - top, s, color);
}

/// Where Windows 7 put each line of letters relative to `text_in`'s place, measured on the owner's
/// captures at 100..200% (brief 120; past 200% the 200% shift, PROVISIONAL): (right, down).
#[derive(Clone, Copy)]
enum Line {
    Program,
    AllPrograms,
    Hint,
    Entry,
    ShutDown,
}

fn shift(line: Line, q: i32) -> (i32, i32) {
    let at = |t: [i32; 5]| t[((q - 4).clamp(0, 4)) as usize];
    match line {
        Line::Program => (0, at([0, 1, 1, 2, 2])),
        Line::AllPrograms => (0, at([1, 1, 1, 2, 2])),
        Line::Hint => (at([0, 1, 2, 3, 4]), at([0, 1, 2, 2, 2])),
        Line::Entry => (0, at([1, 1, 2, 2, 2])),
        Line::ShutDown => (at([0, 0, 1, 2, 3]), at([0, 0, 0, 1, 1])),
    }
}

/// `text_in` at Windows 7's place for `line` at scale `q`.
#[allow(clippy::too_many_arguments)]
fn line_in(fb: &mut Framebuffer, font: &Font, line: Line, q: i32, x: i32, r: Rect, s: &str, color: u32) {
    let (dx, dy) = shift(line, q);
    text_in(fb, font, x + dx, Rect { y: r.y + dy, ..r }, s, color);
}

/// The search box at the scale: the cut of the measured scale (past 200% the 200% one, its middle
/// rows stretched), 4 columns of its left, its middle column stretched, 4 of its right; then its
/// magnifier at Windows' place for it (measured: 20, 24, 29 columns in from the ring's right edge,
/// 5, 9, 14, 20, 27 rows below its top).
fn paint_search_box(fb: &mut Framebuffer, g: &Geo, r: Rect) {
    let q = g.dpi.quarters();
    let pic = SEARCH_BOXES[((q - 4) as usize).min(4)];
    let (x0, y0, w, h) = (r.x - 1, r.y - 1, r.w + 2, r.h + 2);
    for y in 0..h {
        let sy = row_of(y, h, pic.h, 3, 3);
        for x in 0..w {
            let sx = if x < 4 {
                x
            } else if x >= w - 4 {
                5 + x - (w - 4)
            } else {
                4
            };
            fb.set(x0 + x, y0 + y, pic.px(sx, sy));
        }
    }
    let glass = by_dpi(g.dpi, &GLASSES);
    let right = measured(q, [20, 24, 29, 29, 29]);
    let down = measured(q, [5, 9, 14, 20, 27]);
    for y in 0..glass.h {
        for x in 0..glass.w {
            fb.set(x0 + w - 1 - right + x, y0 + down + y, glass.px(x, y));
        }
    }
}

/// Paints the menu into `fb` (at least the layout's width x `menu.height`) with its top left at
/// (0, 0), its letters Windows 7's own at the menu's scale (`Dpi::letters`).
pub fn paint(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout) {
    let (font, italic) = (menu.dpi.letters(false), menu.dpi.letters(true));
    let g = &l.geo;
    let h = menu.height;
    for y in 0..h {
        for x in 0..g.width {
            fb.set(x, y, background(g, x, y, h));
        }
    }
    at_size(fb, LINE, 0, PANE_X + 2 + (g.pane_w - LINE.w) / 2, l.line_row);
    for &row in &l.separators {
        at_size(fb, SEPARATOR, 0, g.left_w + (g.right_w - 128) / 2, row);
    }
    // The user tile: the stock picture under the frame's glass (3/4 of the frame, an eighth in).
    if l.tile.w > 0 {
        let t = l.tile;
        let k = TILES.iter().position(|p| p.w == t.w).unwrap_or(0);
        let inner = USER_PICTURES[k];
        at_size(fb, inner, 0, t.x + t.w / 8, t.y + t.w / 8);
        at_size(fb, TILES[k], 0, t.x, t.y);
    }
    // The part under the pointer (from the owner's PC): a program row (795, hot), All Programs'
    // row (756, hot), a right-column entry (803).
    match menu.hot {
        Some(Hot::Program(i)) if i < l.program_rows.len() => nine(fb, ROW_HOT, 2, l.program_rows[i], (3, 3, 3, 3)),
        Some(Hot::AllPrograms) => nine(fb, ALL_HOT, 1, l.all_programs, (2, 2, 11, 6)),
        Some(Hot::Right(k)) => {
            // Entry k counts the user's name as 0 and the separators; its row is the
            // `entry_rows` of the items before it.
            let items_before = std::iter::once(true)
                .chain(menu.right.iter().map(|e| matches!(e, RightEntry::Item(_))))
                .take(k + 1)
                .filter(|&item| item)
                .count();
            if let Some(&r) = items_before.checked_sub(1).and_then(|i| l.entry_rows.get(i)) {
                nine(fb, RIGHT_HOT, 0, r, (3, 3, 3, 3));
            }
        }
        _ => {}
    }
    let name_x = PANE_X + 2 + ROW_ICON_IN + g.icon + 6;
    let submenu = by_dpi(g.dpi, &SUBMENU_ARROWS);
    let q = g.dpi.quarters();
    for (row, r) in menu.programs.iter().zip(&l.program_rows) {
        if let Some(icon) = &row.icon {
            let (ix, iy) = (r.x + ROW_ICON_IN + (g.icon - icon.width) / 2, r.y + ROW_ICON_IN + (g.icon - icon.height) / 2);
            fb.draw_icon(icon, ix, iy);
        }
        line_in(fb, font, Line::Program, q, name_x, *r, &row.name, PANE_TEXT);
        if row.submenu {
            let x = g.pane_last() - (16 + (7 * (q - 4) + 1) / 2);
            at_size(fb, submenu, 0, x, r.y + (r.h - submenu.h) / 2);
        }
    }
    let arrow = by_dpi(g.dpi, &ALL_ARROWS);
    at_size(fb, arrow, 0, 13, l.all_rows.y + (g.all_h - arrow.h - 1) / 2);
    line_in(fb, font, Line::AllPrograms, q, name_x - 2, Rect::new(0, l.all_rows.y, 0, g.all_h - 1), &menu.all_programs, ALL_TEXT);
    paint_search_box(fb, g, l.search_box);
    line_in(fb, italic, Line::Hint, q, l.search_box.x + 9, l.search_box, &menu.search_hint, HINT_TEXT);
    let names = std::iter::once(menu.user.as_str()).chain(menu.right.iter().filter_map(|e| match e {
        RightEntry::Item(s) => Some(s.as_str()),
        RightEntry::Separator => None,
    }));
    for (name, r) in names.zip(&l.entry_rows) {
        line_in(fb, font, Line::Entry, q, g.left_w + 15, *r, name, RIGHT_TEXT);
    }
    // The Shut down button in its state: normal, under the pointer (also while its arrow is),
    // pressed; its arrow part likewise.
    let (button, arrow_state) = match menu.hot {
        Some(Hot::ShutDown) if menu.pressed => (2, 2),
        Some(Hot::ShutDown) => (1, 1),
        Some(Hot::ShutDownArrow) if menu.pressed => (1, 2),
        Some(Hot::ShutDownArrow) => (1, 1),
        _ => (0, 0),
    };
    nine(fb, SHUT, button, l.shut_down, (4, 3, 4, 4));
    nine(fb, SHUT_ARROW, arrow_state, l.shut_down_arrow, (1, 4, 4, 4));
    let glyph = by_dpi(g.dpi, &GLYPHS);
    let a = l.shut_down_arrow;
    at_size(fb, glyph, 0, a.x + (a.w - 3 - glyph.w) / 2, a.y + (a.h - glyph.h) / 2);
    // Its name: in the face below the ring and the button's own top line (at 100% the row measured).
    let face = l.shut_down.inset(1, 2, 1, 1);
    line_in(fb, font, Line::ShutDown, q, l.shut_down.x + 8, face, &menu.shut_down, SHUT_TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screenshot_menu() -> SevenMenu {
        let item = |s: &str| RightEntry::Item(s.into());
        SevenMenu {
            programs: (0..9).map(|k| ProgramRow { name: format!("P{k}"), icon: None, submenu: k == 0 }).collect(),
            user: "User".into(),
            right: vec![
                item("Documents"),
                item("Pictures"),
                item("Music"),
                RightEntry::Separator,
                item("Games"),
                item("Computer"),
                RightEntry::Separator,
                item("Control Panel"),
                item("Devices and Printers"),
                item("Default Programs"),
                item("Help and Support"),
            ],
            ..Default::default()
        }
    }

    /// The measures of the owner's PC at 100, 125, 150, 175 and 200% (scales.md): widths, panes,
    /// columns, row pitches, the search box's and Shut down's height, the menu's own height.
    #[test]
    fn every_measure_follows_the_owners_pc() {
        let want = [
            (411, 250, 148, 38, 35, 22, 476),
            (513, 315, 185, 46, 43, 35, 576),
            (616, 380, 223, 54, 51, 49, 678),
            (718, 445, 260, 62, 59, 62, 778),
            (822, 511, 298, 70, 67, 76, 880),
        ];
        for (q, w) in (4..=8).zip(want) {
            let g = Geo::of(Dpi::from_quarters(q).unwrap());
            assert_eq!((g.width, g.pane_w, g.right_w - 2, g.pitch, g.entry_pitch, g.box_h, g.natural_height()), w, "{q}");
        }
    }

    #[test]
    fn program_rows_are_38_apart_at_100() {
        let l = layout(&screenshot_menu(), 860);
        let tops: Vec<i32> = l.program_icons.iter().map(|r| r.y).collect();
        assert_eq!(tops, [13, 51, 89, 127, 165, 203, 241, 279, 317]);
        assert!(l.program_icons.iter().all(|r| (r.x, r.w, r.h) == (13, 32, 32)));
    }

    #[test]
    fn right_entries_and_separators_follow_the_screenshot() {
        let l = layout(&screenshot_menu(), 860);
        let tops: Vec<i32> = l.entry_rows.iter().map(|r| r.y + 12).collect();
        assert_eq!(tops, [87, 122, 157, 192, 230, 265, 303, 338, 373, 408]);
        assert_eq!(l.separators, [215, 288]);
        assert_eq!(l.entry_rows[1], Rect::new(268, 110, 137, 33), "Documents under the pointer on the owner's PC");
    }

    #[test]
    fn the_bottom_parts_hang_from_the_bottom() {
        let mut m = screenshot_menu();
        m.height = 485;
        let l = layout(&m, 860);
        assert_eq!(l.line_row, 400);
        assert_eq!(l.search_box, Rect::new(21, 443, 222, 22));
        assert_eq!(l.shut_down, Rect::new(266, 442, 73, 24));
        assert_eq!(l.shut_down_arrow, Rect::new(339, 442, 23, 24));
        m.height = 520;
        let t = layout(&m, 860);
        assert_eq!((t.shut_down.y, t.line_row), (442 + 35, 435));
    }

    #[test]
    fn the_menu_stands_on_the_bar_at_the_left() {
        let m = screenshot_menu();
        assert_eq!(layout(&m, 728).place, Rect::new(0, 252, 411, 476)); // the owner's PC, 1024x768
        let big = SevenMenu { dpi: Dpi::P150, height: 678, ..m };
        assert_eq!(layout(&big, 712).place, Rect::new(0, 34, 616, 678));
    }

    /// The menu at any height is Windows' own assembly: the bottoms hang from the bottom, the top
    /// rows are the same at every height, the gradients between stretch; at a larger scale the
    /// one-pixel lines stay one pixel (the frame's columns, the bottom border).
    #[test]
    fn the_gradients_stretch_with_the_height_and_the_lines_stay() {
        let g = Geo::of(Dpi::P100);
        for h in [300, 400, 476, 485, 520, 700] {
            assert_eq!(background(&g, 5, h - 1, h), background(&g, 5, 475, 476), "the bottom border at {h}");
            assert_eq!(background(&g, 300, h - 20, h), background(&g, 300, 456, 476), "the right column's bottom at {h}");
            for y in [0, 5, 7] {
                assert_eq!(background(&g, 4, y, h), background(&g, 4, y, 476), "the top rows at {h}");
                assert_eq!(background(&g, 380, y, h), background(&g, 380, y, 476), "the right column's top at {h}");
            }
        }
        assert_ne!(background(&g, 4, 300, 476), background(&g, 4, 300, 700));
        // At 200% the frame is still 1 + 1 + 5 + 1 + 1 columns: its border, the five equal gradient
        // columns, the dark line at 8; the bottom border one row.
        let big = Geo::of(Dpi::P200);
        assert_eq!(background(&big, 0, 300, 880), BORDER);
        assert!((3..7).all(|x| background(&big, x, 300, 880) == background(&big, 2, 300, 880)));
        assert_ne!(background(&big, 8, 300, 880), background(&big, 9, 300, 880));
        assert_eq!(background(&big, 100, 879, 880), BORDER);
        assert_ne!(background(&big, 100, 878, 880), BORDER);
    }

    /// A short screen: the programs that do not fit go, then the tile, then the right column's lines
    /// from its bottom; Windows' own counts on the owner's screen at 175% (8 programs, every line)
    /// and 200% (7 programs).
    #[test]
    fn the_menu_shortens_to_a_short_screen() {
        let right = screenshot_menu().right;
        assert_eq!(fit(Dpi::P100, 10, &right[..10], 900), (476, 10, 10, true));
        assert_eq!(fit(Dpi::P150, 10, &right[..10], 712 - 34 + 34), (678, 10, 10, true));
        let (h, p, r, tile) = fit(Dpi::P175, 10, &right[..10], 704);
        assert_eq!((h, p, r, tile), (704, 8, 10, false));
        let (h, p, _, tile) = fit(Dpi::P200, 10, &right[..10], 696);
        assert_eq!((h, p, tile), (696, 7, false));
    }
}
