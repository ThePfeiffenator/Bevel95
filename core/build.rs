//! What every program expects of Bevel95's shared art file (`src/art_file`): the fingerprint of
//! its contents and the number of its pictures, worked out from bevel-art while the core is built,
//! with the same layout code the file is made with (`src/art_file/format.rs`). A program built
//! from other pictures expects another file, and says so instead of drawing the wrong ones.

use std::path::PathBuf;

#[path = "src/art_file/format.rs"]
#[allow(dead_code)]
mod format;

fn main() {
    // Run again when the layout changes; bevel-art changing rebuilds (and so reruns) this script.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/art_file/format.rs");
    let pictures: Vec<&[u8]> = bevel_art::file_entries()
        .map(|e| match e.art {
            bevel_art::Art::Bytes(b) => b,
            _ => panic!("the art file holds only files: {}", e.what),
        })
        .collect();
    let fingerprint = format::fingerprint(&format::contents(&pictures));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join("art_file_expected.rs");
    let text = format!(
        "/// The fingerprint (XXH64) of the art file's contents this program was built for.\n\
         pub const FINGERPRINT: u64 = 0x{fingerprint:016x};\n\
         /// How many pictures that file holds.\n\
         pub const COUNT: u32 = {};\n",
        pictures.len()
    );
    std::fs::write(&out, text).expect("the expected art file's facts are written");
}
