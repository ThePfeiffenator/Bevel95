//! Hearts' own pictures: the program's icon and the card back it draws, both from the Reference
//! PCs' Windows 95 and 98 (their MSHEARTS.EXE are the same program; `art/assets/hearts`). The faces are
//! Solitaire's deck: the same CARDS.DLL in both Windows.

use crate::fb::{Framebuffer, Icon};
use crate::theme::Era;

use super::game::Card;

pub const WIDTH: i32 = crate::solitaire::art::WIDTH;
pub const HEIGHT: i32 = crate::solitaire::art::HEIGHT;

/// The back, 71 x 96 RGB, cut from the Reference PC's screen (no CARDS.DLL bitmap equals it); its
/// corners hold the table's green and are left out.
const BACK: &[u8; 71 * 96 * 3] = crate::art::exactly("hearts/back", crate::art::Look::Win98);
const CORNER: u32 = 0x007F00;

/// The program's icon: 16 (as Windows 98 drew it in the title bar) or 32 (ICON 1).
pub fn icon(_era: Era, size: i32) -> Icon {
    const SMALL: usize = 16 * 16 * 4;
    const ICONS: &[u8; SMALL + 32 * 32 * 4] = crate::art::exactly("hearts/icons", crate::art::Look::Win98);
    let (width, rgba) = if size == 32 { (32, &ICONS[SMALL..]) } else { (16, &ICONS[..SMALL]) };
    let pixels = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    Icon { width, height: width, pixels }
}

/// A face, as Solitaire draws it.
pub fn face(fb: &mut Framebuffer, x: i32, y: i32, era: Era, card: Card) {
    crate::solitaire::art::face(fb, x, y, era, card.face(), false);
}

/// Hearts' back.
pub fn back(fb: &mut Framebuffer, x: i32, y: i32) {
    for dy in 0..HEIGHT {
        for dx in 0..WIDTH {
            let i = ((dy * WIDTH + dx) * 3) as usize;
            let rgb = (u32::from(BACK[i]) << 16) | (u32::from(BACK[i + 1]) << 8) | u32::from(BACK[i + 2]);
            if rgb != CORNER {
                fb.set(x + dx, y + dy, 0xFF00_0000 | rgb);
            }
        }
    }
}
