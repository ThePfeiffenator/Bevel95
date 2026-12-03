//! "Save changes to untitled?": the message box Windows 98's Paint showed before a changed picture
//! was left (New, Open, a recent file, Exit, the window's X), measured on the Reference PC
//! (`win98-truecolor-paint-msg-save-changes`): MB_YESNOCANCEL with the warning picture, titled
//! "Paint", 266 x 119 for the one line, the picture at (14, 33), the line at (62, 42) (one line is
//! centred on the picture), Yes, No and Cancel 75 x 23 at y 82 from x 14, 6 apart. Yes has the
//! focus and is the default; Esc and the title bar's X answer Cancel. Placed in the middle of the
//! work area (98's box stood there: 267, 227 on its 800 x 572 work area).
//!
//! A longer question (a saved picture's full path) makes the box wider, up to a line of 400
//! pixels, then wraps (USER's own rule for that is PROVISIONAL: not measured).

use crate::dialog;
use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, ButtonLook, Frame, TitleButton};

pub const TITLE: &str = "Paint";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Yes,
    No,
    Cancel,
    Close,
}

/// What the person answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Save first, then go on.
    Yes,
    /// Go on without saving.
    No,
    /// Stay: nothing happens.
    Cancel,
}

impl Part {
    /// The answer a button gives (the X is Cancel).
    pub fn answer(self) -> Answer {
        match self {
            Part::Yes => Answer::Yes,
            Part::No => Answer::No,
            Part::Cancel | Part::Close => Answer::Cancel,
        }
    }
}

const ICON_AT: (i32, i32) = (14, 33);
const TEXT_X: i32 = 62;
const TEXT_TOP: i32 = 33;
const BUTTON: (i32, i32) = (75, 23);
const GAP: i32 = 6;
const LEFT: i32 = 14;
/// The width the three buttons need: 14 + 3 x 75 + 2 x 6 + 15.
const MIN_W: i32 = 266;
/// The margin right of the widest line (at most 13: Notepad's question, whose first line is 191
/// wide, stays 266 wide in 98's capture; 12 PROVISIONAL).
const RIGHT: i32 = 12;
const MAX_LINE: i32 = 400;

/// Lines of at most `MAX_LINE` pixels, broken after a space or a backslash (a long path has no
/// spaces to break at).
fn wrap_path(text: &str, width: impl Fn(&str) -> i32) -> Vec<String> {
    // A line break in the question (Notepad's "...has changed.\n\nDo you want...") starts a line.
    text.split('\n').flat_map(|p| if p.is_empty() { vec![String::new()] } else { wrap_line(p, &width) }).collect()
}

fn wrap_line(text: &str, width: &dyn Fn(&str) -> i32) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == ' ' || c == '\\' {
            pieces.push(&text[start..i + 1]);
            start = i + 1;
        }
    }
    pieces.push(&text[start..]);
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for piece in pieces {
        if !line.is_empty() && width(format!("{line}{piece}").trim_end()) > MAX_LINE {
            lines.push(line.trim_end().to_string());
            line.clear();
        }
        line.push_str(piece);
    }
    lines.push(line.trim_end().to_string());
    lines
}

pub struct SaveQuestion {
    pub era: Era,
    /// The box's title: the program's name (TITLE for Paint).
    title: &'static str,
    /// A message with OK alone (Notepad's messages), not the question.
    ok_only: bool,
    text: String,
    lines: Vec<String>,
    size: (i32, i32),
    text_y: i32,
    buttons_y: i32,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
}

impl SaveQuestion {
    /// The question `text` (`file::save_question`); `by_keyboard`: opened by a key, so Windows 2000
    /// underlines the access keys from the start (95 and 98 always did).
    pub fn new(era: Era, text: &str, by_keyboard: bool) -> SaveQuestion {
        SaveQuestion {
            era,
            title: TITLE,
            ok_only: false,
            text: text.to_string(),
            lines: vec![text.to_string()],
            size: (MIN_W, 119),
            text_y: 42,
            buttons_y: 82,
            focus: Part::Yes,
            pressed: None,
            active: true,
            keys: era.always_shows_keys() || by_keyboard,
        }
    }

    /// The same question under another program's name (Notepad's).
    pub fn titled(mut self, title: &'static str) -> SaveQuestion {
        self.title = title;
        self
    }

    /// A message with OK alone (the same box, its OK where Yes would be, in the middle; Enter, Esc,
    /// Space and the X close it).
    pub fn message(era: Era, text: &str, title: &'static str) -> SaveQuestion {
        SaveQuestion { ok_only: true, ..SaveQuestion::new(era, text, false).titled(title) }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

impl Form for SaveQuestion {
    type Part = Part;

    fn title(&self) -> &str {
        self.title
    }
    fn size(&self) -> (i32, i32) {
        self.size
    }
    fn layout(&mut self, fonts: &Fonts) {
        let font = fonts.regular;
        let lines = wrap_path(&self.text, |s| font.measure(s));
        let widest = lines.iter().map(|l| font.measure(l)).max().unwrap_or(0);
        let block = (13 * lines.len() as i32).max(32);
        self.text_y = TEXT_TOP + (block - 13 * lines.len() as i32) / 2;
        self.buttons_y = TEXT_TOP + block + 17;
        self.size = ((TEXT_X + widest + RIGHT).max(MIN_W), self.buttons_y + BUTTON.1 + 14);
        self.lines = lines;
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let close = ButtonLook {
            button: TitleButton::Close,
            rect: window::title_button_rect(self.size.0, TitleButton::Close),
            pressed: self.pressed == Some(Part::Close),
            enabled: true,
        };
        window::paint_frame(fb, theme, fonts, &Frame { era: self.era, title: self.title, active: self.active, icon: None, buttons: &[close] });
        crate::luna_controls::draw_warning(fb, theme, ICON_AT.0, ICON_AT.1);
        let font = fonts.regular;
        // XP's message box puts its words 3 further right and 1 lower beside the same icon place
        // (`ctl-msgbox-error`: the ink from client 62, 17).
        let (dx, dy) = if theme.colors.luna { (3, 1) } else { (0, 0) };
        for (n, line) in self.lines.iter().enumerate() {
            font.draw(fb, TEXT_X + dx, self.text_y + dy + 13 * n as i32, line, theme.colors.text);
        }
        let buttons: &[(Part, &str)] = if self.ok_only { &[(Part::Yes, "OK")] } else { &[(Part::Yes, "&Yes"), (Part::No, "&No"), (Part::Cancel, "Cancel")] };
        for &(part, label) in buttons {
            let focused = self.focus == part;
            dialog::push_button(
                fb,
                theme,
                font,
                self.rect(part).unwrap_or_default(),
                label,
                focused,
                self.pressed == Some(part),
                self.active && self.keys && focused,
                true,
                self.keys,
            );
        }
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        // The buttons stand at the box's middle when the box is wider than they need.
        let x0 = LEFT + (self.size.0 - MIN_W) / 2;
        let at = |k: i32| Rect::new(x0 + k * (BUTTON.0 + GAP), self.buttons_y, BUTTON.0, BUTTON.1);
        if self.ok_only && part != Part::Close {
            return (part == Part::Yes).then(|| Rect::new((self.size.0 - BUTTON.0) / 2, self.buttons_y, BUTTON.0, BUTTON.1));
        }
        Some(match part {
            Part::Yes => at(0),
            Part::No => at(1),
            Part::Cancel => at(2),
            Part::Close => window::title_button_rect(self.size.0, TitleButton::Close),
        })
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::Yes, Part::No, Part::Cancel, Part::Close].into_iter().find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)) && (!self.ok_only || matches!(p, Part::Yes | Part::Close)))
    }
    fn enabled(&self, _: Part) -> bool {
        true
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        if part != Part::Close {
            self.focus = part;
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        if self.ok_only {
            return vec![Part::Yes];
        }
        vec![Part::Yes, Part::No, Part::Cancel]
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
        self.focus
    }
    fn escape(&self) -> Part {
        if self.ok_only { Part::Yes } else { Part::Cancel }
    }
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        if self.ok_only {
            return None;
        }
        // The arrows go from button to button, as in Windows' message boxes.
        let order = [Part::Yes, Part::No, Part::Cancel];
        let i = order.iter().position(|&p| p == self.focus).unwrap_or(0);
        match key {
            Key::Left | Key::Up => self.focus = order[(i + 2) % 3],
            Key::Right | Key::Down => self.focus = order[(i + 1) % 3],
            _ => return None,
        }
        Some(Vec::new())
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        if self.ok_only {
            return Vec::new();
        }
        match ch.to_ascii_lowercase() {
            'y' => vec![Effect::Activate(Part::Yes)],
            'n' => vec![Effect::Activate(Part::No)],
            _ => Vec::new(),
        }
    }
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        self.access(ch)
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        vec![Effect::Activate(self.focus)]
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        let Some(part) = part else { return Press::Nothing };
        self.set_focus(part);
        Press::Hold(part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_button_gives_its_answer_and_esc_is_cancel() {
        assert_eq!(Part::Yes.answer(), Answer::Yes);
        assert_eq!(Part::No.answer(), Answer::No);
        assert_eq!(Part::Cancel.answer(), Answer::Cancel);
        assert_eq!(Part::Close.answer(), Answer::Cancel);
        let mut q = SaveQuestion::new(Era::Win98, "Save changes to untitled?", false);
        assert_eq!(q.escape(), Part::Cancel);
        assert_eq!(q.enter(), Part::Yes);
        assert_eq!(q.access('n'), vec![Effect::Activate(Part::No)]);
        assert_eq!(q.access('Y'), vec![Effect::Activate(Part::Yes)]);
        q.key(Key::Right, Mods::default());
        q.key(Key::Right, Mods::default());
        assert_eq!(q.enter(), Part::Cancel);
        q.key(Key::Right, Mods::default());
        assert_eq!(q.enter(), Part::Yes);
    }

    /// A long path breaks after its backslashes; every line fits.
    #[test]
    fn a_long_path_wraps_at_its_backslashes() {
        let w = |s: &str| 6 * s.chars().count() as i32;
        let text = "Save changes to C:\\Users\\someone\\Documents\\Drawings\\a long folder name\\another folder\\kid drawing.bmp?";
        let lines = wrap_path(text, w);
        assert!(lines.len() > 1 && lines.iter().all(|l| w(l) <= MAX_LINE), "{lines:?}");
        assert_eq!(lines.concat().replace(' ', ""), text.replace(' ', ""));
        assert_eq!(wrap_path("Save changes to untitled?", w), vec!["Save changes to untitled?"]);
        // Notepad's question: a line break starts a line, an empty line stays.
        assert_eq!(wrap_path("has changed.\n\nDo you want", w), vec!["has changed.", "", "Do you want"]);
    }
}
