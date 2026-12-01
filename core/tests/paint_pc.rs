//! Paint against the owner's Windows 98 Reference PC (2026-12-01; the survey
//! `private/probes/paint/notes.md`, its whole windows in `private/probes/paint/whole/` and the
//! captures `private/reference/refs/vm/win98-truecolor-paint-*`). Ignored: it needs the private
//! captures. It reports every differing pixel per part and fails on any (the parts the first
//! version leaves out by design are counted apart).
//!
//!     cargo test -p bevel-core --test paint_pc -- --ignored --nocapture
//!
//! `BEVEL95_PAINT_SHOW=x,y,w,h` prints the first start's area in letters, ours beside 98's.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::paint_app::{PICTURE_SIZE, PaintWindow, Tool};
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, WIN98};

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

fn whole(name: &str) -> Framebuffer {
    png(&private().join("probes").join("paint").join("whole").join(format!("{name}.png")))
}

fn capture(name: &str) -> Framebuffer {
    png(&private().join("reference").join("refs").join("vm").join(format!("win98-truecolor-paint-{name}.png")))
}

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("MS Sans Serif", 11, false).unwrap(), bevel_core::text::stored("MS Sans Serif", 11, true).unwrap())
}

fn drawn(w: &mut PaintWindow) -> Framebuffer {
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    w.layout(&fonts);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    w.paint(&mut fb, &WIN98, &fonts);
    fb
}

/// Prints both pictures' pixels in `r` as letters (BEVEL95_PAINT_SHOW=x,y,w,h), for measuring.
fn show(ours: &Framebuffer, theirs: &Framebuffer) {
    let Ok(v) = std::env::var("BEVEL95_PAINT_SHOW") else { return };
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
        let b: String = (x0..x0 + w).map(|x| letter(theirs.get(x, y) & 0xFFFFFF)).collect();
        println!("{y:4} {a}   {b}");
    }
    println!("{}", legend.iter().enumerate().map(|(i, c)| format!("{}={c:06X}", KEYS[i.min(KEYS.len() - 1)] as char)).collect::<Vec<_>>().join(" "));
}

/// The differing pixels inside `r` (at `ours` + `at` against `theirs`): their count and the first few.
fn diff(ours: &Framebuffer, at: (i32, i32), theirs: &Framebuffer, r: Rect) -> (u32, Vec<String>) {
    diff_masked(ours, at, theirs, r, &[])
}

/// The same, leaving out `masks`.
fn diff_masked(ours: &Framebuffer, at: (i32, i32), theirs: &Framebuffer, r: Rect, masks: &[Rect]) -> (u32, Vec<String>) {
    let mut n = 0;
    let mut first = Vec::new();
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if masks.iter().any(|m| m.contains(x, y)) {
                continue;
            }
            let (p, q) = (ours.get(x - at.0, y - at.1) & 0xFFFFFF, theirs.get(x, y) & 0xFFFFFF);
            if p != q {
                n += 1;
                if first.len() < 12 {
                    first.push(format!("({x},{y}) ours {p:06X} 98 {q:06X}"));
                }
            }
        }
    }
    (n, first)
}

#[test]
#[ignore = "needs the owner's Windows 98 captures in private/"]
fn paint_matches_the_owners_windows_98() {
    let mut report = Vec::new();
    let mut by_design = Vec::new();
    let mut total = 0;
    let mut add = |name: &str, (n, first): (u32, Vec<String>)| {
        total += n;
        report.push(format!("{name}: {n} differ {}", first.join(" ")));
    };
    // 98's menu bar has Colors before Help; the first version leaves Colors out (decisions.md,
    // "Paint"), so from Colors' place on the two differ by design: counted apart.
    let (r, b) = fonts();
    let titles98 = bevel_core::window::menu_bar_layout(&Fonts { regular: &r, bold: &b }, &["&File", "&Edit", "&View", "&Image", "&Colors", "&Help"]);
    let colors_at = |d: i32| Rect::new(titles98[4].x + d, titles98[4].y + d, titles98[5].right() - titles98[4].x, titles98[4].h);
    // The first start: 275 x 400 at the screen's corner, the 400 x 300 picture, the Pencil.
    let mut w = PaintWindow::new(Era::Win98, PICTURE_SIZE);
    let ours = drawn(&mut w);
    let theirs = whole("win98-first-start-window");
    show(&ours, &theirs);
    assert_eq!((ours.width, ours.height), (theirs.width, theirs.height));
    let departure = colors_at(1);
    by_design.push(format!("first start: the left-out Colors title: {} differ", diff(&ours, (0, 0), &theirs, departure).0));
    let parts = [
        ("frame, caption and menu bar", Rect::new(0, 0, 275, 42)),
        ("tool box", Rect::new(4, 42, 57, 282)),
        ("workspace", Rect::new(61, 42, 210, 282)),
        ("color box", Rect::new(4, 324, 267, 49)),
        ("status bar", Rect::new(4, 373, 267, 23)),
        ("frame below", Rect::new(0, 396, 275, 4)),
        ("frame left", Rect::new(0, 42, 4, 354)),
        ("frame right", Rect::new(271, 42, 4, 354)),
    ];
    for (name, r) in parts {
        add(&format!("first start: {name}"), diff_masked(&ours, (0, 0), &theirs, r, &[departure]));
    }
    // Maximized at 800 x 600 (the bar 28 rows: the window 800 x 572).
    let mut w = PaintWindow::new(Era::Win98, PICTURE_SIZE);
    w.set_size((800, 572), true);
    let ours = drawn(&mut w);
    let theirs = whole("win98-maximized-window");
    let departure = colors_at(-3);
    by_design.push(format!("maximized: the left-out Colors title: {} differ", diff(&ours, (0, 0), &theirs, departure).0));
    add("maximized: whole window", diff_masked(&ours, (0, 0), &theirs, Rect::new(0, 0, 800, 572), &[departure]));
    // Each tool's options box and the other buttons (the captures are of the maximized window on
    // the whole screen; the pointer rests on the chosen tool's button, which is left out).
    for (tool, name) in [
        (Tool::FreeSelect, "freeselect"),
        (Tool::Select, "select"),
        (Tool::Eraser, "eraser"),
        (Tool::Fill, "fill"),
        (Tool::Pick, "pick"),
        (Tool::Magnifier, "magnifier"),
        (Tool::Pencil, "pencil"),
        (Tool::Brush, "brush"),
        (Tool::Airbrush, "airbrush"),
        (Tool::Text, "text"),
        (Tool::Line, "line"),
        (Tool::Curve, "curve"),
        (Tool::Rectangle, "rectangle"),
        (Tool::Polygon, "polygon"),
        (Tool::Ellipse, "ellipse"),
        (Tool::RoundRect, "roundrect"),
    ] {
        let mut w = PaintWindow::new(Era::Win98, PICTURE_SIZE);
        w.set_size((800, 572), true);
        w.tool = tool;
        let ours = drawn(&mut w);
        let theirs = capture(&format!("tool-{name}"));
        // The pointer (32 x 32) stands on the button and reaches into the ones under it.
        let b = w.layout_now().tool(tool.index()).unwrap();
        let pointer = Rect::new(b.x, b.y, 32, 48);
        add(&format!("tool box with {name} chosen"), diff_masked(&ours, (0, 0), &theirs, Rect::new(0, 38, 57, 270), &[pointer]));
        // In two captures the pointer's tip, coming down from the button, reaches the box's top.
        let tip = match tool {
            Tool::Ellipse => Rect::new(20, 241, 8, 5),
            Tool::RoundRect => Rect::new(44, 241, 8, 5),
            _ => Rect::new(0, 0, 0, 0),
        };
        add(&format!("options box with {name} chosen"), diff_masked(&ours, (0, 0), &theirs, Rect::new(8, 241, 41, 66), &[tip]));
    }
    println!("{}", report.join("\n"));
    println!("by design (not counted):\n{}", by_design.join("\n"));
    assert_eq!(total, 0, "pixels differ:\n{}", report.join("\n"));
}
