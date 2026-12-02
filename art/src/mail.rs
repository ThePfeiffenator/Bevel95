//! Outlook Express 4's pictures (used by `core::mail`), cut from Windows 98's MSIMNUI.DLL 4.72.3110.1 and
//! MSIMN.EXE 4.72.3110.0 on the owner's Reference PC (`private/probes/outlook-express/cutart.ps1`), raw R G B
//! with FF00FF see-through: the main window's large toolbar pictures, grey and in color (bitmaps 38 and 39,
//! 22 x 20 each: Compose Message, Reply to Author, Reply to All, Forward Message, Send and Receive, Delete,
//! Address Book), the folder list's pictures (bitmap 16, 16 x 16: Outlook Express, Inbox, Outbox, Sent Items,
//! Deleted Items, Drafts), the message list's state pictures (bitmap 2, its first 16 of 16 x 16), the
//! animated logo's first picture (bitmap 31, 38 x 38); and the program's picture, R G B A, 16x16 then
//! 32x32 (MSIMN.EXE icon group 2, its 8-bit images: equal to the window's caption in the capture), and the same group's 4-bit images for the program's file, the Start menu and Quick Search.

use crate::Depth::TrueColor;
use crate::{Art, EVERY_LOOK, Entry};

macro_rules! file {
    ($what:literal, $file:literal) => {
        Entry { what: $what, looks: EVERY_LOOK, depth: TrueColor, art: Art::Bytes(include_bytes!(concat!("../assets/mail/", $file))) }
    };
}

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    file!("mail/toolbar-cold", "toolbar-cold.rgb"),
    file!("mail/toolbar-hot", "toolbar-hot.rgb"),
    file!("mail/folders", "folders.rgb"),
    file!("mail/states", "states.rgb"),
    file!("mail/logo", "logo.rgb"),
    file!("mail/program", "program.rgba"),
    file!("mail/program-4bit", "program-4bit.rgba"),
    // The New Message and read windows' small toolbar (bitmap 1, 16 x 16, in color: Send, Undo, Cut, Copy,
    // Paste, Check Names, Select Recipients, Insert File, Insert Signature, Digitally Sign, Encrypt, Save,
    // Print, Delete, Reply to Author, Reply to All, Forward, Previous, Next), the address card before To,
    // Cc and Bcc (bitmap 12), and the header's "e" (bitmap 11's second, 32 x 32).
    file!("mail/small-tools", "small-tools.rgb"),
    file!("mail/card", "card.rgb"),
    file!("mail/header-logo", "header-logo.rgb"),
    // The New Message window's picture and the read window's (MSIMNUI.DLL icon images 30/29 and 28/27),
    // R G B A, 16x16 then 32x32.
    file!("mail/compose-icon", "compose-icon.rgba"),
    file!("mail/read-icon", "read-icon.rgba"),
];
