//! Bevel95 Setup: the small window a copy of Bevel95 shows on a PC where it has not been set up,
//! or when it is not the installed copy (the owner's design, 2026-11-09: one file is the
//! installer, the user decides). Bevel95's own window, drawn like the dialogs of the look it is
//! set to (Shut Down's option buttons, Taskbar Properties' check boxes and group boxes, push
//! buttons), on the control kit. No classic Windows had it, so its layout is PROVISIONAL.
//!
//! Two pages. The first asks what to do with this copy (on a first run: install it; a portable
//! copy is the portable zip since 2026-12-03). Installing goes on to a second page
//! with the things Bevel95 takes over, each with the owner's default (2026-11-17): the look,
//! the classic desktop, what the Windows key opens and Start with Windows. The window is drawn
//! in the look chosen there, as soon as it is chosen.

use crate::config::{self, WindowsKey};
use crate::dialog::{self, OPTION_OFF, OPTION_ON, TitleButtons};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{self, Effect, Key, Mods, Press};
use crate::properties;
use crate::text::{Font, Fonts, split_access_key};
use crate::theme::{BarStyle, Era, Theme};

/// Why the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupKind {
    /// Nothing set up yet on this PC.
    FirstRun,
    /// Bevel95 is installed, and this is another copy (`age`: by its build stamp, or its file's
    /// date for copies built before the stamp). `can_run`: it can run as a bar where it is (a
    /// copy as built, its programs beside it); the one file cannot, since its programs are only
    /// inside it, so it does not offer "Just run this copy" (an outside review, 2026-11-17).
    OtherCopy { age: Age, can_run: bool },
    /// The installed copy itself, started with `--setup` (to remove it).
    Installed,
}

/// Another copy against the installed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    Newer,
    Older,
    /// The same build (equal build stamps): Setup is shown because the installed copy is not
    /// whole (its art file or a program missing or other), so Update repairs it (the review of
    /// 2026-12-03, finding 8: it was offered as "Replace ... with this older copy").
    Same,
}

/// What OK does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupChoice {
    /// Copy to %LOCALAPPDATA%\Bevel95, shortcuts on the desktop, start it from there. (A portable
    /// copy is the portable zip, unzipped: Setup no longer makes one, the owner, 2026-12-03.)
    Install,
    /// Put this copy in the installed one's place.
    Update,
    /// Run this copy as it is.
    RunThisCopy,
    /// Take Bevel95 off this PC: shortcuts, Start with Windows, its folder.
    Remove,
}

/// Which page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// What to do with this copy.
    Choose,
    /// Installing: the things Bevel95 takes over.
    Questions,
    /// The closing page after a finished Install or Update (brief 125): what was done, the
    /// support line, "Support Bevel95..." and Close.
    Done(Finished),
}

/// What Setup finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finished {
    Installed,
    Updated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleClose,
    /// One of the first page's choices.
    Option(usize),
    /// One of the looks (`LOOKS`).
    Look(usize),
    Desktop,
    /// What the Windows key opens (`KEYS`).
    WindowsKey(usize),
    StartWithWindows,
    /// "Check for a new version" (brief 125).
    UpdateCheck,
    Back,
    /// OK, Next > or Install (Close on the closing page).
    Ok,
    Cancel,
    /// The closing page's "Support Bevel95..." (`about::SUPPORT_URL`).
    Support,
}

/// The answers of the second page, with the owner's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answers {
    /// The classic look (`era` in settings.txt). Under XP or 7 it stays what it was, as the Theme
    /// menu leaves it: XP and 7 run over the 2000 look whatever it says.
    pub era: Era,
    /// The bar style (`bar_style`): Classic, or Windows XP or 7 chosen as the look to start with
    /// (the owner, 2026-12-01: "The installer still doesn't list XP and 7 as options").
    pub style: BarStyle,
    /// "Show the classic desktop" (`desktop` in settings.txt).
    pub desktop: bool,
    pub windows_key: WindowsKey,
    pub start_with_windows: bool,
    /// "Check for a new version" (`update_check` in settings.txt; brief 125).
    pub update_check: bool,
}

impl Default for Answers {
    fn default() -> Answers {
        let defaults = config::Config::default();
        Answers {
            era: defaults.era,
            style: defaults.bar_style,
            desktop: defaults.desktop,
            windows_key: defaults.windows_key,
            start_with_windows: false,
            update_check: defaults.update_check,
        }
    }
}

impl Answers {
    /// `text` (a settings file) with the answers in it; everything else as it was.
    pub fn settings(&self, text: &str) -> String {
        let text = config::with_setting(text, "era", self.era.setting());
        // `bar_style` as the Theme menu writes it: only when it differs from what the file says,
        // so a classic choice adds no line to a file that never had one.
        let text = if config::parse(&text).0.bar_style != self.style {
            config::with_setting(&text, "bar_style", self.style.setting())
        } else {
            text
        };
        let text = config::with_setting(&text, "desktop", if self.desktop { "yes" } else { "no" });
        let text = config::with_setting(&text, "update_check", if self.update_check { "yes" } else { "no" });
        config::with_setting(&text, "windows_key", self.windows_key.setting())
    }

    /// The look Bevel95's own windows are drawn in with these answers: the classic look, or the
    /// 2000 look under XP and 7 (as the bar's `set_era` does).
    pub fn shown_era(&self) -> Era {
        if self.style.is_later() { Era::Win2000 } else { self.era }
    }
}

/// The name from `about` (`product_name!`), as everywhere in this window.
pub const TITLE: &str = concat!(crate::product_name!(), " Setup");
/// What a copy that is not the installed one says, and does nothing else, when any of its
/// programs is missing (a download that stopped early: the one file without its end is just the
/// bar). PROVISIONAL wording.
pub const INCOMPLETE: &str = concat!(
    "This copy of ",
    crate::product_name!(),
    " is incomplete: its other programs are missing. A download that stopped early looks like this.\n\n\
     Download it again. Nothing was changed."
);
/// What the one file says, and does nothing else, when it is the very build that is installed and
/// the installed bar is already running (the owner, 2026-11-18: the download started again showed
/// nothing). PROVISIONAL wording.
pub fn already_running(version: &str) -> String {
    format!("{} {version} is already installed and running.", crate::product_name!())
}

/// What the one file says, and does nothing else, when it is started in a folder that holds a
/// portable copy (Bevel95's own settings.txt), which earlier versions' Setup made (the owner,
/// 2026-12-03: Setup no longer makes portable copies; the portable zip does). PROVISIONAL wording.
pub const PORTABLE_COPY_HERE: &str = concat!(
    "This folder holds a portable copy of ",
    crate::product_name!(),
    ". This file does not change it.\n\nTo update a portable copy, exit ",
    crate::product_name!(),
    ", then unzip the new portable zip (from the same download page) over this folder. When Windows asks, keep your \
     own settings.txt, so your settings stay.\n\nTo install ",
    crate::product_name!(),
    " on this computer instead, start this file from another folder, such as your Downloads folder.\n\nNothing was changed."
);
/// What every companion says, and does nothing else, beside a settings.txt that cannot be read for a
/// lasting reason (access denied, a damaged file), so that it cannot tell whose it is (the fifth
/// safety review of 2026-11-18, B2: it asked the person to close a program that did not exist).
/// PROVISIONAL wording.
pub const SETTINGS_UNREADABLE: &str = concat!(
    "This folder holds a settings.txt that cannot be read, so ",
    crate::product_name!(),
    " cannot tell whether it is its own and cannot keep its settings here.\n\nPut ",
    crate::product_name!(),
    " into a folder of its own and start it there, or choose Install. Nothing was changed."
);
/// What every program of a copy says, and does nothing else, when it is started by the person
/// while the settings.txt beside the copy is held open by another program, so that it cannot be
/// read to tell whether the copy is a portable one (the fourth safety review of 2026-11-18, B1
/// and C2): it then ends before Setup compares anything, writing nothing. `SETTINGS_IN_USE`
/// without its "or choose Install" (no Setup window is shown here). PROVISIONAL wording.
pub const SETTINGS_IN_USE_AT_START: &str = concat!(
    "This folder holds a settings.txt that another program has open just now, so ",
    crate::product_name!(),
    " cannot tell whether it is its own.\n\nClose that program and start ",
    crate::product_name!(),
    " again. Nothing was changed."
);
const START_LABEL: &str = concat!("&Start ", crate::product_name!(), " when Windows starts");
const DESKTOP_LABEL: &str = "Show the classic &desktop";
/// The check for a new version (brief 125), ticked.
const UPDATE_LABEL: &str = "Check for a &new version";
const QUESTIONS: &str = concat!(
    "Choose how ",
    crate::product_name!(),
    " looks and what it does."
);
/// Under the questions, above the buttons: one note for all of them (the owner, 2026-12-01: "we
/// need a note there near the options saying it can be changed anytime later in the settings").
pub const NOTE: &str = concat!("You can change all of this at any time in ", crate::product_name!(), " Settings.");
const LOOK_GROUP: &str = "Look";
const KEY_GROUP: &str = "The Windows key opens";
/// The looks, in the Theme menu's order (`theme::LOOKS`): the three classic ones in the group's
/// first row, Windows XP and 7 in its second, under the first two.
pub const LOOKS: [(Era, BarStyle, &str); 5] = [
    (Era::Win95, BarStyle::Classic, "Windows 9&5"),
    (Era::Win98, BarStyle::Classic, "Windows 9&8"),
    (Era::Win2000, BarStyle::Classic, "Windows &2000"),
    (Era::Win2000, BarStyle::Xp, "Windows &XP"),
    (Era::Win2000, BarStyle::Seven, "Windows &7"),
];
/// How many looks stand in one row of the group.
const LOOKS_PER_ROW: usize = 3;
/// What the Windows key can open.
pub const KEYS: [(WindowsKey, &str); 2] =
    [(WindowsKey::Find, "&Quick Search, to find programs by typing"), (WindowsKey::Start, "The Start &menu")];
const WIDTH: i32 = 344;
const TEXT_X: i32 = 14;
const TEXT_Y: i32 = 32;
const OPTION_X: i32 = 18;
const ROW: i32 = 20;
const CHECK_X: i32 = 20;
const GROUP_X: i32 = 10;
/// The step between the looks' option buttons, side by side in their group.
const LOOK_STEP: i32 = 100;
const BUTTON: (i32, i32) = (75, 23);

/// The window's state.
#[derive(Clone, Debug)]
pub struct Setup {
    pub kind: SetupKind,
    pub page: Page,
    pub choice: usize,
    /// The second page's answers; `answers.era` is also the look the window is drawn in.
    pub answers: Answers,
    pub focus: Part,
    pub pressed: Option<Part>,
    /// Access keys underlined and focus shown (95 and 98 always; 2000 after a key).
    pub keys: bool,
    /// The questions asked after the installer has put the files in place (`after_install`, 0.1.12:
    /// the installer is Inno Setup, decisions.md "The installer is Inno Setup"): nothing is left to
    /// cancel or go back to, so the page has one button, OK, and Esc or the title's X take the
    /// answers as they stand.
    pub after_install: bool,
}

impl Setup {
    /// In the Windows 95 look (a first run: nothing is set yet).
    pub fn new(kind: SetupKind) -> Setup {
        Setup::in_look(kind, Answers::default().era)
    }

    /// Drawn in `era` (the installed copy's look, for an update or Remove).
    pub fn in_look(kind: SetupKind, era: Era) -> Setup {
        Setup {
            kind,
            page: Page::Choose,
            choice: 0,
            answers: Answers { era, ..Answers::default() },
            // A page that states what happens has no option button: the focus on its button.
            focus: if Setup::single(kind) { Part::Ok } else { Part::Option(0) },
            pressed: None,
            keys: era.always_shows_keys(),
            after_install: false,
        }
    }

    /// The first-run questions alone, after the installer has put the files in place (`--finish-install`):
    /// the second page with OK only (no < Back, no Cancel: the files are installed already, and the
    /// answers as they stand are taken however the window is closed). Drawn in `era` (a first run:
    /// the defaults' look).
    pub fn after_install(era: Era) -> Setup {
        let mut s = Setup { page: Page::Questions, after_install: true, ..Setup::in_look(SetupKind::FirstRun, era) };
        s.focus = Part::Look(s.look_index());
        s
    }

    /// The closing page after `finished`, drawn in `era` (the installed copy's look).
    pub fn finished(finished: Finished, era: Era) -> Setup {
        Setup { page: Page::Done(finished), focus: Part::Ok, ..Setup::in_look(SetupKind::Installed, era) }
    }

    /// Whether `kind`'s first page offers one thing only (a first run: Install; the installed
    /// copy's own `--setup`: Remove). Such a page is a plain statement of what happens, with no
    /// option button (the owner, 2026-12-03: "It's not really an option anymore").
    fn single(kind: SetupKind) -> bool {
        matches!(kind, SetupKind::FirstRun | SetupKind::Installed)
    }

    /// Whether the first page shows its choices as option buttons (more than one).
    pub fn shows_choices(&self) -> bool {
        !Setup::single(self.kind)
    }

    /// The look the window is drawn in.
    pub fn era(&self) -> Era {
        self.answers.shown_era()
    }

    /// The choices offered, in order, with their labels.
    pub fn choices(&self) -> Vec<(SetupChoice, &'static str)> {
        match self.kind {
            SetupKind::FirstRun => vec![(SetupChoice::Install, "&Install it on this computer, with shortcuts on the desktop")],
            SetupKind::OtherCopy { age, can_run } => {
                let update = match age {
                    Age::Newer => concat!("&Update the installed ", crate::product_name!(), " with this newer copy"),
                    Age::Older => concat!("&Replace the installed ", crate::product_name!(), " with this older copy"),
                    Age::Same => concat!("&Repair the installed ", crate::product_name!(), " from this copy"),
                };
                let mut choices = vec![(SetupChoice::Update, update)];
                if can_run {
                    choices.push((SetupChoice::RunThisCopy, "&Just run this copy"));
                }
                choices.push((SetupChoice::Remove, concat!("Re&move ", crate::product_name!(), " from this computer")));
                choices
            }
            SetupKind::Installed => vec![(SetupChoice::Remove, concat!("Re&move ", crate::product_name!(), " from this computer"))],
        }
    }

    pub fn chosen(&self) -> SetupChoice {
        let choices = self.choices();
        choices[self.choice.min(choices.len() - 1)].0
    }

    fn text(&self) -> &'static str {
        match (self.page, self.kind) {
            (Page::Questions, _) => QUESTIONS,
            (Page::Done(Finished::Installed), _) => concat!(crate::product_name!(), " is installed and was started."),
            (Page::Done(Finished::Updated), _) => concat!(crate::product_name!(), " was updated and started."),
            // (A portable copy is the portable zip, from the same download page: the owner,
            // 2026-12-03.)
            (_, SetupKind::FirstRun) => concat!(
                crate::product_name!(),
                " is not set up on this computer yet.\nSetup will install it for your user account in AppData\\Local\\",
                crate::product_name!(),
                ", with two shortcuts on the desktop. You can remove it again from Windows' list of installed apps.\n\
                 For a portable copy, download the portable zip instead.\nTo continue, click Next."
            ),
            (_, SetupKind::OtherCopy { .. }) => {
                concat!(crate::product_name!(), " is already installed on this computer. What do you want to do with this copy?")
            }
            (_, SetupKind::Installed) => concat!(
                crate::product_name!(),
                " is installed on this computer.\nSetup can remove it: its programs, their shortcuts, settings, game scores and logs.\n\
                 To remove it, click Remove."
            ),
        }
    }

    /// Whether OK goes on to the questions (installing) rather than finishing.
    pub fn leads_on(&self) -> bool {
        self.page == Page::Choose && self.chosen() == SetupChoice::Install
    }

    /// The label of the button that goes forward.
    pub fn ok_label(&self) -> &'static str {
        match self.page {
            Page::Questions if self.after_install => "OK",
            Page::Questions => "&Install",
            Page::Choose if self.leads_on() => "&Next >",
            Page::Choose if self.kind == SetupKind::Installed => "&Remove",
            Page::Choose => "OK",
            Page::Done(_) => "Close",
        }
    }

    /// OK, Next > or Install: true when Setup is answered (the window closes), false when it
    /// went on to the questions.
    pub fn ok(&mut self) -> bool {
        if !self.leads_on() {
            return true;
        }
        self.page = Page::Questions;
        self.focus = Part::Look(self.look_index());
        false
    }

    /// < Back: the first page again, as it was left.
    pub fn back(&mut self) {
        self.page = Page::Choose;
        self.focus = if self.shows_choices() { Part::Option(self.choice) } else { Part::Ok };
    }

    /// The chosen look's place in `LOOKS`.
    pub fn look_index(&self) -> usize {
        let a = &self.answers;
        LOOKS.iter().position(|&(era, style, _)| style == a.style && (style.is_later() || era == a.era)).unwrap_or(0)
    }

    fn key_index(&self) -> usize {
        KEYS.iter().position(|&(key, _)| key == self.answers.windows_key).unwrap_or(0)
    }

    pub fn enabled(&self, part: Part) -> bool {
        match part {
            // Windows 7 shows no desktop of Bevel95's (`BarCommand::shows_nothing_under`): the
            // box is grayed with its tick kept, written as it stands (XP has its own desktop).
            Part::Desktop => self.answers.style != BarStyle::Seven,
            _ => true,
        }
    }
}

/// Where everything goes, at 1×.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupLayout {
    pub height: i32,
    pub lines: Vec<String>,
    pub parts: Vec<(Part, Rect)>,
    /// The second page's two group boxes.
    pub groups: Vec<(&'static str, Rect)>,
    /// The second page's note under the questions (`NOTE`): its top, at `TEXT_X`.
    pub note_y: Option<i32>,
}

impl SetupLayout {
    pub fn rect(&self, part: Part) -> Option<Rect> {
        self.parts.iter().find(|(p, _)| *p == part).map(|&(_, r)| r)
    }
}

/// An option button's place: the circle and its label (`label` with its access key).
fn option_rect(font: &Font, x: i32, y: i32, label: &str) -> Rect {
    Rect::new(x, y, 17 + font.measure_label(label) + 2, 16)
}

/// A check box's place: the box and its label.
fn check_rect(font: &Font, x: i32, y: i32, label: &str) -> Rect {
    Rect::new(x, y, 18 + font.measure_label(label) + 2, 15)
}

pub fn layout(s: &Setup, font: &Font) -> SetupLayout {
    // Paragraphs (`\n`) with a blank line between them.
    let mut lines: Vec<String> = Vec::new();
    for (i, paragraph) in s.text().split('\n').enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        lines.extend(dialog::wrap(font, paragraph, WIDTH - 2 * TEXT_X));
    }
    let mut parts = vec![(Part::TitleClose, dialog::title_button_rects(WIDTH).1)];
    let mut groups = Vec::new();
    let mut note_y = None;
    if matches!(s.page, Page::Done(_)) {
        // A blank line, then the support line (brief 125).
        lines.push(String::new());
        lines.extend(dialog::wrap(font, crate::about::SUPPORT_LINE, WIDTH - 2 * TEXT_X));
    }
    let mut y = TEXT_Y + lines.len() as i32 * font.height + 12;
    match s.page {
        Page::Done(_) => {
            // Close where Cancel stands, "Support Bevel95..." left of it, as wide as its words.
            let buttons_y = y + 4;
            let close = Rect::new(WIDTH - 10 - BUTTON.0, buttons_y, BUTTON.0, BUTTON.1);
            let support_w = (font.measure_label(crate::about::SUPPORT_LABEL) + 24).max(BUTTON.0);
            parts.push((Part::Support, Rect::new(close.x - 6 - support_w, buttons_y, support_w, BUTTON.1)));
            parts.push((Part::Ok, close));
            return SetupLayout { height: buttons_y + BUTTON.1 + 12, lines, parts, groups, note_y };
        }
        Page::Choose => {
            if s.shows_choices() {
                for (i, (_, label)) in s.choices().iter().enumerate() {
                    parts.push((Part::Option(i), option_rect(font, OPTION_X, y, label)));
                    y += ROW;
                }
            } else {
                y -= 8; // the statement's last line stands closer to the buttons
            }
        }
        Page::Questions => {
            y += 2;
            let group_w = WIDTH - 2 * GROUP_X;
            // Two rows of looks: the classic three as before, XP and 7 under the first two, one
            // ROW lower; the group grows by that row.
            let rows = LOOKS.len().div_ceil(LOOKS_PER_ROW) as i32;
            let group_h = 40 + (rows - 1) * ROW;
            groups.push((LOOK_GROUP, Rect::new(GROUP_X, y, group_w, group_h)));
            for (i, (_, _, label)) in LOOKS.iter().enumerate() {
                let (col, row) = ((i % LOOKS_PER_ROW) as i32, (i / LOOKS_PER_ROW) as i32);
                parts.push((Part::Look(i), option_rect(font, GROUP_X + 10 + col * LOOK_STEP, y + 16 + row * ROW, label)));
            }
            y += group_h + 8;
            parts.push((Part::Desktop, check_rect(font, CHECK_X, y, DESKTOP_LABEL)));
            y += ROW + 10;
            groups.push((KEY_GROUP, Rect::new(GROUP_X, y, group_w, 16 + KEYS.len() as i32 * ROW + 2)));
            for (i, (_, label)) in KEYS.iter().enumerate() {
                parts.push((Part::WindowsKey(i), option_rect(font, GROUP_X + 10, y + 16 + i as i32 * ROW, label)));
            }
            y += 16 + KEYS.len() as i32 * ROW + 2 + 8;
            parts.push((Part::StartWithWindows, check_rect(font, CHECK_X, y, START_LABEL)));
            y += ROW;
            parts.push((Part::UpdateCheck, check_rect(font, CHECK_X, y, UPDATE_LABEL)));
            y += ROW;
            // The note for all the questions, under the last of them, at the page text's left.
            note_y = Some(y + 4);
            y += 4 + font.height;
        }
    }
    let buttons_y = y + 12;
    if s.after_install {
        // One button, OK, where Cancel stands (the files are installed already).
        parts.push((Part::Ok, Rect::new(WIDTH - 10 - BUTTON.0, buttons_y, BUTTON.0, BUTTON.1)));
        return SetupLayout { height: buttons_y + BUTTON.1 + 12, lines, parts, groups, note_y };
    }
    let ok = Rect::new(WIDTH - 10 - BUTTON.0 - 6 - BUTTON.0, buttons_y, BUTTON.0, BUTTON.1);
    if s.page == Page::Questions {
        // A wizard's < Back and Next > (here Install) touch, as in Windows' own wizards.
        parts.push((Part::Back, Rect::new(ok.x - BUTTON.0, buttons_y, BUTTON.0, BUTTON.1)));
    }
    parts.push((Part::Ok, ok));
    parts.push((Part::Cancel, Rect::new(WIDTH - 10 - BUTTON.0, buttons_y, BUTTON.0, BUTTON.1)));
    SetupLayout { height: buttons_y + BUTTON.1 + 12, lines, parts, groups, note_y }
}

/// An option button with its label, and its focus dots.
#[allow(clippy::too_many_arguments)]
fn paint_option(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, on: bool, focused: bool, keys: bool) {
    let c = &theme.colors;
    let rows: &[&str] = if dialog::luna_option(fb, c, r.x, r.y + 2, on, false, true) {
        &[]
    } else if on {
        OPTION_ON
    } else {
        OPTION_OFF
    };
    dialog::art(fb, rows, r.x, r.y + 2, |b| match b {
        b'g' => Some(c.shadow),
        b'#' => Some(c.dark_shadow),
        b'W' => Some(c.highlight),
        b'l' => Some(c.light),
        _ => None,
    });
    let (tx, ty) = (dialog::luna_label_x(c, r.x, true, r.x + 17), r.y + 2);
    font.draw_label(fb, (tx, ty), label, i32::MAX, c.text, keys);
    if focused && keys {
        let w = font.measure_label(label);
        dialog::focus_dots(fb, Rect::new(tx - 1, ty - 1, w + 2, font.height + 3), (r.x, r.y), c.text);
    }
}

/// A check box with its label, and its focus dots.
#[allow(clippy::too_many_arguments)]
fn paint_check(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, on: bool, pressed: bool, focused: bool, keys: bool) {
    paint_check_in(fb, theme, font, r, label, on, pressed, focused, keys, true);
}

/// A check box that may be grayed out (`enabled` false: its label etched, as Windows drew it).
#[allow(clippy::too_many_arguments)]
fn paint_check_in(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, on: bool, pressed: bool, focused: bool, keys: bool, enabled: bool) {
    let c = &theme.colors;
    properties::check_box(fb, c, r.x, r.y, on, pressed, enabled);
    let tx = dialog::luna_label_x(c, r.x, false, r.x + 18);
    if enabled {
        font.draw_label(fb, (tx, r.y), label, i32::MAX, c.text, keys);
    } else {
        dialog::grayed_label(fb, font, c, (tx, r.y), label, keys);
        return;
    }
    if focused && keys {
        let w = font.measure_label(label);
        dialog::focus_dots(fb, Rect::new(tx - 1, r.y - 1, w + 2, font.height + 3), (r.x, r.y - 1), c.text);
    }
}

pub fn paint(fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, s: &Setup, l: &SetupLayout) {
    let c = &theme.colors;
    let font = fonts.regular;
    let keys = s.keys;
    let held = |part: Part| s.pressed == Some(part);
    let buttons = TitleButtons { help: None, close: l.rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))) };
    dialog::window_frame(fb, theme, fonts, s.era(), TITLE, &buttons);
    for (i, line) in l.lines.iter().enumerate() {
        font.draw(fb, TEXT_X, TEXT_Y + i as i32 * font.height, line, c.text);
    }
    if let Some(y) = l.note_y {
        font.draw(fb, TEXT_X, y, NOTE, c.text);
    }
    for &(label, r) in &l.groups {
        properties::group_box(fb, c, font, r, label, keys);
    }
    for &(part, r) in &l.parts {
        let focused = s.focus == part;
        match part {
            Part::Option(i) => paint_option(fb, theme, font, r, s.choices()[i].1, s.choice == i, focused, keys),
            Part::Look(i) => paint_option(fb, theme, font, r, LOOKS[i].2, s.look_index() == i, focused, keys),
            Part::WindowsKey(i) => paint_option(fb, theme, font, r, KEYS[i].1, s.key_index() == i, focused, keys),
            Part::Desktop => {
                let enabled = s.enabled(part);
                paint_check_in(fb, theme, font, r, DESKTOP_LABEL, s.answers.desktop, held(part), focused, keys, enabled);
            }
            Part::StartWithWindows => {
                paint_check(fb, theme, font, r, START_LABEL, s.answers.start_with_windows, held(part), focused, keys);
            }
            Part::UpdateCheck => paint_check(fb, theme, font, r, UPDATE_LABEL, s.answers.update_check, held(part), focused, keys),
            Part::Back | Part::Ok | Part::Cancel | Part::TitleClose | Part::Support => {}
        }
    }
    // The button that goes forward is the default one: framed unless another button has the
    // focus.
    let framed = match s.focus {
        f @ (Part::Cancel | Part::Back | Part::Support) => f,
        _ => Part::Ok,
    };
    for (part, label) in [(Part::Back, "< &Back"), (Part::Support, crate::about::SUPPORT_LABEL), (Part::Ok, s.ok_label()), (Part::Cancel, "Cancel")] {
        if let Some(r) = l.rect(part) {
            dialog::push_button(fb, theme, font, r, label, framed == part, held(part), s.focus == part && keys, true, keys);
        }
    }
}

/// The setup window as a window of the control kit.
#[derive(Clone, Debug)]
pub struct SetupWindow {
    pub setup: Setup,
    pub layout: SetupLayout,
}

impl SetupWindow {
    pub fn new(setup: Setup, font: &Font) -> SetupWindow {
        let layout = layout(&setup, font);
        SetupWindow { setup, layout }
    }

    fn choose(&mut self, i: usize) {
        self.setup.choice = i.min(self.setup.choices().len() - 1);
        self.setup.focus = Part::Option(self.setup.choice);
    }

    /// Picks a look: the host then draws the window in it (`Effect::Activate(Part::Look)`).
    fn choose_look(&mut self, i: usize) -> Vec<Effect<Part>> {
        let i = i.min(LOOKS.len() - 1);
        self.setup.focus = Part::Look(i);
        if self.setup.look_index() == i {
            return Vec::new();
        }
        // As the Theme menu: a classic look sets `era` and the classic style; XP or 7 set only
        // the style and leave the classic look as it was.
        let (era, style, _) = LOOKS[i];
        if !style.is_later() {
            self.setup.answers.era = era;
        }
        self.setup.answers.style = style;
        vec![Effect::Activate(Part::Look(i))]
    }

    fn choose_key(&mut self, i: usize) {
        let i = i.min(KEYS.len() - 1);
        self.setup.answers.windows_key = KEYS[i].0;
        self.setup.focus = Part::WindowsKey(i);
    }

    fn toggle(&mut self, part: Part) {
        match part {
            Part::Desktop if self.setup.enabled(part) => self.setup.answers.desktop = !self.setup.answers.desktop,
            Part::StartWithWindows => self.setup.answers.start_with_windows = !self.setup.answers.start_with_windows,
            Part::UpdateCheck => self.setup.answers.update_check = !self.setup.answers.update_check,
            _ => {}
        }
    }
}

/// Whether `label`'s access key is `ch`.
fn has_key(label: &str, ch: char) -> bool {
    let (text, at) = split_access_key(label);
    at.and_then(|k| text.chars().nth(k)).is_some_and(|c| c.eq_ignore_ascii_case(&ch))
}

impl kit::Form for SetupWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.layout.height)
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.layout = layout(&self.setup, fonts.regular);
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        paint(fb, theme, fonts, &self.setup, &self.layout);
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        self.layout.parts.iter().find(|(_, r)| r.contains(x, y)).map(|&(p, _)| p)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        self.layout.rect(part)
    }
    fn enabled(&self, part: Part) -> bool {
        self.setup.enabled(part)
    }
    fn focus(&self) -> Part {
        self.setup.focus
    }
    fn set_focus(&mut self, part: Part) {
        self.setup.focus = part;
    }
    fn tab_stops(&self) -> Vec<Part> {
        match self.setup.page {
            Page::Choose if self.setup.shows_choices() => vec![Part::Option(self.setup.choice), Part::Ok, Part::Cancel],
            Page::Choose => vec![Part::Ok, Part::Cancel],
            Page::Questions => [
                Part::Look(self.setup.look_index()),
                Part::Desktop,
                Part::WindowsKey(self.setup.key_index()),
                Part::StartWithWindows,
                Part::UpdateCheck,
                Part::Back,
                Part::Ok,
                Part::Cancel,
            ]
            .into_iter()
            .filter(|&p| self.setup.enabled(p) && self.layout.rect(p).is_some())
            .collect(),
            Page::Done(_) => vec![Part::Support, Part::Ok],
        }
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.setup.pressed = part;
    }
    fn show_keys(&mut self) {
        self.setup.keys = true;
    }
    fn enter(&self) -> Part {
        match self.setup.focus {
            f @ (Part::Cancel | Part::Back | Part::Support) => f,
            _ => Part::Ok,
        }
    }
    fn escape(&self) -> Part {
        // The closing page has no Cancel: Esc closes it as Close does; so do the questions asked
        // after the installer (their answers as they stand).
        if matches!(self.setup.page, Page::Done(_)) || self.setup.after_install { Part::Ok } else { Part::Cancel }
    }
    fn key(&mut self, key: Key, _mods: Mods) -> Option<Vec<Effect<Part>>> {
        let (up, down) = (matches!(key, Key::Up | Key::Left), matches!(key, Key::Down | Key::Right));
        if !up && !down {
            return None;
        }
        let step = |i: usize| if down { i + 1 } else { i.saturating_sub(1) };
        match self.setup.focus {
            Part::Option(i) => self.choose(step(i)),
            Part::Look(i) => return Some(self.choose_look(step(i))),
            Part::WindowsKey(i) => self.choose_key(step(i)),
            _ => return None,
        }
        Some(Vec::new())
    }
    /// No text fields: a letter or digit is an access key, with or without Alt.
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if ch.is_alphanumeric() { self.access(ch) } else { Vec::new() }
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match self.setup.page {
            Page::Choose => {
                if let Some(i) = self.setup.choices().iter().position(|(_, label)| has_key(label, ch)).filter(|_| self.setup.shows_choices()) {
                    self.choose(i);
                } else if has_key(self.setup.ok_label(), ch) {
                    return vec![Effect::Activate(Part::Ok)];
                }
            }
            Page::Questions => {
                if let Some(i) = LOOKS.iter().position(|(_, _, label)| has_key(label, ch)) {
                    return self.choose_look(i);
                } else if let Some(i) = KEYS.iter().position(|(_, label)| has_key(label, ch)) {
                    self.choose_key(i);
                } else if has_key(DESKTOP_LABEL, ch) {
                    if !self.setup.enabled(Part::Desktop) {
                        return Vec::new();
                    }
                    self.setup.focus = Part::Desktop;
                    self.toggle(Part::Desktop);
                } else if has_key(START_LABEL, ch) {
                    self.setup.focus = Part::StartWithWindows;
                    self.toggle(Part::StartWithWindows);
                } else if has_key(UPDATE_LABEL, ch) {
                    self.setup.focus = Part::UpdateCheck;
                    self.toggle(Part::UpdateCheck);
                } else if has_key("< &Back", ch) && !self.setup.after_install {
                    return vec![Effect::Activate(Part::Back)];
                } else if has_key(self.setup.ok_label(), ch) {
                    return vec![Effect::Activate(Part::Ok)];
                }
            }
            Page::Done(_) => {
                if has_key(crate::about::SUPPORT_LABEL, ch) {
                    self.setup.focus = Part::Support;
                    return vec![Effect::Activate(Part::Support)];
                }
            }
        }
        Vec::new()
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.setup.focus {
            f @ (Part::Desktop | Part::StartWithWindows | Part::UpdateCheck) => self.toggle(f),
            f @ (Part::Ok | Part::Cancel | Part::Back | Part::Support) => return vec![Effect::Activate(f)],
            _ => {}
        }
        Vec::new()
    }
    fn press(&mut self, part: Option<Part>, _x: i32, _y: i32) -> Press<Part> {
        match part {
            Some(Part::Option(i)) => {
                self.choose(i);
                Press::Done
            }
            Some(Part::Look(i)) => match self.choose_look(i).first() {
                Some(&Effect::Activate(p)) => Press::Act(p),
                _ => Press::Done,
            },
            Some(Part::WindowsKey(i)) => {
                self.choose_key(i);
                Press::Done
            }
            // Grayed out (the desktop under 7): a press does nothing.
            Some(Part::Desktop) if !self.setup.enabled(Part::Desktop) => Press::Nothing,
            Some(p @ (Part::Desktop | Part::StartWithWindows | Part::UpdateCheck | Part::Back | Part::Ok | Part::Cancel | Part::Support)) => {
                self.setup.focus = p;
                Press::Hold(p)
            }
            Some(Part::TitleClose) => Press::Hold(Part::TitleClose),
            None => Press::Nothing,
        }
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Desktop | Part::StartWithWindows | Part::UpdateCheck => {
                self.toggle(part);
                Vec::new()
            }
            _ => vec![Effect::Activate(part)],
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

    /// What the host does with OK and < Back (the Windows side's `SetupHost::activate`).
    fn carry_out(w: &mut SetupWindow, effects: Vec<Effect<Part>>) -> Option<bool> {
        let mut done = None;
        for effect in effects {
            match effect {
                Effect::Activate(Part::Ok) => done = Some(w.setup.ok()),
                Effect::Activate(Part::Back) => w.setup.back(),
                _ => {}
            }
        }
        w.layout = layout(&w.setup, &font());
        done
    }

    #[test]
    fn the_closing_page_says_what_was_done_and_offers_support() {
        // Brief 125: after a finished Install or Update, the support line and "Support
        // Bevel95..." beside Close; no question, no Cancel.
        for (finished, said) in [(Finished::Installed, "Bevel95 is installed and was started."), (Finished::Updated, "Bevel95 was updated and started.")] {
            for era in [Era::Win95, Era::Win98, Era::Win2000] {
                let mut w = SetupWindow::new(Setup::finished(finished, era), &font());
                let mut c = Controller::default();
                assert_eq!(w.layout.lines[0], said);
                let text = w.layout.lines.join(" ");
                assert!(text.contains("is free and stays free.") && text.contains("you can support its development."), "{text}");
                let (support, close) = (w.layout.rect(Part::Support).unwrap(), w.layout.rect(Part::Ok).unwrap());
                assert_eq!((support.y, support.right() + 6), (close.y, close.x), "one row, Support left of Close");
                assert!(w.layout.rect(Part::Cancel).is_none() && w.layout.rect(Part::Back).is_none());
                assert_eq!(w.setup.ok_label(), "Close");
                assert_eq!(w.tab_stops(), [Part::Support, Part::Ok]);
                // Enter and Esc close; a whole click on Support asks for the page, the window stays.
                assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Ok)]);
                assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Ok)]);
                let (x, y) = (support.x + 3, support.y + 3);
                let mut effects = c.mouse_down(&mut w, x, y);
                effects.extend(c.mouse_up(&mut w, x, y));
                assert!(effects.contains(&Effect::Activate(Part::Support)));
                assert_eq!(w.access('s'), vec![Effect::Activate(Part::Support)]);
                assert!(w.setup.ok(), "Close ends the window");
            }
        }
    }

    /// The owner, 2026-12-03: the Portable choice left Setup (the portable zip covers it). A first
    /// run offers Install alone, says where a portable copy comes from, and goes on to the
    /// questions; no letter chooses anything else.
    #[test]
    fn first_run_offers_install_alone() {
        let mut w = SetupWindow::new(Setup::new(SetupKind::FirstRun), &font());
        let mut c = Controller::default();
        let chosen: Vec<SetupChoice> = w.setup.choices().iter().map(|&(c, _)| c).collect();
        assert_eq!(chosen, [SetupChoice::Install]);
        // A plain statement of what happens: no option button (the owner: "It's not really an
        // option anymore"); where it goes and how it is removed again.
        assert!(w.layout.rect(Part::Option(0)).is_none());
        let all = w.layout.lines.join(" ");
        assert!(all.contains("For a portable copy, download the portable zip instead."), "{all}");
        assert!(all.contains("AppData\\Local\\Bevel95") && all.contains("installed apps") && all.contains("click Next"), "{all}");
        assert_eq!(w.setup.ok_label(), "&Next >", "installing goes on to the questions");
        assert!(w.layout.rect(Part::StartWithWindows).is_none() && w.layout.rect(Part::Back).is_none());
        assert_eq!(w.tab_stops(), [Part::Ok, Part::Cancel]);
        assert_eq!(w.setup.focus, Part::Ok, "Next > has the focus");
        c.key(&mut w, Key::Tab, Mods::default());
        assert_eq!(w.setup.focus, Part::Cancel);
        c.key(&mut w, Key::Tab, Mods::default());
        // The old access keys of the portable choice and its box do nothing now.
        c.key(&mut w, Key::Down, Mods::default());
        w.access('p');
        w.access('d');
        assert_eq!(w.setup.chosen(), SetupChoice::Install);
        assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Cancel)]);
        // Every line fits the window.
        for line in &w.layout.lines {
            assert!(TEXT_X + font().measure(line) <= WIDTH - TEXT_X, "{line}");
        }
        assert!(PORTABLE_COPY_HERE.contains("unzip the new portable zip") && PORTABLE_COPY_HERE.ends_with("Nothing was changed."));
    }

    /// 0.1.12: the installer (Inno Setup) has put the files in place; `--finish-install` asks the
    /// first-run questions alone. One button, OK, where Cancel stood; no < Back; Esc takes the
    /// answers as they stand; the same defaults and the same settings written.
    #[test]
    fn the_questions_after_the_installer_have_ok_only() {
        let mut w = SetupWindow::new(Setup::after_install(Era::Win95), &font());
        let mut c = Controller::default();
        assert_eq!(w.setup.page, Page::Questions);
        assert_eq!(w.setup.answers, Answers::default());
        assert_eq!(w.setup.focus, Part::Look(0));
        assert_eq!(w.setup.ok_label(), "OK");
        assert!(w.layout.rect(Part::Back).is_none() && w.layout.rect(Part::Cancel).is_none());
        let ok = w.layout.rect(Part::Ok).unwrap();
        let questions = SetupWindow::new({
            let mut s = Setup::new(SetupKind::FirstRun);
            s.ok();
            s
        }, &font());
        assert_eq!(ok, questions.layout.rect(Part::Cancel).unwrap(), "OK stands where Cancel stood");
        assert_eq!(w.layout.height, questions.layout.height);
        assert_eq!(w.tab_stops(), [Part::Look(0), Part::Desktop, Part::WindowsKey(0), Part::StartWithWindows, Part::UpdateCheck, Part::Ok]);
        assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::Ok)]);
        assert_eq!(c.access(&mut w, 'b'), vec![], "no < Back");
        assert_eq!(c.access(&mut w, '8'), vec![Effect::Activate(Part::Look(1))]);
        assert!(w.setup.ok(), "OK answers Setup");
        assert_eq!(w.setup.chosen(), SetupChoice::Install);
        assert_eq!(w.setup.answers.settings(config::DEFAULT_FILE), Answers { era: Era::Win98, ..Answers::default() }.settings(config::DEFAULT_FILE));
    }

    /// The installed copy's own `--setup` offers Remove alone: a statement with a Remove button,
    /// no lone option button; Remove's own question still comes after it (on the Windows side).
    #[test]
    fn the_installed_copys_page_states_what_remove_does() {
        let mut w = SetupWindow::new(Setup::in_look(SetupKind::Installed, Era::Win98), &font());
        let mut c = Controller::default();
        assert!(w.layout.rect(Part::Option(0)).is_none());
        assert_eq!((w.setup.chosen(), w.setup.ok_label(), w.setup.focus), (SetupChoice::Remove, "&Remove", Part::Ok));
        assert!(w.layout.lines.join(" ").contains("To remove it, click Remove."));
        assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Ok)]);
        assert!(w.setup.ok());
        // More than one choice keeps its option buttons.
        assert!(SetupWindow::new(Setup::new(SetupKind::OtherCopy { age: Age::Newer, can_run: false }), &font()).layout.rect(Part::Option(1)).is_some());
    }

    #[test]
    fn installing_asks_the_questions_with_the_owners_defaults() {
        let mut w = SetupWindow::new(Setup::new(SetupKind::FirstRun), &font());
        let mut c = Controller::default();
        let enter = c.key(&mut w, Key::Enter, Mods::default());
        assert_eq!(carry_out(&mut w, enter), Some(false), "Next > shows the second page");
        assert_eq!(w.setup.page, Page::Questions);
        assert_eq!(w.setup.ok_label(), "&Install");
        assert_eq!(
            w.setup.answers,
            Answers {
                era: Era::Win95,
                style: BarStyle::Classic,
                desktop: true,
                windows_key: WindowsKey::Find,
                start_with_windows: false,
                update_check: true
            }
        );
        assert_eq!(w.setup.focus, Part::Look(0));
        // Tab goes through the groups and boxes in order.
        let mut order = vec![w.setup.focus];
        for _ in 0..7 {
            c.key(&mut w, Key::Tab, Mods::default());
            order.push(w.setup.focus);
        }
        assert_eq!(
            order,
            [Part::Look(0), Part::Desktop, Part::WindowsKey(0), Part::StartWithWindows, Part::UpdateCheck, Part::Back, Part::Ok, Part::Cancel]
        );
        // A look by its key: the window is told to draw itself in it.
        assert_eq!(c.access(&mut w, '8'), vec![Effect::Activate(Part::Look(1))]);
        assert_eq!(w.setup.era(), Era::Win98);
        assert_eq!(c.access(&mut w, '8'), vec![], "the same look again changes nothing");
        // The arrows move within the focused group.
        assert_eq!(c.key(&mut w, Key::Right, Mods::default()), vec![Effect::Activate(Part::Look(2))]);
        assert_eq!(w.setup.era(), Era::Win2000);
        c.access(&mut w, 'm');
        assert_eq!(w.setup.answers.windows_key, WindowsKey::Start);
        c.key(&mut w, Key::Up, Mods::default());
        assert_eq!(w.setup.answers.windows_key, WindowsKey::Find);
        c.access(&mut w, 'd');
        c.access(&mut w, 's');
        assert!(!w.setup.answers.desktop && w.setup.answers.start_with_windows);
        // Brief 125: the check for a new version, ticked, Alt+N unticks it.
        c.access(&mut w, 'n');
        assert!(!w.setup.answers.update_check);
        c.access(&mut w, 'n');
        assert!(w.setup.answers.update_check);
        // A click on a look acts at once.
        let r = w.layout.rect(Part::Look(0)).unwrap();
        assert_eq!(c.mouse_down(&mut w, r.x + 2, r.y + 4), vec![Effect::Activate(Part::Look(0))]);
        // < Back keeps the answers; Next > comes back to them.
        let back = c.access(&mut w, 'b');
        carry_out(&mut w, back);
        assert_eq!((w.setup.page, w.setup.focus), (Page::Choose, Part::Ok));
        assert_eq!(w.setup.era(), Era::Win95, "the first page is drawn in the chosen look");
        let next = c.access(&mut w, 'n');
        assert_eq!(carry_out(&mut w, next), Some(false));
        assert!(!w.setup.answers.desktop);
        let install = c.access(&mut w, 'i');
        assert_eq!(carry_out(&mut w, install), Some(true), "Install finishes");
    }

    #[test]
    fn the_answers_go_into_the_settings() {
        let answers = Answers {
            era: Era::Win2000,
            style: BarStyle::Classic,
            desktop: false,
            windows_key: WindowsKey::Start,
            start_with_windows: true,
            update_check: false,
        };
        let text = answers.settings(config::DEFAULT_FILE);
        let (settings, warnings) = config::parse(&text);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!((settings.era, settings.desktop, settings.windows_key), (Era::Win2000, false, WindowsKey::Start));
        assert!(!settings.update_check, "brief 125: the box unticked writes update_check = no");
        // Nothing else changed, comments included.
        let defaults = Answers::default().settings(config::DEFAULT_FILE);
        assert_eq!(defaults, config::DEFAULT_FILE);
        assert_eq!(config::parse(&text).0.scale, config::Config::default().scale);
        assert!(!text.lines().any(|l| l.starts_with("bar_style")), "a classic choice adds no bar_style line");
    }

    /// The owner, 2026-12-01: "The installer still doesn't list XP and 7 as options." Five looks
    /// in the Theme menu's order; each writes what the Theme menu writes: a classic look `era`
    /// (and `bar_style = classic` only over a file that said otherwise), XP and 7 only
    /// `bar_style`, the classic look left as it was; the window is drawn in 2000's look under them.
    #[test]
    fn the_five_looks_and_what_each_writes() {
        let labels: Vec<&str> = LOOKS.iter().map(|l| l.2).collect();
        assert_eq!(labels, ["Windows 9&5", "Windows 9&8", "Windows &2000", "Windows &XP", "Windows &7"]);
        let pairs: Vec<(Era, BarStyle)> = LOOKS.iter().map(|l| (l.0, l.1)).collect();
        assert_eq!(pairs, crate::theme::LOOKS, "the Theme menu's looks in its order");
        let mut w = SetupWindow::new(Setup::new(SetupKind::FirstRun), &font());
        let mut c = Controller::default();
        let enter = c.key(&mut w, Key::Enter, Mods::default());
        carry_out(&mut w, enter);
        assert_eq!(w.setup.look_index(), 0, "the default stays Windows 95");
        let cases = [
            ('8', 1, Era::Win98, BarStyle::Classic, Era::Win98),
            ('x', 3, Era::Win98, BarStyle::Xp, Era::Win2000),
            ('7', 4, Era::Win98, BarStyle::Seven, Era::Win2000),
            ('2', 2, Era::Win2000, BarStyle::Classic, Era::Win2000),
            ('5', 0, Era::Win95, BarStyle::Classic, Era::Win95),
        ];
        for (key, i, era, style, shown) in cases {
            assert_eq!(c.access(&mut w, key), vec![Effect::Activate(Part::Look(i))], "{key}");
            assert_eq!((w.setup.look_index(), w.setup.answers.era, w.setup.answers.style, w.setup.era()), (i, era, style, shown), "{key}");
            let (settings, warnings) = config::parse(&w.setup.answers.settings(config::DEFAULT_FILE));
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!((settings.era, settings.bar_style), (era, style), "{key}");
        }
        // The arrows walk all five, past 2000 to XP and 7.
        c.access(&mut w, '2');
        assert_eq!(c.key(&mut w, Key::Right, Mods::default()), vec![Effect::Activate(Part::Look(3))]);
        assert_eq!(c.key(&mut w, Key::Right, Mods::default()), vec![Effect::Activate(Part::Look(4))]);
        assert_eq!(c.key(&mut w, Key::Right, Mods::default()), vec![], "7 is the last");
        // A classic choice over a file that said XP writes `bar_style = classic`.
        let xp_file = config::with_setting(config::DEFAULT_FILE, "bar_style", "xp");
        assert_eq!(config::parse(&Answers::default().settings(&xp_file)).0.bar_style, BarStyle::Classic);
    }

    /// Under 7 the classic desktop box is grayed with its tick kept (and written as it stands);
    /// under XP it stays usable (XP has its desktop).
    #[test]
    fn the_desktop_box_is_grayed_under_seven() {
        let mut w = SetupWindow::new(Setup::new(SetupKind::FirstRun), &font());
        let mut c = Controller::default();
        let enter = c.key(&mut w, Key::Enter, Mods::default());
        carry_out(&mut w, enter);
        c.access(&mut w, 'x');
        assert!(w.setup.enabled(Part::Desktop) && w.tab_stops().contains(&Part::Desktop), "XP has its desktop");
        c.access(&mut w, '7');
        assert!(!w.setup.enabled(Part::Desktop));
        assert!(!w.tab_stops().contains(&Part::Desktop));
        c.access(&mut w, 'd');
        let r = w.layout.rect(Part::Desktop).unwrap();
        c.mouse_down(&mut w, r.x + 4, r.y + 4);
        c.mouse_up(&mut w, r.x + 4, r.y + 4);
        assert!(w.setup.answers.desktop, "the tick is kept: neither its key nor a click changes it");
        assert!(config::parse(&w.setup.answers.settings(config::DEFAULT_FILE)).0.desktop);
        c.access(&mut w, '8');
        assert!(w.setup.enabled(Part::Desktop));
        c.access(&mut w, 'd');
        assert!(!w.setup.answers.desktop, "usable again under a classic look");
    }

    /// The questions page: the Look group in two rows (XP and 7 under 95 and 98), the note for
    /// all the questions on one line under the last of them, above the buttons, inside the window.
    #[test]
    fn the_questions_page_layout() {
        let mut s = Setup::new(SetupKind::FirstRun);
        s.page = Page::Questions;
        let l = layout(&s, &font());
        let group = l.groups.iter().find(|g| g.0 == LOOK_GROUP).unwrap().1;
        let at = |i| l.rect(Part::Look(i)).unwrap();
        assert_eq!((at(3).x, at(4).x), (at(0).x, at(1).x), "XP and 7 under 95 and 98");
        assert_eq!((at(3).y, at(4).y), (at(0).y + ROW, at(0).y + ROW));
        for i in 0..LOOKS.len() {
            let r = at(i);
            assert!(r.x >= group.x && r.x + r.w <= group.x + group.w && r.y > group.y && r.y + r.h < group.y + group.h, "{i} in the group");
        }
        let note = l.note_y.unwrap();
        let update = l.rect(Part::UpdateCheck).unwrap();
        let ok = l.rect(Part::Ok).unwrap();
        assert!(note >= update.y + update.h && note + font().height < ok.y, "under the questions, above the buttons");
        assert!(TEXT_X + font().measure(NOTE) <= WIDTH - TEXT_X, "one line");
        assert_eq!(QUESTIONS, "Choose how Bevel95 looks and what it does.");
        // The first page has no note.
        assert_eq!(layout(&Setup::new(SetupKind::FirstRun), &font()).note_y, None);
    }

    #[test]
    fn another_copy_can_update_run_or_remove() {
        let mut w = SetupWindow::new(Setup::in_look(SetupKind::OtherCopy { age: Age::Newer, can_run: true }, Era::Win2000), &font());
        let mut c = Controller::default();
        assert_eq!(w.setup.chosen(), SetupChoice::Update);
        assert_eq!(w.setup.era(), Era::Win2000, "drawn in the installed copy's look");
        assert!(!w.setup.keys, "2000 hides the underlines until a key is used");
        assert_eq!(w.setup.ok_label(), "OK", "an update asks nothing");
        c.key(&mut w, Key::Down, Mods::default());
        c.key(&mut w, Key::Down, Mods::default());
        c.key(&mut w, Key::Down, Mods::default());
        assert!(w.setup.keys);
        assert_eq!(w.setup.chosen(), SetupChoice::Remove, "the arrows stop at the last choice");
        assert!(w.layout.rect(Part::StartWithWindows).is_none());
        assert!(w.setup.ok());
        let older = Setup::new(SetupKind::OtherCopy { age: Age::Older, can_run: true });
        assert!(older.choices()[0].1.contains("older"));
        // The same build (Setup shows because the installed copy is not whole): a repair, not an
        // older copy (finding 8 of the review of 2026-12-03).
        let same = Setup::new(SetupKind::OtherCopy { age: Age::Same, can_run: false });
        assert_eq!(same.choices()[0], (SetupChoice::Update, concat!("&Repair the installed ", crate::product_name!(), " from this copy")));
        assert!(!same.choices()[0].1.contains("older"));
    }

    /// The one file over an installed copy: Update (or the older copy's wording) and Remove, no
    /// "Just run this copy" (its programs are only inside the file, so a bar run from it would
    /// have none).
    #[test]
    fn the_one_file_offers_update_or_remove_only() {
        for age in [Age::Newer, Age::Older, Age::Same] {
            let mut w = SetupWindow::new(Setup::in_look(SetupKind::OtherCopy { age, can_run: false }, Era::Win95), &font());
            let chosen: Vec<SetupChoice> = w.setup.choices().iter().map(|&(c, _)| c).collect();
            assert_eq!(chosen, [SetupChoice::Update, SetupChoice::Remove], "{age:?}");
            assert!(w.layout.rect(Part::Option(1)).is_some() && w.layout.rect(Part::Option(2)).is_none());
            // The arrows and the access keys reach only these two.
            let mut c = Controller::default();
            c.key(&mut w, Key::Down, Mods::default());
            c.key(&mut w, Key::Down, Mods::default());
            assert_eq!(w.setup.chosen(), SetupChoice::Remove);
            c.access(&mut w, 'j');
            assert_eq!(w.setup.chosen(), SetupChoice::Remove, "no 'Just run this copy' to choose");
            c.access(&mut w, 'u');
            assert_eq!(w.setup.chosen(), if age == Age::Newer { SetupChoice::Update } else { SetupChoice::Remove });
        }
        // The page is shorter by one row than a copy as built's.
        let one = SetupWindow::new(Setup::new(SetupKind::OtherCopy { age: Age::Newer, can_run: false }), &font());
        let built = SetupWindow::new(Setup::new(SetupKind::OtherCopy { age: Age::Newer, can_run: true }), &font());
        assert_eq!(built.layout.height - one.layout.height, ROW);
        // The message of an incomplete copy names Bevel95 from the one name.
        assert!(INCOMPLETE.starts_with(concat!("This copy of ", crate::product_name!(), " is incomplete")));
        assert!(INCOMPLETE.ends_with("Nothing was changed."));
    }
}
