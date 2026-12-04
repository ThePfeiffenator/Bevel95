//! Notepad in the 95, 2000 and XP looks against the owner's Reference PCs (2026-12-03; the survey
//! `private/probes/notepad/notes.md`, captures `private/reference/refs/vm/<pc>-truecolor-notepad-*`).
//! Ignored: it needs the private captures. Reports the differing pixels of each window, part by part.
//!
//!     cargo test -p bevel-core --test notepad_looks -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::notepad::NotepadWindow;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, Theme, WIN95, WIN2000, WINXP_DIALOGS};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("notepad").exists()).expect("the private folder")
}

pub fn png(path: &Path) -> Framebuffer {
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
    png(&private().join("reference").join("refs").join("vm").join(format!("{pc}-truecolor-notepad-{name}.png")))
}

/// The survey's typed sample (`typed`, `status-bar`): three lines, the caret at the end.
pub const TYPED: &str = "The quick brown fox jumps over the lazy dog. 0123456789\nTHE QUICK BROWN FOX! @#$%^&*()_+-=[]{};:,.<>/?|\\~`\na\tb\tc\ttabs";

/// 95's typed sample (`win95-truecolor-notepad-typed`).
const TYPED_95: &str = "The quick brown fox 0123456789 @#$%";

/// Notepad as Bevel95 paints it in `era` (`xp`: under XP's style, XP's frame around it), at the
/// first window's size, with `text` (the caret at its end) and XP's status bar as asked.
pub fn ours(era: Era, xp: bool, text: Option<&str>, status: bool) -> Framebuffer {
    let face = if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" };
    let r = bevel_core::text::stored(face, 11, false).unwrap();
    let b = bevel_core::text::stored(face, 11, true).unwrap();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = NotepadWindow::new(era, bevel_core::notepad::window_icon_in(era, 16));
    w.set_look(era, xp);
    w.status_bar = status;
    w.layout(&fonts);
    w.set_size(w.edition.first_window(), false);
    if let Some(t) = text {
        w.set_whole_text(t, true);
    }
    let theme: &Theme = match (era, xp) {
        (Era::Win95, _) => &WIN95,
        (_, true) => &WINXP_DIALOGS,
        _ => &WIN2000,
    };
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

/// Where `ours` stands best in `theirs` within `near` +- 8: (place, differing).
fn best(ours: &Framebuffer, theirs: &Framebuffer, near: (i32, i32), skip: &[Rect]) -> ((i32, i32), usize) {
    let mut best = ((0, 0), usize::MAX);
    for dy in -8..=8 {
        for dx in -8..=8 {
            let (x0, y0) = (near.0 + dx, near.1 + dy);
            let bad = diff(ours, theirs, (x0, y0), Rect::new(0, 0, ours.width, ours.height), skip);
            if bad < best.1 {
                best = ((x0, y0), bad);
            }
        }
    }
    best
}

fn diff(ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32), r: Rect, skip: &[Rect]) -> usize {
    let mut bad = 0;
    for y in r.y..r.bottom().min(ours.height) {
        for x in r.x..r.right().min(ours.width) {
            if skip.iter().any(|s| s.contains(x, y)) {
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

fn report(name: &str, ours: &Framebuffer, theirs: &Framebuffer, near: (i32, i32), skip: &[Rect], parts: &[(&str, Rect)]) -> usize {
    let (at, bad) = best(ours, theirs, near, skip);
    println!("{name}: {}x{} at {at:?}: {bad} of {} differ", ours.width, ours.height, ours.width * ours.height);
    for (p, r) in parts {
        println!("  {p}: {} of {} differ", diff(ours, theirs, at, *r, skip), r.w * r.h);
    }
    // BEVEL95_WHERE=1: each row with differences, its count and first and last column.
    if std::env::var("BEVEL95_WHERE").is_ok() {
        for y in 0..ours.height {
            let xs: Vec<i32> = (0..ours.width).filter(|&x| diff(ours, theirs, at, Rect::new(x, y, 1, 1), skip) > 0).collect();
            if let (Some(a), Some(b)) = (xs.first(), xs.last()) {
                println!("    row {y}: {} differ, x {a}..{b} (ours {:06X}, theirs {:06X})", xs.len(), ours.get(*a, y) & 0xFF_FFFF, theirs.get(a + at.0, y + at.1) & 0xFF_FFFF);
            }
        }
    }
    if std::env::var("BEVEL95_KEEP").is_ok() {
        write_png(&std::env::temp_dir().join(format!("np-ours-{name}.png")), ours);
        let mut cut = Framebuffer::new(ours.width, ours.height, 0);
        for y in 0..ours.height {
            for x in 0..ours.width {
                let (tx, ty) = (x + at.0, y + at.1);
                if tx >= 0 && ty >= 0 && tx < theirs.width && ty < theirs.height {
                    cut.set(x, y, theirs.get(tx, ty));
                }
            }
        }
        write_png(&std::env::temp_dir().join(format!("np-theirs-{name}.png")), &cut);
    }
    bad
}

/// The menu of title `title` as Bevel95 paints it in `era`, opened by the keyboard (its first entry
/// chosen, as the captures were taken), the text empty.
fn menu_of(era: Era, xp: bool, title: usize) -> Framebuffer {
    use bevel_core::paint::{self, MenuStyle};
    let face = if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" };
    let r = bevel_core::text::stored(face, 11, false).unwrap();
    let b = bevel_core::text::stored(face, 11, true).unwrap();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut w = NotepadWindow::new(era, bevel_core::notepad::window_icon_in(era, 16));
    w.set_look(era, xp);
    w.reached_by_keyboard(true);
    w.clipboard_has_text = false;
    let m = w.rows_menu(w.menu_rows(title));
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

#[test]
#[ignore = "needs the private captures"]
fn notepad_menus_in_95_2000_and_xp() {
    // Where each window's menu bar's first title starts on the screen: 95 (44, 44), 2000 (110, 110),
    // XP (22, 29) windows; a menu opens under its title (searched within 8 pixels).
    type Case<'a> = (&'a str, Era, bool, &'a [(usize, &'a str)], (i32, i32));
    let cases: &[Case] = &[
        ("win95", Era::Win95, false, &[(0, "file"), (1, "edit"), (2, "search"), (3, "help")], (48, 85)),
        // (98's since 2026-12-04, its File and Help as 95's)
        ("win98", Era::Win98, false, &[(0, "file"), (1, "edit"), (2, "search"), (3, "help")], (10, 42)),
        ("win2000", Era::Win2000, false, &[(0, "file"), (1, "edit"), (2, "format"), (3, "help")], (114, 151)),
        ("winxp", Era::Win2000, true, &[(0, "file"), (1, "edit"), (2, "format"), (3, "view"), (4, "help")], (26, 78)),
    ];
    for &(pc, era, xp, menus, (x0, y0)) in cases {
        let mut x = x0;
        for &(title, name) in menus {
            let ours = menu_of(era, xp, title);
            let theirs = capture(pc, &format!("menu-{name}-open"));
            // Search along the bar for the menu's place (titles differ in width).
            let mut found = ((0, 0), usize::MAX);
            for dx in -10..=60 {
                let (at, bad) = best(&ours, &theirs, (x + dx, y0), &[]);
                if bad < found.1 {
                    found = (at, bad);
                }
            }
            println!("{pc} {name}: {}x{} at {:?}: {} of {} differ", ours.width, ours.height, found.0, found.1, ours.width * ours.height);
            if std::env::var("BEVEL95_KEEP").is_ok() {
                report(&format!("{pc}-menu-{name}"), &ours, &theirs, found.0, &[], &[]);
            }
            x = found.0.0;
        }
    }
}

/// A kit form painted alone in `era` (`xp`: XP's frame and controls).
fn form_alone<F: Form>(form: &mut F, era: Era, xp: bool) -> Framebuffer {
    let face = if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" };
    let r = bevel_core::text::stored(face, 11, false).unwrap();
    let b = bevel_core::text::stored(face, 11, true).unwrap();
    let fonts = Fonts { regular: &r, bold: &b };
    form.layout(&fonts);
    let theme: &Theme = match (era, xp) {
        (Era::Win95, _) => &WIN95,
        (_, true) => &WINXP_DIALOGS,
        _ => &WIN2000,
    };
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

#[test]
#[ignore = "needs the private captures"]
fn notepad_dialogs_in_95_2000_and_xp() {
    use bevel_core::notepad::find::{FindDialog, Search};
    use bevel_core::notepad::goto::GoToDialog;
    let none = Search { down: true, ..Search::default() };
    let mut find95 = FindDialog::new(Era::Win95, &none);
    report("95 find", &form_alone(&mut find95, Era::Win95, false), &capture("win95", "dlg-find"), (94, 206), &[], &[]);
    // (2000's were opened by the keyboard: their access keys shown)
    let mut find2000 = FindDialog::new(Era::Win2000, &none);
    find2000.show_keys();
    report("2000 find", &form_alone(&mut find2000, Era::Win2000, false), &capture("win2000", "dlg-find"), (158, 272), &[], &[]);
    let mut replace = FindDialog::new_replace(Era::Win2000, &none, "");
    replace.show_keys();
    report("2000 replace", &form_alone(&mut replace, Era::Win2000, false), &capture("win2000", "dlg-replace"), (169, 225), &[], &[]);
    let mut goto2000 = GoToDialog::new(Era::Win2000, false, 3);
    goto2000.show_keys();
    report("2000 goto", &form_alone(&mut goto2000, Era::Win2000, false), &capture("win2000", "dlg-goto"), (116, 153), &[], &[]);
    let mut gotoxp = GoToDialog::new(Era::Win2000, true, 1);
    gotoxp.show_keys();
    report("XP goto", &form_alone(&mut gotoxp, Era::Win2000, true), &capture("winxp", "dlg-goto"), (24, 80), &[], &[]);
    let mut q = bevel_core::paint_app::question::SaveQuestion::new(Era::Win95, "The text in the Untitled file has changed.\n\nDo you want to save the changes?", false).titled("Notepad");
    let ours = form_alone(&mut q, Era::Win95, false);
    report("95 question", &ours, &capture("win95", "msg-save-changes"), (267, 240), &[], &[]);
}

#[test]
#[ignore = "needs the private captures"]
fn notepad_in_95_2000_and_xp() {
    let w = 600;
    // The parts of a classic window: caption, menu bar, the edit area.
    let classic = [("caption", Rect::new(0, 0, w, 22)), ("menu bar", Rect::new(0, 22, w, 20)), ("edit", Rect::new(0, 42, w, 369))];
    // The caret's cell (it blinks) is left out.
    report("95 first", &ours(Era::Win95, false, None, false), &capture("win95", "first-start-window"), (44, 44), &[Rect::new(7, 45, 2, 15)], &classic);
    report("95 typed", &ours(Era::Win95, false, Some(TYPED_95), false), &capture("win95", "typed"), (44, 44), &[], &classic);
    report("2000 first", &ours(Era::Win2000, false, None, false), &capture("win2000", "first-start-window"), (110, 110), &[Rect::new(7, 45, 2, 13)], &classic);
    report("2000 typed", &ours(Era::Win2000, false, Some(TYPED), false), &capture("win2000", "typed"), (110, 110), &[], &classic);
    let xp = [("caption", Rect::new(0, 0, w, 30)), ("menu bar", Rect::new(0, 30, w, 20)), ("edit and status", Rect::new(4, 50, w - 8, 380))];
    report("XP first", &ours(Era::Win2000, true, None, false), &capture("winxp", "first-start-window"), (22, 26), &[], &xp);
    report("XP typed", &ours(Era::Win2000, true, Some(TYPED), false), &capture("winxp", "typed"), (22, 26), &[], &xp);
    report("XP status bar", &ours(Era::Win2000, true, Some(TYPED), true), &capture("winxp", "status-bar"), (22, 26), &[], &xp);
}
