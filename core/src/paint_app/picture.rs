//! The picture Paint draws on: its pixels in a plain vector the tools write into (0xFFRRGGBB).

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Picture {
    /// A picture of `w` x `h` filled with `color`.
    pub fn new(w: i32, h: i32, color: u32) -> Picture {
        let (w, h) = (w.max(1), h.max(1));
        Picture { w, h, px: vec![color | 0xFF00_0000; (w * h) as usize] }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<u32> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| self.px[(y * self.w + x) as usize])
    }

    pub fn set(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = color | 0xFF00_0000;
        }
    }

    /// The picture made `w` x `h` from its top-left corner (a canvas handle dragged): what stays is
    /// kept, what is new is `fill` (the background color, as 98's).
    pub fn resized(&self, w: i32, h: i32, fill: u32) -> Picture {
        let mut out = Picture::new(w, h, fill);
        for y in 0..out.h.min(self.h) {
            let n = out.w.min(self.w) as usize;
            let (s, d) = ((y * self.w) as usize, (y * out.w) as usize);
            out.px[d..d + n].copy_from_slice(&self.px[s..s + n]);
        }
        out
    }
}

/// A flip or a turn (Image > Flip/Rotate: notes §6, dialog 112).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    FlipHorizontal,
    FlipVertical,
    /// Clockwise, by 90, 180 or 270 degrees.
    Rotate(i32),
}

impl Turn {
    /// Where pixel (x, y) of a `w` x `h` picture goes, and the new size.
    pub fn place(self, w: i32, h: i32, x: i32, y: i32) -> ((i32, i32), (i32, i32)) {
        match self {
            Turn::FlipHorizontal => ((w - 1 - x, y), (w, h)),
            Turn::FlipVertical => ((x, h - 1 - y), (w, h)),
            Turn::Rotate(180) => ((w - 1 - x, h - 1 - y), (w, h)),
            Turn::Rotate(270) => ((y, w - 1 - x), (h, w)),
            Turn::Rotate(_) => ((h - 1 - y, x), (h, w)),
        }
    }
}

impl Picture {
    /// The picture flipped or turned.
    pub fn turned(&self, t: Turn) -> Picture {
        let (_, (nw, nh)) = t.place(self.w, self.h, 0, 0);
        let mut out = Picture::new(nw, nh, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                let ((nx, ny), _) = t.place(self.w, self.h, x, y);
                out.px[(ny * nw + nx) as usize] = self.px[(y * self.w + x) as usize];
            }
        }
        out
    }

    /// Image > Invert Colors: every color's opposite.
    pub fn inverted(&self) -> Picture {
        Picture { w: self.w, h: self.h, px: self.px.iter().map(|&c| (c ^ 0xFF_FFFF) | 0xFF00_0000).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flips_and_turns_move_each_pixel_where_98_put_it() {
        let mut p = Picture::new(3, 2, 0xFFFFFF);
        p.set(0, 0, 0xFF0000);
        let r = p.turned(Turn::Rotate(90));
        assert_eq!((r.w, r.h), (2, 3));
        assert_eq!(r.get(1, 0), Some(0xFFFF_0000), "clockwise: the top-left goes to the top-right");
        assert_eq!(p.turned(Turn::Rotate(270)).get(0, 2), Some(0xFFFF_0000));
        assert_eq!(p.turned(Turn::Rotate(180)).get(2, 1), Some(0xFFFF_0000));
        assert_eq!(p.turned(Turn::FlipHorizontal).get(2, 0), Some(0xFFFF_0000));
        assert_eq!(p.turned(Turn::FlipVertical).get(0, 1), Some(0xFFFF_0000));
        assert_eq!(p.turned(Turn::Rotate(90)).turned(Turn::Rotate(270)), p);
        assert_eq!(p.inverted().get(0, 0), Some(0xFF00_FFFF));
    }

    #[test]
    fn a_resize_keeps_the_corner_and_fills_the_rest() {
        let mut p = Picture::new(3, 2, 0xFFFFFF);
        p.set(2, 1, 0x000000);
        let q = p.resized(4, 3, 0xFF0000);
        assert_eq!(q.get(2, 1), Some(0xFF00_0000));
        assert_eq!(q.get(3, 0), Some(0xFFFF_0000));
        assert_eq!(q.get(0, 2), Some(0xFFFF_0000));
        assert_eq!(p.resized(1, 1, 0).px, vec![0xFFFF_FFFF]);
    }
}
