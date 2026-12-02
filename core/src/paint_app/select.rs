//! The two Select tools' selection (notes §4.13, §4.14; plan.md's small rules): a rectangle of the
//! picture, or the inside of a free-form loop (its mask), that is lifted at the first move (the
//! place it leaves takes the background color, unless Ctrl leaves the original), floats over the
//! picture, may be stretched by its handles (nearest neighbour), and is stamped into the picture
//! when it is dropped. Everything it does from the lift to the drop is one Undo step: `before`.

use super::picture::Picture;
use super::tools;
use crate::fb::Rect;

#[derive(Clone, Debug)]
pub struct Selection {
    /// Where it stands now, in picture pixels, and the size it is shown at (stretched or not).
    pub rect: Rect,
    /// A free-form selection's mask, row by row at the source's size; `None` for a rectangle.
    pub mask: Option<Vec<bool>>,
    /// The lifted pixels (the source), `None` until the first move.
    pub pixels: Option<Picture>,
    /// The picture before this selection changed anything (Undo while it floats puts it back).
    pub before: Picture,
    /// The picture's places it changed so far (the hole, copies left, stamps).
    pub changed: Rect,
}

impl Selection {
    /// A selection of `rect` (cut to the picture), with a free-form mask of `rect`'s size.
    pub fn new(rect: Rect, mask: Option<Vec<bool>>, picture: &Picture) -> Option<Selection> {
        let cut = intersect(rect, Rect::new(0, 0, picture.w, picture.h));
        if cut.w <= 0 || cut.h <= 0 {
            return None;
        }
        // A mask follows the cut.
        let mask = mask.map(|m| {
            let mut out = Vec::with_capacity((cut.w * cut.h) as usize);
            for y in cut.y..cut.bottom() {
                for x in cut.x..cut.right() {
                    out.push(m[((y - rect.y) * rect.w + (x - rect.x)) as usize]);
                }
            }
            out
        });
        Some(Selection { rect: cut, mask, pixels: None, before: picture.clone(), changed: Rect::new(0, 0, 0, 0) })
    }

    /// A picture arriving floating at `at` (pasted): `before` is the picture as it was.
    pub fn floating(pixels: Picture, at: (i32, i32), before: Picture) -> Selection {
        Selection { rect: Rect::new(at.0, at.1, pixels.w, pixels.h), mask: None, pixels: Some(pixels), before, changed: Rect::new(0, 0, 0, 0) }
    }

    pub fn lifted(&self) -> bool {
        self.pixels.is_some()
    }

    /// The source's size: the lifted pixels', or the rectangle's before the lift.
    pub fn source_size(&self) -> (i32, i32) {
        self.pixels.as_ref().map_or((self.rect.w, self.rect.h), |p| (p.w, p.h))
    }

    fn in_mask(&self, sx: i32, sy: i32) -> bool {
        let (w, _) = self.source_size();
        self.mask.as_ref().is_none_or(|m| m.get((sy * w + sx) as usize).copied().unwrap_or(false))
    }

    /// The source pixel picture pixel (x, y) shows (nearest neighbour when stretched).
    fn source_of(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let r = self.rect;
        if !r.contains(x, y) {
            return None;
        }
        let (sw, sh) = self.source_size();
        let (sx, sy) = ((x - r.x) * sw / r.w.max(1), (y - r.y) * sh / r.h.max(1));
        self.in_mask(sx, sy).then_some((sx, sy))
    }

    /// Lifts it at its first move: the pixels are taken, and their place in the picture becomes
    /// the background color, unless `leave_copy` (Ctrl) leaves the original where it was.
    pub fn lift(&mut self, p: &mut Picture, bg: u32, leave_copy: bool) {
        if self.lifted() {
            return;
        }
        let r = self.rect;
        let mut px = Picture::new(r.w, r.h, bg);
        for y in 0..r.h {
            for x in 0..r.w {
                if let Some(c) = p.get(r.x + x, r.y + y) {
                    px.px[(y * r.w + x) as usize] = c;
                    if !leave_copy && self.in_mask(x, y) {
                        p.set(r.x + x, r.y + y, bg);
                    }
                }
            }
        }
        if !leave_copy {
            self.changed = tools::union(self.changed, r);
        }
        self.pixels = Some(px);
    }

    /// The color it shows at picture pixel (x, y), if it floats there: transparent leaves out the
    /// background color's pixels.
    pub fn pixel_at(&self, x: i32, y: i32, opaque: bool, bg: u32) -> Option<u32> {
        let p = self.pixels.as_ref()?;
        let (sx, sy) = self.source_of(x, y)?;
        let c = p.px[(sy * p.w + sx) as usize];
        (opaque || c & 0xFF_FFFF != bg & 0xFF_FFFF).then_some(c)
    }

    /// Stamps it into the picture where it stands (cut at the picture's edges); returns the place.
    pub fn stamp(&mut self, p: &mut Picture, opaque: bool, bg: u32) -> Rect {
        let r = intersect(self.rect, Rect::new(0, 0, p.w, p.h));
        for y in r.y..r.bottom() {
            for x in r.x..r.right() {
                if let Some(c) = self.pixel_at(x, y, opaque, bg) {
                    p.set(x, y, c);
                }
            }
        }
        self.changed = tools::union(self.changed, r);
        r
    }

    /// What Copy takes: the selection at its shown size; outside a free-form loop the background
    /// color (PROVISIONAL: 98's copied free-form selection was not looked at outside its loop).
    pub fn content(&self, p: &Picture, bg: u32) -> Picture {
        let r = self.rect;
        let mut out = Picture::new(r.w, r.h, bg);
        for y in 0..r.h {
            for x in 0..r.w {
                let c = match &self.pixels {
                    Some(_) => self.pixel_at(r.x + x, r.y + y, true, bg),
                    None => self.source_of(r.x + x, r.y + y).and_then(|_| p.get(r.x + x, r.y + y)),
                };
                if let Some(c) = c {
                    out.px[(y * r.w + x) as usize] = c;
                }
            }
        }
        out
    }

    /// Image > Flip/Rotate on the selection: lifted first, its pixels (and mask) turned, its
    /// corner kept.
    pub fn turn(&mut self, p: &mut Picture, bg: u32, t: super::picture::Turn) {
        self.lift(p, bg, false);
        let src = self.pixels.take().unwrap();
        if let Some(m) = &self.mask {
            let (_, (nw, nh)) = t.place(src.w, src.h, 0, 0);
            let mut out = vec![false; (nw * nh) as usize];
            for y in 0..src.h {
                for x in 0..src.w {
                    let ((nx, ny), _) = t.place(src.w, src.h, x, y);
                    out[(ny * nw + nx) as usize] = m[(y * src.w + x) as usize];
                }
            }
            self.mask = Some(out);
        }
        let (_, (rw, rh)) = t.place(self.rect.w, self.rect.h, 0, 0);
        self.rect.w = rw;
        self.rect.h = rh;
        self.pixels = Some(src.turned(t));
    }

    /// Image > Invert Colors on the selection (lifted first).
    pub fn invert(&mut self, p: &mut Picture, bg: u32) {
        self.lift(p, bg, false);
        let src = self.pixels.take().unwrap();
        self.pixels = Some(src.inverted());
    }

    /// Clear Selection (Del): its place becomes the background color and it goes; returns the
    /// place that changed in the picture.
    pub fn clear(mut self, p: &mut Picture, bg: u32) -> (Picture, Rect) {
        if !self.lifted() {
            self.lift(p, bg, false);
        }
        (self.before, self.changed)
    }
}

/// The selection a free-form loop through `path` makes: its bounding box and the mask of the
/// pixels on the loop (closed by a straight line back to its start) or inside it (even-odd).
pub fn free_form(path: &[(i32, i32)]) -> Option<(Rect, Vec<bool>)> {
    if path.is_empty() {
        return None;
    }
    let mut pts: Vec<(i32, i32)> = Vec::new();
    for i in 0..path.len() {
        pts.extend(tools::line_points(path[i], path[(i + 1) % path.len()]));
    }
    pts.extend(tools::polygon_inside(path));
    let x0 = pts.iter().map(|p| p.0).min()?;
    let y0 = pts.iter().map(|p| p.1).min()?;
    let x1 = pts.iter().map(|p| p.0).max()?;
    let y1 = pts.iter().map(|p| p.1).max()?;
    let r = Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
    let mut mask = vec![false; (r.w * r.h) as usize];
    for (x, y) in pts {
        mask[((y - y0) * r.w + (x - x0)) as usize] = true;
    }
    Some((r, mask))
}

/// The rectangle dragged from `a` to `b` (picture pixels): it takes the start pixel and stops
/// before the end pixel, as the shapes' box does (PROVISIONAL for the selection: not measured).
pub fn between(a: (i32, i32), b: (i32, i32)) -> Rect {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// A handle's place on a rectangle: column and row 0, 1, 2 (left, middle, right; top, middle,
/// bottom); (1, 1) is no handle.
pub const HANDLES: [(i32, i32); 8] = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1), (0, 2), (1, 2), (2, 2)];

/// The rectangle `r` with handle `h` dragged to the picture's edge point (x, y): the edges that
/// handle holds follow, never past the opposite edge (at least one pixel).
pub fn stretched(r: Rect, h: (i32, i32), x: i32, y: i32) -> Rect {
    let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.right(), r.bottom());
    match h.0 {
        0 => x0 = x.min(x1 - 1),
        2 => x1 = x.max(x0 + 1),
        _ => {}
    }
    match h.1 {
        0 => y0 = y.min(y1 - 1),
        2 => y1 = y.max(y0 + 1),
        _ => {}
    }
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

pub fn intersect(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = (a.right().min(b.right()), a.bottom().min(b.bottom()));
    Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture() -> Picture {
        let mut p = Picture::new(10, 8, 0xFFFFFF);
        for x in 2..6 {
            p.set(x, 3, 0xFF0000);
        }
        p
    }

    #[test]
    fn lifting_leaves_the_background_color_and_a_drop_stamps_it_elsewhere() {
        let mut p = picture();
        let mut s = Selection::new(Rect::new(1, 2, 6, 3), None, &p).unwrap();
        s.lift(&mut p, 0x00FF00, false);
        assert_eq!(p.get(3, 3), Some(0xFF00_FF00), "the hole is the background color");
        s.rect.x += 2;
        s.rect.y += 3;
        s.stamp(&mut p, true, 0x00FF00);
        assert_eq!(p.get(5, 6), Some(0xFFFF_0000));
        assert_eq!(p.get(3, 3), Some(0xFF00_FF00));
        assert_eq!(s.before, picture());
    }

    #[test]
    fn ctrl_leaves_the_original_and_transparent_leaves_out_the_background() {
        let mut p = picture();
        let mut s = Selection::new(Rect::new(1, 2, 6, 3), None, &p).unwrap();
        s.lift(&mut p, 0xFFFFFF, true);
        assert_eq!(p, picture(), "a copy leaves the picture as it was");
        p.set(4, 5, 0x0000FF);
        s.rect.y += 2;
        s.stamp(&mut p, false, 0xFFFFFF);
        assert_eq!(p.get(4, 5), Some(0xFFFF_0000), "the red row lands on the blue pixel");
        p.set(1, 4, 0x0000FF);
        let mut t = Selection::new(Rect::new(1, 2, 6, 3), None, &picture()).unwrap();
        let mut q = picture();
        q.set(1, 6, 0x0000FF);
        t.lift(&mut q, 0xFFFFFF, true);
        t.rect.y += 4;
        t.stamp(&mut q, false, 0xFFFFFF);
        assert_eq!(q.get(1, 6), Some(0xFF00_00FF), "the white of a transparent selection is not drawn");
    }

    #[test]
    fn a_stretch_samples_the_nearest_pixel() {
        let mut p = Picture::new(4, 1, 0xFFFFFF);
        p.set(1, 0, 0x000000);
        let mut s = Selection::new(Rect::new(0, 0, 2, 1), None, &p).unwrap();
        s.lift(&mut p, 0xFFFFFF, false);
        s.rect = stretched(s.rect, (2, 1), 4, 0);
        assert_eq!(s.rect, Rect::new(0, 0, 4, 1));
        s.stamp(&mut p, true, 0xFFFFFF);
        let row: Vec<u32> = p.px.iter().map(|c| c & 0xFFFFFF).collect();
        assert_eq!(row, vec![0xFFFFFF, 0xFFFFFF, 0, 0]);
        assert_eq!(stretched(Rect::new(5, 5, 3, 3), (0, 0), 9, 9), Rect::new(7, 7, 1, 1), "never past the other edge");
    }

    #[test]
    fn a_free_form_loop_takes_only_its_inside() {
        let (r, mask) = free_form(&[(2, 2), (8, 2), (2, 8)]).unwrap();
        assert_eq!(r, Rect::new(2, 2, 7, 7));
        let at = |x: i32, y: i32| mask[((y - 2) * 7 + (x - 2)) as usize];
        assert!(at(3, 3) && at(2, 8) && at(8, 2));
        assert!(!at(8, 8) && !at(7, 7), "the far corner of the box is not in the loop");
        let mut p = Picture::new(10, 10, 0x000000);
        let mut s = Selection::new(r, Some(mask), &p).unwrap();
        s.lift(&mut p, 0xFFFFFF, false);
        assert_eq!(p.get(3, 3), Some(0xFFFF_FFFF));
        assert_eq!(p.get(8, 8), Some(0xFF00_0000), "outside the loop stays");
    }

    #[test]
    fn a_selection_is_cut_to_the_picture_and_clear_fills_it() {
        let mut p = picture();
        assert!(Selection::new(Rect::new(20, 20, 3, 3), None, &p).is_none());
        let s = Selection::new(Rect::new(-2, -2, 6, 6), None, &p).unwrap();
        assert_eq!(s.rect, Rect::new(0, 0, 4, 4));
        let (before, changed) = s.clear(&mut p, 0x0000FF);
        assert_eq!(before, picture());
        assert_eq!(changed, Rect::new(0, 0, 4, 4));
        assert_eq!(p.get(3, 3), Some(0xFF00_00FF));
        assert_eq!(p.get(4, 3), Some(0xFFFF_0000));
    }
}
