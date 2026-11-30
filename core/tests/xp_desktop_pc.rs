//! The XP desktop against the owner's Windows XP Reference PC (2026-11-29; the captures
//! `private/reference/refs/vm/winxp-truecolor-*`, measured in `private/probes/xp-desktop/notes.md`).
//! Ignored: it needs the private captures. It reports the differing pixels of each part (XP's own
//! rules leave about a third of the wallpaper's pixels and a sixth of a picture's one level off,
//! at most 2: notes.md) and fails only beyond that tolerance.
//!
//!     cargo test -p bevel-core --test xp_desktop_pc -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::desktop_icons::Desktop;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::scale::Scale;
use bevel_core::xp_desktop;

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("xp-desktop").exists()).expect("the private folder")
}

fn capture(scene: &str) -> Framebuffer {
    let path = private().join("reference").join("refs").join("vm").join(format!("winxp-truecolor-{scene}.png"));
    let file = BufReader::new(File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize].chunks(step).map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

/// The XP desktop at size 1 over a screen of `w` x `h` with XP's 30-row bar, drawn whole.
fn drawn(d: &Desktop, w: i32, h: i32) -> Framebuffer {
    let font = bevel_core::text::stored("Tahoma", 11, false).expect("Tahoma 8");
    let ground = xp_desktop::ground(w, h, &[], false);
    let mut out = ground.clone();
    xp_desktop::paint(&mut out, &ground, d, &bevel_core::theme::WINXP, &font, Scale::ONE, true, Rect::new(0, 0, w, h));
    out
}

/// (pixels compared, differing, differing by more than 2, the largest difference) inside `r`,
/// leaving out `masks`.
fn count(a: &Framebuffer, b: &Framebuffer, r: Rect, masks: &[Rect]) -> (u32, u32, u32, u32) {
    let mut c = (0, 0, 0, 0);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            // The captures' last column is black (the emulator's capture).
            if x == a.width - 1 || masks.iter().any(|m| m.contains(x, y)) {
                continue;
            }
            let (p, q) = (a.get(x, y), b.get(x, y));
            let d = [16, 8, 0].iter().map(|&k| (((p >> k) & 0xFF) as i32 - ((q >> k) & 0xFF) as i32).unsigned_abs()).max().unwrap();
            c.0 += 1;
            if d > 0 {
                c.1 += 1;
            }
            if d > 2 {
                c.2 += 1;
            }
            c.3 = c.3.max(d);
        }
    }
    c
}

fn icons() -> Desktop {
    let mut d = Desktop::new_xp(Rect::new(0, 0, 800, 570));
    d.show_internet(true);
    d
}

/// A part's cell: the picture and its label (x - 1 .. x + 80, from the cell's top to 70 below).
fn cell(d: &Desktop, i: usize) -> Rect {
    let c = d.cell(i);
    Rect::new(c.x, c.y, 81, 72)
}

#[test]
#[ignore = "needs the owner's XP captures in private/reference"]
fn xp_desktop_matches_the_owners_pc() {
    let mut report = Vec::new();
    // (part, pixels off by more than 2 allowed): the wallpaper none; a label up to 12, where
    // today's Tahoma (the XP style's letters) draws the "y" one pixel off XP's.
    let mut failed = Vec::new();
    let mut add = |name: &str, c: (u32, u32, u32, u32), allowed: u32| {
        report.push(format!("{name}: {} of {} differ, {} by more than 2, at most {}", c.1, c.0, c.2, c.3));
        if c.2 > allowed {
            failed.push(name.to_string());
        }
    };
    // The fresh desktop: Bliss and the Recycle Bin (XP's fresh desktop had only the bin: the
    // left column of Bevel95's icons is masked).
    let mut fresh = Desktop::new_xp(Rect::new(0, 0, 800, 570));
    fresh.show_internet(false);
    let ours = drawn(&fresh, 800, 600);
    let theirs = capture("desktop");
    let bin = fresh.index_of("::recycle-bin").unwrap();
    let left = Rect::new(0, 0, 81, 3 * 81);
    add("desktop 800x600: wallpaper above the bar", count(&ours, &theirs, Rect::new(0, 0, 800, 570), &[cell(&fresh, bin), left]), 0);
    add("desktop 800x600: Recycle Bin and its label", count(&ours, &theirs, cell(&fresh, bin), &[]), 12);
    // Bliss at the other captured screens (the bin, which XP left near its old place, masked).
    for (scene, w, h, binat) in [("1024-desktop", 1024, 768, (725, 494)), ("1280-desktop", 1280, 1024, (771, 458)), ("wide-1280x800-desktop", 1280, 800, (771, 464))] {
        let theirs = capture(scene);
        let ours = xp_desktop::ground(w, h, &[], false);
        let mask = Rect::new(binat.0 - 24, binat.1 - 2, 81, 72);
        add(&format!("{scene}: wallpaper above the bar"), count(&ours, &theirs, Rect::new(0, 0, w, h - 30), &[mask]), 0);
    }
    // Unselected pictures and labels drawn once: My Documents and My Computer with the desktop
    // inactive (its selection invisible), IE's picture (its label is doubled in that capture).
    let mut d = icons();
    d.select_only(Some(1));
    d.active = false;
    let ours = drawn(&d, 800, 600);
    let theirs = capture("desk-icons-sel-inactive");
    add("My Documents (inactive capture)", count(&ours, &theirs, cell(&d, 0), &[]), 12);
    add("My Computer, selected while inactive", count(&ours, &theirs, cell(&d, 1), &[]), 12);
    let ours = drawn(&icons(), 800, 600);
    let theirs = capture("desk-icons");
    add("Internet Explorer's picture", count(&ours, &theirs, d.icon_rect(3), &[]), 0);
    // Selected with the desktop active: My Computer by a click (no focus frame yet).
    let mut d = icons();
    d.active = true;
    d.select_only(Some(1));
    add("My Computer selected", count(&drawn(&d, 800, 600), &capture("desk-icons-sel-mycomputer"), cell(&d, 1), &[]), 12);
    // The Recycle Bin selected after keys: the focus frame too.
    let mut d = icons();
    d.active = true;
    d.keys_used = true;
    d.select_only(Some(4));
    add("Recycle Bin selected with its focus frame", count(&drawn(&d, 800, 600), &capture("desk-recycle-sel"), cell(&d, 4), &[]), 12);
    // My Network Places by Down: selected, its focus frame; the infotip from x 80 masked.
    let mut d = icons();
    d.active = true;
    d.keys_used = true;
    d.select_only(Some(2));
    add("My Network Places with its focus frame", count(&drawn(&d, 800, 600), &capture("desk-icons-focus"), cell(&d, 2), &[Rect::new(80, 228, 335, 30)]), 12);
    println!("{}", report.join("\n"));
    assert!(failed.is_empty(), "beyond the tolerance: {failed:?}\n{}", report.join("\n"));
}
