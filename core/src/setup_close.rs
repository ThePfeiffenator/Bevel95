//! Bevel95 Setup closes the copy's open programs before Update or Remove, after asking (the owner,
//! 2026-12-03: "Can't the installer just force quit the current bevel95 with a warning and
//! confirmation before updating?"). One window, drawn as Setup's own pages are (the look's frame,
//! plain text, push buttons; no classic Windows had it, so its words and layout are PROVISIONAL), in
//! three steps:
//! - **Ask**: which programs are open, that Setup closes them, that unsaved work should be saved
//!   first; OK closes them and goes on, Cancel leaves everything as it is.
//! - **Waiting**: Setup asked each program to close (as its own close box would) and waits; a
//!   program that asks whether to save is answered there by the person, and Setup waits for that.
//!   Stop Waiting goes on at once.
//! - **End now**: what still runs did not close: Yes ends it (unsaved work in it is lost), No (the
//!   default) leaves it open.
//!
//! The Windows side (`platform/win/src/setup_close.rs`) finds the programs, closes them and waits.

use crate::dialog::{self, TitleButtons};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{self, Effect, Key, Mods, Press};
use crate::text::{Font, Fonts, split_access_key};
use crate::theme::{Era, Theme};

/// What Setup is about to do once the programs are closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Update,
    Remove,
}

/// Which step shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Which programs are open; OK closes them, Cancel leaves everything as it is.
    Ask,
    /// Waiting for them to close; Stop Waiting goes on.
    Waiting,
    /// They did not close: Yes ends them, No leaves them.
    EndNow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleClose,
    /// OK (Ask) or Yes (End now).
    Go,
    /// Cancel (Ask), Stop Waiting (Waiting) or No (End now).
    Stay,
}

pub const TITLE: &str = concat!(crate::product_name!(), " Setup");
const WIDTH: i32 = 344;
const TEXT_X: i32 = 14;
const TEXT_Y: i32 = 32;
/// The programs' names stand set in under the text.
const NAME_X: i32 = TEXT_X + 16;
const BUTTON: (i32, i32) = (75, 23);

/// The window's state.
#[derive(Clone, Debug)]
pub struct Closing {
    pub job: Job,
    pub step: Step,
    /// The programs' plain names (Paint, Notepad, ...), one a line.
    pub names: Vec<String>,
    pub era: Era,
    pub focus: Part,
    pub pressed: Option<Part>,
    /// Access keys underlined and focus shown (95 and 98 always; 2000 after a key).
    pub keys: bool,
}

impl Closing {
    /// The first step, asking about `names`, drawn in `era`.
    pub fn new(job: Job, names: Vec<String>, era: Era) -> Closing {
        Closing { job, step: Step::Ask, names, era, focus: Part::Go, pressed: None, keys: era.always_shows_keys() }
    }

    /// Goes to `step` with the programs still open; the focus on the step's default button (No
    /// when asking to end programs: nothing is ended by a stray Enter).
    pub fn show(&mut self, step: Step, names: Vec<String>) {
        self.step = step;
        self.names = names;
        self.focus = if step == Step::Ask { Part::Go } else { Part::Stay };
        self.pressed = None;
    }

    /// The step's buttons: (part, label), left to right.
    pub fn buttons(&self) -> Vec<(Part, &'static str)> {
        match self.step {
            Step::Ask => vec![(Part::Go, "OK"), (Part::Stay, "Cancel")],
            Step::Waiting => vec![(Part::Stay, "&Stop Waiting")],
            Step::EndNow => vec![(Part::Go, "&Yes"), (Part::Stay, "&No")],
        }
    }

    /// The words above the names and the paragraphs under them.
    pub fn words(&self) -> (&'static str, Vec<&'static str>) {
        let one = self.names.len() == 1;
        let (update, remove) = (self.job == Job::Update, self.job == Job::Remove);
        match self.step {
            Step::Ask => (
                match (one, update) {
                    (true, true) => concat!("This program of ", crate::product_name!(), " is open. Setup closes it before it updates ", crate::product_name!(), ":"),
                    (true, false) => concat!("This program of ", crate::product_name!(), " is open. Setup closes it before it removes ", crate::product_name!(), ":"),
                    (false, true) => concat!("These programs of ", crate::product_name!(), " are open. Setup closes them before it updates ", crate::product_name!(), ":"),
                    (false, false) => concat!("These programs of ", crate::product_name!(), " are open. Setup closes them before it removes ", crate::product_name!(), ":"),
                },
                if one {
                    vec!["If you have unsaved work in it, save it first.", "To close it and continue, click OK. To leave everything as it is, click Cancel."]
                } else {
                    vec!["If you have unsaved work in them, save it first.", "To close them and continue, click OK. To leave everything as it is, click Cancel."]
                },
            ),
            Step::Waiting => (
                if one { "Setup is waiting for this program to close:" } else { "Setup is waiting for these programs to close:" },
                vec![if one { "If it asks whether to save your work, answer it there." } else { "If a program asks whether to save your work, answer it there." }],
            ),
            Step::EndNow => (
                if one { "This program did not close:" } else { "These programs did not close:" },
                match (one, remove) {
                    (true, false) => vec![
                        "End it now? Unsaved work in it is lost.",
                        "To end it, click Yes. To leave it open, click No: it keeps its old version until you close it and run this Setup again.",
                    ],
                    (false, false) => vec![
                        "End them now? Unsaved work in them is lost.",
                        "To end them, click Yes. To leave them open, click No: they keep their old version until you close them and run this Setup again.",
                    ],
                    (true, true) => vec!["End it now? Unsaved work in it is lost.", "To end it, click Yes. To leave it open, click No: then nothing is removed."],
                    (false, true) => {
                        vec!["End them now? Unsaved work in them is lost.", "To end them, click Yes. To leave them open, click No: then nothing is removed."]
                    }
                },
            ),
        }
    }
}

/// Where everything goes, at 1x.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosingLayout {
    pub height: i32,
    /// Each line of text with its left edge.
    pub lines: Vec<(i32, String)>,
    pub parts: Vec<(Part, Rect)>,
}

impl ClosingLayout {
    pub fn rect(&self, part: Part) -> Option<Rect> {
        self.parts.iter().find(|(p, _)| *p == part).map(|&(_, r)| r)
    }
}

pub fn layout(c: &Closing, font: &Font) -> ClosingLayout {
    let wrap = |text: &str, x: i32| dialog::wrap(font, text, WIDTH - x - TEXT_X).into_iter().map(move |l| (x, l));
    let (before, after) = c.words();
    let mut lines: Vec<(i32, String)> = wrap(before, TEXT_X).collect();
    lines.push((TEXT_X, String::new()));
    for name in &c.names {
        lines.extend(wrap(name, NAME_X));
    }
    for paragraph in after {
        lines.push((TEXT_X, String::new()));
        lines.extend(wrap(paragraph, TEXT_X));
    }
    let buttons_y = TEXT_Y + lines.len() as i32 * font.height + 16;
    let mut parts = vec![(Part::TitleClose, dialog::title_button_rects(WIDTH).1)];
    // Right-aligned as Setup's own buttons, each as wide as its words need (75 at least).
    let mut x = WIDTH - 10;
    for (part, label) in c.buttons().into_iter().rev() {
        let w = (font.measure_label(label) + 24).max(BUTTON.0);
        x -= w;
        parts.push((part, Rect::new(x, buttons_y, w, BUTTON.1)));
        x -= 6;
    }
    ClosingLayout { height: buttons_y + BUTTON.1 + 12, lines, parts }
}

pub fn paint(fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, c: &Closing, l: &ClosingLayout) {
    let font = fonts.regular;
    let held = |part: Part| c.pressed == Some(part);
    let buttons = TitleButtons { help: None, close: l.rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))) };
    dialog::window_frame(fb, theme, fonts, c.era, TITLE, &buttons);
    for (i, (x, line)) in l.lines.iter().enumerate() {
        font.draw(fb, *x, TEXT_Y + i as i32 * font.height, line, theme.colors.text);
    }
    // The default button is framed unless another button has the focus.
    let framed = if c.focus == Part::TitleClose { c.default_button() } else { c.focus };
    for (part, label) in c.buttons() {
        if let Some(r) = l.rect(part) {
            dialog::push_button(fb, theme, font, r, label, framed == part, held(part), c.focus == part && c.keys, true, c.keys);
        }
    }
}

impl Closing {
    /// The button Enter presses when no button has the focus: OK when asking, else Stay (Stop
    /// Waiting, No).
    fn default_button(&self) -> Part {
        if self.step == Step::Ask { Part::Go } else { Part::Stay }
    }
}

/// The window as a window of the control kit.
#[derive(Clone, Debug)]
pub struct ClosingWindow {
    pub closing: Closing,
    pub layout: ClosingLayout,
}

impl ClosingWindow {
    pub fn new(closing: Closing, font: &Font) -> ClosingWindow {
        let layout = layout(&closing, font);
        ClosingWindow { closing, layout }
    }
}

/// Whether `label`'s access key is `ch`.
fn has_key(label: &str, ch: char) -> bool {
    let (text, at) = split_access_key(label);
    at.and_then(|k| text.chars().nth(k)).is_some_and(|c| c.eq_ignore_ascii_case(&ch))
}

impl kit::Form for ClosingWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.layout.height)
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.layout = layout(&self.closing, fonts.regular);
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        paint(fb, theme, fonts, &self.closing, &self.layout);
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        self.layout.parts.iter().find(|(_, r)| r.contains(x, y)).map(|&(p, _)| p)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        self.layout.rect(part)
    }
    fn enabled(&self, part: Part) -> bool {
        part == Part::TitleClose || self.closing.buttons().iter().any(|&(p, _)| p == part)
    }
    fn focus(&self) -> Part {
        self.closing.focus
    }
    fn set_focus(&mut self, part: Part) {
        self.closing.focus = part;
    }
    fn tab_stops(&self) -> Vec<Part> {
        self.closing.buttons().into_iter().map(|(p, _)| p).collect()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.closing.pressed = part;
    }
    fn show_keys(&mut self) {
        self.closing.keys = true;
    }
    fn enter(&self) -> Part {
        match self.closing.focus {
            Part::TitleClose => self.closing.default_button(),
            f => f,
        }
    }
    fn escape(&self) -> Part {
        Part::Stay
    }
    fn key(&mut self, key: Key, _mods: Mods) -> Option<Vec<Effect<Part>>> {
        // The arrows move between the buttons, as in Windows' message boxes.
        let stops = self.tab_stops();
        let at = stops.iter().position(|&p| p == self.closing.focus)?;
        let next = match key {
            Key::Left | Key::Up => at.checked_sub(1)?,
            Key::Right | Key::Down => (at + 1 < stops.len()).then_some(at + 1)?,
            _ => return None,
        };
        self.closing.focus = stops[next];
        Some(Vec::new())
    }
    /// No text fields: a letter is an access key, with or without Alt.
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if ch.is_alphanumeric() { self.access(ch) } else { Vec::new() }
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match self.closing.buttons().into_iter().find(|(_, label)| has_key(label, ch)) {
            Some((part, _)) => {
                self.closing.focus = part;
                vec![Effect::Activate(part)]
            }
            None => Vec::new(),
        }
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.closing.focus {
            Part::TitleClose => Vec::new(),
            f => vec![Effect::Activate(f)],
        }
    }
    fn press(&mut self, part: Option<Part>, _x: i32, _y: i32) -> Press<Part> {
        match part {
            Some(Part::TitleClose) => Press::Hold(Part::TitleClose),
            Some(p) if self.enabled(p) => {
                self.closing.focus = p;
                Press::Hold(p)
            }
            _ => Press::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Controller, Form};

    fn font() -> Font {
        Font::parse(include_str!("../tests/fixtures/ms-sans-serif-11px.font")).unwrap()
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    /// The first step names the open programs, says they will be closed and that unsaved work
    /// should be saved first; OK (Enter) closes them, Cancel (Esc) leaves everything.
    #[test]
    fn the_question_names_the_programs_and_asks_to_save_first() {
        let mut w = ClosingWindow::new(Closing::new(Job::Update, names(&["Notepad", "Paint"]), Era::Win98), &font());
        let mut c = Controller::default();
        let text: Vec<&str> = w.layout.lines.iter().map(|(_, l)| l.as_str()).collect();
        let all = text.join(" ");
        assert!(all.contains("Setup closes them before it updates Bevel95:"), "{all}");
        assert!(all.contains("save it first") && all.contains("click OK") && all.contains("click Cancel"), "{all}");
        let notepad = w.layout.lines.iter().find(|(_, l)| l == "Notepad").unwrap();
        assert_eq!(notepad.0, NAME_X, "the names set in, one a line");
        assert!(w.layout.lines.iter().any(|(_, l)| l == "Paint"));
        assert_eq!(w.closing.buttons(), [(Part::Go, "OK"), (Part::Stay, "Cancel")]);
        assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Go)]);
        assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Stay)]);
        // One program: the words say "it"; Remove says so.
        let one = Closing::new(Job::Remove, names(&["Calculator"]), Era::Win95);
        let (before, after) = one.words();
        assert!(before.contains("This program") && before.contains("removes Bevel95"), "{before}");
        assert!(after.iter().any(|p| p.contains("unsaved work in it")));
        // Every line fits the window.
        for (x, line) in &w.layout.lines {
            assert!(x + font().measure(line) <= WIDTH - TEXT_X, "{line}");
        }
        let ok = w.layout.rect(Part::Go).unwrap();
        let cancel = w.layout.rect(Part::Stay).unwrap();
        assert_eq!((ok.right() + 6, ok.y, cancel.right()), (cancel.x, cancel.y, WIDTH - 10), "OK and Cancel at the right, as Setup's");
    }

    /// Waiting: one button, Stop Waiting (Enter, Esc, S); the words say to answer a program's own
    /// question there.
    #[test]
    fn waiting_says_to_answer_a_programs_question() {
        let mut closing = Closing::new(Job::Update, names(&["Notepad"]), Era::Win2000);
        closing.show(Step::Waiting, names(&["Notepad"]));
        let mut w = ClosingWindow::new(closing, &font());
        let mut c = Controller::default();
        let all: Vec<&str> = w.layout.lines.iter().map(|(_, l)| l.as_str()).collect();
        assert!(all.join(" ").contains("answer it there"), "{all:?}");
        assert_eq!(w.tab_stops(), [Part::Stay]);
        assert!(w.layout.rect(Part::Go).is_none());
        assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Stay)]);
        assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Stay)]);
        assert_eq!(w.access('s'), vec![Effect::Activate(Part::Stay)]);
        let stop = w.layout.rect(Part::Stay).unwrap();
        assert!(stop.w >= font().measure_label("&Stop Waiting") + 24 && stop.right() == WIDTH - 10);
    }

    /// Ending programs: the words say unsaved work is lost; No has the focus and is what Enter and
    /// Esc press, so nothing is ended without a Yes.
    #[test]
    fn ending_needs_a_yes() {
        let mut closing = Closing::new(Job::Update, names(&["Notepad", "Paint"]), Era::Win95);
        closing.show(Step::EndNow, names(&["Notepad"]));
        let mut w = ClosingWindow::new(closing, &font());
        let mut c = Controller::default();
        let (before, after) = w.closing.words();
        assert_eq!(before, "This program did not close:");
        assert!(after[0].contains("End it now? Unsaved work in it is lost."));
        assert!(after[1].contains("keeps its old version"));
        assert_eq!(w.closing.focus, Part::Stay);
        assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Stay)]);
        assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Stay)]);
        assert_eq!(w.access('n'), vec![Effect::Activate(Part::Stay)]);
        assert_eq!(w.access('y'), vec![Effect::Activate(Part::Go)]);
        // The left arrow reaches Yes; Enter then presses it.
        w.closing.focus = Part::Stay;
        c.key(&mut w, Key::Left, Mods::default());
        assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Go)]);
        // Remove: No means nothing is removed.
        let mut remove = Closing::new(Job::Remove, names(&["Notepad", "Paint"]), Era::Win95);
        remove.show(Step::EndNow, names(&["Notepad", "Paint"]));
        assert!(remove.words().1[1].ends_with("then nothing is removed."));
    }
}
