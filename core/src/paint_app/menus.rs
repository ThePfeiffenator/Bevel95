//! Paint's menus: Windows 98's MENU 2 of MSPAINT.EXE with the entries the first version leaves out
//! taken away (decisions.md, "Paint": Colors, Print Preview, Page Setup, Print, Send, Stretch/Skew,
//! Show Thumbnail, Help Topics), the labels, shortcuts and status bar texts as 98 had them.
//!
//! 95's, 2000's and XP's (2026-12-03; decisions.md, "Paint in the 95, 2000 and XP looks"): each one's MENU 2 in
//! full (`private/probes/paint/files/<pc>/resources.txt`), the entries whose function is not built shown
//! and opening a plain message (`Command::later`), grey where the original was grey (XP's From Scanner or
//! Camera..., Recent File with none). 98's stays as the first version cut it (its golden pictures).

use crate::notepad::Edition;
use crate::paint::{Mark, Menu, MenuEntry};

pub const TITLES: [&str; 5] = ["&File", "&Edit", "&View", "&Image", "&Help"];
const TITLES_95: [&str; 6] = ["&File", "&Edit", "&View", "&Image", "&Options", "&Help"];
const TITLES_LATER: [&str; 6] = ["&File", "&Edit", "&View", "&Image", "&Colors", "&Help"];

/// The menu bar's titles of `edition`.
pub fn titles(edition: Edition) -> &'static [&'static str] {
    match edition {
        Edition::Win98 => &TITLES,
        Edition::Win95 => &TITLES_95,
        _ => &TITLES_LATER,
    }
}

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
    // 95's, 2000's and XP's entries the first version left out: shown, their function not built
    // (`later`), but XP's From Scanner or Camera..., grey as XP showed it without a device.
    PrintPreview,
    PageSetup,
    Print,
    Send,
    Scanner,
    StretchSkew,
    ShowThumbnail,
    EditColors,
    GetColors,
    SaveColors,
    HelpTopics,
    /// "Recent File", grey: the place of the recent files while there are none (95, 2000, XP).
    NoRecent,
}

impl Command {
    /// Its label in the menu ("\t" before the shortcut): 98's.
    pub fn label(self) -> &'static str {
        self.label_in(Edition::Win98)
    }

    /// Its label in `edition`'s menu.
    pub fn label_in(self, edition: Edition) -> &'static str {
        use Command::*;
        let (e95, xp, later) = (edition == Edition::Win95, edition == Edition::WinXp, edition.lucida());
        match self {
            WallpaperTiled if xp => "Set As &Background (Tiled)",
            WallpaperCentered if xp => "Set As Bac&kground (Centered)",
            Repeat if later => "&Repeat\tCtrl+Y",
            SelectAll if e95 => "Select &All\tCtrl+L",
            ColorBox if e95 => "&Color Box\tCtrl+A",
            PrintPreview => "Print Pre&view",
            PageSetup if later => "Page Set&up...",
            PageSetup => "Page Se&tup...",
            Print => "&Print...\tCtrl+P",
            Send => "S&end...",
            Scanner => "From Scanner or &Camera...",
            StretchSkew => "&Stretch/Skew...\tCtrl+W",
            ShowThumbnail => "Show T&humbnail",
            EditColors => "&Edit Colors...",
            GetColors => "&Get Colors...",
            SaveColors => "&Save Colors...",
            HelpTopics => "&Help Topics",
            NoRecent => "Recent File",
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
        self.status_in(Edition::Win98)
    }

    /// The status bar's text in `edition` (95's and XP's string tables for the entries 98's first version left out).
    pub fn status_in(self, edition: Edition) -> &'static str {
        use Command::*;
        let xp = edition == Edition::WinXp;
        match self {
            WallpaperTiled if xp => "Tiles this bitmap as the desktop background.",
            WallpaperCentered if xp => "Centers this bitmap as the desktop background.",
            PrintPreview => "Displays full pages.",
            PageSetup => "Changes the page layout.",
            Print => "Prints the active document and sets printing options.",
            Send => "Sends a picture by using mail or fax.",
            Scanner => "Downloads a new document from a scanner or camera.",
            StretchSkew => "Stretches or skews the picture or a selection.",
            ShowThumbnail => "Shows or hides the thumbnail view of the picture.",
            EditColors => "Creates a new color.",
            GetColors => "Uses a previously saved palette of colors.",
            SaveColors => "Saves the current palette of colors to a file.",
            HelpTopics => "Opens Paint Help.",
            NoRecent => "Opens this document.",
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

impl Command {
    /// Shown as the original showed it, its function not built in Bevel95 yet: a plain message.
    pub fn later(self) -> bool {
        use Command::*;
        matches!(self, PrintPreview | PageSetup | Print | Send | StretchSkew | ShowThumbnail | EditColors | GetColors | SaveColors | HelpTopics)
    }
}

/// The plain message of a command shown but not built.
pub fn not_yet(c: Command, edition: Edition) -> String {
    let name: String = c.label_in(edition).split('\t').next().unwrap_or("").replace("...", "").replace('&', "");
    format!("{name} is not available in Bevel95's Paint yet.")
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

// 95's, 2000's and XP's.
const FILE_95: &[Row] = &[Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(PrintPreview), Do(PageSetup), Do(Print), Line, Do(WallpaperTiled), Do(WallpaperCentered), Line, Do(NoRecent), Line, Do(Exit)];
const FILE_2000: &[Row] =
    &[Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(PrintPreview), Do(PageSetup), Do(Print), Line, Do(Send), Line, Do(WallpaperTiled), Do(WallpaperCentered), Line, Do(NoRecent), Line, Do(Exit)];
const FILE_XP: &[Row] = &[
    Do(New), Do(Open), Do(Save), Do(SaveAs), Line, Do(Scanner), Line, Do(PrintPreview), Do(PageSetup), Do(Print), Line, Do(Send), Line, Do(WallpaperTiled), Do(WallpaperCentered), Line, Do(NoRecent), Line, Do(Exit),
];
const VIEW_95: &[Row] = &[Do(ToolBox), Do(ColorBox), Do(StatusBar), Line, Row::Zoom, Do(ViewBitmap), Do(TextToolbar)];
const ZOOM_ALL: &[Row] = &[Do(NormalSize), Do(LargeSize), Do(CustomZoom), Line, Do(ShowGrid), Do(ShowThumbnail)];
const IMAGE_95: &[Row] = &[Do(FlipRotate), Do(StretchSkew), Do(InvertColors), Do(Attributes), Do(ClearImage)];
const IMAGE_ALL: &[Row] = &[Do(FlipRotate), Do(StretchSkew), Do(InvertColors), Do(Attributes), Do(ClearImage), Do(DrawOpaque)];
const OPTIONS_95: &[Row] = &[Do(EditColors), Do(GetColors), Do(SaveColors), Do(DrawOpaque)];
const COLORS: &[Row] = &[Do(EditColors)];
const HELP_ALL: &[Row] = &[Do(HelpTopics), Line, Do(About)];

/// The rows of menu `title` in `edition`, the recent files (`recent` of them) in their place (95's,
/// 2000's and XP's show a grey "Recent File" while there are none).
pub fn rows_in(edition: Edition, title: usize, recent: usize) -> Vec<Row> {
    if edition == Edition::Win98 {
        return rows(title, recent);
    }
    let pick: &[Row] = match (edition, title) {
        (Edition::Win95, 0) => FILE_95,
        (Edition::Win2000, 0) => FILE_2000,
        (_, 0) => FILE_XP,
        (_, 1) => EDIT,
        (Edition::Win95, 2) => VIEW_95,
        (_, 2) => VIEW,
        (Edition::Win95, 3) => IMAGE_95,
        (_, 3) => IMAGE_ALL,
        (Edition::Win95, 4) => OPTIONS_95,
        (_, 4) => COLORS,
        (_, 5) => HELP_ALL,
        _ => &[],
    };
    let mut v = pick.to_vec();
    if recent > 0
        && let Some(at) = v.iter().position(|r| *r == Do(NoRecent))
    {
        v.splice(at..=at, (0..recent).map(|i| Do(Recent(i))));
    }
    v
}

/// The Zoom submenu's rows in `edition` (95, 2000 and XP: Show Thumbnail too).
pub fn zoom_rows_in(edition: Edition) -> &'static [Row] {
    if edition == Edition::Win98 { ZOOM } else { ZOOM_ALL }
}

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
    menu_in(Edition::Win98, rows, state)
}

/// `menu` with `edition`'s labels.
pub fn menu_in(edition: Edition, rows: &[Row], state: &State) -> Menu {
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
                let mut e = MenuEntry::item(c.label_in(edition), None);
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

    /// 95's, 2000's and XP's menus as their MSPAINT.EXE has them (98's unchanged).
    #[test]
    fn each_windows_paint_menus() {
        let labels = |e: Edition, t: usize, recent: usize| -> Vec<&'static str> { rows_in(e, t, recent).iter().map(|r| match r { Do(c) => c.label_in(e), Row::Zoom => "&Zoom", Line => "-" }).collect() };
        assert_eq!(titles(Edition::Win95), ["&File", "&Edit", "&View", "&Image", "&Options", "&Help"]);
        assert_eq!(titles(Edition::Win2000)[4], "&Colors");
        assert_eq!(labels(Edition::Win95, 4, 0), ["&Edit Colors...", "&Get Colors...", "&Save Colors...", "&Draw Opaque"]);
        assert!(labels(Edition::Win95, 1, 0).contains(&"Select &All\tCtrl+L") && labels(Edition::Win95, 2, 0).contains(&"&Color Box\tCtrl+A"));
        assert!(labels(Edition::Win2000, 1, 0).contains(&"&Repeat\tCtrl+Y"));
        assert!(labels(Edition::Win2000, 0, 0).contains(&"S&end...") && !labels(Edition::Win95, 0, 0).contains(&"S&end..."));
        assert_eq!(labels(Edition::WinXp, 0, 0)[5], "From Scanner or &Camera...");
        assert!(labels(Edition::WinXp, 0, 0).contains(&"Set As &Background (Tiled)"));
        assert!(rows_in(Edition::Win2000, 0, 0).contains(&Do(NoRecent)) && !rows_in(Edition::Win2000, 0, 2).contains(&Do(NoRecent)));
        assert!(rows_in(Edition::Win2000, 0, 2).contains(&Do(Recent(1))));
        assert_eq!(rows_in(Edition::Win98, 0, 0), rows(0, 0));
        assert_eq!(not_yet(Command::EditColors, Edition::Win2000), "Edit Colors is not available in Bevel95's Paint yet.");
    }
}
