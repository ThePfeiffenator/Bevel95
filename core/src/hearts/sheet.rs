//! The score sheet (dialog 502, 238 x 112 dialog units): the four names in bold over the running
//! totals, one row per hand, the leaders in blue; its title the person's place ("Score Sheet --
//! First Place") or, at the end, "Game Over" / "Game Over -- You Win". Shown by Score... and after
//! every hand. Measured on the Windows 98 Reference PC (`win98-truecolor-hearts-hand-end`,
//! `-score-start`); the crossing out of earlier totals and the row pitch come from the pull
//! request this program builds on (seen there on another copy of the game: PROVISIONAL).

use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, ButtonLook, Frame, TitleButton};

use super::game::{self, PLAYERS};

pub const SIZE: (i32, i32) = (363, 207);
/// Where the Reference PC opened it over the game's window.
pub const ORIGIN: (i32, i32) = (88, 142);
const OK: Rect = Rect { x: 288, y: 45, w: 60, h: 23 };
/// The middle of each column, the names' and the first row's letter cells.
const COLUMNS: [i32; PLAYERS] = [42, 112, 182, 252];
const NAMES_Y: i32 = 26;
const ROWS_Y: i32 = 39;
const ROW_PITCH: i32 = 13;
/// How many hands' rows the sheet has room for above its bottom frame (12). After more hands the
/// newest rows are shown, the current totals always last (the review of 2026-12-05, F2; as the
/// pull request's sheet did). What the original did after a dozen hands could not be reached on
/// the Reference PC (its emulated mouse stopped answering in the long game): PROVISIONAL.
pub const ROWS_SHOWN: usize = ((SIZE.1 - window::FRAME - ROWS_Y - ROW_PITCH) / ROW_PITCH + 1) as usize;
const LEADER: u32 = 0xFF00_00FF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ok,
    Close,
}

pub struct ScoreSheet {
    pub era: Era,
    pub names: [String; PLAYERS],
    pub rows: Vec<[i32; PLAYERS]>,
    pub game_over: bool,
    title: String,
    pressed: Option<Part>,
    active: bool,
}

impl ScoreSheet {
    pub fn new(era: Era, names: [String; PLAYERS], rows: Vec<[i32; PLAYERS]>, game_over: bool) -> ScoreSheet {
        let title = match rows.last() {
            None => "Score Sheet".to_string(),
            Some(&last) if game_over => {
                // A tie for the lowest total counts as the person's win (and a shared first place
                // as first place below): what the original did on a tie was not seen (PROVISIONAL).
                if game::place(last, 0) == 0 {
                    "Game Over -- You Win".into()
                } else {
                    "Game Over".into()
                }
            }
            Some(&last) => {
                let place = ["First Place", "Second Place", "Third Place", "Last Place"][game::place(last, 0)];
                format!("Score Sheet -- {place}")
            }
        };
        ScoreSheet { era, names, rows, game_over, title, pressed: None, active: true }
    }
}

impl Form for ScoreSheet {
    type Part = Part;

    fn title(&self) -> &str {
        &self.title
    }
    fn size(&self) -> (i32, i32) {
        SIZE
    }
    fn layout(&mut self, _: &Fonts) {}

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let close = ButtonLook {
            button: TitleButton::Close,
            rect: window::title_button_rect(SIZE.0, TitleButton::Close),
            pressed: self.pressed == Some(Part::Close),
            enabled: true,
        };
        window::paint_frame(
            fb,
            theme,
            fonts,
            &Frame { era: self.era, title: &self.title, active: self.active, icon: None, buttons: &[close] },
        );
        let last = self.rows.last().copied().unwrap_or([0; PLAYERS]);
        let best = last.iter().copied().min().unwrap_or(0);
        let leader = |seat: usize| !self.rows.is_empty() && last[seat] == best;
        let leader_color = if theme.depth.reduced() { crate::colors16::convert(self.era, LEADER) } else { LEADER };
        // A long name stays centred over its column, overlapping its neighbours, and is cut only at
        // the sheet's frame (15 W's on the 98 Reference PC: `win98-truecolor-hearts-longnames-score-at44`).
        let client = Rect { x: window::FRAME, y: 0, w: SIZE.0 - 2 * window::FRAME, h: SIZE.1 - window::FRAME };
        for (seat, name) in self.names.iter().enumerate() {
            let ink = if leader(seat) { leader_color } else { c.text };
            let w = fonts.bold.measure(name);
            super::table::draw_clipped(fb, fonts.bold, (COLUMNS[seat] - w / 2, NAMES_Y), name, ink, client);
            let shown = &self.rows[self.rows.len().saturating_sub(ROWS_SHOWN)..];
            let current = shown.len().saturating_sub(1);
            for (row, totals) in shown.iter().enumerate() {
                let text = totals[seat].to_string();
                let w = fonts.bold.measure(&text);
                let (x, y) = (COLUMNS[seat] - w / 2, ROWS_Y + ROW_PITCH * row as i32);
                fonts.bold.draw(fb, x, y, &text, ink);
                if row != current {
                    fb.hline(x, y + 7, w, ink);
                }
            }
        }
        crate::dialog::push_button(
            fb,
            theme,
            fonts.regular,
            OK,
            "OK",
            true,
            self.pressed == Some(Part::Ok),
            false,
            true,
            true,
        );
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::Ok, Part::Close].into_iter().find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        Some(match part {
            Part::Ok => OK,
            Part::Close => window::title_button_rect(SIZE.0, TitleButton::Close),
        })
    }
    fn enabled(&self, _: Part) -> bool {
        true
    }
    fn focus(&self) -> Part {
        Part::Ok
    }
    fn set_focus(&mut self, _: Part) {}
    fn tab_stops(&self) -> Vec<Part> {
        vec![Part::Ok]
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn set_active(&mut self, active: bool) {
        self.active = active;
    }
    fn show_keys(&mut self) {}
    fn enter(&self) -> Part {
        Part::Ok
    }
    fn escape(&self) -> Part {
        Part::Ok
    }
    fn key(&mut self, _: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        None
    }
    fn access(&mut self, _: char) -> Vec<Effect<Part>> {
        Vec::new()
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        vec![Effect::Activate(Part::Ok)]
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        part.map_or(Press::Nothing, Press::Hold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_tells_the_persons_place() {
        let names = ["Player".to_string(), "Pauline".into(), "Michele".into(), "Ben".into()];
        assert_eq!(ScoreSheet::new(Era::Win98, names.clone(), vec![], false).title(), "Score Sheet");
        assert_eq!(
            ScoreSheet::new(Era::Win98, names.clone(), vec![[2, 7, 4, 13]], false).title(),
            "Score Sheet -- First Place"
        );
        assert_eq!(
            ScoreSheet::new(Era::Win98, names.clone(), vec![[20, 7, 4, 13]], false).title(),
            "Score Sheet -- Last Place"
        );
        assert_eq!(
            ScoreSheet::new(Era::Win98, names.clone(), vec![[50, 100, 60, 70]], true).title(),
            "Game Over -- You Win"
        );
        assert_eq!(ScoreSheet::new(Era::Win98, names, vec![[101, 30, 60, 70]], true).title(), "Game Over");
    }

    fn painted(names: [String; PLAYERS], rows: Vec<[i32; PLAYERS]>) -> Framebuffer {
        let regular = crate::text::stored("MS Sans Serif", 11, false).unwrap();
        let bold = crate::text::stored("MS Sans Serif", 11, true).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let theme = crate::theme::theme_in(Era::Win98, crate::theme::Depth::TrueColor);
        let mut fb = Framebuffer::new(SIZE.0, SIZE.1, 0);
        ScoreSheet::new(Era::Win98, names, rows, false).paint(&mut fb, theme, &fonts);
        fb
    }

    /// F2 of the review of 2026-12-05: in a long game the current totals stay on the sheet, above
    /// its bottom frame; a short game's sheet is drawn as before.
    #[test]
    fn the_current_totals_always_show() {
        assert_eq!(ROWS_SHOWN, 12);
        let names = || ["Player".to_string(), "Pauline".into(), "Michele".into(), "Ben".into()];
        let rows: Vec<[i32; PLAYERS]> = (1..=20).map(|n| [n, 2 * n, 3 * n, 4 * n]).collect();
        let long = painted(names(), rows.clone());
        let newest = painted(names(), rows[20 - ROWS_SHOWN..].to_vec());
        assert!(long.pixels == newest.pixels, "the newest twelve rows, the current totals last");
        let bottom = ROWS_Y + ROW_PITCH * (ROWS_SHOWN as i32 - 1) + ROW_PITCH;
        assert!(bottom <= SIZE.1 - window::FRAME);
        let frame = painted(names(), vec![]);
        for y in SIZE.1 - window::FRAME..SIZE.1 {
            for x in 0..SIZE.0 {
                assert_eq!(long.get(x, y), frame.get(x, y), "the bottom frame at ({x}, {y})");
            }
        }
    }

    /// F3 of the review of 2026-12-05: long names overlap over their columns as on the Reference
    /// PC, but never paint over the sheet's frame.
    #[test]
    fn long_names_stop_at_the_sheets_frame() {
        let long = || "WWWWWWWWWWWWWWW".to_string();
        let names = painted([long(), long(), long(), long()], vec![[1, 2, 3, 4]]);
        let empty = painted(["".into(), "".into(), "".into(), "".into()], vec![[1, 2, 3, 4]]);
        for y in NAMES_Y..NAMES_Y + 13 {
            for x in (0..window::FRAME).chain(SIZE.0 - window::FRAME..SIZE.0) {
                assert_eq!(names.get(x, y), empty.get(x, y), "the frame at ({x}, {y})");
            }
        }
        assert!((window::FRAME..window::FRAME + 3).any(|x| names.get(x, NAMES_Y + 5) != empty.get(x, NAMES_Y + 5)));
    }
}
