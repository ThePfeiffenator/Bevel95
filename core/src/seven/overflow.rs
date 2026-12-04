//! Windows 7's small box of hidden notification icons, which the arrow at the notification area's
//! left end opens (brief 125; the owner: "that little button by the sys tray does nothing when
//! clicked though the mouseover graphics are right").
//!
//! Which icons are hidden is Bevel95's own rule, PROVISIONAL (`split`): Windows 11 keeps its own
//! choice only in an undocumented place, which Bevel95 does not read. Bevel95's own speaker,
//! network and battery icons always stay on the bar; of the other icons, in the order they were
//! added (newest last), the first `SHOWN_OTHERS` stay and the rest go into the box.
//!
//! The box, measured on the owner's Windows 7 at 100% (`win7-truecolor-tray-arrow-open`, two
//! icons): a one-pixel frame 646464 round a white face, the icons 16x16 in cells of 32, the cells
//! 15 columns in from the face's left and 18 from its right, 7 rows from its top; the box centred
//! on the arrow's picture, its bottom row on the row above the bar. Under the icons, 7 white rows
//! below the cells, Windows' "Customize..." band (GitHub issue 13, measured on the same capture):
//! 43 rows to the bottom frame, its first five a light blue fading (CCD9EA, D9E3F0, E8EEF7, EDF2F9,
//! F0F4FA), then F1F5FB; the link "Customize..." in 0066CC, Segoe UI with ClearType, its ink 17
//! columns in and 17 rows down the band. Other scales: the icons at the scale's notification icon
//! size (`Dpi::tray_icon`), cells twice that, the margins and the band scaled, the five rows of fading
//! as they are, the frame one pixel (Windows 7's rule for its lines; no capture of the box above
//! 100%: PROVISIONAL). More icons: as many columns as the square root rounded up, then rows
//! (PROVISIONAL: the capture holds two).

use super::Dpi;
use crate::fb::{Framebuffer, Icon, Rect};

/// How many of the other programs' icons stay on the bar, first come first: none, as on a fresh
/// Windows 7 (the owner's own: only the network and volume icons on the bar, the Safely Remove
/// Hardware and Action Center icons in the box). PROVISIONAL, Bevel95's own rule.
pub const SHOWN_OTHERS: usize = 0;

/// The frame and the face (the owner's capture at 100%).
pub const FRAME: u32 = 0xFF64_6464;
pub const FACE: u32 = 0xFFFF_FFFF;
/// The Customize band: its fading first rows, its colour, the link's colour and words.
const BAND_FADE: [u32; 5] = [0xFFCC_D9EA, 0xFFD9_E3F0, 0xFFE8_EEF7, 0xFFED_F2F9, 0xFFF0_F4FA];
pub const BAND: u32 = 0xFFF1_F5FB;
pub const LINK: u32 = 0xFF00_66CC;
pub const CUSTOMIZE: &str = "Customize...";
/// The band's rows at 100%, and where the link's ink begins in it.
const BAND_H: i32 = 43;
const LINK_X: i32 = 17;
const LINK_Y: i32 = 17;

/// The notification icons that stay on the bar and those that go into the box, as indices into
/// the icons in their order on the bar (`own[i]`: Bevel95's own speaker, network or battery,
/// always on the bar): of the others, the first `shown_others` stay, the rest go, in their order.
pub fn split(own: &[bool], shown_others: usize) -> (Vec<usize>, Vec<usize>) {
    let mut others = 0;
    let (mut bar, mut hidden) = (Vec::new(), Vec::new());
    for (i, &is_own) in own.iter().enumerate() {
        if is_own || others < shown_others {
            bar.push(i);
        } else {
            hidden.push(i);
        }
        if !is_own {
            others += 1;
        }
    }
    (bar, hidden)
}

/// Where everything of the box goes, from its top-left corner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxLayout {
    pub width: i32,
    pub height: i32,
    /// Each icon's cell (where the pointer reaches it), in the icons' order.
    pub cells: Vec<Rect>,
    /// Each icon's picture, centred in its cell.
    pub icons: Vec<Rect>,
    pub columns: usize,
    pub rows: usize,
    /// The Customize band (inside the frame) and its link's words (where a click opens the choice).
    pub band: Rect,
    pub customize: Rect,
    /// Where the link's letters are drawn from (their cell's top-left corner), and their size.
    pub customize_at: (i32, i32),
    pub letters_px: i32,
}

/// A 100% length at the scale, rounded.
fn scaled(dpi: Dpi, v: i32) -> i32 {
    (v * dpi.quarters() + 2) / 4
}

/// The columns of a box of `n` icons: the square root rounded up (two icons in a row, as on the
/// owner's PC; PROVISIONAL beyond).
pub fn columns(n: usize) -> usize {
    let mut c = 1;
    while c * c < n {
        c += 1;
    }
    c
}

/// The box for `n` icons at `dpi`.
pub fn layout(dpi: Dpi, n: usize) -> BoxLayout {
    let icon = dpi.tray_icon();
    let cell = 2 * icon;
    let columns = columns(n);
    let rows = n.div_ceil(columns).max(1);
    let (left, right, top, bottom) = (scaled(dpi, 15), scaled(dpi, 18), scaled(dpi, 7), scaled(dpi, 7));
    let width = 2 + left + columns as i32 * cell + right;
    let band_y = 1 + top + rows as i32 * cell + bottom;
    let band = Rect::new(1, band_y, width - 2, scaled(dpi, BAND_H));
    let height = band.bottom() + 1;
    let cells: Vec<Rect> = (0..n)
        .map(|i| Rect::new(1 + left + (i % columns) as i32 * cell, 1 + top + (i / columns) as i32 * cell, cell, cell))
        .collect();
    let icons = cells.iter().map(|c| Rect::new(c.x + (cell - icon) / 2, c.y + (cell - icon) / 2, icon, icon)).collect();
    // The link: its ink 17 in and 17 down at 100%; the letters' cell starts above the ink by the
    // font's own space over its capitals.
    let font = dpi.letters(false);
    let (ink_x, ink_y) = (scaled(dpi, LINK_X), band.y + scaled(dpi, LINK_Y));
    let (dx, dy) = ink_offset(font, CUSTOMIZE);
    let customize_at = (ink_x - dx, ink_y - dy);
    let customize = Rect::new(customize_at.0, customize_at.1, font.measure(CUSTOMIZE), font.height);
    BoxLayout { width, height, cells, icons, columns, rows, band, customize, customize_at, letters_px: dpi.segoe_px() }
}

/// Where the first ink of `text` drawn at (0, 0) is: its leftmost column and its top row.
fn ink_offset(font: &crate::text::Font, text: &str) -> (i32, i32) {
    let mut fb = Framebuffer::new(font.measure(text) + 4, font.height + 4, 0);
    font.draw(&mut fb, 0, 0, text, LINK);
    let ink = |x: i32, y: i32| fb.get(x, y) != 0;
    let left = (0..fb.width).find(|&x| (0..fb.height).any(|y| ink(x, y))).unwrap_or(0);
    let top = (0..fb.height).find(|&y| (0..fb.width).any(|x| ink(x, y))).unwrap_or(0);
    (left, top)
}

/// Where the box (`w` x `h`) stands on the screen: centred on the column `centre` (the arrow's
/// picture's middle: `super::overflow_centre`), its bottom row on the row above the bar's top
/// `bar_top`, kept inside `screen`.
pub fn place(centre: i32, bar_top: i32, w: i32, h: i32, screen: Rect) -> (i32, i32) {
    let x = (centre - (w - 1) / 2).clamp(screen.x, (screen.right() - w).max(screen.x));
    (x, bar_top - h)
}

/// The icon whose cell holds the point (x, y) of the box.
pub fn icon_at(l: &BoxLayout, x: i32, y: i32) -> Option<usize> {
    l.cells.iter().position(|c| c.contains(x, y))
}

/// Paints the box into `fb` (at least `l.width` x `l.height`): the frame, the face, each icon at the
/// scale's size (a picture of another size shrunk or enlarged by averaging, as on the bar).
pub fn paint(fb: &mut Framebuffer, l: &BoxLayout, icons: &[Option<Icon>]) {
    fb.fill(Rect::new(0, 0, l.width, l.height), FACE);
    fb.fill(l.band, BAND);
    for (k, &c) in BAND_FADE.iter().enumerate() {
        fb.fill(Rect::new(l.band.x, l.band.y + k as i32, l.band.w, 1), c);
    }
    // The link's letters: Windows 7's Segoe UI at the box's scale.
    let font = crate::text::segoe(l.letters_px, false);
    font.draw(fb, l.customize_at.0, l.customize_at.1, CUSTOMIZE, LINK);
    fb.frame(Rect::new(0, 0, l.width, l.height), FRAME, FRAME);
    for (icon, r) in icons.iter().zip(&l.icons) {
        let Some(icon) = icon else { continue };
        let pic = if (icon.width, icon.height) == (r.w, r.h) { icon.clone() } else { icon.downscaled(r.w) };
        fb.draw_icon(&pic, r.x + (r.w - pic.width) / 2, r.y + (r.h - pic.height) / 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which icons stay and which go: Bevel95's own always stay, wherever they stand; of the
    /// others the first `count` stay, in their order (newest last), the rest go in their order.
    #[test]
    fn own_icons_stay_and_the_rest_go_after_the_count() {
        // speaker, network (own), then three programs' icons in the order they came, a battery
        // (own) after them.
        let own = [true, true, false, false, false, true];
        assert_eq!(split(&own, 0), (vec![0, 1, 5], vec![2, 3, 4]));
        assert_eq!(split(&own, 1), (vec![0, 1, 2, 5], vec![3, 4]));
        assert_eq!(split(&own, 2), (vec![0, 1, 2, 3, 5], vec![4]));
        assert_eq!(split(&own, 3), (vec![0, 1, 2, 3, 4, 5], vec![]));
        assert_eq!(split(&own, 9), (vec![0, 1, 2, 3, 4, 5], vec![]));
        // Nothing but Bevel95's own: nothing to hide (the arrow is not drawn).
        assert!(split(&[true, true], SHOWN_OTHERS).1.is_empty());
        assert_eq!(split(&[], 0), (vec![], vec![]));
        // The rule as shipped: only Bevel95's own on the bar, as a fresh Windows 7.
        assert_eq!(SHOWN_OTHERS, 0);
    }

    /// The box at 100% as the owner's capture (two icons: 99 wide, 91 high with the Customize band
    /// from row 47, the icons at 24 and 56 from its left, 16 from its top, the link's ink at 17, 64),
    /// and at 150% and 200% by the rule; the grid of more icons.
    #[test]
    fn the_box_is_laid_out_at_every_scale() {
        let l = layout(Dpi::P100, 2);
        assert_eq!((l.width, l.height, l.columns, l.rows), (99, 91, 2, 1));
        assert_eq!(l.band, Rect::new(1, 47, 97, 43));
        assert_eq!(l.icons, [Rect::new(24, 16, 16, 16), Rect::new(56, 16, 16, 16)]);
        assert_eq!(l.cells[1], Rect::new(48, 8, 32, 32));
        let mut fb = Framebuffer::new(l.width, l.height, 0);
        paint(&mut fb, &l, &[None, None]);
        let ink = |x: i32, y: i32| fb.get(x, y) != BAND;
        let band = (64..73).flat_map(|y| (2..97).map(move |x| (x, y)));
        assert_eq!(band.clone().filter(|&(x, y)| ink(x, y)).map(|(x, _)| x).min(), Some(17), "the link's ink from column 17");
        assert!((2..97).any(|x| ink(x, 64)) && !(2..97).any(|x| ink(x, 63)), "from row 64");
        assert!(l.customize.contains(30, 68), "a click on the words reaches the link");
        let l = layout(Dpi::P150, 2);
        assert_eq!((l.width, l.height), (2 + 23 + 96 + 27, 1 + 11 + 48 + 11 + 65 + 1));
        assert_eq!(l.icons[0], Rect::new(1 + 23 + 12, 1 + 11 + 12, 24, 24));
        let l = layout(Dpi::P200, 2);
        assert_eq!((l.width, l.height), (2 + 30 + 128 + 36, 1 + 14 + 64 + 14 + 86 + 1));
        assert_eq!(l.icons[1], Rect::new(1 + 30 + 64 + 16, 1 + 14 + 16, 32, 32));
        // One icon: one cell; five: three columns, two rows.
        assert_eq!((layout(Dpi::P100, 1).width, layout(Dpi::P100, 1).columns), (67, 1));
        let five = layout(Dpi::P100, 5);
        assert_eq!((five.columns, five.rows, five.height), (3, 2, 1 + 7 + 64 + 7 + 43 + 1));
        assert_eq!(five.icons[3], Rect::new(24, 16 + 32, 16, 16));
        assert_eq!(icon_at(&five, 50, 50), Some(4));
        assert_eq!(icon_at(&five, 2, 2), None);
        // Placed as on the owner's PC: centred on the arrow's picture (zone 864: column 874), its
        // bottom row above the bar (728), inside the screen.
        let screen = Rect::new(0, 0, 1024, 768);
        assert_eq!(place(874, 728, 99, 48, screen), (825, 680));
        assert_eq!(place(1010, 728, 99, 48, screen), (925, 680));
        assert_eq!(place(10, 728, 99, 48, screen), (0, 680));
    }

    /// The face is white in a one-pixel frame; an icon of another size is drawn at the box's size.
    #[test]
    fn the_box_paints_its_frame_face_and_icons() {
        let l = layout(Dpi::P150, 1);
        let mut fb = Framebuffer::new(l.width, l.height, 0);
        let red = Icon { width: 16, height: 16, pixels: vec![0xFFFF_0000; 256] };
        paint(&mut fb, &l, &[Some(red)]);
        assert_eq!(fb.get(0, 0), FRAME);
        assert_eq!(fb.get(l.width - 1, l.height - 1), FRAME);
        assert_eq!(fb.get(1, 1), FACE);
        let r = l.icons[0];
        assert_eq!((r.w, r.h), (24, 24));
        assert_eq!(fb.get(r.x, r.y), 0xFFFF_0000);
        assert_eq!(fb.get(r.right() - 1, r.bottom() - 1), 0xFFFF_0000);
        assert_eq!(fb.get(r.right(), r.bottom()), FACE);
    }
}
