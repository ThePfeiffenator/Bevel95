//! The browser's pictures: Internet Explorer 4.01's (Windows 98) and 5.01's (Windows 2000) own
//! toolbar pictures, logo frames and small pictures, kept in bevel-art (`art/src/web.rs`, where
//! each one's source is named); this module chooses them. Windows 95 has none: the browser shows
//! the 98 look there for now (`BrowserWindow::era_for`).

use crate::art::{self, Look};
use crate::fb::Icon;
use crate::theme::Era;

const SHEET_98: &[u8] = art::bytes("web/sheet", Look::Win98);
const SHEET_2000: &[u8] = art::bytes("web/sheet", Look::Win2000);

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
        Era::Win98 => Some((SHEET_98, TABLE_98)),
        Era::Win2000 => Some((SHEET_2000, TABLE_2000)),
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

/// The browser's own small picture in `era` (its window's title picture), for the Programs menu
/// and Quick Search (brief 124); the 95 look takes 98's, as the browser itself does.
pub fn title_picture(era: Era) -> Icon {
    let era = if era == Era::Win95 { Era::Win98 } else { era };
    picture(era, "title").unwrap_or_else(|| Icon { width: 16, height: 16, pixels: vec![0; 256] })
}

/// The program file's own icon (brief 124): Internet Explorer's 4-bit picture from Windows 98's
/// IEXPLORE.EXE (group 32528, 16x16; the one its Quick Launch band showed in 16 colors), the
/// only 16-color one the owner's files give (no 32x32 16-color picture: the 16 stands for it).
pub fn exe_icon() -> Icon {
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
