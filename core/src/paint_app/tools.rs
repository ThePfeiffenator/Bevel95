//! What the drawing tools put on the picture, measured on Windows 98's Paint (notes §4).

use super::picture::Picture;
use crate::fb::Rect;

/// The pixels of a line from `a` to `b`, both ends drawn: the classic integer Bresenham with
/// the error starting at half the long side, a tie going to the later step (98's Pencil and its
/// width-1 Line, equal to Windows 11's LineTo plus the end pixel: notes §4.1).
pub fn line_points(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    let mut out = Vec::with_capacity((dx.max(dy) + 1) as usize);
    let (mut x, mut y) = a;
    if dx >= dy {
        let mut err = dx / 2;
        for _ in 0..=dx {
            out.push((x, y));
            err -= dy;
            if err < 0 {
                y += sy;
                err += dx;
            }
            x += sx;
        }
    } else {
        let mut err = dy / 2;
        for _ in 0..=dy {
            out.push((x, y));
            err -= dx;
            if err < 0 {
                x += sx;
                err += dy;
            }
            y += sy;
        }
    }
    out
}

/// A pen: the shape stamped at each point of a stroke, as offsets from the point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pen {
    pub dots: Vec<(i32, i32)>,
}

impl Pen {
    /// The Pencil's one pixel.
    pub fn pixel() -> Pen {
        Pen { dots: vec![(0, 0)] }
    }

    /// Brush shape `i` (0..12): its n x n box covers h - n/2 .. h - n/2 + n - 1 (notes §4.2).
    pub fn brush(i: usize) -> Pen {
        let n = super::BRUSH_SIZES[i];
        Pen { dots: super::brush_mask(i).into_iter().map(|(x, y)| (x - n / 2, y - n / 2)).collect() }
    }

    /// The rectangle (offsets) its dots cover.
    fn reach(&self) -> Rect {
        let x0 = self.dots.iter().map(|d| d.0).min().unwrap_or(0);
        let y0 = self.dots.iter().map(|d| d.1).min().unwrap_or(0);
        let x1 = self.dots.iter().map(|d| d.0).max().unwrap_or(0);
        let y1 = self.dots.iter().map(|d| d.1).max().unwrap_or(0);
        Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1)
    }

    /// Stamps the pen at every point of the line `a` to `b` in `color`; returns the rectangle of
    /// the picture it may have changed.
    pub fn stroke(&self, p: &mut Picture, a: (i32, i32), b: (i32, i32), color: u32) -> Rect {
        for (x, y) in line_points(a, b) {
            for &(dx, dy) in &self.dots {
                p.set(x + dx, y + dy, color);
            }
        }
        let r = self.reach();
        let (x0, y0) = (a.0.min(b.0) + r.x, a.1.min(b.1) + r.y);
        Rect::new(x0, y0, (a.0 - b.0).abs() + r.w, (a.1 - b.1).abs() + r.h)
    }
}

/// The pixels of a line `w` pixels wide from `a` to `b` (98's Line tool and the outlines of its
/// Polygon and Curve, widths 2 to 5): the line's band, `w` wide about its middle, with a round end
/// of diameter `w` at each point; a pixel is in when its centre is. The middle lies on the pixel's
/// centre for an odd width and on its top-left corner for an even one, so that the pen covers
/// h - w/2 .. h - w/2 + w - 1 as the brush does (notes §4.8). Width 1 is `line_points`.
pub fn wide_line_points(a: (i32, i32), b: (i32, i32), w: i32) -> Vec<(i32, i32)> {
    if w <= 1 {
        return line_points(a, b);
    }
    let off = if w % 2 == 1 { 0.5 } else { 0.0 };
    let (ax, ay) = (a.0 as f64 + off, a.1 as f64 + off);
    let (bx, by) = (b.0 as f64 + off, b.1 as f64 + off);
    let r = w as f64 / 2.0;
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let (x0, x1) = (a.0.min(b.0) - w, a.0.max(b.0) + w);
    let (y0, y1) = (a.1.min(b.1) - w, a.1.max(b.1) + w);
    let mut out = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let t = if len2 == 0.0 { 0.0 } else { (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0) };
            let (qx, qy) = (ax + t * dx - px, ay + t * dy - py);
            if qx * qx + qy * qy < r * r - 1e-9 {
                out.push((x, y));
            }
        }
    }
    out
}

/// The first quadrant of an ellipse by the midpoint algorithm (each column, then each row, takes
/// the pixel on the side of the midpoint the curve passes), in doubled coordinates (`a`, `b`: twice
/// the radii). 98's rule, found from its captured ellipses: whole radii, (w - 1)/2 and (h - 1)/2
/// rounded down, and the change from columns to rows made only when the next column would be past
/// the 45-degree point (so a radius 4 goes (2,3), (3,2), not through (3,3)). Returns pixel offsets
/// from the middle pixel.
fn quadrant(a: i64, b: i64) -> Vec<(i64, i64)> {
    let (x0, y0) = (a % 2, b % 2);
    let mut out = Vec::new();
    if a <= 1 || b <= 1 {
        for y in (y0..=b).step_by(2) {
            for x in (x0..=a).step_by(2) {
                out.push(((x - x0) / 2, (y - y0) / 2));
            }
        }
        return out;
    }
    let (a2, b2) = (a * a, b * b);
    let f = |x: i64, y: i64| x * x * b2 + y * y * a2 - a2 * b2;
    let (mut x, mut y) = (x0, b);
    out.push(((x - x0) / 2, (y - y0) / 2));
    // Region 1: while the next column is still where the slope is under 1, one pixel per column.
    while b2 * (x + 2) < a2 * y {
        x += 2;
        if f(x, y - 1) >= 0 {
            y -= 2;
        }
        out.push(((x - x0) / 2, (y - y0) / 2));
    }
    // Region 2: one pixel per row down to the middle row.
    while y > y0 {
        if f(x + 1, y - 2) <= 0 {
            x += 2;
        }
        y -= 2;
        out.push(((x - x0) / 2, (y - y0) / 2));
    }
    out
}
/// An ellipse's outline in a `w` x `h` box (98's Ellipse at width 1): the quadrant of radii
/// (w - 1)/2 and (h - 1)/2, mirrored, its halves one pixel apart in an even size.
pub fn ellipse_outline(w: i32, h: i32) -> Vec<(i32, i32)> {
    if w <= 0 || h <= 0 {
        return Vec::new();
    }
    let (left, top) = ((w - 1) / 2, (h - 1) / 2);
    let (right, bottom) = (left + (w - 1) % 2, top + (h - 1) % 2);
    let mut out = Vec::new();
    // Each point once, in the same order as before; a set instead of a search of the list (which
    // grew quadratic on a large ellipse: the review of 2026-12-01, finding 14).
    let mut seen = std::collections::HashSet::new();
    for (dx, dy) in quadrant(i64::from(2 * ((w - 1) / 2)), i64::from(2 * ((h - 1) / 2))) {
        let (dx, dy) = (dx as i32, dy as i32);
        for p in [(right + dx, bottom + dy), (left - dx, bottom + dy), (right + dx, top - dy), (left - dx, top - dy)] {
            if seen.insert(p) {
                out.push(p);
            }
        }
    }
    out
}

/// Which pixels of a `w` x `h` box an ellipse covers, outline and inside: on each row, from its
/// outline's leftmost pixel to its rightmost.
pub fn ellipse_inside(w: i32, h: i32) -> Vec<bool> {
    let mut m = vec![false; (w.max(0) * h.max(0)) as usize];
    let outline = ellipse_outline(w, h);
    for y in 0..h {
        let xs = outline.iter().filter(|p| p.1 == y).map(|p| p.0);
        let (lo, hi) = xs.fold((i32::MAX, i32::MIN), |(a, b), x| (a.min(x), b.max(x)));
        for x in lo.max(0)..=hi.min(w - 1) {
            m[(y * w + x) as usize] = true;
        }
    }
    m
}
/// An ellipse's pixels in its `w` x `h` box (98's Ellipse): 1 for the outline, `width` pixels
/// deep, 2 for the inside.
pub fn ellipse_mask(w: i32, h: i32, width: i32) -> Vec<u8> {
    let outer = ellipse_inside(w, h);
    if width <= 1 {
        let mut m: Vec<u8> = outer.iter().map(|&o| if o { 2 } else { 0 }).collect();
        for (x, y) in ellipse_outline(w, h) {
            m[(y * w + x) as usize] = 1;
        }
        return m;
    }
    let (iw, ih) = (w - 2 * width, h - 2 * width);
    let inner = if iw > 0 && ih > 0 { ellipse_inside(iw, ih) } else { Vec::new() };
    let at = |x: i32, y: i32| {
        let (ix, iy) = (x - width, y - width);
        ix >= 0 && iy >= 0 && ix < iw && iy < ih && inner[(iy * iw + ix) as usize]
    };
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| match (outer[(y * w + x) as usize], at(x, y)) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        })
        .collect()
}

/// A rounded rectangle's pixels in its `w` x `h` box (98's: Windows' RoundRect with a 16 x 16
/// corner ellipse, equal to the ellipse up to 15 x 15: notes §4.11): 1 outline, 2 inside. The
/// corners are the corner ellipse's quarters (`ellipse_outline`), joined by straight edges.
pub fn roundrect_mask(w: i32, h: i32, width: i32) -> Vec<u8> {
    let outer = roundrect_inside(w, h);
    if width <= 1 {
        let mut m: Vec<u8> = outer.iter().map(|&o| if o { 2 } else { 0 }).collect();
        for (x, y) in roundrect_outline(w, h) {
            m[(y * w + x) as usize] = 1;
        }
        return m;
    }
    let (iw, ih) = (w - 2 * width, h - 2 * width);
    let inner = if iw > 0 && ih > 0 { roundrect_inside(iw, ih) } else { Vec::new() };
    outer
        .iter()
        .enumerate()
        .map(|(i, &o)| {
            let (x, y) = (i as i32 % w - width, i as i32 / w - width);
            let inside = x >= 0 && y >= 0 && x < iw && y < ih && inner[(y * iw + x) as usize];
            match (o, inside) {
                (false, _) => 0,
                (true, false) => 1,
                (true, true) => 2,
            }
        })
        .collect()
}

fn roundrect_outline(w: i32, h: i32) -> Vec<(i32, i32)> {
    let (cw, ch) = (w.min(16), h.min(16));
    let (l, t) = ((cw - 1) / 2, (ch - 1) / 2);
    let mut out: Vec<(i32, i32)> = ellipse_outline(cw, ch)
        .into_iter()
        .map(|(x, y)| (if x > l { x + w - cw } else { x }, if y > t { y + h - ch } else { y }))
        .collect();
    for x in l..=l + w - cw + (cw - 1) % 2 {
        out.extend([(x, 0), (x, h - 1)]);
    }
    for y in t..=t + h - ch + (ch - 1) % 2 {
        out.extend([(0, y), (w - 1, y)]);
    }
    out
}

fn roundrect_inside(w: i32, h: i32) -> Vec<bool> {
    spans(w, h, &roundrect_outline(w, h))
}

/// Each row filled from its outline's leftmost pixel to its rightmost.
fn spans(w: i32, h: i32, outline: &[(i32, i32)]) -> Vec<bool> {
    let mut m = vec![false; (w.max(0) * h.max(0)) as usize];
    for y in 0..h {
        let (lo, hi) = outline.iter().filter(|p| p.1 == y).fold((i32::MAX, i32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
        for x in lo.max(0)..=hi.min(w - 1) {
            m[(y * w + x) as usize] = true;
        }
    }
    m
}

/// A rectangle's pixels in its `w` x `h` box (equal to Windows' Rectangle: notes §4.11): the
/// outline `width` deep inside the box, 1; the rest 2.
pub fn rectangle_mask(w: i32, h: i32, width: i32) -> Vec<u8> {
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| if x < width || y < width || x >= w - width || y >= h - width { 1 } else { 2 })
        .collect()
}

/// The shapes with a fill style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Rectangle,
    Ellipse,
    RoundRect,
}

/// Draws a shape whose box runs from `a` to `b` (the start pixel in, the end pixel out: notes
/// §4.11) with an outline `width` deep and fill style `style` (0 outline in `line`, 1 outline in
/// `line` and inside in `inside`, 2 all in `line`); returns the rectangle it covers.
#[allow(clippy::too_many_arguments)]
pub fn draw_shape(p: &mut Picture, shape: Shape, a: (i32, i32), b: (i32, i32), width: i32, style: usize, line: u32, inside: u32) -> Rect {
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (w, h) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
    if w == 0 || h == 0 {
        return Rect::new(x0, y0, 0, 0);
    }
    let m = match shape {
        Shape::Rectangle => rectangle_mask(w, h, width),
        Shape::Ellipse => ellipse_mask(w, h, width),
        Shape::RoundRect => roundrect_mask(w, h, width),
    };
    for (i, &k) in m.iter().enumerate() {
        let color = match (style, k) {
            (_, 0) | (0, 2) => continue,
            (1, 2) => inside,
            _ => line,
        };
        p.set(x0 + i as i32 % w, y0 + i as i32 / w, color);
    }
    Rect::new(x0, y0, w, h)
}

/// Fills the area of `at`'s color around it with `color`, through edges only (4-connected: a
/// diagonal staircase holds it, as 98's did: notes §4.4); returns the rectangle it changed.
pub fn flood_fill(p: &mut Picture, at: (i32, i32), color: u32) -> Rect {
    let color = color | 0xFF00_0000;
    let Some(old) = p.get(at.0, at.1) else { return Rect::new(0, 0, 0, 0) };
    if old == color {
        return Rect::new(at.0, at.1, 0, 0);
    }
    let (mut x0, mut y0, mut x1, mut y1) = (at.0, at.1, at.0, at.1);
    let mut todo = vec![at];
    while let Some((x, y)) = todo.pop() {
        if p.get(x, y) != Some(old) {
            continue;
        }
        // The run on this row, then the rows above and below it.
        let (mut l, mut r) = (x, x);
        while p.get(l - 1, y) == Some(old) {
            l -= 1;
        }
        while p.get(r + 1, y) == Some(old) {
            r += 1;
        }
        for xx in l..=r {
            p.set(xx, y, color);
            for yy in [y - 1, y + 1] {
                if p.get(xx, yy) == Some(old) {
                    todo.push((xx, yy));
                }
            }
        }
        (x0, x1, y0, y1) = (x0.min(l), x1.max(r), y0.min(y), y1.max(y));
    }
    Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1)
}

impl Pen {
    /// The Eraser's square of size `n` (4, 6, 8, 10), placed as the brush's (notes §4.3).
    pub fn square(n: i32) -> Pen {
        Pen { dots: (0..n).flat_map(|y| (0..n).map(move |x| (x - n / 2, y - n / 2))).collect() }
    }

    /// The Color Eraser: along the line, only pixels of `from` become `to`.
    pub fn replace(&self, p: &mut Picture, a: (i32, i32), b: (i32, i32), from: u32, to: u32) -> Rect {
        let from = from | 0xFF00_0000;
        for (x, y) in line_points(a, b) {
            for &(dx, dy) in &self.dots {
                if p.get(x + dx, y + dy) == Some(from) {
                    p.set(x + dx, y + dy, to);
                }
            }
        }
        let r = self.reach();
        Rect::new(a.0.min(b.0) + r.x, a.1.min(b.1) + r.y, (a.0 - b.0).abs() + r.w, (a.1 - b.1).abs() + r.h)
    }
}

/// The Airbrush's three sizes (notes §4.7: discs of about 9, 17 and 23 pixels), the dots of a
/// click, and the dots each tick (`SPRAY_TICK_MS`) or mouse sample adds. 98's own random pattern
/// and tick rate cannot be known: these give its measured look (held still for a second: about
/// 31, 52 and 65 distinct pixels; PROVISIONAL).
pub const SPRAY_SIZES: [i32; 3] = [9, 17, 23];
pub const SPRAY_CLICK: [u32; 3] = [10, 10, 20];
pub const SPRAY_EACH: [u32; 3] = [3, 5, 5];
pub const SPRAY_TICK_MS: u32 = 100;

/// The next of a small random sequence (xorshift: the dots need only look random).
pub fn next_random(state: &mut u32) -> u32 {
    let mut x = (*state).max(1);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

/// `count` random dots of `color` inside the disc of diameter `d` around `at`. Returns the
/// rectangle that may have changed.
pub fn spray(p: &mut Picture, at: (i32, i32), d: i32, count: u32, color: u32, state: &mut u32) -> Rect {
    let r = (d - 1) / 2;
    let mut n = 0;
    while n < count {
        let dx = (next_random(state) % (2 * r as u32 + 1)) as i32 - r;
        let dy = (next_random(state) % (2 * r as u32 + 1)) as i32 - r;
        if dx * dx + dy * dy <= r * r + r {
            p.set(at.0 + dx, at.1 + dy, color);
            n += 1;
        }
    }
    Rect::new(at.0 - r, at.1 - r, 2 * r + 1, 2 * r + 1)
}

/// The pixels inside a closed polygon (`pts` its corners): a pixel is in when its centre is, by
/// the even-odd rule (a crossing loop leaves holes, as GDI's ALTERNATE fill). PROVISIONAL: 98's
/// own fill of the polygon's edge pixels is not measured; the outline is drawn over it.
pub fn polygon_inside(pts: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    if pts.len() < 3 {
        return out;
    }
    let y0 = pts.iter().map(|p| p.1).min().unwrap_or(0);
    let y1 = pts.iter().map(|p| p.1).max().unwrap_or(0);
    for y in y0..=y1 {
        let cy = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (ay, by) = (a.1 as f64 + 0.5, b.1 as f64 + 0.5);
            if (ay <= cy) != (by <= cy) {
                let t = (cy - ay) / (by - ay);
                xs.push(a.0 as f64 + 0.5 + t * (b.0 - a.0) as f64);
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in xs.chunks(2) {
            if let [l, r] = pair {
                let (from, to) = ((l - 0.5).ceil() as i32, (r - 0.5).floor() as i32);
                out.extend((from..=to).map(|x| (x, y)));
            }
        }
    }
    out
}

/// A cubic Bezier from `a` to `b` bent towards `c1` and `c2`, flattened into points to join with
/// straight lines (one point every two pixels or so of its control polygon). PROVISIONAL: 98
/// flattened slightly differently (12 of 100 pixels one row off against Windows 11's PolyBezier).
pub fn bezier_points(a: (i32, i32), c1: (i32, i32), c2: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let d = |p: (i32, i32), q: (i32, i32)| (p.0 - q.0).abs() + (p.1 - q.1).abs();
    let steps = ((d(a, c1) + d(c1, c2) + d(c2, b)) / 2).clamp(1, 1000);
    let f = |p: (i32, i32)| (p.0 as f64, p.1 as f64);
    let (p0, p1, p2, p3) = (f(a), f(c1), f(c2), f(b));
    let mut out: Vec<(i32, i32)> = Vec::new();
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let u = 1.0 - t;
        let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        let x = w0 * p0.0 + w1 * p1.0 + w2 * p2.0 + w3 * p3.0;
        let y = w0 * p0.1 + w1 * p1.1 + w2 * p2.1 + w3 * p3.1;
        let p = (x.round() as i32, y.round() as i32);
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    out
}

/// The smallest rectangle holding both.
pub fn union(a: Rect, b: Rect) -> Rect {
    if a.w <= 0 || a.h <= 0 {
        return b;
    }
    if b.w <= 0 || b.h <= 0 {
        return a;
    }
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    Rect::new(x0, y0, a.right().max(b.right()) - x0, a.bottom().max(b.bottom()) - y0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pencils_line_is_98s_bresenham() {
        // (40, 0): 41 pixels, both ends.
        assert_eq!(line_points((0, 0), (40, 0)).len(), 41);
        // One pixel per step of the long side, from end to end. (The runs notes §4.1 quotes for a
        // 74 x 22 jump, 2,3,3,3,3,3,4,3, are of the pencil's samples after the mouse's
        // acceleration, not of one line: the tie rule is proven against the captured lines with
        // the Line tool, step 3.)
        let pts = line_points((0, 0), (74, 22));
        assert_eq!(pts.len(), 75);
        assert_eq!(*pts.last().unwrap(), (74, 22));
        assert!(pts.windows(2).all(|w| w[1].0 == w[0].0 + 1 && (0..=1).contains(&(w[1].1 - w[0].1))));
    }

    #[test]
    fn fill_stays_inside_a_diagonal_staircase_and_erasers_follow_98s_rules() {
        let mut p = Picture::new(6, 6, 0xFFFFFF);
        for i in 0..6 {
            p.set(i, 5 - i, 0x000000);
        }
        let r = flood_fill(&mut p, (0, 0), 0x00FF00);
        assert_eq!(r, Rect::new(0, 0, 5, 5));
        assert_eq!(p.get(5, 5), Some(0xFFFF_FFFF), "the far side of the staircase stays");
        // The Color Eraser turns only the foreground color into the background color.
        let mut q = Picture::new(10, 10, 0xFFFFFF);
        q.set(5, 5, 0x000000);
        q.set(4, 5, 0x0000FF);
        Pen::square(4).replace(&mut q, (5, 5), (5, 5), 0x000000, 0xFF0000);
        assert_eq!((q.get(5, 5), q.get(4, 5), q.get(6, 5)), (Some(0xFFFF_0000), Some(0xFF00_00FF), Some(0xFFFF_FFFF)));
        assert_eq!(Pen::square(10).dots.len(), 100);
    }

    #[test]
    fn a_shapes_box_holds_the_start_pixel_and_leaves_out_the_end_pixel() {
        let mut p = Picture::new(10, 10, 0xFFFFFF);
        assert_eq!(draw_shape(&mut p, Shape::Rectangle, (1, 1), (3, 3), 1, 0, 0, 0), Rect::new(1, 1, 2, 2));
        assert_eq!(p.px.iter().filter(|&&c| c == 0xFF00_0000).count(), 4);
        assert_eq!(draw_shape(&mut p, Shape::Ellipse, (5, 5), (6, 6), 1, 0, 0, 0).w, 1);
        assert_eq!(draw_shape(&mut p, Shape::Ellipse, (5, 5), (5, 8), 1, 0, 0, 0).w, 0, "a drag of no width draws nothing");
        // Fill style 2: the outline in the line's color, the inside in the other.
        let mut q = Picture::new(10, 10, 0xFFFFFF);
        draw_shape(&mut q, Shape::Rectangle, (0, 0), (5, 5), 1, 1, 0x000000, 0xFF0000);
        assert_eq!((q.get(0, 0), q.get(2, 2)), (Some(0xFF00_0000), Some(0xFFFF_0000)));
        // 98's ellipses: 7 x 7 has 16 pixels, 31 x 31 has 84 (the captured counts).
        assert_eq!(ellipse_outline(7, 7).len(), 16);
        assert_eq!(ellipse_outline(31, 31).len(), 84);
        assert_eq!(ellipse_outline(10, 10).len(), 24);
    }

    #[test]
    fn a_brush_stamp_covers_its_place_around_the_point() {
        let mut p = Picture::new(20, 20, 0xFFFFFF);
        let r = Pen::brush(3).stroke(&mut p, (10, 10), (10, 10), 0);
        // Square 8: 10 - 4 .. 10 + 3.
        assert_eq!(r, Rect::new(6, 6, 8, 8));
        assert_eq!(p.px.iter().filter(|&&c| c == 0xFF00_0000).count(), 64);
        assert_eq!(p.get(6, 6), Some(0xFF00_0000));
        assert_eq!(p.get(14, 14), Some(0xFFFF_FFFF));
    }
}
