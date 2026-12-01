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
