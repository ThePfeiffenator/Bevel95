//! Paint's Image menu and the rest through the window: Flip/Rotate on the picture and on a
//! floating selection, Invert Colors, Clear Image, Attributes' new size, Custom Zoom, each one Undo
//! step; Set As Wallpaper offered only for a saved picture; the right button's Polygon in the
//! background color.

use bevel_core::kit::{Button, Controller, Form};
use bevel_core::paint_app::dialogs::Answer;
use bevel_core::paint_app::{Command, PaintWindow, Tool};
use bevel_core::text::Fonts;
use bevel_core::theme::Era;

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("MS Sans Serif", 11, false).unwrap(), bevel_core::text::stored("MS Sans Serif", 11, true).unwrap())
}

fn window(fonts: &Fonts) -> PaintWindow {
    let mut w = PaintWindow::new(Era::Win98, (40, 20));
    w.set_size((500, 400), false);
    w.layout(fonts);
    w.picture.set(0, 0, 0xFF0000);
    w
}

#[test]
fn flips_turns_invert_and_clear_are_one_step_each() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    let start = w.picture.clone();
    w.apply(Answer::FlipHorizontal);
    assert_eq!(w.picture.get(39, 0), Some(0xFFFF_0000));
    w.apply(Answer::Rotate(90));
    assert_eq!((w.picture.w, w.picture.h), (20, 40));
    assert_eq!(w.picture.get(19, 39), Some(0xFFFF_0000));
    w.command(Command::InvertColors);
    assert_eq!(w.picture.get(19, 39), Some(0xFF00_FFFF));
    assert_eq!(w.picture.get(0, 0), Some(0xFF00_0000));
    w.bg = 0x00FF00;
    w.command(Command::ClearImage);
    assert!(w.picture.px.iter().all(|&c| c == 0xFF00_FF00));
    for _ in 0..4 {
        assert!(w.command(Command::Undo));
    }
    assert_eq!(w.picture, start);
    assert!(!w.history.can_undo());
}

#[test]
fn a_floating_selection_is_turned_in_place() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    w.command(Command::SelectAll);
    w.apply(Answer::Rotate(90));
    let s = w.selection.as_ref().unwrap();
    assert_eq!((s.rect.w, s.rect.h), (20, 40));
    assert_eq!((w.picture.w, w.picture.h), (40, 20), "the picture keeps its size");
    w.command(Command::InvertColors);
    w.drop_selection();
    assert_eq!(w.picture.get(19, 0), Some(0xFF00_FFFF), "90: the top-left went to the top-right, inverted");
    assert_eq!(w.picture.get(30, 5), Some(0xFFFF_FFFF), "beyond the turned selection: the hole, in the background color");
}

#[test]
fn attributes_and_custom_zoom() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    w.bg = 0x0000FF;
    w.apply(Answer::Size(60, 10));
    assert_eq!((w.picture.w, w.picture.h), (60, 10));
    assert_eq!(w.picture.get(59, 5), Some(0xFF00_00FF), "grown with the background color");
    assert_eq!(w.picture.get(0, 0), Some(0xFFFF_0000));
    assert!(w.command(Command::Undo));
    assert_eq!((w.picture.w, w.picture.h), (40, 20));
    w.apply(Answer::Zoom(6));
    assert_eq!(w.zoom, 6);
    assert!(!w.history.can_undo(), "a zoom is no step");
}

#[test]
fn wallpaper_waits_for_a_saved_picture() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = window(&fonts);
    assert!(!w.enabled(Command::WallpaperTiled));
    w.saved_as("C:\\Drawings\\kid.bmp");
    assert!(w.enabled(Command::WallpaperTiled) && w.enabled(Command::WallpaperCentered));
}

#[test]
fn the_right_button_draws_a_polygon_in_the_background_color() {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = PaintWindow::new(Era::Win98, (60, 60));
    w.set_size((500, 400), false);
    w.layout(&fonts);
    w.tool = Tool::Polygon;
    w.bg = 0x00FF00;
    let (ox, oy) = w.canvas_origin();
    let mut ctl = Controller::default();
    ctl.button(&mut w, Button::Right, true, ox + 5, oy + 5);
    ctl.mouse_move(&mut w, ox + 40, oy + 5);
    ctl.button(&mut w, Button::Right, false, ox + 40, oy + 5);
    ctl.button(&mut w, Button::Right, true, ox + 20, oy + 40);
    ctl.button(&mut w, Button::Right, false, ox + 20, oy + 40);
    w.double_click(ox + 20, oy + 40);
    assert_eq!(w.picture.get(5, 5), Some(0xFF00_FF00));
    assert_eq!(w.picture.get(30, 5), Some(0xFF00_FF00), "the first side, dragged with the right button");
    assert!(w.history.can_undo());
}
