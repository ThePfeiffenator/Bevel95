//! Windows XP's taskbar and Start menu (Luna, blue), for Bevel95's XP bar style (brief 112).
//!
//! Since brief 117 every picture here is from the owner's own Windows XP (the Reference PC made
//! from the owner's disc, XP Professional SP3): Luna's bitmaps from its luna.msstyles, and cuts
//! from the PC's captures where Windows draws in code. The cutting tool is `core/tests/xp_pc.rs`
//! (`cut_xp_art`); the private list of where each came from is `private/art-inventory.md`. The
//! first pass from published screenshots (one sheet, `luna.rgba`) is gone.

use crate::{Art, Depth, Entry, Look};

const XP: &[Look] = &[Look::WinXp];

/// One picture of the owner's own XP (True Color).
const fn xp(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: XP, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

pub(crate) const ENTRIES: &[Entry] = &[
    // From the owner's own Windows XP (brief 117; `core/tests/xp_pc.rs`, `cut_xp_art`): Luna's
    // bitmaps from its luna.msstyles as stored (straight alpha; the theme's see-through colour,
    // magenta or red, made alpha 0), drawn by XP's theme engine with their sizing margins.
    // 50x28: TaskBar.BackgroundBottom (tiled; margins 0, 0, 15, 11).
    xp("xp/taskbar", include_bytes!("../assets/xp/taskbar.rgba")),
    // 99x99: Start::Button, 3 states of 33 (normal, under the pointer, pressed; margins 6, 52, 13,
    // 14; magenta see-through).
    xp("xp/start-button", include_bytes!("../assets/xp/start-button.rgba")),
    // 72x90: the flag and the word "start" as Windows drew them on each state (3 of 30 rows; x
    // 8..80 of the button), cut from the captures desktop, start-hot-edge and start-open: the
    // pixels that differ from the button painted from the theme, the rest see-through.
    xp("xp/start-word", include_bytes!("../assets/xp/start-word.rgba")),
    // 391x5: the Start menu's drop shadow on the bar's top rows while the menu is open (Windows opens
    // it at the press), its share of black per pixel (premultiplied black), measured on the owner's
    // start-open capture against the unshadowed bar (the owner's fault of 2026-11-26).
    xp("xp/start-menu-shadow", include_bytes!("../assets/xp/start-menu-shadow.rgba")),
    // 26x168: TaskBand::Toolbar.Button, 6 states of 28 (normal, under the pointer, pressed, -, in
    // front, in front under the pointer; margins 17, 5, 15, 8; magenta see-through).
    xp("xp/task-button", include_bytes!("../assets/xp/task-button.rgba")),
    // 26x28: TaskBand.FlashButton (margins 4; magenta see-through).
    xp("xp/task-flash", include_bytes!("../assets/xp/task-flash.rgba")),
    // 110x28: TrayNotifyHoriz's background (margins 34, 10, 12, 12; red see-through).
    xp("xp/tray", include_bytes!("../assets/xp/tray.rgba")),
    // The Start menu. 120x63: StartPanel.UserPane (margins 59, 60, 62, 0; magenta see-through: the
    // rounded corners).
    xp("xp/menu-band", include_bytes!("../assets/xp/menu-band.rgba")),
    // 156x4: StartPanel.ProgList, the left column (margins 2, 153, 3, 0).
    xp("xp/menu-left", include_bytes!("../assets/xp/menu-left.rgba")),
    // 180x6: StartPanel.PlacesList, the right column (margins 172, 7, 3, 1).
    xp("xp/menu-right", include_bytes!("../assets/xp/menu-right.rgba")),
    // 97x39: StartPanel.Logoff, the bottom band (margins 49, 47, 0, 38).
    xp("xp/menu-logoff", include_bytes!("../assets/xp/menu-logoff.rgba")),
    // 72x48: StartPanel.LogoffButtons, normal then under the pointer (24x24 each: undock, log off,
    // turn off; alpha).
    xp("xp/menu-logoff-buttons", include_bytes!("../assets/xp/menu-logoff-buttons.rgba")),
    // 55x55: StartPanel.UserPicture, the user picture's frame (margins 6, 10, 6, 10; alpha).
    xp("xp/menu-user-frame", include_bytes!("../assets/xp/menu-user-frame.rgba")),
    // 4x2: StartPanel.MorePrograms, All Programs' part (margins 3, 0, 0, 1).
    xp("xp/menu-more", include_bytes!("../assets/xp/menu-more.rgba")),
    // 16x48: StartPanel.MoreProgramsArrow, normal then under the pointer (alpha).
    xp("xp/menu-more-arrow", include_bytes!("../assets/xp/menu-more-arrow.rgba")),
    // 48x48: the user picture, chess (one of XP's stock pictures, from the owner's XP).
    xp("xp/menu-user-picture", include_bytes!("../assets/xp/menu-user-picture.rgba")),
    // Cuts from the owner's start-open: the left separator (160x2), the right one (134x2), the
    // right column's ten icons (24x24 each, on the column's blue, stacked).
    xp("xp/menu-separator-left", include_bytes!("../assets/xp/menu-separator-left.rgba")),
    xp("xp/menu-separator-right", include_bytes!("../assets/xp/menu-separator-right.rgba")),
    xp("xp/menu-right-icons", include_bytes!("../assets/xp/menu-right-icons.rgba")),
    // ---- XP upscaled above size 1 (brief 121): 4x masters, BEVEL95'S OWN ENLARGEMENTS of XP's
    // pictures, not Microsoft's. Each exactly 4 times its 1x Luna part, straight alpha, brought in
    // from the owner's kit by `tools/dev/xp-kit.ps1` (the private inventory names each one's
    // source: the owner's own upscales of their XP's pictures, pictures derived from them, stand-ins
    // until the owner's own, the flag a placeholder). Drawn by `core::xp4`, shrunk by area to the
    // size and laid by XP's theme rule with the margins times the size.
    xp("xp4/start-button-normal", include_bytes!("../assets/xp4/start-button-normal.rgba")),
    xp("xp4/start-button-hot", include_bytes!("../assets/xp4/start-button-hot.rgba")),
    xp("xp4/start-button-pressed", include_bytes!("../assets/xp4/start-button-pressed.rgba")),
    xp("xp4/start-word", include_bytes!("../assets/xp4/start-word.rgba")),
    xp("xp4/start-word-shadow", include_bytes!("../assets/xp4/start-word-shadow.rgba")),
    xp("xp4/start-flag", include_bytes!("../assets/xp4/start-flag.rgba")),
    xp("xp4/taskbar", include_bytes!("../assets/xp4/taskbar.rgba")),
    xp("xp4/task-button-normal", include_bytes!("../assets/xp4/task-button-normal.rgba")),
    xp("xp4/task-button-hot", include_bytes!("../assets/xp4/task-button-hot.rgba")),
    xp("xp4/task-button-in-front", include_bytes!("../assets/xp4/task-button-in-front.rgba")),
    xp("xp4/task-button-in-front-hot", include_bytes!("../assets/xp4/task-button-in-front-hot.rgba")),
    xp("xp4/task-button-flashing", include_bytes!("../assets/xp4/task-button-flashing.rgba")),
    xp("xp4/tray", include_bytes!("../assets/xp4/tray.rgba")),
    xp("xp4/menu-band", include_bytes!("../assets/xp4/menu-band.rgba")),
    xp("xp4/menu-user-frame", include_bytes!("../assets/xp4/menu-user-frame.rgba")),
    xp("xp4/menu-left", include_bytes!("../assets/xp4/menu-left.rgba")),
    xp("xp4/menu-right", include_bytes!("../assets/xp4/menu-right.rgba")),
    xp("xp4/menu-more", include_bytes!("../assets/xp4/menu-more.rgba")),
    xp("xp4/menu-more-arrow-normal", include_bytes!("../assets/xp4/menu-more-arrow-normal.rgba")),
    xp("xp4/menu-more-arrow-hot", include_bytes!("../assets/xp4/menu-more-arrow-hot.rgba")),
    xp("xp4/menu-logoff", include_bytes!("../assets/xp4/menu-logoff.rgba")),
];
