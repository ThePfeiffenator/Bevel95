//! Calculator, Minesweeper and Solitaire under the XP style against the owner's XP Reference PC
//! (2026-12-04; the survey `private/probes/xp-programs/notes.md`): each whole window as the window
//! host paints it (XP's frame, menu bar and controls) against XP's own window cut alone
//! (`private/probes/xp-programs/whole/*.png`), and each menu against the screen it was captured on
//! (`private/reference/refs/vm/winxp-truecolor-*.png`). Ignored: it needs the private captures.
//!
//!     cargo test -p bevel-core --test xp_programs -- --ignored --nocapture
//!
//! `BEVEL95_KEEP=1` writes ours and theirs to the temporary folder (`xpp-ours-*`, `xpp-theirs-*`);
//! `BEVEL95_WHERE=1` lists each differing row.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::luna;
use bevel_core::paint::{self, Menu, MenuStyle};
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, WINXP_DIALOGS, WINXP_MENUS};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("xp-programs").exists()).expect("the private folder")
}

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
    std::fs::write(path, bytes).unwrap();
}

fn whole(scene: &str) -> Framebuffer {
    read_png(&private().join("probes").join("xp-programs").join("whole").join(format!("{scene}.png")))
}

fn screen(scene: &str) -> Framebuffer {
    read_png(&private().join("reference").join("refs").join("vm").join(format!("winxp-truecolor-{scene}.png")))
}

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("Tahoma", 11, false).unwrap(), bevel_core::text::stored("Tahoma", 11, true).unwrap())
}

/// `form` painted as the window host paints it under the XP style (XP's frame around it).
fn xp<F: Form>(form: &mut F) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    form.layout(&f);
    let (w, h) = form.size();
    let mut fb = Framebuffer::new(w, h, 0);
    let ((), recs) = luna::record(|| form.paint(&mut fb, &WINXP_DIALOGS, &f));
    let Some(rec) = luna::window_frame(recs, (w, h)) else { return fb };
    let mut out = Framebuffer::new(w, h + rec.taller(), 0);
    out.blit(&fb, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    out
}

/// A menu as XP's flat menus draw it (`WINXP_MENUS`).
fn flat(menu: &Menu) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let l = paint::layout_menu(&WINXP_MENUS, &f, menu, MenuStyle::Popup, 600);
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    paint::paint_menu(&mut fb, &WINXP_MENUS, &f, menu, MenuStyle::Popup, &l);
    fb
}

fn calculator(scientific: bool) -> bevel_core::calculator::form::CalculatorWindow {
    let mut w = bevel_core::calculator::form::CalculatorWindow::new(Era::Win2000);
    if scientific {
        w.command(bevel_core::calculator::form::Command::Scientific);
    }
    w
}

fn minesweeper(level: bevel_core::minefield::game::Level) -> bevel_core::minefield::form::MinefieldWindow {
    use bevel_core::minefield::game::Field;
    let mut w = bevel_core::minefield::form::MinefieldWindow::new(Era::Win2000, bevel_core::minefield::game::Level::Beginner, Field { width: 9, height: 9, mines: 10 }, true, 1);
    w.command(bevel_core::minefield::form::Command::Level(level));
    w
}

fn solitaire() -> bevel_core::solitaire::form::SolitaireWindow {
    use bevel_core::solitaire::game::{Game, Rules};
    bevel_core::solitaire::form::SolitaireWindow::new(Era::Win2000, Game::new(1, Rules::default()), 0, true, false)
}

/// The differing pixels inside `r` at `at` in `theirs`, leaving out `masks` (ours' pixels).
fn diff(ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32), r: Rect, masks: &[Rect]) -> usize {
    let mut bad = 0;
    for y in r.y.max(0)..r.bottom().min(ours.height) {
        for x in r.x.max(0)..r.right().min(ours.width) {
            if masks.iter().any(|m| m.contains(x, y)) {
                continue;
            }
            let (tx, ty) = (x + at.0, y + at.1);
            if tx < 0 || ty < 0 || tx >= theirs.width || ty >= theirs.height || ours.get(x, y) & 0xFF_FFFF != theirs.get(tx, ty) & 0xFF_FFFF {
                bad += 1;
            }
        }
    }
    bad
}

fn keep(name: &str, ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32), masks: &[Rect]) {
    if std::env::var("BEVEL95_WHERE").is_ok() {
        for y in 0..ours.height {
            let xs: Vec<i32> = (0..ours.width).filter(|&x| diff(ours, theirs, at, Rect::new(x, y, 1, 1), masks) > 0).collect();
            if let (Some(a), Some(b)) = (xs.first(), xs.last()) {
                println!("    row {y}: {} differ, x {a}..{b} (ours {:06X}, theirs {:06X})", xs.len(), ours.get(*a, y) & 0xFF_FFFF, theirs.get(a + at.0, y + at.1) & 0xFF_FFFF);
            }
        }
    }
    if std::env::var("BEVEL95_KEEP").is_ok() {
        write_png(&std::env::temp_dir().join(format!("xpp-ours-{name}.png")), ours);
        let mut cut = Framebuffer::new(ours.width, ours.height, 0);
        for y in 0..ours.height {
            for x in 0..ours.width {
                let (tx, ty) = (x + at.0, y + at.1);
                if tx >= 0 && ty >= 0 && tx < theirs.width && ty < theirs.height {
                    cut.set(x, y, theirs.get(tx, ty));
                }
            }
        }
        write_png(&std::env::temp_dir().join(format!("xpp-theirs-{name}.png")), &cut);
    }
}

/// The four rounded corners of a window `w` wide (the desktop shows through them).
fn corners(w: i32) -> Vec<Rect> {
    vec![Rect::new(0, 0, 5, 5), Rect::new(w - 5, 0, 5, 5)]
}

/// Reports a whole window: all of it (the corners left out), its caption, menu bar and client.
fn report_window(name: &str, ours: &Framebuffer, theirs: &Framebuffer, caption_h: i32, masks: &[Rect]) {
    let mut m = corners(ours.width);
    m.extend_from_slice(masks);
    let w = ours.width;
    let all = diff(ours, theirs, (0, 0), Rect::new(0, 0, w, ours.height), &m);
    let caption = diff(ours, theirs, (0, 0), Rect::new(0, 0, w, caption_h), &m);
    let bar = diff(ours, theirs, (0, 0), Rect::new(0, caption_h, w, 20), &m);
    let client = diff(ours, theirs, (0, 0), Rect::new(0, caption_h + 20, w, ours.height - caption_h - 20), &m);
    println!(
        "{name}: ours {}x{}, XP {}x{}: {all} of {} differ (caption {caption}, menu bar {bar}, client and frame below {client})",
        ours.width,
        ours.height,
        theirs.width,
        theirs.height,
        ours.width * ours.height
    );
    keep(name, ours, theirs, (0, 0), &m);
}

/// Reports a menu found in `theirs` near `near` (searched 8 pixels each way).
fn report_menu(name: &str, ours: &Framebuffer, theirs: &Framebuffer, near: (i32, i32)) {
    let all = Rect::new(0, 0, ours.width, ours.height);
    let mut best = ((0, 0), usize::MAX);
    for dy in -8..=8 {
        for dx in -8..=8 {
            let at = (near.0 + dx, near.1 + dy);
            let bad = diff(ours, theirs, at, all, &[]);
            if bad < best.1 {
                best = (at, bad);
            }
        }
    }
    println!("{name}: {}x{} at {:?}: {} of {} differ", ours.width, ours.height, best.0, best.1, ours.width * ours.height);
    keep(name, ours, theirs, best.0, &[]);
}

/// Which stored face XP's Solitaire writes its status line in (`sol-dealt`: "Score: 0 Time: 0",
/// right-aligned in the white strip): each candidate drawn at every place near the capture's words.
#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn solitaires_status_face() {
    let theirs = whole("sol-dealt");
    let strip = Rect::new(400, 418, 189, 16);
    for (face, bold) in [("Tahoma", true), ("Tahoma", false), ("MS Sans Serif", true), ("MS Sans Serif", false), ("Verdana", true)] {
        let Some(font) = bevel_core::text::stored(face, 11, bold) else { continue };
        let mut best = (usize::MAX, 0, 0);
        for dy in -4..6 {
            for x in 480..560 {
                let mut fb = Framebuffer::new(theirs.width, theirs.height, 0xFFFF_FFFF);
                font.draw(&mut fb, x, strip.y + dy, "Score: 0 Time: 0", 0xFF00_0000);
                let bad = diff(&fb, &theirs, (0, 0), strip, &[]);
                if bad < best.0 {
                    best = (bad, x, dy);
                }
            }
        }
        println!("{face} bold {bold}: {} differ at x {} dy {} (width {})", best.0, best.1, best.2, font.measure("Score: 0 Time: 0"));
    }
}

#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn the_three_programs_against_the_owners_xp() {
    use bevel_core::minefield::game::Level;
    // Calculator (a fixed frame: the caption 29 rows), its window at (44, 58) on XP's screen.
    report_window("calc-std-fresh", &xp(&mut calculator(false)), &whole("calc-std-fresh"), 29, &[]);
    report_window("calc-sci-fresh", &xp(&mut calculator(true)), &whole("calc-sci-fresh"), 29, &[]);
    // Minesweeper at (80, 80): Beginner, Intermediate, Expert.
    report_window("mine-new", &xp(&mut minesweeper(Level::Beginner)), &whole("mine-new"), 29, &[]);
    report_window("mine-intermediate", &xp(&mut minesweeper(Level::Intermediate)), &whole("mine-intermediate"), 29, &[]);
    report_window("mine-expert", &xp(&mut minesweeper(Level::Expert)), &whole("mine-expert"), 29, &[]);
    // Solitaire at (22, 29), a sizable frame (the caption 30 rows); the deal differs (XP's own): the
    // cards' places are left out, the frame, menu bar, table and status bar counted.
    let sol = xp(&mut solitaire());
    let cards = [Rect::new(4, 50, 585, 362)];
    report_window("sol-dealt", &sol, &whole("sol-dealt"), 30, &cards);
    let status = diff(&sol, &whole("sol-dealt"), (0, 0), Rect::new(4, 416, 585, 18), &[]);
    println!("sol-dealt status bar: {status} of {} differ", 585 * 18);

    // The menus, as captured (opened by the mouse unless noted).
    let mut c = calculator(false);
    let (regular, bold) = fonts();
    c.layout(&Fonts { regular: &regular, bold: &bold });
    for (i, scene) in [(0, "calc-menu-edit"), (1, "calc-menu-view"), (2, "calc-menu-help")] {
        let x = 44 + c.title_rect(i).map_or(0, |r| r.x);
        report_menu(scene, &flat(&c.menu(i)), &screen(scene), (x, 58 + 48));
    }
    c.set_grouping(true);
    c.reached_by_keyboard(true);
    let x = 44 + c.title_rect(1).map_or(0, |r| r.x);
    report_menu("calc-menu-view-grouping-on", &flat(&c.menu(1)), &screen("calc-menu-view-grouping-on"), (x, 58 + 48));
    let mut m = minesweeper(Level::Beginner);
    m.layout(&Fonts { regular: &regular, bold: &bold });
    for (i, scene) in [(0, "mine-menu-game"), (1, "mine-menu-help")] {
        let x = 80 + m.title_rect(i).map_or(0, |r| r.x);
        report_menu(scene, &flat(&m.menu(i)), &screen(scene), (x, 80 + 48));
    }
    let mut s = solitaire();
    s.layout(&Fonts { regular: &regular, bold: &bold });
    for (i, scene) in [(0, "sol-menu-game"), (1, "sol-menu-help")] {
        let x = 22 + s.title_rect(i).map_or(0, |r| r.x);
        report_menu(scene, &flat(&s.menu(i)), &screen(scene), (x, 29 + 49));
    }
}
