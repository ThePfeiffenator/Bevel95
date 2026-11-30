//! Windows XP's scroll bar (Luna blue), for every XP-framed window that scrolls; switched on for XP's
//! folder window first (XP folder windows, step 3; `private/probes/xp-folders/notes.md`, section 6:
//! the arrows' button and glyph 0 pixels off, the thumb within 4 levels). The parts are luna's own
//! (`xp/scroll-*`), drawn by XP's theme rule (`xp::paint_part`) into the rectangles the window's own
//! scroll bar logic gives: Bevel95's folder window lays its bars 16 wide where XP's are 17, so the
//! parts are drawn one pixel narrower (PROVISIONAL).

use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};

/// A part's state, as luna stores them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Normal = 0,
    Hot = 1,
    Pressed = 2,
    Disabled = 3,
}

/// Which way an arrow points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

const ARROWS: &[u8] = crate::art::exactly::<{ 17 * 272 * 4 }>("xp/scroll-arrows", Look::WinXp);
const GLYPHS: &[u8] = crate::art::exactly::<{ 9 * 144 * 4 }>("xp/scroll-glyphs", Look::WinXp);
const THUMB_V: &[u8] = crate::art::exactly::<{ 15 * 88 * 4 }>("xp/scroll-thumb-v", Look::WinXp);
const THUMB_H: &[u8] = crate::art::exactly::<{ 22 * 60 * 4 }>("xp/scroll-thumb-h", Look::WinXp);
const GRIPPER_V: &[u8] = crate::art::exactly::<{ 8 * 32 * 4 }>("xp/scroll-gripper-v", Look::WinXp);
const GRIPPER_H: &[u8] = crate::art::exactly::<{ 8 * 32 * 4 }>("xp/scroll-gripper-h", Look::WinXp);
const TRACK_V: &[u8] = crate::art::exactly::<{ 17 * 68 * 4 }>("xp/scroll-track-v", Look::WinXp);
const TRACK_H: &[u8] = crate::art::exactly::<{ 17 * 68 * 4 }>("xp/scroll-track-h", Look::WinXp);

fn pic(bytes: &[u8], w: i32) -> Icon {
    crate::luna::icon_of(bytes, w)
}

/// The track (shaft) over `r`.
pub fn track(fb: &mut Framebuffer, r: Rect, vertical: bool, state: State) {
    let p = if vertical { pic(TRACK_V, 17) } else { pic(TRACK_H, 17) };
    crate::xp::paint_part(fb, &p, 4, state as i32, (0, 0, 0, 0), r, false);
}

/// An arrow button over `r` (its glyph in the middle).
pub fn arrow(fb: &mut Framebuffer, r: Rect, way: Arrow, state: State) {
    let k = way as i32 * 4 + state as i32;
    crate::xp::paint_part(fb, &pic(ARROWS, 17), 16, k, (5, 5, 5, 5), r, false);
    let at = Rect::new(r.x + (r.w - 9 + 1) / 2, r.y + (r.h - 9 + 1) / 2, 9, 9);
    crate::xp::paint_part(fb, &pic(GLYPHS, 9), 16, k, (0, 0, 0, 0), at, false);
}

/// The thumb over `r`, with its gripper in the middle when it is long enough for it.
pub fn thumb(fb: &mut Framebuffer, r: Rect, vertical: bool, state: State) {
    let (p, g) = if vertical { (pic(THUMB_V, 15), pic(GRIPPER_V, 8)) } else { (pic(THUMB_H, 22), pic(GRIPPER_H, 8)) };
    crate::xp::paint_part(fb, &p, 4, state as i32, (5, 5, 5, 5), r, false);
    let long = if vertical { r.h } else { r.w };
    if long >= 16 {
        let at = Rect::new(r.x + (r.w - 8) / 2, r.y + (r.h - 8) / 2, 8, 8);
        crate::xp::paint_part(fb, &g, 4, state as i32, (0, 0, 0, 0), at, false);
    }
}

/// The square between two bars.
pub fn corner(fb: &mut Framebuffer, r: Rect) {
    fb.fill(r, 0xFFEC_E9D8);
}
