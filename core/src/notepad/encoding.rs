//! The bytes of a text file and the text in Notepad's window: the one format (decisions.md,
//! "Notepad"). Read: UTF-8 with its mark, UTF-16 little or big endian with its mark, valid UTF-8
//! without a mark, else the PC's ANSI code page (`Ansi`, 1252 unless the Windows side gives the PC's
//! own table). Saved: a new file as UTF-8 without a mark and CRLF; a file read in another encoding in
//! that same encoding, with its own line endings and mark.
//!
//! **Never silently damaged**: a file is decoded and at once encoded again; when the bytes that come
//! back are not exactly the file's (invalid UTF-8 behind a UTF-8 mark, an unpaired UTF-16 half, a
//! byte the PC's code page has no character for, a NUL, line endings of more than one kind) the text
//! is opened **read-only** (`Decoded::faithful` false) and Save never writes it over the file.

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

/// A single-byte ANSI code page: each byte's character (`None`: the code page has none for it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ansi {
    pub number: u32,
    pub chars: [Option<char>; 256],
}

impl Ansi {
    /// Code page 1252 (Western), where every byte has its character.
    pub fn cp1252() -> Ansi {
        let mut chars = [None; 256];
        for (b, c) in chars.iter_mut().enumerate() {
            *c = Some(cp1252_char(b as u8));
        }
        Ansi { number: 1252, chars }
    }

    fn byte_of(&self, ch: char) -> Option<u8> {
        if (ch as u32) < 0x80 && self.chars[ch as usize] == Some(ch) {
            return Some(ch as u8);
        }
        self.chars.iter().position(|&c| c == Some(ch)).map(|b| b as u8)
    }
}

/// How the file's characters are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8 { mark: bool },
    Utf16Le,
    Utf16Be,
    Ansi,
}

impl Encoding {
    /// The file's own words for it (About's line, the read-only message).
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Utf8 { mark: false } => "UTF-8",
            Encoding::Utf8 { mark: true } => "UTF-8 with a mark",
            Encoding::Utf16Le => "Unicode (UTF-16)",
            Encoding::Utf16Be => "Unicode big endian (UTF-16)",
            Encoding::Ansi => "ANSI",
        }
    }
}

/// What ends a line in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnd {
    CrLf,
    Lf,
    Cr,
}

impl LineEnd {
    pub fn text(self) -> &'static str {
        match self {
            LineEnd::CrLf => "\r\n",
            LineEnd::Lf => "\n",
            LineEnd::Cr => "\r",
        }
    }
}

/// The file's format: what Save writes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub encoding: Encoding,
    pub line_end: LineEnd,
}

impl Format {
    /// A new file's format: UTF-8 without a mark, CRLF (what Windows 11's own Notepad writes, with
    /// Windows' line endings).
    pub const NEW: Format = Format { encoding: Encoding::Utf8 { mark: false }, line_end: LineEnd::CrLf };
}

/// Why a file opens read-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfaithful {
    /// Bytes that are no character in the file's encoding (or the PC's code page).
    Undecodable,
    /// A NUL character (a program's file, not text).
    Nul,
    /// Lines ended in more than one way (CRLF and LF, a lone CR...).
    MixedLineEnds,
}

/// A file read: its lines (without their endings), its format, and whether saving would give back
/// its bytes exactly.
#[derive(Debug, PartialEq, Eq)]
pub struct Decoded {
    pub lines: Vec<String>,
    pub format: Format,
    pub unfaithful: Option<Unfaithful>,
}

impl Decoded {
    pub fn faithful(&self) -> bool {
        self.unfaithful.is_none()
    }
}

/// The text of `bytes` (a whole file) as Notepad reads it.
pub fn decode(bytes: &[u8], ansi: &Ansi) -> Decoded {
    let (encoding, text, mut unfaithful) = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        match std::str::from_utf8(rest) {
            Ok(s) => (Encoding::Utf8 { mark: true }, s.to_string(), None),
            Err(_) => (Encoding::Utf8 { mark: true }, String::from_utf8_lossy(rest).into_owned(), Some(Unfaithful::Undecodable)),
        }
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        utf16(rest, Encoding::Utf16Le)
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        utf16(rest, Encoding::Utf16Be)
    } else if let Ok(s) = std::str::from_utf8(bytes) {
        (Encoding::Utf8 { mark: false }, s.to_string(), None)
    } else {
        let mut text = String::with_capacity(bytes.len());
        let mut bad = false;
        for &b in bytes {
            match ansi.chars[usize::from(b)] {
                Some(c) => text.push(c),
                None => {
                    bad = true;
                    text.push('\u{FFFD}');
                }
            }
        }
        (Encoding::Ansi, text, bad.then_some(Unfaithful::Undecodable))
    };
    if unfaithful.is_none() && text.contains('\0') {
        unfaithful = Some(Unfaithful::Nul);
    }
    let (lines, ends) = split_lines(&text);
    let line_end = match ends {
        Ends::None => LineEnd::CrLf,
        Ends::One(e) => e,
        Ends::Mixed => {
            unfaithful.get_or_insert(Unfaithful::MixedLineEnds);
            LineEnd::CrLf
        }
    };
    let decoded = Decoded { lines, format: Format { encoding, line_end }, unfaithful };
    // The proof: what Save would write must be the file's own bytes.
    if decoded.unfaithful.is_none() {
        let back = encode(&decoded.lines, decoded.format, ansi);
        if back.as_deref().ok() != Some(bytes) {
            return Decoded { unfaithful: Some(Unfaithful::Undecodable), ..decoded };
        }
    }
    decoded
}

fn utf16(rest: &[u8], encoding: Encoding) -> (Encoding, String, Option<Unfaithful>) {
    let odd = rest.len() % 2 == 1;
    let units = rest.chunks_exact(2).map(|p| if encoding == Encoding::Utf16Le { u16::from_le_bytes([p[0], p[1]]) } else { u16::from_be_bytes([p[0], p[1]]) });
    let mut text = String::with_capacity(rest.len() / 2);
    let mut bad = odd;
    for r in char::decode_utf16(units) {
        match r {
            Ok(c) => text.push(c),
            Err(_) => {
                bad = true;
                text.push('\u{FFFD}');
            }
        }
    }
    (encoding, text, bad.then_some(Unfaithful::Undecodable))
}

enum Ends {
    None,
    One(LineEnd),
    Mixed,
}

/// `text` cut into lines at CRLF, LF and CR, and which ending it used.
fn split_lines(text: &str) -> (Vec<String>, Ends) {
    let mut lines = Vec::new();
    let mut ends = Ends::None;
    let mut note = |e: LineEnd| {
        ends = match ends {
            Ends::None => Ends::One(e),
            Ends::One(f) if f == e => Ends::One(e),
            _ => Ends::Mixed,
        }
    };
    let b = text.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\r' => {
                lines.push(text[start..i].to_string());
                if b.get(i + 1) == Some(&b'\n') {
                    note(LineEnd::CrLf);
                    i += 1;
                } else {
                    note(LineEnd::Cr);
                }
                start = i + 1;
            }
            b'\n' => {
                lines.push(text[start..i].to_string());
                note(LineEnd::Lf);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    lines.push(text[start..].to_string());
    (lines, ends)
}

/// Text pasted or typed with line breaks of any kind, as lines.
pub fn lines_of(text: &str) -> Vec<String> {
    split_lines(text).0
}

/// A character the format cannot hold (an ANSI file and a letter of another alphabet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CannotHold(pub char);

/// The bytes Save writes for `lines` in `format`. `Err`: a character the encoding has no byte for
/// (only ANSI can lack one): never replaced by "?" silently.
pub fn encode(lines: &[String], format: Format, ansi: &Ansi) -> Result<Vec<u8>, CannotHold> {
    let mut out = Vec::new();
    encode_into(lines.iter().map(String::as_str), format, ansi, &mut out)?;
    Ok(out)
}

/// `encode` for lines given one by one (the window's text, without gathering it first).
pub fn encode_into<'a>(lines: impl Iterator<Item = &'a str>, format: Format, ansi: &Ansi, out: &mut Vec<u8>) -> Result<(), CannotHold> {
    match format.encoding {
        Encoding::Utf8 { mark: true } => out.extend_from_slice(&[0xEF, 0xBB, 0xBF]),
        Encoding::Utf16Le => out.extend_from_slice(&[0xFF, 0xFE]),
        Encoding::Utf16Be => out.extend_from_slice(&[0xFE, 0xFF]),
        _ => {}
    }
    let end = format.line_end.text();
    let put = |s: &str, out: &mut Vec<u8>| -> Result<(), CannotHold> {
        match format.encoding {
            Encoding::Utf8 { .. } => out.extend_from_slice(s.as_bytes()),
            Encoding::Utf16Le => s.encode_utf16().for_each(|u| out.extend_from_slice(&u.to_le_bytes())),
            Encoding::Utf16Be => s.encode_utf16().for_each(|u| out.extend_from_slice(&u.to_be_bytes())),
            Encoding::Ansi => {
                for c in s.chars() {
                    out.push(ansi.byte_of(c).ok_or(CannotHold(c))?);
                }
            }
        }
        Ok(())
    };
    for (k, line) in lines.enumerate() {
        if k > 0 {
            put(end, out)?;
        }
        put(line, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(bytes: &[u8]) -> Decoded {
        decode(bytes, &Ansi::cp1252())
    }

    fn round_trip(bytes: &[u8]) {
        let r = d(bytes);
        assert!(r.faithful(), "{bytes:?} {:?}", r.unfaithful);
        assert_eq!(encode(&r.lines, r.format, &Ansi::cp1252()).unwrap(), bytes, "byte for byte");
    }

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

    #[test]
    fn each_encoding_is_found_and_comes_back_byte_for_byte() {
        // 98's own file (T1.TXT): ANSI, CRLF, no final break.
        let r = d(b"line1\ttab\r\nline2");
        assert_eq!(r.lines, ["line1\ttab", "line2"]);
        assert_eq!(r.format, Format { encoding: Encoding::Utf8 { mark: false }, line_end: LineEnd::CrLf });
        round_trip(b"line1\ttab\r\nline2");
        // UTF-8 without and with its mark, a final break kept.
        let r = d("caf\u{e9} \u{fc} \u{20ac}\r\n".as_bytes());
        assert_eq!(r.lines, ["caf\u{e9} \u{fc} \u{20ac}", ""]);
        round_trip("caf\u{e9} \u{fc} \u{20ac}\r\n".as_bytes());
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("\u{fc}ber".as_bytes());
        assert_eq!(d(&bom).format.encoding, Encoding::Utf8 { mark: true });
        round_trip(&bom);
        // UTF-16 both ways round.
        let mut le = vec![0xFF, 0xFE];
        "a\u{416}\r\nb".encode_utf16().for_each(|u| le.extend_from_slice(&u.to_le_bytes()));
        let r = d(&le);
        assert_eq!((r.format.encoding, r.lines.clone()), (Encoding::Utf16Le, vec!["a\u{416}".to_string(), "b".to_string()]));
        round_trip(&le);
        let mut be = vec![0xFE, 0xFF];
        "x\u{1F600}".encode_utf16().for_each(|u| be.extend_from_slice(&u.to_be_bytes()));
        assert_eq!(d(&be).format.encoding, Encoding::Utf16Be);
        round_trip(&be);
        // ANSI: bytes that are no UTF-8 (a Latin-1 é), every byte but NUL kept as it was.
        let r = d(b"caf\xe9\r\n\x81\x8d\xff");
        assert_eq!(r.format.encoding, Encoding::Ansi);
        assert_eq!(r.lines[0], "caf\u{e9}");
        round_trip(b"caf\xe9\r\n\x81\x8d\xff");
        // LF only and CR only: shown as lines and saved with their own endings.
        let r = d(b"a\nb\n");
        assert_eq!((r.lines.len(), r.format.line_end), (3, LineEnd::Lf));
        round_trip(b"a\nb\n");
        assert_eq!(d(b"a\rb").format.line_end, LineEnd::Cr);
        round_trip(b"a\rb");
        // An empty file: one empty line, a new file's format.
        let r = d(b"");
        assert_eq!((r.lines, r.format), (vec![String::new()], Format::NEW));
    }

    #[test]
    fn what_would_not_come_back_exactly_is_read_only() {
        // A NUL inside (a program's file).
        assert_eq!(d(b"MZ\0\0text").unfaithful, Some(Unfaithful::Nul));
        // Line endings of two kinds, a stray lone CR.
        assert_eq!(d(b"a\r\nb\nc").unfaithful, Some(Unfaithful::MixedLineEnds));
        assert_eq!(d(b"a\r\nb\rc").unfaithful, Some(Unfaithful::MixedLineEnds));
        // Invalid UTF-8 behind a UTF-8 mark.
        assert_eq!(d(&[0xEF, 0xBB, 0xBF, b'a', 0xC3]).unfaithful, Some(Unfaithful::Undecodable));
        // An unpaired UTF-16 half, an odd byte at the end.
        assert_eq!(d(&[0xFF, 0xFE, 0x00, 0xD8, b'a', 0]).unfaithful, Some(Unfaithful::Undecodable));
        assert_eq!(d(&[0xFF, 0xFE, b'a', 0, b'b']).unfaithful, Some(Unfaithful::Undecodable));
        // A byte the PC's code page has no character for (a code page with holes).
        let mut holes = Ansi::cp1252();
        holes.chars[0x81] = None;
        assert_eq!(decode(b"a\x81\xe9", &holes).unfaithful, Some(Unfaithful::Undecodable));
    }

    #[test]
    fn a_character_the_file_cannot_hold_is_refused_never_replaced() {
        let lines = vec!["\u{416}".to_string()];
        let ansi = Format { encoding: Encoding::Ansi, line_end: LineEnd::CrLf };
        assert_eq!(encode(&lines, ansi, &Ansi::cp1252()), Err(CannotHold('\u{416}')));
        assert_eq!(encode(&lines, Format::NEW, &Ansi::cp1252()).unwrap(), "\u{416}".as_bytes());
    }
}
