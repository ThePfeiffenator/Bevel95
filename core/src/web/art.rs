//! The browser's pictures: Internet Explorer 4.01's (Windows 98) and 5.01's (Windows 2000) own
//! toolbar pictures, logo frames and small pictures, kept in bevel-art (`art/src/web.rs`, where
//! each one's source is named); this module chooses them. Windows 95 has none: the browser shows
//! the 98 look there for now (`BrowserWindow::era_for`).

use crate::art::{self, Look};
use crate::fb::Icon;
use crate::icons::ClassicIcon;
use crate::theme::Era;

const SHEET_98: art::Pic = art::pic("web/sheet", Look::Win98);
const SHEET_2000: art::Pic = art::pic("web/sheet", Look::Win2000);

const TABLE_98: &[(&str, usize, i32, i32)] = art::places("web/places", Look::Win98);
const TABLE_2000: &[(&str, usize, i32, i32)] = art::places("web/places", Look::Win2000);

/// The logo's side: 22x22, in the menu band's 38x22 box, 8 in.
pub const LOGO: i32 = 22;
pub const LOGO_X: i32 = 8;

/// Where each picture lies in a sheet: its name, first byte, width and height.
type Places = &'static [(&'static str, usize, i32, i32)];

fn sheet(era: Era) -> Option<(&'static [u8], Places)> {
    match era {
        Era::Win95 => None,
        Era::Win98 => Some((SHEET_98.bytes(), TABLE_98)),
        Era::Win2000 => Some((SHEET_2000.bytes(), TABLE_2000)),
    }
}

fn pixel(p: &[u8]) -> u32 {
    u32::from(p[3]) << 24 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])
}

/// The picture called `name` in `era`'s sheet (`None`: none of that name).
pub fn picture(era: Era, name: &str) -> Option<Icon> {
    let (sheet, table) = sheet(era)?;
    let &(_, at, w, h) = table.iter().find(|(n, ..)| *n == name)?;
    let bytes = sheet.get(at..at + (w * h * 4) as usize)?;
    Some(Icon { width: w, height: h, pixels: bytes.chunks(4).map(pixel).collect() })
}

/// The browser window's own title picture in `era` (the page with the "e"), which its title bar
/// and task button show, as the originals did (`<era>-truecolor-ie-open`); the 95 look takes
/// 98's, as the browser itself does.
pub fn title_picture(era: Era) -> Icon {
    let era = if era == Era::Win95 { Era::Win98 } else { era };
    picture(era, "title").unwrap_or_else(|| Icon { width: 16, height: 16, pixels: vec![0; 256] })
}

static W95_PROGRAM: ClassicIcon = ClassicIcon::art("internet/program-16", Look::Win95);
static W95_DESKTOP: ClassicIcon = ClassicIcon::art("internet/desktop", Look::Win95);
static W98_DESKTOP: ClassicIcon = ClassicIcon::art("internet/desktop", Look::Win98);
static W2K_DESKTOP: ClassicIcon = ClassicIcon::art("internet/desktop", Look::Win2000);

/// The PROGRAM's own small picture in `era` (brief 125), wherever the program is shown (the
/// Programs menu, Quick Search, Quick Launch): 98's and 2000's blue "e" (IEXPLORE.EXE's icon as
/// their Quick Launch band drew it), 95's "The Internet" globe (its own IEXPLORE.EXE's icon).
pub fn program_picture(era: Era) -> Icon {
    match era {
        Era::Win95 => W95_PROGRAM.icon(),
        _ => crate::quick_launch::picture(era, crate::quick_launch::Builtin::InternetExplorer)
            .unwrap_or_else(|| Icon { width: 16, height: 16, pixels: vec![0; 256] }),
    }
}

/// The program's own 32x32 picture in `era`, as the desktop showed it (98 and 2000: "Internet
/// Explorer"; 95: "The Internet").
pub fn program_picture_32(era: Era) -> Icon {
    match era {
        Era::Win95 => W95_DESKTOP.icon(),
        Era::Win98 => W98_DESKTOP.icon(),
        Era::Win2000 => W2K_DESKTOP.icon(),
    }
}

/// The program file's own icon (brief 124, 125): Internet Explorer's 4-bit pictures from Windows
/// 98's IEXPLORE.EXE (group 32528), 16x16 and 32x32; the build script takes pictures of 16
/// colors or fewer.
pub fn exe_icon() -> (Icon, Icon) {
    crate::colors16_art::internet_explorer_16()
}

/// How many different frames the logo turns through: 98's strip has 43; 2000's 41, its last
/// being its first again (measured on IE 5: frames 1 to 39, then 0, `private/probes/ie/survey.md`
/// part 7).
pub fn logo_frames(era: Era) -> usize {
    match era {
        Era::Win2000 => 40,
        _ => 43,
    }
}

/// The logo's frame `k` (0: at rest).
pub fn logo_frame(era: Era, k: usize) -> Option<Icon> {
    let (sheet, table) = sheet(era)?;
    let &(_, at, w, h) = table.iter().find(|(n, ..)| *n == "logo")?;
    let k = (k % logo_frames(era)) as i32;
    if (k + 1) * LOGO > h || w != LOGO {
        return None;
    }
    let start = at + (k * LOGO * w * 4) as usize;
    let bytes = sheet.get(start..start + (LOGO * LOGO * 4) as usize)?;
    Some(Icon { width: LOGO, height: LOGO, pixels: bytes.chunks(4).map(pixel).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_lies_inside_its_sheet() {
        for (sheet, table) in [(SHEET_98, TABLE_98), (SHEET_2000, TABLE_2000)] {
            for &(name, at, w, h) in table {
                assert!(at + (w * h * 4) as usize <= sheet.len(), "{name}");
            }
        }
        assert_eq!(picture(Era::Win98, "back_cold").map(|i| (i.width, i.height)), Some((22, 20)));
        assert_eq!(picture(Era::Win2000, "home_hot").map(|i| (i.width, i.height)), Some((16, 16)));
        assert!(picture(Era::Win95, "back_cold").is_none(), "95 has no browser of this kind");
        for era in [Era::Win98, Era::Win2000] {
            for k in 0..logo_frames(era) {
                assert!(logo_frame(era, k).is_some(), "{era:?} frame {k}");
            }
        }
    }

    #[test]
    fn the_program_is_shown_by_its_own_picture_not_the_page() {
        for era in [Era::Win95, Era::Win98, Era::Win2000] {
            let small = program_picture(era);
            let large = program_picture_32(era);
            assert_eq!((small.width, small.height, large.width, large.height), (16, 16, 32, 32), "{era:?}");
            assert!(small.pixels.iter().any(|p| p >> 24 != 0) && large.pixels.iter().any(|p| p >> 24 != 0), "{era:?}");
            assert_ne!(small.pixels, title_picture(era).pixels, "{era:?}: the page picture is the window's");
        }
        // 98 and 2000 draw their Quick Launch "e"; 95 its own globe.
        let ql = |era| crate::quick_launch::picture(era, crate::quick_launch::Builtin::InternetExplorer).unwrap().pixels;
        assert_eq!(program_picture(Era::Win98).pixels, ql(Era::Win98));
        assert_eq!(program_picture(Era::Win2000).pixels, ql(Era::Win2000));
        // In 16 colors each look's 32x32 has its file's own drawing.
        for era in [Era::Win98, Era::Win2000] {
            let own = crate::colors16_art::own(era, &program_picture_32(era)).expect("a 16-color drawing");
            assert_eq!((own.width, own.height), (32, 32));
        }
        // The program file's icon: 16 colors or fewer, both sizes.
        let (s, l) = exe_icon();
        for (icon, side) in [(s, 16), (l, 32)] {
            assert_eq!(icon.width, side);
            let mut colors: Vec<u32> = icon.pixels.iter().filter(|p| *p >> 24 != 0).map(|p| p & 0xFF_FFFF).collect();
            colors.sort_unstable();
            colors.dedup();
            assert!(colors.len() <= 16);
        }
    }

    #[test]
    fn the_logo_at_rest_is_the_folder_windows_throbber() {
        // The survey found the browser's resting logo and the folder window's throbber the same
        // picture, pixel for pixel; frame 0 sits 8 into that 38x22 box.
        for era in [Era::Win98, Era::Win2000] {
            let box_ = crate::folder::explorer_art::picture(era, "throbber").unwrap();
            let f = logo_frame(era, 0).unwrap();
            let mut differ = 0;
            for y in 0..LOGO {
                for x in 0..LOGO {
                    let a = box_.pixels[(y * box_.width + x + LOGO_X) as usize] & 0xFF_FFFF;
                    let b = f.pixels[(y * LOGO + x) as usize] & 0xFF_FFFF;
                    differ += i32::from(a != b);
                }
            }
            assert_eq!(differ, 0, "{era:?}");
        }
    }
}
