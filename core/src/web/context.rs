//! The page's right-click menus, as Internet Explorer 4 (98) and 5 (2000) showed them, in place of
//! the engine's own.
//!
//! Sources: the Reference PCs' captures for the page and a link (`win98-truecolor-ie-page-context-
//! menu`, `-link-context-menu-2`; `win2000-truecolor-ie-page-context-menu`, `-link-context-menu`),
//! and for 2000 the menus in IE 5's own shdoclc.dll (its browse-mode context menus: Default, Image,
//! Control, 1DSite Select, Anchor; read with `private/probes/ie/built/cut/menus.ps1`), which match
//! the captures. IE 4 kept its context menus in mshtml.dll, which was not copied off the 98 PC: its
//! picture, selection and text box menus are IE 5's without "Set as Desktop Item..." and without
//! the Cut and Paste IE 5 added to the link menu (PROVISIONAL).
//!
//! What works in this pass is enabled; the rest is grayed, submenus too. Each entry that works is
//! carried out by the engine's own command where it has one (`Action::engine_names`).

use crate::paint::{Menu, MenuEntry};
use crate::theme::Era;

/// What was right-clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Page,
    Link,
    /// A picture (`link`: inside a link).
    Picture { link: bool },
    Selection,
    TextBox,
}

/// What an entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Back,
    Forward,
    SelectAll,
    Refresh,
    Open,
    OpenInNewWindow,
    CopyShortcut,
    Copy,
    CopyPicture,
    Cut,
    Paste,
    Undo,
    Delete,
}

impl Action {
    /// The engine's own command names for it (the `Name` of its context menu items), first found
    /// first used.
    pub fn engine_names(self) -> &'static [&'static str] {
        match self {
            Action::Back => &["back"],
            Action::Forward => &["forward"],
            Action::SelectAll => &["selectAll"],
            Action::Refresh => &["reload"],
            Action::Open => &[],
            Action::OpenInNewWindow => &["openLinkInNewWindow"],
            Action::CopyShortcut => &["copyLinkLocation"],
            Action::Copy => &["copy"],
            Action::CopyPicture => &["copyImage"],
            Action::Cut => &["cut"],
            Action::Paste => &["paste"],
            Action::Undo => &["undo"],
            Action::Delete => &["delete"],
        }
    }
}

/// Select All where the engine offers no command of its own for it (its menu on a page or on
/// selected text has none): the document's own Select All, a fixed script.
pub const SELECT_ALL_SCRIPT: &str = "document.execCommand('selectAll');";

/// One entry: a line, a grayed submenu, or a label and what it does (`None`: grayed).
#[derive(Clone, Copy, Debug)]
enum Row {
    Line,
    Sub(&'static str),
    Item(&'static str, Option<Action>),
}

use Action::*;
use Row::{Item, Line, Sub};

fn rows(era: Era, target: Target) -> Vec<Row> {
    let ie5 = era == Era::Win2000;
    let mut r = Vec::new();
    match target {
        Target::Page => {
            r.extend([Item("&Back", Some(Back)), Item("F&orward", Some(Forward)), Line]);
            r.extend([Item("&Save Background As...", None), Item("Set as &Wallpaper", None), Item("&Copy Background", None)]);
            if ie5 {
                r.push(Item("Set as &Desktop Item...", None));
            }
            r.extend([Line, Item("Select &All", Some(SelectAll))]);
            if ie5 {
                r.push(Item("&Paste", None));
            }
            r.extend([Line, Item("Create Shor&tcut", None), Item("Add to &Favorites...", None), Item("&View Source", None), Line]);
            r.push(Sub(if ie5 { "&Encoding" } else { "&Language" }));
            r.extend([Line, Item("Pr&int", None), Item("&Refresh", Some(Refresh)), Line, Item("&Properties", None)]);
        }
        Target::Link => {
            r.extend([Item("&Open", Some(Open)), Item("Open in &New Window", Some(OpenInNewWindow)), Item("Save Target &As...", None), Item("&Print Target", None), Line]);
            if ie5 {
                r.extend([Item("Cut", None), Item("&Copy", None), Item("Copy Shor&tcut", Some(CopyShortcut)), Item("&Paste", None)]);
            } else {
                r.push(Item("Copy Shor&tcut", Some(CopyShortcut)));
            }
            r.extend([Line, Item("Add to &Favorites...", None), Line, Item("P&roperties", None)]);
        }
        Target::Picture { link } => {
            if link {
                r.extend([Item("&Open Link", Some(Open)), Item("Open Link in &New Window", Some(OpenInNewWindow)), Item("Save Target &As...", None), Item("&Print Target", None), Line]);
            }
            r.extend([Item("S&how Picture", None), Item("&Save Picture As...", None), Item("Set as &Wallpaper", None)]);
            if ie5 {
                r.push(Item("Set as &Desktop Item...", None));
            }
            r.extend([Line, Item("Cu&t", None), Item("&Copy", Some(CopyPicture)), Item("Copy Shor&tcut", link.then_some(CopyShortcut)), Item("&Paste", None)]);
            r.extend([Line, Item("Add to &Favorites...", None), Line, Item("P&roperties", None)]);
        }
        Target::Selection => {
            r.extend([Item("Cu&t", None), Item("&Copy", Some(Copy)), Item("Paste", None), Item("Select &All", Some(SelectAll)), Item("&Print", None)]);
        }
        Target::TextBox => {
            r.extend([Item("&Undo", Some(Undo)), Line, Item("Cu&t", Some(Cut)), Item("&Copy", Some(Copy)), Item("&Paste", Some(Paste)), Item("&Delete", Some(Delete)), Line]);
            r.push(Item("Select &All", Some(SelectAll)));
        }
    }
    r
}

/// What the menu needs to know: Back and Forward, and which actions the engine offered (an action
/// the engine has no command for is grayed, except Open, which the program does itself).
#[derive(Clone, Debug, Default)]
pub struct MenuState {
    pub can_back: bool,
    pub can_forward: bool,
    /// The engine's command names offered for this click.
    pub offered: Vec<String>,
}

impl MenuState {
    fn usable(&self, action: Action) -> bool {
        match action {
            Back if !self.can_back => false,
            Forward if !self.can_forward => false,
            // The program's own (Open), or the page's own command where the engine offers none on
            // a page or a selection (Select All: `select_all_script`).
            Open | SelectAll => true,
            a => a.engine_names().iter().any(|n| self.offered.iter().any(|o| o == n)),
        }
    }
}

/// The menu for a right-click on `target`, and what each of its entries does (`None`: a line, a
/// submenu, a grayed entry).
pub fn menu(era: Era, target: Target, state: &MenuState) -> (Menu, Vec<Option<Action>>) {
    let rows = rows(era, target);
    let mut actions = Vec::new();
    let entries = rows
        .iter()
        .map(|row| match *row {
            Line => {
                actions.push(None);
                MenuEntry::separator()
            }
            Sub(label) => {
                actions.push(None);
                MenuEntry { disabled: true, ..MenuEntry::submenu(label, None) }
            }
            Item(label, action) => {
                let usable = action.filter(|&a| state.usable(a));
                actions.push(usable);
                MenuEntry { disabled: usable.is_none(), ..MenuEntry::item(label, None) }
            }
        })
        .collect();
    (Menu::new(entries), actions)
}

/// Which menu a right-click gets, from what the engine says of the place: a text box first, then a
/// link, a picture, selected text, else the page.
pub fn target_of(editable: bool, link: bool, picture: bool, selection: bool) -> Target {
    if editable {
        Target::TextBox
    } else if picture {
        Target::Picture { link }
    } else if link {
        Target::Link
    } else if selection {
        Target::Selection
    } else {
        Target::Page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(m: &Menu) -> Vec<String> {
        m.entries.iter().map(|e| if e.label.is_empty() { "-".into() } else { e.label.replace('&', "") }).collect()
    }

    fn all_offered() -> MenuState {
        let offered = ["back", "forward", "reload", "selectAll", "openLinkInNewWindow", "copyLinkLocation", "copy", "copyImage", "cut", "paste", "undo", "delete"];
        MenuState { can_back: true, can_forward: false, offered: offered.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn the_page_menu_is_each_internet_explorer_s() {
        let (m98, a98) = menu(Era::Win98, Target::Page, &all_offered());
        assert_eq!(
            labels(&m98),
            ["Back", "Forward", "-", "Save Background As...", "Set as Wallpaper", "Copy Background", "-", "Select All", "-", "Create Shortcut", "Add to Favorites...", "View Source", "-", "Language", "-", "Print", "Refresh", "-", "Properties"]
        );
        assert_eq!((a98[0], a98[1], a98[7], a98[16]), (Some(Back), None, Some(SelectAll), Some(Refresh)), "Forward grayed: nowhere to go");
        let (m2k, _) = menu(Era::Win2000, Target::Page, &all_offered());
        assert_eq!(labels(&m2k)[3..10], ["Save Background As...", "Set as Wallpaper", "Copy Background", "Set as Desktop Item...", "-", "Select All", "Paste"]);
        assert!(m2k.entries[9].disabled, "2000's Paste grayed, as on the PC");
    }

    #[test]
    fn the_link_picture_selection_and_text_box_menus() {
        let s = all_offered();
        let (m, a) = menu(Era::Win98, Target::Link, &s);
        assert_eq!(labels(&m), ["Open", "Open in New Window", "Save Target As...", "Print Target", "-", "Copy Shortcut", "-", "Add to Favorites...", "-", "Properties"]);
        assert_eq!((a[0], a[1], a[5]), (Some(Open), Some(OpenInNewWindow), Some(CopyShortcut)));
        let (m, _) = menu(Era::Win2000, Target::Link, &s);
        assert_eq!(labels(&m)[5..9], ["Cut", "Copy", "Copy Shortcut", "Paste"]);
        let (m, a) = menu(Era::Win2000, Target::Picture { link: false }, &s);
        assert_eq!(labels(&m)[..3], ["Show Picture", "Save Picture As...", "Set as Wallpaper"]);
        assert!(m.entries[0].disabled && m.entries[1].disabled, "Show Picture and Save Picture As grayed");
        assert_eq!(a[6], Some(CopyPicture));
        let (m, _) = menu(Era::Win98, Target::Picture { link: true }, &s);
        assert_eq!(labels(&m)[0], "Open Link");
        let (m, a) = menu(Era::Win2000, Target::Selection, &s);
        assert_eq!(labels(&m), ["Cut", "Copy", "Paste", "Select All", "Print"]);
        assert_eq!((a[1], a[3]), (Some(Copy), Some(SelectAll)));
        let (m, a) = menu(Era::Win98, Target::TextBox, &s);
        assert_eq!(labels(&m), ["Undo", "-", "Cut", "Copy", "Paste", "Delete", "-", "Select All"]);
        assert!(a.iter().flatten().count() == 6);
    }

    #[test]
    fn what_the_engine_does_not_offer_is_grayed() {
        let s = MenuState { can_back: true, can_forward: true, offered: vec!["copy".into()] };
        let (m, a) = menu(Era::Win98, Target::TextBox, &s);
        assert_eq!(a.iter().flatten().collect::<Vec<_>>(), vec![&Copy, &SelectAll], "Select All by the page's own command");
        assert!(m.entries[0].disabled, "no undo offered");
        assert_eq!(target_of(true, true, false, true), Target::TextBox);
        assert_eq!(target_of(false, true, true, false), Target::Picture { link: true });
        assert_eq!(target_of(false, true, false, true), Target::Link);
        assert_eq!(target_of(false, false, false, true), Target::Selection);
    }
}
