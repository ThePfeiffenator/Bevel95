//! XP's folder window's file area (XP folder windows, step 3): Details' header in Luna
//! (`private/probes/xp-folders/notes.md`, section 6; `parts/cap-details-header*.png`). Each column
//! is luna's ListViewHeader item (18x18, margins 8, 8, 3, 4: a face EBEADB, its last three rows
//! shading to CBC7B8, the divider C7C5B2 and white at its right), under the pointer its hot state
//! (the orange line at the bottom), held down its pressed state; right of the last column the
//! header's background. Titles in Tahoma 8 black; the sorted column's ACA899 triangle 9 wide after
//! its title.

use crate::art::Look;
use crate::desktop_icons::Columns;
use crate::fb::{Framebuffer, Rect};
use crate::text::Font;

/// The header's height in XP (2000's is 17).
pub const HEADER_H: i32 = 20;
/// A title's pen from its column's left edge, and its cell's top.
const TITLE_X: i32 = 11;
const TITLE_Y: i32 = 3;
/// The sort triangle: 10 after the title, 7 rows down, 9 wide and 5 high.
const ARROW_GAP: i32 = 10;
const ARROW_Y: i32 = 7;
const ARROW: u32 = 0xFFAC_A899;

const ITEM: crate::art::Pic = crate::art::pic_exactly::<{ 18 * 54 * 4 }>("xp/folder-header-item", Look::WinXp);
const BACK: crate::art::Pic = crate::art::pic_exactly::<{ 17 * 4 }>("xp/folder-header-back", Look::WinXp);

/// XP's status bar (the survey, section 7; `folder-test-icons-statusbar`, 800 wide): 23 rows above
/// the bottom frame, luna's StatusBackground (68x15, margins 50, 17, 5, 9, tiled) over it all; the
/// text part from the frame, the StatusPane divider (3 wide, its first column see-through) 237 and 159
/// from the inside's right edge, the size part between them, the zone part (My Computer's picture
/// and name) after the second; the right end with the size grip as XP drew it (17 wide), only while
/// the window is not maximized. Letters Tahoma 8 black, 6 rows down.
pub const STATUS_H: i32 = 23;
const STATUS_BACK: crate::art::Pic = crate::art::pic_exactly::<{ 68 * 15 * 4 }>("xp/status-back", Look::WinXp);
const STATUS_PANE: crate::art::Pic = crate::art::pic_exactly::<{ 3 * 15 * 4 }>("xp/status-pane", Look::WinXp);
const STATUS_CORNER: crate::art::Pic = crate::art::pic_exactly::<{ 17 * 23 * 4 }>("xp/status-corner", Look::WinXp);
/// The dividers' places from the inside's right edge; the letters' pens in each part, the zone's
/// picture and its name; the letters' row.
const PANE_1: i32 = 237;
const PANE_2: i32 = 159;
const TEXT_IN: i32 = 2;
const SIZE_IN: i32 = 4;
const ZONE_ICON_IN: i32 = 4;
const ZONE_TEXT_IN: i32 = 24;
const ZONE_ICON_Y: i32 = 4;
const STATUS_TEXT_Y: i32 = 6;

/// Paints XP's status bar for a window `size` (1x, the classic picture) with a frame of `frame`:
/// `left` in the text part; with `right` (the parts shown: a menu's help has the whole bar) the size
/// part's words and the zone (`zone`: My Computer's 16-pixel picture).
#[allow(clippy::too_many_arguments)]
pub fn paint_status(fb: &mut Framebuffer, font: &Font, size: (i32, i32), frame: i32, maximized: bool, left: &str, right: Option<&str>, zone: &crate::fb::Icon) {
    let (w, h) = size;
    let f = frame;
    let top = h - f - STATUS_H;
    let bar = Rect::new(f, top, (w - 2 * f).max(0), STATUS_H);
    let x1 = bar.right();
    let back = crate::luna::icon_of(STATUS_BACK, 68);
    crate::xp::paint_part(fb, &back, 1, 0, (50, 17, 5, 9), bar, true);
    if !maximized && bar.w >= 17 {
        fb.draw_icon(&crate::luna::icon_of(STATUS_CORNER, 17), x1 - 17, top);
    }
    let ink = 0xFF00_0000;
    // Each part's words cut to the part (`room`: from the pen to the part's end; PROVISIONAL: XP's
    // own cutting of a long text was not captured, Bevel95 ends it with "...").
    let words = |fb: &mut Framebuffer, text: &str, x: i32, room: i32| {
        if room <= 0 || text.is_empty() {
            return;
        }
        let text = font.elide(text, room);
        font.draw(fb, x, top + STATUS_TEXT_Y, &text, ink);
    };
    let grip = if maximized { 0 } else { 13 };
    let Some(right) = right else {
        words(fb, left, f + TEXT_IN, x1 - grip - (f + TEXT_IN));
        return;
    };
    let pane = crate::luna::icon_of(STATUS_PANE, 3);
    let (p1, p2) = (x1 - PANE_1, x1 - PANE_2);
    words(fb, left, f + TEXT_IN, p1 - (f + TEXT_IN));
    for p in [p1, p2] {
        if p > f {
            crate::xp::paint_part(fb, &pane, 1, 0, (0, 0, 2, 2), Rect::new(p, top + 2, 3, STATUS_H - 2), true);
        }
    }
    words(fb, right, p1 + 3 + SIZE_IN, p2 - (p1 + 3 + SIZE_IN));
    let z = p2 + 3;
    if z + ZONE_ICON_IN < x1 {
        crate::luna::draw_xp_icon(fb, (0, 0), zone, z + ZONE_ICON_IN, top + ZONE_ICON_Y, |n| (n > 16).then(|| crate::xp_icons::icon(crate::xp_icons::XpIcon::MyComputer, n)));
    }
    words(fb, "My Computer", z + ZONE_TEXT_IN, x1 - grip - (z + ZONE_TEXT_IN));
}

/// XP's status bar of two parts in `bar` (23 rows): an empty first part and, after the divider
/// `divider` pixels from the bar's right edge, `right` with its pen `text_in` after the divider
/// (XP's Notepad: "Ln 3, Col 11", `winxp-truecolor-notepad-status-bar`); the size grip unless
/// maximized.
pub fn paint_status_parts(fb: &mut Framebuffer, font: &Font, bar: Rect, maximized: bool, divider: i32, right: &str, text_in: (i32, i32)) {
    let back = crate::luna::icon_of(STATUS_BACK, 68);
    crate::xp::paint_part(fb, &back, 1, 0, (50, 17, 5, 9), bar, true);
    let x1 = bar.right();
    if !maximized && bar.w >= 17 {
        fb.draw_icon(&crate::luna::icon_of(STATUS_CORNER, 17), x1 - 17, bar.y);
    }
    let p = x1 - divider;
    if p > bar.x {
        let pane = crate::luna::icon_of(STATUS_PANE, 3);
        crate::xp::paint_part(fb, &pane, 1, 0, (0, 0, 2, 2), Rect::new(p, bar.y + 2, 3, bar.h - 2), true);
    }
    let grip = if maximized { 0 } else { 13 };
    let x = p + 3 + text_in.0;
    let room = x1 - grip - x;
    if room > 0 {
        let text = font.elide(right, room);
        font.draw(fb, x, bar.y + text_in.1, &text, 0xFF00_0000);
    }
}

/// XP's status bar's background over `bar` and, unless maximized, the size grip at its right end
/// (a program's own parts are drawn over it: Paint's three panes).
pub fn paint_status_back(fb: &mut Framebuffer, bar: Rect, maximized: bool) {
    let back = crate::luna::icon_of(STATUS_BACK, 68);
    crate::xp::paint_part(fb, &back, 1, 0, (50, 17, 5, 9), bar, true);
    if !maximized && bar.w >= 17 {
        fb.draw_icon(&crate::luna::icon_of(STATUS_CORNER, 17), bar.right() - 17, bar.y);
    }
}

/// One of XP's status bar dividers (3 wide, its first column see-through) at `x` in `bar`.
pub fn paint_status_divider(fb: &mut Framebuffer, x: i32, bar: Rect) {
    let pane = crate::luna::icon_of(STATUS_PANE, 3);
    crate::xp::paint_part(fb, &pane, 1, 0, (0, 0, 2, 2), Rect::new(x, bar.y + 2, 3, bar.h - 2), true);
}

/// Paints XP's Details header into `fb` at `r` (`x0`: where the first column starts after
/// scrolling, window pixels); `hot`, `pressed`: the column under the pointer, held down; `sorted`:
/// the column and whether descending.
#[allow(clippy::too_many_arguments)]
pub fn paint_header(fb: &mut Framebuffer, font: &Font, columns: Columns, widths: &[i32], r: Rect, x0: i32, hot: Option<usize>, pressed: Option<usize>, sorted: Option<(usize, bool)>) {
    crate::luna::within((r.x, r.y), None, || paint_bar(fb, font, columns, widths, r, x0, hot, pressed, sorted));
}

/// The 1x picture of the header's background or item (all states).
pub fn picture(part: crate::luna::Part) -> crate::fb::Icon {
    if part == crate::luna::Part::HeaderBack { crate::luna::icon_of(BACK, 1) } else { crate::luna::icon_of(ITEM, 18) }
}

#[allow(clippy::too_many_arguments)]
fn paint_bar(fb: &mut Framebuffer, font: &Font, columns: Columns, widths: &[i32], r: Rect, x0: i32, hot: Option<usize>, pressed: Option<usize>, sorted: Option<(usize, bool)>) {
    use crate::luna::Part;
    let mut bar = Framebuffer::new(r.w.max(0), HEADER_H, 0xFFFF_FFFF);
    crate::luna::lay_part(&mut bar, Part::HeaderBack, &picture(Part::HeaderBack), 1, 0, (0, 0, 0, 3), Rect::new(0, 0, r.w, HEADER_H));
    let item = picture(Part::HeaderItem);
    let titles = columns.xp_titles();
    let mut x = x0 - r.x;
    for (k, &w) in widths.iter().enumerate() {
        let b = Rect::new(x, 0, w, HEADER_H);
        x += w;
        if w <= 0 || b.right() <= 0 || b.x >= r.w {
            continue;
        }
        let state = if pressed == Some(k) {
            2
        } else if hot == Some(k) {
            1
        } else {
            0
        };
        crate::luna::lay_part(&mut bar, Part::HeaderItem, &item, 3, state, (8, 8, 3, 4), b);
        let arrow = sorted.filter(|s| s.0 == k);
        let arrow_w = if arrow.is_some() { ARROW_GAP + 9 } else { 0 };
        let d = i32::from(state == 2);
        let room = (w - TITLE_X - 6 - arrow_w).max(0);
        let text = font.elide(titles[k], room);
        let tw = font.measure(&text);
        let tx = if columns.right_aligned(k) { b.right() - 6 - tw - arrow_w } else { b.x + TITLE_X };
        let mut part = Framebuffer::new((w - 2).max(0), HEADER_H - 4, 0);
        part.blit_part(&bar, Rect::new(b.x, 0, part.width, part.height), 0, 0);
        font.draw(&mut part, tx - b.x + d, TITLE_Y + d, &text, 0xFF00_0000);
        if let Some((_, descending)) = arrow {
            let ax = tx - b.x + tw + ARROW_GAP + d;
            for row in 0..5 {
                let y = ARROW_Y + d + if descending { row } else { 4 - row };
                part.hline(ax + row, y, 9 - 2 * row, ARROW);
            }
        }
        bar.blit(&part, b.x, 0);
    }
    fb.blit(&bar, r.x, r.y);
}
