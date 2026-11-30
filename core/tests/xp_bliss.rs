//! The XP desktop's larger Bliss (the owner's own enlargement and crop, `art` `xp/bliss-4k`): its
//! golden picture at a 16:9 size (`tests/golden/winxp-desktop-bliss-master-480x270.png`, written only
//! by the ignored `write_bliss_master_golden`), the rule of when it is used, and (ignored: it needs
//! the private decode made by Windows) the check that `core::jpeg` decodes it as Windows' own
//! decoder does:
//!
//!     cargo test -p bevel-core --test xp_bliss -- --ignored --nocapture the_master_decodes

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;
use bevel_core::xp_desktop;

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

fn golden() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/winxp-desktop-bliss-master-480x270.png")
}

fn master_480() -> Framebuffer {
    xp_desktop::fill(&xp_desktop::bliss_master().expect("the master decodes"), 480, 270)
}

#[test]
fn the_master_is_used_above_800x600_when_upscaled() {
    assert!(xp_desktop::uses_master(1920, 1080, true));
    assert!(xp_desktop::uses_master(1024, 768, true));
    assert!(!xp_desktop::uses_master(800, 600, true), "XP's own picture on its own size");
    assert!(!xp_desktop::uses_master(2560, 1440, false), "xp_drawn = exact: XP's own always");
    // The ground the exact way is XP's own stretch (the existing pictures); upscaled, the master.
    let exact = xp_desktop::ground(1024, 576, &[], false);
    let up = xp_desktop::ground(1024, 576, &[], true);
    assert_eq!(exact.pixels, xp_desktop::stretch(&xp_desktop::wallpaper_source(1024, 576).unwrap(), 1024, 576).pixels);
    assert_ne!(exact.pixels, up.pixels);
    // Filling keeps the shape: a 4:3 screen shows the 16:9 master's middle, cut at the sides.
    let m = xp_desktop::bliss_master().unwrap();
    assert_eq!((m.width, m.height), (3840, 2160));
    let square = xp_desktop::fill(&m, 300, 300);
    assert_eq!((square.width, square.height), (300, 300));
}

#[test]
fn bliss_master_golden_image_matches() {
    let path = golden();
    assert!(path.exists(), "missing; `cargo test -p bevel-core --test xp_bliss -- --ignored write_bliss_master_golden` writes it");
    let expected = read_png(&path);
    let ours = master_480();
    let differ = expected.pixels.iter().zip(&ours.pixels).filter(|(a, b)| (*a ^ *b) & 0xFF_FFFF != 0).count();
    if differ > 0 {
        write_png(&path.with_extension("actual.png"), &ours);
        panic!("{differ} pixels differ");
    }
}

#[test]
#[ignore = "writes tests/golden/winxp-desktop-bliss-master-480x270.png; run it on request"]
fn write_bliss_master_golden() {
    write_png(&golden(), &master_480());
}

/// `core::jpeg` against Windows' own decoder (GDI+, saved as PNG by
/// `private/probes/xp-desktop/bliss4k/windows-decode.png`).
#[test]
#[ignore = "needs the private decode by Windows"]
fn the_master_decodes_as_windows_decodes_it() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private/probes/xp-desktop/bliss4k")).find(|d| d.exists()).expect("the private folder");
    let windows = read_png(&dir.join("windows-decode.png"));
    let ours = xp_desktop::bliss_master().unwrap();
    assert_eq!((ours.width, ours.height), (windows.width, windows.height));
    let mut hist = [0u64; 256];
    for (a, b) in ours.pixels.iter().zip(&windows.pixels) {
        let d = [16, 8, 0].iter().map(|&k| (((a >> k) & 0xFF) as i32 - ((b >> k) & 0xFF) as i32).unsigned_abs()).max().unwrap();
        hist[d as usize] += 1;
    }
    let n = ours.pixels.len() as u64;
    let worst = hist.iter().rposition(|&c| c > 0).unwrap_or(0);
    println!("of {n} pixels: exact {}, 1 level {}, 2 levels {}, more {}; worst {worst}", hist[0], hist[1], hist[2], n - hist[0] - hist[1] - hist[2]);
}
