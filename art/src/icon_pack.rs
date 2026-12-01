//! The icon pack's pictures (`bevel_core::icon_pack`): hand-made Windows 98 style icons drawn for the
//! owner, at 16x16 and 32x32, straight RGBA. Not Microsoft's and not the program makers' own files.
//! Written by `tools/dev/icon-pack.ps1` (`core/tests/icon_pack.rs`); do not edit by hand.

use crate::{Art, Depth, EVERY_LOOK, Entry};

const fn pack(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: EVERY_LOOK, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

pub(crate) const ENTRIES: &[Entry] = &[
    pack("icon-pack/chatgpt-16", include_bytes!("../assets/icon-pack/chatgpt-16.rgba")),
    pack("icon-pack/chatgpt-32", include_bytes!("../assets/icon-pack/chatgpt-32.rgba")),
    pack("icon-pack/firefox-16", include_bytes!("../assets/icon-pack/firefox-16.rgba")),
    pack("icon-pack/firefox-32", include_bytes!("../assets/icon-pack/firefox-32.rgba")),
    pack("icon-pack/google-chrome-16", include_bytes!("../assets/icon-pack/google-chrome-16.rgba")),
    pack("icon-pack/google-chrome-32", include_bytes!("../assets/icon-pack/google-chrome-32.rgba")),
];
