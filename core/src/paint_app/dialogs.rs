//! Paint's small dialogs, laid out from Windows 98's own templates in MSPAINT.EXE (notes §6,
//! `files/win98/resources.txt`; dialog units of MS Sans Serif 8: x * 3 / 2, y * 13 / 8 pixels,
//! the client at (3, 22) in the window): Flip and Rotate (112), Custom Zoom (108) and Attributes
//! (105, with Width and Height in pixels; its other units, black and white and transparency are
//! grayed: not built). The About box is the shell's (`shell_about`), as the other programs'.

use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, ButtonLook, Frame, TitleButton};

/// Which dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    FlipRotate,
    CustomZoom,
    Attributes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ok,
    Cancel,
    Default,
    Close,
    /// A radio button, by its index in the dialog's list.
    Radio(usize),
    /// Attributes' Width (0) and Height (1).
    Field(usize),
}

/// What the dialog answers when OK is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    FlipHorizontal,
    FlipVertical,
    /// Rotate by 90, 180 or 270 degrees (clockwise, as 98's).
    Rotate(i32),
    Zoom(i32),
    Size(i32, i32),
}

/// A control of a template: its place in dialog units and its label.
struct Control {
    at: (i32, i32, i32, i32),
    label: &'static str,
}

const fn c(x: i32, y: i32, w: i32, h: i32, label: &'static str) -> Control {
    Control { at: (x, y, w, h), label }
}

// Dialog 112: the group, the three choices, the three angles.
const FLIP_GROUP: Control = c(7, 7, 127, 94, "Flip or rotate");
const FLIP_RADIOS: [Control; 6] = [
    c(13, 20, 77, 9, "&Flip horizontal"),
    c(13, 33, 72, 9, "Flip &vertical"),
    c(13, 46, 72, 9, "&Rotate by angle"),
    c(49, 60, 30, 10, "&90\u{b0}"),
    c(49, 73, 31, 10, "&180\u{b0}"),
    c(49, 86, 33, 10, "&270\u{b0}"),
];
// Dialog 108.
const ZOOM_GROUP: Control = c(7, 20, 127, 57, "Zoom to");
const ZOOM_RADIOS: [Control; 5] =
    [c(13, 38, 33, 10, "&100%"), c(13, 57, 33, 10, "&200%"), c(56, 38, 33, 10, "&400%"), c(56, 57, 33, 10, "&600%"), c(94, 38, 33, 10, "&800%")];
const ZOOMS: [i32; 5] = [1, 2, 4, 6, 8];
// Dialog 105.
const ATTR_GROUPS: [Control; 3] = [c(7, 48, 154, 28, "Units"), c(7, 80, 154, 28, "Colors"), c(7, 112, 154, 48, "Transparency")];
const ATTR_RADIOS: [Control; 5] =
    [c(13, 60, 34, 10, "&Inches"), c(63, 60, 27, 10, "C&m"), c(105, 60, 30, 10, "&Pixels"), c(13, 92, 64, 10, "&Black and white"), c(105, 92, 34, 10, "Co&lors")];
const ATTR_FIELDS: [(Control, Control); 2] = [(c(13, 34, 22, 10, "&Width:"), c(42, 32, 32, 12, "")), (c(92, 34, 22, 10, "&Height:"), c(123, 32, 32, 12, ""))];

/// A place in dialog units to window pixels.
fn px(x: i32, y: i32, w: i32, h: i32) -> Rect {
    let (x0, y0) = ((x * 3 + 1) / 2, (y * 13 + 4) / 8);
    let (x1, y1) = (((x + w) * 3 + 1) / 2, ((y + h) * 13 + 4) / 8);
    Rect::new(window::FRAME + x0, window::CLIENT_Y + y0, x1 - x0, y1 - y0)
}

fn rect_of(ctl: &Control) -> Rect {
    px(ctl.at.0, ctl.at.1, ctl.at.2, ctl.at.3)
}

pub struct PaintDialog {
    pub kind: Kind,
    era: Era,
    /// The chosen radio button of each group (Flip: 0..3 and the angle 3..6; Zoom: 0..5).
    choice: usize,
    angle: usize,
    /// Attributes' two numbers as typed.
    fields: [String; 2],
    /// Custom Zoom's "Current zoom" (percent).
    current: i32,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
}

impl PaintDialog {
    pub fn flip_rotate(era: Era) -> PaintDialog {
        Self::new(Kind::FlipRotate, era, 0, Part::Radio(0))
    }

    pub fn custom_zoom(era: Era, zoom: i32) -> PaintDialog {
        let mut d = Self::new(Kind::CustomZoom, era, ZOOMS.iter().position(|&z| z == zoom).unwrap_or(0), Part::Radio(0));
        d.current = zoom * 100;
        d.focus = Part::Radio(d.choice);
        d
    }

    pub fn attributes(era: Era, size: (i32, i32)) -> PaintDialog {
        let mut d = Self::new(Kind::Attributes, era, 0, Part::Field(0));
        d.fields = [size.0.to_string(), size.1.to_string()];
        d
    }

    fn new(kind: Kind, era: Era, choice: usize, focus: Part) -> PaintDialog {
        PaintDialog {
            kind,
            era,
            choice,
            angle: 0,
            fields: [String::new(), String::new()],
            current: 100,
            focus,
            pressed: None,
            active: true,
            keys: era.always_shows_keys(),
        }
    }

    /// The answer of OK, if what is chosen or typed makes one (Attributes: 1 to 4096 each way).
    pub fn answer(&self) -> Option<Answer> {
        match self.kind {
            Kind::FlipRotate => Some(match self.choice {
                0 => Answer::FlipHorizontal,
                1 => Answer::FlipVertical,
                _ => Answer::Rotate(90 * (self.angle as i32 + 1)),
            }),
            Kind::CustomZoom => Some(Answer::Zoom(ZOOMS[self.choice.min(4)])),
            Kind::Attributes => {
                let n = |s: &String| s.parse::<i32>().ok().filter(|v| (1..=super::settings::MAX_SIDE).contains(v));
                Some(Answer::Size(n(&self.fields[0])?, n(&self.fields[1])?))
            }
        }
    }

    fn radios(&self) -> &'static [Control] {
        match self.kind {
            Kind::FlipRotate => &FLIP_RADIOS,
            Kind::CustomZoom => &ZOOM_RADIOS,
            Kind::Attributes => &ATTR_RADIOS,
        }
    }

    fn radio_on(&self, i: usize) -> bool {
        match self.kind {
            Kind::FlipRotate if i < 3 => i == self.choice,
            Kind::FlipRotate => i - 3 == self.angle,
            Kind::CustomZoom => i == self.choice,
            // Pixels and Colors: the only ones built.
            Kind::Attributes => i == 2 || i == 4,
        }
    }

    fn radio_enabled(&self, i: usize) -> bool {
        match self.kind {
            Kind::FlipRotate => i < 3 || self.choice == 2,
            Kind::CustomZoom => true,
            Kind::Attributes => i == 2 || i == 4,
        }
    }

    fn buttons(&self) -> Vec<(Part, Rect, &'static str)> {
        match self.kind {
            Kind::Attributes => vec![
                (Part::Ok, px(176, 7, 50, 14), "OK"),
                (Part::Cancel, px(176, 24, 50, 14), "Cancel"),
                (Part::Default, px(176, 41, 50, 14), "&Default"),
            ],
            _ => vec![(Part::Ok, px(142, 7, 50, 14), "OK"), (Part::Cancel, px(142, 24, 50, 14), "Cancel")],
        }
    }

    fn choose(&mut self, i: usize) {
        if !self.radio_enabled(i) {
            return;
        }
        match self.kind {
            Kind::FlipRotate if i >= 3 => self.angle = i - 3,
            Kind::FlipRotate | Kind::CustomZoom => self.choice = i,
            Kind::Attributes => {}
        }
    }
}

impl Form for PaintDialog {
    type Part = Part;

    fn title(&self) -> &str {
        match self.kind {
            Kind::FlipRotate => "Flip and Rotate",
            Kind::CustomZoom => "Custom Zoom",
            Kind::Attributes => "Attributes",
        }
    }

    fn size(&self) -> (i32, i32) {
        let (w, h) = match self.kind {
            Kind::FlipRotate => (200, 107),
            Kind::CustomZoom => (200, 83),
            Kind::Attributes => (234, 166),
        };
        let r = px(0, 0, w, h);
        (r.w + 2 * window::FRAME, r.h + window::CLIENT_Y + window::FRAME)
    }

    fn layout(&mut self, _: &Fonts) {}

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let col = &theme.colors;
        let close = ButtonLook {
            button: TitleButton::Close,
            rect: window::title_button_rect(self.size().0, TitleButton::Close),
            pressed: self.pressed == Some(Part::Close),
            enabled: true,
        };
        window::paint_frame(fb, theme, fonts, &Frame { era: self.era, title: self.title(), active: self.active, icon: None, buttons: &[close] });
        let font = fonts.regular;
        let groups: &[Control] = match self.kind {
            Kind::FlipRotate => std::slice::from_ref(&FLIP_GROUP),
            Kind::CustomZoom => std::slice::from_ref(&ZOOM_GROUP),
            Kind::Attributes => &ATTR_GROUPS,
        };
        for g in groups {
            crate::properties::group_box(fb, col, font, rect_of(g), g.label, self.keys);
        }
        let label = |fb: &mut Framebuffer, x: i32, y: i32, text: &str, enabled: bool| {
            if enabled {
                font.draw_label(fb, (x, y), text, i32::MAX, col.text, self.keys);
            } else {
                crate::dialog::grayed_label(fb, font, col, (x, y), text, false);
            }
        };
        for (i, ctl) in self.radios().iter().enumerate() {
            let r = rect_of(ctl);
            let (x, y) = (r.x, r.y + (r.h - 12) / 2);
            let enabled = self.radio_enabled(i);
            let on = self.radio_on(i);
            let rows: &[&str] = if crate::dialog::luna_option(fb, col, x, y, on, false, enabled) {
                &[]
            } else if on {
                crate::dialog::OPTION_ON
            } else {
                crate::dialog::OPTION_OFF
            };
            crate::dialog::art(fb, rows, x, y, |b| match b {
                b'g' => Some(col.shadow),
                b'#' => Some(col.dark_shadow),
                b'W' => Some(if enabled && self.pressed != Some(Part::Radio(i)) { col.highlight } else { col.face }),
                b'l' => Some(col.light),
                _ => None,
            });
            if on {
                let dot = if enabled { col.text } else { col.shadow };
                fb.fill(Rect::new(x + 4, y + 5, 4, 2), dot);
                fb.fill(Rect::new(x + 5, y + 4, 2, 4), dot);
            }
            let tx = crate::dialog::luna_label_x(col, r.x, true, r.x + 17);
            label(fb, tx, r.y + (r.h - font.height) / 2, ctl.label, enabled);
            if self.focus == Part::Radio(i) && self.active {
                let w = font.measure_label(ctl.label);
                dotted_focus(fb, Rect::new(tx - 2, r.y + (r.h - font.height) / 2 - 1, w + 4, font.height + 2), col.text);
            }
        }
        match self.kind {
            Kind::CustomZoom => {
                let r = px(13, 7, 47, 7);
                font.draw(fb, r.x, r.y - 2, "Current zoom:", col.text);
                let v = px(61, 7, 49, 9);
                let t = format!("{}%", self.current);
                font.draw(fb, v.right() - font.measure(&t), v.y - 1, &t, col.text);
            }
            Kind::Attributes => {
                for (k, line) in ["File last saved:\tNot Available", "Size on disk:\tNot Available"].iter().enumerate() {
                    let r = px(13, 7 + 10 * k as i32, 144, 8);
                    let (a, b) = line.split_once('\t').unwrap();
                    font.draw(fb, r.x, r.y - 2, a, col.text);
                    font.draw(fb, r.x + 96, r.y - 2, b, col.text);
                }
                for (k, (lab, field)) in ATTR_FIELDS.iter().enumerate() {
                    let l = rect_of(lab);
                    label(fb, l.x, l.y, lab.label, true);
                    let f = rect_of(field);
                    fb.frame(f, col.shadow, col.highlight);
                    fb.frame(f.inset(1, 1, 1, 1), col.dark_shadow, col.light);
                    fb.fill(f.inset(2, 2, 2, 2), 0xFFFF_FFFF);
                    let tx = f.x + 4;
                    font.draw(fb, tx, f.y + 3, &self.fields[k], col.text);
                    if self.focus == Part::Field(k) && self.active {
                        fb.vline(tx + font.measure(&self.fields[k]), f.y + 3, font.height, col.text);
                    }
                }
                let t = px(13, 124, 126, 10);
                crate::properties::check_box(fb, col, t.x, t.y + (t.h - 13) / 2, false, false, false);
                label(fb, crate::dialog::luna_label_x(col, t.x, false, t.x + 16), t.y + (t.h - font.height) / 2, "Use &Transparent background color", false);
                let s = px(33, 138, 73, 14);
                crate::dialog::push_button(fb, theme, font, s, "Select &Color...", false, false, false, false, self.keys);
            }
            Kind::FlipRotate => {}
        }
        let default = self.focus_button();
        for (part, r, text) in self.buttons() {
            crate::dialog::push_button(fb, theme, font, r, text, part == default, self.pressed == Some(part), self.focus == part && self.active, true, self.keys);
        }
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        match part {
            Part::Close => Some(window::title_button_rect(self.size().0, TitleButton::Close)),
            Part::Radio(i) => self.radios().get(i).map(rect_of),
            Part::Field(k) => ATTR_FIELDS.get(k).filter(|_| self.kind == Kind::Attributes).map(|(_, f)| rect_of(f)),
            _ => self.buttons().into_iter().find(|b| b.0 == part).map(|b| b.1),
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let mut parts: Vec<Part> = self.buttons().into_iter().map(|b| b.0).collect();
        parts.push(Part::Close);
        parts.extend((0..self.radios().len()).map(Part::Radio));
        if self.kind == Kind::Attributes {
            parts.extend([Part::Field(0), Part::Field(1)]);
        }
        parts.into_iter().find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Radio(i) => self.radio_enabled(i),
            _ => true,
        }
    }

    fn focus(&self) -> Part {
        self.focus
    }

    fn set_focus(&mut self, part: Part) {
        if self.enabled(part) && !matches!(part, Part::Close) {
            self.focus = part;
        }
    }

    fn tab_stops(&self) -> Vec<Part> {
        let mut v = Vec::new();
        match self.kind {
            Kind::FlipRotate => {
                v.push(Part::Radio(self.choice));
                if self.choice == 2 {
                    v.push(Part::Radio(3 + self.angle));
                }
            }
            Kind::CustomZoom => v.push(Part::Radio(self.choice)),
            Kind::Attributes => v.extend([Part::Field(0), Part::Field(1)]),
        }
        v.extend(self.buttons().into_iter().map(|b| b.0));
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
        match self.focus {
            Part::Cancel | Part::Default => self.focus,
            _ => Part::Ok,
        }
    }

    fn escape(&self) -> Part {
        Part::Cancel
    }

    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        if let Part::Field(k) = self.focus {
            if key == Key::Other(0x08) {
                self.fields[k].pop();
                return Some(Vec::new());
            }
            return None;
        }
        let Part::Radio(i) = self.focus else { return None };
        // The arrows go round a group's buttons, choosing as they go (Windows' radio buttons).
        let group: Vec<usize> = match self.kind {
            Kind::FlipRotate if i < 3 => (0..3).collect(),
            Kind::FlipRotate => (3..6).collect(),
            _ => (0..self.radios().len()).collect(),
        };
        let at = group.iter().position(|&g| g == i)?;
        let next = match key {
            Key::Down | Key::Right => group[(at + 1) % group.len()],
            Key::Up | Key::Left => group[(at + group.len() - 1) % group.len()],
            _ => return None,
        };
        self.choose(next);
        self.focus = Part::Radio(next);
        Some(Vec::new())
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let up = ch.to_ascii_uppercase();
        let matches = |label: &str| {
            let (text, key) = crate::text::split_access_key(label);
            key.and_then(|k| text.chars().nth(k)).is_some_and(|c| c.to_ascii_uppercase() == up)
        };
        if let Some(i) = self.radios().iter().position(|c| matches(c.label)) {
            if self.radio_enabled(i) {
                self.choose(i);
                self.focus = Part::Radio(i);
            }
            return Vec::new();
        }
        if self.kind == Kind::Attributes
            && let Some(k) = ATTR_FIELDS.iter().position(|(l, _)| matches(l.label))
        {
            self.focus = Part::Field(k);
            return Vec::new();
        }
        if let Some((part, _, _)) = self.buttons().into_iter().find(|b| matches(b.2)) {
            return vec![Effect::Activate(part)];
        }
        Vec::new()
    }

    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if let Part::Field(k) = self.focus {
            if ch.is_ascii_digit() && self.fields[k].len() < 4 {
                self.fields[k].push(ch);
            }
            return Vec::new();
        }
        self.access(ch)
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::Radio(_) => Vec::new(),
            p => vec![Effect::Activate(p)],
        }
    }

    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        let Some(part) = part else { return Press::Nothing };
        match part {
            Part::Radio(i) => {
                if self.radio_enabled(i) {
                    self.choose(i);
                    self.focus = Part::Radio(i);
                }
                Press::Done
            }
            Part::Field(k) => {
                self.focus = Part::Field(k);
                Press::Done
            }
            _ => {
                self.set_focus(part);
                Press::Hold(part)
            }
        }
    }
}

impl PaintDialog {
    /// The button Enter presses (drawn with the thick frame): the focused one, else OK.
    fn focus_button(&self) -> Part {
        match self.focus {
            Part::Cancel | Part::Default => self.focus,
            _ => Part::Ok,
        }
    }

    /// Attributes' Default: 98's first picture size, 400 x 300.
    pub fn default_size(&mut self) {
        self.fields = [super::PICTURE_SIZE.0.to_string(), super::PICTURE_SIZE.1.to_string()];
    }
}

/// View > View Bitmap (Ctrl+F): the picture alone over the whole screen, in the middle of the
/// desktop's color (`view-bitmap`: teal on 98, not black), until a click or a key.
pub struct BitmapView {
    pub picture: super::picture::Picture,
    /// The screen at 1x.
    pub screen: (i32, i32),
}

impl Form for BitmapView {
    type Part = ();

    fn title(&self) -> &str {
        "Paint"
    }
    fn size(&self) -> (i32, i32) {
        self.screen
    }
    fn layout(&mut self, _: &Fonts) {}
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, _: &Fonts) {
        fb.fill(Rect::new(0, 0, fb.width, fb.height), theme.colors.desktop);
        let p = &self.picture;
        let (x0, y0) = ((self.screen.0 - p.w) / 2, (self.screen.1 - p.h) / 2);
        for y in 0..p.h {
            for x in 0..p.w {
                fb.set(x0 + x, y0 + y, p.px[(y * p.w + x) as usize] | 0xFF00_0000);
            }
        }
    }
    fn rect(&self, _: ()) -> Option<Rect> {
        None
    }
    fn hit(&self, _: i32, _: i32) -> Option<()> {
        Some(())
    }
    fn enabled(&self, _: ()) -> bool {
        true
    }
    fn focus(&self) {}
    fn set_focus(&mut self, _: ()) {}
    fn tab_stops(&self) -> Vec<()> {
        Vec::new()
    }
    fn set_pressed(&mut self, _: Option<()>) {}
    fn show_keys(&mut self) {}
    fn enter(&self) {}
    fn escape(&self) {}
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<()>>> {
        (key != Key::Modifier).then(|| vec![Effect::Close])
    }
    fn typed(&mut self, _: char) -> Vec<Effect<()>> {
        Vec::new()
    }
    fn access(&mut self, _: char) -> Vec<Effect<()>> {
        vec![Effect::Close]
    }
    fn space(&mut self) -> Vec<Effect<()>> {
        vec![Effect::Close]
    }
    fn press(&mut self, _: Option<()>, _: i32, _: i32) -> Press<()> {
        Press::Done
    }
    fn release(&mut self, _: ()) -> Vec<Effect<()>> {
        vec![Effect::Close]
    }
    fn button(&mut self, _: crate::kit::Button, down: bool, _: i32, _: i32) -> Vec<Effect<()>> {
        if down { vec![Effect::Close] } else { Vec::new() }
    }
}

/// Windows' dotted focus rectangle.
fn dotted_focus(fb: &mut Framebuffer, r: Rect, color: u32) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialogs_are_as_big_as_98s_templates_and_answer() {
        let a = PaintDialog::attributes(Era::Win98, (640, 480));
        assert_eq!(a.size(), (357, 295), "98's Attributes window, measured");
        assert_eq!(a.answer(), Some(Answer::Size(640, 480)));
        let mut f = PaintDialog::flip_rotate(Era::Win98);
        assert_eq!(f.answer(), Some(Answer::FlipHorizontal));
        f.choose(4);
        assert_eq!(f.answer(), Some(Answer::FlipHorizontal), "the angles are grayed until Rotate is chosen");
        f.choose(2);
        f.choose(4);
        assert_eq!(f.answer(), Some(Answer::Rotate(180)));
        let mut z = PaintDialog::custom_zoom(Era::Win98, 6);
        assert_eq!(z.answer(), Some(Answer::Zoom(6)));
        z.key(Key::Down, Mods::default());
        assert_eq!(z.answer(), Some(Answer::Zoom(8)));
        let mut a = PaintDialog::attributes(Era::Win98, (10, 10));
        a.key(Key::Other(0x08), Mods::default());
        a.key(Key::Other(0x08), Mods::default());
        assert_eq!(a.answer(), None, "an empty width answers nothing");
        a.typed('9');
        a.typed('x');
        assert_eq!(a.answer(), Some(Answer::Size(9, 10)));
        a.default_size();
        assert_eq!(a.answer(), Some(Answer::Size(400, 300)));
    }
}
