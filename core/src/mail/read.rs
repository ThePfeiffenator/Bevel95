//! A message in its own window, Outlook Express 4's in Windows 98's look (`read-message-window`): the
//! frame and menu bar (File Edit View Tools Compose Help), the small toolbar (Save, Print | Copy |
//! Delete | Reply to Author, Reply to All, Forward | Previous, Next | Address Book | the two security
//! buttons), the header box (From, Date, To, Subject with their values, the "e"), the body as plain
//! text (Notepad's edit box hosted and locked: select and copy, never change) and the status bar.
//!
//! The window shows what the Windows side gives it (`show`); Previous, Next and Delete go to the
//! main window's list, which then gives it the message now selected.

use std::sync::Arc;

use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{self, Button, Effect, Form, Key, Mods, Pointer, Press};
use crate::notepad::text::Widths;
use crate::notepad::window::{NotepadWindow, Part as BodyPart};
use crate::paint::{Menu, MenuEntry};
use crate::text::{Font, Fonts};
use crate::theme::{Era, Theme};
use crate::window::{self, TitleButton, TitleLook};

use super::compose::{self, SMALL_REBAR_H, Slot, SmallTool};
use super::store::{Envelope, MessageId};

/// 98's window (530 x 430: `read-message-window`).
pub const READ_WINDOW: (i32, i32) = (530, 430);
pub const READ_MIN: (i32, i32) = (320, 260);
/// The status bar: one part 20 rows high (`read-message-window`).
const STATUS_H: i32 = 20;

pub const READ_SLOTS: [Slot; 18] = [
    Slot::Tool(SmallTool::Save),
    Slot::Tool(SmallTool::Print),
    Slot::Line,
    Slot::Tool(SmallTool::Copy),
    Slot::Line,
    Slot::Tool(SmallTool::Delete),
    Slot::Line,
    Slot::Tool(SmallTool::Reply),
    Slot::Tool(SmallTool::ReplyAll),
    Slot::Tool(SmallTool::Forward),
    Slot::Line,
    Slot::Tool(SmallTool::Previous),
    Slot::Tool(SmallTool::Next),
    Slot::Line,
    Slot::Tool(SmallTool::AddressBook),
    Slot::Line,
    Slot::Tool(SmallTool::Sign),
    Slot::Tool(SmallTool::Encrypt),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Close,
    Copy,
    SelectAll,
    Delete,
    Previous,
    Next,
    AddressBook,
    Reply,
    ReplyAll,
    Forward,
    About,
}

impl Command {
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            Close => "&Close\tAlt+F4",
            Copy => "&Copy\tCtrl+C",
            SelectAll => "Select &All\tCtrl+A",
            Delete => "&Delete\tCtrl+D",
            Previous => "&Previous Message\tCtrl+<",
            Next => "&Next Message\tCtrl+>",
            AddressBook => "Address &Book...\tCtrl+Shift+B",
            Reply => "&Reply to Author\tCtrl+R",
            ReplyAll => "Reply to A&ll\tCtrl+Shift+R",
            Forward => "&Forward\tCtrl+F",
            About => "&About Microsoft Outlook Express",
        }
    }
}

pub const TITLES: [&str; 6] = ["&File", "&Edit", "&View", "&Tools", "&Compose", "&Help"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Do(Command),
    Line,
}

use Row::{Do, Line};

const MENUS: [&[Row]; 6] = [
    &[Do(Command::Close)],
    &[Do(Command::Copy), Do(Command::SelectAll), Line, Do(Command::Delete)],
    &[Do(Command::Previous), Do(Command::Next)],
    &[Do(Command::AddressBook)],
    &[Do(Command::Reply), Do(Command::ReplyAll), Do(Command::Forward)],
    &[Do(Command::About)],
];

pub fn rows(title: usize) -> &'static [Row] {
    MENUS.get(title).copied().unwrap_or(&[])
}

pub fn command(rows: &[Row], row: usize) -> Option<Command> {
    match rows.get(row) {
        Some(Do(c)) => Some(*c),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Icon,
    Minimize,
    Maximize,
    Close,
    Menu(usize),
    TitleMenu,
    KeyMenu,
    Ask(Command),
    Tool(SmallTool),
    Body(BodyPart),
}

#[derive(Clone, Debug, Default)]
struct Titles {
    rects: Vec<Rect>,
    hot: Option<usize>,
    chosen: Option<usize>,
    open: bool,
    keyboard: bool,
}

pub struct ReadWindow {
    pub era: Era,
    size: (i32, i32),
    maximized: bool,
    active: bool,
    icon: Icon,
    title: String,
    titles: Titles,
    pub envelope: Envelope,
    pub body: NotepadWindow,
    /// Previous and Next have somewhere to go in the main window's list (told by the Windows side).
    pub can_previous: bool,
    pub can_next: bool,
    letters: Option<Arc<Font>>,
    hot: Option<SmallTool>,
    pressed: Option<Part>,
}

impl ReadWindow {
    pub fn new(era: Era, icon: Icon, envelope: Envelope, text: &str) -> ReadWindow {
        let mut body = NotepadWindow::new(era, icon.clone());
        body.lock();
        let mut w = ReadWindow {
            era,
            size: READ_WINDOW,
            maximized: false,
            active: true,
            icon,
            title: String::new(),
            titles: Titles::default(),
            envelope: envelope.clone(),
            body,
            can_previous: false,
            can_next: false,
            letters: None,
            hot: None,
            pressed: None,
        };
        w.show(envelope, text);
        w
    }

    /// Shows message `e` with its text (Previous, Next, a Delete's next message).
    pub fn show(&mut self, e: Envelope, text: &str) {
        self.title = if e.subject.trim().is_empty() { "(No Subject)".into() } else { e.subject.clone() };
        self.envelope = e;
        self.body.set_whole_text(text, false);
        self.relayout();
    }

    pub fn id(&self) -> &MessageId {
        &self.envelope.id
    }

    pub fn set_size(&mut self, size: (i32, i32), maximized: bool) {
        self.size = (size.0.max(READ_MIN.0), size.1.max(READ_MIN.1));
        self.maximized = maximized;
        self.relayout();
    }

    pub fn set_era(&mut self, era: Era) {
        self.era = era;
    }

    fn border(&self) -> i32 {
        window::sizable_border(self.maximized)
    }

    fn rebar(&self) -> Rect {
        let f = self.border();
        Rect::new(f, f + window::CLIENT_Y_WITH_MENU - window::FRAME, self.size.0 - 2 * f, SMALL_REBAR_H)
    }

    fn header(&self) -> Rect {
        let r = self.rebar();
        Rect::new(r.x + 1, r.bottom() + 4, r.w - 2, compose::HEADER_H)
    }

    fn status(&self) -> Rect {
        let f = self.border();
        Rect::new(f, self.size.1 - f - STATUS_H, self.size.0 - 2 * f, STATUS_H)
    }

    /// The body's edit box: 3 rows under the header down to a row above the status bar (measured).
    fn body_box(&self) -> Rect {
        let h = self.header();
        let bottom = self.status().y - 1;
        Rect::new(h.x, h.bottom() + 3, h.w, (bottom - h.bottom() - 3).max(20))
    }

    fn relayout(&mut self) {
        let unit = match &self.letters {
            Some(f) => Widths::Letters(f.clone()),
            None => Widths::Cells,
        };
        let b = self.body_box();
        self.body.embed(b, unit);
    }

    pub fn enabled(&self, c: Command) -> bool {
        match c {
            Command::Copy => self.body.has_selection(),
            Command::Previous => self.can_previous,
            Command::Next => self.can_next,
            // Not built yet (greyed, never dead).
            Command::AddressBook => false,
            _ => true,
        }
    }

    fn tool_command(t: SmallTool) -> Option<Command> {
        match t {
            SmallTool::Copy => Some(Command::Copy),
            SmallTool::Delete => Some(Command::Delete),
            SmallTool::Reply => Some(Command::Reply),
            SmallTool::ReplyAll => Some(Command::ReplyAll),
            SmallTool::Forward => Some(Command::Forward),
            SmallTool::Previous => Some(Command::Previous),
            SmallTool::Next => Some(Command::Next),
            _ => None,
        }
    }

    fn tool_enabled(&self, t: SmallTool) -> bool {
        Self::tool_command(t).is_some_and(|c| self.enabled(c))
    }

    pub fn command(&mut self, c: Command) -> Vec<Effect<Part>> {
        if !self.enabled(c) {
            return Vec::new();
        }
        let body = match c {
            Command::Copy => crate::notepad::menus::Command::Copy,
            Command::SelectAll => crate::notepad::menus::Command::SelectAll,
            _ => return vec![Effect::Activate(Part::Ask(c))],
        };
        self.body
            .command(body)
            .into_iter()
            .filter_map(|e| match e {
                Effect::Copy => Some(Effect::Copy),
                _ => None,
            })
            .collect()
    }

    pub fn menu_rows(&self, title: usize) -> &'static [Row] {
        rows(title)
    }

    pub fn rows_menu(&self, rows: &[Row]) -> Menu {
        let entries = rows
            .iter()
            .map(|row| match *row {
                Line => MenuEntry::separator(),
                Do(c) => {
                    let mut e = MenuEntry::item(c.label(), None);
                    e.disabled = !self.enabled(c);
                    e
                }
            })
            .collect();
        let mut m = Menu::new(entries);
        m.show_keys = true;
        if self.titles.keyboard {
            m.hover = (0..m.entries.len()).find(|&i| m.entries[i].choosable());
        }
        m
    }

    pub fn title_rect(&self, i: usize) -> Option<Rect> {
        self.titles.rects.get(i).copied()
    }

    pub fn show_menu(&mut self, title: Option<usize>) {
        match title {
            Some(i) => {
                self.titles.chosen = Some(i);
                self.titles.open = true;
            }
            None => self.leave_menus(),
        }
    }

    pub fn back_to_bar(&mut self, i: usize) {
        self.titles.chosen = Some(i);
        self.titles.open = false;
        self.titles.keyboard = true;
    }

    pub fn reached_by_keyboard(&mut self, keyboard: bool) {
        self.titles.keyboard = keyboard;
    }

    fn leave_menus(&mut self) {
        self.titles.chosen = None;
        self.titles.open = false;
        self.titles.keyboard = false;
    }

    fn title_looks(&self) -> Vec<TitleLook> {
        (0..TITLES.len())
            .map(|i| match (self.titles.chosen, self.titles.hot) {
                (Some(c), _) if c == i => TitleLook::Chosen,
                (None, Some(h)) if h == i => TitleLook::Hot,
                _ => TitleLook::Plain,
            })
            .collect()
    }

    fn open_by_key(&mut self, i: usize) -> Vec<Effect<Part>> {
        self.reached_by_keyboard(true);
        vec![Effect::Activate(Part::Menu(i))]
    }

    fn paint_header(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let h = self.header();
        compose::paint_header_box(fb, h);
        let e = &self.envelope;
        let rows = [
            ("From:", e.from.clone()),
            ("Date:", e.date.long()),
            ("To:", e.to.clone()),
            ("Subject:", e.subject.clone()),
        ];
        for (k, (label, value)) in rows.iter().enumerate() {
            let y = h.y + 17 + 20 * k as i32;
            compose::paint_label(fb, fonts, h, y, label);
            // The value from x 66 (measured), clipped before the "e".
            let x = h.x + 61;
            let mut clip = Framebuffer::new((h.right() - 40 - x).max(0), fonts.regular.height, 0xFFFF_FFFF);
            fonts.regular.draw(&mut clip, 0, 0, value, theme.colors.text);
            fb.blit(&clip, x, y);
        }
    }
}

fn map_effects(v: Vec<Effect<BodyPart>>) -> Vec<Effect<Part>> {
    v.into_iter()
        .filter_map(|e| match e {
            Effect::Activate(p) => Some(Effect::Activate(Part::Body(p))),
            Effect::Copy => Some(Effect::Copy),
            Effect::FieldMenu => Some(Effect::FieldMenu),
            Effect::FieldMenuKey => Some(Effect::FieldMenuKey),
            Effect::Capture => Some(Effect::Capture),
            Effect::Release => Some(Effect::Release),
            _ => None,
        })
        .collect()
}

fn button_for(part: Part) -> Option<TitleButton> {
    match part {
        Part::Minimize => Some(TitleButton::Minimize),
        Part::Maximize => Some(TitleButton::Maximize),
        Part::Close => Some(TitleButton::Close),
        _ => None,
    }
}

impl Form for ReadWindow {
    type Part = Part;

    fn title(&self) -> &str {
        &self.title
    }

    fn size(&self) -> (i32, i32) {
        self.size
    }

    fn layout(&mut self, fonts: &Fonts) {
        let d = self.border() - window::FRAME;
        self.titles.rects = window::menu_bar_layout(fonts, &TITLES)
            .into_iter()
            .map(|r| Rect::new(r.x + d, r.y + d, r.w, r.h))
            .collect();
        if self.letters.as_deref() != Some(fonts.regular) {
            self.letters = Some(Arc::new(fonts.regular.clone()));
        }
        self.relayout();
    }

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let pressed = self.pressed.and_then(button_for);
        window::paint_sizable_frame(
            fb,
            theme,
            fonts,
            self.era,
            &self.title,
            &self.icon,
            self.active,
            pressed,
            self.maximized,
        );
        window::paint_menu_bar(
            fb,
            theme,
            fonts,
            self.era,
            &TITLES,
            &self.titles.rects,
            &self.title_looks(),
            true,
            self.active,
        );
        let state = |t: SmallTool| (self.tool_enabled(t), self.hot == Some(t), self.pressed == Some(Part::Tool(t)));
        compose::paint_small_toolbar(fb, theme, fonts.regular, self.rebar(), &READ_SLOTS, &state);
        self.paint_header(fb, theme, fonts);
        self.body.paint_editor(fb, theme);
        let s = self.status();
        fb.frame(s, c.shadow, c.highlight);
        if !self.maximized {
            let (right, bottom) = (self.size.0 - self.border(), self.size.1 - self.border());
            fb.fill(Rect::new(right - 13, bottom - 13, 13, 13), c.face);
            crate::notepad::window::grip(fb, theme, Rect::new(right - 17, bottom - 17, 16, 16));
        }
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
        self.body.set_active(active);
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        if let Some(i) = self.titles.rects.iter().position(|r| r.contains(x, y)) {
            return Some(Part::Menu(i));
        }
        for p in [Part::Minimize, Part::Maximize, Part::Close] {
            if self.rect(p).is_some_and(|r| r.contains(x, y)) {
                return Some(p);
            }
        }
        let f = self.border();
        if Rect::new(f + 2, f + 1, 16, 16).contains(x, y) {
            return Some(Part::Icon);
        }
        if self.rebar().contains(x, y) {
            return compose::small_tools(self.rebar(), &READ_SLOTS)
                .0
                .into_iter()
                .find(|(_, r)| r.contains(x, y))
                .map(|(t, _)| Part::Tool(t));
        }
        self.body.editor_hit(x, y).map(Part::Body)
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        if let Some(b) = button_for(part) {
            return Some(window::sizable_button_rect(self.size.0, self.maximized, b));
        }
        match part {
            Part::Menu(i) => self.title_rect(i),
            Part::Tool(t) => {
                compose::small_tools(self.rebar(), &READ_SLOTS).0.into_iter().find(|(u, _)| *u == t).map(|(_, r)| r)
            }
            Part::Body(b) => self.body.rect(b),
            _ => None,
        }
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Tool(t) => self.tool_enabled(t),
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        Part::Body(BodyPart::Text)
    }
    fn set_focus(&mut self, _part: Part) {}
    fn tab_stops(&self) -> Vec<Part> {
        Vec::new()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
        self.body.set_pressed(if let Some(Part::Body(b)) = part { Some(b) } else { None });
    }
    fn show_keys(&mut self) {}
    fn enter(&self) -> Part {
        Part::Body(BodyPart::Text)
    }
    fn escape(&self) -> Part {
        Part::Close
    }

    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        if let Some(i) = self.titles.chosen.filter(|_| !self.titles.open) {
            let n = TITLES.len();
            match key {
                Key::Left => self.titles.chosen = Some((i + n - 1) % n),
                Key::Right => self.titles.chosen = Some((i + 1) % n),
                Key::Up | Key::Down | Key::Enter => return Some(self.open_by_key(i)),
                Key::Modifier => {}
                _ => self.leave_menus(),
            }
            return Some(Vec::new());
        }
        let letter = |c: u8| key == Key::Other(u16::from(c));
        if mods.ctrl {
            let c = if letter(b'D') {
                Command::Delete
            } else if letter(b'R') && mods.shift {
                Command::ReplyAll
            } else if letter(b'R') {
                Command::Reply
            } else if letter(b'F') {
                Command::Forward
            } else if key == Key::Other(0xBE) {
                Command::Next
            } else if key == Key::Other(0xBC) {
                Command::Previous
            } else if letter(b'C') {
                Command::Copy
            } else if letter(b'A') {
                Command::SelectAll
            } else {
                return Some(Vec::new());
            };
            return Some(self.command(c));
        }
        match key {
            Key::Delete => Some(self.command(Command::Delete)),
            Key::Escape => Some(self.command(Command::Close)),
            Key::Enter | Key::Tab => Some(Vec::new()),
            _ => self.body.key(key, mods).map(map_effects),
        }
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let lower = ch.to_ascii_lowercase();
        match TITLES.iter().position(|t| t.to_ascii_lowercase().contains(&format!("&{lower}"))) {
            Some(i) => self.open_by_key(i),
            None if ch == ' ' => vec![Effect::Activate(Part::KeyMenu)],
            None => Vec::new(),
        }
    }

    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if self.titles.chosen.is_some() && !self.titles.open && ch.is_ascii_alphabetic() {
            return self.access(ch);
        }
        Vec::new()
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        Vec::new()
    }

    fn menu_key(&mut self) -> Vec<Effect<Part>> {
        if self.titles.chosen.is_some() {
            self.leave_menus();
        } else {
            self.back_to_bar(0);
        }
        Vec::new()
    }

    fn hover(&mut self, x: i32, y: i32) -> bool {
        let before = self.hot;
        self.hot = if self.rebar().contains(x, y) {
            compose::small_tools(self.rebar(), &READ_SLOTS)
                .0
                .into_iter()
                .find(|(t, r)| r.contains(x, y) && self.tool_enabled(*t))
                .map(|(t, _)| t)
        } else {
            None
        };
        before != self.hot
    }

    fn pointer_left(&mut self) -> bool {
        self.hot.take().is_some()
    }

    fn pointer(&self, x: i32, y: i32) -> Pointer {
        self.body.pointer(x, y)
    }

    fn mouse_mods(&mut self, mods: Mods) {
        self.body.mouse_mods(mods);
    }

    fn press(&mut self, part: Option<Part>, x: i32, y: i32) -> Press<Part> {
        self.leave_menus();
        match part {
            Some(p @ (Part::Minimize | Part::Maximize | Part::Close)) => Press::Hold(p),
            Some(p @ (Part::Icon | Part::Menu(_))) => Press::Act(p),
            Some(p @ Part::Tool(t)) if self.tool_enabled(t) => Press::Hold(p),
            Some(Part::Body(b)) => match self.body.press(Some(b), x, y) {
                Press::Hold(b) => Press::Hold(Part::Body(b)),
                Press::Grab(b, v) => Press::Grab(Part::Body(b), v),
                Press::Act(b) => Press::Act(Part::Body(b)),
                _ => Press::Done,
            },
            None => Press::Nothing,
            Some(_) => Press::Done,
        }
    }

    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Minimize | Part::Maximize | Part::Close => vec![Effect::Activate(part)],
            Part::Tool(t) => Self::tool_command(t).map_or_else(Vec::new, |c| self.command(c)),
            Part::Body(b) => map_effects(self.body.release(b)),
            _ => Vec::new(),
        }
    }

    fn double_click(&mut self, x: i32, y: i32) -> Option<Vec<Effect<Part>>> {
        match self.hit(x, y) {
            Some(Part::Body(_)) => self.body.double_click(x, y).map(map_effects),
            Some(Part::Icon) => Some(vec![Effect::Close]),
            None if kit::TITLE_ROWS.contains(&y) => Some(vec![Effect::Activate(Part::Maximize)]),
            _ => None,
        }
    }

    fn drag(&mut self, part: Part, grab_y: i32, value: i32, x: i32, y: i32) -> bool {
        match part {
            Part::Body(b) => self.body.drag(b, grab_y, value, x, y),
            _ => false,
        }
    }

    fn dropped(&mut self, part: Part, x: i32, y: i32) -> Vec<Effect<Part>> {
        match part {
            Part::Body(b) => map_effects(self.body.dropped(b, x, y)),
            _ => Vec::new(),
        }
    }

    fn button(&mut self, button: Button, down: bool, x: i32, y: i32) -> Vec<Effect<Part>> {
        map_effects(self.body.button(button, down, x, y))
    }

    fn wheel(&mut self, notches: i32) {
        self.body.wheel(notches);
    }

    fn take_copy(&mut self) -> Option<String> {
        self.body.take_copy()
    }

    fn field_menu(&self, clipboard_has_text: bool) -> Option<Menu> {
        self.body.field_menu(clipboard_has_text)
    }

    fn field_menu_chosen(&mut self, index: usize) -> Vec<Effect<Part>> {
        map_effects(self.body.field_menu_chosen(index))
    }

    fn has_caret(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::store::{Flags, When};

    #[test]
    fn a_message_shows_its_header_and_text_and_asks_for_the_rest() {
        let e = Envelope {
            id: MessageId("Inbox/1.mail".into()),
            from: "Bea".into(),
            to: "You".into(),
            cc: String::new(),
            subject: "Lunch".into(),
            date: When { year: 2026, month: 12, day: 1, hour: 20, minute: 53 },
            flags: Flags::default(),
        };
        let mut w =
            ReadWindow::new(Era::Win98, Icon { width: 16, height: 16, pixels: vec![0; 256] }, e.clone(), "Noon?");
        assert_eq!(w.title(), "Lunch");
        assert!(!w.body.editable(), "a received message is not changed");
        assert!(!w.enabled(Command::Next) && !w.enabled(Command::Previous));
        w.can_next = true;
        assert_eq!(w.command(Command::Next), vec![Effect::Activate(Part::Ask(Command::Next))]);
        assert_eq!(w.command(Command::Delete), vec![Effect::Activate(Part::Ask(Command::Delete))]);
        assert_eq!(w.command(Command::Copy), Vec::new(), "nothing selected");
        w.command(Command::SelectAll);
        assert_eq!(w.command(Command::Copy), vec![Effect::Copy]);
        assert_eq!(w.take_copy().as_deref(), Some("Noon?"));
        w.show(Envelope { subject: String::new(), ..e }, "x");
        assert_eq!(w.title(), "(No Subject)");
    }
}
