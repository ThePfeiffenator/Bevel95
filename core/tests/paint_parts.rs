//! Paint's partial repaints (decisions.md, "Paint", step 2): a brush stroke paints, enlarges and
//! copies only the parts it changed, and those parts join the rest exactly as a whole painting
//! would have drawn them, at every size (whole and quarter). With BEVEL95_TIMED=1 it also prints
//! the time per mouse move of a long stroke on a large canvas, whole against parts.

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::{Controller, Form};
use bevel_core::paint_app::{PaintWindow, Tool};
use bevel_core::scale::Scale;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, WIN98};

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("MS Sans Serif", 11, false).unwrap(), bevel_core::text::stored("MS Sans Serif", 11, true).unwrap())
}

fn whole(w: &PaintWindow, fonts: &Fonts) -> Framebuffer {
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    w.paint(&mut fb, &WIN98, fonts);
    fb
}

/// A maximized window `size` big with the Brush (round 7) and a 1200 x 640 picture.
fn window(size: (i32, i32), fonts: &Fonts) -> PaintWindow {
    let mut w = PaintWindow::new(Era::Win98, (1200, 640));
    w.set_size(size, true);
    w.tool = Tool::Brush;
    w.choose_option(0);
    w.layout(fonts);
    w
}

/// The points of a long zigzag stroke over the canvas, one 1x pixel per mouse move.
fn path() -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for k in 0..6 {
        for i in 0..150 {
            v.push((80 + i * 5, 80 + if k % 2 == 0 { i * 3 } else { 450 - i * 3 } + k));
        }
    }
    v
}

#[test]
fn a_stroke_painted_in_parts_equals_the_whole_window_at_every_size() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    for q in [4, 5, 6, 7, 8, 12] {
        let s = Scale::from_quarters(q);
        let mut w = window((800, 572), &fonts);
        let mut kept = whole(&w, &fonts);
        let mut ctl = Controller::default();
        let pts = path();
        ctl.mouse_down(&mut w, pts[0].0, pts[0].1);
        let mut parts_seen = 0;
        for &(x, y) in &pts[1..60] {
            assert!(ctl.mouse_move(&mut w, x, y));
            let parts = w.take_dirty().expect("a stroke names its parts");
            for &p in &parts {
                assert!(w.paint_part(&mut kept, &WIN98, &fonts, p), "paints {p:?}");
                parts_seen += 1;
            }
            let fresh = whole(&w, &fonts);
            assert!(kept.pixels == fresh.pixels, "size {}: after the move to ({x},{y}) the kept picture differs", s.label());
            // Enlarged, each part equals the same part of the whole enlarged picture.
            if (x + y) % 9 == 0 {
                let big = s.enlarge(&fresh);
                for &p in &parts {
                    let d = s.dirty(p);
                    let d = Rect::new(d.x.max(0), d.y.max(0), d.w.min(big.width - d.x.max(0)), d.h.min(big.height - d.y.max(0)));
                    let part = s.enlarge_part(&kept, d);
                    for yy in 0..d.h {
                        for xx in 0..d.w {
                            assert_eq!(part.get(xx, yy), big.get(d.x + xx, d.y + yy), "size {}: screen ({},{})", s.label(), d.x + xx, d.y + yy);
                        }
                    }
                }
            }
        }
        assert!(parts_seen > 0);
        ctl.mouse_up(&mut w, pts[60].0, pts[60].1);
        assert!(w.history.can_undo());
    }
}

#[test]
fn the_mouse_lands_on_the_pixel_under_it() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let w = window((800, 572), &fonts);
    let (ox, oy) = w.canvas_origin();
    assert_eq!(w.picture_point(ox, oy), (0, 0));
    assert_eq!(w.picture_point(ox + 17, oy + 3), (17, 3));
    assert_eq!(w.picture_point(ox - 1, oy - 1), (-1, -1));
}

#[test]
fn time_per_mouse_move() {
    if std::env::var("BEVEL95_TIMED").is_err() {
        return;
    }
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    // A 4K screen at sizes 2 and 3: the maximized window 1920 x 1050 and 1280 x 700 at 1x.
    for (q, size) in [(8, (1920, 1050)), (12, (1280, 700))] {
        let s = Scale::from_quarters(q);
        let pts = path();
        // Before: every move paints the whole window, enlarges it whole (what is copied is all).
        let mut w = window(size, &fonts);
        let mut ctl = Controller::default();
        ctl.mouse_down(&mut w, pts[0].0, pts[0].1);
        let t = std::time::Instant::now();
        let mut copied = 0usize;
        for &(x, y) in &pts[1..] {
            ctl.mouse_move(&mut w, x, y);
            let _ = w.take_dirty();
            let big = s.enlarge(&whole(&w, &fonts));
            copied += big.pixels.len();
        }
        let before = t.elapsed().as_secs_f64() * 1000.0 / (pts.len() - 1) as f64;
        let before_px = copied / (pts.len() - 1);
        // After: only the parts, into the kept picture, enlarged alone.
        let mut w = window(size, &fonts);
        let mut kept = whole(&w, &fonts);
        let mut ctl = Controller::default();
        ctl.mouse_down(&mut w, pts[0].0, pts[0].1);
        let t = std::time::Instant::now();
        let mut copied = 0usize;
        for &(x, y) in &pts[1..] {
            ctl.mouse_move(&mut w, x, y);
            for p in w.take_dirty().unwrap_or_default() {
                w.paint_part(&mut kept, &WIN98, &fonts, p);
                let part = s.enlarge_part(&kept, s.dirty(p));
                copied += part.pixels.len();
            }
        }
        let after = t.elapsed().as_secs_f64() * 1000.0 / (pts.len() - 1) as f64;
        let after_px = copied / (pts.len() - 1);
        println!(
            "size {} ({}x{} at 1x): whole {before:.2} ms and {before_px} screen pixels per move; parts {after:.3} ms and {after_px} screen pixels per move",
            s.label(),
            size.0,
            size.1
        );
    }
}

#[test]
fn lines_and_shapes_follow_the_mouse_and_the_other_button_cancels_them() {
    use bevel_core::kit::Button;
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window((800, 572), &fonts);
    let blank = w.picture.clone();
    let (ox, oy) = w.canvas_origin();
    let mut ctl = Controller::default();
    // A rectangle dragged out and let go: one Undo step; Undo gives the blank picture back.
    w.tool = Tool::Rectangle;
    ctl.mouse_down(&mut w, ox + 10, oy + 10);
    ctl.mouse_move(&mut w, ox + 40, oy + 30);
    ctl.mouse_move(&mut w, ox + 20, oy + 20);
    ctl.mouse_up(&mut w, ox + 20, oy + 20);
    let drawn = w.picture.px.iter().filter(|&&c| c == 0xFF00_0000).count();
    assert_eq!(drawn, 4 * 10 - 4, "only the last box, 10 x 10, stays");
    assert!(w.command(bevel_core::paint_app::Command::Undo));
    assert!(w.picture == blank);
    // A line with the right button pressed during it: nothing stays, nothing to undo.
    w.tool = Tool::Line;
    ctl.mouse_down(&mut w, ox + 5, oy + 5);
    ctl.mouse_move(&mut w, ox + 50, oy + 9);
    ctl.button(&mut w, Button::Right, true, ox + 50, oy + 9);
    ctl.button(&mut w, Button::Right, false, ox + 50, oy + 9);
    ctl.mouse_up(&mut w, ox + 50, oy + 9);
    assert!(w.picture == blank);
    assert!(!w.history.can_undo());
    // Fill with the right button: the background color.
    w.tool = Tool::Fill;
    w.bg = 0x00FF00;
    ctl.button(&mut w, Button::Right, true, ox + 3, oy + 3);
    ctl.button(&mut w, Button::Right, false, ox + 3, oy + 3);
    assert!(w.picture.px.iter().all(|&c| c == 0xFF00_FF00));
}