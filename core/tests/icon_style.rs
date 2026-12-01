//! The port of the icon-style study's recipe R5 (`core::icon_style`) gives the study's own pixels.
//!
//! The fixtures in `fixtures/icon_style/` are six of the study's samples, all from Microsoft's own
//! programs (never the owner's): each program's 32×32 and 16×16 frames as Windows 11 gives them
//! (`*-own-*.png`, the study's R0), its largest picture where the frames touch the border
//! (`*-big.png`, read again through the study's own code and checked to give the study's R0 and R5
//! unchanged), and the study's R5 results (`*-r5-*.png`, copied from
//! `private/probes/icon-style/round2/samples`).

use bevel_core::fb::Icon;
use bevel_core::icon_style::{Live, Way, convert, convert_ways, enclosed, hard_edge, source};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join("icon_style").join(name)
}

fn load(path: &Path) -> Icon {
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut reader = png::Decoder::new(file).read_info().expect("a PNG");
    let mut buf = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut buf).expect("a frame");
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight), "{}", path.display());
    let bytes = &buf[..info.line_size * info.height as usize];
    let pixels = bytes.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    Icon { width: info.width as i32, height: info.height as i32, pixels }
}

const SAMPLES: [&str; 6] = ["photos", "settings", "terminal", "media-player", "snipping-tool", "microsoft-store"];

#[test]
fn the_port_gives_the_studys_pixels() {
    let mut checked = 0;
    for name in SAMPLES {
        let big_path = fixture(&format!("{name}-big.png"));
        let big = big_path.exists().then(|| Live::from_windows(load(&big_path)));
        for size in [32, 16] {
            let own = load(&fixture(&format!("{name}-own-{size}.png")));
            let want = load(&fixture(&format!("{name}-r5-{size}.png")));
            let got = convert(&Live::from_windows(own), big.as_ref());
            let differ = got.pixels.iter().zip(&want.pixels).filter(|(a, b)| a != b).count();
            assert_eq!((got.width, got.height), (want.width, want.height), "{name} {size}");
            assert_eq!(differ, 0, "{name} at {size}: {differ} pixels differ from the study's R5");
            checked += 1;
        }
    }
    // Six programs, both sizes; five of them refitted from their largest picture.
    assert_eq!(checked, 12);
}

/// The fallback's numbers for the study's twelve: the hard-edged picture's enclosed see-through
/// pixels and how many the full recipe keeps; none of them may take another form.
#[test]
fn the_studys_pictures_keep_the_full_recipe() {
    for name in SAMPLES {
        let big_path = fixture(&format!("{name}-big.png"));
        let big = big_path.exists().then(|| load(&big_path));
        for size in [32, 16] {
            let own = load(&fixture(&format!("{name}-own-{size}.png")));
            let art = hard_edge(&source(&own, big.as_ref()));
            let (_got, way) = convert_ways(&own, big.as_ref());
            let full = full_recipe(&own, big.as_ref());
            println!("{name} {size}: enclosed {} -> {}, dark {:.2} -> {:.2}, {way:?}", enclosed(&art), enclosed(&full), bevel_core::icon_style::dark_share(&art), bevel_core::icon_style::dark_share(&full));
            assert_eq!(way, Way::Full, "{name} {size}");
            assert_eq!(_got.pixels, full.pixels, "{name} {size}: unchanged");
        }
    }
}

/// A made-up knot of thin dark lines with see-through gaps between them (as today's ChatGPT
/// picture): the full recipe's outline fills the gaps into a dark blob; the fallback keeps them.
#[test]
fn a_thin_line_knot_stays_readable() {
    let mut knot = Icon { width: 32, height: 32, pixels: vec![0; 32 * 32] };
    // Three rings of one-pixel dark lines, two pixels apart, crossed by two lines.
    for y in 0..32 {
        for x in 0..32 {
            let (dx, dy) = (x as f64 - 15.5, y as f64 - 15.5);
            let r = (dx * dx + dy * dy).sqrt();
            let ring = [5.0, 8.0, 11.0, 14.0].iter().any(|&k| (r - k).abs() < 0.5);
            let cross = (x == 15 || y == 15) && r < 14.5;
            if ring || cross {
                knot.pixels[y * 32 + x] = 0xFF20_2020;
            }
        }
    }
    let art = hard_edge(&knot);
    let (got, way) = convert_ways(&knot, None);
    let full = {
        // The full recipe as before, for the comparison.
        let cells = bevel_core::icon_style::outline_cells(&art, 0.70, 0.12);
        cells.len()
    };
    println!("knot: enclosed {} -> {} ({way:?}), outline cells {full}", enclosed(&art), enclosed(&got));
    assert_ne!(way, Way::Full, "the outline would fill the gaps");
    assert!(enclosed(&got) * 2 >= enclosed(&art), "the gaps are kept");
}

/// Writes today's ChatGPT pictures (dumped by `bevel-winkit`'s `write_todays_pictures` into
/// `private/probes/icon-style/chatgpt`) converted the full way and the new way, side by side and
/// enlarged 6 times, to `private/probes/icon-style/chatgpt-fallback.png`.
#[test]
#[ignore = "reads private/probes/icon-style/chatgpt"]
fn write_chatgpt_fallback_probe() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("private").join("probes").join("icon-style");
    let raw = |name: &str| {
        let bytes = std::fs::read(dir.join("chatgpt").join(format!("{name}.raw"))).unwrap();
        let nl = bytes.iter().position(|&b| b == b'\n').unwrap();
        let head = String::from_utf8_lossy(&bytes[..nl]).to_string();
        let mut wh = head.split(' ').map(|v| v.parse::<i32>().unwrap());
        let (w, h) = (wh.next().unwrap(), wh.next().unwrap());
        let pixels = bytes[nl + 1..].as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
        Icon { width: w, height: h, pixels }
    };
    let big = raw("big");
    let mut columns: Vec<Icon> = Vec::new();
    for size in ["32", "16"] {
        let own = raw(size);
        let art = hard_edge(&source(&own, Some(&big)));
        let full = {
            let cells = bevel_core::icon_style::outline_cells(&art, bevel_core::icon_style::OUTLINE_TOP_LEFT, bevel_core::icon_style::OUTLINE_BOTTOM_RIGHT);
            let pal = bevel_core::icon_style::halftone();
            let mut out = bevel_core::icon_style::diffuse(&art, pal, bevel_core::icon_style::DIFFUSION);
            for (i, c) in cells {
                out.pixels[i] = 0xFF00_0000 | bevel_core::icon_style::nearest(c, pal);
            }
            out
        };
        let (got, way) = convert_ways(&own, Some(&big));
        println!("chatgpt {size}: enclosed {} -> full {} -> chosen {} ({way:?}), dark {:.2} -> {:.2}", enclosed(&art), enclosed(&full), enclosed(&got), bevel_core::icon_style::dark_share(&art), bevel_core::icon_style::dark_share(&full));
        columns.extend([own, full, got]);
    }
    // One row: today's 32, the full recipe's 32, the chosen 32, then the same at 16; on light gray, 6x.
    let (k, gap) = (6usize, 12usize);
    let width = columns.iter().map(|c| c.width as usize * k + gap).sum::<usize>() + gap;
    let height = 32 * k + 2 * gap;
    let mut rgba = vec![0xC0u8; width * height * 4];
    let mut at = gap;
    for c in &columns {
        for y in 0..c.height as usize * k {
            for x in 0..c.width as usize * k {
                let p = c.pixels[(y / k) * c.width as usize + x / k];
                let a = (p >> 24) as f64 / 255.0;
                let i = ((gap + y) * width + at + x) * 4;
                for (j, shift) in [16, 8, 0].iter().enumerate() {
                    rgba[i + j] = ((((p >> shift) & 0xFF) as f64) * a + 192.0 * (1.0 - a)).round() as u8;
                }
                rgba[i + 3] = 255;
            }
        }
        at += c.width as usize * k + gap;
    }
    let file = std::fs::File::create(dir.join("chatgpt-fallback.png")).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), width as u32, height as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgba).unwrap();
}
/// R5 exactly as the study made it (no fallback), for the comparisons.
fn full_recipe(own: &Icon, big: Option<&Icon>) -> Icon {
    use bevel_core::icon_style as s;
    let art = hard_edge(&source(own, big));
    let pal = s::halftone();
    let mut out = s::diffuse(&art, pal, s::DIFFUSION);
    for (i, c) in s::outline_cells(&art, s::OUTLINE_TOP_LEFT, s::OUTLINE_BOTTOM_RIGHT) {
        out.pixels[i] = 0xFF00_0000 | s::nearest(c, pal);
    }
    out
}