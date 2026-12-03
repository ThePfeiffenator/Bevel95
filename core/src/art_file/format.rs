//! The layout of Bevel95's shared art file, `bevel95.dat` (decisions.md, "The shared art file").
//! Plain Rust and nothing else: `core/build.rs` uses this same file to work out, while the
//! programs are built, the fingerprint each of them expects.
//!
//! The file:
//! - the header, `HEADER` bytes: `MAGIC` (16), the format number (4), the number of pictures (4),
//!   the contents' length (8), the contents' fingerprint (8), 8 zero bytes, then the build stamp of
//!   the bar it was made with (`STAMP_LEN` bytes of text, filled up with zeros);
//! - the contents: the index (per picture its offset from the contents' first byte and its length,
//!   8 bytes each), then the pictures one after another, in `bevel_art::file_entries`' order.
//!
//! Every number is little-endian. The fingerprint is XXH64 (seed 0) of the contents: quick enough
//! to be checked at every start of every program (about a millisecond for the whole file, where a
//! SHA-256 took 40 ms on the owner's PC).

/// The file's first 16 bytes.
pub const MAGIC: [u8; 16] = *b"Bevel95 art file";
/// The layout's number: a program reads only its own.
pub const FORMAT: u32 = 1;
/// The header's length.
pub const HEADER: usize = 128;
/// Where the build stamp's text starts in the header, and its room.
const STAMP_AT: usize = 48;
const STAMP_LEN: usize = HEADER - STAMP_AT;

/// The text before the expected file's facts in every program's file (`MARK`, made by
/// `core/build.rs`: fingerprint in hex, the whole length, the number of pictures).
pub const MARK_START: &str = "Bevel95 art file expected ";

/// What is wrong with a file of `file_len` bytes whose first bytes are `head` (at most `HEADER`
/// of them), when its length is not the `expected` one: told from the header alone, without
/// reading the rest (the review of 2026-12-03, finding 6). Cut short, longer than it says, of
/// another layout, not an art file, or (a whole file of another length) another version's.
pub fn wrong_length(head: &[u8], file_len: u64) -> Problem {
    if head.len() < MAGIC.len() || head[..MAGIC.len()] != MAGIC {
        return Problem::NotOurs;
    }
    if head.len() < HEADER {
        return Problem::Cut;
    }
    let format = u32::from_le_bytes(head[16..20].try_into().expect("4 bytes"));
    if format != FORMAT {
        return Problem::Format(format);
    }
    let said = u64::from_le_bytes(head[24..32].try_into().expect("8 bytes"));
    let body = file_len.saturating_sub(HEADER as u64);
    match body.cmp(&said) {
        std::cmp::Ordering::Less => Problem::Cut,
        std::cmp::Ordering::Greater => Problem::Damaged,
        std::cmp::Ordering::Equal => Problem::OtherVersion,
    }
}

/// The contents' fingerprint an art file's first bytes `head` say it has, when they are the header
/// of this layout (nothing else is checked: it names the file an update keeps, `old_file_name`).
pub fn fingerprint_in(head: &[u8]) -> Option<u64> {
    if head.len() < 40 || head[..MAGIC.len()] != MAGIC || head[16..20] != FORMAT.to_le_bytes() {
        return None;
    }
    Some(u64::from_le_bytes(head[32..40].try_into().expect("8 bytes")))
}

/// What is wrong with an art file (or with the way to it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// No file of that name.
    Missing,
    /// Windows would not let it be read (its error number, if it gave one).
    Unreadable(Option<i32>),
    /// Not an art file of Bevel95's at all.
    NotOurs,
    /// Shorter than its header says: cut off (a download or a copy that stopped early).
    Cut,
    /// The bytes do not match the file's own fingerprint, or its index is impossible.
    Damaged,
    /// A whole art file of another layout (its number).
    Format(u32),
    /// A whole art file, but of another version of Bevel95: not the pictures this program expects.
    OtherVersion,
}

/// The contents for `pictures`: the index, then the pictures.
pub fn contents(pictures: &[&[u8]]) -> Vec<u8> {
    let index = pictures.len() * 16;
    let total = index + pictures.iter().map(|p| p.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total);
    let mut at = index as u64;
    for p in pictures {
        out.extend_from_slice(&at.to_le_bytes());
        out.extend_from_slice(&(p.len() as u64).to_le_bytes());
        at += p.len() as u64;
    }
    for p in pictures {
        out.extend_from_slice(p);
    }
    out
}

/// The whole file: the header (with `stamp`, cut to its room) and `contents` of `count` pictures.
pub fn file(stamp: &str, count: u32, contents: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + contents.len());
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(contents.len() as u64).to_le_bytes());
    out.extend_from_slice(&fingerprint(contents).to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    let stamp = stamp.as_bytes();
    let n = stamp.len().min(STAMP_LEN - 1);
    out.extend_from_slice(&stamp[..n]);
    out.resize(HEADER, 0);
    out.extend_from_slice(contents);
    out
}

/// What a good art file holds.
#[derive(Debug)]
pub struct Read<'a> {
    /// The build stamp it was made with (text, as the bar's: version, commit, commit time).
    pub stamp: String,
    /// Every picture, in the file's order.
    pub pictures: Vec<&'a [u8]>,
}

/// Reads `data` as an art file that must hold `count` pictures with the contents' fingerprint
/// `expected` (the program's own: `core/build.rs`).
pub fn read(data: &[u8], expected: u64, count: u32) -> Result<Read<'_>, Problem> {
    if data.len() < HEADER {
        return Err(if data.len() >= MAGIC.len() && data[..MAGIC.len()] == MAGIC { Problem::Cut } else { Problem::NotOurs });
    }
    if data[..16] != MAGIC {
        return Err(Problem::NotOurs);
    }
    let u32_at = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().expect("4 bytes"));
    let u64_at = |at: usize| u64::from_le_bytes(data[at..at + 8].try_into().expect("8 bytes"));
    let format = u32_at(16);
    if format != FORMAT {
        return Err(Problem::Format(format));
    }
    let (n, len, own) = (u32_at(20), u64_at(24), u64_at(32));
    let body = (data.len() - HEADER) as u64;
    if body < len {
        return Err(Problem::Cut);
    }
    if body > len {
        return Err(Problem::Damaged);
    }
    let contents = &data[HEADER..];
    if fingerprint(contents) != own {
        return Err(Problem::Damaged);
    }
    if own != expected || n != count {
        return Err(Problem::OtherVersion);
    }
    let index = (n as usize).checked_mul(16).filter(|&i| i <= contents.len()).ok_or(Problem::Damaged)?;
    let mut pictures = Vec::with_capacity(n as usize);
    for k in 0..n as usize {
        let at = u64::from_le_bytes(contents[16 * k..16 * k + 8].try_into().expect("8 bytes"));
        let len = u64::from_le_bytes(contents[16 * k + 8..16 * k + 16].try_into().expect("8 bytes"));
        let end = at.checked_add(len).filter(|&e| at >= index as u64 && e <= contents.len() as u64).ok_or(Problem::Damaged)?;
        pictures.push(&contents[at as usize..end as usize]);
    }
    let stamp = &data[STAMP_AT..HEADER];
    let stamp = String::from_utf8_lossy(&stamp[..stamp.iter().position(|&b| b == 0).unwrap_or(stamp.len())]).into_owned();
    Ok(Read { stamp, pictures })
}

/// XXH64 of `data` with seed 0.
pub fn fingerprint(data: &[u8]) -> u64 {
    const P1: u64 = 0x9E37_79B1_85EB_CA87;
    const P2: u64 = 0xC2B2_AE3D_27D4_EB4F;
    const P3: u64 = 0x1656_67B1_9E37_79F9;
    const P4: u64 = 0x85EB_CA77_C2B2_AE63;
    const P5: u64 = 0x27D4_EB2F_1656_67C5;
    fn round(acc: u64, input: u64) -> u64 {
        acc.wrapping_add(input.wrapping_mul(P2)).rotate_left(31).wrapping_mul(P1)
    }
    fn merge(acc: u64, value: u64) -> u64 {
        (acc ^ round(0, value)).wrapping_mul(P1).wrapping_add(P4)
    }
    let word = |b: &[u8]| u64::from_le_bytes(b[..8].try_into().expect("8 bytes"));
    let (stripes, mut rest) = data.as_chunks::<32>();
    let mut h = if stripes.is_empty() {
        P5
    } else {
        let mut v = [P1.wrapping_add(P2), P2, 0, 0u64.wrapping_sub(P1)];
        for s in stripes {
            for (k, lane) in v.iter_mut().enumerate() {
                *lane = round(*lane, word(&s[8 * k..]));
            }
        }
        let mut h = v[0].rotate_left(1).wrapping_add(v[1].rotate_left(7)).wrapping_add(v[2].rotate_left(12)).wrapping_add(v[3].rotate_left(18));
        for lane in v {
            h = merge(h, lane);
        }
        h
    };
    h = h.wrapping_add(data.len() as u64);
    while rest.len() >= 8 {
        h ^= round(0, word(rest));
        h = h.rotate_left(27).wrapping_mul(P1).wrapping_add(P4);
        rest = &rest[8..];
    }
    if rest.len() >= 4 {
        h ^= u64::from(u32::from_le_bytes(rest[..4].try_into().expect("4 bytes"))).wrapping_mul(P1);
        h = h.rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
        rest = &rest[4..];
    }
    for &b in rest {
        h ^= u64::from(b).wrapping_mul(P5);
        h = h.rotate_left(11).wrapping_mul(P1);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(P2);
    h ^= h >> 29;
    h = h.wrapping_mul(P3);
    h ^ (h >> 32)
}
