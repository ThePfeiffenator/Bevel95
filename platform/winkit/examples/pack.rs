//! Makes the one file of a release (`tools\release.ps1` runs it; `bevel_core::package` says how
//! it is laid out), or checks one. Here in bevel-winkit rather than the core since the art file is
//! carried packed by Windows' Compression API (`bevel_winkit::squeeze`, 2026-12-04).
//!
//!   cargo run --release -p bevel-winkit --example pack -- <out.exe> <bevel95.exe> <companion.exe>... <bevel95.dat>
//!   cargo run --release -p bevel-winkit --example pack -- --check <file.exe>
//!   cargo run --release -p bevel-winkit --example pack -- --settings <settings.txt>
//!
//! `--settings` writes a new portable copy's settings.txt (Bevel95's defaults, with its mark:
//! `config::DEFAULT_FILE`, and the line that asks for the first-launch welcome:
//! `welcome::portable_file`), for the release's portable zip. `--check` prints the art file's
//! length and SHA-256 once unpacked (the file Setup installs), and its packed form beside them.

use std::path::Path;
use std::process::ExitCode;

use bevel_core::package;
use bevel_winkit::squeeze;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [check, file] if check == "--check" => check_file(Path::new(file)),
        [settings, out] if settings == "--settings" => {
            std::fs::write(out, bevel_core::welcome::portable_file()).map_err(|e| format!("cannot write {out}: {e}"))
        }
        [out, bar, programs @ ..] if !out.starts_with("--") && !programs.is_empty() => make(Path::new(out), bar, programs),
        _ => Err("usage: pack <out.exe> <bevel95.exe> <companion.exe>... | pack --check <file.exe>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pack: {e}");
            ExitCode::FAILURE
        }
    }
}

fn make(out: &Path, bar: &str, programs: &[String]) -> Result<(), String> {
    let read = |p: &str| std::fs::read(p).map_err(|e| format!("cannot read {p}: {e}"));
    let bar_bytes = read(bar)?;
    if package::is_packed(&bar_bytes) {
        return Err(format!("{bar} is a package already"));
    }
    refuse_test_build(bar, &bar_bytes)?;
    // What the bar that was built expects of its art file, read out of it (not this example's own
    // build of the core, which may be of a newer source: the review of 2026-12-03, finding 5).
    let expected = bevel_core::art_file::expected_in(&bar_bytes).ok_or(format!("{bar} does not say which art file it expects"))?;
    let mut files = Vec::new();
    let mut art = None;
    for p in programs {
        let name = Path::new(p).file_name().and_then(|n| n.to_str()).ok_or(format!("{p} has no file name"))?;
        let bytes = read(p)?;
        // The shared art file (`core/examples/artfile.rs` made it): it must fit the bar.
        if name.eq_ignore_ascii_case(package::ART) {
            bevel_core::art_file::check_for(&bytes, &expected).map_err(|e| format!("{p} does not fit {bar} ({e:?}); make it again"))?;
            art = Some(bytes);
            continue;
        }
        refuse_test_build(p, &bytes)?;
        // Every companion expects the same art file as the bar (they were built together).
        if bevel_core::art_file::expected_in(&bytes) != Some(expected) {
            return Err(format!("{p} expects another art file than {bar}: they were not built together; build again"));
        }
        files.push((name.to_ascii_lowercase(), bytes));
    }
    let list: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    // The art file is carried packed (decisions.md, "The shared art file": a scanner took the raw
    // one inside the one file for a threat, 2026-12-04). Packed twice, to be sure the same input
    // gives the same bytes on this PC, and unpacked again before anything is written.
    let bytes = match &art {
        Some(art) => {
            let method = squeeze::method();
            let packed = squeeze::pack(art, method)?;
            if squeeze::pack(art, method)? != packed {
                return Err("packing the art file twice gave different bytes".into());
            }
            if squeeze::unpack(&packed, method, art.len())? != *art {
                return Err("the packed art file does not unpack to itself".into());
            }
            package::pack_with_packed_art(&bar_bytes, &list, &packed, art.len() as u64)
        }
        None => package::pack_with_art(&bar_bytes, &list, None),
    };
    // Read back through the same code Setup uses: the names are allowed, the fingerprints match,
    // the art file unpacks to the one the bar expects.
    let files = package::unpack(&bytes)?.ok_or("the package cannot be read back")?;
    for (entry, stored) in &files {
        if entry.name == package::ART {
            let back = squeeze::art_of(entry, stored, expected.len)?;
            if Some(&back) != art.as_ref() {
                return Err("the art file read back is not the one given".into());
            }
        }
    }
    std::fs::write(out, &bytes).map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    check_file(out)
}

/// A program built by `cargo test` (winkit's feature `test-scratch`) keeps its files in a scratch
/// folder: it is never packed (the third safety review of 2026-11-18, suspected 1). Its mark is that
/// folder's name, which only the tests' code holds (put together here, so that this example's own
/// file is the only one with it).
fn refuse_test_build(name: &str, bytes: &[u8]) -> Result<(), String> {
    let mark = ["bevel95", "tests", "localappdata"].join("-");
    if bytes.windows(mark.len()).any(|w| w == mark.as_bytes()) {
        return Err(format!("{name} is a test build (made by cargo test); run cargo build --release and try again"));
    }
    Ok(())
}

fn check_file(file: &Path) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let files = package::unpack(&bytes)?.ok_or(format!("{} is no package", file.display()))?;
    for (entry, stored) in &files {
        if entry.unpacked.is_some() {
            // The packed art file: its length and fingerprint once unpacked (what Setup installs and
            // what the portable zip holds), checked as the bar expects it, and its packed form.
            let expected = bevel_core::art_file::expected_in(files[0].1).ok_or("the bar does not say which art file it expects")?;
            let art = squeeze::art_of(entry, stored, expected.len)?;
            bevel_core::art_file::check_for(&art, &expected).map_err(|e| format!("its {} does not fit its bar ({e:?})", entry.name))?;
            println!(
                "  {:<26} {:>10} bytes  sha256 {}  (carried packed, {}: {} bytes, sha256 {})",
                entry.name,
                art.len(),
                package::hex(&package::sha256(&art)),
                package::PACKED_METHOD,
                entry.len,
                package::hex(&entry.sha256)
            );
            continue;
        }
        println!("  {:<26} {:>10} bytes  sha256 {}", entry.name, entry.len, package::hex(&entry.sha256));
    }
    if let Some(stamp) = package::find_stamp(files[0].1) {
        println!("  build stamp: version {} build {} (commit time {})", stamp.version, stamp.build, stamp.time);
    }
    println!("  {} programs, every fingerprint matches", files.len());
    Ok(())
}
