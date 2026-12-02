//! Display Properties' Effects page against the owner's Reference PCs (2026-12-02, GitHub issue
//! 18): `private/reference/refs/vm/win98-truecolor-display-effects.png` (the window at 110,110)
//! and `win2000-truecolor-display-effects.png` (at 0,0). Ignored: it needs the private captures.
//! It counts every differing pixel of the page's chrome (the frame, the title, the page, the two
//! groups, the list's frame, the buttons' frames, OK, Cancel and Apply) and fails on any; the
//! parts Bevel95 changes on purpose are counted apart and reported: the tab row (two tabs where
//! the originals had six), the list's inside (Bevel95's own icons, a sixth icon's scroll thumb),
//! the two buttons' words (Hide Icon / Show All for Change Icon... / Default Icon), and the
//! grayed boxes (usable on the PCs).
//!
//!     cargo test -p bevel-core --test effects_pc -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::desktop_icons::{System, own_icon_list};
use bevel_core::display::Choice;
use bevel_core::display::effects;
use bevel_core::display::form::{DisplayProperties, Part};
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, Theme, WIN98, WIN2000};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("reference").exists()).expect("the private folder")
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

/// Prints both pictures' pixels in a window rectangle as letters (BEVEL95_EFFECTS_SHOW=x,y,w,h).
fn show(ours: &Framebuffer, theirs: &Framebuffer, at: (i32, i32)) {
    let Ok(v) = std::env::var("BEVEL95_EFFECTS_SHOW") else { return };
    let n: Vec<i32> = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    let [x0, y0, w, h] = n[..] else { return };
    const KEYS: &[u8] = b".#ox+*=abcdefghijklmnpqrstuvwyz";
    let mut legend: Vec<u32> = Vec::new();
    let mut letter = |c: u32| {
        let i = legend.iter().position(|&l| l == c).unwrap_or_else(|| {
            legend.push(c);
            legend.len() - 1
        });
        KEYS[i.min(KEYS.len() - 1)] as char
    };
    for y in y0..y0 + h {
        let a: String = (x0..x0 + w).map(|x| letter(ours.get(x, y) & 0xFFFFFF)).collect();
        let b: String = (x0..x0 + w).map(|x| letter(theirs.get(x + at.0, y + at.1) & 0xFFFFFF)).collect();
        println!("{y:4} {a}   {b}");
    }
    println!("{}", legend.iter().enumerate().map(|(i, c)| format!("{}={c:06X}", KEYS[i.min(KEYS.len() - 1)] as char)).collect::<Vec<_>>().join(" "));
}

/// The page as Bevel95 draws it for the capture's state: the Effects page chosen, the list with
/// the keyboard, the first icon selected, nothing changed.
fn ours(era: Era, theme: &Theme) -> Framebuffer {
    let (r, b) = (bevel_core::text::stored(theme.font_face, theme.font_px, false).unwrap(), bevel_core::text::stored(theme.font_face, theme.font_px, true).unwrap());
    let fonts = Fonts { regular: &r, bold: &b };
    let mut p = DisplayProperties::new(era, Choice::plain());
    p.set_icons(own_icon_list(era, false).into_iter().map(|s: System| (s, true)).collect());
    p.show_page(1);
    p.focus = Part::IconList;
    p.show_keys = true;
    let mut fb = Framebuffer::new(404, 448, 0);
    p.paint(&mut fb, theme, &fonts);
    fb
}

#[test]
#[ignore = "needs the owner's Reference PC captures in private/"]
fn the_effects_page_matches_the_reference_pcs() {
    let mut failures = Vec::new();
    for (era, theme, file, at) in [
        (Era::Win98, &WIN98, "win98-truecolor-display-effects", (110, 110)),
        (Era::Win2000, &WIN2000, "win2000-truecolor-display-effects", (0, 0)),
    ] {
        let theirs = png(&private().join("reference").join("refs").join("vm").join(format!("{file}.png")));
        let ours = ours(era, theme);
        show(&ours, &theirs, at);
        let l = effects::layout(era);
        // The parts that differ on purpose, each counted apart (window pixels).
        let mut apart: Vec<(&str, Rect)> = vec![
            ("the tab row (2 tabs, the originals' 6)", Rect::new(9, 27, 386, 25)),
            ("the list's inside (Bevel95's own icons)", l.list.inset(2, 2, 2, 2)),
            ("the first button's words", l.toggle.inset(3, 3, 3, 3)),
            ("the second button's words", l.show_all.inset(3, 3, 3, 3)),
        ];
        if let Some(w) = l.web {
            apart.push(("the web box (grayed)", w));
        }
        for &(r, label, _) in &l.checks {
            apart.push((label, r));
        }
        if let Some(c) = l.combo {
            apart.push(("2000's list (grayed)", c));
        }
        let mut counts = vec![0u32; apart.len()];
        let mut chrome = 0u32;
        let mut first = Vec::new();
        for y in 0..448 {
            for x in 0..404 {
                let (p, q) = (ours.get(x, y) & 0xFFFFFF, theirs.get(x + at.0, y + at.1) & 0xFFFFFF);
                let k = apart.iter().position(|(_, r)| r.contains(x, y));
                if p == q {
                    continue;
                }
                match k {
                    Some(k) => counts[k] += 1,
                    None => {
                        chrome += 1;
                        if first.len() < 16 {
                            first.push(format!("({x},{y}) ours {p:06X} theirs {q:06X}"));
                        }
                    }
                }
            }
        }
        let total: i64 = 404 * 448 - apart.iter().map(|(_, r)| i64::from(r.w * r.h)).sum::<i64>();
        println!("{file}: the page's chrome: {chrome} of about {total} pixels differ {}", first.join(" "));
        for ((name, r), n) in apart.iter().zip(&counts) {
            println!("  on purpose: {name}: {n} of {} differ", r.w * r.h);
        }
        if chrome > 0 {
            failures.push(format!("{file}: {chrome}"));
        }
        // 98's first two icons are the original's two (My Computer selected, My Documents): in
        // their cells every pixel must be where the PC has it (the white, the selection color, the
        // rest); their colors are the desktop's pictures (the shell's image list, which changes
        // nearly every color slightly: 9F9F9F for the file's 999999), where the PC's list drew the
        // files' own, counted and reported (2000 lists My Documents first, as its desktop).
        if era == Era::Win98 {
            let inside = l.list.inset(2, 2, 2, 2);
            let cells = Rect::new(inside.x, inside.y, 150, inside.h - 16);
            // White and near white (the image list makes the file's F8F8F8 white), the selection
            // color, the rest.
            let class = |p: u32| match p & 0xFFFFFF {
                0x000080 => 1,
                q if (q >> 16) & 0xFF >= 0xF0 && (q >> 8) & 0xFF >= 0xF0 && q & 0xFF >= 0xF0 => 0,
                _ => 2,
            };
            let (mut placed, mut colored) = (0, 0);
            for y in cells.y..cells.bottom() {
                for x in cells.x..cells.right() {
                    let (p, q) = (ours.get(x, y), theirs.get(x + at.0, y + at.1));
                    placed += u32::from(class(p) != class(q));
                    colored += u32::from(p & 0xFFFFFF != q & 0xFFFFFF);
                }
            }
            println!(
                "  98's first two icons (the original's own): {placed} of {} out of place; {colored} differ in color (the desktop's pictures)",
                cells.w * cells.h
            );
            if placed > 0 {
                failures.push(format!("{file}: the first two icons: {placed} out of place"));
            }
        }
    }
    assert!(failures.is_empty(), "chrome pixels differ: {failures:?}");
}
