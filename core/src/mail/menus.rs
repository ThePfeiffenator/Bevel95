//! The main window's menus: Outlook Express 4's (MSIMNUI.DLL menu 38, `private/probes/outlook-express/
//! files/win98/MSIMNUI.DLL.txt`) with only the entries that work kept; a left-out entry is not there
//! and the separators close up (decisions.md, "Outlook Express", the list of what waits). Entries
//! that belong to work not connected yet (Send and Receive, Address Book) are there and grey.

use crate::paint::{Mark, Menu, MenuEntry};

pub const TITLES: [&str; 7] = ["&File", "&Edit", "&View", "&Go", "&Tools", "&Compose", "&Help"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Exit,
    Delete,
    MarkRead,
    MarkAllRead,
    MarkUnread,
    NextMessage,
    PreviousMessage,
    StatusBar,
    Refresh,
    Inbox,
    SendAndReceive,
    AddressBook,
    NewMessage,
    Reply,
    ReplyAll,
    Forward,
    About,
    /// Not in a menu: the folders' right-click menu (Deleted Items' Empty Folder).
    EmptyFolder,
    /// Not in a menu: the selected message in its own window (Enter, a double click).
    OpenMessage,
    /// Not in a menu: a right click on a folder (its menu: Open, Empty Folder) or on the message list.
    FolderMenu,
    ListMenu,
}

impl Command {
    /// Its label as 98's menu has it ("\t" before the shortcut).
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            Exit => "E&xit",
            Delete => "&Delete\tCtrl+D",
            MarkRead => "&Mark as Read\tCtrl+Q",
            MarkAllRead => "Mar&k All as Read",
            MarkUnread => "Mark as U&nread",
            NextMessage => "&Next Message\tCtrl+>",
            PreviousMessage => "&Previous Message\tCtrl+<",
            StatusBar => "&Status Bar",
            Refresh => "&Refresh\tF5",
            Inbox => "&Inbox\tCtrl+I",
            SendAndReceive => "Send and Rece&ive\tCtrl+M",
            AddressBook => "&Address Book...\tCtrl+Shift+B",
            NewMessage => "&New Message\tCtrl+N",
            Reply => "&Reply to Author\tCtrl+R",
            ReplyAll => "Reply to &All\tCtrl+Shift+R",
            Forward => "&Forward\tCtrl+F",
            About => "&About",
            EmptyFolder => "&Empty Folder",
            OpenMessage | FolderMenu | ListMenu => "&Open",
        }
    }
}

/// A folder's right-click menu (MSIMNUI.DLL's, `folder-context-menu-deleted-items`): Open (bold),
/// Empty Folder on Deleted Items; New Folder and Properties wait (not shown). Its rows' commands.
pub fn folder_menu(deleted: bool, can_empty: bool) -> (Menu, Vec<Option<Command>>) {
    let mut open = MenuEntry::item("&Open", None);
    open.bold = true;
    let mut entries = vec![open];
    let mut commands = vec![Some(Command::FolderMenu)];
    if deleted {
        entries.push(MenuEntry::separator());
        commands.push(None);
        let mut e = MenuEntry::item(Command::EmptyFolder.label(), None);
        e.disabled = !can_empty;
        entries.push(e);
        commands.push(Some(Command::EmptyFolder));
    }
    let mut m = Menu::new(entries);
    m.show_keys = true;
    (m, commands)
}

/// The message list's right-click menu (MSIMNUI.DLL's context menu of a mail folder) with the kept
/// entries: Open (bold) | Mark as Read, Mark as Unread | Delete | Reply to Author, Reply to All, Forward.
pub fn list_menu(enabled: &dyn Fn(Command) -> bool) -> (Menu, Vec<Option<Command>>) {
    let rows: [Option<(&str, Command)>; 10] = [
        Some(("&Open", Command::OpenMessage)),
        None,
        Some(("Mark as R&ead", Command::MarkRead)),
        Some(("Mark as U&nread", Command::MarkUnread)),
        None,
        Some(("&Delete", Command::Delete)),
        None,
        Some(("Reply to Aut&hor", Command::Reply)),
        Some(("Reply to A&ll", Command::ReplyAll)),
        Some(("&Forward", Command::Forward)),
    ];
    let mut entries = Vec::new();
    let mut commands = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        match row {
            None => {
                entries.push(MenuEntry::separator());
                commands.push(None);
            }
            Some((label, c)) => {
                let mut e = MenuEntry::item(label, None);
                e.disabled = !enabled(*c);
                e.bold = k == 0;
                entries.push(e);
                commands.push(Some(*c));
            }
        }
    }
    let mut m = Menu::new(entries);
    m.show_keys = true;
    (m, commands)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Do(Command),
    Line,
}

use Command::*;
use Row::{Do, Line};

const FILE: &[Row] = &[Do(Exit)];
const EDIT: &[Row] = &[Do(Delete), Line, Do(MarkRead), Do(MarkAllRead), Do(MarkUnread)];
const VIEW: &[Row] = &[Do(NextMessage), Do(PreviousMessage), Line, Do(StatusBar), Line, Do(Refresh)];
const GO: &[Row] = &[Do(Inbox)];
const TOOLS: &[Row] = &[Do(SendAndReceive), Line, Do(AddressBook)];
const COMPOSE: &[Row] = &[Do(NewMessage), Line, Do(Reply), Do(ReplyAll), Do(Forward)];
const HELP: &[Row] = &[Do(About)];

pub fn rows(title: usize) -> &'static [Row] {
    [FILE, EDIT, VIEW, GO, TOOLS, COMPOSE, HELP].get(title).copied().unwrap_or(&[])
}

/// The menu of `rows`, each entry grey or ticked as the window says.
pub fn menu(rows: &[Row], enabled: &dyn Fn(Command) -> bool, checked: &dyn Fn(Command) -> bool) -> Menu {
    let entries = rows
        .iter()
        .map(|row| match *row {
            Line => MenuEntry::separator(),
            Do(c) => {
                let mut e = MenuEntry::item(c.label(), None);
                e.disabled = !enabled(c);
                if checked(c) {
                    e.mark = Some(Mark::Check);
                }
                e
            }
        })
        .collect();
    Menu::new(entries)
}

pub fn command(rows: &[Row], row: usize) -> Option<Command> {
    match rows.get(row) {
        Some(Do(c)) => Some(*c),
        _ => None,
    }
}
