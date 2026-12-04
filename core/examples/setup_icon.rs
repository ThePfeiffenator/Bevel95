//! Writes Bevel95's own icon, the silver beveled B (`bevel_core::bevel_icon`, the project's own
//! picture, not one of Windows'), as an .ico file for the installer (Inno Setup's `SetupIconFile`;
//! `tools\release.ps1` runs it). The same sizes and pictures as the bar's own icon resource
//! (`tools/build/program_icon.rs`): 16 from the small picture, 32, 64 and 256 from the large one,
//! 48 from the small one, each a 16-color bitmap with its mask.
//!
//!   cargo run --release -p bevel-core --example setup_icon -- <out.ico>

use bevel_core::bevel_icon;
use bevel_core::fb::Icon;

const SIZES: [usize; 5] = [16, 32, 48, 64, 256];

fn main() -> std::process::ExitCode {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: setup_icon <out.ico>");
        return std::process::ExitCode::FAILURE;
    };
    let (small, large) = (bevel_icon::icon(16), bevel_icon::icon(32));
    let images: Vec<Vec<u8>> = SIZES.iter().map(|&size| bitmap(if size.is_multiple_of(32) { &large } else { &small }, size)).collect();
    let mut file = Vec::from([0u8, 0, 1, 0]); // ICONDIR: reserved, type icon
    file.extend_from_slice(&(SIZES.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * SIZES.len();
    for (size, image) in SIZES.iter().zip(&images) {
        // Zero in a dimension byte means 256.
        file.extend_from_slice(&[*size as u8, *size as u8, 16, 0]);
        file.extend_from_slice(&1u16.to_le_bytes()); // planes
        file.extend_from_slice(&4u16.to_le_bytes()); // bits per pixel
        file.extend_from_slice(&(image.len() as u32).to_le_bytes());
        file.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += image.len();
    }
    for image in &images {
        file.extend_from_slice(image);
    }
    match std::fs::write(&out, file) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cannot write {out}: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// An icon DIB: a bottom-up 16-color bitmap followed by its 1-bit transparency mask (as
/// `tools/build/program_icon.rs` writes them).
fn bitmap(icon: &Icon, size: usize) -> Vec<u8> {
    let side = icon.width as usize;
    let scale = size / side;
    let mut palette: Vec<u32> = icon.pixels.iter().map(|&p| p & 0x00ff_ffff).collect();
    palette.sort_unstable();
    palette.dedup();
    assert!(palette.len() <= 16, "the B has at most 16 colors");
    let mut data = Vec::new();
    data.extend_from_slice(&40u32.to_le_bytes()); // BITMAPINFOHEADER
    data.extend_from_slice(&(size as u32).to_le_bytes());
    data.extend_from_slice(&(2 * size as u32).to_le_bytes()); // includes the mask
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&4u16.to_le_bytes());
    data.extend_from_slice(&[0; 24]);
    for i in 0..16 {
        data.extend_from_slice(&palette.get(i).copied().unwrap_or(0).to_le_bytes());
    }
    let color_stride = size.div_ceil(8) * 4;
    let mask_stride = size.div_ceil(32) * 4;
    let color_start = data.len();
    let mask_start = color_start + color_stride * size;
    data.resize(mask_start + mask_stride * size, 0);
    for y in 0..size {
        let row = size - 1 - y;
        for x in 0..size {
            let pixel = icon.pixels[(y / scale) * side + x / scale];
            if pixel >> 24 == 0 {
                data[mask_start + row * mask_stride + x / 8] |= 0x80 >> (x % 8);
            } else {
                let index = palette.binary_search(&(pixel & 0x00ff_ffff)).unwrap() as u8;
                data[color_start + row * color_stride + x / 2] |= if x % 2 == 0 { index << 4 } else { index };
            }
        }
    }
    data
}
