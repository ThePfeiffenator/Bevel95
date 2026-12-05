//! Hearts: The Microsoft Hearts Network of Windows 95 and 98 (Windows 2000 had no Hearts), played
//! against three computer players. It builds on pull request 21 by its contributor (mattisking):
//! the saved settings and the score sheet's form come from there; the rules, the computer
//! players, the table and its timing, the dialogs and the pictures were done again from the
//! Reference PCs (decisions.md, "Hearts").

use crate::theme::Era;

pub mod ai;
pub mod art;
pub mod audio;
pub mod dialogs;
pub mod game;
pub mod help;
pub mod menu;
pub mod sheet;
pub mod state;
pub mod table;

/// The look Hearts shows itself in while the bar shows `era`: the 95 look under 95, else 98's
/// (frame, letters, menus, dialogs, Help). Windows 2000 had no Hearts, and the XP and 7 styles
/// give programs the 2000 look; Hearts is not listed there and can only be started by hand, so
/// it keeps the last Windows that had it ("each look stays pure"). Only Hearts asks this.
pub fn shown_era(era: Era) -> Era {
    match era {
        Era::Win95 => Era::Win95,
        Era::Win98 | Era::Win2000 => Era::Win98,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hearts_never_shows_the_2000_look() {
        assert_eq!(shown_era(Era::Win95), Era::Win95);
        assert_eq!(shown_era(Era::Win98), Era::Win98);
        assert_eq!(shown_era(Era::Win2000), Era::Win98);
    }
}
