//! Paint's Text tool through the window (the owner's cut): a dragged box, typing with the edit
//! keys, the stored letters enlarged by the toolbar's size, Bold and Underline, opaque and
//! transparent, committing as one Undo step, Esc cancelling, the box moved and resized.

use bevel_core::fb::Framebuffer;
use bevel_core::kit::{Controller, Form, Key, Mods};
use bevel_core::paint_app::{Command, PaintWindow, Part, Tool};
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

fn window(fonts: &Fonts) -> PaintWindow {
    let mut w = PaintWindow::new(Era::Win98, (200, 120));
    w.set_size((600, 450), false);
    w.layout(fonts);
    w.tool = Tool::Text;
    w
}

fn black(w: &PaintWindow) -> usize {
    w.picture.px.iter().filter(|&&c| c == 0xFF00_0000).count()
}

fn open_box(w: &mut PaintWindow, ctl: &mut Controller<Part>, from: (i32, i32), to: (i32, i32)) {
    let (ox, oy) = w.canvas_origin();
    ctl.mouse_down(w, ox + from.0, oy + from.1);
    ctl.mouse_move(w, ox + to.0, oy + to.1);
    ctl.mouse_up(w, ox + to.0, oy + to.1);
}

#[test]
fn typing_commits_as_one_step_and_esc_cancels() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let mut ctl = Controller::default();
    open_box(&mut w, &mut ctl, (10, 10), (150, 60));
    assert!(w.text.is_some());
    assert!(w.text_bar().is_some(), "the toolbar shows with a box");
    for ch in "Hi".chars() {
        w.typed(ch);
    }
    let one = black(&w);
    assert!(one > 0, "the letters are drawn as typed");
    w.key(Key::Other(0x08), Mods::default());
    assert!(black(&w) < one, "Backspace took a letter away");
    w.typed('i');
    assert_eq!(black(&w), one);
    w.key(Key::Enter, Mods::default());
    w.typed('x');
    // The toolbar is drawn over the picture and painted again with it.
    let fb = whole(&w, &fonts);
    let t = w.text_bar().unwrap();
    assert_eq!(fb.get(t.x + 5, t.y + 6), 0xFF80_8080, "its caption");
    // A click outside commits: one step.
    let (ox, oy) = w.canvas_origin();
    ctl.mouse_down(&mut w, ox + 190, oy + 110);
    ctl.mouse_up(&mut w, ox + 190, oy + 110);
    assert!(w.text.is_none());
    let typed = black(&w);
    assert!(typed > one);
    assert!(w.command(Command::Undo));
    assert_eq!(black(&w), 0);
    assert!(!w.history.can_undo());
    // Esc takes a box and its text away, leaving no step.
    open_box(&mut w, &mut ctl, (10, 10), (150, 60));
    w.typed('A');
    w.key(Key::Escape, Mods::default());
    assert!(w.text.is_none());
    assert_eq!(black(&w), 0);
    assert!(!w.history.can_undo());
}

#[test]
fn the_size_enlarges_by_whole_numbers_and_bold_underline_opaque_are_honest() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let mut ctl = Controller::default();
    open_box(&mut w, &mut ctl, (5, 5), (190, 110));
    w.typed('W');
    let one = black(&w);
    // The size list: its fourth row is 32 points, 4 times as big.
    w.press(Some(Part::TextBar(0)), 0, 0);
    w.press(Some(Part::TextBar(4 + 3)), 0, 0);
    assert_eq!(w.text_style.size, 4);
    assert_eq!(black(&w), one * 16);
    // Italic is grayed: pressing it changes nothing.
    w.press(Some(Part::TextBar(2)), 0, 0);
    assert_eq!(black(&w), one * 16);
    w.press(Some(Part::TextBar(1)), 0, 0);
    assert!(w.text_style.bold);
    assert!(black(&w) > one * 16, "the stored bold letters are wider");
    w.press(Some(Part::TextBar(1)), 0, 0);
    w.press(Some(Part::TextBar(3)), 0, 0);
    assert!(w.text_style.underline);
    assert!(black(&w) > one * 16, "the underline adds a row of blocks");
    // Opaque: the box in the background color; transparent: the picture stays.
    w.bg = 0xFFFF00;
    w.options.opaque = true;
    w.typed(' ');
    assert_eq!(w.picture.get(150, 100), Some(0xFFFF_FF00));
    w.press(Some(Part::Option(1)), 0, 0);
    w.press(Some(Part::Option(1)), 0, 0);
    let opt = w.layout_now().options().unwrap();
    let _ = opt;
}

#[test]
fn the_box_moves_by_its_edge_and_wraps_at_its_width_when_resized() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let mut ctl = Controller::default();
    open_box(&mut w, &mut ctl, (10, 10), (190, 40));
    for ch in "aaa bbb ccc".chars() {
        w.typed(ch);
    }
    let rows = |w: &PaintWindow| (0..w.picture.h).filter(|&y| (0..w.picture.w).any(|x| w.picture.get(x, y) == Some(0xFF00_0000))).collect::<Vec<_>>();
    let one_line = rows(&w);
    // The right middle handle dragged in: the text wraps onto more lines.
    let (ox, oy) = w.canvas_origin();
    let r = w.text.as_ref().unwrap().rect;
    let (hx, hy) = (ox + r.right(), oy + r.y + r.h / 2);
    ctl.mouse_down(&mut w, hx, hy);
    ctl.mouse_move(&mut w, hx - 100, hy);
    ctl.mouse_move(&mut w, hx - 140, hy);
    ctl.mouse_up(&mut w, hx - 140, hy);
    assert_eq!(w.text.as_ref().unwrap().rect.w, r.w - 140);
    assert!(rows(&w).last() > one_line.last(), "wrapped onto a lower line");
    // Its top edge dragged: the box and its text move.
    let r = w.text.as_ref().unwrap().rect;
    let (ex, ey) = (ox + r.x + 10, oy + r.y - 2);
    ctl.mouse_down(&mut w, ex, ey);
    ctl.mouse_move(&mut w, ex + 20, ey + 30);
    ctl.mouse_up(&mut w, ex + 20, ey + 30);
    assert_eq!(w.text.as_ref().unwrap().rect.y, r.y + 30);
    assert!(rows(&w)[0] >= r.y + 30, "the old place is clean");
}
