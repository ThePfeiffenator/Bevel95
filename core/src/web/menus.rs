//! The browser's menus as each Internet Explorer had them: IE 4.01's File, Edit, View, Go,
//! Favorites, Help (Windows 98) and IE 5.01's File, Edit, View, Favorites, Tools, Help (Windows
//! 2000), their entries read off the Reference PCs' captures (`<era>-truecolor-ie-menu-*`).
//!
//! What works in this first pass is enabled: File > Close, View > Status Bar, Stop and Refresh,
//! 98's Go > Back, Forward and Home Page. Everything else shows grayed, the submenus too (2000's
//! View > Go To with them; Back, Forward and Home are on the toolbar and the keys). Left out
//! altogether: 98's File menu's list of open windows and the Favorites menu's folders.
//! PROVISIONAL: a few access keys the captures did not show clearly (2000's menus were opened from
//! the keyboard and show theirs; 98's Edit > Page shows none).

use crate::paint::{Mark, Menu, MenuEntry};
use crate::theme::Era;

/// What a menu entry does (the program carries it out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Close,
    StatusBar,
    Stop,
    Refresh,
    Back,
    Forward,
    Home,
    /// Bevel95's own View > Classic Scroll Bars (`web::scroll`): on unless switched off.
    ClassicScrollBars,
}

/// One entry: a line, a submenu (grayed in this pass), or an entry and what it does (`None`:
/// grayed).
#[derive(Clone, Copy, Debug)]
enum Row {
    Line,
    Sub(&'static str),
    Item(&'static str, Option<Command>),
}

use Command::*;
use Row::{Item, Line, Sub};

const TITLES_98: &[&str] = &["&File", "&Edit", "&View", "&Go", "F&avorites", "&Help"];
const TITLES_2000: &[&str] = &["&File", "&Edit", "&View", "F&avorites", "&Tools", "&Help"];

/// The menu bar's titles.
pub fn titles(era: Era) -> &'static [&'static str] {
    if era == Era::Win2000 { TITLES_2000 } else { TITLES_98 }
}

const FILE_98: &[Row] = &[
    Sub("&New"),
    Item("&Open...\tCtrl+O", None),
    Item("&Save\tCtrl+S", None),
    Item("Save &As...", None),
    Line,
    Item("Page Set&up...", None),
    Item("&Print...\tCtrl+P", None),
    Line,
    Sub("S&end"),
    Item("P&roperties", None),
    Line,
    Item("&Work Offline", None),
    Item("&Close", Some(Close)),
];

const EDIT_98: &[Row] = &[
    Item("Cu&t\tCtrl+X", None),
    Item("&Copy\tCtrl+C", None),
    Item("&Paste\tCtrl+V", None),
    Line,
    Item("Select &All\tCtrl+A", None),
    Line,
    Item("Page", None),
    Line,
    Item("&Find (on this page)...\tCtrl+F", None),
];

const VIEW_98: &[Row] = &[
    Sub("&Toolbars"),
    Item("&Status Bar", Some(StatusBar)),
    Sub("&Explorer Bar"),
    Line,
    Sub("Fo&nts"),
    Line,
    Item("Sto&p\tEsc", Some(Stop)),
    Item("&Refresh\tF5", Some(Refresh)),
    Line,
    Item("Sour&ce", None),
    Item("&Full Screen\tF11", None),
    Line,
    Item("Internet &Options...", None),
    Line,
    Item("Classic Scroll &Bars", Some(ClassicScrollBars)),
];

const GO_98: &[Row] = &[
    Item("&Back\tAlt+Left Arrow", Some(Back)),
    Item("&Forward\tAlt+Right Arrow", Some(Forward)),
    Item("&Up One Level", None),
    Line,
    Item("&Home Page", Some(Home)),
    Item("Channel &Guide", None),
    Item("&Search the Web", None),
    Line,
    Item("&Mail", None),
    Item("&News", None),
    Item("My &Computer", None),
    Item("&Address Book", None),
    Item("&Internet Call", None),
];

const FAVORITES_98: &[Row] = &[
    Item("&Add to Favorites...", None),
    Item("&Organize Favorites...", None),
    Line,
    Item("&Manage Subscriptions...", None),
    Item("&Update All Subscriptions", None),
];

const HELP_98: &[Row] = &[
    Item("&Contents and Index", None),
    Item("&Product Updates", None),
    Item("Web &Tutorial", None),
    Item("&Online Support", None),
    Sub("Microsoft on the &Web"),
    Line,
    Item("&About Internet Explorer", None),
];

const FILE_2000: &[Row] = &[
    Sub("&New"),
    Item("&Open...\tCtrl+O", None),
    Item("&Edit", None),
    Item("&Save\tCtrl+S", None),
    Item("Save &As...", None),
    Line,
    Item("Page Set&up...", None),
    Item("&Print...\tCtrl+P", None),
    Line,
    Sub("Sen&d"),
    Item("&Import and Export...", None),
    Line,
    Item("P&roperties", None),
    Item("&Work Offline", None),
    Item("&Close", Some(Close)),
];

const EDIT_2000: &[Row] = &[
    Item("Cu&t\tCtrl+X", None),
    Item("&Copy\tCtrl+C", None),
    Item("&Paste\tCtrl+V", None),
    Line,
    Item("Select &All\tCtrl+A", None),
    Line,
    Item("&Find (on This Page)...\tCtrl+F", None),
];

const VIEW_2000: &[Row] = &[
    Sub("&Toolbars"),
    Item("&Status Bar", Some(StatusBar)),
    Sub("&Explorer Bar"),
    Line,
    Sub("&Go To"),
    Item("Sto&p\tEsc", Some(Stop)),
    Item("&Refresh\tF5", Some(Refresh)),
    Line,
    Sub("Te&xt Size"),
    Sub("Enco&ding"),
    Line,
    Item("Sour&ce", None),
    Item("&Full Screen\tF11", None),
    Line,
    Item("Classic Scroll &Bars", Some(ClassicScrollBars)),
];

const FAVORITES_2000: &[Row] = &[Item("&Add to Favorites...", None), Item("&Organize Favorites...", None)];

const TOOLS_2000: &[Row] = &[
    Sub("&Mail and News"),
    Item("&Synchronize...", None),
    Item("Windows &Update", None),
    Line,
    Item("Show &Related Links", None),
    Line,
    Item("Internet &Options...", None),
];

const HELP_2000: &[Row] = &[
    Item("&Contents and Index", None),
    Item("Tip of the &Day", None),
    Item("For &Netscape Users", None),
    Item("&Tour", None),
    Item("Online &Support", None),
    Item("Send &Feedback", None),
    Line,
    Item("&About Internet Explorer", None),
];

fn rows(era: Era, title: usize) -> &'static [Row] {
    let all: [&[Row]; 6] = if era == Era::Win2000 {
        [FILE_2000, EDIT_2000, VIEW_2000, FAVORITES_2000, TOOLS_2000, HELP_2000]
    } else {
        [FILE_98, EDIT_98, VIEW_98, GO_98, FAVORITES_98, HELP_98]
    };
    all.get(title).copied().unwrap_or(&[])
}

/// What entry `row` of menu `title` does (`None`: a line, a submenu, a grayed entry).
pub fn command_at(era: Era, title: usize, row: usize) -> Option<Command> {
    match rows(era, title).get(row)? {
        Item(_, command) => *command,
        _ => None,
    }
}

/// What the menus need to know of the window to show their entries right.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuState {
    pub status_bar: bool,
    pub classic_scroll_bars: bool,
    pub can_back: bool,
    pub can_forward: bool,
}

fn usable(command: Command, s: MenuState) -> bool {
    match command {
        Back => s.can_back,
        Forward => s.can_forward,
        _ => true,
    }
}

/// Menu `title` as it shows now.
pub fn menu(era: Era, title: usize, s: MenuState) -> Menu {
    let entries = rows(era, title)
        .iter()
        .map(|row| match *row {
            Line => MenuEntry::separator(),
            Sub(label) => MenuEntry { disabled: true, ..MenuEntry::submenu(label, None) },
            Item(label, command) => {
                let on = match command {
                    Some(StatusBar) => s.status_bar,
                    Some(ClassicScrollBars) => s.classic_scroll_bars,
                    _ => false,
                };
                let mark = on.then_some(Mark::Check);
                MenuEntry { mark, disabled: !command.is_some_and(|c| usable(c, s)), ..MenuEntry::item(label, None) }
            }
        })
        .collect();
    Menu::new(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_works_is_enabled() {
        let s = MenuState { status_bar: true, classic_scroll_bars: true, can_back: false, can_forward: true };
        let go = menu(Era::Win98, 3, s);
        assert!(go.entries[0].disabled, "Back with nowhere to go");
        assert!(!go.entries[1].disabled, "Forward");
        assert!(!go.entries[4].disabled, "Home Page");
        assert!(go.entries[2].disabled, "Up One Level");
        assert_eq!(command_at(Era::Win98, 3, 4), Some(Home));
        let view = menu(Era::Win2000, 2, s);
        assert_eq!(view.entries[1].mark, Some(Mark::Check), "Status Bar ticked");
        assert!(view.entries[0].disabled, "Toolbars' submenu grayed in this pass");
        assert_eq!(command_at(Era::Win2000, 2, 5), Some(Stop));
        assert_eq!(command_at(Era::Win2000, 0, 14), Some(Close));
        assert_eq!(command_at(Era::Win98, 0, 12), Some(Close));
        assert_eq!(titles(Era::Win2000)[4], "&Tools");
        assert_eq!(command_at(Era::Win98, 9, 0), None, "no such menu");
        // Bevel95's own entry at the end of View, ticked while on.
        let view = menu(Era::Win98, 2, s);
        assert_eq!(view.entries.last().map(|e| (e.label.as_str(), e.mark)), Some(("Classic Scroll &Bars", Some(Mark::Check))));
        assert_eq!(command_at(Era::Win2000, 2, 14), Some(ClassicScrollBars));
    }
}
