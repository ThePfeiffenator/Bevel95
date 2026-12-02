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
            OpenMessage => "&Open",
        }
    }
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
