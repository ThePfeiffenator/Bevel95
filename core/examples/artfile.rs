//! Makes Bevel95's shared art file, `bevel95.dat` (`bevel_core::art_file` says what it is), the one
//! place it is made: `tools\install.ps1`, `tools\release.ps1` (and so the one file and the portable
//! zip) and GitHub's release build all run it. The same source and the same bar give the same
//! bytes: the file's header carries the build stamp of the bar it goes with.
//!
//!   cargo run --release -p bevel-core --example artfile -- <out bevel95.dat> <bevel95.exe>
//!   cargo run --release -p bevel-core --example artfile -- --check <bevel95.dat> [<bevel95.exe>]
//!
//! The file is checked against what the bar that was actually built expects (the facts every
//! program carries in its file, `art_file::expected_in`), not against this example's own build of
//! the core: if the source changed between the build and this run, the file made here would fit
//! this example and not the bar (the review of 2026-12-03, finding 5). Then it fails, loudly, and
//! writes nothing. A file already holding exactly these bytes is left as it is.

use std::path::Path;
use std::process::ExitCode;

use bevel_core::art_file::{self, Expected};
use bevel_core::package;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [check, file] if check == "--check" => check_file(Path::new(file), &art_file::EXPECTED, "these programs"),
        [check, file, bar] if check == "--check" => {
            expected_by(Path::new(bar)).and_then(|(_, expected)| check_file(Path::new(file), &expected, bar))
        }
        [out, bar] if !out.starts_with("--") => make(Path::new(out), Path::new(bar)),
        _ => Err("usage: artfile <out bevel95.dat> <bevel95.exe> | artfile --check <bevel95.dat> [<bevel95.exe>]".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("artfile: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The bar's bytes and what it expects of its art file.
fn expected_by(bar: &Path) -> Result<(Vec<u8>, Expected), String> {
    let bytes = std::fs::read(bar).map_err(|e| format!("cannot read {}: {e}", bar.display()))?;
    let expected = art_file::expected_in(&bytes)
        .ok_or(format!("{} does not say which art file it expects (no \"{}\" text in it)", bar.display(), art_file::format::MARK_START.trim()))?;
    Ok((bytes, expected))
}

fn make(out: &Path, bar: &Path) -> Result<(), String> {
    let (bar_bytes, expected) = expected_by(bar)?;
    let stamp = package::find_stamp(&bar_bytes).ok_or(format!("{} has no build stamp", bar.display()))?;
    let bytes = art_file::build(&format!("{} {} {}", stamp.version, stamp.build, stamp.time));
    art_file::check(&bytes).map_err(|p| format!("the file made does not read back: {p:?}"))?;
    if expected != art_file::EXPECTED {
        return Err(format!(
            "{} expects another art file (fingerprint {:016x}, {} bytes, {} pictures) than this source makes ({:016x}, {} bytes, {} pictures): \
             the pictures changed after the bar was built. Build again; nothing was written",
            bar.display(),
            expected.fingerprint,
            expected.len,
            expected.count,
            art_file::EXPECTED.fingerprint,
            art_file::EXPECTED.len,
            art_file::EXPECTED.count
        ));
    }
    art_file::check_for(&bytes, &expected).map_err(|p| format!("the file made does not fit {}: {p:?}; nothing was written", bar.display()))?;
    if std::fs::read(out).is_ok_and(|old| old == bytes) {
        println!("{} is already this art file", out.display());
    } else {
        // Written beside its place under another name, then put in place in one step.
        let temp = out.with_extension("dat.partial");
        std::fs::write(&temp, &bytes).map_err(|e| format!("cannot write {}: {e}", temp.display()))?;
        std::fs::rename(&temp, out).map_err(|e| {
            let _ = std::fs::remove_file(&temp);
            format!("cannot put {} in place: {e}", out.display())
        })?;
    }
    check_file(out, &expected, &bar.display().to_string())
}

fn check_file(file: &Path, expected: &Expected, against: &str) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let facts = art_file::check_for(&bytes, expected).map_err(|p| format!("{} does not fit {against}: {p:?}", file.display()))?;
    println!(
        "  {}  {} bytes  {} pictures  fingerprint {:016x}  stamp {}  sha256 {}  (fits {against})",
        file.display(),
        bytes.len(),
        facts.pictures,
        expected.fingerprint,
        facts.stamp,
        package::hex(&package::sha256(&bytes))
    );
    Ok(())
}
