//! XP's Display Properties (the Desktop tab) and Desktop Items under the XP style, compared with the
//! owner's XP captures (`private/probes/xp-display/whole/*.png`: each window cut alone). Ignored: it
//! needs the private captures.
//!
//!     cargo test -p bevel-core --test xp_display_pc -- --ignored --nocapture
//!
//! Counted apart (not chrome): the tab row (XP's sheet has five tabs, Bevel95 shows only Desktop;
//! Desktop Items' Web tab is not shown), the monitor's screen (the preview), the Background list's
//! inside (XP's own wallpapers are listed there, Bevel95 has only (None) and Bliss), the Color button
//! (grayed here, live there), the controls Bevel95 adds or grays.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::display::form::{DisplayProperties, DisplayWindow};
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::luna;
use bevel_core::text::Fonts;
use bevel_core::theme::WINXP_DIALOGS;

fn private() -> PathBuf {
    std::env::var_os("BEVEL95_PRIVATE").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("private"))
}

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]))
        .collect();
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

/// `form` painted as the window host paints it under the XP style.
pub fn xp<F: Form>(form: &mut F) -> Framebuffer {
    let regular = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let bold = bevel_core::text::stored("Tahoma", 11, true).unwrap();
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

/// Compares `ours` with `theirs` (same size): pixels that differ outside `apart`, inside it, and a
/// picture of the differences written to the private folder.
fn compare(name: &str, ours: &Framebuffer, theirs: &Framebuffer, apart: &[Rect]) -> (usize, usize) {
    assert_eq!((ours.width, ours.height), (theirs.width, theirs.height), "{name}: the window's size");
    let (mut chrome, mut away) = (0, 0);
    let mut diff = Framebuffer::new(ours.width, ours.height, 0xFFFF_FFFF);
    let mut first = Vec::new();
    for y in 0..ours.height {
        for x in 0..ours.width {
            let (a, b) = (ours.get(x, y) & 0xFF_FFFF, theirs.get(x, y) & 0xFF_FFFF);
            if a == b {
                diff.set(x, y, 0xFF00_0000 | (((b >> 2) & 0x3F3F3F) + 0xC0C0C0));
                continue;
            }
            if apart.iter().any(|r| r.contains(x, y)) {
                away += 1;
                diff.set(x, y, 0xFF00_80FF);
            } else {
                chrome += 1;
                let far = [16, 8, 0].iter().any(|k| ((a >> k) & 0xFF).abs_diff((b >> k) & 0xFF) > 2);
                if far {
                    *FAR.lock().unwrap() += 1;
                }
                diff.set(x, y, if far { 0xFFFF_0000 } else { 0xFFFF_C000 });
                if first.len() < 12 {
                    first.push(format!("({x},{y}) ours {a:06X} XP {b:06X}"));
                }
            }
        }
    }
    let out = private().join("probes").join("xp-display");
    write_png(&out.join(format!("{name}-ours.png")), ours);
    write_png(&out.join(format!("{name}-diff.png")), &diff);
    let far = std::mem::take(&mut *FAR.lock().unwrap());
    println!("{name}: {chrome} chrome pixels differ ({far} by more than 2 levels), {away} counted apart; first {first:?}");
    (chrome, away)
}

/// Chrome pixels that differ by more than 2 levels in a colour (the rest: smoothing and gradients
/// one or two levels off).
static FAR: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

#[test]
#[ignore = "needs the owner's XP captures in private/probes/xp-display"]
fn xp_display_properties_match_the_owners_xp() {
    let theirs = read_png(&private().join("probes").join("xp-display").join("whole").join("display-properties-desktop.png"));
    let regular = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let bold = bevel_core::text::stored("Tahoma", 11, true).unwrap();
    let props = DisplayProperties::new_xp(bevel_core::display::xp_default());
    let mut w = DisplayWindow::new(props, &Fonts { regular: &regular, bold: &bold });
    let ours = xp(&mut w);
    // In XP's window: the tab row; the monitor's screen; the list's inside; the Color button.
    let apart = [
        Rect::new(9, 34, 330, 24),
        Rect::new(125, 91, 152, 112),
        Rect::new(25, 265, 270, 112),
        Rect::new(306, 362, 75, 22),
        // Customize Desktop... (grayed until Desktop Items is built)
        Rect::new(24, 383, 135, 23),
        // the rounded top corners keep what lay behind the window in the capture
        Rect::new(0, 0, 6, 6),
        Rect::new(398, 0, 6, 6),
    ];
    let (chrome, _) = compare("display-desktop", &ours, &theirs, &apart);
    // Today's count (2026-12-02): the stored Tahoma's letters differ from XP's own Tahoma, and the
    // page's gradient is a level or two off; the test fails when the count grows.
    assert!(chrome <= ALLOWED_DESKTOP, "{chrome} chrome pixels differ, more than {ALLOWED_DESKTOP}");
}

/// The Desktop tab's chrome pixels that differ today (see the test).
const ALLOWED_DESKTOP: usize = 35_039;

/// Pixels of `ours` and `theirs` that differ inside any of `rects` (and not inside `outside`).
fn differing(ours: &Framebuffer, theirs: &Framebuffer, rects: &[Rect], outside: &[Rect]) -> usize {
    let mut n = 0;
    for y in 0..ours.height {
        for x in 0..ours.width {
            if rects.iter().any(|r| r.contains(x, y)) && !outside.iter().any(|r| r.contains(x, y)) && ours.get(x, y) & 0xFF_FFFF != theirs.get(x, y) & 0xFF_FFFF {
                n += 1;
            }
        }
    }
    n
}

/// Desktop Items (XP's General tab), against `desktop-items-general-ticked` (its three boxes ticked).
/// Counted apart, each on its own line: what Bevel95 adds (the Internet Explorer and Recycle Bin
/// boxes, the group's 23 taller rows), what it grays (Change Icon..., Restore Default, the cleanup
/// group's sentence, box and button), the Web tab XP has, the corners; the words (every label's
/// letters: XP's own Tahoma draws some letters a pixel apart from the stored one) are counted inside
/// the chrome and again on their own line.
#[test]
#[ignore = "needs the owner's XP captures in private/probes/xp-display"]
fn xp_desktop_items_match_the_owners_xp() {
    use bevel_core::desktop_icons::System;
    use bevel_core::display::items::DesktopItems;
    let theirs = read_png(&private().join("probes").join("xp-display").join("whole").join("desktop-items-general-ticked.png"));
    let regular = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let bold = bevel_core::text::stored("Tahoma", 11, true).unwrap();
    let icons = [System::MyDocuments, System::MyComputer, System::MyNetworkPlaces, System::InternetExplorer, System::RecycleBin];
    let mut w = DesktopItems::new(icons.iter().map(|&s| (s, true)).collect(), Vec::new(), &Fonts { regular: &regular, bold: &bold });
    let ours = xp(&mut w);
    let added = [Rect::new(194, 108, 157, 16), Rect::new(22, 128, 334, 31)];
    let grayed = [Rect::new(168, 256, 90, 24), Rect::new(264, 256, 90, 24), Rect::new(33, 315, 300, 15), Rect::new(33, 339, 291, 16), Rect::new(224, 361, 120, 25)];
    let web_tab = [Rect::new(61, 34, 60, 23)];
    let corners = [Rect::new(0, 0, 6, 6), Rect::new(371, 0, 6, 6)];
    // Every label's letters (in XP's window): the tab, the groups' captions, the three boxes' words,
    // the icons' names, OK and Cancel.
    let words = [
        Rect::new(15, 39, 42, 13),
        Rect::new(31, 66, 74, 13),
        Rect::new(50, 87, 75, 13),
        Rect::new(50, 110, 75, 13),
        Rect::new(211, 87, 95, 13),
        Rect::new(25, 205, 327, 27),
        Rect::new(225, 432, 50, 13),
        Rect::new(306, 432, 50, 13),
    ];
    let apart: Vec<Rect> = added.iter().chain(&grayed).chain(&web_tab).chain(&corners).copied().collect();
    let (chrome, away) = compare("desktop-items", &ours, &theirs, &apart);
    println!(
        "desktop-items: apart: added {} (boxes and the taller group), grayed {}, Web tab {}, corners {}; of the chrome, inside the words {}",
        differing(&ours, &theirs, &added, &[]),
        differing(&ours, &theirs, &grayed, &added),
        differing(&ours, &theirs, &web_tab, &[]),
        differing(&ours, &theirs, &corners, &[]),
        differing(&ours, &theirs, &words, &apart),
    );
    let _ = away;
    assert!(chrome <= ALLOWED_ITEMS, "{chrome} chrome pixels differ, more than {ALLOWED_ITEMS}");
}

/// Desktop Items' chrome pixels that differ today (see the test).
const ALLOWED_ITEMS: usize = 34_351;
