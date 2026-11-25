//! Windows 7 Basic's taskbar (Windows 7 without its see-through glass): its layout and its
//! painting at 1x, from the owner's own Windows 7 (brief 116: the Reference PC made from the
//! owner's disc; its captures and the pictures in its own theme file, in bevel-art `seven/...`).
//! The platform fills a [`SevenBar`] and calls [`layout`] and [`paint`].
//!
//! The bar is 40 rows high, two top lines and a fill; both ends are a darker zone with a 39-column
//! fade into the body (the right zone is the notification area, so its fade moves with it); the
//! Start orb sits on the left zone (normal, under the pointer, pressed, menu open); program slots
//! are 60x40, 62 apart from x=59; a pinned program that is not running is its bare 32x32 picture
//! (a frame under the pointer and pressed), a running one has the theme's task button laid over
//! the bar (its face a white of 0x15 with the dark outline, premultiplied as Windows stores it),
//! the window in front a lighter one; two and three or more windows of one program are a stack (the
//! frame narrower, the theme's edge picture beside it); the notification area has the arrow for
//! hidden icons on its button, 16x16 icons 24 apart and a two-line clock; Show desktop is the last
//! 15 columns.
//!
//! PROVISIONAL: the coloured light Windows 7 draws in code from the icon's colours over a running
//! button under the pointer (left out: its rule is not known), the flashing button's rate (the
//! theme's orange picture is exact, Windows was never seen flashing), the orb's overhang above the
//! bar (Windows draws it 7 rows above the bar in a window of its own; Bevel95's bar paints only
//! inside the bar), a bar with no notification icons (the arrow's place is a guess), the clock's
//! letters (plain Tahoma 8 pt standing in for Windows 7's smoothed Segoe UI 9 pt), the clock's width
//! (given by the caller).
//!
//! The Start menu is in [`menu`].

pub mod menu;

use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::text::Font;

/// The bar's height at 1x.
pub const HEIGHT: i32 = 40;
/// The orb's picture: x 0..56 (it covers the left zone).
pub const ORB_W: i32 = 56;
/// The left zone's last column; the fade follows on columns 56..=94.
pub const LEFT_ZONE_END: i32 = 55;
/// The fade's width in columns, at both ends.
pub const FADE: i32 = 39;
/// The first program slot's x, a slot's size and the step from one slot to the next.
pub const FIRST_SLOT: i32 = 59;
pub const SLOT_W: i32 = 60;
pub const SLOT_STEP: i32 = 62;
/// A program's 32x32 picture within its slot.
pub const ICON_X: i32 = 14;
pub const ICON_Y: i32 = 4;
pub const ICON: i32 = 32;
/// Show desktop: the last columns of the bar.
pub const SHOW_DESKTOP_W: i32 = 15;
/// The notification area, counted from the right zone's first column: the arrow (9x7) at +6,
/// row 18; the first icon at +27, row 13, then every 24 columns.
pub const ARROW_X: i32 = 6;
pub const ARROW_Y: i32 = 18;
pub const ARROW_W: i32 = 9;
pub const ARROW_H: i32 = 7;
/// The arrow's button: 24 columns from the zone's first one.
pub const ARROW_BUTTON_W: i32 = 24;
/// A stack's frame: this many columns narrower than its slot for two windows and for three or
/// more, the theme's edge picture (8 wide) right after it (the owner's captures).
pub const STACK_TWO: i32 = 5;
pub const STACK_MORE: i32 = 8;
pub const STACK_EDGE_W: i32 = 8;
/// A full bar (brief 116, the owner's captures task-bar-filling-15..21 and task-bar-full): the
/// slots share the room from `FIRST_SLOT` to the zone, a slot and its 2-column gap at most
/// `SLOT_STEP` and at least `MIN_STEP` (a slot 48 wide); past that the bar pages, with Windows'
/// own page arrows `PAGE_W` wide in the fade's last columns before the zone, the slots' room
/// ending a column before them.
pub const SLOT_GAP: i32 = 2;
pub const MIN_STEP: i32 = 50;
pub const PAGE_W: i32 = 17;
pub const TRAY_ICON_X: i32 = 27;
pub const TRAY_ICON_Y: i32 = 13;
pub const TRAY_ICON_STEP: i32 = 24;
pub const TRAY_ICON: i32 = 16;
/// The clock's space starts this many columns after the last icon's right edge.
pub const CLOCK_GAP: i32 = 9;
/// The rows where the time's and the date's letters start (the top of their digits).
pub const TIME_TOP: i32 = 8;
pub const DATE_TOP: i32 = 25;
/// The clock's letters: white.
pub const CLOCK_COLOR: u32 = 0xFFFF_FFFF;

/// What the orb shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Orb {
    #[default]
    Normal,
    /// While the Start menu is open (the glow).
    MenuOpen,
    /// Under the pointer.
    Hot,
    /// Held down (the menu opens on the press, so this shows only for a moment).
    Pressed,
}

/// A small button's state (Show desktop, the hidden-icons arrow).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Press {
    #[default]
    Normal,
    Hot,
    Pressed,
}

impl Press {
    fn index(self) -> i32 {
        match self {
            Press::Normal => 0,
            Press::Hot => 1,
            Press::Pressed => 2,
        }
    }
}

/// What a program slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    /// Pinned and not running: only its picture (a frame under the pointer and pressed).
    Pinned,
    /// Running, not in front.
    Running,
    /// Its window is in front.
    Front,
}

/// One program slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub kind: SlotKind,
    /// Its 32x32 picture (None: nothing drawn).
    pub icon: Option<Icon>,
    /// How many windows the program has (2, and 3 or more, show as a stack; 0 or 1 one button).
    pub windows: usize,
    pub hot: bool,
    pub pressed: bool,
    /// The half of its flashing that shows the orange button (the theme's state 7).
    pub flashing: bool,
}

impl Slot {
    /// A slot of `kind` with its picture: one window, not under the pointer.
    pub fn new(kind: SlotKind, icon: Option<Icon>) -> Slot {
        Slot { kind, icon, windows: 1, hot: false, pressed: false, flashing: false }
    }

    /// The task button picture's state (1014: 1 running, 2 under the pointer, 3 pressed, 4 in
    /// front, 5 in front under the pointer, 6 in front pressed, 7 flashing; a pinned program that
    /// is not running: 9 under the pointer, 10 pressed, found on the owner's PC), if a frame shows.
    pub fn frame_state(&self) -> Option<i32> {
        match self.kind {
            SlotKind::Pinned if self.pressed => Some(10),
            SlotKind::Pinned if self.hot => Some(9),
            SlotKind::Pinned => None,
            SlotKind::Running if self.flashing => Some(7),
            SlotKind::Running if self.pressed => Some(3),
            SlotKind::Running if self.hot => Some(2),
            SlotKind::Running => Some(1),
            SlotKind::Front if self.pressed => Some(6),
            SlotKind::Front if self.hot => Some(5),
            SlotKind::Front => Some(4),
        }
    }
}

/// What the bar holds: everything the platform fills.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SevenBar {
    pub orb: Orb,
    pub slots: Vec<Slot>,
    /// The notification icons shown (16x16), left to right.
    pub tray_icons: Vec<Icon>,
    /// The hidden-icons arrow's button and Show desktop.
    pub arrow: Press,
    pub show_desktop: Press,
    /// The page arrows of a full bar (shown when the layout pages; pressed shows as under the
    /// pointer: PROVISIONAL, no capture shows it held).
    pub pages: Press,
    /// The clock's two lines.
    pub time: String,
    pub date: String,
    /// The clock's space in columns (from the last icon's right edge + 9 to the zone's end).
    /// Windows makes it wider than the letters (79 for "20/10/2018", 70 for "1/24/2025" in the
    /// screenshots); how it is chosen is not known: PROVISIONAL, the caller decides
    /// ([`clock_space_for`] is a stand-in).
    pub clock_space: i32,
}

/// Where everything goes on a bar `width` wide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub width: i32,
    /// The right zone's first column (the notification area's left edge); the fade is the 39
    /// columns before it.
    pub zone: i32,
    pub slots: Vec<Rect>,
    pub arrow: Rect,
    /// The arrow's button (24 wide, the whole bar's height, from the zone's first column).
    pub arrow_button: Rect,
    pub tray_icons: Vec<Rect>,
    /// The clock's space, first and last column (inclusive).
    pub clock: (i32, i32),
    pub show_desktop: Rect,
    /// The page arrows, when the slots are a page of a full bar (up: the top 20 rows).
    pub pages: Option<Rect>,
}

/// The room the slots share on a bar whose zone begins at `zone`: from `FIRST_SLOT` to a column
/// before the zone, or before the page arrows when the bar pages. Measured: 804 and 787 on the
/// owner's bar (zone 864, arrows at 847).
pub fn slot_room(zone: i32, paged: bool) -> i32 {
    let end = if paged { zone - PAGE_W } else { zone };
    end - 1 - FIRST_SLOT
}

/// The widths of `n` slots sharing `room` columns (each slot with the gap after it): 60 while
/// each share is `SLOT_STEP` or more; else equal shares, the first `room % n` a column wider (the
/// owner's captures: 14 slots in 804 are 6 of 58 and 8 of 57); `None` when a share would be under
/// `MIN_STEP` (the bar pages).
pub fn slot_widths(room: i32, n: usize) -> Option<Vec<i32>> {
    if n == 0 {
        return Some(Vec::new());
    }
    let count = i32::try_from(n).ok()?;
    if room < MIN_STEP * count {
        return None;
    }
    let step = room / count;
    if step >= SLOT_STEP {
        return Some(vec![SLOT_W; n]);
    }
    let wider = room % count;
    Some((0..count).map(|i| step + i32::from(i < wider) - SLOT_GAP).collect())
}

/// How many slots a page of a full bar holds (15 on the owner's bar).
pub fn per_page(zone: i32) -> usize {
    usize::try_from(slot_room(zone, true) / MIN_STEP).unwrap_or(0)
}

/// The left column of a slot's 32x32 picture in a slot `w` wide holding `windows` windows: centred
/// in its frame (a stack's frame is narrower: `STACK_TWO`, `STACK_MORE`).
pub fn icon_x(w: i32, windows: usize) -> i32 {
    (frame_w(w, windows) - ICON) / 2
}

/// The frame's width in a slot `w` wide holding `windows` windows.
fn frame_w(w: i32, windows: usize) -> i32 {
    match windows {
        0 | 1 => w,
        2 => w - STACK_TWO,
        _ => w - STACK_MORE,
    }
}

/// The layout of a bar `width` wide with `slots` program slots, `icons` notification icons and a
/// clock space `clock_space` wide: the slots narrowed to fit (`slot_widths`); if they cannot, as
/// a page (`layout_paged`).
pub fn layout(width: i32, slots: usize, icons: usize, clock_space: i32) -> Layout {
    let unpaged = lay(width, 0, icons, clock_space, false);
    let paged = slot_widths(slot_room(unpaged.zone, false), slots).is_none();
    lay(width, slots, icons, clock_space, paged)
}

/// `layout` for `slots` slots shown as one page of a full bar: the page arrows shown, the slots in
/// the paged room (a last page of few slots at their full width).
pub fn layout_paged(width: i32, slots: usize, icons: usize, clock_space: i32) -> Layout {
    lay(width, slots, icons, clock_space, true)
}

fn lay(width: i32, slots: usize, icons: usize, clock_space: i32, paged: bool) -> Layout {
    let show_desktop = Rect::new(width - SHOW_DESKTOP_W, 0, SHOW_DESKTOP_W, HEIGHT);
    let last = width - SHOW_DESKTOP_W - 1; // the zone's last column
    let clock_first = last - clock_space + 1;
    // The last icon's right edge is CLOCK_GAP columns before the clock's space.
    let icons_end = clock_first - CLOCK_GAP + 1; // one past the last icon
    let n = icons as i32;
    let zone = if n > 0 {
        icons_end - TRAY_ICON - TRAY_ICON_STEP * (n - 1) - TRAY_ICON_X
    } else {
        // PROVISIONAL: no screenshot shows a bar without notification icons.
        icons_end - TRAY_ICON_X
    };
    let tray_icons =
        (0..n).map(|i| Rect::new(zone + TRAY_ICON_X + TRAY_ICON_STEP * i, TRAY_ICON_Y, TRAY_ICON, TRAY_ICON)).collect();
    // More than a page holds (a caller's mistake): the narrowest slots, past the room.
    let widths = slot_widths(slot_room(zone, paged), slots).unwrap_or_else(|| vec![MIN_STEP - SLOT_GAP; slots]);
    let mut x = FIRST_SLOT;
    let slots = widths
        .iter()
        .map(|&w| {
            let r = Rect::new(x, 0, w, HEIGHT);
            x += w + SLOT_GAP;
            r
        })
        .collect();
    Layout {
        pages: paged.then(|| Rect::new(zone - PAGE_W, 0, PAGE_W, HEIGHT)),
        width,
        zone,
        slots,
        arrow: Rect::new(zone + ARROW_X, ARROW_Y, ARROW_W, ARROW_H),
        arrow_button: Rect::new(zone, 0, ARROW_BUTTON_W, HEIGHT),
        tray_icons,
        clock: (clock_first, last),
        show_desktop,
    }
}

/// The left column of a line of letters `ink_w` wide, centred in the clock's space (the odd
/// column to the right: rounded down).
pub fn clock_line_x(clock: (i32, i32), ink_w: i32) -> i32 {
    clock.0 + (clock.1 - clock.0 + 1 - ink_w).div_euclid(2)
}

/// A stand-in for Windows' choice of the clock's width: the wider line's letters and 20 columns
/// (PROVISIONAL: the screenshots had 21 and 18).
pub fn clock_space_for(font: &Font, time: &str, date: &str) -> i32 {
    ink(font, time).1.max(ink(font, date).1) + 20
}

/// Where a line's ink starts relative to the pen, and how wide it is.
pub fn ink(font: &Font, text: &str) -> (i32, i32) {
    let (mut pen, mut left, mut right) = (0, i32::MAX, i32::MIN);
    for ch in text.chars() {
        let g = font.glyph(ch);
        if g.ink_w > 0 {
            left = left.min(pen + g.ink_x);
            right = right.max(pen + g.ink_x + g.ink_w);
        }
        pen += g.advance;
    }
    if left > right { (0, 0) } else { (left, right - left) }
}

/// The first row of the font's cell with ink in a digit (to put the digits' tops on a row).
fn digit_top(font: &Font) -> i32 {
    let g = font.glyph('0');
    (0..font.height).find(|&row| (0..g.ink_w).any(|c| g.ink[(row * g.ink_w + c) as usize])).unwrap_or(0)
}

// ---- the pictures ----

const FADE_PIC: &[u8; 40 * 40 * 4] = crate::art::exactly("seven/bar-fade", Look::Win7);
const ZONE_PIC: &[u8; 40 * 4] = crate::art::exactly("seven/bar-zone", Look::Win7);
const ORB_PIC: &[u8; 56 * 160 * 4] = crate::art::exactly("seven/orb", Look::Win7);
const BUTTON_PIC: &[u8; 60 * 400 * 4] = crate::art::exactly("seven/task-button-pm", Look::Win7);
const EDGE_PIC: &[u8; 8 * 120 * 4] = crate::art::exactly("seven/stack-edge-pm", Look::Win7);
const EDGE_FRONT_PIC: &[u8; 8 * 120 * 4] = crate::art::exactly("seven/stack-edge-front-pm", Look::Win7);
const ARROW_BUTTON_PIC: &[u8; 24 * 120 * 4] = crate::art::exactly("seven/tray-arrow-button", Look::Win7);
const PAGE_PIC: &[u8; 17 * 80 * 4] = crate::art::exactly("seven/page-arrows", Look::Win7);
const SHOW_PIC: &[u8; 15 * 120 * 4] = crate::art::exactly("seven/show-desktop", Look::Win7);

/// Pixel (x, y) of an RGBA picture `w` wide, as 0xAARRGGBB.
fn px(rgba: &[u8], w: i32, x: i32, y: i32) -> u32 {
    let i = ((y * w + x) * 4) as usize;
    u32::from_be_bytes([rgba[i + 3], rgba[i], rgba[i + 1], rgba[i + 2]])
}

/// The source column (of `w`, margins `left` and `right` kept, the middle stretched) that column
/// `dx` of a destination `dw` wide is drawn from: each column from the source column under its
/// centre, as Windows stretches a theme picture (found on the owner's Start menu at two heights).
pub fn stretch_index(dx: i32, dw: i32, w: i32, left: i32, right: i32) -> i32 {
    if dx < left {
        dx
    } else if dx >= dw - right {
        w - (dw - dx)
    } else {
        let (sn, dn, k) = (i64::from(w - left - right), i64::from((dw - left - right).max(1)), i64::from(dx - left));
        left + ((2 * k * sn + sn) / (2 * dn)).min(sn - 1) as i32
    }
}

/// Lays state `state` (1-based, 40 rows each) of a premultiplied picture `w` wide, stretched to
/// `dw` columns with margins of 3, over `fb` at (x, 0).
fn lay_stretched(fb: &mut Framebuffer, pic: &[u8], w: i32, state: i32, x: i32, dw: i32) {
    for y in 0..HEIGHT {
        for dx in 0..dw {
            let sx = stretch_index(dx, dw, w, 3, 3);
            fb.over_premultiplied(x + dx, y, px(pic, w, sx, (state - 1) * HEIGHT + y));
        }
    }
}

/// Paints a program slot in `r` (its frame, a stack's edge, its picture).
fn paint_slot(fb: &mut Framebuffer, slot: &Slot, r: Rect) {
    let frame_w = frame_w(r.w, slot.windows);
    if let Some(state) = slot.frame_state() {
        lay_stretched(fb, BUTTON_PIC, SLOT_W, state, r.x, frame_w);
    }
    if slot.windows >= 2 {
        let edge = if slot.windows == 2 { 2 } else { 3 };
        // The program in front has the theme's other edge (1023; found on the owner's PC); under
        // the pointer too (PROVISIONAL: the light Windows adds there hides it in the captures).
        let pic = if slot.kind == SlotKind::Front || slot.hot { EDGE_FRONT_PIC } else { EDGE_PIC };
        for y in 0..HEIGHT {
            for x in 0..STACK_EDGE_W {
                fb.over_premultiplied(r.x + frame_w + x, y, px(pic, STACK_EDGE_W, x, (edge - 1) * HEIGHT + y));
            }
        }
    }
    if let Some(icon) = &slot.icon {
        fb.draw_icon(icon, r.x + icon_x(r.w, slot.windows), r.y + ICON_Y);
    }
}


/// The bar's background color at column `x`, row `y` (the fill with its zones and fades, the two
/// top lines, Show desktop).
pub fn background(l: &Layout, x: i32, y: i32) -> u32 {
    if x >= l.show_desktop.x {
        return px(SHOW_PIC, SHOW_DESKTOP_W, (x - l.show_desktop.x).min(SHOW_DESKTOP_W - 1), y);
    }
    if x <= LEFT_ZONE_END || x >= l.zone {
        return px(ZONE_PIC, 1, 0, y);
    }
    if x <= LEFT_ZONE_END + FADE {
        // the left fade is the right one mirrored
        return px(FADE_PIC, 40, FADE - (x - LEFT_ZONE_END - 1), y);
    }
    if x >= l.zone - FADE {
        return px(FADE_PIC, 40, x - (l.zone - 40), y);
    }
    px(FADE_PIC, 40, 0, y)
}

/// Paints the bar into `fb` (at least `l.width` x 40) at 1x. `font` draws the clock.
pub fn paint(fb: &mut Framebuffer, bar: &SevenBar, l: &Layout, font: &Font) {
    for y in 0..HEIGHT {
        for x in 0..l.width {
            fb.set(x, y, background(l, x, y));
        }
    }
    let show = bar.show_desktop.index() * HEIGHT;
    for y in 0..HEIGHT {
        for x in 0..SHOW_DESKTOP_W {
            fb.set(l.show_desktop.x + x, y, px(SHOW_PIC, SHOW_DESKTOP_W, x, show + y));
        }
    }
    let orb_row = HEIGHT
        * match bar.orb {
            Orb::Normal => 0,
            Orb::MenuOpen => 1,
            Orb::Hot => 2,
            Orb::Pressed => 3,
        };
    for y in 0..HEIGHT {
        for x in 0..ORB_W {
            fb.set(x, y, px(ORB_PIC, ORB_W, x, orb_row + y));
        }
    }
    for (slot, r) in bar.slots.iter().zip(&l.slots) {
        paint_slot(fb, slot, *r);
    }
    if let Some(p) = l.pages {
        let row = if bar.pages == Press::Normal { 0 } else { HEIGHT };
        for y in 0..HEIGHT {
            for x in 0..PAGE_W {
                fb.set(p.x + x, y, px(PAGE_PIC, PAGE_W, x, row + y));
            }
        }
    }
    let arrow = bar.arrow.index() * HEIGHT;
    for y in 0..HEIGHT {
        for x in 0..ARROW_BUTTON_W {
            fb.set(l.arrow_button.x + x, y, px(ARROW_BUTTON_PIC, ARROW_BUTTON_W, x, arrow + y));
        }
    }
    for (icon, r) in bar.tray_icons.iter().zip(&l.tray_icons) {
        fb.draw_icon(icon, r.x, r.y);
    }
    let top = digit_top(font);
    for (text, row) in [(&bar.time, TIME_TOP), (&bar.date, DATE_TOP)] {
        let (ink_x, ink_w) = ink(font, text);
        let x = clock_line_x(l.clock, ink_w);
        font.draw(fb, x - ink_x, row - top, text, CLOCK_COLOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_60_wide_62_apart_from_59() {
        let l = layout(1920, 6, 4, 79);
        let xs: Vec<i32> = l.slots.iter().map(|r| r.x).collect();
        assert_eq!(xs, [59, 121, 183, 245, 307, 369]);
        assert!(l.slots.iter().all(|r| (r.w, r.h, r.y) == (60, 40, 0)));
    }

    /// Brief 116, the owner's full bar (1024 wide, two icons, zone 864): 12 slots stay 60 wide;
    /// 14 share 804 columns as 6 of 58 and 8 of 57 (task-bar-filling-16), 15 as 9 of 54 and 6 of
    /// 53 (-17), 16 as 4 of 51 and 12 of 50 (-19); 17 do not fit: pages of 15, in 787 columns as 7
    /// of 53 and 8 of 52 (-21), the arrows at 847..863; a last page at the full 60 (task-bar-full).
    #[test]
    fn a_full_bar_narrows_then_pages() {
        let zone = layout(1024, 0, 2, 70).zone;
        assert_eq!((zone, slot_room(zone, false), slot_room(zone, true), per_page(zone)), (864, 804, 787, 15));
        let steps = |l: &Layout| l.slots.windows(2).map(|w| w[1].x - w[0].x).collect::<Vec<_>>();
        let l = layout(1024, 12, 2, 70);
        assert!(l.pages.is_none() && l.slots.iter().all(|r| r.w == 60));
        let l = layout(1024, 14, 2, 70);
        assert_eq!(steps(&l), [58, 58, 58, 58, 58, 58, 57, 57, 57, 57, 57, 57, 57]);
        assert_eq!(l.slots[13].right(), 861);
        let l = layout(1024, 15, 2, 70);
        assert_eq!(steps(&l).iter().filter(|&&s| s == 54).count(), 9);
        assert!(l.pages.is_none());
        let l = layout(1024, 16, 2, 70);
        assert!(l.pages.is_none() && l.slots.iter().filter(|r| r.w == 49).count() == 4 && l.slots.iter().all(|r| r.w == 48 || r.w == 49));
        assert_eq!(slot_widths(804, 17), None);
        let l = layout_paged(1024, 15, 2, 70);
        assert_eq!(l.pages, Some(Rect::new(847, 0, 17, 40)));
        assert_eq!(steps(&l), [53, 53, 53, 53, 53, 53, 53, 52, 52, 52, 52, 52, 52, 52]);
        assert!(l.slots[14].right() < 847);
        let l = layout_paged(1024, 2, 2, 70);
        assert!(l.slots.iter().all(|r| r.w == 60) && l.pages.is_some());
        // The picture stays centred in its frame.
        assert_eq!((icon_x(60, 1), icon_x(48, 1), icon_x(60, 2), icon_x(60, 3)), (14, 8, 11, 10));
        // No room: nothing fits, nothing fails.
        assert_eq!(slot_widths(-40, 1), None);
        assert_eq!(per_page(40), 0);
    }

    #[test]
    fn the_notification_area_and_its_fade_follow_the_screenshots() {
        // [A]: 1920 wide, four icons, clock space 79: the zone starts at 1703, its fade 1664..1702
        let a = layout(1920, 6, 4, 79);
        assert_eq!(a.zone, 1703);
        assert_eq!(a.arrow, Rect::new(1709, 18, 9, 7));
        assert_eq!(a.tray_icons.iter().map(|r| r.x).collect::<Vec<_>>(), [1730, 1754, 1778, 1802]);
        assert_eq!(a.clock, (1826, 1904));
        assert_eq!(a.show_desktop, Rect::new(1905, 0, 15, 40));
        // [B]: 1440 wide, two icons, clock space 70: the zone starts at 1280
        let b = layout(1440, 4, 2, 70);
        assert_eq!(b.zone, 1280);
        assert_eq!(b.tray_icons.iter().map(|r| r.x).collect::<Vec<_>>(), [1307, 1331]);
        assert_eq!(b.clock, (1355, 1424));
        // the fade's first column moves with the zone
        let fade_start =
            |l: &Layout| (0..l.width).find(|&x| x > 94 && background(l, x, 20) != background(l, 500, 20)).unwrap();
        assert_eq!(fade_start(&a), 1703 - 39);
        assert_eq!(fade_start(&b), 1280 - 39);
    }

    #[test]
    fn the_clock_centres_each_line_rounding_down() {
        // even remainder: [B]'s date, 52 wide in 1355..1424 (70): 9 on each side
        assert_eq!(clock_line_x((1355, 1424), 52), 1364);
        // odd remainder: [A]'s date, 58 wide in 1826..1904 (79): 10 left, 11 right
        assert_eq!(clock_line_x((1826, 1904), 58), 1836);
        // the times: [A] 27 wide, [B] 43 wide
        assert_eq!(clock_line_x((1826, 1904), 27), 1852);
        assert_eq!(clock_line_x((1355, 1424), 43), 1368);
    }

    #[test]
    fn the_ends_are_darker_and_the_middle_is_the_body() {
        let l = layout(1024, 3, 2, 70);
        let body = background(&l, 500, 20);
        assert_eq!(body & 0xFF_FFFF, 0xA7C0DC);
        assert_eq!(background(&l, 10, 20) & 0xFF_FFFF, 0x8194AA);
        assert_eq!(background(&l, l.zone, 20) & 0xFF_FFFF, 0x8194AA);
        assert_eq!(background(&l, 500, 0) & 0xFF_FFFF, 0x434D58);
        assert_eq!(background(&l, 500, 1) & 0xFF_FFFF, 0xCAD9EA);
        // the left fade mirrors the right one
        for i in 0..FADE {
            assert_eq!(background(&l, LEFT_ZONE_END + 1 + i, 20), background(&l, l.zone - 1 - i, 20));
        }
    }

    /// Brief 116: each slot's frame is the theme's task button in the state Windows 7 uses (1
    /// running, 2 under the pointer, 3 pressed, 4 in front, 5 and 6 in front under the pointer and
    /// pressed, 7 flashing); a pinned program not running has a frame only under the pointer and
    /// pressed. The face under the icon is the theme's own (a white of about 0x15 to 0x20 over the
    /// bar, lighter at the top): over the body a running slot's middle is the body lightened by it.
    #[test]
    fn slots_take_the_themes_states() {
        let s = |kind, hot, pressed, flashing| Slot { kind, icon: None, windows: 1, hot, pressed, flashing }.frame_state();
        assert_eq!(s(SlotKind::Pinned, false, false, false), None);
        assert_eq!(s(SlotKind::Pinned, true, false, false), Some(9));
        assert_eq!(s(SlotKind::Pinned, true, true, false), Some(10));
        assert_eq!(s(SlotKind::Running, false, false, false), Some(1));
        assert_eq!(s(SlotKind::Running, true, false, false), Some(2));
        assert_eq!(s(SlotKind::Running, true, true, false), Some(3));
        assert_eq!(s(SlotKind::Running, false, false, true), Some(7));
        assert_eq!(s(SlotKind::Front, false, false, false), Some(4));
        assert_eq!(s(SlotKind::Front, true, false, false), Some(5));
        assert_eq!(s(SlotKind::Front, true, true, false), Some(6));
        let font = Font::parse(include_str!("../../tests/fixtures/tahoma-11px.font")).unwrap();
        let bar = SevenBar { slots: vec![Slot::new(SlotKind::Running, None); 3], clock_space: 70, ..SevenBar::default() };
        let l = layout(800, 3, 0, 70);
        let mut fb = Framebuffer::new(800, HEIGHT, 0);
        paint(&mut fb, &bar, &l, &font);
        let r = l.slots[2];
        // The body at row 20 lightened by the face's white there (the theme's 1C1C1C1C, premultiplied).
        let lit = |c: u32| (c * (255 - 0x1C) + 127) / 255 + 0x1C;
        let body = background(&l, 500, 20);
        let want = (lit((body >> 16) & 0xFF) << 16) | (lit((body >> 8) & 0xFF) << 8) | lit(body & 0xFF);
        assert_eq!(fb.get(r.x + 30, 20) & 0xFF_FFFF, want);
        // A stretch keeps the margins and spreads the middle.
        assert_eq!((0..8).map(|x| stretch_index(x, 8, 5, 1, 1)).collect::<Vec<_>>(), [0, 1, 1, 2, 2, 3, 3, 4]);
        assert_eq!(stretch_index(59, 60, 60, 3, 3), 59);
        assert_eq!(stretch_index(51, 52, 60, 3, 3), 59);
    }
}
