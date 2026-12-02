//! The bytes of a text file and the text in Notepad's window.

/// Code page 1252's bytes 0x80..=0x9F as Unicode; the five bytes 1252 leaves unassigned (0x81,
/// 0x8D, 0x8F, 0x90, 0x9D) stand for themselves (U+0081 ...), as Windows' own conversion has them,
/// so that every one of the 256 bytes has its own character and comes back as itself.
const CP1252_80_9F: [u16; 32] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x008D, 0x017D,
    0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D,
    0x017E, 0x0178,
];

/// The character of code page 1252 for `byte` (every byte has one).
pub fn cp1252_char(byte: u8) -> char {
    match byte {
        0x80..=0x9F => char::from_u32(u32::from(CP1252_80_9F[usize::from(byte - 0x80)])).unwrap_or('?'),
        _ => char::from(byte),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_has_its_own_character() {
        let mut chars: Vec<char> = (0..=255u8).map(cp1252_char).collect();
        assert_eq!(cp1252_char(0x80), '\u{20AC}');
        assert_eq!(cp1252_char(0x81), '\u{0081}');
        assert_eq!(cp1252_char(0xE9), 'é');
        chars.sort_unstable();
        chars.dedup();
        assert_eq!(chars.len(), 256);
    }
}
