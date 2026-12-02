//! Paint's two Select tools through the window, rule by rule (plan.md section 6): the dashed
//! rectangle, lifting and dropping, moving, Ctrl's copy, opaque and transparent, Select All, Clear
//! Selection, Esc, Undo while it floats, Cut/Copy/Paste inside Paint, the free-form loop, the
//! handles' stretch; and the partial repaint while a selection moves.

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::{Controller, Form, Key, Mods};
use bevel_core::paint_app::picture::Picture;
use bevel_core::paint_app::{Command, PaintWindow, Tool};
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

/// A window with a 60 x 40 white picture, a red block at (10..20, 10..15) and the Select tool.
fn window(fonts: &Fonts) -> PaintWindow {
    let mut w = PaintWindow::new(Era::Win98, (60, 40));
    w.set_size((500, 400), false);
    w.layout(fonts);
    for y in 10..15 {
        for x in 10..20 {
            w.picture.set(x, y, 0xFF0000);
        }
    }
    w.tool = Tool::Select;
    w
}

fn drag(w: &mut PaintWindow, ctl: &mut Controller<bevel_core::paint_app::Part>, from: (i32, i32), to: (i32, i32)) {
    let (ox, oy) = w.canvas_origin();
    let z = w.zoom;
    ctl.mouse_down(w, ox + from.0 * z, oy + from.1 * z);
    ctl.mouse_move(w, ox + (from.0 + to.0) / 2 * z, oy + (from.1 + to.1) / 2 * z);
    ctl.mouse_move(w, ox + to.0 * z, oy + to.1 * z);
    ctl.mouse_up(w, ox + to.0 * z, oy + to.1 * z);
}

fn red(p: &Picture) -> usize {
    p.px.iter().filter(|&&c| c == 0xFFFF_0000).count()
}

#[test]
fn the_rectangle_shows_dashed_with_handles_and_moves_lifting_the_pixels() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let mut ctl = Controller::default();
    drag(&mut w, &mut ctl, (8, 8), (22, 17));
    let s = w.selection.as_ref().expect("a selection");
    assert_eq!(s.rect, Rect::new(8, 8, 14, 9));
    assert!(!s.lifted());
    // The dashed outline 1 pixel outside, navy where a dash is; a navy handle at the corner.
    let fb = whole(&w, &fonts);
    let (ox, oy) = w.canvas_origin();
    assert_eq!(fb.get(ox + 8 - 1, oy + 8 - 1), 0xFF00_0080);
    assert_eq!(fb.get(ox + 8 - 1 + 5, oy + 8 - 1), 0xFFFF_FFFF, "the dash's gap");
    assert_eq!(fb.get(ox + 22, oy + 17), 0xFF00_0080, "the bottom-right handle");
    // Drag inside: the pixels float, their place is the background color.
    w.bg = 0x00FF00;
    drag(&mut w, &mut ctl, (12, 12), (32, 22));
    let s = w.selection.as_ref().unwrap();
    assert!(s.lifted());
    assert_eq!(s.rect, Rect::new(28, 18, 14, 9));
    assert_eq!(w.picture.get(12, 12), Some(0xFF00_FF00), "the hole");
    assert_eq!(red(&w.picture), 0, "the red floats, not yet in the picture");
    let fb = whole(&w, &fonts);
    assert_eq!(fb.get(ox + 32, oy + 22), 0xFFFF_0000, "shown where it floats");
    // A click elsewhere drops it: one Undo step brings the start back.
    let before = w.picture.clone();
    let _ = before;
    drag(&mut w, &mut ctl, (2, 2), (2, 2));
    assert!(w.selection.is_none());
    assert_eq!(w.picture.get(32, 22), Some(0xFFFF_0000));
    assert_eq!(red(&w.picture), 50);
    assert!(w.command(Command::Undo));
    assert_eq!(w.picture.get(12, 12), Some(0xFFFF_0000));
    assert_eq!(red(&w.picture), 50);
    assert_eq!(w.picture.get(32, 22), Some(0xFFFF_FFFF));
    assert!(!w.history.can_undo(), "lifting, moving and dropping were one step");
}

#[test]
fn ctrl_copies_transparent_leaves_out_the_background_and_esc_drops() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let mut ctl = Controller::default();
    // Where the selection's white top-left corner will land.
    w.picture.set(28, 8, 0x0000FF);
    drag(&mut w, &mut ctl, (8, 8), (22, 17));
    w.mouse_mods(Mods { ctrl: true, ..Mods::default() });
    drag(&mut w, &mut ctl, (12, 12), (32, 12));
    w.mouse_mods(Mods::default());
    assert_eq!(red(&w.picture), 50, "the original stays");
    // Transparent: the blue pixel under the selection's white shows through.
    w.command(Command::DrawOpaque);
    assert!(!w.options.opaque);
    w.key(Key::Escape, Mods::default());
    assert!(w.selection.is_none(), "Esc ends it");
    assert_eq!(w.picture.get(28, 8), Some(0xFF00_00FF), "transparent: the white was not drawn");
    assert_eq!(w.picture.get(30, 10), Some(0xFFFF_0000), "the red was");
    assert_eq!(red(&w.picture), 100);
}

#[test]
fn undo_while_floating_puts_back_the_picture_before_the_lift() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let start = w.picture.clone();
    let mut ctl = Controller::default();
    drag(&mut w, &mut ctl, (8, 8), (22, 17));
    drag(&mut w, &mut ctl, (12, 12), (40, 30));
    assert!(w.enabled(Command::Undo));
    assert!(w.command(Command::Undo));
    assert!(w.selection.is_none());
    assert_eq!(w.picture, start);
    assert!(!w.history.can_undo());
}

#[test]
fn select_all_clear_selection_cut_copy_and_paste() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    w.tool = Tool::Pencil;
    w.command(Command::SelectAll);
    assert_eq!(w.tool, Tool::Select);
    assert_eq!(w.selection.as_ref().unwrap().rect, Rect::new(0, 0, 60, 40));
    // Copy, then Paste: it arrives floating at the top left of what shows.
    w.command(Command::Copy);
    assert_eq!(w.clip.as_ref().map(|p| (p.w, p.h)), Some((60, 40)));
    w.key(Key::Escape, Mods::default());
    let mut ctl = Controller::default();
    drag(&mut w, &mut ctl, (8, 8), (22, 17));
    w.command(Command::Cut);
    assert!(w.selection.is_none());
    assert_eq!(red(&w.picture), 0, "Cut leaves the background color");
    assert_eq!(w.clip.as_ref().map(|p| (p.w, p.h)), Some((14, 9)));
    w.command(Command::Paste);
    let s = w.selection.as_ref().unwrap();
    assert_eq!((s.rect.x, s.rect.y, s.rect.w, s.rect.h), (0, 0, 14, 9));
    w.key(Key::Escape, Mods::default());
    assert_eq!(red(&w.picture), 50);
    assert_eq!(w.picture.get(2, 2), Some(0xFFFF_0000));
    // Clear Selection (Del) fills its place with the background color, one step.
    drag(&mut w, &mut ctl, (0, 0), (5, 5));
    w.bg = 0x0000FF;
    assert_eq!(w.key(Key::Delete, Mods::default()), Some(vec![bevel_core::kit::Effect::Activate(bevel_core::paint_app::Part::Ask(Command::ClearSelection))]));
    w.command(Command::ClearSelection);
    assert_eq!(w.picture.get(4, 4), Some(0xFF00_00FF));
    assert_eq!(w.picture.get(5, 5), Some(0xFFFF_0000));
    // A pasted picture larger than this one grows it.
    assert!(w.paste_picture(Picture::new(80, 50, 0x00FF00)));
    assert_eq!((w.picture.w, w.picture.h), (80, 50));
    assert!(!w.paste_picture(Picture::new(5000, 10, 0)), "larger than 4096: refused");
    w.key(Key::Escape, Mods::default());
    assert!(w.picture.px.iter().all(|&c| c == 0xFF00_FF00));
    assert!(w.command(Command::Undo));
    assert_eq!((w.picture.w, w.picture.h), (60, 40));
}

#[test]
fn the_free_form_loop_moves_only_its_inside_and_handles_stretch() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    w.tool = Tool::FreeSelect;
    let (ox, oy) = w.canvas_origin();
    let mut ctl = Controller::default();
    // A triangle around the block's top-left part.
    ctl.mouse_down(&mut w, ox + 8, oy + 8);
    for (x, y) in [(24, 8), (8, 24)] {
        ctl.mouse_move(&mut w, ox + x, oy + y);
    }
    ctl.mouse_up(&mut w, ox + 8, oy + 24);
    let s = w.selection.as_ref().unwrap();
    assert_eq!(s.rect, Rect::new(8, 8, 17, 17));
    drag(&mut w, &mut ctl, (11, 11), (11, 31));
    w.key(Key::Escape, Mods::default());
    assert_eq!(w.picture.get(19, 14), Some(0xFFFF_0000), "outside the loop: stayed");
    assert_eq!(w.picture.get(11, 31), Some(0xFFFF_0000), "inside the loop: moved");
    // The handle at the right middle stretches a rectangle to twice its width.
    let mut w = window(&fonts);
    drag(&mut w, &mut ctl, (10, 10), (20, 15));
    let s = w.selection.as_ref().unwrap().rect;
    let (ox, oy) = w.canvas_origin();
    let hx = ox + s.right();
    let hy = oy + s.y + s.h / 2;
    ctl.mouse_down(&mut w, hx, hy);
    ctl.mouse_move(&mut w, hx + 5, hy);
    ctl.mouse_move(&mut w, hx + 10, hy);
    ctl.mouse_up(&mut w, hx + 10, hy);
    assert_eq!(w.selection.as_ref().unwrap().rect, Rect::new(10, 10, 20, 5));
    w.key(Key::Escape, Mods::default());
    assert_eq!(red(&w.picture), 100, "10 x 5 red stretched to 20 x 5");
}

#[test]
fn a_moving_selection_painted_in_parts_equals_the_whole_window() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    for zoom in [1, 4] {
        let mut w = window(&fonts);
        w.set_zoom(zoom);
        let mut ctl = Controller::default();
        drag(&mut w, &mut ctl, (8, 8), (22, 17));
        let mut kept = whole(&w, &fonts);
        let (ox, oy) = w.canvas_origin();
        ctl.mouse_down(&mut w, ox + 12 * zoom, oy + 12 * zoom);
        for i in 1..25 {
            ctl.mouse_move(&mut w, ox + (12 + i) * zoom, oy + (12 + i / 2) * zoom);
            match w.take_dirty() {
                Some(parts) => {
                    for p in parts {
                        assert!(w.paint_part(&mut kept, &WIN98, &fonts, p));
                    }
                }
                None => kept = whole(&w, &fonts),
            }
            assert!(kept.pixels == whole(&w, &fonts).pixels, "zoom {zoom}, move {i}");
        }
        ctl.mouse_up(&mut w, ox + 36 * zoom, oy + 24 * zoom);
    }
}
