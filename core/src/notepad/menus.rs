//! Notepad's menus, each Windows' own (NOTEPAD.EXE's menu 1 of each: `private/probes/notepad/files/<pc>/`):
//! - **98**: as the first version had it, with what it left out taken away (Page Setup, Print, Set Font,
//!   Help Topics: a left-out entry is not there and the separators close up). Kept so: its golden
//!   pictures stay as they are (a question for the owner in private/todo.md).
//! - **95**: 98's without Set Font, as 95 had it, and with every entry 95 shows (Page Setup..., Print,
//!   Help Topics: shown, their function not built: `Command::later`).
//! - **2000**: File Edit Format Help, the shortcut keys shown (Ctrl+N, O, S, P, F, H, G, A), Edit with
//!   Find, Find Next, Replace and Go To, Format with Word Wrap and Font.
//! - **XP**: 2000's and View > Status Bar.

use super::Edition;
use crate::paint::{Mark, Menu, MenuEntry};

/// 95's and 98's titles (98's first version).
pub const TITLES: [&str; 4] = ["&File", "&Edit", "&Search", "&Help"];
const TITLES_2000: [&str; 4] = ["&File", "&Edit", "F&ormat", "&Help"];
const TITLES_XP: [&str; 5] = ["&File", "&Edit", "F&ormat", "&View", "&Help"];

/// The menu bar's titles of `edition`.
pub fn titles(edition: Edition) -> &'static [&'static str] {
    match edition {
        Edition::Win95 | Edition::Win98 => &TITLES,
        Edition::Win2000 => &TITLES_2000,
        Edition::WinXp => &TITLES_XP,
    }
}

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
    /// 95's, 2000's and XP's File > Page Setup... (not built: `later`).
    PageSetup,
    /// 95's, 2000's and XP's File > Print (not built: `later`).
    Print,
    /// 95's, 2000's and XP's Help > Help Topics (no Help book yet: `later`).
    HelpTopics,
    /// 2000's and XP's Edit > Replace... (Windows' Replace window).
    Replace,
    /// 2000's and XP's Edit > Go To... ("Goto line").
    GoTo,
    /// 2000's and XP's Format > Font... (one face and size per look: `later`).
    Font,
    /// XP's View > Status Bar.
    StatusBar,
}

impl Command {
    /// Its label as `edition`'s menu has it ("\t" before the shortcut).
    pub fn label(self, edition: Edition) -> &'static str {
        use Command::*;
        let later = edition.lucida();
        match self {
            New if later => "&New\tCtrl+N",
            Open if later => "&Open...\tCtrl+O",
            Save if later => "&Save\tCtrl+S",
            Print if later => "&Print...\tCtrl+P",
            Print => "&Print",
            Find if later => "&Find...\tCtrl+F",
            SelectAll if later => "Select &All\tCtrl+A",
            New => "&New",
            Open => "&Open...",
            Save => "&Save",
            SaveAs => "Save &As...",
            PageSetup if later => "Page Set&up...",
            PageSetup => "Page Se&tup...",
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
            Replace => "&Replace...\tCtrl+H",
            GoTo => "&Go To...\tCtrl+G",
            Font => "&Font...",
            StatusBar => "&Status Bar",
            HelpTopics => "&Help Topics",
            About => "&About Notepad",
            Redo => "&Redo",
        }
    }

    /// Shown as the original showed it, its function not built in Bevel95 yet: it opens a plain
    /// message (`window::not_yet`; decisions.md, "Notepad in the 95, 2000 and XP looks").
    pub fn later(self) -> bool {
        matches!(self, Command::PageSetup | Command::Print | Command::HelpTopics | Command::Font)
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
/// 95's, 2000's and XP's File and Help (Page Setup, Print, Help Topics shown).
const FILE_ALL: &[Row] = &[Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(PageSetup), Do(Print), Line, Do(Exit)];
const HELP_ALL: &[Row] = &[Do(HelpTopics), Line, Do(About)];
const EDIT_2000: &[Row] =
    &[Do(Undo), Line, Do(Cut), Do(Copy), Do(Paste), Do(Delete), Line, Do(Find), Do(FindNext), Do(Replace), Do(GoTo), Line, Do(SelectAll), Do(TimeDate)];
const FORMAT: &[Row] = &[Do(WordWrap), Do(Font)];
const VIEW: &[Row] = &[Do(StatusBar)];

/// The rows of title `title`'s menu in `edition`.
pub fn rows_of(edition: Edition, title: usize) -> &'static [Row] {
    match (edition, title) {
        (Edition::Win98, 0) => FILE,
        (Edition::Win98, 3) => HELP,
        (Edition::Win95 | Edition::Win98, 1) => EDIT,
        (Edition::Win95 | Edition::Win98, 2) => SEARCH,
        (Edition::Win95, 0) => FILE_ALL,
        (Edition::Win95, 3) => HELP_ALL,
        (_, 0) => FILE_ALL,
        (_, 1) => EDIT_2000,
        (_, 2) => FORMAT,
        (Edition::WinXp, 3) => VIEW,
        (Edition::WinXp, 4) | (Edition::Win2000, 3) => HELP_ALL,
        _ => &[],
    }
}

/// 98's rows (the first version's name for `rows_of(Edition::Win98, ..)`).
pub fn rows(title: usize) -> &'static [Row] {
    rows_of(Edition::Win98, title)
}

/// The menu of `rows`, each entry grey or ticked as the window says.
pub fn menu(edition: Edition, rows: &[Row], enabled: &dyn Fn(Command) -> bool, checked: &dyn Fn(Command) -> bool) -> Menu {
    let entries = rows
        .iter()
        .map(|row| match *row {
            Line => MenuEntry::separator(),
            Do(c) => {
                let mut e = MenuEntry::item(c.label(edition), None);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(edition: Edition, title: usize) -> Vec<&'static str> {
        rows_of(edition, title).iter().map(|r| if let Do(c) = r { c.label(edition) } else { "-" }).collect()
    }

    /// Each Windows' menus as its NOTEPAD.EXE has them (98's as the first version cut it).
    #[test]
    fn each_windows_menus() {
        assert_eq!(labels(Edition::Win98, 0), ["&New", "&Open...", "&Save", "Save &As...", "-", "E&xit"]);
        assert_eq!(labels(Edition::Win95, 0), ["&New", "&Open...", "&Save", "Save &As...", "-", "Page Se&tup...", "&Print", "-", "E&xit"]);
        assert_eq!(labels(Edition::Win95, 1), labels(Edition::Win98, 1));
        assert_eq!(labels(Edition::Win95, 3), ["&Help Topics", "-", "&About Notepad"]);
        assert_eq!(titles(Edition::Win2000), ["&File", "&Edit", "F&ormat", "&Help"]);
        assert_eq!(
            labels(Edition::Win2000, 0),
            ["&New\tCtrl+N", "&Open...\tCtrl+O", "&Save\tCtrl+S", "Save &As...", "-", "Page Set&up...", "&Print...\tCtrl+P", "-", "E&xit"]
        );
        assert_eq!(
            labels(Edition::Win2000, 1),
            [
                "&Undo\tCtrl+Z",
                "-",
                "Cu&t\tCtrl+X",
                "&Copy\tCtrl+C",
                "&Paste\tCtrl+V",
                "De&lete\tDel",
                "-",
                "&Find...\tCtrl+F",
                "Find &Next\tF3",
                "&Replace...\tCtrl+H",
                "&Go To...\tCtrl+G",
                "-",
                "Select &All\tCtrl+A",
                "Time/&Date\tF5"
            ]
        );
        assert_eq!(labels(Edition::Win2000, 2), ["&Word Wrap", "&Font..."]);
        assert_eq!(labels(Edition::Win2000, 3), ["&Help Topics", "-", "&About Notepad"]);
        assert_eq!(titles(Edition::WinXp), ["&File", "&Edit", "F&ormat", "&View", "&Help"]);
        assert_eq!(labels(Edition::WinXp, 3), ["&Status Bar"]);
        assert_eq!(labels(Edition::WinXp, 4), labels(Edition::Win2000, 3));
        assert_eq!(labels(Edition::WinXp, 1), labels(Edition::Win2000, 1));
    }
}
