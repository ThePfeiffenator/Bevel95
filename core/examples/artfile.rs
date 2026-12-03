//! Makes Bevel95's shared art file, `bevel95.dat` (`bevel_core::art_file` says what it is), the one
//! place it is made: `tools\install.ps1`, `tools\release.ps1` (and so the one file and the portable
//! zip) and GitHub's release build all run it. The same source and the same bar give the same
//! bytes: the file's header carries the build stamp of the bar it goes with.
//!
//!   cargo run --release -p bevel-core --example artfile -- <out bevel95.dat> <bevel95.exe>
//!   cargo run --release -p bevel-core --example artfile -- --check <bevel95.dat>
//!
//! A file already holding exactly these bytes is left as it is.

use std::path::Path;
use std::process::ExitCode;

use bevel_core::{art_file, package};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [check, file] if check == "--check" => check_file(Path::new(file)),
        [out, bar] if !out.starts_with("--") => make(Path::new(out), Path::new(bar)),
        _ => Err("usage: artfile <out bevel95.dat> <bevel95.exe> | artfile --check <bevel95.dat>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("artfile: {e}");
            ExitCode::FAILURE
        }
    }
}

fn make(out: &Path, bar: &Path) -> Result<(), String> {
    let bar_bytes = std::fs::read(bar).map_err(|e| format!("cannot read {}: {e}", bar.display()))?;
    let stamp = package::find_stamp(&bar_bytes).ok_or(format!("{} has no build stamp", bar.display()))?;
    let bytes = art_file::build(&format!("{} {} {}", stamp.version, stamp.build, stamp.time));
    art_file::check(&bytes).map_err(|p| format!("the file made does not read back: {p:?}"))?;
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
    check_file(out)
}

fn check_file(file: &Path) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let facts = art_file::check(&bytes).map_err(|p| format!("{} does not fit these programs: {p:?}", file.display()))?;
    println!(
        "  {}  {} bytes  {} pictures  fingerprint {:016x}  stamp {}  sha256 {}",
        file.display(),
        bytes.len(),
        facts.pictures,
        art_file::FINGERPRINT,
        facts.stamp,
        package::hex(&package::sha256(&bytes))
    );
    Ok(())
}
