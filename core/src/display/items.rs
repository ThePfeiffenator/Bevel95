//! XP's "Desktop Items" window under the XP style: what Display Properties > Desktop > Customize
//! Desktop... opens (2026-12-02), from XP's own dialog template (shell32.dll dialog 29953 "General",
//! 234 x 218 dialog units at Tahoma 8's 6 x 13 base units) and the owner's XP captures
//! (`private/probes/xp-display/notes.md`; `winxp-truecolor-display-items-general-*`).
//!
//! One tab, General (XP's Web tab is Active Desktop's and is not shown). The "Desktop icons" group
//! holds XP's tick boxes My Documents, My Computer and My Network Places where XP had them, Internet
//! Explorer in the template's own place for it (XP SP3 hid that box; Bevel95 shows it) and a Recycle
//! Bin box, which XP never had (Bevel95's: a third row at the template's 19, 73, the group 23 rows
//! taller into the empty band above the icon list). Under them XP's icon list with XP's pictures and
//! names; Change Icon... and Restore Default grayed; the "Desktop cleanup" group drawn as XP drew it,
//! grayed. OK hands the boxes back to Display Properties (whose Apply then lights); nothing changes on
//! the desktop before Display Properties' Apply or OK, as XP did.
//!
//! Places are the window's classic picture's (XP's frame adds its 7 taller rows above): XP's page
//! starts at (14, 58) in XP's window, (14, 51) here.

use crate::desktop_icons::System;
use crate::dialog::{self, TitleButtons};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{self, Effect, Key, Mods, Press};
use crate::luna_controls::{self as luna, LABEL_X};
use crate::luna_scroll::{self, Arrow, State};
use crate::text::{Font, Fonts};
use crate::theme::{Era, Theme};
use crate::xp_icons::{self, XpIcon};

/// The window outside, as the classic picture (XP's is 377 x 455 with its taller caption).
pub const SIZE: (i32, i32) = (377, 448);
pub const TITLE: &str = "Desktop Items";
const TAB_TITLE: &str = "General";
/// The tab (the classic sheet's metrics, which XP's tabs share) and the page.
const TAB_X: i32 = 11;
const TAB_Y: i32 = 31;
const TAB_H: i32 = 18;
const TAB_PAD: i32 = 6;
const PAGE: Rect = Rect::new(9, 49, 359, 360);
/// OK and Cancel (XP's: no Apply here).
const OK: Rect = Rect::new(212, 415, 75, 23);
const CANCEL: Rect = Rect::new(293, 415, 75, 23);

/// The tick boxes: each icon's box (the template's control rectangles at the page's origin 14, 51)
/// and its words. The first column My Documents, My Computer and Bevel95's Recycle Bin; the second
/// My Network Places and Internet Explorer (the template's own box, hidden by XP SP3).
pub const BOXES: [(System, Rect, &str); 5] = [
    (System::MyDocuments, Rect::new(33, 78, 158, 16), "My &Documents"),
    (System::MyComputer, Rect::new(33, 100, 158, 16), "&My Computer"),
    (System::RecycleBin, Rect::new(33, 122, 158, 16), "&Recycle Bin"),
    (System::MyNetworkPlaces, Rect::new(193, 78, 157, 16), "My &Network Places"),
    (System::InternetExplorer, Rect::new(193, 100, 157, 16), "&Internet Explorer"),
];
/// The "Desktop icons" group's line (XP's 10, 8, 329 x 66 made 23 taller for the Recycle Bin's row;
/// the line 6 below the control's top, its bottom line on the control's last row + 1 as measured).
const ICONS_GROUP: Rect = Rect::new(24, 65, 329, 61 + 23);
/// How much taller Bevel95's group is than XP's (the Recycle Bin's row).
pub const TALLER_GROUP: i32 = 23;
/// XP's icon list (10, 102, 329 x 91) and its buttons.
const LIST: Rect = Rect::new(24, 153, 329, 91);
const CHANGE_ICON: Rect = Rect::new(168, 249, 90, 24);
const RESTORE: Rect = Rect::new(264, 249, 90, 24);
/// The "Desktop cleanup" group (10, 237, 329 x 99), its sentence, tick box and button.
const CLEANUP_GROUP: Rect = Rect::new(24, 294, 329, 93);
const CLEANUP_TEXT: (i32, i32) = (33, 309);
const CLEANUP_BOX: Rect = Rect::new(33, 331, 291, 16);
const CLEAN_NOW: Rect = Rect::new(224, 354, 120, 25);
/// The icon list's cells: 75 apart, the first 1 in, the picture 21 into its cell and 4 below the
/// list's top, the words from 38 below it (the captures).
const CELL: i32 = 75;
const ICON_IN: i32 = 21;
const ICON_TOP: i32 = 3;
const LABEL_TOP: i32 = 38;
/// The width the words of an icon wrap to.
const LABEL_W: i32 = 71;
/// The list's horizontal scroll bar (17 high, XP's) and one arrow's step (PROVISIONAL: not measured).
const BAR: i32 = 17;
const STEP: i32 = 16;

/// XP's icon list: My Computer, My Documents, My Network Places, Recycle Bin (full), (empty), as
/// XP's list showed them (shell32 strings 30388, 30389).
pub const ICONS: [(XpIcon, &str); 5] = [
    (XpIcon::MyComputer, "My Computer"),
    (XpIcon::MyDocuments, "My Documents"),
    (XpIcon::MyNetworkPlaces, "My Network Places"),
    (XpIcon::RecycleFull, "Recycle Bin (full)"),
    (XpIcon::RecycleEmpty, "Recycle Bin (empty)"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleHelp,
    TitleClose,
    Tab,
    /// The tick box `BOXES[i]` (its picture and its words).
    Check(usize),
    IconList,
    Icon(usize),
    ScrollLeft,
    ScrollRight,
    ScrollPageLeft,
    ScrollPageRight,
    ScrollThumb,
    ChangeIcon,
    RestoreDefault,
    CleanupBox,
    CleanNow,
    Ok,
    Cancel,
}

impl Part {
    fn is_push_button(self) -> bool {
        matches!(self, Part::Ok | Part::Cancel | Part::ChangeIcon | Part::RestoreDefault | Part::CleanNow)
    }
}

/// Desktop Items' state.
#[derive(Clone, Debug)]
pub struct DesktopItems {
    /// Bevel95's own icons of the XP desktop, each with whether its box is ticked.
    icons: Vec<(System, bool)>,
    /// The icons whose program file is missing: their box is grayed.
    missing: Vec<System>,
    pub focus: Part,
    pub pressed: Option<Part>,
    pub show_keys: bool,
    /// The icon selected in the list (none as it opens, as XP's).
    sel: Option<usize>,
    /// How far the list is scrolled (pixels).
    left: i32,
    /// Where the scroll thumb was grabbed (x).
    grab_x: i32,
    /// What the font's letters decide, measured by `layout`: the tab's words' width, each box's
    /// words' width, each icon's words wrapped with their width, and a line's height.
    tab_w: i32,
    box_w: [i32; 5],
    labels: Vec<(Vec<String>, i32)>,
    line_h: i32,
}

impl DesktopItems {
    /// Opens on Display Properties' choice so far: `icons` (the icons of the XP desktop, each with
    /// whether it shows on the page), `missing` (those whose program file is not there).
    pub fn new(icons: Vec<(System, bool)>, missing: Vec<System>, fonts: &Fonts) -> DesktopItems {
        let mut d = DesktopItems {
            icons,
            missing,
            focus: Part::Tab,
            pressed: None,
            show_keys: false,
            sel: None,
            left: 0,
            grab_x: 0,
            tab_w: 0,
            box_w: [0; 5],
            labels: Vec::new(),
            line_h: 13,
        };
        d.measure(fonts.regular);
        d.focus = d.tab_stops_now().into_iter().find(|p| matches!(p, Part::Check(_))).unwrap_or(Part::Tab);
        d
    }

    fn measure(&mut self, font: &Font) {
        self.tab_w = font.measure(TAB_TITLE);
        for (i, (_, _, label)) in BOXES.iter().enumerate() {
            self.box_w[i] = font.measure_label(label);
        }
        self.labels = ICONS
            .iter()
            .map(|(_, name)| {
                let lines = dialog::wrap(font, name, LABEL_W);
                let w = lines.iter().map(|l| font.measure(l)).max().unwrap_or(0);
                (lines, w)
            })
            .collect();
        self.line_h = font.height;
    }

    /// What OK hands back: every icon with its box.
    pub fn chosen(&self) -> Vec<(System, bool)> {
        self.icons.clone()
    }

    /// Whether `system`'s box is ticked (`None`: no box for it).
    pub fn ticked(&self, system: System) -> Option<bool> {
        self.icons.iter().find(|i| i.0 == system).map(|i| i.1)
    }

    /// Ticks or unticks `system`'s box (a click, Space, its access key) if it can be.
    pub fn toggle(&mut self, system: System) -> bool {
        if self.missing.contains(&system) {
            return false;
        }
        let Some(i) = self.icons.iter().position(|i| i.0 == system) else { return false };
        self.icons[i].1 = !self.icons[i].1;
        true
    }

    fn box_enabled(&self, i: usize) -> bool {
        let s = BOXES[i].0;
        self.icons.iter().any(|x| x.0 == s) && !self.missing.contains(&s)
    }

    /// The list's inside (its rows above the scroll bar, the bar under them).
    fn inside() -> Rect {
        LIST.inset(1, 1, 1, 1)
    }

    /// The icons' width (XP's thumb, 253 of a 291-pixel track, says 376 for a 327-pixel list).
    fn content_w() -> i32 {
        1 + CELL * ICONS.len() as i32
    }

    fn max_left() -> i32 {
        (Self::content_w() - Self::inside().w).max(0)
    }

    fn set_left(&mut self, left: i32) {
        self.left = left.clamp(0, Self::max_left());
    }

    /// The scroll bar's parts: left arrow, track, right arrow (one white pixel in from the list's
    /// inside on the left, the right and below, as XP's list view drew it).
    fn bar() -> (Rect, Rect, Rect) {
        let i = Self::inside().inset(1, 0, 1, 1);
        let y = i.bottom() - BAR;
        (Rect::new(i.x, y, BAR, BAR), Rect::new(i.x + BAR, y, i.w - 2 * BAR, BAR), Rect::new(i.right() - BAR, y, BAR, BAR))
    }

    /// The thumb's place on the track.
    fn thumb(&self) -> Rect {
        let (_, track, _) = Self::bar();
        let len = (track.w * Self::inside().w / Self::content_w()).max(8);
        let room = track.w - len;
        let max = Self::max_left();
        let x = if max > 0 { self.left * room / max } else { 0 };
        Rect::new(track.x + x, track.y, len, track.h)
    }

    /// Icon `i`'s picture's place (it may lie partly outside the list).
    fn icon_at(&self, i: usize) -> (i32, i32) {
        let inside = Self::inside();
        (inside.x - self.left + 1 + CELL * i as i32 + ICON_IN, inside.y + ICON_TOP)
    }

    /// Icon `i`'s words, wrapped as XP wrapped them, and the box around them.
    fn label(&self, i: usize) -> (&[String], Rect) {
        let (lines, w) = &self.labels[i];
        let (x, y) = self.icon_at(i);
        let centre = x + 16;
        (lines, Rect::new(centre - w / 2 - 2, y + LABEL_TOP - ICON_TOP, w + 4, self.line_h * lines.len() as i32 + 1))
    }

    fn tab_rect(&self) -> Rect {
        Rect::new(TAB_X, TAB_Y, self.tab_w + 2 * TAB_PAD, TAB_H)
    }

    fn parts(&self) -> Vec<(Part, Rect)> {
        let (help, close) = dialog::title_button_rects(SIZE.0);
        let mut parts = vec![(Part::TitleHelp, help), (Part::TitleClose, close)];
        let t = self.tab_rect();
        parts.push((Part::Tab, Rect::new(t.x - 2, t.y - 2, t.w + 4, t.h + 2)));
        for (i, (_, r, _)) in BOXES.iter().enumerate() {
            // The box and its words (as Windows' check box takes a click on either).
            let w = (LABEL_X + self.box_w[i] + 3).min(r.w);
            parts.push((Part::Check(i), Rect::new(r.x, r.y, w, r.h)));
        }
        let (left, track, right) = Self::bar();
        let thumb = self.thumb();
        parts.extend([
            (Part::ScrollLeft, left),
            (Part::ScrollRight, right),
            (Part::ScrollThumb, thumb),
            (Part::ScrollPageLeft, Rect::new(track.x, track.y, thumb.x - track.x, track.h)),
            (Part::ScrollPageRight, Rect::new(thumb.right(), track.y, track.right() - thumb.right(), track.h)),
        ]);
        let inside = Self::inside();
        let rows = Rect::new(inside.x, inside.y, inside.w, inside.h - BAR - 1);
        for i in 0..ICONS.len() {
            let (x, y) = self.icon_at(i);
            let (_, words) = self.label(i);
            for r in [Rect::new(x, y, 32, 32), words] {
                if let Some(r) = clip(r, rows) {
                    parts.push((Part::Icon(i), r));
                }
            }
        }
        parts.push((Part::IconList, LIST));
        parts.extend([
            (Part::ChangeIcon, CHANGE_ICON),
            (Part::RestoreDefault, RESTORE),
            (Part::CleanupBox, CLEANUP_BOX),
            (Part::CleanNow, CLEAN_NOW),
            (Part::Ok, OK),
            (Part::Cancel, CANCEL),
        ]);
        parts
    }

    pub fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Check(i) => self.box_enabled(i),
            // Change Icon..., Restore Default and Desktop cleanup: drawn as XP drew them, grayed
            // (changing pictures is not something Bevel95 offers; no cleanup wizard).
            Part::ChangeIcon | Part::RestoreDefault | Part::CleanupBox | Part::CleanNow => false,
            _ => true,
        }
    }

    fn tab_stops_now(&self) -> Vec<Part> {
        // The template's order: My Documents, My Computer, My Network Places, Internet Explorer; then
        // Bevel95's Recycle Bin after them; the list, the buttons, OK, Cancel.
        let mut stops = vec![Part::Tab, Part::Check(0), Part::Check(1), Part::Check(3), Part::Check(4), Part::Check(2), Part::IconList];
        stops.extend([Part::Ok, Part::Cancel]);
        stops.retain(|&p| self.enabled(p));
        stops
    }

    pub fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let keys = self.show_keys;
        let held = |part: Part| self.pressed == Some(part);
        let parts = self.parts();
        let rect = |part: Part| parts.iter().find(|(p, _)| *p == part).map(|&(_, r)| r);
        let buttons = TitleButtons {
            help: rect(Part::TitleHelp).map(|r| (r, held(Part::TitleHelp))),
            close: rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))),
        };
        dialog::window_frame(fb, theme, fonts, Era::Win2000, TITLE, &buttons);
        crate::properties::page_frame(fb, c, PAGE);
        let t = self.tab_rect();
        let drawn = Rect::new(t.x - 2, t.y - 2, t.w + 4, t.h + 3);
        crate::properties::front_tab(fb, c, drawn);
        font.draw(fb, t.x + TAB_PAD, drawn.y + 3, TAB_TITLE, c.text);
        if self.focus == Part::Tab && keys {
            dialog::focus_dots(fb, t.inset(1, 1, 1, 1), (0, 0), c.text);
        }

        crate::properties::group_box(fb, c, font, ICONS_GROUP, "Desktop icons", keys);
        for (i, (system, r, label)) in BOXES.iter().enumerate() {
            let enabled = self.box_enabled(i);
            let on = self.ticked(*system).unwrap_or(false);
            check(fb, theme, font, *r, label, on, held(Part::Check(i)), enabled, self.focus == Part::Check(i) && keys, keys);
        }
        self.paint_list(fb, theme, font);

        let framed = if self.focus.is_push_button() { self.focus } else { Part::Ok };
        let button = |fb: &mut Framebuffer, part: Part, label: &str| {
            if let Some(r) = rect(part) {
                let focused = self.focus == part && keys;
                dialog::push_button(fb, theme, font, r, label, framed == part, held(part), focused, self.enabled(part), keys);
            }
        };
        button(fb, Part::ChangeIcon, "C&hange Icon...");
        button(fb, Part::RestoreDefault, "Re&store Default");

        crate::properties::group_box(fb, c, font, CLEANUP_GROUP, "Desktop cleanup", keys);
        font.draw(fb, CLEANUP_TEXT.0, CLEANUP_TEXT.1, "Desktop cleanup moves unused desktop items to a folder.", luna::DISABLED_TEXT);
        check(fb, theme, font, CLEANUP_BOX, "R&un Desktop Cleanup Wizard every 60 days", true, false, false, false, keys);
        button(fb, Part::CleanNow, "&Clean Desktop Now");
        for (part, label) in [(Part::Ok, "OK"), (Part::Cancel, "Cancel")] {
            button(fb, part, label);
        }
    }

    /// XP's icon list: the 1-pixel box, the icons with their words (the selected one's words in the
    /// selection colour and its picture tinted while the list has the keyboard), the scroll bar.
    fn paint_list(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        luna::field(fb, LIST, true);
        let inside = Self::inside();
        let rows = Rect::new(inside.x, inside.y, inside.w, inside.h - BAR - 1);
        let mut area = Framebuffer::new(rows.w, rows.h, luna::FIELD_FILL);
        let focused = self.focus == Part::IconList;
        for (i, &(what, _)) in ICONS.iter().enumerate() {
            let (x, y) = self.icon_at(i);
            let selected = self.sel == Some(i);
            let icon = xp_icons::icon(what, 32);
            let icon = if selected && focused { crate::desktop_icons::tinted(&icon, c.menu_highlight) } else { icon };
            area.draw_icon(&icon, x - rows.x, y - rows.y);
            let (lines, words) = self.label(i);
            let words = Rect::new(words.x - rows.x, words.y - rows.y, words.w, words.h);
            let ink = if selected && focused {
                area.fill(words, c.menu_highlight);
                c.menu_highlight_text
            } else if selected {
                // (PROVISIONAL: XP's list without the keyboard was not captured with a selection)
                area.fill(words, c.face);
                c.text
            } else {
                c.text
            };
            for (k, line) in lines.iter().enumerate() {
                let w = font.measure(line);
                font.draw(&mut area, words.x + (words.w - w) / 2, words.y + k as i32 * font.height, line, ink);
            }
            if selected && focused && self.show_keys {
                dialog::focus_dots(&mut area, words, (0, 0), c.menu_highlight_text);
            }
        }
        fb.blit(&area, rows.x, rows.y);
        let (left, track, right) = Self::bar();
        let state = |part: Part, r: Rect| {
            if self.pressed == Some(part) {
                State::Pressed
            } else if luna::is_hot(r) {
                State::Hot
            } else {
                State::Normal
            }
        };
        luna_scroll::track(fb, track, false, State::Normal);
        luna_scroll::arrow(fb, left, Arrow::Left, state(Part::ScrollLeft, left));
        luna_scroll::arrow(fb, right, Arrow::Right, state(Part::ScrollRight, right));
        let thumb = self.thumb();
        luna_scroll::thumb(fb, thumb, false, state(Part::ScrollThumb, thumb));
    }

    fn step_selection(&mut self, delta: i32) {
        let n = ICONS.len() as i32;
        let at = match self.sel {
            Some(i) => (i as i32 + delta).clamp(0, n - 1),
            None => 0,
        };
        self.select(at as usize);
    }

    /// Selects icon `i` and scrolls it into view.
    fn select(&mut self, i: usize) {
        self.sel = Some(i);
        let inside = Self::inside();
        let cell_left = 1 + CELL * i as i32;
        if cell_left < self.left {
            self.set_left(cell_left - 1);
        } else if cell_left + CELL > self.left + inside.w {
            self.set_left(cell_left + CELL + 1 - inside.w);
        }
    }

    /// The access key `ch` (Alt+letter, or a letter while the list does not have the keyboard).
    fn access_key(&self, ch: char) -> Option<Part> {
        let ch = ch.to_ascii_lowercase();
        let part = match ch {
            'd' => Part::Check(0),
            'm' => Part::Check(1),
            'r' => Part::Check(2),
            'n' => Part::Check(3),
            'i' => Part::Check(4),
            _ => return None,
        };
        self.enabled(part).then_some(part)
    }
}

/// `r` cut to `within` (`None`: nothing of it inside).
fn clip(r: Rect, within: Rect) -> Option<Rect> {
    let (x0, y0) = (r.x.max(within.x), r.y.max(within.y));
    let (x1, y1) = (r.right().min(within.right()), r.bottom().min(within.bottom()));
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// A tick box of the template's rectangle `r`: Luna's 13-pixel box 2 down, its words 17 right of the
/// box (black, or A1A192 grayed), the focus dots around the words.
#[allow(clippy::too_many_arguments)]
fn check(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, on: bool, pressed: bool, enabled: bool, focused: bool, keys: bool) {
    let c = &theme.colors;
    crate::properties::check_box(fb, c, r.x, r.y + 2, on, pressed, enabled);
    let ink = if !enabled {
        luna::DISABLED_TEXT
    } else if c.luna {
        luna::TEXT
    } else {
        c.text
    };
    let at = (r.x + LABEL_X, r.y + 2);
    let w = font.draw_label(fb, at, label, r.w - LABEL_X, ink, keys);
    if focused {
        dialog::focus_dots(fb, Rect::new(at.0 - 1, at.1 - 1, w + 2, font.height + 1), (0, 0), c.text);
    }
}

impl kit::Form for DesktopItems {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        SIZE
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.measure(fonts.regular);
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        DesktopItems::paint(self, fb, theme, fonts);
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        self.parts().into_iter().find(|(_, r)| r.contains(x, y)).map(|(p, _)| p)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        self.parts().into_iter().find(|(p, _)| *p == part).map(|(_, r)| r)
    }
    fn enabled(&self, part: Part) -> bool {
        DesktopItems::enabled(self, part)
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        self.focus = part;
    }
    fn tab_stops(&self) -> Vec<Part> {
        self.tab_stops_now()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {
        self.show_keys = true;
    }
    fn enter(&self) -> Part {
        if self.focus.is_push_button() { self.focus } else { Part::Ok }
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    fn key(&mut self, key: Key, _mods: Mods) -> Option<Vec<Effect<Part>>> {
        if self.focus != Part::IconList {
            return None;
        }
        match key {
            Key::Left | Key::Up => self.step_selection(-1),
            Key::Right | Key::Down => self.step_selection(1),
            Key::Home => self.select(0),
            Key::End => self.select(ICONS.len() - 1),
            _ => return None,
        }
        Some(Vec::new())
    }
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if !ch.is_alphanumeric() {
            return Vec::new();
        }
        if self.focus == Part::IconList {
            let ch = ch.to_ascii_lowercase();
            let n = ICONS.len();
            let from = self.sel.map_or(0, |s| s + 1);
            if let Some(i) = (0..n).map(|k| (from + k) % n).find(|&i| ICONS[i].1.to_ascii_lowercase().starts_with(ch)) {
                self.select(i);
            }
            return Vec::new();
        }
        self.access(ch)
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        self.show_keys = true;
        if let Some(part @ Part::Check(i)) = self.access_key(ch) {
            self.focus = part;
            self.toggle(BOXES[i].0);
        }
        Vec::new()
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::Check(i) => {
                self.toggle(BOXES[i].0);
                Vec::new()
            }
            p if p.is_push_button() => kit::activate(self, p),
            _ => Vec::new(),
        }
    }
    fn press(&mut self, part: Option<Part>, x: i32, _y: i32) -> Press<Part> {
        self.grab_x = x;
        match part {
            Some(Part::Icon(i)) => {
                self.focus = Part::IconList;
                self.select(i);
            }
            Some(Part::IconList) => {
                // A click beside the icons takes the selection away, as Windows' list view did.
                self.focus = Part::IconList;
                self.sel = None;
            }
            Some(p @ (Part::ScrollLeft | Part::ScrollRight)) => {
                self.set_left(self.left + if p == Part::ScrollLeft { -STEP } else { STEP });
                return Press::Hold(p);
            }
            Some(p @ (Part::ScrollPageLeft | Part::ScrollPageRight)) => {
                let page = Self::inside().w;
                self.set_left(self.left + if p == Part::ScrollPageLeft { -page } else { page });
            }
            Some(Part::ScrollThumb) => return Press::Grab(Part::ScrollThumb, self.left),
            Some(p @ Part::Check(_)) if self.enabled(p) => {
                self.focus = p;
                return Press::Hold(p);
            }
            Some(p) if self.enabled(p) && p.is_push_button() => {
                self.focus = p;
                return Press::Hold(p);
            }
            Some(p @ (Part::TitleHelp | Part::TitleClose)) => return Press::Hold(p),
            Some(_) => {}
            None => return Press::Nothing,
        }
        Press::Done
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Check(i) => {
                self.toggle(BOXES[i].0);
                Vec::new()
            }
            Part::ScrollLeft | Part::ScrollRight => Vec::new(),
            p => kit::activate(self, p),
        }
    }
    fn drag(&mut self, _part: Part, _grab_y: i32, grab_left: i32, x: i32, _y: i32) -> bool {
        let grab_x = self.grab_x;
        let (_, track, _) = Self::bar();
        let room = track.w - self.thumb().w;
        if room <= 0 {
            return false;
        }
        let before = self.left;
        self.set_left(grab_left + (x - grab_x) * Self::max_left() / room);
        before != self.left
    }
    fn wheel(&mut self, notches: i32) {
        self.set_left(self.left - notches * STEP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Form;

    fn items() -> DesktopItems {
        let regular = crate::text::stored("Tahoma", 11, false).unwrap();
        let bold = crate::text::stored("Tahoma", 11, true).unwrap();
        DesktopItems::new(
            vec![
                (System::MyDocuments, true),
                (System::MyComputer, true),
                (System::MyNetworkPlaces, false),
                (System::InternetExplorer, true),
                (System::RecycleBin, true),
            ],
            vec![System::InternetExplorer],
            &Fonts { regular: &regular, bold: &bold },
        )
    }

    #[test]
    fn a_box_ticks_and_unticks_its_icon_and_a_missing_program_grays_its_box() {
        let mut d = items();
        assert_eq!(d.focus, Part::Check(0), "the keyboard starts in the first box");
        d.space();
        assert_eq!(d.ticked(System::MyDocuments), Some(false));
        // Internet Explorer's program file is missing: its box is grayed and stays as it was.
        assert!(!d.enabled(Part::Check(4)));
        assert!(!d.toggle(System::InternetExplorer));
        assert!(!d.tab_stops().contains(&Part::Check(4)));
        // The access keys: N for My Network Places, R for the Recycle Bin.
        d.access('n');
        d.access('r');
        assert_eq!(d.ticked(System::MyNetworkPlaces), Some(true));
        assert_eq!(d.ticked(System::RecycleBin), Some(false));
        // A click on a box's words ticks it when the button comes up.
        let r = Form::rect(&d, Part::Check(1)).unwrap();
        let hit = Form::hit(&d, r.x + 30, r.y + 5);
        assert_eq!(hit, Some(Part::Check(1)));
        assert_eq!(d.press(hit, 0, 0), Press::Hold(Part::Check(1)));
        d.release(Part::Check(1));
        assert_eq!(d.ticked(System::MyComputer), Some(false));
        let chosen = d.chosen();
        assert_eq!(chosen.len(), 5);
        assert!(chosen.contains(&(System::MyComputer, false)) && chosen.contains(&(System::InternetExplorer, true)));
    }

    #[test]
    fn the_icon_list_scrolls_and_its_buttons_are_grayed() {
        let mut d = items();
        assert!(!d.enabled(Part::ChangeIcon) && !d.enabled(Part::RestoreDefault) && !d.enabled(Part::CleanNow));
        // XP's list: 5 icons 75 apart in a list 327 inside: 49 pixels to scroll, the thumb 253 long
        // (the capture's).
        assert_eq!(DesktopItems::max_left(), 49);
        assert_eq!(d.thumb().w, 253);
        d.focus = Part::IconList;
        d.key(Key::End, Mods::default());
        assert_eq!(d.sel, Some(4));
        assert_eq!(d.left, 49);
        d.key(Key::Home, Mods::default());
        assert_eq!((d.sel, d.left), (Some(0), 0));
        d.wheel(-10);
        assert_eq!(d.left, 49);
    }

    /// The whole way through Display Properties: Customize Desktop... opens on the page's choice,
    /// OK hands the boxes back (Apply lights, nothing applied yet), Display Properties' Apply or OK
    /// hands the change to the desktop once; Cancel at either level leaves it.
    #[test]
    fn hide_and_show_through_desktop_items_with_ok_apply_and_cancel() {
        use crate::display::form::{DisplayProperties, Part as Sheet};
        let regular = crate::text::stored("Tahoma", 11, false).unwrap();
        let bold = crate::text::stored("Tahoma", 11, true).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let xp_icons = [System::MyDocuments, System::MyComputer, System::MyNetworkPlaces, System::InternetExplorer, System::RecycleBin];
        let mut props = DisplayProperties::new_xp(crate::display::xp_default());
        assert!(!props.enabled(Sheet::CustomizeDesktop), "grayed without Bevel95's XP desktop");
        props.set_xp_icons(xp_icons.iter().map(|&s| (s, s != System::MyNetworkPlaces, s != System::InternetExplorer)).collect());
        assert!(props.enabled(Sheet::CustomizeDesktop) && !props.enabled(Sheet::Apply));

        // Desktop Items' Cancel: nothing handed back, nothing changed.
        {
            let (icons, missing) = props.xp_items().unwrap();
            let mut items = DesktopItems::new(icons, missing, &fonts);
            assert_eq!(items.ticked(System::MyNetworkPlaces), Some(false));
            assert!(!items.enabled(Part::Check(4)), "Internet Explorer's program is missing");
            items.toggle(System::MyComputer);
        }
        assert!(!props.enabled(Sheet::Apply));

        // Desktop Items' OK: Apply lights; the desktop has nothing yet.
        let (icons, missing) = props.xp_items().unwrap();
        let mut items = DesktopItems::new(icons, missing, &fonts);
        items.toggle(System::MyComputer);
        items.toggle(System::MyNetworkPlaces);
        props.take_xp_items(&items.chosen());
        assert!(props.enabled(Sheet::Apply));
        // Opened again before Apply, it shows the page's choice so far.
        let (again, _) = props.xp_items().unwrap();
        assert!(again.contains(&(System::MyComputer, false)) && again.contains(&(System::MyNetworkPlaces, true)));
        // Display Properties' Apply (or OK): the change once, then nothing more.
        let (back, off) = props.apply_icons();
        assert_eq!((back, off), (vec![System::MyNetworkPlaces], vec![System::MyComputer]));
        assert!(!props.enabled(Sheet::Apply));
        assert_eq!(props.apply_icons(), (Vec::new(), Vec::new()));
        // Display Properties' Cancel after Desktop Items' OK: the host closes without
        // `apply_icons`, so the desktop is left as it is (the page's choice is thrown away with it).
        let (icons, missing) = props.xp_items().unwrap();
        let mut items = DesktopItems::new(icons, missing, &fonts);
        items.toggle(System::RecycleBin);
        props.take_xp_items(&items.chosen());
        assert!(props.enabled(Sheet::Apply));
    }

    #[test]
    fn the_recycle_bins_row_fits_above_the_icon_list() {
        // Bevel95's third row lies inside the group, the group above the list.
        let bin = BOXES[2].1;
        assert!(bin.bottom() < ICONS_GROUP.bottom());
        assert!(ICONS_GROUP.bottom() < LIST.y);
        assert_eq!(ICONS_GROUP.h, 61 + TALLER_GROUP);
    }
}
