//! The browser's frame (`bevel_core::web`): golden pictures of its window in the 98 look (Internet
//! Explorer 4.01) and the 2000 look (5.01), compared pixel for pixel with `tests/golden/web-*.png`;
//! and, ignored by default, a comparison by part with the owner's Reference PCs' captures
//! (`<era>-truecolor-ie-page-local.png`, not public: found where `BEVEL95_REFS` points, else in
//! `BEVEL95_PRIVATE`'s `reference/refs`, else in a `private/reference/refs` folder above the
//! checkout).
//!
//! The golden pictures are rewritten only on request:
//! `cargo test -p bevel-core --test web_browser -- --ignored --exact regenerate_web_golden_images`.
//! The comparison: `cargo test -p bevel-core --test web_browser -- --ignored --exact compare_with_the_reference_pcs --nocapture`
//! (with `BEVEL95_OUT` set, it writes each capture, ours and the differences there).

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::folder::explorer::Tool;
use bevel_core::kit::Form;
use bevel_core::text::{Font, Fonts, fixture_name};
use bevel_core::theme::{Era, Theme, WIN98, WIN2000, rgb};
use bevel_core::web::scroll::{PageScroll, ScrollPart};
use bevel_core::web::{BrowserWindow, Part};

fn test_dir(sub: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join(sub)
}

fn load_font(theme: &Theme, bold: bool) -> Font {
    let path = test_dir("fixtures").join(fixture_name(theme.font_face, theme.font_px, bold));
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Font::parse(&src).unwrap().with_period_glyphs()
}

fn theme(era: Era) -> &'static Theme {
    if era == Era::Win2000 { &WIN2000 } else { &WIN98 }
}

/// What a scene shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// The Reference PCs' `*-ie-page-local`: C:\page1.htm loaded, Back and Forward grayed.
    LocalPage,
    /// A page on its way: the logo part way round, the progress part half full, the pointer on
    /// Stop, Back usable.
    Loading,
    /// A long, wide page scrolled down and across: both classic bars with their thumbs, the down
    /// arrow held.
    Scrolled,
}

fn scene(era: Era, shown: Shown) -> Framebuffer {
    let theme = theme(era);
    let (regular, bold) = (load_font(theme, false), load_font(theme, true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let mut w = BrowserWindow::new(era, (600, 411));
    w.layout(&fonts);
    match shown {
        Shown::LocalPage => {
            w.with_nav(|n| {
                n.starting("file:///C:/page1.htm");
                n.source_changed("file:///C:/page1.htm");
                n.title_changed("A local page");
                n.completed();
                // On 2000 the page had been reached from another (Back usable), and keys had been
                // used (the access keys underlined).
                n.history_changed(era == Era::Win2000, false);
            });
            if era == Era::Win2000 {
                w.show_keys();
            }
        }
        Shown::Loading => {
            w.with_nav(|n| {
                n.source_changed("https://web.archive.org/");
                n.title_changed("Internet Archive: Wayback Machine");
                n.history_changed(true, false);
                n.starting("https://web.archive.org/web/1998/");
                n.content_loading();
            });
            for _ in 0..12 {
                w.tick();
            }
            let stop = w.rect(Part::Tool(Tool::Stop)).unwrap();
            w.hover(stop.x + 5, stop.y + 5);
        }
        Shown::Scrolled => {
            w.with_nav(|n| {
                n.source_changed("file:///C:/long.htm");
                n.title_changed("A long test page");
                n.completed();
            });
            w.set_scroll(PageScroll::parse("bevel95-scroll 300 900 560 250 1400 2400"));
            let (v, _) = w.bars();
            let v = v.unwrap();
            let down = (v.rect.x + 4, v.rect.bottom() - 4);
            w.press(Some(Part::Bar(ScrollPart::Down)), down.0, down.1);
        }
    }
    w.layout(&fonts);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    w.paint(&mut fb, theme, &fonts);
    fb
}

fn scenes() -> Vec<(&'static str, Framebuffer)> {
    vec![
        ("web-98-page", scene(Era::Win98, Shown::LocalPage)),
        ("web-98-loading", scene(Era::Win98, Shown::Loading)),
        ("web-2000-page", scene(Era::Win2000, Shown::LocalPage)),
        ("web-2000-loading", scene(Era::Win2000, Shown::Loading)),
        ("web-98-scrolled", scene(Era::Win98, Shown::Scrolled)),
        ("web-2000-scrolled", scene(Era::Win2000, Shown::Scrolled)),
    ]
}

// ---- PNG in/out (RGB, 8 bits), as golden.rs ----

fn png_bytes(fb: &Framebuffer) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    bytes
}

fn read_png(path: &Path) -> Result<Framebuffer, String> {
    let file = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
    let mut reader = png::Decoder::new(file).read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("image too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let channels = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(format!("expected 8-bit RGB, found {other:?}")),
    };
    if info.bit_depth != png::BitDepth::Eight {
        return Err(format!("expected 8 bits, found {:?}", info.bit_depth));
    }
    let bytes = &buf[..info.line_size * info.height as usize];
    let pixels = bytes.chunks(channels).map(|p| rgb(u32::from_be_bytes([0, p[0], p[1], p[2]]))).collect();
    Ok(Framebuffer { width: info.width as i32, height: info.height as i32, pixels })
}

#[test]
fn web_golden_images_match() {
    let mut failures = Vec::new();
    for (name, image) in scenes() {
        let path = test_dir("golden").join(format!("{name}.png"));
        match read_png(&path) {
            Ok(expected) if (expected.width, expected.height) != (image.width, image.height) => {
                failures.push(format!("{name}: another size"));
            }
            Ok(expected) => {
                let count = expected.pixels.iter().zip(&image.pixels).filter(|(a, b)| (**a ^ **b) & 0xFF_FFFF != 0).count();
                if count != 0 {
                    std::fs::write(path.with_extension("actual.png"), png_bytes(&image)).unwrap();
                    failures.push(format!("{name}: {count} pixels differ"));
                }
            }
            Err(e) => failures.push(format!("{name}: cannot read {} ({e})", path.display())),
        }
    }
    assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
}

#[test]
#[ignore = "rewrites the browser's golden images"]
fn regenerate_web_golden_images() {
    for (name, image) in scenes() {
        let path = test_dir("golden").join(format!("{name}.png"));
        std::fs::write(&path, png_bytes(&image)).unwrap();
        println!("wrote {}", path.display());
    }
}

/// Brief 124: the frame in 16 and 256 colors (the look's themes and the project's color rules for
/// pictures, `colors16::draw_picture`), written into `private/probes/ie/built/colors/` to look at:
/// the Reference PCs have no capture of Internet Explorer in those colors. The page itself is the
/// engine's and is not drawn here.
#[test]
#[ignore = "writes pictures into private/ to look at"]
fn write_frames_in_16_and_256_colors() {
    use bevel_core::theme::{Depth, theme_in};
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("private").join("probes").join("ie").join("built").join("colors");
    std::fs::create_dir_all(&out).unwrap();
    for era in [Era::Win98, Era::Win2000] {
        for (depth, name) in [(Depth::Sixteen, "16"), (Depth::TwoFiftySix, "256")] {
            let theme = theme_in(era, depth);
            let (regular, bold) = (load_font(theme, false), load_font(theme, true));
            let fonts = Fonts { regular: &regular, bold: &bold };
            let mut w = BrowserWindow::new(era, (600, 411));
            w.layout(&fonts);
            w.with_nav(|n| {
                n.source_changed("https://web.archive.org/");
                n.title_changed("Internet Archive: Wayback Machine");
                n.history_changed(true, false);
                n.starting("https://web.archive.org/web/1998/");
                n.content_loading();
            });
            for _ in 0..12 {
                w.tick();
            }
            w.layout(&fonts);
            let (width, height) = w.size();
            let mut fb = Framebuffer::new(width, height, 0);
            w.paint(&mut fb, theme, &fonts);
            let file = out.join(format!("{}-{name}-colors.png", if era == Era::Win98 { "98" } else { "2000" }));
            std::fs::write(&file, png_bytes(&fb)).unwrap();
            let colors: std::collections::BTreeSet<u32> = fb.pixels.iter().map(|p| p & 0xFF_FFFF).collect();
            println!("{}: {} colors", file.display(), colors.len());
        }
    }
}

// ---- the comparison with the Reference PCs ----

fn refs_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("BEVEL95_REFS") {
        return Some(PathBuf::from(d));
    }
    if let Some(p) = std::env::var_os("BEVEL95_PRIVATE") {
        return Some(PathBuf::from(p).join("reference").join("refs"));
    }
    // A checkout, or a worktree inside the private folder: the nearest private/reference/refs above.
    let mut dir = Some(Path::new(env!("CARGO_MANIFEST_DIR")));
    while let Some(d) = dir {
        let refs = d.join("private").join("reference").join("refs");
        if refs.join("vm").is_dir() {
            return Some(refs);
        }
        if d.file_name().is_some_and(|n| n == "private") && d.join("reference").join("refs").join("vm").is_dir() {
            return Some(d.join("reference").join("refs"));
        }
        dir = d.parent();
    }
    None
}

/// The window's parts compared, in window pixels (the page's inside is the page's own and left out:
/// only its sunken edge counts).
fn parts(era: Era) -> Vec<(&'static str, Vec<Rect>)> {
    let (w, h) = (600, 411);
    // 98's toolbar band is 40 rows, 2000's 22.
    let tool_h = if era == Era::Win2000 { 22 } else { 40 };
    let address_y = 49 + tool_h + 2;
    let page_y = address_y + 22 + 5;
    let page = Rect::new(4, page_y, 592, h - 4 - 20 - page_y);
    // Home's right edge: 98's 261 + 55; 2000's Stop at 115, three buttons of 24.
    let home_right = if era == Era::Win2000 { 115 + 3 * 24 } else { 261 + 55 };
    vec![
        ("frame", vec![Rect::new(0, 0, w, 4), Rect::new(0, 0, 4, h), Rect::new(w - 4, 0, 4, h), Rect::new(0, h - 4, w, 4)]),
        ("title bar", vec![Rect::new(4, 4, w - 8, 18)]),
        ("rebar edges", vec![Rect::new(4, 22, w - 8, 3), Rect::new(4, 22, 7, page_y - 22), Rect::new(w - 6, 22, 2, page_y - 22)]),
        ("menu band", vec![Rect::new(11, 25, w - 17, 24)]),
        // The buttons of this pass (Back to Home), and the rest of the band, where the PCs had
        // Search, Favorites, History... (left out in this pass: these differ by design).
        ("toolbar band, Back to Home", vec![Rect::new(11, 49, home_right - 11, tool_h + 2)]),
        ("toolbar band, the buttons left out", vec![Rect::new(home_right, 49, w - 6 - home_right, tool_h + 2)]),
        ("address band", vec![Rect::new(11, address_y, w - 17, page_y - address_y)]),
        ("page edge", vec![Rect::new(page.x, page.y, page.w, 2), Rect::new(page.x, page.y, 2, page.h), Rect::new(page.right() - 2, page.y, 2, page.h), Rect::new(page.x, page.bottom() - 2, page.w, 2)]),
        ("status bar", vec![Rect::new(4, page.bottom(), w - 8, h - 4 - page.bottom())]),
        // The page's vertical scroll bar, idle (the page fits): Bevel95's own, inside the edge.
        ("page's scroll bar", vec![Rect::new(page.right() - 2 - 16, page.y + 2, 16, page.h - 4)]),
    ]
}

#[test]
#[ignore = "needs the Reference PCs' captures, which are not public"]
fn compare_with_the_reference_pcs() {
    let Some(dir) = refs_dir() else { panic!("no reference captures found (BEVEL95_REFS, BEVEL95_PRIVATE)") };
    let out = std::env::var_os("BEVEL95_OUT").map(PathBuf::from);
    let mut report = Vec::new();
    for (era, file, at) in [(Era::Win98, "win98-truecolor-ie-page-local.png", (110, 110)), (Era::Win2000, "win2000-truecolor-ie-page-local.png", (0, 0))] {
        let capture = read_png(&dir.join("vm").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let ours = scene(era, Shown::LocalPage);
        let mut marks = Framebuffer::new(ours.width, ours.height, 0);
        let mut total = (0, 0);
        for (name, rects) in parts(era) {
            let mut seen = std::collections::HashSet::new();
            let (mut n, mut differ) = (0, 0);
            for r in rects {
                for y in r.y..r.bottom() {
                    for x in r.x..r.right() {
                        if !seen.insert((x, y)) {
                            continue;
                        }
                        n += 1;
                        let a = capture.get(x + at.0, y + at.1) & 0xFF_FFFF;
                        let b = ours.get(x, y) & 0xFF_FFFF;
                        if a != b {
                            differ += 1;
                            marks.set(x, y, rgb(0xFF0000));
                        } else {
                            marks.set(x, y, rgb(0x00A000));
                        }
                    }
                }
            }
            total = (total.0 + n, total.1 + differ);
            report.push(format!("{file}: {name}: {differ} of {n} pixels differ"));
        }
        report.push(format!("{file}: all parts: {} of {} pixels differ", total.1, total.0));
        if let Some(out) = &out {
            // The capture's window, ours and the differences side by side.
            let (w, h) = (ours.width, ours.height);
            let mut sheet = Framebuffer::new(3 * w + 20, h, rgb(0xFFFFFF));
            for y in 0..h {
                for x in 0..w {
                    sheet.set(x, y, capture.get(x + at.0, y + at.1));
                    sheet.set(w + 10 + x, y, ours.get(x, y));
                    let m = marks.get(x, y) & 0xFF_FFFF;
                    sheet.set(2 * w + 20 + x, y, if m == 0 { rgb(0xFFFFFF) } else { rgb(m) });
                }
            }
            std::fs::create_dir_all(out).unwrap();
            std::fs::write(out.join(format!("compare-{}.png", if era == Era::Win2000 { "2000" } else { "98" })), png_bytes(&sheet)).unwrap();
            std::fs::write(out.join(format!("ours-{}.png", if era == Era::Win2000 { "2000" } else { "98" })), png_bytes(&ours)).unwrap();
        }
    }
    println!("{}", report.join("\n"));
}
