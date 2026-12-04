//! Golden pictures of Notepad and Paint in the 95, 2000 and XP looks (2026-12-03; decisions.md,
//! "Notepad in the 95, 2000 and XP looks"): `tests/golden/{win95,win2000,winxp}-notepad*.png`, written
//! only by the ignored `write_looks_goldens` (on request), checked on every run. Each was compared with
//! the Reference PCs' captures by `notepad_looks.rs` before it was written.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;
use bevel_core::kit::Form;
use bevel_core::notepad::NotepadWindow;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, Theme, WIN95, WIN2000, WINXP_DIALOGS};

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize].chunks(step).map(|c| 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2])).collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn write_png(path: &Path, fb: &Framebuffer) {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    std::fs::write(path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// The look's letters and theme (`xp`: XP's dialogs under the XP style).
fn look(era: Era, xp: bool) -> (bevel_core::text::Font, bevel_core::text::Font, &'static Theme) {
    let face = if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" };
    let theme: &Theme = match (era, xp) {
        (Era::Win95, _) => &WIN95,
        (_, true) => &WINXP_DIALOGS,
        _ => &WIN2000,
    };
    (bevel_core::text::stored(face, 11, false).unwrap(), bevel_core::text::stored(face, 11, true).unwrap(), theme)
}

/// `form` painted as the window host paints it (`xp`: XP's frame around it).
fn painted<F: Form>(form: &mut F, era: Era, xp: bool) -> Framebuffer {
    let (r, b, theme) = look(era, xp);
    let fonts = Fonts { regular: &r, bold: &b };
    form.layout(&fonts);
    let (w, h) = form.size();
    let mut fb = Framebuffer::new(w, h, 0);
    if !xp {
        form.paint(&mut fb, theme, &fonts);
        return fb;
    }
    let ((), recs) = bevel_core::luna::record(|| form.paint(&mut fb, theme, &fonts));
    let Some(rec) = bevel_core::luna::window_frame(recs, (w, h)) else { return fb };
    let mut out = Framebuffer::new(w, h + rec.taller(), 0);
    out.blit(&fb, 0, rec.taller());
    bevel_core::luna::paint(&mut out, &rec, None, &r);
    out
}

const TYPED: &str = "The quick brown fox jumps over the lazy dog. 0123456789\nTHE QUICK BROWN FOX! @#$%^&*()_+-=[]{};:,.<>/?|\\~`\na\tb\tc\ttabs";

fn notepad(era: Era, xp: bool, text: Option<&str>, status: bool) -> Framebuffer {
    let mut w = NotepadWindow::new(era, bevel_core::notepad::window_icon_in(era, 16));
    w.set_look(era, xp);
    w.status_bar = status;
    let (r, b, _) = look(era, xp);
    w.layout(&Fonts { regular: &r, bold: &b });
    w.set_size(w.edition.first_window(), false);
    if let Some(t) = text {
        w.set_whole_text(t, true);
    }
    painted(&mut w, era, xp)
}

/// Paint at its first start in `era` (95: the 800 x 600 picture of 95's screen; `xp`: XP's Paint).
fn paint(era: Era, xp: bool, picture: (i32, i32)) -> Framebuffer {
    let mut w = bevel_core::paint_app::PaintWindow::new(era, picture);
    w.set_look(era, xp);
    let (r, b, _) = look(era, xp);
    w.layout(&Fonts { regular: &r, bold: &b });
    w.set_size(bevel_core::paint_app::first_window(w.edition), false);
    painted(&mut w, era, xp)
}

/// XP's Paint maximized on XP's 800 x 600 screen, View's menu open over it as the keyboard opens it
/// (`winxp-truecolor-paint-menu-v`; the clipboard empty).
fn paint_xp_menu() -> Framebuffer {
    use bevel_core::paint::{self, MenuStyle};
    let (r, b, _) = look(Era::Win2000, true);
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = bevel_core::paint_app::PaintWindow::new(Era::Win2000, (400, 300));
    w.set_look(Era::Win2000, true);
    w.layout(&fonts);
    w.set_size((800, 562), true);
    w.clipboard_has_picture = false;
    w.reached_by_keyboard(true);
    w.show_menu(Some(2));
    let mut fb = painted(&mut w, Era::Win2000, true);
    let m = w.rows_menu(&w.menu_rows(2));
    let theme = &bevel_core::theme::WINXP_MENUS;
    let l = paint::layout_menu(theme, &fonts, &m, MenuStyle::Popup, 600);
    let mut menu = Framebuffer::new(l.width, l.height, 0);
    paint::paint_menu(&mut menu, theme, &fonts, &m, MenuStyle::Popup, &l);
    let at = w.title_rect(2).map_or((0, 0), |t| (t.x, t.bottom() + 8));
    fb.blit(&menu, at.0, at.1);
    fb
}

fn goldens() -> Vec<(String, Framebuffer)> {
    use bevel_core::notepad::find::{FindDialog, Search};
    use bevel_core::notepad::goto::GoToDialog;
    let none = Search { down: true, ..Search::default() };
    vec![
        ("win95-notepad".into(), notepad(Era::Win95, false, Some("The quick brown fox 0123456789 @#$%"), false)),
        ("win2000-notepad".into(), notepad(Era::Win2000, false, Some(TYPED), false)),
        ("win2000-notepad-replace".into(), painted(&mut FindDialog::new_replace(Era::Win2000, &none, ""), Era::Win2000, false)),
        ("win2000-notepad-goto".into(), painted(&mut GoToDialog::new(Era::Win2000, false, 3), Era::Win2000, false)),
        ("winxp-notepad".into(), notepad(Era::Win2000, true, Some(TYPED), false)),
        ("winxp-notepad-status-bar".into(), notepad(Era::Win2000, true, Some(TYPED), true)),
        ("winxp-notepad-goto".into(), painted(&mut GoToDialog::new(Era::Win2000, true, 1), Era::Win2000, true)),
        ("win95-paint-look".into(), paint(Era::Win95, false, (800, 600))),
        ("win2000-paint-look".into(), paint(Era::Win2000, false, (400, 300))),
        ("winxp-paint-look".into(), paint(Era::Win2000, true, (400, 300))),
        ("winxp-paint-menu-view".into(), paint_xp_menu()),
        // The three classic programs under the XP style, whole (compared by `xp_programs.rs`).
        ("winxp-calculator-standard".into(), painted(&mut bevel_core::calculator::form::CalculatorWindow::new(Era::Win2000), Era::Win2000, true)),
        ("winxp-calculator-scientific".into(), {
            let mut c = bevel_core::calculator::form::CalculatorWindow::new(Era::Win2000);
            c.command(bevel_core::calculator::form::Command::Scientific);
            painted(&mut c, Era::Win2000, true)
        }),
        ("winxp-minesweeper".into(), {
            use bevel_core::minefield::game::{Field, Level};
            let mut m = bevel_core::minefield::form::MinefieldWindow::new(Era::Win2000, Level::Beginner, Field { width: 9, height: 9, mines: 10 }, true, 1);
            painted(&mut m, Era::Win2000, true)
        }),
        ("winxp-solitaire".into(), {
            use bevel_core::solitaire::game::{Game, Rules};
            let mut s = bevel_core::solitaire::form::SolitaireWindow::new(Era::Win2000, Game::new(1, Rules::default()), 9, true, false);
            painted(&mut s, Era::Win2000, true)
        }),
    ]
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(format!("{name}.png"))
}

#[test]
fn looks_golden_images_match() {
    for (name, image) in goldens() {
        let path = golden_path(&name);
        assert!(path.exists(), "{name} missing; `cargo test -p bevel-core --test looks_golden -- --ignored write_looks_goldens` writes it");
        let expected = read_png(&path);
        let opaque: Vec<u32> = image.pixels.iter().map(|p| p | 0xFF00_0000).collect();
        if expected.pixels != opaque || (expected.width, expected.height) != (image.width, image.height) {
            write_png(&path.with_extension("actual.png"), &image);
            panic!("{name} differs from its golden picture (the actual one written beside it)");
        }
    }
}

#[test]
#[ignore = "writes tests/golden/*-notepad*.png and *-paint-look*.png (only these); run it on request"]
fn write_looks_goldens() {
    for (name, image) in goldens() {
        write_png(&golden_path(&name), &image);
        println!("wrote {}", golden_path(&name).display());
    }
}
