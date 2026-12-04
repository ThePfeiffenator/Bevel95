//! The shared art file carried compressed inside the one file (decisions.md, "The shared art
//! file": "Carried compressed in the one file"), through Windows' own Compression API (cabinet.dll,
//! Windows 8 and later; windows-sys feature `Win32_Storage_Compression`). No crate and no decoder of
//! Bevel95's own. Only the one file's art file is packed this way: the installed `bevel95.dat` and
//! the portable zip's stay as they are, mapped by every program.
//!
//! `pack` runs where the one file is made (`platform/winkit/examples/pack.rs`, from
//! `tools\release.ps1`); `unpack` where the one file's own art file is used (Setup's Install and
//! Update, the one file running as a bar, Setup's windows). The algorithm is named in the package's
//! index (`bevel_core::package::PACKED_METHOD`), and `unpack` gives only exactly the length the
//! caller expects: never an allocation sized by a number read from the file.

use windows_sys::Win32::Storage::Compression::{
    CloseCompressor, CloseDecompressor, Compress, CreateCompressor, CreateDecompressor, Decompress, COMPRESSOR_HANDLE,
    COMPRESS_ALGORITHM, COMPRESS_ALGORITHM_LZMS, COMPRESS_ALGORITHM_MSZIP, COMPRESS_ALGORITHM_XPRESS_HUFF,
    DECOMPRESSOR_HANDLE,
};

/// One of the Compression API's algorithms (the ones measured for the art file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Mszip,
    XpressHuff,
    Lzms,
}

impl Method {
    fn id(self) -> COMPRESS_ALGORITHM {
        match self {
            Method::Mszip => COMPRESS_ALGORITHM_MSZIP,
            Method::XpressHuff => COMPRESS_ALGORITHM_XPRESS_HUFF,
            Method::Lzms => COMPRESS_ALGORITHM_LZMS,
        }
    }

    /// The method a package's index names (`bevel_core::package::PACKED_METHOD`), if known here.
    pub fn named(name: &str) -> Option<Method> {
        match name {
            "mszip" => Some(Method::Mszip),
            "xpress-huff" => Some(Method::XpressHuff),
            "lzms" => Some(Method::Lzms),
            _ => None,
        }
    }
}

/// The method the one file uses (its name is `bevel_core::package::PACKED_METHOD`).
pub fn method() -> Method {
    Method::named(bevel_core::package::PACKED_METHOD).expect("the package's method is one of the API's")
}

/// `data` compressed with `method` (the API's buffered mode: its own small header, then blocks).
pub fn pack(data: &[u8], method: Method) -> Result<Vec<u8>, String> {
    let mut handle: COMPRESSOR_HANDLE = std::ptr::null_mut();
    // SAFETY: a valid out pointer; no custom allocator.
    if unsafe { CreateCompressor(method.id(), std::ptr::null(), &mut handle) } == 0 {
        return Err(format!("CreateCompressor failed ({})", std::io::Error::last_os_error()));
    }
    // The API's own bound for incompressible data is a little over the input; a generous margin.
    let mut out = vec![0u8; data.len() + data.len() / 8 + 65_536];
    let mut written = 0usize;
    // SAFETY: both buffers are valid for the lengths given; `written` is a valid out pointer.
    let ok = unsafe { Compress(handle, data.as_ptr().cast(), data.len(), out.as_mut_ptr().cast(), out.len(), &mut written) };
    let error = std::io::Error::last_os_error();
    // SAFETY: the handle was created above and is closed once.
    unsafe { CloseCompressor(handle) };
    if ok == 0 {
        return Err(format!("Compress failed ({error})"));
    }
    out.truncate(written);
    Ok(out)
}

/// `packed` uncompressed with `method`, when it gives exactly `expected` bytes; anything else (a
/// damaged stream, a stream that says another length, a longer or shorter result) is an error.
/// The buffer is `expected` long: the caller's own number, never one read from `packed`.
pub fn unpack(packed: &[u8], method: Method, expected: usize) -> Result<Vec<u8>, String> {
    let mut handle: DECOMPRESSOR_HANDLE = std::ptr::null_mut();
    // SAFETY: a valid out pointer; no custom allocator.
    if unsafe { CreateDecompressor(method.id(), std::ptr::null(), &mut handle) } == 0 {
        return Err(format!("CreateDecompressor failed ({})", std::io::Error::last_os_error()));
    }
    let mut out = vec![0u8; expected];
    let mut written = 0usize;
    // SAFETY: both buffers are valid for the lengths given; `written` is a valid out pointer.
    let ok = unsafe { Decompress(handle, packed.as_ptr().cast(), packed.len(), out.as_mut_ptr().cast(), out.len(), &mut written) };
    let error = std::io::Error::last_os_error();
    // SAFETY: the handle was created above and is closed once.
    unsafe { CloseDecompressor(handle) };
    if ok == 0 {
        return Err(format!("the packed bytes could not be unpacked ({error})"));
    }
    if written != expected {
        return Err(format!("the packed bytes gave {written} bytes, not {expected}"));
    }
    Ok(out)
}

/// The art file a package's entry carries, from its bytes as stored (`stored`, already checked
/// against the entry's fingerprint by `bevel_core::package::unpack`): a plain entry as it is, a
/// packed one unpacked, but only when the index says it unpacks to exactly `expected_len` (the
/// length of the art file the program expects: `bevel_core::art_file::EXPECTED`, or the bar's own
/// for the maker) and it does. The caller then checks the result as any art file
/// (`bevel_core::art_file::check`). An error: the copy is damaged.
pub fn art_of(entry: &bevel_core::package::Entry, stored: &[u8], expected_len: u64) -> Result<Vec<u8>, String> {
    let Some(unpacked) = entry.unpacked else { return Ok(stored.to_vec()) };
    if unpacked != expected_len {
        return Err(format!("its {} would unpack to {unpacked} bytes, not the {expected_len} expected", entry.name));
    }
    let expected = usize::try_from(expected_len).map_err(|_| "the expected length is impossible here".to_string())?;
    unpack(stored, method(), expected).map_err(|e| format!("its {}: {e}", entry.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        // Something with both runs and noise, a few hundred kilobytes.
        let mut x = 12345u32;
        (0..400_000u32)
            .map(|i| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                if i % 7 < 4 { (i / 97) as u8 } else { (x >> 24) as u8 }
            })
            .collect()
    }

    #[test]
    fn each_method_gives_back_what_it_packed_and_refuses_damage() {
        let data = sample();
        for method in [Method::Mszip, Method::XpressHuff, Method::Lzms] {
            let packed = pack(&data, method).unwrap();
            assert!(packed.len() < data.len(), "{method:?}");
            assert_eq!(pack(&data, method).unwrap(), packed, "{method:?}: the same input packs the same");
            assert_eq!(unpack(&packed, method, data.len()).unwrap(), data, "{method:?}");
            // Another expected length: refused, whether shorter or longer.
            assert!(unpack(&packed, method, data.len() - 1).is_err(), "{method:?} shorter");
            assert!(unpack(&packed, method, data.len() + 1).is_err(), "{method:?} longer");
            // Cut short.
            assert!(unpack(&packed[..packed.len() / 2], method, data.len()).is_err(), "{method:?} cut");
            assert!(unpack(&[], method, data.len()).is_err(), "{method:?} empty");
        }
    }

    /// The real art file (a test build makes it from bevel-art, the same bytes the maker writes)
    /// through the one file's way: packed, put in a package, read back, unpacked, checked.
    #[test]
    fn the_real_art_file_goes_through_the_one_file_and_back() {
        use bevel_core::{art_file, package};
        let art = art_file::build("0.1.11 test 0");
        let expected = art_file::EXPECTED.len;
        assert_eq!(art.len() as u64, expected);
        let packed = pack(&art, method()).unwrap();
        assert!(packed.len() < art.len() / 3, "MSZIP takes it to under a third ({} bytes)", packed.len());
        assert_eq!(pack(&art, method()).unwrap(), packed, "the same art file packs to the same bytes");
        // What Setup and the bar do with a one file (`install::Bundle::of`, `install::own_art`).
        let read = |one: &[u8]| -> Result<Vec<u8>, String> {
            let files = package::unpack(one)?.ok_or("no package")?;
            let (entry, stored) = files.iter().find(|(e, _)| e.name == package::ART).ok_or("no art file")?;
            let bytes = art_of(entry, stored, expected)?;
            art_file::check(&bytes).map_err(|e| format!("{e:?}"))?;
            Ok(bytes)
        };
        let one = |packed: &[u8], claimed: u64| package::pack_with_packed_art(b"MZ bar", &[("minefield.exe", b"MZ game")], packed, claimed);
        assert!(read(&one(&packed, expected)).unwrap() == art, "unpacked, it is the art file again");
        // A plain art file (0.1.10's layout) still reads as it is.
        assert!(read(&package::pack_with_art(b"MZ bar", &[], Some(&art))).unwrap() == art);

        // Each damage is refused before anything could be written.
        let good = one(&packed, expected);
        // (The packed bytes start after the bar's 6 bytes and the game's 7.)
        let mut flipped = good.clone();
        flipped[13 + packed.len() / 2] ^= 0x10;
        assert_eq!(read(&flipped).unwrap_err(), "bevel95.dat does not match its fingerprint");
        // Damaged past the fingerprint (the package made again around the damaged bytes): the
        // unpacking or the art file's own check refuses.
        let mut bad = packed.clone();
        bad[packed.len() / 2] ^= 0x10;
        assert!(read(&one(&bad, expected)).is_err(), "a flipped byte inside the packed bytes");
        assert!(read(&one(&packed[..packed.len() - 1000], expected)).is_err(), "truncated packed bytes");
        assert!(read(&one(&packed[..10], expected)).is_err(), "almost nothing");
        // The index claims another length: refused before any unpacking.
        let err = read(&one(&packed, expected - 1)).unwrap_err();
        assert!(err.contains("would unpack to"), "{err}");
        let err = read(&one(&packed, expected + 1)).unwrap_err();
        assert!(err.contains("would unpack to"), "{err}");
        let err = read(&one(&packed, u64::MAX)).unwrap_err();
        assert!(err.contains("would unpack to"), "a huge claimed length allocates nothing: {err}");
        // Another art file packed (one that unpacks fine but is not this program's): the check.
        let other = art_file::format::file("0.1.9 test 0", 1, &art_file::format::contents(&[b"other pictures"]));
        let err = read(&one(&pack(&other, method()).unwrap(), other.len() as u64)).unwrap_err();
        assert!(err.contains("would unpack to"), "{err}");
    }

    /// The measurement behind the choice (decisions.md): each method on the real art file of the
    /// last release build. `cargo test -p bevel-winkit --release squeeze -- --ignored --nocapture`
    #[test]
    #[ignore = "measures the real art file in target\\release"]
    fn measure_on_the_real_art_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/release/bevel95.dat");
        let data = std::fs::read(path).expect("build the release and its art file first");
        println!("art file {} bytes", data.len());
        for method in [Method::Mszip, Method::XpressHuff, Method::Lzms] {
            let t = std::time::Instant::now();
            let packed = pack(&data, method).unwrap();
            let packing = t.elapsed();
            assert_eq!(pack(&data, method).unwrap(), packed, "deterministic");
            let mut times = Vec::new();
            for _ in 0..7 {
                let t = std::time::Instant::now();
                let back = unpack(&packed, method, data.len()).unwrap();
                times.push(t.elapsed());
                assert!(back == data);
            }
            times.sort();
            println!("{method:?}: {} bytes, packing {packing:?}, unpacking median {:?} (of 7)", packed.len(), times[3]);
        }
    }
}
