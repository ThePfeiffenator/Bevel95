//! Undo and Repeat. Windows 98's Paint kept three steps (measured: notes §5); the owner asked for
//! many more ("I would allow way more than 3 if it's just a parameter. I probably didn't appreciate
//! only 3 as a kid.", 2026-12-01): a deliberate departure (decisions.md, "Paint"). The depth is one
//! number (`DEPTH`, 50; `paint_undo = n` in paint.txt sets it by hand, 3 for the original's), and
//! the steps together never keep more than `BUDGET` bytes: each keeps only the rectangle that
//! changed, before and after, and beyond either bound the oldest steps go first. Repeat (F4) redoes
//! as many steps as were undone; a new action after an Undo forgets the undone steps, as 98's did.

use super::picture::Picture;
use crate::fb::Rect;

/// How many steps Undo goes back by default.
pub const DEPTH: usize = 50;
/// The most memory all the kept steps may take together (256 MB).
pub const BUDGET: usize = 256 << 20;

/// A part of a picture: the picture's size then, a rectangle of it and that rectangle's pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Region {
    size: (i32, i32),
    rect: Rect,
    px: Vec<u32>,
}

impl Region {
    fn cut(p: &Picture, r: Rect) -> Region {
        let mut px = Vec::with_capacity((r.w * r.h).max(0) as usize);
        for y in r.y..r.bottom() {
            let s = (y * p.w + r.x) as usize;
            px.extend_from_slice(&p.px[s..s + r.w as usize]);
        }
        Region { size: (p.w, p.h), rect: r, px }
    }

    /// Puts it back: the picture takes its size first (a change of size keeps the whole picture).
    fn lay(&self, p: &mut Picture) {
        if (p.w, p.h) != self.size {
            *p = Picture::new(self.size.0, self.size.1, 0xFFFFFF);
        }
        let r = self.rect;
        for (i, y) in (r.y..r.bottom()).enumerate() {
            let d = (y * p.w + r.x) as usize;
            p.px[d..d + r.w as usize].copy_from_slice(&self.px[i * r.w as usize..(i + 1) * r.w as usize]);
        }
    }

    fn bytes(&self) -> usize {
        self.px.len() * 4 + size_of::<Region>()
    }
}

#[derive(Clone, Debug)]
struct Step {
    before: Region,
    after: Region,
}

impl Step {
    fn bytes(&self) -> usize {
        self.before.bytes() + self.after.bytes()
    }
}

/// The steps that can be undone and redone.
#[derive(Clone, Debug)]
pub struct History {
    done: Vec<Step>,
    undone: Vec<Step>,
    depth: usize,
    budget: usize,
    /// Counts every recorded, undone and redone step: the picture is unchanged since a save while
    /// it equals the count taken then (`changes`).
    changes: u64,
}

impl Default for History {
    fn default() -> History {
        History::new(DEPTH, BUDGET)
    }
}

/// The rectangle `r` kept inside a picture of `w` x `h`.
fn inside(r: Rect, w: i32, h: i32) -> Rect {
    let (x0, y0) = (r.x.max(0), r.y.max(0));
    let (x1, y1) = (r.right().min(w), r.bottom().min(h));
    Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

impl History {
    pub fn new(depth: usize, budget: usize) -> History {
        History { done: Vec::new(), undone: Vec::new(), depth: depth.max(1), budget, changes: 0 }
    }

    /// The count of changes so far (every record, Undo and Repeat adds one; never goes back).
    pub fn changes(&self) -> u64 {
        self.changes
    }

    pub fn set_depth(&mut self, depth: usize) {
        self.depth = depth.max(1);
        self.trim();
    }

    /// Records one action: the picture was `before` and is now `after`, changed only inside
    /// `changed` (when the size changed, the whole pictures are kept). The undone steps go.
    pub fn record(&mut self, before: &Picture, after: &Picture, changed: Rect) {
        let step = if (before.w, before.h) == (after.w, after.h) {
            let r = inside(changed, after.w, after.h);
            if r.w == 0 || r.h == 0 {
                return;
            }
            Step { before: Region::cut(before, r), after: Region::cut(after, r) }
        } else {
            Step {
                before: Region::cut(before, Rect::new(0, 0, before.w, before.h)),
                after: Region::cut(after, Rect::new(0, 0, after.w, after.h)),
            }
        };
        self.undone.clear();
        self.done.push(step);
        self.changes += 1;
        self.trim();
    }

    /// Drops the oldest steps beyond the depth or the memory budget (the newest always stays).
    fn trim(&mut self) {
        let mut used: usize = self.done.iter().chain(&self.undone).map(Step::bytes).sum();
        while self.done.len() > 1 && (self.done.len() > self.depth || used > self.budget) {
            used -= self.done.remove(0).bytes();
        }
        while used > self.budget && !self.undone.is_empty() {
            used -= self.undone.remove(0).bytes();
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Takes the last step back; true if there was one.
    pub fn undo(&mut self, p: &mut Picture) -> bool {
        let Some(step) = self.done.pop() else { return false };
        step.before.lay(p);
        self.undone.push(step);
        self.changes += 1;
        true
    }

    /// Repeat: does the last undone step again; true if there was one.
    pub fn redo(&mut self, p: &mut Picture) -> bool {
        let Some(step) = self.undone.pop() else { return false };
        step.after.lay(p);
        self.done.push(step);
        self.changes += 1;
        true
    }

    /// Forgets everything (a new or opened picture).
    pub fn clear(&mut self) {
        self.done.clear();
        self.undone.clear();
    }

    /// How many steps can be undone now.
    pub fn len(&self) -> usize {
        self.done.len()
    }

    pub fn is_empty(&self) -> bool {
        self.done.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws a dot at step `i` and records it.
    fn stroke(h: &mut History, p: &mut Picture, i: i32) {
        let before = p.clone();
        p.set(i % p.w, i / p.w, 0x00_0000 + i as u32);
        h.record(&before, p, Rect::new(i % p.w, i / p.w, 1, 1));
    }

    #[test]
    fn fifty_steps_back_and_forward_give_the_same_pictures() {
        let mut h = History::default();
        let mut p = Picture::new(20, 10, 0xFFFFFF);
        let mut seen = vec![p.clone()];
        for i in 0..50 {
            stroke(&mut h, &mut p, i);
            seen.push(p.clone());
        }
        for k in (0..50).rev() {
            assert!(h.undo(&mut p));
            assert_eq!(p, seen[k]);
        }
        assert!(!h.undo(&mut p));
        for k in 1..=50 {
            assert!(h.redo(&mut p));
            assert_eq!(p, seen[k]);
        }
        assert!(!h.redo(&mut p));
    }

    #[test]
    fn the_depth_and_the_budget_drop_the_oldest_first() {
        let mut h = History::new(3, BUDGET);
        let mut p = Picture::new(10, 10, 0xFFFFFF);
        for i in 0..5 {
            stroke(&mut h, &mut p, i);
        }
        assert_eq!(h.len(), 3);
        for _ in 0..3 {
            h.undo(&mut p);
        }
        // The two oldest dots stay: their steps were dropped.
        assert_eq!(p.get(1, 0), Some(0xFF00_0001));
        assert_eq!(p.get(2, 0), Some(0xFFFF_FFFF));
        // A budget of two whole-picture steps keeps the newest two.
        let one = Step { before: Region::cut(&p, Rect::new(0, 0, 10, 10)), after: Region::cut(&p, Rect::new(0, 0, 10, 10)) }.bytes();
        let mut h = History::new(DEPTH, 2 * one);
        for _ in 0..4 {
            let before = p.clone();
            p.px.iter_mut().for_each(|c| *c ^= 0xFFFFFF);
            h.record(&before, &p, Rect::new(0, 0, 10, 10));
        }
        assert_eq!(h.len(), 2);
    }

    #[test]
    fn a_new_action_after_undo_forgets_the_undone_steps_and_sizes_come_back() {
        let mut h = History::default();
        let mut p = Picture::new(4, 4, 0xFFFFFF);
        stroke(&mut h, &mut p, 0);
        stroke(&mut h, &mut p, 1);
        h.undo(&mut p);
        assert!(h.can_redo());
        stroke(&mut h, &mut p, 2);
        assert!(!h.can_redo());
        let before = p.clone();
        p = p.resized(6, 2, 0xFF0000);
        h.record(&before, &p, Rect::new(0, 0, 6, 2));
        h.undo(&mut p);
        assert_eq!(p, before);
        h.redo(&mut p);
        assert_eq!((p.w, p.h), (6, 2));
    }
}
