//! Paint's one saving format: the 24-bit bitmap, byte for byte as Windows 98's Paint writes it
//! (notes §8, its files in `private/probes/paint/files/saved/win98/`): 'BM', the file's length, 54
//! as the pixels' offset; a 40-byte BITMAPINFOHEADER with a positive height (rows bottom-up), 1
//! plane, 24 bits, no compression, the pixels' size filled in, 3780 pixels per meter both ways
//! (96 dpi), no palette; each row B G R per pixel, padded with zero bytes to 4.

use super::picture::Picture;

/// A bitmap's print size: its header's pixels per meter, across and down (biXPelsPerMeter,
/// biYPelsPerMeter), kept exactly as read (0 included).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution {
    pub x: i32,
    pub y: i32,
}

impl Resolution {
    /// 96 dpi, as 98's Paint wrote a new picture: 3780 pixels per meter both ways.
    pub const DEFAULT: Resolution = Resolution { x: 3780, y: 3780 };
}

/// The print size in a bitmap file's header (`BM`, then a BITMAPINFOHEADER or a later one: 40
/// bytes or more), or `None` for any other file (an OS/2 core header has none; a JPEG, PNG or GIF
/// is no bitmap): then a saved picture gets `Resolution::DEFAULT` (an outside audit of 2026-12-03).
pub fn resolution_of(bytes: &[u8]) -> Option<Resolution> {
    let i32_at = |i: usize| bytes.get(i..i + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(0..2) != Some(b"BM") || i32_at(14)? < 40 {
        return None;
    }
    Some(Resolution { x: i32_at(38)?, y: i32_at(42)? })
}

/// The file's bytes for `p`, at 96 dpi (a new picture; the clipboard's copy).
pub fn write24(p: &Picture) -> Vec<u8> {
    write24_at(p, Resolution::DEFAULT)
}

/// The file's bytes for `p` with the print size `r` in its header (a picture opened from a bitmap
/// keeps its file's own on Save and Save As).
pub fn write24_at(p: &Picture, r: Resolution) -> Vec<u8> {
    let stride = (p.w as usize * 3).div_ceil(4) * 4;
    let image = stride * p.h as usize;
    let mut out = Vec::with_capacity(54 + image);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + image) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&p.w.to_le_bytes());
    out.extend_from_slice(&p.h.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(image as u32).to_le_bytes());
    out.extend_from_slice(&r.x.to_le_bytes());
    out.extend_from_slice(&r.y.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    for y in (0..p.h).rev() {
        let row = out.len();
        for x in 0..p.w {
            let c = p.px[(y * p.w + x) as usize];
            out.extend_from_slice(&[c as u8, (c >> 8) as u8, (c >> 16) as u8]);
        }
        out.resize(row + stride, 0);
    }
    out
}

/// The pixels of a 24-bit bitmap as `write24` writes them (and as 98's Paint wrote them), or
/// `None` for any other file. (Open reads every kind through Windows' own reader; this one is for
/// the tests.)
pub fn read24(bytes: &[u8]) -> Option<Picture> {
    let u32_at = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let i32_at = |i: usize| u32_at(i).map(|v| v as i32);
    let u16_at = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    if bytes.get(0..2) != Some(b"BM") || u16_at(28)? != 24 || u32_at(30)? != 0 {
        return None;
    }
    let (w, h, off) = (i32_at(18)?, i32_at(22)?, u32_at(10)? as usize);
    if w <= 0 || h <= 0 || w > super::settings::MAX_SIDE || h > super::settings::MAX_SIDE {
        return None;
    }
    let stride = (w as usize * 3).div_ceil(4) * 4;
    let mut p = Picture::new(w, h, 0);
    for y in 0..h {
        let row = bytes.get(off + stride * (h - 1 - y) as usize..)?;
        for x in 0..w as usize {
            let b = row.get(x * 3..x * 3 + 3)?;
            p.set(x as i32, y, u32::from_be_bytes([0, b[2], b[1], b[0]]));
        }
    }
    Some(p)
}

/// The clipboard's CF_DIB for `p`: the file without its 14-byte file header (a 40-byte
/// BITMAPINFOHEADER and 24-bit rows bottom-up), as Paint puts a copy on the clipboard.
pub fn dib24(p: &Picture) -> Vec<u8> {
    write24(p).split_off(14)
}

/// A clipboard's CF_DIB (another program's copy): BITMAPINFOHEADER or a later header (V4, V5),
/// 1, 4, 8, 16, 24 or 32 bits, no compression or bit fields, rows bottom-up or top-down (a
/// negative height). `None` for anything else, or larger than Paint takes (4096 x 4096). The
/// see-through of a 32-bit picture is laid on white (as Open does).
pub fn read_dib(bytes: &[u8]) -> Option<Picture> {
    let u32_at = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let u16_at = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let header = u32_at(0)? as usize;
    if header < 40 {
        return None;
    }
    let (w, h) = (u32_at(4)? as i32, u32_at(8)? as i32);
    let (bits, compression) = (u16_at(14)?, u32_at(16)?);
    let top_down = h < 0;
    let h = h.checked_abs()?;
    if w <= 0 || h == 0 || w > super::settings::MAX_SIDE || h > super::settings::MAX_SIDE {
        return None;
    }
    // Bit fields: after a 40-byte header the three masks follow it; a V4/V5 header holds them.
    let masks = match (compression, bits) {
        (0, 16) => Some((0x7C00, 0x03E0, 0x001F)),
        (0, 32) => Some((0xFF_0000, 0xFF00, 0xFF)),
        (3, 16 | 32) => Some((u32_at(40)?, u32_at(44)?, u32_at(48)?)),
        (0, 1 | 4 | 8 | 24) => None,
        _ => return None,
    };
    let alpha = if header >= 56 && compression == 3 { u32_at(52).unwrap_or(0) } else if bits == 32 && compression == 0 { 0xFF00_0000 } else { 0 };
    let colors = if bits <= 8 {
        let used = u32_at(32)? as usize;
        if used == 0 { 1usize << bits } else { used.min(256) }
    } else {
        0
    };
    let extra = if compression == 3 && header == 40 { 12 } else { 0 };
    let table = header + extra;
    let pixels = table + colors * 4;
    let palette = |i: usize| -> Option<u32> {
        let b = bytes.get(table + i * 4..table + i * 4 + 3)?;
        Some(u32::from_be_bytes([0, b[2], b[1], b[0]]))
    };
    let stride = (w as usize * bits as usize).div_ceil(32) * 4;
    let field = |v: u32, mask: u32| -> u32 {
        if mask == 0 {
            return 0;
        }
        let shift = mask.trailing_zeros();
        let max = u64::from(mask >> shift);
        // In 64 bits: a mask wider than 24 bits would overflow 32 (the review of 2026-12-01, 12).
        (u64::from((v & mask) >> shift) * 255 / max) as u32
    };
    // Is the alpha channel used at all? A 32-bit DIB with all-zero alpha is opaque.
    let mut uses_alpha = false;
    let mut p = Picture::new(w, h, 0xFFFFFF);
    for y in 0..h {
        let src_row = if top_down { y } else { h - 1 - y } as usize;
        let row = bytes.get(pixels + stride * src_row..pixels + stride * (src_row + 1))?;
        for x in 0..w as usize {
            let (c, a) = match bits {
                1 | 4 | 8 => {
                    let bit = x * bits as usize;
                    let byte = row[bit / 8];
                    let i = (byte >> (8 - bits as usize - bit % 8)) & ((1u16 << bits) - 1) as u8;
                    (palette(i as usize)?, 255)
                }
                24 => (u32::from_be_bytes([0, row[x * 3 + 2], row[x * 3 + 1], row[x * 3]]), 255),
                16 => {
                    let v = u16::from_le_bytes([row[x * 2], row[x * 2 + 1]]) as u32;
                    let (r, g, b) = masks?;
                    ((field(v, r) << 16) | (field(v, g) << 8) | field(v, b), 255)
                }
                _ => {
                    let v = u32::from_le_bytes([row[x * 4], row[x * 4 + 1], row[x * 4 + 2], row[x * 4 + 3]]);
                    let (r, g, b) = masks?;
                    let a = if alpha != 0 { field(v, alpha) } else { 255 };
                    ((field(v, r) << 16) | (field(v, g) << 8) | field(v, b), a)
                }
            };
            // A 32-bit picture whose alpha is zero everywhere does not use it (it is opaque).
            if bits == 32 && a != 0 {
                uses_alpha = true;
            }
            let i = y as usize * w as usize + x;
            p.px[i] = (c & 0xFF_FFFF) | (a << 24);
        }
    }
    // Laid on white where it is see-through (only when the picture uses its alpha at all).
    for px in &mut p.px {
        let a = *px >> 24;
        if !uses_alpha || a == 255 {
            *px |= 0xFF00_0000;
            continue;
        }
        let mix = |s: u32| (s * a + 255 * (255 - a) + 127) / 255;
        let (r, g, b) = ((*px >> 16) & 0xFF, (*px >> 8) & 0xFF, *px & 0xFF);
        *px = 0xFF00_0000 | (mix(r) << 16) | (mix(g) << 8) | mix(b);
    }
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hostile header: 32-bit bit fields whose masks are all 32 bits wide. No overflow (the
    /// tests run with overflow checks), a picture comes back.
    #[test]
    fn whole_word_bit_fields_do_not_overflow() {
        let mut b = vec![0u8; 40 + 12 + 4 * 2];
        b[0..4].copy_from_slice(&40u32.to_le_bytes());
        b[4..8].copy_from_slice(&2i32.to_le_bytes());
        b[8..12].copy_from_slice(&1i32.to_le_bytes());
        b[12..14].copy_from_slice(&1u16.to_le_bytes());
        b[14..16].copy_from_slice(&32u16.to_le_bytes());
        b[16..20].copy_from_slice(&3u32.to_le_bytes());
        for i in 0..3 {
            b[40 + 4 * i..44 + 4 * i].copy_from_slice(&u32::MAX.to_le_bytes());
        }
        b[52..56].copy_from_slice(&u32::MAX.to_le_bytes());
        let p = read_dib(&b).expect("a picture");
        assert_eq!((p.w, p.h), (2, 1));
        assert_eq!(p.get(0, 0), Some(0xFFFF_FFFF), "every field full: white");
    }

    #[test]
    fn the_clipboard_dib_goes_out_and_comes_back_in_every_depth() {
        let mut p = Picture::new(5, 3, 0xFFFFFF);
        p.set(0, 0, 0xFF0000);
        p.set(4, 2, 0x0080FF);
        let d = dib24(&p);
        assert_eq!(u32::from_le_bytes([d[0], d[1], d[2], d[3]]), 40);
        assert_eq!(read_dib(&d), Some(p.clone()));
        // A 32-bit top-down DIB with an unused (zero) alpha channel is opaque.
        let mut d32 = d[..40].to_vec();
        d32[8..12].copy_from_slice(&(-3i32).to_le_bytes());
        d32[14..16].copy_from_slice(&32u16.to_le_bytes());
        for y in 0..3 {
            for x in 0..5 {
                let c = p.get(x, y).unwrap();
                d32.extend_from_slice(&[c as u8, (c >> 8) as u8, (c >> 16) as u8, 0]);
            }
        }
        assert_eq!(read_dib(&d32), Some(p.clone()));
        // A 1-bit picture with a black and a white entry.
        let mut d1 = d[..40].to_vec();
        d1[4..8].copy_from_slice(&2i32.to_le_bytes());
        d1[8..12].copy_from_slice(&1i32.to_le_bytes());
        d1[14..16].copy_from_slice(&1u16.to_le_bytes());
        d1.extend_from_slice(&[0, 0, 0, 0, 255, 255, 255, 0]);
        d1.extend_from_slice(&[0b0100_0000, 0, 0, 0]);
        let q = read_dib(&d1).unwrap();
        assert_eq!(q.px, vec![0xFF00_0000, 0xFFFF_FFFF]);
        // 16-bit 5-5-5: pure red.
        let mut d16 = d[..40].to_vec();
        d16[4..8].copy_from_slice(&1i32.to_le_bytes());
        d16[8..12].copy_from_slice(&1i32.to_le_bytes());
        d16[14..16].copy_from_slice(&16u16.to_le_bytes());
        d16.extend_from_slice(&[0x00, 0x7C, 0, 0]);
        assert_eq!(read_dib(&d16).unwrap().px, vec![0xFFFF_0000]);
        // Larger than 4096 is refused.
        let mut big = d.clone();
        big[4..8].copy_from_slice(&5000i32.to_le_bytes());
        assert_eq!(read_dib(&big), None);
    }

    #[test]
    fn a_seven_by_three_picture_is_126_bytes_as_98s() {
        let mut p = Picture::new(7, 3, 0xFFFFFF);
        p.set(0, 0, 0xFF0000);
        p.set(6, 2, 0x0080FF);
        let b = write24(&p);
        assert_eq!(b.len(), 126);
        assert_eq!(&b[0..2], b"BM");
        assert_eq!(u32::from_le_bytes([b[2], b[3], b[4], b[5]]), 126);
        assert_eq!(u32::from_le_bytes([b[34], b[35], b[36], b[37]]), 72, "biSizeImage: 24 x 3");
        assert_eq!(u32::from_le_bytes([b[38], b[39], b[40], b[41]]), 3780);
        // The bottom row first: its last pixel is 0080FF, written B G R; then 3 zero bytes.
        assert_eq!(&b[54 + 18..54 + 24], &[0xFF, 0x80, 0x00, 0, 0, 0]);
        assert_eq!(&b[54 + 48..54 + 51], &[0x00, 0x00, 0xFF], "the top row's first pixel, red");
        assert_eq!(read24(&b), Some(p));
    }

    /// An outside audit of 2026-12-03: a bitmap's print size is read from its header and written
    /// back as it was (300 dpi stays 300 dpi; 0 stays 0); a new picture is 96 dpi; a file with an
    /// OS/2 core header, or no bitmap at all, has none to keep.
    #[test]
    fn a_bitmaps_print_size_is_kept() {
        let p = Picture::new(2, 2, 0xFFFFFF);
        assert_eq!(resolution_of(&write24(&p)), Some(Resolution::DEFAULT));
        let dpi300 = Resolution { x: 11811, y: 11811 };
        let b = write24_at(&p, dpi300);
        assert_eq!(resolution_of(&b), Some(dpi300));
        assert_eq!(read24(&b), Some(p.clone()), "the pixels as before");
        let odd = Resolution { x: 0, y: 2835 };
        assert_eq!(resolution_of(&write24_at(&p, odd)), Some(odd));
        // Only the two fields differ from a 96 dpi file.
        let (a, c) = (write24(&p), write24_at(&p, dpi300));
        assert!(a.iter().zip(&c).enumerate().all(|(i, (x, y))| x == y || (38..46).contains(&i)));
        // An OS/2 bitmap (a 12-byte core header) and a JPEG have none.
        let mut core = b"BM".to_vec();
        core.extend_from_slice(&[0; 12]);
        core.extend_from_slice(&12u32.to_le_bytes());
        core.extend_from_slice(&[0; 32]);
        assert_eq!(resolution_of(&core), None);
        assert_eq!(resolution_of(b"\xFF\xD8\xFF\xE0 jpeg"), None);
        assert_eq!(resolution_of(b"BM"), None, "too short");
    }
}
