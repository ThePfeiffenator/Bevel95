//! The Desktop Icons window (ours; GitHub issue 18, the owner's choice of 2026-12-02): Bevel95
//! Settings > Desktop > Desktop Icons... One tick box for each icon Bevel95 itself puts on the
//! desktop of the look in use (`desktop_icons::own_icon_list`): ticked, it shows; unticked, it is
//! taken off the desktop, its place kept, nothing deleted. An icon whose program file is missing
//! is listed grayed. OK, Cancel and Apply as the other small windows of the control kit.
//!
//! What the originals had: Windows XP's Display Properties > Desktop > Customize Desktop... had
//! such boxes under "Desktop icons" (My Documents, My Computer, My Network Places; Internet
//! Explorer up to SP1: the XP survey, `private/probes/xp-desktop/notes.md`), never one for the
//! Recycle Bin; Windows 98's and 2000's Display Properties > Effects listed the desktop's icons to
//! change their pictures, not to hide them; Windows 95 had neither. This window is Bevel95's own,
//! drawn with the look's parts (frame, group box, check boxes, push buttons), in every look and
//! under the XP style (XP's frame comes from the window host); XP's own Customize Desktop window
//! is a later job with XP's Display Properties.
//!
//! Since the same day the window is reached only in the 95 look and under the XP style: in the 98
//! and 2000 looks Display Properties > Effects is the place (`display::effects`), and Bevel95
//! Settings' Desktop page has no button there (`Properties::has_desktop_icons_button`).

use crate::desktop_icons::System;
use crate::dialog::{self, TitleButtons};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, TitleButton};

pub const TITLE: &str = "Desktop Icons";

/// The window's width; its height follows the number of rows (`size`).
const WIDTH: i32 = 280;
/// The group "Show on the desktop" (its line; the label sits 6 above it).
const GROUP_X: i32 = 11;
const GROUP_Y: i32 = 38;
/// The first row's check box, from the group's corner, and the rows' step (as Bevel95 Settings'
/// groups and rows).
const ROW_AT: (i32, i32) = (12, 17);
const ROW_STEP: i32 = 21;
/// From a check box to its label.
const CHECK_TEXT_X: i32 = 18;
/// The note under the group (ours, PROVISIONAL).
const NOTE: [&str; 2] = ["Unticked icons are taken off the desktop and keep", "their place. Nothing is deleted."];
const BUTTON_W: i32 = 75;
const BUTTON_H: i32 = 23;
const BUTTON_GAP: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleClose,
    /// The tick box of row `i`.
    Row(usize),
    Ok,
    Cancel,
    Apply,
}

/// One icon of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub system: System,
    /// Its program file is there (Internet Explorer, Windows Explorer, Outlook Express): else
    /// the row is grayed and the icon cannot show.
    pub available: bool,
}

/// The window.
pub struct DesktopIconsWindow {
    pub era: Era,
    pub rows: Vec<Row>,
    /// What each row's box shows now (ticked: the icon shows).
    pub shown: Vec<bool>,
    /// What was last applied (Apply is grayed while the boxes show it).
    pub applied: Vec<bool>,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
    /// Each label's width in the look's letters (`layout`).
    label_w: Vec<i32>,
}

impl DesktopIconsWindow {
    /// The window for the desktop's `rows`, each with whether it shows now; `by_keyboard`: opened
    /// with a key (the access keys show from the start; 95 and 98 always show them).
    pub fn new(era: Era, rows: Vec<(Row, bool)>, by_keyboard: bool) -> DesktopIconsWindow {
        let shown: Vec<bool> = rows.iter().map(|&(_, on)| on).collect();
        let rows: Vec<Row> = rows.into_iter().map(|(r, _)| r).collect();
        let focus = rows.iter().position(|r| r.available).map_or(Part::Ok, Part::Row);
        DesktopIconsWindow {
            era,
            applied: shown.clone(),
            shown,
            rows,
            focus,
            pressed: None,
            active: true,
            keys: era.always_shows_keys() || by_keyboard,
            label_w: Vec::new(),
        }
    }

    /// The label of row `i`: the icon's name as the look's desktop shows it.
    pub fn label(&self, i: usize) -> &'static str {
        self.rows.get(i).map_or("", |r| r.system.name_in(self.era))
    }

    fn group(&self) -> Rect {
        let n = self.rows.len().max(1) as i32;
        Rect::new(GROUP_X, GROUP_Y, WIDTH - 2 * GROUP_X, ROW_AT.1 + (n - 1) * ROW_STEP + 30)
    }

    fn note_y(&self) -> i32 {
        self.group().bottom() + 8
    }

    fn buttons_y(&self) -> i32 {
        self.note_y() + 13 * NOTE.len() as i32 + 10
    }

    /// Row `i`'s check box.
    fn box_at(&self, i: usize) -> (i32, i32) {
        let g = self.group();
        (g.x + ROW_AT.0, g.y + ROW_AT.1 + i as i32 * ROW_STEP)
    }

    /// Flips row `i`'s box (a grayed row cannot change).
    fn flip(&mut self, i: usize) {
        if self.rows.get(i).is_some_and(|r| r.available) {
            self.shown[i] = !self.shown[i];
        }
    }

    /// The icons that change with OK or Apply: (put back, taken off), each against what was last
    /// applied (so an icon taken off elsewhere meanwhile, by Delete on it, is left as it is).
    pub fn changes(&self) -> (Vec<System>, Vec<System>) {
        let mut back = Vec::new();
        let mut off = Vec::new();
        for (i, row) in self.rows.iter().enumerate() {
            match (self.applied[i], self.shown[i]) {
                (false, true) => back.push(row.system),
                (true, false) => off.push(row.system),
                _ => {}
            }
        }
        (back, off)
    }

    /// Apply (or OK) took the boxes.
    pub fn applied_now(&mut self) {
        self.applied = self.shown.clone();
    }

    fn rows_enabled(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.rows.len()).filter(|&i| self.rows[i].available)
    }
}

impl Form for DesktopIconsWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.buttons_y() + BUTTON_H + 10)
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.label_w = (0..self.rows.len()).map(|i| fonts.regular.measure(self.label(i))).collect();
    }

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let held = |p: Part| self.pressed == Some(p);
        let buttons = TitleButtons { help: None, close: self.rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))) };
        dialog::window_frame(fb, theme, fonts, self.era, TITLE, &buttons);
        crate::properties::group_box(fb, c, font, self.group(), "Show on the desktop", false);
        for i in 0..self.rows.len() {
            let (x, y) = self.box_at(i);
            let enabled = self.rows[i].available;
            let part = Part::Row(i);
            crate::properties::check_box(fb, c, x, y, self.shown[i], held(part), enabled);
            let (tx, label) = (x + CHECK_TEXT_X, self.label(i));
            if enabled {
                font.draw(fb, tx, y, label, c.text);
            } else {
                font.draw(fb, tx + 1, y + 1, label, c.etch);
                font.draw(fb, tx, y, label, c.shadow);
            }
            if self.focus == part && self.keys && self.active {
                let w = font.measure(label);
                dialog::focus_dots(fb, Rect::new(tx - 1, y - 1, w + 2, font.height + 3), (x, y - 1), c.text);
            }
        }
        for (k, line) in NOTE.iter().enumerate() {
            font.draw(fb, GROUP_X, self.note_y() + 13 * k as i32, line, c.text);
        }
        // The default button has the black frame: the push button with the focus, else OK.
        let default = if matches!(self.focus, Part::Ok | Part::Cancel | Part::Apply) { self.focus } else { Part::Ok };
        for (part, label) in [(Part::Ok, "OK"), (Part::Cancel, "Cancel"), (Part::Apply, "&Apply")] {
            let Some(r) = self.rect(part) else { continue };
            let focused = self.focus == part && self.keys && self.active;
            dialog::push_button(fb, theme, font, r, label, part == default, held(part), focused, self.enabled(part), self.keys);
        }
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let right = WIDTH - GROUP_X;
        let y = self.buttons_y();
        Some(match part {
            Part::TitleClose => window::title_button_rect(WIDTH, TitleButton::Close),
            Part::Apply => Rect::new(right - BUTTON_W, y, BUTTON_W, BUTTON_H),
            Part::Cancel => Rect::new(right - 2 * BUTTON_W - BUTTON_GAP, y, BUTTON_W, BUTTON_H),
            Part::Ok => Rect::new(right - 3 * BUTTON_W - 2 * BUTTON_GAP, y, BUTTON_W, BUTTON_H),
            Part::Row(i) if i < self.rows.len() => {
                let (x, y) = self.box_at(i);
                let w = self.label_w.get(i).copied().unwrap_or_else(|| crate::text::ms_sans_serif().measure(self.label(i)));
                Rect::new(x, y - 1, CHECK_TEXT_X + w + 1, 16)
            }
            Part::Row(_) => return None,
        })
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::TitleClose, Part::Ok, Part::Cancel, Part::Apply]
            .into_iter()
            .chain((0..self.rows.len()).map(Part::Row))
            .find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Apply => self.shown != self.applied,
            Part::Row(i) => self.rows.get(i).is_some_and(|r| r.available),
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        if part != Part::TitleClose {
            self.focus = part;
        }
    }
    /// Each usable box, then OK, Cancel and Apply (while usable).
    fn tab_stops(&self) -> Vec<Part> {
        let mut stops: Vec<Part> = self.rows_enabled().map(Part::Row).collect();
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
    /// Up and Down go from box to box (the dialog manager's arrows within a group).
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        let Part::Row(i) = self.focus else { return None };
        let rows: Vec<usize> = self.rows_enabled().collect();
        let at = rows.iter().position(|&r| r == i)?;
        let next = match key {
            Key::Up | Key::Left => rows[at.saturating_sub(1)],
            Key::Down | Key::Right => rows[(at + 1).min(rows.len() - 1)],
            _ => return None,
        };
        self.focus = Part::Row(next);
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
            Part::Row(i) => {
                self.flip(i);
                Vec::new()
            }
            p @ (Part::Ok | Part::Cancel | Part::Apply) => vec![Effect::Activate(p)],
            Part::TitleClose => Vec::new(),
        }
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        match part {
            Some(Part::Row(i)) if !self.enabled(Part::Row(i)) => Press::Done,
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
    /// A box flips when the button comes up on it (as Windows' check boxes); a push button acts.
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Row(i) => {
                self.flip(i);
                Vec::new()
            }
            p => vec![Effect::Activate(p)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_icons::own_icon_list;

    fn window(era: Era, xp: bool) -> DesktopIconsWindow {
        let rows = own_icon_list(era, xp).into_iter().map(|s| (Row { system: s, available: s != System::OutlookExpress }, true)).collect();
        DesktopIconsWindow::new(era, rows, false)
    }

    #[test]
    fn each_look_lists_its_own_icons() {
        let names = |era, xp| {
            let w = window(era, xp);
            (0..w.rows.len()).map(|i| w.label(i)).collect::<Vec<_>>()
        };
        assert_eq!(names(Era::Win95, false), ["My Computer", "Recycle Bin", "The Internet", "Windows Explorer", "Outlook Express"]);
        assert_eq!(
            names(Era::Win98, false),
            ["My Computer", "My Documents", "Recycle Bin", "Internet Explorer", "Windows Explorer", "Outlook Express"]
        );
        assert_eq!(
            names(Era::Win2000, false),
            ["My Documents", "My Computer", "Recycle Bin", "Internet Explorer", "Windows Explorer", "Outlook Express"]
        );
        assert_eq!(names(Era::Win2000, true), ["My Documents", "My Computer", "My Network Places", "Internet Explorer", "Recycle Bin"]);
    }

    #[test]
    fn boxes_flip_and_ok_hands_on_only_the_changes() {
        let mut w = window(Era::Win98, false);
        assert!(!w.enabled(Part::Apply), "Apply is grayed until a box changes");
        assert_eq!(w.focus(), Part::Row(0));
        // A click on My Computer's box: pressed, flipped when let go.
        let r = w.rect(Part::Row(0)).unwrap();
        assert_eq!(w.hit(r.x + 4, r.y + 6), Some(Part::Row(0)));
        assert_eq!(w.press(Some(Part::Row(0)), 0, 0), Press::Hold(Part::Row(0)));
        w.release(Part::Row(0));
        assert!(!w.shown[0] && w.enabled(Part::Apply));
        // Space on the Recycle Bin's.
        w.key(Key::Down, Mods::default());
        w.key(Key::Down, Mods::default());
        assert_eq!(w.focus(), Part::Row(2));
        w.space();
        assert_eq!(w.changes(), (vec![], vec![System::MyComputer, System::RecycleBin]));
        w.applied_now();
        assert!(!w.enabled(Part::Apply));
        w.space();
        assert_eq!(w.changes(), (vec![System::RecycleBin], vec![]), "put back: only the one changed since Apply");
        assert_eq!((w.enter(), w.escape()), (Part::Ok, Part::Cancel));
    }

    #[test]
    fn an_icon_without_its_program_is_grayed() {
        let mut w = window(Era::Win98, false);
        let oe = w.rows.iter().position(|r| r.system == System::OutlookExpress).unwrap();
        assert!(!w.enabled(Part::Row(oe)));
        assert!(!w.tab_stops().contains(&Part::Row(oe)));
        assert_eq!(w.press(Some(Part::Row(oe)), 0, 0), Press::Done);
        w.flip(oe);
        assert!(w.shown[oe], "it cannot change");
        // The arrows skip it.
        w.set_focus(Part::Row(oe - 1));
        w.key(Key::Down, Mods::default());
        assert_eq!(w.focus(), Part::Row(oe - 1));
    }

    #[test]
    fn the_note_and_the_labels_fit_the_window() {
        let font = crate::text::ms_sans_serif();
        for line in NOTE {
            assert!(font.measure(line) <= WIDTH - 2 * GROUP_X, "{line}");
        }
        let w = window(Era::Win98, false);
        let (width, height) = w.size();
        assert_eq!(width, WIDTH);
        assert!(w.rect(Part::Ok).unwrap().x > GROUP_X && w.rect(Part::Apply).unwrap().bottom() < height);
        assert!(window(Era::Win2000, true).size().1 < height, "XP's list has five rows");
    }
}
