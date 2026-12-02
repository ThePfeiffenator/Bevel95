//! Display Properties' Effects page (98 and 2000; GitHub issue 18, the owner's choice of
//! 2026-12-02: "the desktop icons, controlled by a classic like setting rather than a new
//! setting"). Each look's page from its Windows' own dialog template (98's PLUSTAB.DLL dialog 101,
//! 2000's plustab.dll dialog 2: `private/probes/effects/dialogs-*-plustab.txt`) and checked against
//! the Reference PCs' captures `vm/<pc>-truecolor-display-effects` (`core/tests/effects_pc.rs`).
//!
//! What the originals had: a group "Desktop icons" with a list view of the desktop's icons (My
//! Computer, My Documents, Network Neighborhood / My Network Places, Recycle Bin full and empty)
//! and two buttons to change their pictures (Change Icon..., Default Icon); 98 a box "Hide icons
//! when the desktop is viewed as a Web page"; a group "Visual effects" with five (98) or six and a
//! list (2000) of boxes.
//!
//! What departs, on purpose and as small as possible:
//! - The list shows every icon Bevel95 itself puts on the look's desktop
//!   (`desktop_icons::own_icon_list`, its program there), in the desktop's order; the Recycle Bin
//!   once (nothing changes its picture here). An icon taken off the desktop is drawn faded, as the
//!   look drew a cut icon (`desktop_icons::cut_picture`).
//! - The first button reads "Hide Icon" for an icon shown and "Show Icon" for one taken off (the
//!   owner: "replace change icon with show/hide or something like that"); the second "Show All"
//!   (puts every icon back), where the originals had Change Icon... and Default Icon, same places
//!   and sizes. A double click on an icon does what the first button does.
//! - Every other box (and 2000's list) is drawn as the original drew it with the original's ticks,
//!   but grayed: Bevel95 has none of these yet (as Windows 2000's Start Menu Settings' boxes).
//!
//! Nothing changes on the desktop before Apply or OK (the sheet's other page does the same).

use crate::desktop_icons::{self, CELL, ICON_X, ICON_Y, LABEL_Y, LINE_H, System};
use crate::dialog;
use crate::display::form::{ORIGIN, du, focus_dots};
use crate::fb::{Framebuffer, Rect};
use crate::properties::{check_box, group_box};
use crate::scroll::ScrollBar;
use crate::text::Font;
use crate::theme::{Era, Theme};

/// A list view's inside is white (Windows' COLOR_WINDOW in every look).
const WHITE: u32 = 0xFFFF_FFFF;
/// The list's icons take this much of the last cell (Windows' list view counts the last icon's
/// cell 71 wide, not 75: the Reference PCs' scroll thumb, 262 of 296 for five icons, gives 371).
const LAST_CELL: i32 = 71;
/// How far an arrow of the list's scroll bar moves it (PROVISIONAL: not measured).
pub const LINE: i32 = 16;

/// The "Desktop icons" group's list and its state: which icons, which show on the desktop (on the
/// page and as last applied), which is selected, how far the list is scrolled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effects {
    pub era: Era,
    pub icons: Vec<System>,
    /// Shown on the desktop, as the page says now.
    pub shown: Vec<bool>,
    /// As last applied (Apply is grayed while the page says the same).
    pub applied: Vec<bool>,
    pub sel: usize,
    /// How far the list is scrolled to the left, in pixels.
    pub left: i32,
    /// The selected icon has the focus rectangle: the page's capture showed none as it came up;
    /// a click or a key in the list gives it one, as Windows' list view did.
    pub item_focus: bool,
}

/// The page's places, from the look's dialog template.
pub struct Layout {
    pub icons_group: Rect,
    pub list: Rect,
    pub toggle: Rect,
    pub show_all: Rect,
    /// 98's "Hide icons when the desktop is viewed as a Web page".
    pub web: Option<Rect>,
    pub effects_group: Rect,
    /// The "Visual effects" boxes: place, words, the original's tick.
    pub checks: Vec<(Rect, &'static str, bool)>,
    /// 2000's list beside its first box ("Fade effect").
    pub combo: Option<Rect>,
}

/// The look's page (98 and 2000; 95 had no Effects page).
pub fn layout(era: Era) -> Layout {
    let o = ORIGIN;
    if era == Era::Win2000 {
        let checks = vec![
            (du(o, 15, 118, 154, 10), "Use &transition effects for menus and tooltips", true),
            (du(o, 15, 132, 108, 10), "&Smooth edges of screen fonts", false),
            (du(o, 15, 146, 210, 10), "Use &large icons", false),
            (du(o, 15, 160, 210, 10), "Show &icons using all possible colors", true),
            (du(o, 15, 174, 153, 10), "Show &window contents while dragging", true),
            (du(o, 15, 188, 210, 10), "&Hide keyboard navigation indicators until I use the Alt key", true),
        ];
        let combo = du(o, 173, 116, 64, 42);
        return Layout {
            icons_group: du(o, 7, 5, 237, 94),
            list: du(o, 15, 17, 221, 56),
            toggle: du(o, 111, 77, 60, 15),
            show_all: du(o, 176, 77, 60, 15),
            web: None,
            effects_group: du(o, 7, 106, 237, 99),
            checks,
            combo: Some(Rect::new(combo.x, combo.y, combo.w, 21)),
        };
    }
    let checks = vec![
        (du(o, 15, 139, 210, 10), "Use &large icons", false),
        (du(o, 15, 151, 210, 10), "Show &icons using all possible colors", true),
        (du(o, 15, 163, 210, 10), "Ani&mate windows, menus and lists", true),
        (du(o, 15, 175, 210, 10), "&Smooth edges of screen fonts", false),
        (du(o, 15, 187, 210, 10), "Show &window contents while dragging", false),
    ];
    Layout {
        icons_group: du(o, 7, 5, 237, 113),
        list: du(o, 15, 17, 221, 56),
        toggle: du(o, 111, 79, 60, 15),
        show_all: du(o, 176, 79, 60, 15),
        web: Some(du(o, 15, 102, 210, 10)),
        effects_group: du(o, 7, 127, 237, 77),
        checks,
        combo: None,
    }
}

/// The words of 98's grayed web box.
pub const WEB_TEXT: &str = "&Hide icons when the desktop is viewed as a Web page";
/// 2000's grayed list's entry.
pub const COMBO_TEXT: &str = "Fade effect";
pub const GROUP_ICONS: &str = "&Desktop icons";
pub const GROUP_EFFECTS: &str = "Visual effects";
/// The second button: every icon back (where the originals had "D&efault Icon").
pub const SHOW_ALL: &str = "Sh&ow All";

impl Effects {
    /// The page for `icons`, each with whether the desktop shows it now; the first selected.
    pub fn new(era: Era, icons: Vec<(System, bool)>) -> Effects {
        let shown: Vec<bool> = icons.iter().map(|&(_, on)| on).collect();
        Effects { era, icons: icons.into_iter().map(|(s, _)| s).collect(), applied: shown.clone(), shown, sel: 0, left: 0, item_focus: false }
    }

    /// The first button's words: "Hide I&con" for an icon shown, "Show I&con" for one taken off
    /// (the access key on the same letter in both, where the original's "&Change Icon..." had it
    /// free of the page's other keys).
    pub fn toggle_label(&self) -> &'static str {
        if self.shown.get(self.sel).copied().unwrap_or(true) { "Hide I&con" } else { "Show I&con" }
    }

    pub fn changed(&self) -> bool {
        self.shown != self.applied
    }

    /// The icons that change with OK or Apply: (put back, taken off), each against what was last
    /// applied (an icon taken off meanwhile by Delete on it is left as it is).
    pub fn changes(&self) -> (Vec<System>, Vec<System>) {
        let mut back = Vec::new();
        let mut off = Vec::new();
        for (i, &s) in self.icons.iter().enumerate() {
            match (self.applied[i], self.shown[i]) {
                (false, true) => back.push(s),
                (true, false) => off.push(s),
                _ => {}
            }
        }
        (back, off)
    }

    /// Apply or OK took the page's state.
    pub fn applied_now(&mut self) {
        self.applied = self.shown.clone();
    }

    /// The first button (or a double click): the selected icon shown or taken off.
    pub fn toggle(&mut self) -> bool {
        let Some(on) = self.shown.get_mut(self.sel) else { return false };
        *on = !*on;
        true
    }

    /// Show All: every icon shown (not the look's default set: `desktop_icons::default_hidden`).
    pub fn show_all(&mut self) -> bool {
        let changed = self.shown.iter().any(|on| !on);
        self.shown.iter_mut().for_each(|on| *on = true);
        changed
    }

    pub fn any_hidden(&self) -> bool {
        self.shown.iter().any(|on| !on)
    }

    /// The list's inside (its frame left out).
    fn inside(list: Rect) -> Rect {
        list.inset(2, 2, 2, 2)
    }

    /// How wide the icons are together.
    fn content_w(&self) -> i32 {
        if self.icons.is_empty() { 0 } else { (self.icons.len() as i32 - 1) * CELL + LAST_CELL }
    }

    /// The horizontal scroll bar (as a vertical one turned on its side: `bar` is 16 x length
    /// before turning), while the icons are wider than the list.
    fn bar(&self, list: Rect) -> Option<(Rect, ScrollBar)> {
        let inside = Self::inside(list);
        (self.content_w() > inside.w).then(|| {
            let bar = Rect::new(inside.x, inside.bottom() - 16, inside.w, 16);
            (bar, ScrollBar { bar: Rect::new(0, 0, 16, bar.w), total: self.content_w() as usize, page: inside.w as usize })
        })
    }

    /// Where the icons are drawn: the inside without the scroll bar.
    pub fn area(&self, list: Rect) -> Rect {
        let inside = Self::inside(list);
        match self.bar(list) {
            Some((bar, _)) => Rect::new(inside.x, inside.y, inside.w, bar.y - inside.y),
            None => inside,
        }
    }

    fn max_left(&self, list: Rect) -> i32 {
        (self.content_w() - Self::inside(list).w).max(0)
    }

    pub fn set_left(&mut self, list: Rect, left: i32) {
        self.left = left.clamp(0, self.max_left(list));
    }

    /// Scrolls so that the selected icon's cell shows.
    pub fn show_sel(&mut self, list: Rect) {
        let w = self.area(list).w;
        let x = self.sel as i32 * CELL;
        if x < self.left {
            self.left = x;
        } else if x + CELL > self.left + w {
            self.left = x + CELL - w;
        }
        self.set_left(list, self.left);
    }

    /// Selects icon `i` (clamped) and scrolls it into view.
    pub fn select(&mut self, list: Rect, i: usize) {
        if self.icons.is_empty() {
            return;
        }
        self.sel = i.min(self.icons.len() - 1);
        self.item_focus = true;
        self.show_sel(list);
    }

    /// Icon `i`'s cell's left edge on the window.
    fn cell_x(&self, list: Rect, i: usize) -> i32 {
        Self::inside(list).x + i as i32 * CELL - self.left
    }

    /// Icon `i`'s label: its lines and box (window pixels). `expanded`: shown in full (the
    /// selected icon while the list has the keyboard, as the desktop does).
    fn label(&self, font: &Font, list: Rect, i: usize, expanded: bool) -> (Vec<String>, Rect) {
        let name = self.icons[i].name_in(self.era);
        let lines = desktop_icons::label_lines(font, name, self.era, expanded);
        let w = lines.iter().map(|l| font.measure(l)).max().unwrap_or(0) + 4;
        let h = lines.len() as i32 * LINE_H + 2;
        (lines, Rect::new(self.cell_x(list, i) + (CELL - w).div_euclid(2), Self::inside(list).y + LABEL_Y, w, h))
    }

    /// Icon `i`'s picture's place.
    fn picture_at(&self, list: Rect, i: usize) -> Rect {
        Rect::new(self.cell_x(list, i) + ICON_X, Self::inside(list).y + ICON_Y, 32, 32)
    }

    /// What of each icon takes a click (its picture and its label), cut to the list's icon area;
    /// two rectangles per icon that shows.
    pub fn icon_rects(&self, font: &Font, list: Rect, focused: bool) -> Vec<(usize, Rect)> {
        let area = self.area(list);
        let cut = |r: Rect| {
            let (x0, y0) = (r.x.max(area.x), r.y.max(area.y));
            let (x1, y1) = (r.right().min(area.right()), r.bottom().min(area.bottom()));
            (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, x1 - x0, y1 - y0))
        };
        (0..self.icons.len())
            .flat_map(|i| [self.picture_at(list, i), self.label(font, list, i, focused && i == self.sel).1].into_iter().filter_map(cut).map(move |r| (i, r)))
            .collect()
    }

    /// The scroll bar's parts (left button, right button, thumb, the track before and after it).
    pub fn bar_parts(&self, list: Rect) -> Option<[Rect; 5]> {
        let (bar, sb) = self.bar(list)?;
        let r = sb.rects(self.left as usize);
        let turn = |t: Rect| Rect::new(bar.x + t.y, bar.y + t.x, t.h, t.w);
        Some([turn(r.up), turn(r.down), turn(r.thumb), turn(r.page_up), turn(r.page_down)])
    }

    /// Where the list is scrolled once the thumb, grabbed at `grab_left`, moved `dx`.
    pub fn dragged(&self, list: Rect, grab_left: i32, dx: i32) -> i32 {
        self.bar(list).map_or(0, |(_, sb)| sb.dragged(grab_left, dx) as i32)
    }

    /// The list: white, the icons with their names (the selected one as the look drew it while the
    /// list has the keyboard; Windows drew no selection in it otherwise), an icon taken off faded,
    /// the scroll bar.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_list(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font, list: Rect, focused: bool, held_left: bool, held_right: bool) {
        let c = &theme.colors;
        dialog::well(fb, list, c);
        let area = self.area(list);
        let mut tmp = Framebuffer::new(area.w, area.h, WHITE);
        let sixteen = theme.depth.reduced();
        for i in 0..self.icons.len() {
            let x = self.cell_x(list, i);
            if x >= area.right() || x + CELL <= area.x {
                continue;
            }
            let selected = focused && i == self.sel;
            let pic = self.picture_at(list, i);
            if let Some(icon) = desktop_icons::system_picture(self.era, self.icons[i], false, false, c.menu_highlight) {
                let icon = if self.shown[i] { icon } else { desktop_icons::cut_picture(self.era, &icon, WHITE) };
                let icon = if sixteen {
                    desktop_icons::sixteen_picture(theme, &icon, selected, (0, 0))
                } else if selected {
                    checkered(&icon, c.menu_highlight)
                } else {
                    icon
                };
                tmp.draw_icon(&icon, pic.x - area.x, pic.y - area.y);
            }
            let (lines, label) = self.label(font, list, i, selected);
            let at = Rect::new(label.x - area.x, label.y - area.y, label.w, label.h);
            let ink = if selected {
                tmp.fill(at, c.menu_highlight);
                c.menu_highlight_text
            } else {
                c.text
            };
            for (n, line) in lines.iter().enumerate() {
                let lx = at.x + 2 + (at.w - 4 - font.measure(line)) / 2;
                font.draw(&mut tmp, lx, at.y + n as i32 * LINE_H, line, ink);
            }
            if selected && self.item_focus {
                focus_dots(&mut tmp, theme, at, (0, 0));
            }
        }
        fb.blit(&tmp, area.x, area.y);
        if let Some((bar, sb)) = self.bar(list) {
            // Drawn upright and turned: the checkerboard follows the list's own window (as
            // Display Properties' other lists).
            let mut up = Framebuffer::new(16, bar.w, 0);
            sb.paint_from(&mut up, c, self.left as usize, held_left, held_right, (0, list.x + list.y - bar.x - bar.y));
            for y in 0..bar.w {
                for x in 0..16 {
                    fb.set(bar.x + y, bar.y + x, up.get(x, y));
                }
            }
        }
    }
}

/// A selected icon in this list, as both PCs drew it even in True Color (not the desktop's half
/// and half): every other pixel of the picture in the selection color, its own top-left pixel
/// among them, the see-through pixels left as they are (the captures' My Computer).
fn checkered(icon: &crate::fb::Icon, highlight: u32) -> crate::fb::Icon {
    let mut out = icon.clone();
    for y in 0..icon.height {
        for x in 0..icon.width {
            let i = (y * icon.width + x) as usize;
            if icon.pixels[i] >> 24 >= 0x80 && (x + y) % 2 == 0 {
                out.pixels[i] = highlight | 0xFF00_0000;
            }
        }
    }
    out
}

/// A grayed check box with its words etched, ticked as the original was (`r`: the control's
/// place from the template; the box centered in its height).
pub(crate) fn grayed_check(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, ticked: bool, keys: bool) {
    let c = &theme.colors;
    let y = r.y + (r.h - 13) / 2;
    check_box(fb, c, r.x, y, ticked, false, false);
    let tx = r.x + 18;
    font.draw_label(fb, (tx + 1, y + 1), label, i32::MAX, c.etch, keys);
    font.draw_label(fb, (tx, y), label, i32::MAX, c.shadow, keys);
}

/// A grayed drop-down list (2000's "Fade effect"): the face inside, the words gray, the arrow
/// grayed (as the Background page's Display list grays).
pub(crate) fn grayed_combo(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, text: &str) {
    let c = &theme.colors;
    let field = dialog::well(fb, r, c);
    fb.fill(field, c.face);
    font.draw(fb, field.x + 2, field.y + 2, text, c.shadow);
    let button = Rect::new(field.right() - 16, field.y, 16, field.h);
    dialog::drop_down(fb, button, c, false);
    for row in 0..4 {
        fb.hline(button.x + 4 + row, button.y + 6 + row, 7 - 2 * row, c.face);
    }
    for row in 0..4 {
        fb.hline(button.x + 5 + row, button.y + 7 + row, 7 - 2 * row, c.highlight);
    }
    for row in 0..4 {
        fb.hline(button.x + 4 + row, button.y + 6 + row, 7 - 2 * row, c.shadow);
    }
}

/// The page's two groups and their grayed boxes (the list and the buttons are drawn by the form).
pub(crate) fn paint_static(fb: &mut Framebuffer, theme: &Theme, font: &Font, l: &Layout, keys: bool) {
    let c = &theme.colors;
    // A group box's control rectangle starts at its label's top; the frame runs through its middle.
    let group = |fb: &mut Framebuffer, r: Rect, label: &str| group_box(fb, c, font, Rect::new(r.x, r.y + 6, r.w, r.h - 6), label, keys);
    group(fb, l.icons_group, GROUP_ICONS);
    group(fb, l.effects_group, GROUP_EFFECTS);
    if let Some(r) = l.web {
        grayed_check(fb, theme, font, r, WEB_TEXT, false, keys);
    }
    for &(r, label, ticked) in &l.checks {
        grayed_check(fb, theme, font, r, label, ticked, keys);
    }
    if let Some(r) = l.combo {
        grayed_combo(fb, theme, font, r, COMBO_TEXT);
    }
}
