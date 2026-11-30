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

const ITEM: &[u8] = crate::art::exactly::<{ 18 * 54 * 4 }>("xp/folder-header-item", Look::WinXp);
const BACK: &[u8] = crate::art::exactly::<{ 17 * 4 }>("xp/folder-header-back", Look::WinXp);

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
