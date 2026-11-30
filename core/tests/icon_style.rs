//! The port of the icon-style study's recipe R5 (`core::icon_style`) gives the study's own pixels.
//!
//! The fixtures in `fixtures/icon_style/` are six of the study's samples, all from Microsoft's own
//! programs (never the owner's): each program's 32×32 and 16×16 frames as Windows 11 gives them
//! (`*-own-*.png`, the study's R0), its largest picture where the frames touch the border
//! (`*-big.png`, read again through the study's own code and checked to give the study's R0 and R5
//! unchanged), and the study's R5 results (`*-r5-*.png`, copied from
//! `private/probes/icon-style/round2/samples`).

use bevel_core::fb::Icon;
use bevel_core::icon_style::{Live, convert};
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
