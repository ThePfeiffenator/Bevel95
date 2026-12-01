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

#[cfg(test)]
mod tests {
    use super::*;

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
