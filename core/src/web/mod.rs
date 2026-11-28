//! Internet Explorer, a first pass (the owner, 2026-11-27: "4 in 98, and 5 in 2000"): IE 4.01 SP1's
//! window in the Windows 98 look, IE 5.01 SP4's in the Windows 2000 look, measured on the owner's
//! Reference PCs (`private/probes/ie/survey.md`; captures `<era>-truecolor-ie-*`). Under the 95 look
//! it shows the 98 one for now (PROVISIONAL: Windows 95's own was IE 3, nothing Bevel95 paints yet).
//!
//! Bevel95 paints the whole frame; the page inside is a real web engine's window, laid over the
//! sunken pane by the program (`view_rect`). The frame is the folder window's (98's and 2000's
//! folder windows ARE Internet Explorer's frame, survey part 5): the rebar with its menu band, logo
//! box, toolbar and address bands (`folder::explorer::browser_layout`, `paint`), the address combo
//! box and its typing (`folder::address::Field`), 2000's Go button; what differs is the browser's
//! own: its buttons (Back, Forward, Stop, Refresh, Home: `art`), the Links band collapsed at the
//! address row's end, the status bar's parts (98: the text, a progress part of 148, three of 22 and
//! the zone of 290; 2000: the text, two of 22, the zone of 151), the logo turning while a page loads
//! (`tick`), the title "<page title> - Microsoft Internet Explorer" and the menus (`menus`).
//!
//! Left out of this pass (survey part 9): Search, Favorites, History, Channels, Fullscreen, Mail,
//! Print and Edit on the toolbar, the lists beside Back and Forward and below the address, the Links
//! band's buttons, the Explorer Bars.

pub mod art;
pub mod menus;
pub mod nav;

use crate::fb::{Framebuffer, Icon, Rect};
use crate::folder::address::{EditKey, Field};
use crate::folder::explorer::{self, Chrome, Tool};
use crate::kit::{Effect, Form, Key, Mods, Pointer, Press};
use crate::paint::Menu;
use crate::text::{Font, Fonts};
use crate::theme::{Era, Theme};
use crate::window::{self, TitleButton};
use menus::{Command, MenuState};
use nav::Nav;

/// The parts of the window the mouse and keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Minimize,
    Maximize,
    Close,
    Icon,
    /// A menu bar title.
    Menu(usize),
    Tool(Tool),
    /// The little arrow beside Back or Forward (its list is not in this pass).
    Arrow(Tool),
    /// The address combo box's text, and its arrow button (its list is not in this pass).
    Address,
    AddressList,
    /// 2000's Go button.
    Go,
    Links,
}

/// The rows between the page's sunken edge and the frame with the status bar on: 2 of face, then
/// the parts (18 rows, sunken by one; `*-truecolor-ie-page-local`, windows 600x411).
const STATUS_ROWS: i32 = 20;
const PART_H: i32 = 18;

/// The status bar's fixed parts after the text (98: progress, three icon parts, the zone; 2000:
/// two icon parts and the zone).
fn fixed_parts(era: Era) -> &'static [i32] {
    if era == Era::Win2000 { &[22, 22, 151] } else { &[148, 22, 22, 22, 290] }
}

/// The window.
#[derive(Clone, Debug)]
pub struct BrowserWindow {
    pub era: Era,
    size: (i32, i32),
    maximized: bool,
    active: bool,
    title: String,
    icon: Icon,
    chrome: Chrome,
    bar: explorer::State,
    pressed: Option<Part>,
    /// The menu title chosen from the keyboard or whose menu is open.
    chosen: Option<usize>,
    menu_open: bool,
    by_keyboard: bool,
    pub field: Field,
    nav: Nav,
    pub status_bar: bool,
    /// The logo's frame now (0: at rest).
    logo: usize,
    /// Words shown in the page's pane when no web engine shows the page.
    note: Option<String>,
    font: Option<Font>,
}

impl BrowserWindow {
    /// The browser's look under the bar's `era`: 98's under 95 (PROVISIONAL, above).
    pub fn era_for(era: Era) -> Era {
        if era == Era::Win95 { Era::Win98 } else { era }
    }

    /// A window `size` big (1x pixels, frame included).
    pub fn new(era: Era, size: (i32, i32)) -> BrowserWindow {
        let era = Self::era_for(era);
        let mut w = BrowserWindow {
            era,
            size,
            maximized: false,
            active: true,
            title: String::new(),
            icon: art::picture(era, "title").unwrap_or_else(|| Icon { width: 16, height: 16, pixels: vec![0; 256] }),
            chrome: Chrome::default(),
            bar: explorer::State::default(),
            pressed: None,
            chosen: None,
            menu_open: false,
            by_keyboard: false,
            field: Field::default(),
            nav: Nav::default(),
            status_bar: true,
            logo: 0,
            note: None,
            font: None,
        };
        w.followed();
        w
    }

    /// The program's 16x16 picture (its title bar and taskbar button).
    pub fn icon(&self) -> &Icon {
        &self.icon
    }

    fn frame(&self) -> i32 {
        window::sizable_border(self.maximized)
    }

    /// The look changed: the new look's frame, pictures and menus.
    pub fn set_era(&mut self, era: Era) {
        self.era = Self::era_for(era);
        if let Some(icon) = art::picture(self.era, "title") {
            self.icon = icon;
        }
        self.bar = explorer::State::default();
        self.chosen = None;
        self.fit();
        self.followed();
    }

    /// Windows gave the window a new size (or maximized or restored it).
    pub fn resized(&mut self, size: (i32, i32), maximized: bool) {
        self.size = size;
        self.maximized = maximized;
        self.fit();
    }

    fn fit(&mut self) {
        if let Some(font) = &self.font {
            self.chrome = explorer::browser_layout(self.era, self.size.0, self.frame(), font, menus::titles(self.era));
        }
    }

    /// The page's pane with its 2-pixel sunken edge.
    pub fn page(&self) -> Rect {
        let f = self.frame();
        let top = self.chrome.list_top();
        let bottom = self.size.1 - f - if self.status_bar { STATUS_ROWS } else { 0 };
        Rect::new(f, top, self.size.0 - 2 * f, (bottom - top).max(0))
    }

    /// Where the web engine's window goes: inside the pane's edge (1x pixels of the window).
    pub fn view_rect(&self) -> Rect {
        let p = self.page();
        Rect::new(p.x + 2, p.y + 2, (p.w - 4).max(0), (p.h - 4).max(0))
    }

    /// Words for the page's pane when no engine shows the page (`None`: one does).
    pub fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }

    pub fn nav(&self) -> &Nav {
        &self.nav
    }

    /// Changes what is known of the page; the title and the address bar follow.
    pub fn with_nav(&mut self, f: impl FnOnce(&mut Nav)) {
        f(&mut self.nav);
        self.followed();
    }

    /// The title, the address and the buttons follow the page.
    fn followed(&mut self) {
        self.title = self.nav.window_title();
        let address = self.nav.address();
        if self.field.place_text != address || self.field.text.is_empty() && !address.is_empty() {
            self.field.place_known(&address);
        }
        self.bar.grayed.clear();
        if !self.nav.can_back {
            self.bar.grayed.push(Tool::Back);
        }
        if !self.nav.can_forward {
            self.bar.grayed.push(Tool::Forward);
        }
        if !self.nav.loading {
            self.logo = 0;
        }
    }

    /// The logo's timer (about 47 ms, IE 5's measured rate; PROVISIONAL for IE 4, never caught
    /// turning): the next frame while a page loads, the resting one after. True if it changed.
    pub fn tick(&mut self) -> bool {
        if self.nav.loading {
            self.logo = (self.logo + 1) % art::logo_frames(self.era);
            true
        } else {
            std::mem::take(&mut self.logo) != 0
        }
    }

    pub fn logo_frame(&self) -> usize {
        self.logo
    }

    /// What the address bar's text asks for (the typed address, trimmed).
    pub fn typed_address(&self) -> String {
        self.field.text.trim().to_string()
    }

    /// The typed address was sent (Enter, Go): the address bar lets go of the keyboard (the page
    /// takes it) and shows the page's address from now on, as the page arrives.
    pub fn address_sent(&mut self) {
        self.field.blur();
        self.field.edited = false;
    }

    pub fn toggle_status_bar(&mut self) {
        self.status_bar = !self.status_bar;
    }

    fn menu_state(&self) -> MenuState {
        MenuState { status_bar: self.status_bar, can_back: self.nav.can_back, can_forward: self.nav.can_forward }
    }

    // The menu bar, for the platform's menu tracking (`winkit::menu::MenuBar`).

    pub fn title_rect(&self, title: usize) -> Option<Rect> {
        self.chrome.titles.get(title).copied()
    }

    pub fn menu(&self, title: usize) -> (Era, Menu) {
        let mut m = menus::menu(self.era, title, self.menu_state());
        m.show_keys = self.era != Era::Win2000 || self.by_keyboard;
        m.dotted_disabled_keys = false;
        (self.era, m)
    }

    pub fn show_menu(&mut self, title: Option<usize>) {
        self.chosen = title;
        self.menu_open = title.is_some();
        if title.is_none() {
            self.by_keyboard = false;
            self.bar.show_keys = false;
        }
    }

    pub fn back_to_bar(&mut self, title: usize) {
        self.chosen = Some(title);
        self.menu_open = false;
        self.by_keyboard = true;
        self.bar.show_keys = true;
    }

    pub fn reached_by_keyboard(&mut self, by_keyboard: bool) {
        self.by_keyboard = by_keyboard;
    }

    pub fn command_at(&self, title: usize, row: usize) -> Option<Command> {
        menus::command_at(self.era, title, row)
    }

    /// Whether a toolbar button can be used now.
    pub fn tool_enabled(&self, tool: Tool) -> bool {
        match tool {
            Tool::Back => self.nav.can_back,
            Tool::Forward => self.nav.can_forward,
            _ => true,
        }
    }

    fn title_button(part: Part) -> Option<TitleButton> {
        match part {
            Part::Minimize => Some(TitleButton::Minimize),
            Part::Maximize => Some(TitleButton::Maximize),
            Part::Close => Some(TitleButton::Close),
            _ => None,
        }
    }

    fn icon_rect(&self) -> Rect {
        let f = self.frame();
        Rect::new(f + 2, f + 1, 16, 16)
    }

    /// The status bar's parts: the text's first, the zone's last.
    pub fn status_parts(&self) -> Vec<Rect> {
        let f = self.frame();
        let (w, h) = self.size;
        let y = h - f - (STATUS_ROWS - 2);
        let fixed = fixed_parts(self.era);
        let total: i32 = fixed.iter().sum::<i32>() + 2 * fixed.len() as i32;
        let text_w = (w - 2 * f - total).max(0);
        let mut parts = vec![Rect::new(f, y, text_w, PART_H)];
        let mut x = f + text_w + 2;
        for &pw in fixed {
            parts.push(Rect::new(x, y, pw, PART_H));
            x += pw + 2;
        }
        parts
    }

    fn paint_status(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        let f = self.frame();
        let (w, h) = self.size;
        fb.fill(Rect::new(f, h - f - STATUS_ROWS, w - 2 * f, STATUS_ROWS), c.face);
        let grip_x = if self.maximized { w - f } else { w - f - 13 };
        let parts = self.status_parts();
        let last = parts.len() - 1;
        // Where a part's picture and words go inside its edge (as the folder window's zone).
        let (ix, tx) = if self.era == Era::Win2000 { (1, 21) } else { (2, 22) };
        for (k, part) in parts.iter().enumerate() {
            if part.w <= 0 || part.x >= grip_x + 13 {
                continue;
            }
            fb.frame(*part, c.shadow, c.highlight);
            let right = (part.right() - 1).min(grip_x - 2);
            let inner = Rect::new(part.x + 1, part.y + 1, (right - part.x - 1).max(0), PART_H - 2);
            let mut cell = Framebuffer::new(inner.w, inner.h, c.face);
            if k == 0 {
                if let Some(p) = art::picture(self.era, "st_page") {
                    crate::colors16::draw_picture(&mut cell, theme, &p, ix, 0);
                }
                font.draw(&mut cell, tx, 1, &self.nav.status_words(), c.text);
            } else if k == 1 && self.era == Era::Win98 && self.nav.progress > 0 {
                // PROVISIONAL: the progress part as Windows' progress bar of the day draws (chunks of
                // the selection color); IE 4's was never caught filling (no network on the PCs).
                let full = (inner.w - 2) * i32::from(self.nav.progress) / 100;
                let chunk = 6;
                let mut x = 1;
                while x + chunk <= full + 1 {
                    cell.fill(Rect::new(x, 1, chunk, inner.h - 2), c.menu_highlight);
                    x += chunk + 2;
                }
            } else if k == last {
                let (picture, words) = match (self.nav.local(), self.era) {
                    (true, _) => ("z_mycomputer", "My Computer"),
                    (false, Era::Win2000) => ("z_internet", "Internet"),
                    (false, _) => ("z_internet", "Internet zone"),
                };
                // 2000's Internet zone picture was never captured (no network): its words alone.
                if let Some(p) = art::picture(self.era, picture) {
                    crate::colors16::draw_picture(&mut cell, theme, &p, ix, 0);
                }
                font.draw(&mut cell, tx, 1, words, c.text);
            }
            fb.blit(&cell, inner.x, inner.y);
        }
        if !self.maximized {
            crate::folder::paint_grip(fb, theme, w, h, f);
        }
    }

    fn open_menu_by_keyboard(&mut self, title: usize) -> Vec<Effect<Part>> {
        self.by_keyboard = true;
        self.bar.show_keys = true;
        vec![Effect::Activate(Part::Menu(title))]
    }

    fn title_rows(&self, y: i32) -> bool {
        let f = self.frame();
        (f..f + window::CAPTION_H).contains(&y)
    }
}

impl Form for BrowserWindow {
    type Part = Part;

    fn title(&self) -> &str {
        &self.title
    }

    fn size(&self) -> (i32, i32) {
        self.size
    }

    fn layout(&mut self, fonts: &Fonts) {
        if self.font.is_none() {
            self.font = Some(fonts.regular.clone());
        }
        self.fit();
    }

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let pressed = self.pressed.and_then(Self::title_button);
        window::paint_sizable_frame(fb, theme, fonts, self.era, &self.title, &self.icon, self.active, pressed, self.maximized);
        let mut bar = self.bar.clone();
        bar.chosen_title = self.chosen.filter(|_| self.menu_open || self.by_keyboard);
        if self.chosen.is_some() && !self.menu_open {
            bar.hot_title = self.chosen;
            bar.chosen_title = None;
        }
        if let Some(Part::Tool(t)) = self.pressed {
            bar.pressed_tool = Some(t);
        }
        bar.pressed_go = self.pressed == Some(Part::Go);
        explorer::paint(fb, theme, fonts, self.era, &self.chrome, menus::titles(self.era), &bar);
        // The logo turning: its frame over the resting picture, 8 into the black box.
        if self.logo != 0
            && let Some(p) = art::logo_frame(self.era, self.logo)
        {
            let t = self.chrome.throbber;
            crate::colors16::draw_picture(fb, theme, &p, t.x + art::LOGO_X, t.y);
        }
        let f = &self.field;
        let page_icon = art::picture(self.era, "s_page");
        let look = explorer::AddressLook {
            icon: page_icon.as_ref(),
            text: &f.text,
            selection: (f.focused && self.active).then(|| f.selection()),
            caret: (f.focused && self.active && f.caret_on).then_some(f.caret),
            list_open: false,
            scroll: f.fit(fonts.regular, self.chrome.combo_button.x - self.chrome.address_text_at().0),
        };
        explorer::paint_address(fb, theme, fonts, &self.chrome, &look);
        let page = self.page();
        if page.w > 4 && page.h > 4 {
            fb.frame(page, c.shadow, c.highlight);
            fb.frame(page.inset(1, 1, 1, 1), c.dark_shadow, c.light);
            let inside = self.view_rect();
            fb.fill(inside, crate::desktop_icons::WINDOW);
            if let Some(note) = &self.note {
                let mut text = Framebuffer::new(inside.w, inside.h.min(40), crate::desktop_icons::WINDOW);
                fonts.regular.draw(&mut text, 8, 8, note, crate::desktop_icons::WINDOW_TEXT);
                fb.blit(&text, inside.x, inside.y);
            }
        }
        if self.status_bar {
            self.paint_status(fb, theme, fonts.regular);
        }
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let w = self.size.0;
        for (part, button) in [(Part::Minimize, TitleButton::Minimize), (Part::Maximize, TitleButton::Maximize), (Part::Close, TitleButton::Close)] {
            if window::sizable_button_rect(w, self.maximized, button).contains(x, y) {
                return Some(part);
            }
        }
        if self.icon_rect().contains(x, y) {
            return Some(Part::Icon);
        }
        let ch = &self.chrome;
        if let Some(i) = ch.titles.iter().position(|r| r.contains(x, y)) {
            return Some(Part::Menu(i));
        }
        for b in &ch.buttons {
            if b.main.contains(x, y) {
                return Some(Part::Tool(b.tool));
            }
            if b.arrow.is_some_and(|a| a.contains(x, y)) {
                return Some(Part::Arrow(b.tool));
            }
        }
        if ch.combo_button.contains(x, y) {
            return Some(Part::AddressList);
        }
        if ch.combo.contains(x, y) {
            return Some(Part::Address);
        }
        if ch.go.is_some_and(|g| g.contains(x, y)) {
            return Some(Part::Go);
        }
        if ch.links.is_some_and(|l| l.contains(x, y)) {
            return Some(Part::Links);
        }
        None
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let ch = &self.chrome;
        match part {
            Part::Minimize | Part::Maximize | Part::Close => {
                Self::title_button(part).map(|b| window::sizable_button_rect(self.size.0, self.maximized, b))
            }
            Part::Icon => Some(self.icon_rect()),
            Part::Menu(i) => ch.titles.get(i).copied(),
            Part::Tool(t) => ch.buttons.iter().find(|b| b.tool == t).map(|b| b.main),
            Part::Arrow(t) => ch.buttons.iter().find(|b| b.tool == t).and_then(|b| b.arrow),
            Part::Address => Some(ch.combo),
            Part::AddressList => Some(ch.combo_button),
            Part::Go => ch.go,
            Part::Links => ch.links,
        }
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Tool(t) => self.tool_enabled(t),
            _ => true,
        }
    }

    fn focus(&self) -> Part {
        Part::Address
    }

    fn set_focus(&mut self, part: Part) {
        if part == Part::Address && !self.field.focused {
            self.field.focus();
        }
    }

    fn tab_stops(&self) -> Vec<Part> {
        vec![Part::Address]
    }

    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }

    /// A key was used: 2000 underlines the access keys from now on (98 always does).
    fn show_keys(&mut self) {
        self.bar.show_keys = true;
    }

    fn enter(&self) -> Part {
        Part::Go
    }

    fn escape(&self) -> Part {
        Part::Tool(Tool::Stop)
    }

    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        if let (Some(i), false) = (self.chosen, self.menu_open) {
            let n = menus::titles(self.era).len();
            match key {
                Key::Left => self.chosen = Some((i + n - 1) % n),
                Key::Right => self.chosen = Some((i + 1) % n),
                Key::Down | Key::Up | Key::Enter => return Some(self.open_menu_by_keyboard(i)),
                Key::Modifier => {}
                _ => self.show_menu(None),
            }
            return Some(Vec::new());
        }
        const VK_F5: u16 = 0x74;
        if key == Key::Other(VK_F5) {
            return Some(vec![Effect::Activate(Part::Tool(Tool::Refresh))]);
        }
        if self.field.focused {
            return match key {
                Key::Enter => Some(vec![Effect::Activate(Part::Go)]),
                Key::Escape => {
                    let place = self.field.place_text.clone();
                    self.field.show(&place);
                    Some(Vec::new())
                }
                Key::Tab => Some(Vec::new()),
                _ => self.field.edit_key(key, mods).or(Some(Vec::new())),
            };
        }
        match key {
            Key::Escape => Some(vec![Effect::Activate(Part::Tool(Tool::Stop))]),
            Key::Tab | Key::Enter => {
                self.field.focus();
                Some(vec![Effect::Activate(Part::Address)])
            }
            _ => Some(Vec::new()),
        }
    }

    fn alt_key_with_mods(&mut self, key: Key, _mods: Mods) -> Option<Vec<Effect<Part>>> {
        let tool = match key {
            Key::Left => Tool::Back,
            Key::Right => Tool::Forward,
            Key::Home => Tool::Home,
            _ => return None,
        };
        Some(if self.tool_enabled(tool) { vec![Effect::Activate(Part::Tool(tool))] } else { Vec::new() })
    }

    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if self.field.focused && !ch.is_control() {
            self.field.key(EditKey::Char(ch), false);
        }
        Vec::new()
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let ch = ch.to_ascii_lowercase();
        // Alt+D: the address bar ("A&ddress").
        if ch == 'd' {
            self.field.focus();
            return vec![Effect::Activate(Part::Address)];
        }
        let found = menus::titles(self.era).iter().position(|t| {
            let mut it = t.chars();
            while let Some(c) = it.next() {
                if c == '&' {
                    return it.next().is_some_and(|k| k.to_ascii_lowercase() == ch);
                }
            }
            false
        });
        match found {
            Some(i) => self.open_menu_by_keyboard(i),
            None => Vec::new(),
        }
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        Vec::new()
    }

    fn press(&mut self, part: Option<Part>, _x: i32, _y: i32) -> Press<Part> {
        if part != Some(Part::Address) && self.field.focused {
            self.field.blur();
        }
        match part {
            Some(p @ (Part::Minimize | Part::Maximize | Part::Close)) => Press::Hold(p),
            Some(p @ (Part::Icon | Part::Menu(_))) => Press::Act(p),
            Some(Part::Tool(t)) if self.tool_enabled(t) => Press::Hold(Part::Tool(t)),
            Some(Part::Go) => Press::Hold(Part::Go),
            Some(Part::Address) => {
                // The first click selects the whole address (98's `address-clicked`).
                if !self.field.focused {
                    self.field.focus();
                }
                Press::Act(Part::Address)
            }
            Some(_) => Press::Done,
            None => Press::Nothing,
        }
    }

    fn double_click(&mut self, x: i32, y: i32) -> Option<Vec<Effect<Part>>> {
        // A double click on the title bar maximizes or restores.
        (self.hit(x, y).is_none() && self.title_rows(y)).then(|| vec![Effect::Activate(Part::Maximize)])
    }

    fn hover(&mut self, x: i32, y: i32) -> bool {
        let before = (self.bar.hot_title, self.bar.hot_tool, self.bar.hot_go);
        let part = self.hit(x, y);
        self.bar.hot_title = match part {
            Some(Part::Menu(i)) => Some(i),
            _ => None,
        };
        self.bar.hot_tool = match part {
            Some(Part::Tool(t)) if self.tool_enabled(t) => Some((t, false)),
            Some(Part::Arrow(t)) if self.tool_enabled(t) => Some((t, true)),
            _ => None,
        };
        self.bar.hot_go = part == Some(Part::Go);
        before != (self.bar.hot_title, self.bar.hot_tool, self.bar.hot_go)
    }

    fn pointer_left(&mut self) -> bool {
        let changed = self.bar.hot_title.is_some() || self.bar.hot_tool.is_some() || self.bar.hot_go;
        self.bar.hot_title = None;
        self.bar.hot_tool = None;
        self.bar.hot_go = false;
        changed
    }

    fn pointer(&self, x: i32, y: i32) -> Pointer {
        if self.chrome.combo_inside().contains(x, y) && !self.chrome.combo_button.contains(x, y) { Pointer::Text } else { Pointer::Arrow }
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn menu_key(&mut self) -> Vec<Effect<Part>> {
        if self.chosen.is_some() {
            self.show_menu(None);
        } else {
            self.chosen = Some(0);
            self.bar.show_keys = true;
        }
        Vec::new()
    }

    fn has_caret(&self) -> bool {
        self.field.focused && self.active
    }

    fn blink(&mut self, on: bool) {
        self.field.caret_on = on;
    }

    fn paste(&mut self, text: &str) {
        if self.field.focused {
            self.field.paste(text);
        }
    }

    fn take_copy(&mut self) -> Option<String> {
        self.field.copied.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> (Font, Font) {
        let r = Font::parse(include_str!("../../tests/fixtures/ms-sans-serif-11px.font")).unwrap();
        let b = Font::parse(include_str!("../../tests/fixtures/ms-sans-serif-11px-bold.font")).unwrap();
        (r, b)
    }

    fn window(era: Era, size: (i32, i32)) -> BrowserWindow {
        let (r, b) = fonts();
        let mut w = BrowserWindow::new(era, size);
        w.layout(&Fonts { regular: &r, bold: &b });
        w
    }

    #[test]
    fn the_frame_stands_where_internet_explorer_4_put_it() {
        // `win98-truecolor-ie-page-local`: a window 600x411.
        let w = window(Era::Win98, (600, 411));
        let ch = &w.chrome;
        assert_eq!((ch.menu_band.y, ch.tool_band.y, ch.address_band.y), (25, 49, 91));
        let b: Vec<_> = ch.buttons.iter().map(|b| (b.tool, b.main.x, b.main.w, b.arrow.map(|a| a.w))).collect();
        assert_eq!(
            b,
            vec![
                (Tool::Back, 15, 54, Some(14)),
                (Tool::Forward, 83, 54, Some(14)),
                (Tool::Stop, 151, 55, None),
                (Tool::Refresh, 206, 55, None),
                (Tool::Home, 261, 55, None),
            ]
        );
        assert_eq!(ch.combo.right(), 550, "the Links band after it");
        assert_eq!(ch.links.map(|l| l.x), Some(554));
        assert_eq!(w.page(), Rect::new(4, 118, 592, 269), "from the rebar to 20 above the frame");
        let parts: Vec<_> = w.status_parts().iter().map(|p| (p.x, p.w)).collect();
        assert_eq!(parts, vec![(4, 78), (84, 148), (234, 22), (258, 22), (282, 22), (306, 290)]);
        assert_eq!(w.status_parts()[0].y, 389);
    }

    #[test]
    fn the_frame_stands_where_internet_explorer_5_put_it() {
        // `win2000-truecolor-ie-page-local`, 600x411 (measured with MS Sans Serif here: the
        // buttons' places do not depend on the letters but Back's).
        let w = window(Era::Win2000, (600, 411));
        let ch = &w.chrome;
        let forward = ch.buttons[1];
        assert_eq!((forward.main.w, forward.arrow.map(|a| a.w)), (24, Some(13)));
        assert_eq!(ch.buttons[2].main.x, forward.arrow.unwrap().right(), "Stop right after Forward's arrow");
        assert_eq!(ch.buttons.iter().skip(2).map(|b| b.main.w).collect::<Vec<_>>(), vec![24, 24, 24]);
        let go = ch.go.unwrap();
        assert_eq!((ch.combo.right() + 2, go.w), (go.x, 43));
        assert_eq!((ch.combo.right(), go.x), (495, 497));
        assert_eq!(ch.links.map(|l| (l.x, l.right())), Some((544, 594)));
        let parts: Vec<_> = w.status_parts().iter().map(|p| (p.x, p.w)).collect();
        assert_eq!(parts, vec![(4, 391), (397, 22), (421, 22), (445, 151)]);
    }

    #[test]
    fn the_buttons_follow_the_page() {
        let mut w = window(Era::Win98, (600, 410));
        assert!(!w.enabled(Part::Tool(Tool::Back)) && !w.enabled(Part::Tool(Tool::Forward)));
        assert!(w.enabled(Part::Tool(Tool::Stop)) && w.enabled(Part::Tool(Tool::Home)));
        w.with_nav(|n| {
            n.starting("https://web.archive.org/");
            n.source_changed("https://web.archive.org/");
            n.history_changed(true, false);
        });
        assert!(w.enabled(Part::Tool(Tool::Back)));
        assert_eq!(w.field.text, "https://web.archive.org/");
        assert_eq!(w.title(), "https://web.archive.org/ - Microsoft Internet Explorer");
        assert_eq!(w.press(Some(Part::Tool(Tool::Forward)), 0, 0), Press::Done, "grayed Forward does nothing");
        // The logo turns while loading and rests after.
        assert!(w.tick());
        assert_eq!(w.logo_frame(), 1);
        w.with_nav(|n| {
            n.title_changed("Wayback Machine");
            n.completed();
        });
        assert_eq!(w.logo_frame(), 0);
        assert!(!w.tick());
        assert_eq!(w.title(), "Wayback Machine - Microsoft Internet Explorer");
    }

    #[test]
    fn a_typed_address_stays_until_the_page_changes() {
        let mut w = window(Era::Win2000, (600, 410));
        w.with_nav(|n| n.source_changed("https://a.example/"));
        w.press(Some(Part::Address), 0, 0);
        assert!(w.field.all_selected(), "the first click selects the whole address");
        for ch in "b.example".chars() {
            w.typed(ch);
        }
        w.with_nav(|n| n.title_changed("A"));
        assert_eq!(w.typed_address(), "b.example", "a title arriving leaves what was typed");
        assert_eq!(w.key(Key::Enter, Mods::default()), Some(vec![Effect::Activate(Part::Go)]));
        assert_eq!(w.key(Key::Escape, Mods::default()), Some(vec![]));
        assert_eq!(w.typed_address(), "https://a.example/", "Esc gives the page's address back");
        // Typed and sent: the next page's address shows (the live try of 2026-11-27: Back to the
        // start page left the typed address standing).
        w.press(Some(Part::Address), 0, 0);
        w.typed('x');
        w.address_sent();
        w.with_nav(|n| n.source_changed("https://c.example/"));
        assert_eq!(w.typed_address(), "https://c.example/");
    }

    #[test]
    fn alt_keys_go_back_and_forward() {
        let mut w = window(Era::Win98, (600, 410));
        assert_eq!(w.alt_key_with_mods(Key::Left, Mods::default()), Some(vec![]), "nowhere to go");
        w.with_nav(|n| n.history_changed(true, true));
        assert_eq!(w.alt_key_with_mods(Key::Left, Mods::default()), Some(vec![Effect::Activate(Part::Tool(Tool::Back))]));
        assert_eq!(w.alt_key_with_mods(Key::Right, Mods::default()), Some(vec![Effect::Activate(Part::Tool(Tool::Forward))]));
        assert_eq!(w.access('g'), vec![Effect::Activate(Part::Menu(3))], "98's Go");
        assert_eq!(w.access('d'), vec![Effect::Activate(Part::Address)]);
    }
}
