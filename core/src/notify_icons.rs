//! The Notification Icons window (Bevel95's own; GitHub issue 13): which icons of other programs
//! show in the notification area. Bevel95 Settings > Taskbar > Notification area > Icons... opens
//! it in the 95, 98 and 2000 looks and under the 7 style (whose box's "Customize..." line opens it
//! too); under the XP style Taskbar Properties' Customize... opens XP's own Customize
//! Notifications instead (`xp_notify`).
//!
//! The originals: Windows 95, 98 and 2000 had no hiding at all, so the notification area itself
//! stays exactly as theirs, and the choice lives here, where Bevel95's own settings live (the
//! owner, 2026-12-03). One row per icon: its tick box, its picture, its program's name as Windows
//! gives it (the file's description). Ticked, the icon shows; unticked, it is not drawn and takes no
//! room (under 7: it goes into the box the arrow opens; ticked, it stays on the bar). Icons whose
//! program is not running now are listed from the remembered list (`tray_choice`), so they can be
//! shown again. Drawn with the look's parts, as Windows' list views with check boxes (the Programs
//! page's rows: `tree::paint_row` at the outermost level, which has no lines). The layout is
//! Bevel95's own (PROVISIONAL), on the Desktop Icons window's rules.

use crate::dialog::{self, TitleButtons};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::programs::Tick;
use crate::scroll::ScrollBar;
use crate::text::Fonts;
use crate::theme::{Era, Theme, rgb};
use crate::tree::{self, TreeRow, TreeStyle, Zone};
use crate::window::{self, TitleButton};

pub const TITLE: &str = "Notification Icons";

const WIDTH: i32 = 300;
const MARGIN: i32 = 11;
/// The two lines over the list, the first one's top.
const TEXT_Y: i32 = 34;
const LINE_H: i32 = 13;
/// The list: a sunken white box of `VISIBLE` rows.
const LIST: Rect = Rect::new(MARGIN, 66, WIDTH - 2 * MARGIN, 4 + VISIBLE as i32 * tree::ROW_H);
const VISIBLE: usize = 10;
const BUTTON_W: i32 = 75;
const BUTTON_H: i32 = 23;
const BUTTON_GAP: i32 = 6;

/// The words over the list in the classic looks, and under the 7 style.
const CLASSIC_TEXT: [&str; 2] = ["Ticked icons show in the notification area. An", "unticked icon is not drawn; its program keeps running."];
const SEVEN_TEXT: [&str; 2] = ["Ticked icons show on the taskbar. The others are", "in the box that the arrow beside the icons opens."];
const EMPTY: &str = "No other program shows an icon now.";
/// The list is empty, but icons are there whose program Windows will not name (they cannot be
/// chosen and always show).
const UNNAMED: [&str; 2] = ["The icons there now cannot be chosen: Windows", "does not say which program shows them."];
const NOT_RUNNING: &str = " (not running)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleClose,
    /// The list (one stop for the keyboard) and a row of it (its index in `rows`).
    List,
    Row(usize),
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    ScrollThumb,
    Ok,
    Cancel,
    Apply,
}

/// One icon of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub picture: Option<Icon>,
    /// Its program's name as Windows gives it.
    pub name: String,
    /// Its program runs now (else it is listed from the remembered list).
    pub running: bool,
}

/// The window.
pub struct NotifyIconsWindow {
    pub era: Era,
    /// Under the 7 style: the words say "on the taskbar" and "the box".
    pub seven: bool,
    pub rows: Vec<Row>,
    /// What each row's box shows now (ticked: the icon shows).
    pub ticked: Vec<bool>,
    /// What was last applied (Apply is grayed while the boxes show it).
    pub applied: Vec<bool>,
    /// Icons there now that are not listed: Windows did not say whose they are (they always show).
    pub unlisted: usize,
    sel: usize,
    top: usize,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
    screen: (i32, i32),
}

impl NotifyIconsWindow {
    /// The window for `rows`, each with whether its box is ticked now.
    pub fn new(era: Era, seven: bool, rows: Vec<(Row, bool)>, by_keyboard: bool) -> NotifyIconsWindow {
        let ticked: Vec<bool> = rows.iter().map(|&(_, on)| on).collect();
        let rows: Vec<Row> = rows.into_iter().map(|(r, _)| r).collect();
        let focus = if rows.is_empty() { Part::Ok } else { Part::List };
        NotifyIconsWindow {
            era,
            seven,
            applied: ticked.clone(),
            ticked,
            unlisted: 0,
            rows,
            sel: 0,
            top: 0,
            focus,
            pressed: None,
            active: true,
            keys: era.always_shows_keys() || by_keyboard,
            screen: (0, 0),
        }
    }

    /// Row `i`'s label: the program's name, and that it is not running when it is not.
    pub fn label(&self, i: usize) -> String {
        self.rows.get(i).map_or_else(String::new, |r| if r.running { r.name.clone() } else { format!("{}{NOT_RUNNING}", r.name) })
    }

    /// What an empty list says: that no other program shows an icon, unless icons are there that
    /// cannot be listed.
    pub fn empty_text(&self) -> &'static [&'static str] {
        if self.unlisted > 0 { &UNNAMED } else { std::slice::from_ref(&EMPTY) }
    }

    fn text(&self) -> [&'static str; 2] {
        if self.seven { SEVEN_TEXT } else { CLASSIC_TEXT }
    }

    fn inside() -> Rect {
        LIST.inset(2, 2, 2, 2)
    }

    fn scroll(&self) -> Option<ScrollBar> {
        let inside = Self::inside();
        (self.rows.len() > VISIBLE).then(|| ScrollBar { bar: Rect::new(inside.right() - 16, inside.y, 16, inside.h), total: self.rows.len(), page: VISIBLE })
    }

    fn rows_width(&self) -> i32 {
        Self::inside().w - if self.scroll().is_some() { 16 } else { 0 }
    }

    fn buttons_y(&self) -> i32 {
        LIST.bottom() + 11
    }

    /// The rows whose box changed since the last Apply, each with its box now.
    pub fn changes(&self) -> Vec<(usize, bool)> {
        (0..self.rows.len()).filter(|&i| self.ticked[i] != self.applied[i]).map(|i| (i, self.ticked[i])).collect()
    }

    /// Apply (or OK) took the boxes.
    pub fn applied_now(&mut self) {
        self.applied = self.ticked.clone();
    }

    /// The selected row (where the keyboard is in the list).
    pub fn selected(&self) -> usize {
        self.sel
    }

    fn flip(&mut self, i: usize) {
        if let Some(t) = self.ticked.get_mut(i) {
            *t = !*t;
        }
    }

    fn select(&mut self, i: usize) {
        if self.rows.is_empty() {
            return;
        }
        self.sel = i.min(self.rows.len() - 1);
        if self.sel < self.top {
            self.top = self.sel;
        } else if self.sel >= self.top + VISIBLE {
            self.top = self.sel + 1 - VISIBLE;
        }
    }

    fn scroll_to(&mut self, top: usize) {
        self.top = top.min(self.rows.len().saturating_sub(VISIBLE));
    }

    fn row_rect(&self, i: usize) -> Option<Rect> {
        let inside = Self::inside();
        (i >= self.top && i < self.top + VISIBLE && i < self.rows.len())
            .then(|| Rect::new(inside.x, inside.y + (i - self.top) as i32 * tree::ROW_H, self.rows_width(), tree::ROW_H))
    }
}

impl Form for NotifyIconsWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.buttons_y() + BUTTON_H + 10)
    }
    fn layout(&mut self, _fonts: &Fonts) {}
    fn set_screen(&mut self, x: i32, y: i32) {
        self.screen = (x, y);
    }

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let held = |p: Part| self.pressed == Some(p);
        let buttons = TitleButtons { help: None, close: self.rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))) };
        dialog::window_frame(fb, theme, fonts, self.era, TITLE, &buttons);
        for (k, line) in self.text().iter().enumerate() {
            font.draw(fb, MARGIN, TEXT_Y + LINE_H * k as i32, line, c.text);
        }
        fb.frame(LIST, c.shadow, c.highlight);
        fb.frame(LIST.inset(1, 1, 1, 1), c.dark_shadow, c.light);
        let inside = Self::inside();
        let w = self.rows_width();
        let mut rows = Framebuffer::new(w, inside.h, rgb(0xFFFFFF));
        if self.rows.is_empty() {
            for (k, line) in self.empty_text().iter().enumerate() {
                font.draw(&mut rows, 4, 2 + LINE_H * k as i32, line, c.shadow);
            }
        }
        let focused = self.focus == Part::List && self.active;
        let style = TreeStyle::of(self.era);
        let screen = (self.screen.0 + inside.x, self.screen.1 + inside.y);
        for i in self.top..(self.top + VISIBLE).min(self.rows.len()) {
            let label = self.label(i);
            let row = TreeRow {
                depth: 0,
                open: None,
                last: vec![true],
                tick: Some(if self.ticked[i] { Tick::On } else { Tick::Off }),
                icon: self.rows[i].picture.as_ref(),
                label: &label,
                selected: focused && i == self.sel,
                focused: focused && self.keys,
            };
            tree::paint_row(&mut rows, theme, font, style, &row, (i - self.top) as i32 * tree::ROW_H, w, screen);
        }
        fb.blit(&rows, inside.x, inside.y);
        if let Some(scroll) = self.scroll() {
            scroll.paint(fb, c, self.top, held(Part::ScrollUp), held(Part::ScrollDown));
        }
        let default = if matches!(self.focus, Part::Ok | Part::Cancel | Part::Apply) { self.focus } else { Part::Ok };
        for (part, label) in [(Part::Ok, "OK"), (Part::Cancel, "Cancel"), (Part::Apply, "&Apply")] {
            let Some(r) = self.rect(part) else { continue };
            let focused = self.focus == part && self.keys && self.active;
            dialog::push_button(fb, theme, font, r, label, part == default, held(part), focused, self.enabled(part), self.keys);
        }
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let right = WIDTH - MARGIN;
        let y = self.buttons_y();
        let scroll = self.scroll().map(|s| s.rects(self.top));
        Some(match part {
            Part::TitleClose => window::title_button_rect(WIDTH, TitleButton::Close),
            Part::Apply => Rect::new(right - BUTTON_W, y, BUTTON_W, BUTTON_H),
            Part::Cancel => Rect::new(right - 2 * BUTTON_W - BUTTON_GAP, y, BUTTON_W, BUTTON_H),
            Part::Ok => Rect::new(right - 3 * BUTTON_W - 2 * BUTTON_GAP, y, BUTTON_W, BUTTON_H),
            Part::List => LIST,
            Part::Row(i) => return self.row_rect(i),
            Part::ScrollUp => scroll?.up,
            Part::ScrollDown => scroll?.down,
            Part::ScrollPageUp => scroll?.page_up,
            Part::ScrollPageDown => scroll?.page_down,
            Part::ScrollThumb => scroll?.thumb,
        })
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::TitleClose, Part::Ok, Part::Cancel, Part::Apply, Part::ScrollUp, Part::ScrollDown, Part::ScrollThumb, Part::ScrollPageUp, Part::ScrollPageDown]
            .into_iter()
            .chain((self.top..(self.top + VISIBLE).min(self.rows.len())).map(Part::Row))
            .chain([Part::List])
            .find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Apply => self.ticked != self.applied,
            Part::List | Part::Row(_) => !self.rows.is_empty(),
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        match part {
            Part::TitleClose | Part::ScrollUp | Part::ScrollDown | Part::ScrollPageUp | Part::ScrollPageDown | Part::ScrollThumb => {}
            Part::Row(i) => {
                self.focus = Part::List;
                self.select(i);
            }
            p => self.focus = p,
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        let mut stops = Vec::new();
        if !self.rows.is_empty() {
            stops.push(Part::List);
        }
        stops.extend([Part::Ok, Part::Cancel]);
        if self.enabled(Part::Apply) {
            stops.push(Part::Apply);
        }
        stops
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
        match self.focus {
            p @ (Part::Cancel | Part::Apply) => p,
            _ => Part::Ok,
        }
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    /// In the list: Up, Down, Home, End, Page Up and Page Down move the selection.
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        if self.focus != Part::List || self.rows.is_empty() {
            return None;
        }
        let last = self.rows.len() - 1;
        let to = match key {
            Key::Up => self.sel.saturating_sub(1),
            Key::Down => (self.sel + 1).min(last),
            Key::Home => 0,
            Key::End => last,
            Key::PageUp => self.sel.saturating_sub(VISIBLE - 1),
            Key::PageDown => (self.sel + VISIBLE - 1).min(last),
            _ => return None,
        };
        self.select(to);
        Some(Vec::new())
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match ch.to_ascii_lowercase() {
            'a' if self.enabled(Part::Apply) => vec![Effect::Activate(Part::Apply)],
            _ => Vec::new(),
        }
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::List => {
                let sel = self.sel;
                self.flip(sel);
                Vec::new()
            }
            p @ (Part::Ok | Part::Cancel | Part::Apply) => vec![Effect::Activate(p)],
            _ => Vec::new(),
        }
    }
    fn wheel(&mut self, notches: i32) {
        let top = self.top as i32 - 3 * notches;
        self.scroll_to(top.max(0) as usize);
    }
    fn press(&mut self, part: Option<Part>, x: i32, _y: i32) -> Press<Part> {
        match part {
            Some(Part::Row(i)) => {
                self.focus = Part::List;
                self.select(i);
                // A press on the box flips it at once, as Windows' list views with check boxes.
                let at = x - Self::inside().x;
                if tree::zone(TreeStyle::of(self.era), 0, false, true, 0, at) == Zone::Tick {
                    self.flip(i);
                }
                Press::Done
            }
            Some(Part::List) => {
                if !self.rows.is_empty() {
                    self.focus = Part::List;
                }
                Press::Done
            }
            Some(Part::ScrollPageUp) => {
                self.scroll_to(self.top.saturating_sub(VISIBLE));
                Press::Done
            }
            Some(Part::ScrollPageDown) => {
                self.scroll_to(self.top + VISIBLE);
                Press::Done
            }
            Some(Part::ScrollThumb) => Press::Grab(Part::ScrollThumb, self.top as i32),
            Some(p @ (Part::ScrollUp | Part::ScrollDown)) => {
                self.scroll_to(if p == Part::ScrollUp { self.top.saturating_sub(1) } else { self.top + 1 });
                Press::Hold(p)
            }
            Some(Part::Apply) if !self.enabled(Part::Apply) => Press::Done,
            Some(p) => {
                if p != Part::TitleClose {
                    self.focus = p;
                }
                Press::Hold(p)
            }
            None => Press::Nothing,
        }
    }
    fn drag(&mut self, part: Part, grab_y: i32, value: i32, _x: i32, y: i32) -> bool {
        let (Part::ScrollThumb, Some(scroll)) = (part, self.scroll()) else { return false };
        let before = self.top;
        self.top = scroll.dragged(value, y - grab_y);
        self.top != before
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::ScrollUp | Part::ScrollDown => Vec::new(),
            p => vec![Effect::Activate(p)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(n: usize) -> Vec<(Row, bool)> {
        (0..n).map(|i| (Row { picture: None, name: format!("Program {i}"), running: i % 2 == 0 }, true)).collect()
    }

    #[test]
    fn a_box_flips_by_click_and_space_and_ok_hands_on_the_changes() {
        let mut w = NotifyIconsWindow::new(Era::Win98, false, rows(3), false);
        assert!(!w.enabled(Part::Apply));
        let r = w.rect(Part::Row(1)).unwrap();
        assert_eq!(w.hit(r.x + 5, r.y + 5), Some(Part::Row(1)));
        assert_eq!(w.press(Some(Part::Row(1)), r.x + 5, r.y + 5), Press::Done);
        assert_eq!(w.changes(), vec![(1, false)]);
        // A press on the name selects, it does not flip.
        w.press(Some(Part::Row(2)), r.x + 60, r.y + 5);
        assert_eq!((w.selected(), w.changes().len()), (2, 1));
        w.key(Key::Up, Mods::default());
        w.space();
        assert_eq!(w.changes(), Vec::new(), "flipped back");
        w.space();
        w.applied_now();
        assert!(!w.enabled(Part::Apply));
        assert_eq!(w.label(1), "Program 1 (not running)");
    }

    #[test]
    fn a_long_list_scrolls_with_the_selection() {
        let mut w = NotifyIconsWindow::new(Era::Win2000, true, rows(25), false);
        assert!(w.scroll().is_some());
        w.key(Key::End, Mods::default());
        assert_eq!((w.selected(), w.top), (24, 15));
        assert!(w.rect(Part::Row(24)).is_some() && w.rect(Part::Row(0)).is_none());
        w.wheel(2);
        assert_eq!(w.top, 9);
        assert!(NotifyIconsWindow::new(Era::Win95, false, rows(4), false).scroll().is_none());
    }

    #[test]
    fn the_words_fit_the_window() {
        let tahoma = crate::text::stored("Tahoma", 11, false).unwrap();
        for font in [crate::text::ms_sans_serif(), &tahoma] {
            for line in CLASSIC_TEXT.iter().chain(&SEVEN_TEXT) {
                assert!(font.measure(line) <= WIDTH - 2 * MARGIN, "{line}");
            }
        }
        let mut empty = NotifyIconsWindow::new(Era::Win98, false, Vec::new(), false);
        assert_eq!(empty.focus(), Part::Ok);
        assert_eq!(empty.tab_stops(), vec![Part::Ok, Part::Cancel]);
        assert_eq!(empty.empty_text(), [EMPTY]);
        // Icons whose program Windows will not name: the list does not claim there are none.
        empty.unlisted = 2;
        assert_eq!(empty.empty_text(), UNNAMED);
        for font in [crate::text::ms_sans_serif(), &tahoma] {
            for line in UNNAMED.iter().chain([&EMPTY]) {
                assert!(font.measure(line) <= empty.rows_width() - 8, "{line}");
            }
        }
    }
}
