//! Paint's one saving format: the 24-bit bitmap, byte for byte as Windows 98's Paint writes it
//! (notes §8, its files in `private/probes/paint/files/saved/win98/`): 'BM', the file's length, 54
//! as the pixels' offset; a 40-byte BITMAPINFOHEADER with a positive height (rows bottom-up), 1
//! plane, 24 bits, no compression, the pixels' size filled in, 3780 pixels per meter both ways
//! (96 dpi), no palette; each row B G R per pixel, padded with zero bytes to 4.

use super::picture::Picture;

/// The file's bytes for `p`.
pub fn write24(p: &Picture) -> Vec<u8> {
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
    out.extend_from_slice(&3780u32.to_le_bytes());
    out.extend_from_slice(&3780u32.to_le_bytes());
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
