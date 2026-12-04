//! Paint in the 95, 2000 and XP looks against the owner's Reference PCs (2026-12-03; the survey
//! `private/probes/paint/notes.md`, sections 10 to 12, captures `private/reference/refs/vm/<pc>-truecolor-paint-*`).
//! Ignored: it needs the private captures. Reports the differing pixels of each window.
//!
//!     cargo test -p bevel-core --test paint_looks -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::paint_app::PaintWindow;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, Theme, WIN95, WIN2000, WINXP_DIALOGS};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("paint").exists()).expect("the private folder")
}

fn png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize].chunks(step).map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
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
    std::fs::write(path, bytes).unwrap();
}

fn capture(pc: &str, name: &str) -> Framebuffer {
    png(&private().join("reference").join("refs").join("vm").join(format!("{pc}-truecolor-paint-{name}.png")))
}

fn look(era: Era, xp: bool) -> (bevel_core::text::Font, bevel_core::text::Font, &'static Theme) {
    let face = if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" };
    let theme: &Theme = match (era, xp) {
        (Era::Win95, _) => &WIN95,
        (_, true) => &WINXP_DIALOGS,
        _ => &WIN2000,
    };
    (bevel_core::text::stored(face, 11, false).unwrap(), bevel_core::text::stored(face, 11, true).unwrap(), theme)
}

/// Paint as Bevel95 paints it at its first start in `era` (`xp`: XP's frame around it), the picture
/// `picture`, maximized at 800 x 600 when asked (the menu bar's titles the keyboard's when `menu`).
fn ours(era: Era, xp: bool, picture: (i32, i32), maximized: bool) -> Framebuffer {
    let (r, b, theme) = look(era, xp);
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = PaintWindow::new(era, picture);
    w.set_look(era, xp);
    w.layout(&fonts);
    let size = if maximized { if xp { (800, 570 - 8) } else { (800, 572) } } else { bevel_core::paint_app::first_window(w.edition) };
    w.set_size(size, maximized);
    w.layout(&fonts);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    if !xp {
        w.paint(&mut fb, theme, &fonts);
        return fb;
    }
    let ((), recs) = bevel_core::luna::record(|| w.paint(&mut fb, theme, &fonts));
    let Some(rec) = bevel_core::luna::window_frame(recs, (width, height)) else { return fb };
    let mut out = Framebuffer::new(width, height + rec.taller(), 0);
    out.blit(&fb, 0, rec.taller());
    bevel_core::luna::paint(&mut out, &rec, None, &r);
    out
}

fn diff(ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32), r: Rect) -> usize {
    let mut bad = 0;
    for y in r.y..r.bottom().min(ours.height) {
        for x in r.x..r.right().min(ours.width) {
            let (tx, ty) = (x + at.0, y + at.1);
            if tx < 0 || ty < 0 || tx >= theirs.width || ty >= theirs.height || ours.get(x, y) & 0xFF_FFFF != theirs.get(tx, ty) & 0xFF_FFFF {
                bad += 1;
            }
        }
    }
    bad
}

fn report(name: &str, ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32)) {
    report_except(name, ours, theirs, at, None);
}

/// As `report`, leaving out `except` (a part of the capture that is not the program's: XP's
/// security balloon over the maximized window).
fn report_except(name: &str, ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32), except: Option<Rect>) {
    let all = Rect::new(0, 0, ours.width, ours.height);
    let left_out = except.map_or(0, |e| diff(ours, theirs, at, e));
    let counted = ours.width * ours.height - except.map_or(0, |e| e.w * e.h);
    println!("{name}: {}x{} at {at:?}: {} of {} differ", ours.width, ours.height, diff(ours, theirs, at, all) - left_out, counted);
    if std::env::var("BEVEL95_WHERE").is_ok() {
        for y in 0..ours.height {
            let xs: Vec<i32> = (0..ours.width).filter(|&x| !except.is_some_and(|e| e.contains(x, y)) && diff(ours, theirs, at, Rect::new(x, y, 1, 1)) > 0).collect();
            if let (Some(a), Some(b)) = (xs.first(), xs.last()) {
                println!("    row {y}: {} differ, x {a}..{b} (ours {:06X}, theirs {:06X})", xs.len(), ours.get(*a, y) & 0xFF_FFFF, theirs.get(a + at.0, y + at.1) & 0xFF_FFFF);
            }
        }
    }
    if std::env::var("BEVEL95_KEEP").is_ok() {
        write_png(&std::env::temp_dir().join(format!("pt-ours-{name}.png")), ours);
        let mut cut = Framebuffer::new(ours.width, ours.height, 0);
        for y in 0..ours.height {
            for x in 0..ours.width {
                let (tx, ty) = (x + at.0, y + at.1);
                if tx >= 0 && ty >= 0 && tx < theirs.width && ty < theirs.height {
                    cut.set(x, y, theirs.get(tx, ty));
                }
            }
        }
        write_png(&std::env::temp_dir().join(format!("pt-theirs-{name}.png")), &cut);
    }
}

/// The menu of title `title` as Bevel95 paints it in `era` (`xp`: under XP's style), opened by the
/// keyboard (its first entry chosen, as the captures were taken).
fn menu_of(era: Era, xp: bool, title: usize) -> Framebuffer {
    use bevel_core::paint::{self, MenuStyle};
    let (r, b, _) = look(era, xp);
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = PaintWindow::new(era, (400, 300));
    w.set_look(era, xp);
    w.reached_by_keyboard(true);
    // (XP's captures with nothing on the clipboard, 98's with a picture there)
    w.clipboard_has_picture = !xp;
    if era == Era::Win98 {
        // (98's PC had four recent files)
        w.recent = ["c:\\qmono.bmp", "c:\\q16.bmp", "c:\\q256.bmp", "c:\\pmono.bmp"].map(String::from).to_vec();
    }
    let m = w.rows_menu(&w.menu_rows(title));
    let theme: &Theme = match (era, xp) {
        (Era::Win95, _) => &WIN95,
        (Era::Win98, _) => &bevel_core::theme::WIN98,
        (_, true) => &bevel_core::theme::WINXP_MENUS,
        _ => &WIN2000,
    };
    let l = paint::layout_menu(theme, &fonts, &m, MenuStyle::Popup, 600);
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    paint::paint_menu(&mut fb, theme, &fonts, &m, MenuStyle::Popup, &l);
    fb
}

/// Where `ours` stands best in `theirs` within x `xs` and y `ys`: (place, differing).
fn best(ours: &Framebuffer, theirs: &Framebuffer, xs: std::ops::RangeInclusive<i32>, ys: std::ops::RangeInclusive<i32>) -> ((i32, i32), usize) {
    let all = Rect::new(0, 0, ours.width, ours.height);
    let mut found = ((0, 0), usize::MAX);
    for y in ys {
        for x in xs.clone() {
            let bad = diff(ours, theirs, (x, y), all);
            if bad < found.1 {
                found = ((x, y), bad);
            }
        }
    }
    found
}

/// Each menu of Paint against the captures `<pc>-truecolor-paint-<name>` (the window at (0, 0), each
/// menu searched near its title).
#[test]
#[ignore = "needs the private captures"]
fn paint_menus_against_the_captures() {
    type Case<'a> = (&'a str, Era, bool, &'a [(usize, &'a str)], i32);
    // (98's PC had four recent files and a picture on the clipboard; its captures are named one title
    // on: `menu-image-at-start` shows Colors, `menu-colors-at-start` Help)
    let cases: &[Case] = &[
        ("winxp", Era::Win2000, true, &[(0, "menu-f"), (1, "menu-e"), (2, "menu-v"), (3, "menu-i"), (4, "menu-c"), (5, "menu-h")], 45),
        ("win98", Era::Win98, false, &[(0, "menu-file-at-start"), (1, "menu-edit-at-start"), (2, "menu-view-at-start"), (3, "menu-image-at-start-2"), (4, "menu-image-at-start"), (5, "menu-colors-at-start")], 40),
    ];
    for &(pc, era, xp, menus, y0) in cases {
        for &(title, name) in menus {
            let ours = menu_of(era, xp, title);
            let theirs = capture(pc, name);
            let (at, bad) = best(&ours, &theirs, -4..=260, y0 - 10..=y0 + 10);
            println!("{pc} {name}: {}x{} at {at:?}: {bad} of {} differ", ours.width, ours.height, ours.width * ours.height);
            if std::env::var("BEVEL95_WHERE").is_ok() || std::env::var("BEVEL95_KEEP").is_ok() {
                report(&format!("{pc}-{name}"), &ours, &theirs, at);
            }
        }
    }
}

#[test]
#[ignore = "needs the private captures"]
fn paint_in_95_2000_and_xp() {
    report("95 first", &ours(Era::Win95, false, (800, 600), false), &capture("win95", "first-start"), (0, 0));
    report("95 maximized", &ours(Era::Win95, false, (800, 600), true), &capture("win95", "maximized"), (0, 0));
    report("2000 first", &ours(Era::Win2000, false, (400, 300), false), &capture("win2000", "first-start"), (0, 0));
    report("2000 maximized", &ours(Era::Win2000, false, (400, 300), true), &capture("win2000", "maximized"), (0, 0));
    report("XP first", &ours(Era::Win2000, true, (400, 300), false), &capture("winxp", "first-start"), (0, 0));
    // (XP's "Your computer might be at risk" balloon stands over its bottom right: left out)
    report_except("XP maximized", &ours(Era::Win2000, true, (400, 300), true), &capture("winxp", "maximized"), (0, 0), Some(Rect::new(496, 484, 252, 86)));
}
