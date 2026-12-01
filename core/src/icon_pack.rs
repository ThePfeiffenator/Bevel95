//! The icon pack: hand-made Windows 98 style icons for popular programs, drawn for the owner (not
//! Microsoft's pictures and not the program makers' own files). In the 95, 98 and 2000 looks at True
//! Color with `icon_style = classic` (where today's pictures are drawn in the old style:
//! `icon_style::applies`), a live picture that belongs to a program in the pack shows the pack's
//! 16x16 or 32x32 picture in place of the automatic conversion.
//!
//! Decided by what the item IS, never by its name: a reader that reads a live picture for a program
//! file, a shortcut (its target as the shortcut names it) or a program's window knows the program's
//! file; when that file name (whole, lower case, without its folder) is one of a pack entry's
//! (`for_program`), the reader hands the picture over `marked` (one fully see-through pixel's
//! colour set to the entry's mark: the picture draws the same everywhere, but is now a picture of
//! its own, told apart from the same picture read for anything else). The painters already ask
//! `icon_style::shown` for every live picture; it asks `shown` here first. A document showing a
//! program's picture is never marked, so never replaced; a shortcut whose target cannot be read is
//! never marked.
//!
//! The pack's pictures are in `art` (`icon-pack/<id>-16`, `-32`), with the table
//! `icon_pack_table::PACK`, both written by `tools/dev/icon-pack.ps1` from the delivered folders
//! (`private/probes/icon-pack/*/manifest.json` and `icons/<id>/16.png`, `32.png`), checked by
//! `check` (sizes, see-through only 0 or 255, both sizes, the id's and program names' form).
//! An empty table switches the pack off (nothing else changes).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::fb::Icon;
use crate::theme::Theme;

/// One program of the pack.
#[derive(Debug)]
pub struct Packed {
    /// Lower-case letters, digits and hyphens.
    pub id: &'static str,
    pub name: &'static str,
    /// The program's file names, lower case, ending ".exe".
    pub exes: &'static [&'static str],
    /// The Store-style app's name, when the manifest gives one (matched only where Bevel95 knows a
    /// row's package name).
    pub store_name: Option<&'static str>,
    /// Straight RGBA, 16x16 and 32x32.
    pub icon16: &'static [u8],
    pub icon32: &'static [u8],
}

/// The pack as built (`icon_pack_table`).
pub fn pack() -> &'static [Packed] {
    crate::icon_pack_table::PACK
}

/// The pack's entry for a program file (`path`: a whole path or a file name; compared by its file
/// name, whole and lower case). `None` for anything else.
pub fn for_program(path: &str) -> Option<&'static Packed> {
    for_program_in(pack(), path)
}

/// `for_program` in `pack` (tests give a made-up pack). A Store-style app (`programs::APP_PREFIX`
/// and its ID, as the Programs menu's and Quick Search's rows and a shortcut to an app carry it) is
/// found by its package name (`for_app_in`), never by a file name or a display name.
pub fn for_program_in<'a>(pack: &'a [Packed], path: &str) -> Option<&'a Packed> {
    let prefix = crate::programs::APP_PREFIX;
    if path.len() >= prefix.len() && path.is_char_boundary(prefix.len()) && path[..prefix.len()].eq_ignore_ascii_case(prefix) {
        return for_app_in(pack, &path[prefix.len()..]);
    }
    let name = path.rsplit(['\\', '/']).next()?.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    pack.iter().find(|p| p.exes.iter().any(|e| *e == name))
}

/// The package name of a Store-style app's ID "<package name>_<publisher>!<app>" (the package
/// family's part before its publisher, `programs::is_store_app`'s form): "OpenAI.Codex" of
/// "OpenAI.Codex_2p2nqsd0c76g0!App". `None` for anything else.
pub fn package_name(app_id: &str) -> Option<&str> {
    if !crate::programs::is_store_app(app_id) {
        return None;
    }
    let family = app_id.split_once('!')?.0;
    let name = family.rsplit_once('_')?.0;
    (!name.is_empty() && !name.contains('_')).then_some(name)
}

/// The pack's entry for a Store-style app by its ID: its package name equal, whole and in any
/// case, to an entry's `store_name`.
pub fn for_app_in<'a>(pack: &'a [Packed], app_id: &str) -> Option<&'a Packed> {
    let name = package_name(app_id)?;
    pack.iter().find(|p| p.store_name.is_some_and(|s| s.eq_ignore_ascii_case(name)))
}

/// The pack's entry for a Store-style app by its name, when the manifest gave one.
pub fn for_store_in<'a>(pack: &'a [Packed], store_name: &str) -> Option<&'a Packed> {
    (!store_name.is_empty()).then(|| pack.iter().find(|p| p.store_name == Some(store_name))).flatten()
}

/// The entry's picture at `size` (16 or 32; `None` for any other size).
pub fn picture(p: &Packed, size: i32) -> Option<Icon> {
    let bytes = match size {
        16 => p.icon16,
        32 => p.icon32,
        _ => return None,
    };
    (bytes.len() == (size * size * 4) as usize).then(|| crate::luna::icon_of(bytes, size))
}

/// The mark of entry `k`: the colour given to one see-through pixel.
fn mark_of(k: usize) -> u32 {
    0x00B9_5000 | (k as u32 & 0xFFF)
}

/// The marked pictures: by content, the entry's pictures to show (16 and 32).
type Marked = HashMap<Vec<u32>, [Option<Arc<Icon>>; 2]>;
static MARKED: Mutex<Option<Marked>> = Mutex::new(None);
/// At most this many marked pictures are kept (a program's windows, menus and shortcuts give a few
/// each).
const MOST: usize = 512;

/// `icon`, read for the program file `program`, as the reader hands it over: marked when the
/// program is in the pack (and the picture has a see-through pixel and is 16 or 32 square), else
/// unchanged. Off the paint path (the readers).
pub fn mark(icon: Icon, program: &str) -> Icon {
    let pack = pack();
    match for_program_in(pack, program) {
        Some(p) => mark_as(icon, p, pack.iter().position(|q| std::ptr::eq(q, p)).unwrap_or(0)),
        None => icon,
    }
}

/// `mark` for entry `p`, the `k`th of its pack.
pub fn mark_as(mut icon: Icon, p: &Packed, k: usize) -> Icon {
    if icon.width != icon.height || picture(p, icon.width).is_none() {
        return icon;
    }
    let Some(at) = icon.pixels.iter().position(|q| q >> 24 == 0) else { return icon };
    icon.pixels[at] = mark_of(k);
    if let Ok(mut m) = MARKED.lock() {
        let m = m.get_or_insert_with(HashMap::new);
        if m.len() >= MOST {
            m.clear();
        }
        m.insert(icon.pixels.clone(), [picture(p, 16).map(Arc::new), picture(p, 32).map(Arc::new)]);
    }
    icon
}

/// The pack's picture for a marked `icon` where `theme` shows today's pictures in the old style
/// (`icon_style::applies`: the 95, 98 and 2000 looks at True Color, `icon_style = classic`);
/// `None` for every other picture, and under the XP and 7 styles, `modern`, 16 and 256 colors.
pub fn shown(theme: &Theme, icon: &Icon) -> Option<Arc<Icon>> {
    if !crate::icon_style::applies(theme) {
        return None;
    }
    shown_any(icon, icon.width)
}

/// The pack's picture at `size` (16 or 32) for a marked `icon`, wherever it applies (`shown` asks
/// `applies` first; `icon_style::shown_small` asks it for the small picture made from a marked
/// large one).
pub(crate) fn shown_any(icon: &Icon, size: i32) -> Option<Arc<Icon>> {
    if !icon.pixels.iter().any(|q| q >> 24 == 0 && q & 0xFF_F000 == 0xB9_5000) {
        return None;
    }
    let both = MARKED.lock().ok()?.as_ref()?.get(&icon.pixels).cloned()?;
    match size {
        16 => both[0].clone(),
        32 => both[1].clone(),
        _ => None,
    }
}

/// Why a delivered entry is refused (`check`), in plain words; `Ok` when it is good.
/// `icons`: its 16 and 32 pictures as delivered (`None`: the file is missing), straight RGBA.
pub fn check(id: &str, exes: &[String], icon16: Option<&Icon>, icon32: Option<&Icon>) -> Result<(), String> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
        return Err(format!("the id \"{id}\" must be lower-case letters, digits and hyphens"));
    }
    if exes.is_empty() {
        return Err(format!("{id}: no program file named (\"exe\")"));
    }
    for e in exes {
        let plain = e.len() > 4 && e.ends_with(".exe") && !e.chars().any(|c| c.is_uppercase() || "\\/:*?\"<>|".contains(c));
        if !plain {
            return Err(format!("{id}: the program file \"{e}\" must be a lower-case file name ending .exe, without a folder"));
        }
    }
    for (size, icon) in [(16, icon16), (32, icon32)] {
        let Some(icon) = icon else { return Err(format!("{id}: the {size}x{size} picture is missing")) };
        if (icon.width, icon.height) != (size, size) {
            return Err(format!("{id}: the {size}x{size} picture is {}x{}", icon.width, icon.height));
        }
        if let Some(a) = icon.pixels.iter().map(|p| p >> 24).find(|a| *a != 0 && *a != 255) {
            return Err(format!("{id}: the {size}x{size} picture has a half see-through pixel (alpha {a}); only 0 and 255 are allowed"));
        }
        if icon.pixels.iter().all(|p| p >> 24 == 0) {
            return Err(format!("{id}: the {size}x{size} picture is empty"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Depth, WIN98, WINXP};

    /// `size` square of one opaque colour, as straight RGBA bytes kept for the test's life.
    fn solid(size: i32, rgb: [u8; 3]) -> &'static [u8] {
        Box::leak((0..size * size).flat_map(|_| [rgb[0], rgb[1], rgb[2], 0xFF]).collect::<Vec<u8>>().into_boxed_slice())
    }

    fn made_up() -> Vec<Packed> {
        vec![Packed {
            id: "made-up",
            name: "Made Up",
            exes: &["madeup.exe", "madeup64.exe"],
            store_name: Some("MadeUp.App"),
            icon16: solid(16, [0x10, 0x80, 0x10]),
            icon32: solid(32, [0x10, 0x10, 0x80]),
        }]
    }

    /// Today's picture of a program: a white square on see-through corners.
    fn todays(size: i32) -> Icon {
        let pixels = (0..size * size).map(|k| if k == 0 || k == size * size - 1 { 0 } else { 0xFFFF_FFFF }).collect();
        Icon { width: size, height: size, pixels }
    }

    #[test]
    fn a_marked_picture_shows_the_packs_only_where_the_old_style_applies() {
        let pack = made_up();
        let plain = todays(32);
        let marked = mark_as(plain.clone(), &pack[0], 7);
        assert_ne!(marked.pixels, plain.pixels, "marked: a picture of its own");
        assert_eq!(marked.pixels.iter().filter(|p| **p >> 24 != 0).count(), plain.pixels.iter().filter(|p| **p >> 24 != 0).count(), "it draws the same");
        let shown_98 = shown(&WIN98, &marked).expect("the 98 look at True Color shows the pack's");
        assert_eq!((shown_98.width, shown_98.pixels[0]), (32, 0xFF10_1080));
        assert!(shown(&WIN98, &plain).is_none(), "the same picture read for anything else (a document) is not replaced");
        assert!(shown(&WINXP, &marked).is_none(), "not under the XP style");
        let sixteen = Theme { depth: Depth::Sixteen, ..WIN98 };
        assert!(shown(&sixteen, &marked).is_none(), "not at 16 colors");
        let small = mark_as(todays(16), &pack[0], 7);
        assert_eq!(shown(&WIN98, &small).map(|i| i.pixels[0]), Some(0xFF10_8010));
        let odd = mark_as(todays(24), &pack[0], 7);
        assert!(shown(&WIN98, &odd).is_none(), "only 16 and 32");
    }

    #[test]
    fn the_format_checker_refuses_bad_entries() {
        let ok16 = crate::luna::icon_of(solid(16, [1, 2, 3]), 16);
        let ok32 = crate::luna::icon_of(solid(32, [1, 2, 3]), 32);
        let exes = vec!["chrome.exe".to_string()];
        assert_eq!(check("google-chrome", &exes, Some(&ok16), Some(&ok32)), Ok(()));
        assert!(check("Google Chrome", &exes, Some(&ok16), Some(&ok32)).is_err(), "the id's form");
        assert!(check("", &exes, Some(&ok16), Some(&ok32)).is_err());
        assert!(check("x", &[], Some(&ok16), Some(&ok32)).is_err(), "no program file");
        for bad in ["Chrome.exe", "chrome", "C:\\chrome.exe", "chrome.EXE", ".exe"] {
            assert!(check("x", &[bad.to_string()], Some(&ok16), Some(&ok32)).is_err(), "{bad}");
        }
        assert!(check("x", &exes, None, Some(&ok32)).is_err(), "both sizes");
        assert!(check("x", &exes, Some(&ok32), Some(&ok32)).is_err(), "16 must be 16x16");
        let mut soft = ok32.clone();
        soft.pixels[5] = 0x80FF_FFFF;
        assert!(check("x", &exes, Some(&ok16), Some(&soft)).is_err(), "alpha only 0 or 255");
        let empty = Icon { width: 16, height: 16, pixels: vec![0; 256] };
        assert!(check("x", &exes, Some(&empty), Some(&ok32)).is_err());
    }

    #[test]
    fn a_program_matches_by_its_whole_file_name() {
        let pack = made_up();
        assert!(for_program_in(&pack, "C:\\Program Files\\Made Up\\MadeUp.EXE").is_some());
        assert!(for_program_in(&pack, "madeup64.exe").is_some());
        assert!(for_program_in(&pack, "D:/x/madeup.exe").is_some());
        assert!(for_program_in(&pack, "notmadeup.exe").is_none(), "the whole name, not a part");
        assert!(for_program_in(&pack, "C:\\Made Up\\madeup.exe.lnk").is_none(), "a shortcut's own name never matches");
        assert!(for_program_in(&pack, "Made Up").is_none(), "never by its display name");
        assert!(for_program_in(&pack, "").is_none());
        assert!(for_store_in(&pack, "MadeUp.App").is_some());
        assert!(for_store_in(&pack, "").is_none());
    }

    /// A Store-style app (a shortcut to it, its Programs menu and Quick Search rows) is found by the
    /// package name in its ID, whole and in any case; never by another package of the same
    /// publisher, a malformed ID, or a display name.
    #[test]
    fn a_store_app_matches_by_its_package_name() {
        let pack = made_up();
        let app = |id: &str| format!("{}{id}", crate::programs::APP_PREFIX);
        assert_eq!(package_name("MadeUp.App_1a2b3c4d5e6f7!App"), Some("MadeUp.App"));
        assert!(for_program_in(&pack, &app("MadeUp.App_1a2b3c4d5e6f7!App")).is_some());
        assert!(for_program_in(&pack, &app("madeup.app_1a2b3c4d5e6f7!Main")).is_some(), "any case, any app of the package");
        assert!(for_program_in(&pack, &"shell:appsfolder\\MadeUp.App_1a2b3c4d5e6f7!App".to_string()).is_some());
        assert!(for_program_in(&pack, &app("MadeUp.AppBeta_1a2b3c4d5e6f7!App")).is_none(), "another app of the same publisher");
        assert!(for_program_in(&pack, &app("MadeUp_1a2b3c4d5e6f7!App")).is_none(), "a part of the name is not the name");
        for bad in ["MadeUp.App", "MadeUp.App!App", "MadeUp.App_1a2b!App", "MadeUp.App_1a2b3c4d5e6f7!", "_1a2b3c4d5e6f7!App", "MadeUp.App_1a2b3c4d5e6f7"] {
            assert!(for_program_in(&pack, &app(bad)).is_none(), "malformed: {bad}");
        }
        assert!(for_program_in(&pack, &app("Made Up")).is_none(), "never by a display name");
        assert!(for_program_in(&pack, "Made Up").is_none());
        assert!(for_program_in(&pack, &app("Other.Maker_9z8y7x6w5v4u3!App")).is_none(), "another package");
    }

    /// The pack as built (2026-12-01: Google Chrome, Firefox and ChatGPT): each entry is found by
    /// its own program file, wherever it is and in any case, and by nothing else; each has both
    /// pictures. (The owner decided the pack is public with 0.1.9; an emptied table fails here on
    /// purpose, so emptying it is a visible step.)
    #[test]
    fn the_built_pack_holds_chrome_firefox_and_chatgpt() {
        let ids: Vec<&str> = pack().iter().map(|p| p.id).collect();
        assert_eq!(ids, ["chatgpt", "firefox", "google-chrome"]);
        let own = [("chatgpt", "chatgpt.exe"), ("firefox", "firefox.exe"), ("google-chrome", "chrome.exe")];
        for (id, exe) in own {
            let p = pack().iter().find(|p| p.id == id).unwrap();
            assert_eq!(p.exes, [exe], "{id}: its program file only");
            assert!(picture(p, 16).is_some() && picture(p, 32).is_some(), "{id}");
            let upper = format!("C:\\Program Files\\Somewhere\\{}", exe.to_uppercase());
            assert_eq!(for_program(&upper).map(|q| q.id), Some(id), "{id} by its file name");
            for (other, other_exe) in own {
                if other != id {
                    assert_ne!(for_program(other_exe).map(|q| q.id), Some(id), "{id} never for {other}");
                }
            }
        }
        for stranger in ["msedge.exe", "chrome", "firefox.exe.lnk", "chatgpt.exe.bak", "Firefox", "ChatGPT", "notchrome.exe"] {
            assert!(for_program(stranger).is_none(), "{stranger}");
        }
        // ChatGPT's Windows app by its ID (its package name from tools/dev/icon-pack-store-names.txt);
        // a display name "ChatGPT" of another package never.
        let app = |id: &str| format!("{}{id}", crate::programs::APP_PREFIX);
        assert_eq!(for_program(&app("OpenAI.Codex_2p2nqsd0c76g0!App")).map(|p| p.id), Some("chatgpt"));
        assert!(for_program(&app("ChatGPT_2p2nqsd0c76g0!App")).is_none());
        assert!(for_program(&app("Someone.ChatGPT_1a2b3c4d5e6f7!App")).is_none());
    }
}
