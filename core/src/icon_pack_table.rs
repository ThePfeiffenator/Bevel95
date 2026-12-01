//! The icon pack's table (`icon_pack`). Written by `tools/dev/icon-pack.ps1`
//! (`core/tests/icon_pack.rs`); do not edit by hand. An empty table switches the pack off.

#[allow(unused_imports)]
use crate::art::Look;
use crate::icon_pack::Packed;

pub const PACK: &[Packed] = &[
    Packed {
        id: "chatgpt",
        name: "ChatGPT",
        exes: &["chatgpt.exe"],
        store_name: Some("OpenAI.Codex"),
        icon16: crate::art::bytes("icon-pack/chatgpt-16", Look::Win98),
        icon32: crate::art::bytes("icon-pack/chatgpt-32", Look::Win98),
    },
    Packed {
        id: "firefox",
        name: "Firefox",
        exes: &["firefox.exe"],
        store_name: None,
        icon16: crate::art::bytes("icon-pack/firefox-16", Look::Win98),
        icon32: crate::art::bytes("icon-pack/firefox-32", Look::Win98),
    },
    Packed {
        id: "google-chrome",
        name: "Google Chrome",
        exes: &["chrome.exe"],
        store_name: None,
        icon16: crate::art::bytes("icon-pack/google-chrome-16", Look::Win98),
        icon32: crate::art::bytes("icon-pack/google-chrome-32", Look::Win98),
    },
];
