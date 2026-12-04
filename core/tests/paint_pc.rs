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
    // 98's menu bar has Colors before Help; the first version left Colors out (decisions.md,
    // "Paint"), so from Colors' place on the two differed by design: still counted apart (0 since
    // 2026-12-04, when 98's Colors menu came in).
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

/// A blob: its top-left and its rows.
type Blob = ((i32, i32), Vec<Vec<u8>>);

/// The blobs a survey script cut from a capture (`private/probes/paint/scratch/*-blobs.txt`): each
/// shape's top-left, size and rows ('.' empty, any other character a color).
fn blobs(name: &str) -> Vec<Blob> {
    let text = std::fs::read_to_string(private().join("probes").join("paint").join("scratch").join(name)).unwrap();
    let mut out: Vec<Blob> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.trim_start_matches('\u{feff}').strip_prefix("blob at (") {
            let (xy, _) = rest.split_once(')').unwrap();
            let (x, y) = xy.split_once(',').unwrap();
            out.push(((x.parse().unwrap(), y.parse().unwrap()), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(line.bytes().collect());
        }
    }
    out
}

/// The blob whose top-left is `at`.
fn blob(all: &[Blob], at: (i32, i32)) -> &Vec<Vec<u8>> {
    &all.iter().find(|b| b.0 == at).unwrap_or_else(|| panic!("no blob at {at:?}")).1
}

/// Pixels differing between a set of points (canvas coordinates) and a blob at `at` (any ink).
fn differ(points: &[(i32, i32)], rows: &[Vec<u8>], at: (i32, i32)) -> usize {
    let theirs: std::collections::HashSet<(i32, i32)> =
        rows.iter().enumerate().flat_map(|(y, r)| r.iter().enumerate().filter(|&(_, &c)| c != b'.').map(move |(x, _)| (at.0 + x as i32, at.1 + y as i32))).collect();
    let ours: std::collections::HashSet<(i32, i32)> = points.iter().copied().collect();
    ours.symmetric_difference(&theirs).count()
}

#[test]
#[ignore = "needs the owner's Windows 98 measurements in private/"]
fn shapes_match_98s() {
    use bevel_core::paint_app::tools;
    let mut report = Vec::new();
    let mut total = 0;
    // Lines 1 to 5 wide, from (24 + 70 k, 12 + 45 (w - 1)) by (40,0), (30,30), (40,13), (13,40).
    let lines = blobs("lines-blobs.txt");
    for w in 1..=5 {
        for (k, v) in [(40, 0), (30, 30), (40, 13), (13, 40)].into_iter().enumerate() {
            let a = (24 + 70 * k as i32, 12 + 45 * (w - 1));
            let pts = tools::wide_line_points(a, (a.0 + v.0, a.1 + v.1), w);
            let x0 = pts.iter().map(|p| p.0).min().unwrap();
            let y0 = pts.iter().map(|p| p.1).min().unwrap();
            let theirs = lines.iter().filter(|b| (b.0.1 - a.1).abs() < 8 && (b.0.0 - a.0).abs() < 4 && b.1.len() > 1 || (b.0 == (x0, y0))).map(|b| b.0).next();
            let n = theirs.map_or(pts.len(), |at| differ(&pts, blob(&lines, at), at));
            total += n;
            report.push(format!("line width {w} by {v:?}: {n} differ"));
        }
    }
    // Ellipses (row 21) at width 1; fill styles (row 171); width 3 (row 231).
    let shapes = blobs("shapes-blobs.txt");
    let ellipse = |at: (i32, i32), w: i32, h: i32, width: i32, inside: bool| -> Vec<(i32, i32)> {
        let m = tools::ellipse_mask(w, h, width);
        (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| m[(y * w + x) as usize] == 1 || (inside && m[(y * w + x) as usize] == 2)).map(|(x, y)| (at.0 + x, at.1 + y)).collect()
    };
    for (x, w, h) in [(20, 2, 2), (30, 3, 3), (41, 4, 4), (53, 5, 5), (66, 6, 6), (80, 7, 7), (95, 8, 8), (111, 10, 10), (129, 12, 12), (149, 15, 15), (172, 20, 12), (200, 31, 31)] {
        let n = differ(&ellipse((x, 21), w, h, 1, false), blob(&shapes, (x, 21)), (x, 21));
        total += n;
        report.push(format!("ellipse {w}x{h}: {n} differ"));
    }
    for (at, w, h, width, inside) in [((11, 171), 24, 16, 1, true), ((45, 171), 24, 16, 1, true), ((11, 231), 24, 16, 3, false), ((45, 231), 9, 9, 3, false)] {
        let n = differ(&ellipse(at, w, h, width, inside), blob(&shapes, at), at);
        total += n;
        report.push(format!("ellipse {w}x{h} width {width} inside {inside}: {n} differ"));
    }
    // Rounded rectangles (row 71) and rectangles (row 121) at width 1, through `draw_shape`.
    let drawn = |shape: tools::Shape, at: (i32, i32), w: i32, h: i32, width: i32, style: usize| -> Vec<(i32, i32)> {
        let mut p = bevel_core::paint_app::picture::Picture::new(300, 300, 0xFFFFFF);
        tools::draw_shape(&mut p, shape, at, (at.0 + w, at.1 + h), width, style, 0x000000, 0xFF0000);
        (0..300).flat_map(|y| (0..300).map(move |x| (x, y))).filter(|&(x, y)| p.get(x, y) != Some(0xFFFF_FFFF)).collect()
    };
    for (row, shape, name) in [(71, tools::Shape::RoundRect, "rounded rectangle"), (121, tools::Shape::Rectangle, "rectangle")] {
        for (x, w, h) in [(20, 2, 2), (30, 3, 3), (41, 4, 4), (53, 5, 5), (66, 6, 6), (80, 7, 7), (95, 8, 8), (111, 10, 10), (129, 12, 12), (149, 15, 15), (172, 20, 12), (200, 31, 31)] {
            let n = differ(&drawn(shape, (x, row), w, h, 1, 0), blob(&shapes, (x, row)), (x, row));
            total += n;
            report.push(format!("{name} {w}x{h}: {n} differ"));
        }
    }
    for (at, shape, w, h, width, style) in [
        ((79, 171), tools::Shape::RoundRect, 24, 16, 1, 1),
        ((113, 171), tools::Shape::RoundRect, 24, 16, 1, 2),
        ((147, 171), tools::Shape::Rectangle, 24, 16, 1, 1),
        ((181, 171), tools::Shape::Rectangle, 24, 16, 1, 2),
        ((65, 231), tools::Shape::RoundRect, 24, 16, 3, 0),
        ((99, 231), tools::Shape::RoundRect, 9, 9, 3, 0),
        ((119, 231), tools::Shape::Rectangle, 24, 16, 3, 0),
        ((153, 231), tools::Shape::Rectangle, 9, 9, 3, 0),
    ] {
        let n = differ(&drawn(shape, at, w, h, width, style), blob(&shapes, at), at);
        total += n;
        report.push(format!("{shape:?} {w}x{h} width {width} style {style}: {n} differ"));
    }
    println!("{}", report.join("\n"));
    // Exact by now: lines 1 wide, the ellipses 1 wide at every captured size with both fill styles
    // and 3 wide at 24 x 16, every rectangle, the rounded rectangles up to 15 x 15. PROVISIONAL
    // (counted apart, decisions.md "Paint"): lines 2 to 5 wide, a 3-wide ellipse of 9 x 9, the
    // rounded rectangles over 15 (their 16 x 16 corners are not yet 98's).
    let open = |l: &str| ["line width 2", "line width 3", "line width 4", "line width 5", "9x9 width 3", "rounded rectangle 20x12", "rounded rectangle 31x31", "RoundRect 24x16"].iter().any(|p| l.contains(p));
    let count = |l: &str| l.rsplit(": ").next().and_then(|s| s.split(' ').next()).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
    let exact: usize = report.iter().filter(|l| !open(l)).map(|l| count(l)).sum();
    let provisional: usize = report.iter().filter(|l| open(l)).map(|l| count(l)).sum();
    println!("exact families: {exact} differ; provisional: {provisional} differ (of {total})");
    assert_eq!(exact, 0, "{}", report.join("\n"));
}
/// "Save changes to untitled?" against 98's (`msg-save-changes`: the box at 267, 227).
#[test]
#[ignore = "needs the owner's Windows 98 captures in private/"]
fn the_save_question_matches_98s() {
    use bevel_core::paint_app::question::SaveQuestion;
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut q = SaveQuestion::new(Era::Win98, "Save changes to untitled?", false);
    q.layout(&fonts);
    assert_eq!(q.size(), (266, 119));
    let mut fb = Framebuffer::new(266, 119, 0);
    q.paint(&mut fb, &WIN98, &fonts);
    let theirs = capture("msg-save-changes");
    show(&fb, &Framebuffer { width: 266, height: 119, pixels: (0..119).flat_map(|y| (0..266).map(move |x| (x, y))).map(|(x, y)| theirs.get(267 + x, 227 + y)).collect() });
    let (n, first) = diff(&fb, (267, 227), &theirs, Rect::new(267, 227, 266, 119));
    println!("save question: {n} pixels differ {first:?}");
    assert_eq!(n, 0);
}

/// Where window `ours` lies in a capture: the first place where its title bar's and frame's
/// first pixels match.
fn find_window(ours: &Framebuffer, theirs: &Framebuffer) -> Option<(i32, i32)> {
    let probe: Vec<(i32, i32)> = (0..ours.width.min(60)).map(|x| (x, 2)).chain((0..ours.height.min(40)).map(|y| (1, y))).collect();
    for oy in 0..=theirs.height - ours.height {
        for ox in 0..=theirs.width - ours.width {
            if probe.iter().all(|&(x, y)| theirs.get(ox + x, oy + y) & 0xFF_FFFF == ours.get(x, y) & 0xFF_FFFF) {
                return Some((ox, oy));
            }
        }
    }
    None
}

#[test]
#[ignore = "needs the reference captures"]
fn the_dialogs_match_98s() {
    use bevel_core::paint_app::dialogs::PaintDialog;
    let (r, b) = fonts();
    let fonts = Fonts { regular: &r, bold: &b };
    let mut total = 0;
    // Each dialog's allowance: the pixels that differed when this test was made to assert (the
    // review of 2026-12-03, C4: it printed and asserted nothing). The title bars' gradient steps
    // one level off, and Attributes is not found where it lies in its capture (compared at 0,0):
    // known, PROVISIONAL; the test fails when a count grows.
    for (name, mut d, allowed) in [
        ("dlg-flip-rotate", PaintDialog::flip_rotate(Era::Win98), 7394),
        ("dlg-custom-zoom", PaintDialog::custom_zoom(Era::Win98, 1), 7450),
        ("attributes-default", PaintDialog::attributes(Era::Win98, (400, 300)), 36040),
    ] {
        d.layout(&fonts);
        let (w, h) = d.size();
        let mut fb = Framebuffer::new(w, h, 0);
        d.paint(&mut fb, &WIN98, &fonts);
        let theirs = capture(name);
        let at = find_window(&fb, &theirs).expect("the window is found in its capture");
        let (n, first) = diff(&fb, at, &theirs, Rect::new(at.0, at.1, w, h));
        println!("{name}: {w} x {h} at {at:?}, {n} pixels differ, first {first:?}");
        assert!(n <= allowed, "{name}: {n} pixels differ, more than the {allowed} allowed");
        total += n;
    }
    println!("dialogs: {total} pixels differ in all");
}

#[test]
#[ignore = "needs 98's saved files in private/"]
fn a_saved_picture_is_byte_for_byte_98s_file() {
    use bevel_core::paint_app::bmp;
    let dir = private().join("probes").join("paint").join("files").join("saved").join("win98");
    let mut checked = 0;
    for name in ["p24.bmp", "p16.bmp", "p256.bmp", "pmono.bmp"] {
        let theirs = std::fs::read(dir.join(name)).unwrap();
        let picture = bmp::read24(&theirs).unwrap_or_else(|| panic!("{name} is a 24-bit bitmap"));
        let ours = bmp::write24(&picture);
        assert_eq!(ours, theirs, "{name}: Paint's file differs from 98's");
        checked += 1;
        println!("{name}: {} bytes, identical to 98's", ours.len());
    }
    assert_eq!(checked, 4);
}