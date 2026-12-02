//! Notepad's menus: Windows 98's (NOTEPAD.EXE's menu 1, `private/probes/notepad/files/win98/NOTEPAD.EXE.txt`)
//! with what the first version leaves out taken away (Page Setup, Print, Set Font, Help Topics: a
//! left-out entry is not there and the separators close up).

use crate::paint::{Mark, Menu, MenuEntry};

pub const TITLES: [&str; 4] = ["&File", "&Edit", "&Search", "&Help"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    New,
    Open,
    Save,
    SaveAs,
    Exit,
    Undo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    TimeDate,
    WordWrap,
    Find,
    FindNext,
    About,
    /// Not in a menu: Ctrl+Y (Bevel95's own, with Undo's 50 steps).
    Redo,
}

impl Command {
    /// Its label as 98's menu has it ("\t" before the shortcut).
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            New => "&New",
            Open => "&Open...",
            Save => "&Save",
            SaveAs => "Save &As...",
            Exit => "E&xit",
            Undo => "&Undo\tCtrl+Z",
            Cut => "Cu&t\tCtrl+X",
            Copy => "&Copy\tCtrl+C",
            Paste => "&Paste\tCtrl+V",
            Delete => "De&lete\tDel",
            SelectAll => "Select &All",
            TimeDate => "Time/&Date\tF5",
            WordWrap => "&Word Wrap",
            Find => "&Find...",
            FindNext => "Find &Next\tF3",
            About => "&About Notepad",
            Redo => "&Redo",
        }
    }
}

/// A row of a menu: a command or a separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Do(Command),
    Line,
}

use Command::*;
use Row::{Do, Line};

const FILE: &[Row] = &[Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(Exit)];
const EDIT: &[Row] = &[Do(Undo), Line, Do(Cut), Do(Copy), Do(Paste), Do(Delete), Line, Do(SelectAll), Do(TimeDate), Line, Do(WordWrap)];
const SEARCH: &[Row] = &[Do(Find), Do(FindNext)];
const HELP: &[Row] = &[Do(About)];

pub fn rows(title: usize) -> &'static [Row] {
    match title {
        0 => FILE,
        1 => EDIT,
        2 => SEARCH,
        3 => HELP,
        _ => &[],
    }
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
