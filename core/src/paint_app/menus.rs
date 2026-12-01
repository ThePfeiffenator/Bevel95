//! Paint's menus: Windows 98's MENU 2 of MSPAINT.EXE with the entries the first version leaves out
//! taken away (decisions.md, "Paint": Colors, Print Preview, Page Setup, Print, Send, Stretch/Skew,
//! Show Thumbnail, Help Topics), the labels, shortcuts and status bar texts as 98 had them.

use crate::paint::{Mark, Menu, MenuEntry};

pub const TITLES: [&str; 5] = ["&File", "&Edit", "&View", "&Image", "&Help"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    New,
    Open,
    Save,
    SaveAs,
    WallpaperTiled,
    WallpaperCentered,
    Recent(usize),
    Exit,
    Undo,
    Repeat,
    Cut,
    Copy,
    Paste,
    ClearSelection,
    SelectAll,
    CopyTo,
    PasteFrom,
    ToolBox,
    ColorBox,
    StatusBar,
    TextToolbar,
    NormalSize,
    LargeSize,
    CustomZoom,
    ShowGrid,
    ViewBitmap,
    FlipRotate,
    InvertColors,
    Attributes,
    ClearImage,
    DrawOpaque,
    About,
}

impl Command {
    /// Its label in the menu ("\t" before the shortcut).
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            New => "&New\tCtrl+N",
            Open => "&Open...\tCtrl+O",
            Save => "&Save\tCtrl+S",
            SaveAs => "Save &As...",
            WallpaperTiled => "Set As &Wallpaper (Tiled)",
            WallpaperCentered => "Set As Wa&llpaper (Centered)",
            Recent(_) => "Recent File",
            Exit => "E&xit\tAlt+F4",
            Undo => "&Undo\tCtrl+Z",
            Repeat => "&Repeat\tF4",
            Cut => "Cu&t\tCtrl+X",
            Copy => "&Copy\tCtrl+C",
            Paste => "&Paste\tCtrl+V",
            ClearSelection => "C&lear Selection\tDel",
            SelectAll => "Select &All\tCtrl+A",
            CopyTo => "C&opy To...",
            PasteFrom => "Paste &From...",
            ToolBox => "&Tool Box\tCtrl+T",
            ColorBox => "&Color Box\tCtrl+L",
            StatusBar => "&Status Bar",
            TextToolbar => "T&ext Toolbar",
            NormalSize => "&Normal Size\tCtrl+PgUp",
            LargeSize => "&Large Size\tCtrl+PgDn",
            CustomZoom => "C&ustom...",
            ShowGrid => "Show &Grid\tCtrl+G",
            ViewBitmap => "&View Bitmap\tCtrl+F",
            FlipRotate => "&Flip/Rotate...\tCtrl+R",
            InvertColors => "&Invert Colors\tCtrl+I",
            Attributes => "&Attributes...\tCtrl+E",
            ClearImage => "&Clear Image\tCtrl+Shft+N",
            DrawOpaque => "&Draw Opaque",
            About => "&About Paint",
        }
    }

    /// The status bar's text while it is highlighted (98's string table, 57600 and on).
    pub fn status(self) -> &'static str {
        use Command::*;
        match self {
            New => "Creates a new document.",
            Open => "Opens an existing document.",
            Save => "Saves the active document.",
            SaveAs => "Saves the active document with a new name.",
            WallpaperTiled => "Tiles this bitmap as the desktop wallpaper.",
            WallpaperCentered => "Centers this bitmap as the desktop wallpaper.",
            Recent(_) => "Opens this document.",
            Exit => "Quits Paint.",
            Undo => "Undoes the last action.",
            Repeat => "Redoes the previously undone action.",
            Cut => "Cuts the selection and puts it on the Clipboard.",
            Copy => "Copies the selection and puts it on the Clipboard.",
            Paste => "Inserts the contents of the Clipboard.",
            ClearSelection => "Deletes the selection.",
            SelectAll => "Selects everything.",
            CopyTo => "Copies the selection to a file.",
            PasteFrom => "Pastes a file into the selection.",
            ToolBox => "Shows or hides the tool box.",
            ColorBox => "Shows or hides the color box.",
            StatusBar => "Shows or hides the status bar.",
            TextToolbar => "Shows or hides the text toolbar.",
            NormalSize => "Zooms the picture to 100%.",
            LargeSize => "Zooms the picture to 400%.",
            CustomZoom => "Zooms the picture.",
            ShowGrid => "Shows or hides the grid.",
            ViewBitmap => "Displays the entire picture.",
            FlipRotate => "Flips or rotates the picture or a selection.",
            InvertColors => "Inverts the colors of the picture or a selection.",
            Attributes => "Changes the attributes of the picture.",
            ClearImage => "Clears the picture or selection.",
            DrawOpaque => "Makes the current selection either opaque or transparent.",
            About => "Displays program information, version number, and copyright.",
        }
    }
}

/// A row of a menu: a command, the Zoom submenu, or a separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Do(Command),
    Zoom,
    Line,
}

use Command::*;
use Row::{Do, Line};

const FILE: &[Row] = &[Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(WallpaperTiled), Do(WallpaperCentered), Line, Do(Exit)];
const EDIT: &[Row] = &[
    Do(Undo),
    Do(Repeat),
    Line,
    Do(Cut),
    Do(Copy),
    Do(Paste),
    Do(ClearSelection),
    Do(SelectAll),
    Line,
    Do(CopyTo),
    Do(PasteFrom),
];
const VIEW: &[Row] = &[Do(ToolBox), Do(ColorBox), Do(StatusBar), Do(TextToolbar), Line, Row::Zoom, Do(ViewBitmap)];
const ZOOM: &[Row] = &[Do(NormalSize), Do(LargeSize), Do(CustomZoom), Line, Do(ShowGrid)];
const IMAGE: &[Row] = &[Do(FlipRotate), Do(InvertColors), Do(Attributes), Do(ClearImage), Do(DrawOpaque)];
const HELP: &[Row] = &[Do(About)];

/// The rows of menu `title` (0..5), with the recent files (`recent` of them) before Exit.
pub fn rows(title: usize, recent: usize) -> Vec<Row> {
    match title {
        0 => {
            let mut v = FILE.to_vec();
            if recent > 0 {
                let exit = v.len() - 1;
                v.splice(exit..exit, (0..recent).map(|i| Do(Recent(i))).chain([Line]));
            }
            v
        }
        1 => EDIT.to_vec(),
        2 => VIEW.to_vec(),
        3 => IMAGE.to_vec(),
        4 => HELP.to_vec(),
        _ => Vec::new(),
    }
}

/// The Zoom submenu's rows.
pub fn zoom_rows() -> &'static [Row] {
    ZOOM
}

/// What a menu's entries show: each command's state.
pub struct State<'a> {
    pub enabled: &'a dyn Fn(Command) -> bool,
    pub checked: &'a dyn Fn(Command) -> bool,
    /// The recent files' names as the menu shows them ("1 c:\\qmono").
    pub recent: &'a [String],
}

/// The menu of `rows` as the painter draws it.
pub fn menu(rows: &[Row], state: &State) -> Menu {
    let entries = rows
        .iter()
        .map(|row| match *row {
            Line => MenuEntry::separator(),
            Row::Zoom => MenuEntry::submenu("&Zoom", None),
            Do(Recent(i)) => {
                let name = state.recent.get(i).cloned().unwrap_or_default();
                MenuEntry::item(&format!("&{} {name}", i + 1), None)
            }
            Do(c) => {
                let mut e = MenuEntry::item(c.label(), None);
                e.disabled = !(state.enabled)(c);
                if (state.checked)(c) {
                    e.mark = Some(Mark::Check);
                }
                e
            }
        })
        .collect();
    Menu::new(entries)
}

/// The command of row `row` of `rows` (none for a separator or the submenu).
pub fn command(rows: &[Row], row: usize) -> Option<Command> {
    match rows.get(row) {
        Some(Do(c)) => Some(*c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recent_files_come_before_exit_with_their_own_line() {
        let r = rows(0, 2);
        assert_eq!(&r[r.len() - 4..], &[Do(Recent(0)), Do(Recent(1)), Line, Do(Exit)]);
        assert_eq!(rows(0, 0).last(), Some(&Do(Exit)));
    }
}
