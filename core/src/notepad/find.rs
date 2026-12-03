//! Notepad's Find window: Windows 98's common Find dialog (COMMDLG's template 1540: dialog units of
//! MS Sans Serif 8, x * 3 / 2 and y * 13 / 8 pixels, the client at (3, 22)) as Notepad opened it:
//! "Match whole word only" and Help hidden. It stays open; Find Next is grey while "Find what" is
//! empty (`dlg-find-2`). The search itself is the window's (`NotepadWindow::find_next`).

use crate::edit::Edit;
use crate::fb::{Framebuffer, Rect};
use crate::kit::{self, Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, ButtonLook, Frame, TitleButton};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Field,
    MatchCase,
    Up,
    Down,
    FindNext,
    Cancel,
    Help,
    Close,
}

/// What to look for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Search {
    pub what: String,
    pub match_case: bool,
    pub down: bool,
}

fn px(x: i32, y: i32, w: i32, h: i32) -> Rect {
    let (x0, y0) = ((x * 3 + 1) / 2, (y * 13 + 4) / 8);
    let (x1, y1) = (((x + w) * 3 + 1) / 2, ((y + h) * 13 + 4) / 8);
    Rect::new(window::FRAME + x0, window::CLIENT_Y + y0, x1 - x0, y1 - y0)
}

const FIND_WHAT: (i32, i32, i32, i32) = (4, 8, 42, 8);
const FIELD: (i32, i32, i32, i32) = (47, 7, 128, 12);
const MATCH_CASE: (i32, i32, i32, i32) = (4, 42, 64, 12);
const GROUP: (i32, i32, i32, i32) = (107, 26, 68, 28);
const UP: (i32, i32, i32, i32) = (111, 38, 25, 12);
const DOWN: (i32, i32, i32, i32) = (138, 38, 35, 12);
const FIND_NEXT: (i32, i32, i32, i32) = (182, 5, 50, 14);
const CANCEL: (i32, i32, i32, i32) = (182, 23, 50, 14);

fn r(t: (i32, i32, i32, i32)) -> Rect {
    px(t.0, t.1, t.2, t.3)
}

pub struct FindDialog {
    pub era: Era,
    pub field: Edit,
    pub match_case: bool,
    pub down: bool,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
    caret_on: bool,
    copy: Option<String>,
}

impl FindDialog {
    /// Opened with the last search (98 kept it), its text selected.
    pub fn new(era: Era, last: &Search) -> FindDialog {
        let mut field = Edit::new(&last.what).with_rule(Some(crate::edit::HELP_QUERY_LIMIT), crate::edit::Allow::Any);
        field.select_all();
        FindDialog {
            era,
            field,
            match_case: last.match_case,
            down: last.down || last.what.is_empty(),
            focus: Part::Field,
            pressed: None,
            active: true,
            keys: era.always_shows_keys(),
            caret_on: true,
            copy: None,
        }
    }

    pub fn search(&self) -> Search {
        Search { what: self.field.text.clone(), match_case: self.match_case, down: self.down }
    }

    #[allow(clippy::too_many_arguments)] // a painter's inputs: a struct would only rename them
    fn radio(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, part: Part, at: Rect, label: &str, on: bool) {
        let col = &theme.colors;
        let (x, y) = (at.x, at.y + (at.h - 12) / 2);
        let rows: &[&str] = if crate::dialog::luna_option(fb, col, x, y, on, false, true) {
            &[]
        } else if on {
            crate::dialog::OPTION_ON
        } else {
            crate::dialog::OPTION_OFF
        };
        crate::dialog::art(fb, rows, x, y, |b| match b {
            b'g' => Some(col.shadow),
            b'#' => Some(col.dark_shadow),
            b'W' => Some(if self.pressed != Some(part) { col.highlight } else { col.face }),
            b'l' => Some(col.light),
            _ => None,
        });
        if on {
            fb.fill(Rect::new(x + 4, y + 5, 4, 2), col.text);
            fb.fill(Rect::new(x + 5, y + 4, 2, 4), col.text);
        }
        let font = fonts.regular;
        let ty = at.y + (at.h - font.height) / 2;
        let tx = crate::dialog::luna_label_x(col, at.x, true, at.x + 17);
        font.draw_label(fb, (tx, ty), label, i32::MAX, col.text, self.keys);
        if self.focus == part && self.active {
            dotted(fb, Rect::new(tx - 2, ty - 1, font.measure_label(label) + 4, font.height + 2), col.text);
        }
    }
}

fn dotted(fb: &mut Framebuffer, r: Rect, color: u32) {
    for x in r.x..r.right() {
        for y in [r.y, r.bottom() - 1] {
            if (x + y) % 2 == 0 {
                fb.set(x, y, color);
            }
        }
    }
    for y in r.y..r.bottom() {
        for x in [r.x, r.right() - 1] {
            if (x + y) % 2 == 0 {
                fb.set(x, y, color);
            }
        }
    }
}

impl Form for FindDialog {
    type Part = Part;

    fn title(&self) -> &str {
        "Find"
    }

    fn size(&self) -> (i32, i32) {
        let r = px(0, 0, 236, 62);
        (r.w + 2 * window::FRAME, r.h + window::CLIENT_Y + window::FRAME)
    }

    fn layout(&mut self, _: &Fonts) {}

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let col = &theme.colors;
        let w = self.size().0;
        let buttons = [
            ButtonLook { button: TitleButton::Help, rect: window::title_button_rect(w, TitleButton::Help), pressed: self.pressed == Some(Part::Help), enabled: true },
            ButtonLook { button: TitleButton::Close, rect: window::title_button_rect(w, TitleButton::Close), pressed: self.pressed == Some(Part::Close), enabled: true },
        ];
        window::paint_frame(fb, theme, fonts, &Frame { era: self.era, title: "Find", active: self.active, icon: None, buttons: &buttons });
        let font = fonts.regular;
        let l = r(FIND_WHAT);
        font.draw_label(fb, (l.x, l.y - 2), "Fi&nd what:", i32::MAX, col.text, self.keys);
        let f = r(FIELD);
        fb.frame(f, col.shadow, col.highlight);
        fb.frame(f.inset(1, 1, 1, 1), col.dark_shadow, col.light);
        fb.fill(f.inset(2, 2, 2, 2), 0xFFFF_FFFF);
        let focused = self.focus == Part::Field && self.active;
        crate::edit::paint_line(fb, font, &self.field, f.x + 3, f.y + 3, f.w - 5, focused, self.caret_on, col);
        let m = r(MATCH_CASE);
        crate::properties::check_box(fb, col, m.x, m.y + (m.h - 13) / 2, self.match_case, false, true);
        let ty = m.y + (m.h - font.height) / 2;
        let tx = crate::dialog::luna_label_x(col, m.x, false, m.x + 16);
        font.draw_label(fb, (tx, ty), "Match &case", i32::MAX, col.text, self.keys);
        if self.focus == Part::MatchCase && self.active {
            dotted(fb, Rect::new(tx - 2, ty - 1, font.measure_label("Match &case") + 4, font.height + 2), col.text);
        }
        crate::properties::group_box(fb, col, font, r(GROUP), "Direction", self.keys);
        self.radio(fb, theme, fonts, Part::Up, r(UP), "&Up", !self.down);
        self.radio(fb, theme, fonts, Part::Down, r(DOWN), "&Down", self.down);
        let can = !self.field.is_empty();
        let default = if self.focus == Part::Cancel { Part::Cancel } else { Part::FindNext };
        crate::dialog::push_button(fb, theme, font, r(FIND_NEXT), "&Find Next", default == Part::FindNext && can, self.pressed == Some(Part::FindNext), self.focus == Part::FindNext && self.active, can, self.keys);
        crate::dialog::push_button(fb, theme, font, r(CANCEL), "Cancel", default == Part::Cancel, self.pressed == Some(Part::Cancel), self.focus == Part::Cancel && self.active, true, self.keys);
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let w = self.size().0;
        Some(match part {
            Part::Field => r(FIELD),
            Part::MatchCase => r(MATCH_CASE),
            Part::Up => r(UP),
            Part::Down => r(DOWN),
            Part::FindNext => r(FIND_NEXT),
            Part::Cancel => r(CANCEL),
            Part::Help => window::title_button_rect(w, TitleButton::Help),
            Part::Close => window::title_button_rect(w, TitleButton::Close),
        })
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::Field, Part::MatchCase, Part::Up, Part::Down, Part::FindNext, Part::Cancel, Part::Help, Part::Close]
            .into_iter()
            .find(|&p| self.rect(p).is_some_and(|q| q.contains(x, y)))
    }

    fn enabled(&self, part: Part) -> bool {
        part != Part::FindNext || !self.field.is_empty()
    }

    fn focus(&self) -> Part {
        self.focus
    }

    fn set_focus(&mut self, part: Part) {
        if matches!(part, Part::Help | Part::Close) || !self.enabled(part) {
            return;
        }
        if part == Part::Field && self.focus != Part::Field {
            self.field.select_all();
        }
        self.focus = part;
    }

    fn tab_stops(&self) -> Vec<Part> {
        let mut v = vec![Part::Field, Part::MatchCase, if self.down { Part::Down } else { Part::Up }];
        if self.enabled(Part::FindNext) {
            v.push(Part::FindNext);
        }
        v.push(Part::Cancel);
        v
    }

    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn show_keys(&mut self) {
        self.keys = true;
    }

    fn enter(&self) -> Part {
        if self.focus == Part::Cancel { Part::Cancel } else { Part::FindNext }
    }

    fn escape(&self) -> Part {
        Part::Cancel
    }

    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        match self.focus {
            Part::Field => {
                let done = kit::field_key::<Part>(&mut self.field, key, mods, &mut self.copy)?;
                Some(done.effects)
            }
            Part::Up | Part::Down if matches!(key, Key::Up | Key::Down | Key::Left | Key::Right) => {
                self.down = !self.down;
                self.focus = if self.down { Part::Down } else { Part::Up };
                Some(Vec::new())
            }
            _ => None,
        }
    }

    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if self.focus == Part::Field {
            if !ch.is_control() {
                self.field.type_char(ch);
            }
            return Vec::new();
        }
        self.access(ch)
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match ch.to_ascii_lowercase() {
            'n' => self.set_focus(Part::Field),
            'c' => {
                self.match_case = !self.match_case;
                self.focus = Part::MatchCase;
            }
            'u' => {
                self.down = false;
                self.focus = Part::Up;
            }
            'd' => {
                self.down = true;
                self.focus = Part::Down;
            }
            'f' => return kit::activate(self, Part::FindNext),
            _ => {}
        }
        Vec::new()
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::MatchCase => {
                self.match_case = !self.match_case;
                Vec::new()
            }
            Part::FindNext | Part::Cancel => kit::activate(self, self.focus),
            _ => Vec::new(),
        }
    }

    fn press(&mut self, part: Option<Part>, x: i32, _: i32) -> Press<Part> {
        let Some(part) = part else { return Press::Nothing };
        match part {
            Part::Field => {
                let font = crate::text::ms_sans_serif();
                let f = r(FIELD);
                let at = self.field.index_at(&|_, c| font.glyph(c).advance, x - f.x - 3);
                self.field.press(at, false);
                self.focus = Part::Field;
                Press::Done
            }
            Part::MatchCase => {
                self.match_case = !self.match_case;
                self.focus = Part::MatchCase;
                Press::Done
            }
            Part::Up | Part::Down => {
                self.down = part == Part::Down;
                self.focus = part;
                Press::Done
            }
            Part::FindNext if !self.enabled(part) => Press::Done,
            _ => {
                self.set_focus(part);
                Press::Hold(part)
            }
        }
    }

    fn paste(&mut self, text: &str) {
        if self.focus == Part::Field {
            self.field.paste(text);
        }
    }

    fn take_copy(&mut self) -> Option<String> {
        self.copy.take()
    }

    fn has_caret(&self) -> bool {
        self.focus == Part::Field && self.active
    }

    fn blink(&mut self, on: bool) {
        self.caret_on = on;
    }

    fn field_menu(&self, clipboard_has_text: bool) -> Option<crate::paint::Menu> {
        (self.focus == Part::Field).then(|| self.field.menu(clipboard_has_text))
    }

    fn field_menu_chosen(&mut self, index: usize) -> Vec<Effect<Part>> {
        kit::field_menu_chosen::<Part>(&mut self.field, index, &mut self.copy).effects
    }

    fn pointer(&self, x: i32, y: i32) -> kit::Pointer {
        if r(FIELD).contains(x, y) { kit::Pointer::Text } else { kit::Pointer::Arrow }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_next_is_grey_until_something_is_typed() {
        let mut d = FindDialog::new(Era::Win98, &Search::default());
        assert!(!d.enabled(Part::FindNext) && d.down);
        d.typed('z');
        assert!(d.enabled(Part::FindNext));
        d.access('c');
        d.access('u');
        assert_eq!(d.search(), Search { what: "z".into(), match_case: true, down: false });
        assert_eq!(d.size(), (360, 126));
    }
}
