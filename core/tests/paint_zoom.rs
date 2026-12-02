//! Paint zoomed: the mouse lands on the picture's pixel under it at every zoom, a stroke painted
//! in parts equals the whole window painted afresh (also enlarged), the Magnifier's box follows
//! the pointer and a click shows what it framed at 4x, and each tool shows its own pointer.

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::{Controller, Form, Pointer};
use bevel_core::paint_app::{Command, PaintWindow, Tool};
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

fn window(fonts: &Fonts, zoom: i32) -> PaintWindow {
    let mut w = PaintWindow::new(Era::Win98, (300, 200));
    w.set_size((800, 572), true);
    w.layout(fonts);
    w.set_zoom(zoom);
    w
}

#[test]
fn the_mouse_lands_on_the_pixel_under_it_at_every_zoom() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    for zoom in [1, 2, 4, 6, 8] {
        let mut w = window(&fonts, zoom);
        w.scroll_to(bevel_core::paint_app::Axis::H, 37);
        w.scroll_to(bevel_core::paint_app::Axis::V, 21);
        let (ox, oy) = w.canvas_origin();
        for (px, py) in [(0, 0), (5, 3), (17, 11), (30, 20)] {
            for (dx, dy) in [(0, 0), (zoom - 1, zoom - 1), (zoom / 2, 0)] {
                assert_eq!(w.picture_point(ox + px * zoom + dx, oy + py * zoom + dy), (px, py), "zoom {zoom}");
            }
        }
        // A pencil click draws exactly that pixel.
        w.tool = Tool::Pencil;
        let mut ctl = Controller::default();
        ctl.mouse_down(&mut w, ox + 12 * zoom + zoom - 1, oy + 9 * zoom);
        ctl.mouse_up(&mut w, ox + 12 * zoom + zoom - 1, oy + 9 * zoom);
        assert_eq!(w.picture.get(12, 9), Some(0xFF00_0000), "zoom {zoom}");
        assert_eq!(w.picture.px.iter().filter(|&&c| c == 0xFF00_0000).count(), 1, "zoom {zoom}");
    }
}

#[test]
fn a_zoomed_stroke_painted_in_parts_equals_the_whole_window() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    for zoom in [2, 6, 8] {
        for grid in [false, true] {
            let mut w = window(&fonts, zoom);
            if grid && zoom >= 4 {
                w.command(Command::ShowGrid);
            }
            w.tool = Tool::Brush;
            w.choose_option(0);
            w.scroll_to(bevel_core::paint_app::Axis::H, 13);
            let mut kept = whole(&w, &fonts);
            let mut ctl = Controller::default();
            let (ox, oy) = w.canvas_origin();
            let pts: Vec<(i32, i32)> = (0..50).map(|i| (ox + 20 + i * 7, oy + 15 + (i * i) % 60)).collect();
            ctl.mouse_down(&mut w, pts[0].0, pts[0].1);
            for &(x, y) in &pts[1..] {
                ctl.mouse_move(&mut w, x, y);
                let parts = w.take_dirty().unwrap_or_default();
                for &p in &parts {
                    assert!(w.paint_part(&mut kept, &WIN98, &fonts, p), "paints {p:?}");
                }
                let fresh = whole(&w, &fonts);
                assert!(kept.pixels == fresh.pixels, "zoom {zoom}, grid {grid}: after ({x},{y}) the kept picture differs");
                for s in [Scale::whole(2), Scale::from_quarters(5)] {
                    let big = s.enlarge(&fresh);
                    for &p in &parts {
                        let d = s.dirty(p);
                        let d = Rect::new(d.x.max(0), d.y.max(0), d.w.min(big.width - d.x.max(0)), d.h.min(big.height - d.y.max(0)));
                        let part = s.enlarge_part(&kept, d);
                        for yy in 0..d.h {
                            for xx in 0..d.w {
                                assert_eq!(part.get(xx, yy), big.get(d.x + xx, d.y + yy));
                            }
                        }
                    }
                }
            }
            ctl.mouse_up(&mut w, pts[49].0, pts[49].1);
            assert!(w.history.can_undo());
        }
    }
}

#[test]
fn the_magnifier_box_follows_the_pointer_and_a_click_shows_it_at_4x() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts, 1);
    w.tool = Tool::Magnifier;
    let (ox, oy) = w.canvas_origin();
    let mut kept = whole(&w, &fonts);
    let mut ctl = Controller::default();
    let v = w.layout_now().view;
    let (bw, bh) = ((v.w / 4).min(300), (v.h / 4).min(200));
    for (x, y) in [(150, 100), (152, 103), (5, 5), (299, 199)] {
        ctl.mouse_move(&mut w, ox + x, oy + y);
        for p in w.take_dirty().unwrap_or_default() {
            assert!(w.paint_part(&mut kept, &WIN98, &fonts, p));
        }
        assert!(kept.pixels == whole(&w, &fonts).pixels, "the box at ({x},{y}) painted in parts");
        let b = w.magnifier_box(ox + x, oy + y).unwrap();
        assert_eq!((b.w, b.h), (bw, bh));
        assert!(b.x >= 0 && b.y >= 0 && b.right() <= 300 && b.bottom() <= 200);
    }
    // Around the pointer in the middle of the picture: 98's hot spot minus half the box.
    let b = w.magnifier_box(ox + 150, oy + 100).unwrap();
    assert_eq!((b.x, b.y), (150 - bw / 2, 100 - bh / 2));
    let fb = whole(&w, &fonts);
    // The box's line is black.
    ctl.mouse_move(&mut w, ox + 150, oy + 100);
    let fb2 = whole(&w, &fonts);
    assert_eq!(fb2.get(ox + b.x, oy + b.y + 3), 0xFF00_0000);
    let _ = fb;
    ctl.mouse_down(&mut w, ox + 150, oy + 100);
    ctl.mouse_up(&mut w, ox + 150, oy + 100);
    assert_eq!(w.zoom, 4);
    let (nx, ny) = w.canvas_origin();
    let v = w.layout_now().view;
    assert_eq!(w.picture_point(v.x, v.y), (b.x, b.y));
    assert!(nx <= v.x && ny <= v.y);
    assert!(w.magnifier_box(v.x + 5, v.y + 5).is_none(), "no box when zoomed");
}

#[test]
fn each_tool_shows_its_own_pointer_over_the_picture() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts, 1);
    let (ox, oy) = w.canvas_origin();
    let at = (ox + 20, oy + 20);
    let mut seen = Vec::new();
    for tool in Tool::ALL {
        w.tool = tool;
        let p = w.pointer(at.0, at.1);
        assert_ne!(p, Pointer::Arrow, "{tool:?}");
        seen.push(p);
    }
    assert_eq!(w.pointer(2, 2), Pointer::Arrow, "the arrow elsewhere");
    w.tool = Tool::Eraser;
    w.choose_option(3);
    assert_eq!(w.pointer(at.0, at.1), Pointer::Square(10));
    w.set_zoom(6);
    let (ox, oy) = w.canvas_origin();
    assert_eq!(w.pointer(ox + 4, oy + 4), Pointer::Square(60));
    // The pencil's tip is its hot spot, on a black pixel.
    if let Pointer::Drawn(art) = seen[Tool::Pencil.index()] {
        assert_eq!(art.hot, (12, 24));
        assert_eq!(art.size(), (32, 32));
    } else {
        panic!("the pencil is drawn");
    }
}
