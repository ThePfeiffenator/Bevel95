//! Outlook Express 4's main window in Windows 98's look (`private/probes/outlook-express/notes.md`,
//! "The main window"; captures `win98-truecolor-oe-inbox-*`): the frame and menu bar, IE 4's flat
//! toolbar with its names under grey pictures that turn to color under the pointer and the logo at
//! the right, the folder list (a tree with dotted lines, bold folders with their unread count in
//! blue), the message list (its header with the sort triangle, unread rows bold with the closed
//! envelope), the preview pane (the From/To/Subject band, grey or navy as it has the keyboard, the
//! body as plain text), the two splitters and the status bar ("N message(s), M unread").
//!
//! The window knows only what the store told it (`store::Store`, through the Windows side): it asks
//! by `Request`s and is told by `answer`; while an answer is awaited it draws what it has ("Loading
//! ..." in the status bar), so it never waits.

use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{self, Button, Effect, Form, Key, Mods, Pointer, Press};
use crate::paint::Menu;
use crate::scroll::ScrollBar;
use crate::text::{Font, Fonts};
use crate::theme::{Era, Theme};
use crate::window::{self, TitleButton, TitleLook};

use super::menus::{self, Command};
use super::store::{Draft, Envelope, FolderId, FolderInfo, FolderKind, MessageId, Priority, StoreError};

/// 98's first window (600 x 411 at (0, 0): `main-first-start`).
pub const FIRST_WINDOW: (i32, i32) = (600, 411);
/// The smallest window (PROVISIONAL).
pub const MIN_SIZE: (i32, i32) = (320, 240);
/// The rebar with the toolbar, under the menu bar (`inbox-list-focused`: rows 38..94 maximized).
const REBAR_H: i32 = 57;
/// The status bar: 2 face rows above 18-row parts.
const STATUS_H: i32 = 20;
const HEADER_H: i32 = 17;
const ROW_H: i32 = 16;
/// The splitter between the folder list and the right side, and between the list and the preview.
const SPLIT_V: i32 = 4;
const SPLIT_H: i32 = 3;
/// The preview's From/To/Subject band.
const BAND_H: i32 = 39;
const BAR: i32 = 16;
/// The folder list's width as 98 opens it (View > Layout's defaults: `dlg-layout`; measured in
/// `inbox-list-focused`), and the message list's height: 0, half of the right side (226 of 454 in the
/// maximized capture) until the splitter is dragged.
pub const TREE_W: i32 = 200;
pub const LIST_H: i32 = 0;
/// The toolbar's buttons: 60 wide, Compose's arrow 13 (measured).
const TOOL_W: i32 = 60;
const ARROW_W: i32 = 13;
const SEP_W: i32 = 8;
/// The message list's columns as 98 opens them: !, paperclip, From (or To), Subject, Received (or Sent).
const COLUMNS: [i32; 5] = [15, 20, 155, 280, 110];
/// The status bar's parts after the first, from the right (2 apart).
const PARTS: [i32; 6] = [131, 131, 22, 22, 22, 46];
const BLUE: u32 = 0xFF00_00FF;
const WHITE: u32 = 0xFFFF_FFFF;
const BLACK: u32 = 0xFF00_0000;
const NAVY: u32 = 0xFF00_0080;

/// A toolbar button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Compose,
    Reply,
    ReplyAll,
    Forward,
    SendReceive,
    Delete,
    AddressBook,
}

impl Tool {
    pub const ALL: [Tool; 7] = [Tool::Compose, Tool::Reply, Tool::ReplyAll, Tool::Forward, Tool::SendReceive, Tool::Delete, Tool::AddressBook];

    /// Its name under the picture, in one or two lines.
    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Tool::Compose => &["Compose", "Message"],
            Tool::Reply => &["Reply to", "Author"],
            Tool::ReplyAll => &["Reply to All"],
            Tool::Forward => &["Forward", "Message"],
            Tool::SendReceive => &["Send and", "Receive"],
            Tool::Delete => &["Delete"],
            Tool::AddressBook => &["Address", "Book"],
        }
    }

    fn picture(self) -> usize {
        Tool::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }

    /// What it does.
    pub fn command(self) -> Command {
        match self {
            Tool::Compose => Command::NewMessage,
            Tool::Reply => Command::Reply,
            Tool::ReplyAll => Command::ReplyAll,
            Tool::Forward => Command::Forward,
            Tool::SendReceive => Command::SendAndReceive,
            Tool::Delete => Command::Delete,
            Tool::AddressBook => Command::AddressBook,
        }
    }

    /// A separator before it.
    fn after_line(self) -> bool {
        matches!(self, Tool::SendReceive | Tool::Delete | Tool::AddressBook)
    }
}

/// Which pane has the keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Folders,
    List,
    Preview,
}

/// Parts of a scroll bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollPart {
    Up,
    Down,
    PageUp,
    PageDown,
    Thumb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Icon,
    Minimize,
    Maximize,
    Close,
    Menu(usize),
    TitleMenu,
    KeyMenu,
    /// A command for the Windows side (Exit, About, ...) or the window itself.
    Ask(Command),
    Tool(Tool),
    ComposeArrow,
    Folder(usize),
    Header(usize),
    Row(usize),
    List,
    Preview,
    TreeSplit,
    ListSplit,
    ListScroll(ScrollPart),
    BodyScroll(ScrollPart),
}

/// What the window asks of the store (the Windows side carries it out off the window's thread and
/// answers with `MailWindow::answer`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Folders,
    List(FolderId),
    Body(MessageId),
    SetRead(MessageId, bool),
    Move(MessageId, FolderId),
    DeleteForever(MessageId),
    /// A New Message window (by its ticket) keeps its words in Drafts; `replacing`: the draft it
    /// saved or opened before, replaced only while it is still those words.
    SaveDraft { ticket: u64, draft: Draft, replacing: Option<(MessageId, Draft)> },
    /// A New Message window's Send: into the Outbox (the draft it came from goes, as above).
    Queue { ticket: u64, draft: Draft, replacing: Option<(MessageId, Draft)> },
    /// A draft to edit again in a New Message window.
    OpenDraft(MessageId),
    /// Every message of a folder deleted for good (Deleted Items' Empty Folder): the ones listed
    /// when the question was asked (None: the folder was not shown then; the store's own list).
    EmptyFolder(FolderId, Option<Vec<MessageId>>),
}

/// What the store answered.
#[derive(Clone, Debug)]
pub enum Answer {
    Folders(Result<Vec<FolderInfo>, StoreError>),
    List(FolderId, Result<Vec<Envelope>, StoreError>),
    Body(MessageId, Result<String, StoreError>),
    /// A change (read mark, move, delete) done or refused.
    Changed(Result<(), StoreError>),
    /// A New Message window's words kept in Drafts (the id and the words as saved), or why not.
    Saved(u64, Result<(MessageId, Draft), StoreError>),
    /// A New Message window's message put in the Outbox, or why not.
    Queued(u64, Result<MessageId, StoreError>),
    OpenDraft(MessageId, Result<Draft, StoreError>),
}

/// Something asked for and not answered yet, or answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Loading<T> {
    Waiting,
    Ready(T),
    Failed(String),
}

/// Where the window's parts are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub rebar: Rect,
    pub tree: Rect,
    pub tree_split: Rect,
    pub list: Rect,
    pub list_split: Rect,
    pub preview: Rect,
    pub status: Option<Rect>,
}

impl Layout {
    pub fn new(size: (i32, i32), maximized: bool, tree_w: i32, list_h: i32, status: bool) -> Layout {
        let f = window::sizable_border(maximized);
        let top = f + window::CLIENT_Y_WITH_MENU - window::FRAME;
        let w = size.0 - 2 * f;
        let rebar = Rect::new(f, top, w, REBAR_H);
        let panes = rebar.bottom() + 3;
        let bottom = size.1 - f - if status { STATUS_H } else { 0 };
        let h = (bottom - panes).max(40);
        let tree_w = tree_w.clamp(40, (w - 80).max(40));
        let tree = Rect::new(f, panes, tree_w, h);
        let tree_split = Rect::new(tree.right(), panes, SPLIT_V, h);
        let right = Rect::new(tree_split.right(), panes, (w - tree_w - SPLIT_V).max(40), h);
        let list_h = if list_h <= 0 { (h - SPLIT_H + 1) / 2 } else { list_h };
        let list_h = list_h.clamp(HEADER_H + 8, (h - SPLIT_H - BAND_H - 8).max(HEADER_H + 8));
        let list = Rect::new(right.x, panes, right.w, list_h);
        let list_split = Rect::new(right.x, list.bottom(), right.w, SPLIT_H);
        let preview = Rect::new(right.x, list_split.bottom(), right.w, (bottom - list_split.bottom()).max(8));
        let status = status.then(|| Rect::new(f, bottom, w, STATUS_H));
        Layout { rebar, tree, tree_split, list, list_split, preview, status }
    }

    /// The toolbar's buttons (and Compose's arrow) and separators.
    fn tools(&self) -> (Vec<(Tool, Rect)>, Rect, Vec<i32>) {
        let mut x = self.rebar.x + 2;
        let (y, h) = (self.rebar.y + 2, REBAR_H - 4);
        let mut tools = Vec::new();
        let mut lines = Vec::new();
        let mut arrow = Rect::default();
        for t in Tool::ALL {
            if t.after_line() {
                lines.push(x + 3);
                x += SEP_W;
            }
            tools.push((t, Rect::new(x, y, TOOL_W, h)));
            x += TOOL_W;
            if t == Tool::Compose {
                arrow = Rect::new(x, y, ARROW_W, h);
                x += ARROW_W;
            }
        }
        (tools, arrow, lines)
    }

    /// The logo's box at the band's right end.
    fn logo(&self) -> Rect {
        Rect::new(self.rebar.right() - 2 - 38, self.rebar.y + 2, 38, REBAR_H - 4)
    }

    /// The list's inside, its header, its rows' area.
    fn list_inside(&self) -> Rect {
        self.list.inset(2, 2, 2, 2)
    }
    fn header(&self) -> Rect {
        let i = self.list_inside();
        Rect::new(i.x, i.y, i.w, HEADER_H)
    }
    fn rows_area(&self, bar: bool) -> Rect {
        let i = self.list_inside();
        Rect::new(i.x, i.y + HEADER_H, i.w - if bar { BAR } else { 0 }, (i.h - HEADER_H).max(0))
    }
    fn band(&self) -> Rect {
        let i = self.preview.inset(2, 2, 2, 2);
        Rect::new(i.x, i.y, i.w, BAND_H)
    }
    fn body(&self) -> Rect {
        let i = self.preview.inset(2, 2, 2, 2);
        Rect::new(i.x, i.y + BAND_H, i.w, (i.h - BAND_H).max(0))
    }
}

#[derive(Clone, Debug, Default)]
struct Titles {
    rects: Vec<Rect>,
    hot: Option<usize>,
    chosen: Option<usize>,
    open: bool,
    keyboard: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    TreeSplit(i32, i32),
    ListSplit(i32, i32),
    ListThumb(i32, usize),
    BodyThumb(i32, usize),
    /// A message pressed in the list: where, and whether it has moved far enough to be dragged.
    Message(i32, i32, bool),
}

/// The list's columns: the folder's kind decides "From/Received" or "To/Sent".
fn column_titles(outgoing: bool) -> [&'static str; 5] {
    if outgoing { ["", "", "To", "Subject", "Sent"] } else { ["", "", "From", "Subject", "Received"] }
}

pub struct MailWindow {
    pub era: Era,
    size: (i32, i32),
    maximized: bool,
    active: bool,
    icon: Icon,
    title: String,
    titles: Titles,
    layout: Layout,
    pub tree_w: i32,
    pub list_h: i32,
    pub status_bar: bool,
    pub folders: Loading<Vec<FolderInfo>>,
    /// The folder shown (by its id: a refreshed list keeps it).
    pub current: Option<FolderId>,
    pub list: Loading<Vec<Envelope>>,
    /// The list's rows: indexes into `list`, sorted.
    order: Vec<usize>,
    /// The column sorted by and whether ascending (98 opens sorted by Received, ascending).
    pub sort: (usize, bool),
    /// The selected message, by id.
    pub selected: Option<MessageId>,
    list_top: usize,
    pub body: Loading<String>,
    body_for: Option<MessageId>,
    body_lines: Vec<String>,
    body_top: usize,
    pub focus: Pane,
    hot_tool: Option<Tool>,
    hot_arrow: bool,
    pressed: Option<Part>,
    drag: Option<Drag>,
    requests: Vec<Request>,
    /// A plain note for the status bar (a store's refusal, "Loading...").
    note: Option<String>,
    /// The folder a dragged message is over (its place in the folder list).
    drop_folder: Option<usize>,
    /// The folder a right click was on (its menu acts on it).
    pub menu_folder: Option<FolderId>,
}

impl MailWindow {
    pub fn new(era: Era, icon: Icon) -> MailWindow {
        let mut w = MailWindow {
            era,
            size: FIRST_WINDOW,
            maximized: false,
            active: true,
            icon,
            title: String::new(),
            titles: Titles::default(),
            layout: Layout::default(),
            tree_w: TREE_W,
            list_h: LIST_H,
            status_bar: true,
            folders: Loading::Waiting,
            current: None,
            list: Loading::Waiting,
            order: Vec::new(),
            sort: (4, true),
            selected: None,
            list_top: 0,
            body: Loading::Ready(String::new()),
            body_for: None,
            body_lines: Vec::new(),
            body_top: 0,
            focus: Pane::Folders,
            hot_tool: None,
            hot_arrow: false,
            pressed: None,
            drag: None,
            requests: vec![Request::Folders],
            note: None,
            drop_folder: None,
            menu_folder: None,
        };
        w.retitle();
        w.relayout();
        w
    }

    pub fn set_size(&mut self, size: (i32, i32), maximized: bool) {
        self.size = (size.0.max(MIN_SIZE.0), size.1.max(MIN_SIZE.1));
        self.maximized = maximized;
        self.relayout();
    }

    pub fn set_era(&mut self, era: Era) {
        self.era = era;
    }

    pub fn layout_now(&self) -> Layout {
        self.layout
    }

    fn relayout(&mut self) {
        self.layout = Layout::new(self.size, self.maximized, self.tree_w, self.list_h, self.status_bar);
        self.rewrap();
        self.fix_list_top();
    }

    /// What the Windows side is asked to do (taken once).
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    fn folder_list(&self) -> &[FolderInfo] {
        match &self.folders {
            Loading::Ready(f) => f,
            _ => &[],
        }
    }

    fn current_folder(&self) -> Option<&FolderInfo> {
        let id = self.current.as_ref()?;
        self.folder_list().iter().find(|f| &f.id == id)
    }

    fn current_kind(&self) -> FolderKind {
        self.current_folder().map_or(FolderKind::Inbox, |f| f.kind)
    }

    fn envelopes(&self) -> &[Envelope] {
        match &self.list {
            Loading::Ready(l) => l,
            _ => &[],
        }
    }

    /// The selected row's place in the sorted list.
    fn selected_row(&self) -> Option<usize> {
        let id = self.selected.as_ref()?;
        self.order.iter().position(|&i| &self.envelopes()[i].id == id)
    }

    fn selected_envelope(&self) -> Option<&Envelope> {
        self.selected_row().map(|r| &self.envelopes()[self.order[r]])
    }

    fn retitle(&mut self) {
        self.title = match self.current_folder() {
            Some(f) => format!("{} - Outlook Express", f.name),
            None => "Outlook Express".into(),
        };
    }

    // ---- The store's answers.

    pub fn answer(&mut self, a: Answer) {
        match a {
            Answer::Folders(Ok(folders)) => {
                let first = self.current.is_none();
                self.folders = Loading::Ready(folders);
                if first {
                    // 98 opens on its start page; Bevel95 on the Inbox (decisions.md).
                    let inbox = self.folder_list().iter().find(|f| f.kind == FolderKind::Inbox).or(self.folder_list().first()).map(|f| f.id.clone());
                    if let Some(id) = inbox {
                        self.open_folder(id);
                    }
                }
                self.retitle();
            }
            Answer::Folders(Err(e)) => {
                if !matches!(self.folders, Loading::Ready(_)) {
                    self.folders = Loading::Failed(e.0.clone());
                }
                self.note = Some(e.0);
            }
            Answer::List(id, result) => {
                if self.current.as_ref() != Some(&id) {
                    return;
                }
                match result {
                    Ok(list) => {
                        self.list = Loading::Ready(list);
                        self.resort();
                        if self.selected_row().is_none() {
                            self.selected = None;
                            self.show_body();
                        }
                        self.note = None;
                    }
                    Err(e) => {
                        self.list = Loading::Failed(e.0.clone());
                        self.note = Some(e.0);
                    }
                }
                self.fix_list_top();
            }
            Answer::Body(id, result) => {
                if self.body_for.as_ref() != Some(&id) {
                    return;
                }
                self.body = match result {
                    Ok(text) => Loading::Ready(text),
                    Err(e) => Loading::Failed(e.0),
                };
                self.body_top = 0;
                self.rewrap();
            }
            // A New Message window's answers go to that window (the Windows side); the folders
            // and the list shown are asked for again.
            Answer::Saved(..) | Answer::Queued(..) => self.refresh(),
            Answer::OpenDraft(..) => {}
            Answer::Changed(Ok(())) => {}
            Answer::Changed(Err(e)) => {
                // The store refused: its own state is shown again.
                self.note = Some(e.0);
                self.requests.push(Request::Folders);
                if let Some(id) = self.current.clone() {
                    self.requests.push(Request::List(id));
                }
            }
        }
    }

    /// Shows folder `id`: its list is asked for.
    pub fn open_folder(&mut self, id: FolderId) {
        if self.current.as_ref() == Some(&id) {
            return;
        }
        self.current = Some(id.clone());
        self.list = Loading::Waiting;
        self.order.clear();
        self.selected = None;
        self.list_top = 0;
        self.show_body();
        self.requests.push(Request::List(id));
        self.retitle();
    }

    fn resort(&mut self) {
        let list = self.envelopes();
        let mut order: Vec<usize> = (0..list.len()).collect();
        let (col, up) = self.sort;
        let key = |e: &Envelope| -> (u8, String) {
            match col {
                0 => (match e.flags.priority {
                    Priority::High => 0,
                    Priority::Normal => 1,
                    Priority::Low => 2,
                }, String::new()),
                1 => (u8::from(!e.flags.attachment), String::new()),
                2 => (0, crate::text::fold(if self.current_kind().outgoing() { &e.to } else { &e.from })),
                3 => (0, crate::text::fold(&e.subject)),
                _ => (0, String::new()),
            }
        };
        order.sort_by(|&a, &b| {
            let (ea, eb) = (&list[a], &list[b]);
            let o = if col == 4 { ea.date.cmp(&eb.date) } else { key(ea).cmp(&key(eb)).then(ea.date.cmp(&eb.date)) };
            if up { o } else { o.reverse() }
        });
        self.order = order;
    }

    /// A header was clicked: sorted by that column, or the other way round.
    pub fn sort_by(&mut self, col: usize) {
        self.sort = if self.sort.0 == col { (col, !self.sort.1) } else { (col, true) };
        self.resort();
        self.reveal_selected();
    }

    // ---- Selection and the preview.

    fn select_row(&mut self, row: usize) {
        let Some(&i) = self.order.get(row) else { return };
        let id = self.envelopes()[i].id.clone();
        if self.selected.as_ref() == Some(&id) {
            return;
        }
        self.selected = Some(id);
        self.reveal_selected();
        self.show_body();
        // Read at once (98's delay was not measured: PROVISIONAL).
        let unread = self.selected_envelope().is_some_and(|e| !e.flags.read);
        if unread {
            self.set_read_selected(true);
        }
    }

    fn show_body(&mut self) {
        match self.selected.clone() {
            Some(id) => {
                if self.body_for.as_ref() != Some(&id) {
                    self.body_for = Some(id.clone());
                    self.body = Loading::Waiting;
                    self.requests.push(Request::Body(id));
                }
            }
            None => {
                self.body_for = None;
                self.body = Loading::Ready(String::new());
            }
        }
        self.body_top = 0;
        self.rewrap();
    }

    fn set_read_selected(&mut self, read: bool) {
        let Some(row) = self.selected_row() else { return };
        let i = self.order[row];
        if let Loading::Ready(list) = &mut self.list
            && list[i].flags.read != read
        {
            list[i].flags.read = read;
            let id = list[i].id.clone();
            self.count_unread(if read { -1 } else { 1 });
            self.requests.push(Request::SetRead(id, read));
        }
    }

    fn count_unread(&mut self, by: i64) {
        let Some(id) = self.current.clone() else { return };
        if let Loading::Ready(folders) = &mut self.folders
            && let Some(f) = folders.iter_mut().find(|f| f.id == id)
        {
            f.unread = (f.unread as i64 + by).max(0) as usize;
        }
    }

    fn mark_all_read(&mut self) {
        let mut ids = Vec::new();
        if let Loading::Ready(list) = &mut self.list {
            for e in list.iter_mut().filter(|e| !e.flags.read) {
                e.flags.read = true;
                ids.push(e.id.clone());
            }
        }
        let n = ids.len() as i64;
        self.count_unread(-n);
        self.requests.extend(ids.into_iter().map(|id| Request::SetRead(id, true)));
    }

    /// Delete: the selected message goes to Deleted Items (98's), the next one is selected.
    pub fn delete_selected(&mut self) {
        let Some(to) = self.folder_of(FolderKind::Deleted) else { return };
        self.move_selected(to);
    }

    /// The selected message moved to folder `to` (Delete, a drop on a folder); the next is selected.
    pub fn move_selected(&mut self, to: FolderId) {
        if self.current.as_ref() == Some(&to) {
            return;
        }
        self.take_selected(|id| Request::Move(id, to));
    }

    /// Message `id` deleted for good: the one the question asked about (the review of 2026-12-02,
    /// finding 1), only while the folder shown still lists it; else nothing is deleted.
    pub fn delete_forever(&mut self, id: &MessageId) {
        let Loading::Ready(list) = &self.list else { return };
        let Some(row) = self.order.iter().position(|&i| list.get(i).is_some_and(|e| &e.id == id)) else { return };
        self.take_row(row, Request::DeleteForever);
    }

    /// The messages folder `id` lists now, if it is the folder shown and its list is read (what Empty
    /// Folder's question is about).
    pub fn listed_ids(&self, id: &FolderId) -> Option<Vec<MessageId>> {
        match &self.list {
            Loading::Ready(list) if self.current.as_ref() == Some(id) => Some(list.iter().map(|e| e.id.clone()).collect()),
            _ => None,
        }
    }

    /// Folder `id` emptied for good (Deleted Items' Empty Folder, after the question): only the
    /// messages `ids` listed when it was asked (None: the folder was not shown; the store's own list).
    pub fn empty_folder(&mut self, id: FolderId, ids: Option<Vec<MessageId>>) {
        if self.current.as_ref() == Some(&id) {
            if let Loading::Ready(list) = &mut self.list {
                match &ids {
                    Some(ids) => list.retain(|e| !ids.contains(&e.id)),
                    None => list.clear(),
                }
            }
            self.selected = None;
            self.resort();
            self.show_body();
        }
        self.requests.push(Request::EmptyFolder(id, ids));
        self.requests.push(Request::Folders);
    }

    fn take_selected(&mut self, request: impl FnOnce(MessageId) -> Request) {
        let Some(row) = self.selected_row() else { return };
        self.take_row(row, request);
    }

    fn take_row(&mut self, row: usize, request: impl FnOnce(MessageId) -> Request) {
        let i = self.order[row];
        let Loading::Ready(list) = &mut self.list else { return };
        let gone = list.remove(i);
        if !gone.flags.read {
            self.count_unread(-1);
        }
        let id = gone.id.clone();
        self.requests.push(request(id));
        self.requests.push(Request::Folders);
        self.selected = None;
        self.resort();
        let next = row.min(self.order.len().saturating_sub(1));
        if !self.order.is_empty() {
            self.select_row(next);
        } else {
            self.show_body();
        }
        if let Some(cur) = self.current.clone()
            && let Loading::Ready(folders) = &mut self.folders
            && let Some(f) = folders.iter_mut().find(|f| f.id == cur)
        {
            f.total = f.total.saturating_sub(1);
        }
    }

    fn folder_of(&self, kind: FolderKind) -> Option<FolderId> {
        self.folder_list().iter().find(|f| f.kind == kind).map(|f| f.id.clone())
    }

    /// Asks the store for everything again (View > Refresh, F5).
    pub fn refresh(&mut self) {
        self.requests.push(Request::Folders);
        if let Some(id) = self.current.clone() {
            self.requests.push(Request::List(id));
        }
    }

    fn rewrap(&mut self) {
        let width = (self.layout.body().w - BAR - 2 * BODY_MARGIN).max(20);
        self.body_lines = match &self.body {
            Loading::Ready(t) => wrap(t, width),
            Loading::Waiting => Vec::new(),
            Loading::Failed(e) => wrap(e, width),
        };
    }

    // ---- Scrolling.

    fn page_rows(&self) -> usize {
        (self.layout.rows_area(false).h / ROW_H).max(1) as usize
    }

    fn list_bar(&self) -> Option<ScrollBar> {
        let total = self.order.len();
        let area = self.layout.rows_area(true);
        (total > self.page_rows() && area.h >= 2 * BAR).then(|| ScrollBar { bar: Rect::new(area.right(), area.y, BAR, area.h), total, page: self.page_rows() })
    }

    fn fix_list_top(&mut self) {
        let max = self.order.len().saturating_sub(self.page_rows());
        self.list_top = self.list_top.min(max);
    }

    fn reveal_selected(&mut self) {
        if let Some(r) = self.selected_row() {
            let page = self.page_rows();
            if r < self.list_top {
                self.list_top = r;
            } else if r >= self.list_top + page {
                self.list_top = r + 1 - page;
            }
        }
        self.fix_list_top();
    }

    fn body_page(&self) -> usize {
        ((self.layout.body().h - 2 * BODY_TOP) / LINE_H).max(1) as usize
    }

    fn body_bar(&self) -> Option<ScrollBar> {
        let b = self.layout.body();
        let total = self.body_lines.len();
        (total > self.body_page() && b.h >= 2 * BAR).then(|| ScrollBar { bar: Rect::new(b.right() - BAR, b.y, BAR, b.h), total, page: self.body_page() })
    }

    fn scroll_body(&mut self, by: i64) {
        let max = self.body_lines.len().saturating_sub(self.body_page()) as i64;
        self.body_top = (self.body_top as i64 + by).clamp(0, max.max(0)) as usize;
    }

    fn scroll_list(&mut self, by: i64) {
        let max = self.order.len().saturating_sub(self.page_rows()) as i64;
        self.list_top = (self.list_top as i64 + by).clamp(0, max.max(0)) as usize;
    }

    // ---- Commands and their state.

    pub fn enabled(&self, c: Command) -> bool {
        let has = self.selected_row().is_some();
        match c {
            Command::Delete => has,
            Command::MarkRead => self.selected_envelope().is_some_and(|e| !e.flags.read),
            Command::MarkUnread => self.selected_envelope().is_some_and(|e| e.flags.read),
            Command::MarkAllRead => self.envelopes().iter().any(|e| !e.flags.read),
            Command::NextMessage => self.selected_row().map_or(!self.order.is_empty(), |r| r + 1 < self.order.len()),
            Command::PreviousMessage => self.selected_row().is_some_and(|r| r > 0),
            Command::OpenMessage => has,
            // Not connected yet (decisions.md, "Outlook Express": greyed, never dead).
            Command::SendAndReceive | Command::AddressBook => false,
            Command::NewMessage => true,
            // A reply or forward quotes the message: once its text is here.
            Command::Reply | Command::ReplyAll | Command::Forward => self.answer_source().is_some(),
            // The folder right-clicked (else the one shown) is Deleted Items and holds messages.
            Command::EmptyFolder => {
                let id = self.menu_folder.as_ref().or(self.current.as_ref());
                self.folder_list().iter().any(|f| Some(&f.id) == id && f.kind == FolderKind::Deleted && f.total > 0)
            }
            _ => true,
        }
    }

    pub fn checked(&self, c: Command) -> bool {
        c == Command::StatusBar && self.status_bar
    }

    /// The selected message and its text, when the text is here (what a reply or forward quotes).
    pub fn answer_source(&self) -> Option<(Envelope, String)> {
        let e = self.selected_envelope()?;
        match (&self.body, &self.body_for) {
            (Loading::Ready(text), Some(id)) if *id == e.id => Some((e.clone(), text.clone())),
            _ => None,
        }
    }

    /// The selected message's id and whether it lies in Drafts (Open edits a draft again).
    pub fn selected_message(&self) -> Option<(MessageId, FolderKind)> {
        self.selected_envelope().map(|e| (e.id.clone(), self.current_kind()))
    }

    fn tool_enabled(&self, t: Tool) -> bool {
        self.enabled(t.command())
    }

    /// A command of the window itself; the rest go to the Windows side.
    pub fn command(&mut self, c: Command) -> Vec<Effect<Part>> {
        if !self.enabled(c) {
            return Vec::new();
        }
        match c {
            // In Deleted Items a Delete is for good: the Windows side asks first (98's question).
            Command::Delete if self.current_kind() == FolderKind::Deleted => return vec![Effect::Activate(Part::Ask(c))],
            Command::Delete => self.delete_selected(),
            Command::MarkRead => self.set_read_selected(true),
            Command::MarkUnread => self.set_read_selected(false),
            Command::MarkAllRead => self.mark_all_read(),
            Command::NextMessage => {
                let r = self.selected_row().map_or(0, |r| r + 1);
                self.select_row(r);
            }
            Command::PreviousMessage => {
                if let Some(r) = self.selected_row() {
                    self.select_row(r.saturating_sub(1));
                }
            }
            Command::StatusBar => {
                self.status_bar = !self.status_bar;
                self.relayout();
            }
            Command::Refresh => self.refresh(),
            Command::Inbox => {
                if let Some(id) = self.folder_of(FolderKind::Inbox) {
                    self.open_folder(id);
                }
            }
            _ => return vec![Effect::Activate(Part::Ask(c))],
        }
        Vec::new()
    }

    // ---- Menus (as Notepad's).

    pub fn menu_rows(&self, title: usize) -> &'static [menus::Row] {
        menus::rows(title)
    }

    pub fn rows_menu(&self, rows: &[menus::Row]) -> Menu {
        let mut m = menus::menu(rows, &|c| self.enabled(c), &|c| self.checked(c));
        m.show_keys = true;
        if self.titles.keyboard {
            m.hover = (0..m.entries.len()).find(|&i| m.entries[i].choosable());
        }
        m
    }

    pub fn title_rect(&self, i: usize) -> Option<Rect> {
        self.titles.rects.get(i).copied()
    }

    pub fn show_menu(&mut self, title: Option<usize>) {
        match title {
            Some(i) => {
                self.titles.chosen = Some(i);
                self.titles.open = true;
            }
            None => self.leave_menus(),
        }
    }

    pub fn back_to_bar(&mut self, i: usize) {
        self.titles.chosen = Some(i);
        self.titles.open = false;
        self.titles.keyboard = true;
    }

    pub fn reached_by_keyboard(&mut self, keyboard: bool) {
        self.titles.keyboard = keyboard;
    }

    fn leave_menus(&mut self) {
        self.titles.chosen = None;
        self.titles.open = false;
        self.titles.keyboard = false;
    }

    fn title_looks(&self) -> Vec<TitleLook> {
        (0..menus::TITLES.len())
            .map(|i| match (self.titles.chosen, self.titles.hot) {
                (Some(c), _) if c == i => TitleLook::Chosen,
                (None, Some(h)) if h == i => TitleLook::Hot,
                _ => TitleLook::Plain,
            })
            .collect()
    }

    fn open_by_key(&mut self, i: usize) -> Vec<Effect<Part>> {
        self.reached_by_keyboard(true);
        vec![Effect::Activate(Part::Menu(i))]
    }

    // ---- The status bar's words.

    pub fn status_text(&self) -> String {
        if let Some(n) = &self.note {
            return n.clone();
        }
        match (&self.folders, &self.list) {
            (Loading::Waiting, _) | (_, Loading::Waiting) => "Loading...".into(),
            (_, Loading::Ready(l)) => {
                let unread = l.iter().filter(|e| !e.flags.read).count();
                format!("{} message(s), {unread} unread", l.len())
            }
            _ => String::new(),
        }
    }

    /// A plain note for the status bar (or none: the counts).
    pub fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }

    // ---- Painting.

    fn paint_toolbar(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        let r = self.layout.rebar;
        fb.fill(r, c.face);
        fb.frame(r, c.shadow, c.highlight);
        fb.frame(r.inset(1, 1, 1, 1), c.highlight, c.shadow);
        let (tools, arrow, lines) = self.layout.tools();
        let logo = self.layout.logo();
        let mut strip = Framebuffer::new((logo.x - 2 - (r.x + 2)).max(0), REBAR_H - 4, c.face);
        let (ox, oy) = (r.x + 2, r.y + 2);
        for x in lines {
            strip.vline(x - ox, 2, REBAR_H - 8, c.shadow);
            strip.vline(x - ox + 1, 2, REBAR_H - 8, c.highlight);
        }
        for (t, b) in tools {
            let enabled = self.tool_enabled(t);
            let b = Rect::new(b.x - ox, b.y - oy, b.w, b.h);
            let hot = enabled && self.hot_tool == Some(t);
            let pressed = enabled && self.pressed == Some(Part::Tool(t));
            if pressed {
                strip.frame(b, c.shadow, c.highlight);
            } else if hot {
                strip.frame(b, c.highlight, c.shadow);
            }
            let d = i32::from(pressed);
            let (px, py) = (b.x + (TOOL_W - 22) / 2, b.y + 3);
            super::art::tool(&mut strip, t.picture(), px + d, py + d, if !enabled { super::art::Look::Grey } else if hot || pressed { super::art::Look::Hot } else { super::art::Look::Cold });
            for (k, line) in t.lines().iter().enumerate() {
                let x = b.x + (TOOL_W - font.measure(line)) / 2 + d;
                let y = b.y + 24 + 13 * k as i32 + d;
                if enabled {
                    font.draw(&mut strip, x, y, line, c.text);
                } else {
                    font.draw(&mut strip, x + 1, y + 1, line, c.highlight);
                    font.draw(&mut strip, x, y, line, c.shadow);
                }
            }
            if t == Tool::Compose {
                let a = Rect::new(arrow.x - ox, arrow.y - oy, arrow.w, arrow.h);
                if hot && self.hot_arrow {
                    strip.frame(a, c.highlight, c.shadow);
                }
                let color = if enabled { c.text } else { c.shadow };
                for row in 0..3 {
                    strip.hline(a.x + 4 + row, a.y + 25 + row, 5 - 2 * row, color);
                }
            }
        }
        fb.blit(&strip, ox, oy);
        // The logo after its etched line.
        fb.vline(logo.x - 2, logo.y, logo.h, c.shadow);
        fb.vline(logo.x - 1, logo.y, logo.h, c.highlight);
        fb.fill(logo, BLACK);
        super::art::logo(fb, logo.x, logo.y + (logo.h - 38) / 2);
    }

    fn sunken(fb: &mut Framebuffer, theme: &Theme, r: Rect) {
        let c = &theme.colors;
        fb.frame(r, c.shadow, c.highlight);
        fb.frame(r.inset(1, 1, 1, 1), c.dark_shadow, c.light);
    }

    fn paint_tree(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let t = self.layout.tree;
        Self::sunken(fb, theme, t);
        let inside = t.inset(2, 2, 2, 2);
        let mut pane = Framebuffer::new(inside.w.max(0), inside.h.max(0), WHITE);
        if let Loading::Failed(e) = &self.folders {
            fonts.regular.draw(&mut pane, 4, 4, &fonts.regular.elide(e, inside.w - 8), c.text);
        }
        let folders = self.folder_list();
        let dotted = |pane: &mut Framebuffer, x: i32, y: i32| {
            if (x + y).rem_euclid(2) == 0 {
                pane.set(x, y, c.shadow);
            }
        };
        if !folders.is_empty() {
            // The root, then each folder one level in.
            super::art::folder(&mut pane, FolderKind::Other, true, 0, 0);
            fonts.regular.draw(&mut pane, 21, 1, "Outlook Express", c.text);
            let last = folders.len() as i32;
            for y in ROW_H..ROW_H * last + 9 {
                dotted(&mut pane, 8, y);
            }
            for (k, f) in folders.iter().enumerate() {
                let y = ROW_H * (k as i32 + 1);
                for x in 8..19 {
                    dotted(&mut pane, x, y + 8);
                }
                super::art::folder(&mut pane, f.kind, false, 19, y);
                let font = if f.unread > 0 { fonts.bold } else { fonts.regular };
                let w = font.measure(&f.name);
                // While a message is dragged over a folder, that folder is lit as the place it would
                // go (the tree's drop highlight: navy with white letters, PROVISIONAL), the chosen one
                // drawn plain meanwhile.
                let lit = self.drop_folder == Some(k);
                let chosen = if self.drop_folder.is_some() { lit } else { self.current.as_ref() == Some(&f.id) };
                let tx = 40;
                if chosen {
                    let focused = (self.focus == Pane::Folders && self.active) || lit;
                    pane.fill(Rect::new(tx - 2, y, w + 5, ROW_H), if focused { NAVY } else { c.face });
                    font.draw(&mut pane, tx, y + 1, &f.name, if focused { WHITE } else { c.text });
                } else {
                    font.draw(&mut pane, tx, y + 1, &f.name, c.text);
                }
                if f.unread > 0 {
                    fonts.regular.draw(&mut pane, tx + w + 5, y + 1, &format!("({})", f.unread), BLUE);
                }
            }
        }
        fb.blit(&pane, inside.x, inside.y);
    }

    fn paint_list(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let l = self.layout.list;
        Self::sunken(fb, theme, l);
        let inside = self.layout.list_inside();
        let mut pane = Framebuffer::new(inside.w.max(0), inside.h.max(0), WHITE);
        let outgoing = self.current_kind().outgoing();
        let titles = column_titles(outgoing);
        // The header: a raised button per column, a last one to the edge (no right edge of its own).
        let mut x = 0;
        for (k, &w) in COLUMNS.iter().enumerate() {
            let b = Rect::new(x, 0, w, HEADER_H);
            let down = self.pressed == Some(Part::Header(k));
            pane.fill(b, c.face);
            if down {
                pane.frame(b, c.shadow, c.shadow);
            } else {
                pane.frame(b, c.highlight, c.dark_shadow);
                pane.frame(b.inset(1, 1, 1, 1), c.light, c.shadow);
            }
            let d = i32::from(down);
            match k {
                0 | 1 => super::art::state(&mut pane, if k == 0 { 4 } else { 5 }, b.x + 6 + d, d),
                _ => {
                    let text = fonts.regular.elide(titles[k], w - 12);
                    fonts.regular.draw(&mut pane, b.x + 6 + d, 2 + d, &text, c.text);
                    if self.sort.0 == k {
                        let tx = b.x + 6 + fonts.regular.measure(&text);
                        super::art::state(&mut pane, if self.sort.1 { 2 } else { 3 }, (tx + 12).min(b.right() - 18) + d, d);
                    }
                }
            }
            x += w;
        }
        if x < inside.w {
            let b = Rect::new(x, 0, inside.w - x + 2, HEADER_H);
            pane.fill(b, c.face);
            pane.frame(b, c.highlight, c.dark_shadow);
            pane.frame(b.inset(1, 1, 1, 1), c.light, c.shadow);
        }
        // The rows.
        let bar = self.list_bar();
        let area_w = inside.w - if bar.is_some() { BAR } else { 0 };
        let list = self.envelopes();
        let selected = self.selected_row();
        let focused = self.focus == Pane::List && self.active;
        for (n, &i) in self.order.iter().enumerate().skip(self.list_top) {
            let y = HEADER_H + ROW_H * (n - self.list_top) as i32;
            if y >= inside.h {
                break;
            }
            let e = &list[i];
            let font = if e.flags.read { fonts.regular } else { fonts.bold };
            let chosen = selected == Some(n);
            let x2 = COLUMNS[0] + COLUMNS[1];
            let text_x = x2 + 36;
            let (ink, back) = if chosen && focused {
                (WHITE, Some(NAVY))
            } else if chosen {
                (c.text, Some(c.face))
            } else {
                (c.text, None)
            };
            if let Some(back) = back {
                pane.fill(Rect::new(text_x - 2, y, (area_w - (text_x - 2)).min(COLUMNS.iter().sum::<i32>() - (text_x - 2)), ROW_H), back);
            }
            match e.flags.priority {
                Priority::High => super::art::state(&mut pane, 7, 0, y),
                Priority::Low => super::art::state(&mut pane, 6, 0, y),
                Priority::Normal => {}
            }
            if e.flags.attachment {
                super::art::state(&mut pane, 8, COLUMNS[0] + 2, y);
            }
            super::art::state(&mut pane, if e.flags.read { 10 } else { 9 }, x2 + 18, y);
            let who = if outgoing { &e.to } else { &e.from };
            let cells = [(who.as_str(), x2, COLUMNS[2]), (e.subject.as_str(), x2 + COLUMNS[2], COLUMNS[3]), (&e.date.short(), x2 + COLUMNS[2] + COLUMNS[3], COLUMNS[4])];
            for (k, (text, cx, cw)) in cells.iter().enumerate() {
                let (tx, room) = if k == 0 { (text_x, cw - 36 - 6) } else { (cx + 6, cw - 12) };
                let shown = font.elide(text, room);
                let mut cell = Framebuffer::new(room.max(0) + 2, ROW_H, 0);
                cell.pixels.fill(0);
                font.draw(&mut cell, 0, 1, &shown, ink);
                for yy in 0..ROW_H {
                    for xx in 0..cell.width {
                        let p = cell.get(xx, yy);
                        if p >> 24 != 0 {
                            pane.set(tx + xx, y + yy, p);
                        }
                    }
                }
            }
        }
        if let Some(b) = bar {
            let b = ScrollBar { bar: Rect::new(b.bar.x - inside.x, b.bar.y - inside.y, b.bar.w, b.bar.h), ..b };
            b.paint(&mut pane, c, self.list_top, self.pressed == Some(Part::ListScroll(ScrollPart::Up)), self.pressed == Some(Part::ListScroll(ScrollPart::Down)));
        }
        fb.blit(&pane, inside.x, inside.y);
    }

    fn paint_preview(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let p = self.layout.preview;
        Self::sunken(fb, theme, p);
        let band = self.layout.band();
        let focused = self.focus == Pane::Preview && self.active;
        fb.fill(band, if focused { NAVY } else { c.face });
        fb.frame(band, c.highlight, c.shadow);
        let ink = if focused { WHITE } else { c.text };
        if let Some(e) = self.selected_envelope() {
            let mut clip = Framebuffer::new((band.w - 2).max(0), (band.h - 2).max(0), if focused { NAVY } else { c.face });
            let outgoing = self.current_kind().outgoing();
            let (x0, xv) = (6, 57);
            fonts.bold.draw(&mut clip, x0, 2, "From:", ink);
            let w = fonts.regular.draw(&mut clip, xv, 2, if outgoing { "You" } else { &e.from }, ink);
            let tx = xv + w + 15;
            let tw = fonts.bold.draw(&mut clip, tx, 2, "To:", ink);
            fonts.regular.draw(&mut clip, tx + tw + 6, 2, &e.to, ink);
            fonts.bold.draw(&mut clip, x0, 17, "Subject:", ink);
            fonts.regular.draw(&mut clip, xv, 17, &e.subject, ink);
            fb.blit(&clip, band.x + 1, band.y + 1);
        }
        let body = self.layout.body();
        let mut pane = Framebuffer::new(body.w.max(0), body.h.max(0), WHITE);
        let bar = self.body_bar();
        for (k, line) in self.body_lines.iter().enumerate().skip(self.body_top) {
            let y = BODY_TOP + LINE_H * (k - self.body_top) as i32;
            if y > body.h {
                break;
            }
            fonts.regular.draw(&mut pane, BODY_MARGIN, y, line, c.text);
        }
        if let Some(b) = bar {
            let b = ScrollBar { bar: Rect::new(b.bar.x - body.x, b.bar.y - body.y, b.bar.w, b.bar.h), ..b };
            b.paint(&mut pane, c, self.body_top, self.pressed == Some(Part::BodyScroll(ScrollPart::Up)), self.pressed == Some(Part::BodyScroll(ScrollPart::Down)));
        }
        fb.blit(&pane, body.x, body.y);
    }

    fn status_parts(&self) -> Vec<Rect> {
        let Some(s) = self.layout.status else { return Vec::new() };
        let (y, h) = (s.y + 2, STATUS_H - 2);
        let mut right = s.right();
        let mut parts = Vec::new();
        for w in PARTS.iter().rev() {
            parts.push(Rect::new(right - w, y, *w, h));
            right -= w + 2;
        }
        parts.push(Rect::new(s.x, y, (right - s.x).max(0), h));
        parts.reverse();
        parts
    }

    fn paint_status(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        for (k, r) in self.status_parts().into_iter().enumerate() {
            fb.frame(r, c.shadow, c.highlight);
            if k == 0 {
                let mut clip = Framebuffer::new((r.w - 4).max(0), (r.h - 2).max(0), c.face);
                font.draw(&mut clip, 1, 2, &self.status_text(), c.text);
                fb.blit(&clip, r.x + 2, r.y + 1);
            }
        }
    }

    // ---- Hits.

    fn tool_at(&self, x: i32, y: i32) -> Option<(Tool, bool)> {
        let (tools, arrow, _) = self.layout.tools();
        if arrow.contains(x, y) {
            return Some((Tool::Compose, true));
        }
        tools.into_iter().find(|(_, r)| r.contains(x, y)).map(|(t, _)| (t, false))
    }

    fn folder_at(&self, x: i32, y: i32) -> Option<usize> {
        let inside = self.layout.tree.inset(2, 2, 2, 2);
        if !inside.contains(x, y) {
            return None;
        }
        let k = (y - inside.y) / ROW_H - 1;
        (k >= 0 && (k as usize) < self.folder_list().len()).then_some(k as usize)
    }

    fn header_at(&self, x: i32) -> Option<usize> {
        let mut cx = self.layout.list_inside().x;
        for (k, &w) in COLUMNS.iter().enumerate() {
            if x >= cx && x < cx + w {
                return Some(k);
            }
            cx += w;
        }
        None
    }

    fn row_at(&self, y: i32) -> Option<usize> {
        let area = self.layout.rows_area(false);
        let n = self.list_top + ((y - area.y) / ROW_H) as usize;
        (y >= area.y && n < self.order.len()).then_some(n)
    }

    fn scroll_part(bar: ScrollBar, top: usize, x: i32, y: i32) -> Option<ScrollPart> {
        let r = bar.rects(top);
        [(ScrollPart::Up, r.up), (ScrollPart::Down, r.down), (ScrollPart::Thumb, r.thumb), (ScrollPart::PageUp, r.page_up), (ScrollPart::PageDown, r.page_down)]
            .into_iter()
            .find(|(_, q)| q.contains(x, y))
            .map(|(p, _)| p)
    }

    // ---- Keys of the panes.

    fn list_key(&mut self, key: Key) -> bool {
        let n = self.order.len();
        if n == 0 {
            return false;
        }
        let page = self.page_rows();
        let cur = self.selected_row();
        let to = match key {
            Key::Up => cur.map_or(0, |r| r.saturating_sub(1)),
            Key::Down => cur.map_or(0, |r| (r + 1).min(n - 1)),
            Key::Home => 0,
            Key::End => n - 1,
            Key::PageUp => cur.map_or(0, |r| r.saturating_sub(page.saturating_sub(1).max(1))),
            Key::PageDown => cur.map_or(0, |r| (r + page.saturating_sub(1).max(1)).min(n - 1)),
            _ => return false,
        };
        self.select_row(to);
        true
    }

    fn folder_key(&mut self, key: Key) -> bool {
        let folders = self.folder_list();
        let n = folders.len();
        if n == 0 {
            return false;
        }
        let cur = self.current.as_ref().and_then(|id| folders.iter().position(|f| &f.id == id));
        let to = match key {
            Key::Up => cur.map_or(0, |k| k.saturating_sub(1)),
            Key::Down => cur.map_or(0, |k| (k + 1).min(n - 1)),
            Key::Home => 0,
            Key::End => n - 1,
            _ => return false,
        };
        let id = folders[to].id.clone();
        self.open_folder(id);
        true
    }

    fn preview_key(&mut self, key: Key) -> bool {
        let page = self.body_page() as i64;
        match key {
            Key::Up => self.scroll_body(-1),
            Key::Down => self.scroll_body(1),
            Key::PageUp => self.scroll_body(-page),
            Key::PageDown | Key::Space => self.scroll_body(page),
            Key::Home => self.body_top = 0,
            Key::End => self.scroll_body(i64::MAX / 2),
            _ => return false,
        }
        true
    }
}

/// The body's text: 8 pixels in, 4 down, a line every 13 rows (PROVISIONAL: 98 showed bodies in
/// its HTML view; plain text in the look's letters is Bevel95's choice).
const BODY_MARGIN: i32 = 8;
const BODY_TOP: i32 = 4;
const LINE_H: i32 = 13;

/// A body's lines, wrapped at word boundaries to `width` pixels in MS Sans Serif (tabs as 8 spaces).
fn wrap(text: &str, width: i32) -> Vec<String> {
    let font = crate::text::stored("MS Sans Serif", 11, false);
    let measure = |s: &str| font.as_ref().map_or(s.chars().count() as i32 * 6, |f| f.measure(s));
    let mut out = Vec::new();
    for para in text.replace("\r\n", "\n").replace('\t', "        ").split('\n') {
        let mut line = String::new();
        for word in para.split_inclusive(' ') {
            let candidate = format!("{line}{word}");
            if !line.is_empty() && measure(candidate.trim_end()) > width {
                out.push(std::mem::take(&mut line).trim_end().to_string());
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        out.push(line.trim_end().to_string());
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

fn button_for(part: Part) -> Option<TitleButton> {
    match part {
        Part::Minimize => Some(TitleButton::Minimize),
        Part::Maximize => Some(TitleButton::Maximize),
        Part::Close => Some(TitleButton::Close),
        _ => None,
    }
}

impl Form for MailWindow {
    type Part = Part;

    fn title(&self) -> &str {
        &self.title
    }

    fn size(&self) -> (i32, i32) {
        self.size
    }

    fn layout(&mut self, fonts: &Fonts) {
        let d = window::sizable_border(self.maximized) - window::FRAME;
        self.titles.rects = window::menu_bar_layout(fonts, &menus::TITLES).into_iter().map(|r| Rect::new(r.x + d, r.y + d, r.w, r.h)).collect();
        self.relayout();
    }

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let pressed = self.pressed.and_then(button_for);
        window::paint_sizable_frame(fb, theme, fonts, self.era, &self.title, &self.icon, self.active, pressed, self.maximized);
        window::paint_menu_bar(fb, theme, fonts, self.era, &menus::TITLES, &self.titles.rects, &self.title_looks(), true, self.active);
        self.paint_toolbar(fb, theme, fonts.regular);
        self.paint_tree(fb, theme, fonts);
        self.paint_list(fb, theme, fonts);
        self.paint_preview(fb, theme, fonts);
        if self.status_bar {
            self.paint_status(fb, theme, fonts.regular);
        }
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        if let Some(i) = self.titles.rects.iter().position(|r| r.contains(x, y)) {
            return Some(Part::Menu(i));
        }
        for p in [Part::Minimize, Part::Maximize, Part::Close] {
            if self.rect(p).is_some_and(|r| r.contains(x, y)) {
                return Some(p);
            }
        }
        let f = window::sizable_border(self.maximized);
        if Rect::new(f + 2, f + 1, 16, 16).contains(x, y) {
            return Some(Part::Icon);
        }
        let l = self.layout;
        if l.rebar.contains(x, y) {
            return self.tool_at(x, y).map(|(t, arrow)| if arrow { Part::ComposeArrow } else { Part::Tool(t) });
        }
        if l.tree_split.contains(x, y) {
            return Some(Part::TreeSplit);
        }
        if l.list_split.contains(x, y) {
            return Some(Part::ListSplit);
        }
        if l.tree.contains(x, y) {
            return self.folder_at(x, y).map(Part::Folder);
        }
        if l.list.contains(x, y) {
            if l.header().contains(x, y) {
                return self.header_at(x).map(Part::Header);
            }
            if let Some(b) = self.list_bar()
                && b.bar.contains(x, y)
            {
                return Self::scroll_part(b, self.list_top, x, y).map(Part::ListScroll);
            }
            return Some(self.row_at(y).map_or(Part::List, Part::Row));
        }
        if l.preview.contains(x, y) {
            if let Some(b) = self.body_bar()
                && b.bar.contains(x, y)
            {
                return Self::scroll_part(b, self.body_top, x, y).map(Part::BodyScroll);
            }
            return Some(Part::Preview);
        }
        None
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        if let Some(b) = button_for(part) {
            return Some(window::sizable_button_rect(self.size.0, self.maximized, b));
        }
        match part {
            Part::Menu(i) => self.title_rect(i),
            Part::Tool(t) => self.layout.tools().0.into_iter().find(|(u, _)| *u == t).map(|(_, r)| r),
            _ => None,
        }
    }

    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Tool(t) => self.tool_enabled(t),
            Part::ComposeArrow => self.tool_enabled(Tool::Compose),
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        Part::List
    }
    fn set_focus(&mut self, _part: Part) {}
    fn tab_stops(&self) -> Vec<Part> {
        Vec::new()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {}
    fn enter(&self) -> Part {
        Part::List
    }
    fn escape(&self) -> Part {
        Part::List
    }

    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        if let Some(i) = self.titles.chosen.filter(|_| !self.titles.open) {
            let n = menus::TITLES.len();
            match key {
                Key::Left => self.titles.chosen = Some((i + n - 1) % n),
                Key::Right => self.titles.chosen = Some((i + 1) % n),
                Key::Up | Key::Down | Key::Enter => return Some(self.open_by_key(i)),
                Key::Modifier => {}
                _ => self.leave_menus(),
            }
            return Some(Vec::new());
        }
        let letter = |c: u8| key == Key::Other(u16::from(c));
        if mods.ctrl {
            let c = if letter(b'D') {
                Command::Delete
            } else if letter(b'Q') {
                Command::MarkRead
            } else if letter(b'I') {
                Command::Inbox
            } else if letter(b'M') {
                Command::SendAndReceive
            } else if letter(b'N') {
                Command::NewMessage
            } else if letter(b'R') && mods.shift {
                Command::ReplyAll
            } else if letter(b'R') {
                Command::Reply
            } else if letter(b'F') {
                Command::Forward
            } else if key == Key::Other(0xBE) {
                Command::NextMessage
            } else if key == Key::Other(0xBC) {
                Command::PreviousMessage
            } else {
                return Some(Vec::new());
            };
            return Some(self.command(c));
        }
        match key {
            Key::Tab => {
                let order = [Pane::Folders, Pane::List, Pane::Preview];
                let at = order.iter().position(|&p| p == self.focus).unwrap_or(0);
                self.focus = order[if mods.shift { (at + 2) % 3 } else { (at + 1) % 3 }];
                return Some(Vec::new());
            }
            Key::Delete => return Some(self.command(Command::Delete)),
            Key::Other(0x74) => return Some(self.command(Command::Refresh)),
            Key::Enter if self.focus == Pane::List => return Some(self.command(Command::OpenMessage)),
            _ => {}
        }
        let used = match self.focus {
            Pane::Folders => self.folder_key(key),
            Pane::List => self.list_key(key),
            Pane::Preview => self.preview_key(key),
        };
        used.then(Vec::new)
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let lower = ch.to_ascii_lowercase();
        match menus::TITLES.iter().position(|t| t.to_ascii_lowercase().contains(&format!("&{lower}"))) {
            Some(i) => self.open_by_key(i),
            None if ch == ' ' => vec![Effect::Activate(Part::KeyMenu)],
            None => Vec::new(),
        }
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        Vec::new()
    }

    fn menu_key(&mut self) -> Vec<Effect<Part>> {
        if self.titles.chosen.is_some() {
            self.leave_menus();
        } else {
            self.back_to_bar(0);
        }
        Vec::new()
    }

    fn hover(&mut self, x: i32, y: i32) -> bool {
        let before = (self.hot_tool, self.hot_arrow);
        let hit = if self.layout.rebar.contains(x, y) { self.tool_at(x, y).filter(|(t, _)| self.tool_enabled(*t)) } else { None };
        self.hot_tool = hit.map(|h| h.0);
        self.hot_arrow = hit.is_some_and(|h| h.1);
        before != (self.hot_tool, self.hot_arrow)
    }

    fn pointer_left(&mut self) -> bool {
        let changed = self.hot_tool.is_some();
        self.hot_tool = None;
        changed
    }

    fn pointer(&self, x: i32, y: i32) -> Pointer {
        if self.layout.tree_split.contains(x, y) {
            Pointer::SizeWE
        } else if self.layout.list_split.contains(x, y) {
            Pointer::HeaderDivider
        } else {
            Pointer::Arrow
        }
    }

    fn press(&mut self, part: Option<Part>, x: i32, y: i32) -> Press<Part> {
        self.leave_menus();
        match part {
            Some(p @ (Part::Minimize | Part::Maximize | Part::Close)) => Press::Hold(p),
            Some(p @ (Part::Icon | Part::Menu(_))) => Press::Act(p),
            Some(p @ Part::Tool(t)) if self.tool_enabled(t) => Press::Hold(p),
            Some(Part::ComposeArrow) => Press::Done,
            Some(p @ Part::Header(_)) => Press::Hold(p),
            Some(Part::Folder(k)) => {
                self.focus = Pane::Folders;
                if let Some(id) = self.folder_list().get(k).map(|f| f.id.clone()) {
                    self.open_folder(id);
                }
                Press::Done
            }
            Some(Part::Row(n)) => {
                self.focus = Pane::List;
                self.select_row(n);
                // Held, the message may be dragged onto a folder.
                self.drag = Some(Drag::Message(x, y, false));
                Press::Grab(Part::Row(n), 0)
            }
            Some(Part::List) => {
                self.focus = Pane::List;
                Press::Done
            }
            Some(Part::Preview) => {
                self.focus = Pane::Preview;
                Press::Done
            }
            Some(Part::TreeSplit) => {
                self.drag = Some(Drag::TreeSplit(x, self.tree_w));
                Press::Grab(Part::TreeSplit, 0)
            }
            Some(Part::ListSplit) => {
                self.drag = Some(Drag::ListSplit(y, self.list_h));
                Press::Grab(Part::ListSplit, 0)
            }
            Some(Part::ListScroll(ScrollPart::Thumb)) => {
                self.drag = Some(Drag::ListThumb(y, self.list_top));
                Press::Grab(Part::ListScroll(ScrollPart::Thumb), 0)
            }
            Some(Part::BodyScroll(ScrollPart::Thumb)) => {
                self.drag = Some(Drag::BodyThumb(y, self.body_top));
                Press::Grab(Part::BodyScroll(ScrollPart::Thumb), 0)
            }
            Some(p @ Part::ListScroll(s)) => {
                let page = self.page_rows() as i64;
                self.scroll_list(match s {
                    ScrollPart::Up => -1,
                    ScrollPart::Down => 1,
                    ScrollPart::PageUp => -page,
                    _ => page,
                });
                Press::Hold(p)
            }
            Some(p @ Part::BodyScroll(s)) => {
                let page = self.body_page() as i64;
                self.scroll_body(match s {
                    ScrollPart::Up => -1,
                    ScrollPart::Down => 1,
                    ScrollPart::PageUp => -page,
                    _ => page,
                });
                Press::Hold(p)
            }
            None => Press::Nothing,
            Some(_) => Press::Done,
        }
    }

    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Minimize | Part::Maximize | Part::Close => vec![Effect::Activate(part)],
            Part::Tool(t) => self.command(t.command()),
            Part::Header(k) => {
                self.sort_by(k);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    fn double_click(&mut self, x: i32, y: i32) -> Option<Vec<Effect<Part>>> {
        match self.hit(x, y) {
            Some(Part::Row(_)) => Some(self.command(Command::OpenMessage)),
            Some(Part::Icon) => Some(vec![Effect::Close]),
            None if kit::TITLE_ROWS.contains(&y) => Some(vec![Effect::Activate(Part::Maximize)]),
            _ => None,
        }
    }

    fn drag(&mut self, _part: Part, _grab_y: i32, _value: i32, x: i32, y: i32) -> bool {
        match self.drag {
            Some(Drag::TreeSplit(x0, w0)) => {
                self.tree_w = (w0 + x - x0).max(40);
                self.relayout();
                self.tree_w = self.layout.tree.w;
                true
            }
            Some(Drag::ListSplit(y0, h0)) => {
                self.list_h = (h0 + y - y0).max(HEADER_H + 8);
                self.relayout();
                self.list_h = self.layout.list.h;
                true
            }
            Some(Drag::ListThumb(y0, top)) => {
                let Some(b) = self.list_bar() else { return false };
                let before = self.list_top;
                self.list_top = b.dragged(top as i32, y - y0);
                before != self.list_top
            }
            Some(Drag::BodyThumb(y0, top)) => {
                let Some(b) = self.body_bar() else { return false };
                let before = self.body_top;
                self.body_top = b.dragged(top as i32, y - y0);
                before != self.body_top
            }
            Some(Drag::Message(x0, y0, moving)) => {
                // A drag starts past Windows' 4-pixel square (SM_CXDRAG's default).
                let moving = moving || (x - x0).abs() > 2 || (y - y0).abs() > 2;
                self.drag = Some(Drag::Message(x0, y0, moving));
                let before = self.drop_folder;
                self.drop_folder = if moving && self.layout.tree.contains(x, y) {
                    self.folder_at(x, y).filter(|&k| self.folder_list().get(k).is_some_and(|f| Some(&f.id) != self.current.as_ref()))
                } else {
                    None
                };
                before != self.drop_folder
            }
            None => false,
        }
    }

    fn dropped(&mut self, _part: Part, _x: i32, _y: i32) -> Vec<Effect<Part>> {
        if let (Some(Drag::Message(_, _, true)), Some(k)) = (self.drag, self.drop_folder)
            && let Some(id) = self.folder_list().get(k).map(|f| f.id.clone())
        {
            self.move_selected(id);
        }
        self.drag = None;
        self.drop_folder = None;
        Vec::new()
    }

    fn button(&mut self, button: Button, down: bool, x: i32, y: i32) -> Vec<Effect<Part>> {
        if button != Button::Right || down {
            return Vec::new();
        }
        self.leave_menus();
        match self.hit(x, y) {
            Some(Part::Folder(k)) => {
                self.menu_folder = self.folder_list().get(k).map(|f| f.id.clone());
                vec![Effect::Activate(Part::Ask(Command::FolderMenu))]
            }
            Some(Part::Row(n)) => {
                self.focus = Pane::List;
                self.select_row(n);
                vec![Effect::Activate(Part::Ask(Command::ListMenu))]
            }
            _ => Vec::new(),
        }
    }

    fn wheel(&mut self, notches: i32) {
        let by = -i64::from(notches) * 3;
        match self.focus {
            Pane::Preview => self.scroll_body(by),
            _ => self.scroll_list(by),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::store::{Flags, When};

    fn env(id: &str, from: &str, minute: u8, read: bool) -> Envelope {
        Envelope {
            id: MessageId(id.into()),
            from: from.into(),
            to: "You".into(),
            cc: String::new(),
            subject: format!("about {id}"),
            date: When { year: 2026, month: 12, day: 1, hour: 20, minute },
            flags: Flags { read, ..Flags::default() },
        }
    }

    fn folders() -> Vec<FolderInfo> {
        FolderKind::FIVE.iter().map(|&k| FolderInfo { id: FolderId(k.name().into()), name: k.name().into(), kind: k, total: 0, unread: 0 }).collect()
    }

    fn ready() -> MailWindow {
        let mut w = MailWindow::new(Era::Win98, Icon { width: 16, height: 16, pixels: vec![0; 256] });
        assert_eq!(w.take_requests(), vec![Request::Folders]);
        let mut f = folders();
        f[0].unread = 2;
        f[0].total = 3;
        w.answer(Answer::Folders(Ok(f)));
        assert_eq!(w.take_requests(), vec![Request::List(FolderId("Inbox".into()))], "the Inbox is asked for");
        assert_eq!(w.title(), "Inbox - Outlook Express");
        assert_eq!(w.status_text(), "Loading...");
        w.answer(Answer::List(FolderId("Inbox".into()), Ok(vec![env("b", "Bea", 9, false), env("a", "Al", 5, true), env("c", "Cy", 7, false)])));
        w
    }

    #[test]
    fn the_inbox_opens_sorted_by_received() {
        let w = ready();
        let ids: Vec<&str> = w.order.iter().map(|&i| w.envelopes()[i].id.0.as_str()).collect();
        assert_eq!(ids, ["a", "c", "b"]);
        assert_eq!(w.status_text(), "3 message(s), 2 unread");
    }

    #[test]
    fn selecting_shows_the_body_and_marks_it_read() {
        let mut w = ready();
        w.focus = Pane::List;
        w.key(Key::Down, Mods::default());
        assert_eq!(w.selected, Some(MessageId("a".into())));
        assert_eq!(w.take_requests(), vec![Request::Body(MessageId("a".into()))], "already read: no mark");
        w.key(Key::Down, Mods::default());
        assert_eq!(w.take_requests(), vec![Request::Body(MessageId("c".into())), Request::SetRead(MessageId("c".into()), true)]);
        assert_eq!(w.status_text(), "3 message(s), 1 unread");
        assert_eq!(w.folder_list()[0].unread, 1);
        assert_eq!(w.body, Loading::Waiting);
        w.answer(Answer::Body(MessageId("c".into()), Ok("Hello\nthere".into())));
        assert_eq!(w.body_lines, vec!["Hello", "there"]);
        // A late answer for another message is not shown.
        w.answer(Answer::Body(MessageId("a".into()), Ok("old".into())));
        assert_eq!(w.body_lines, vec!["Hello", "there"]);
    }

    #[test]
    fn delete_moves_to_deleted_items_and_selects_the_next() {
        let mut w = ready();
        w.focus = Pane::List;
        w.key(Key::Home, Mods::default());
        w.take_requests();
        w.key(Key::Delete, Mods::default());
        let r = w.take_requests();
        assert_eq!(r[0], Request::Move(MessageId("a".into()), FolderId("Deleted Items".into())));
        assert_eq!(w.selected, Some(MessageId("c".into())));
        assert_eq!(w.envelopes().len(), 2);
    }

    #[test]
    fn a_header_click_sorts_and_again_turns_it_round() {
        let mut w = ready();
        w.sort_by(2);
        let from: Vec<&str> = w.order.iter().map(|&i| w.envelopes()[i].from.as_str()).collect();
        assert_eq!(from, ["Al", "Bea", "Cy"]);
        w.sort_by(2);
        let from: Vec<&str> = w.order.iter().map(|&i| w.envelopes()[i].from.as_str()).collect();
        assert_eq!(from, ["Cy", "Bea", "Al"]);
    }

    #[test]
    fn what_is_not_connected_is_grey() {
        let w = ready();
        assert!(!w.enabled(Command::SendAndReceive) && !w.enabled(Command::AddressBook));
        assert!(!w.tool_enabled(Tool::SendReceive));
    }

    #[test]
    fn a_refusal_is_said_and_the_store_asked_again() {
        let mut w = ready();
        w.take_requests();
        w.answer(Answer::Changed(Err(StoreError::new("The disk is full."))));
        assert_eq!(w.status_text(), "The disk is full.");
        assert_eq!(w.take_requests(), vec![Request::Folders, Request::List(FolderId("Inbox".into()))]);
    }

    #[test]
    fn the_maximized_window_lays_out_as_98s() {
        let l = Layout::new((800, 572), true, TREE_W, LIST_H, true);
        assert_eq!(l.rebar, Rect::new(0, 38, 800, 57));
        assert_eq!(l.tree, Rect::new(0, 98, 200, 454));
        assert_eq!(l.list, Rect::new(204, 98, 596, 226));
        assert_eq!(l.preview, Rect::new(204, 327, 596, 225));
        assert_eq!(l.status, Some(Rect::new(0, 552, 800, 20)));
    }

    #[test]
    fn a_message_dragged_onto_a_folder_moves_there_and_deleted_items_asks() {
        let mut w = ready();
        w.take_requests();
        let row = w.layout.rows_area(false);
        let (x, y) = (row.x + 50, row.y + 3);
        assert!(matches!(w.press(Some(Part::Row(0)), x, y), Press::Grab(..)));
        w.take_requests();
        // Over Drafts in the folder list (the fifth folder, one row below the root per folder).
        let t = w.layout.tree.inset(2, 2, 2, 2);
        let (fx, fy) = (t.x + 50, t.y + ROW_H * 5 + 4);
        assert!(w.drag(Part::Row(0), 0, 0, fx, fy), "the folder is lit");
        assert_eq!(w.drop_folder, Some(4));
        w.dropped(Part::Row(0), fx, fy);
        let asked = w.take_requests();
        assert!(asked.contains(&Request::Move(MessageId("a".into()), FolderId("Drafts".into()))), "{asked:?}");
        assert_eq!(w.drop_folder, None);
        // In Deleted Items, Delete asks first; the answer deletes for good.
        w.open_folder(FolderId("Deleted Items".into()));
        w.answer(Answer::List(FolderId("Deleted Items".into()), Ok(vec![env("d", "Di", 1, true), env("e", "Ei", 2, true)])));
        w.focus = Pane::List;
        w.key(Key::Home, Mods::default());
        w.take_requests();
        assert_eq!(w.command(Command::Delete), vec![Effect::Activate(Part::Ask(Command::Delete))]);
        // The question is about the message selected when it was asked (the review of 2026-12-02,
        // finding 1): the selection moves on meanwhile (Next in the message window), Yes still
        // deletes only that one.
        let (asked, _) = w.selected_message().expect("one selected");
        w.key(Key::Down, Mods::default());
        let now = w.selected_message().expect("another selected").0;
        assert_ne!(now, asked);
        w.take_requests();
        w.delete_forever(&asked);
        let requests = w.take_requests();
        assert!(requests.contains(&Request::DeleteForever(asked.clone())) && !requests.contains(&Request::DeleteForever(now.clone())));
        // Gone meanwhile: nothing is deleted.
        w.delete_forever(&asked);
        assert!(w.take_requests().is_empty());
        // Empty Folder deletes only what was listed when it asked.
        let listed = w.listed_ids(&FolderId("Deleted Items".into()));
        assert_eq!(listed, Some(vec![now.clone()]));
        w.empty_folder(FolderId("Deleted Items".into()), listed);
        assert!(w.take_requests().contains(&Request::EmptyFolder(FolderId("Deleted Items".into()), Some(vec![now]))));
    }

    #[test]
    fn long_lines_wrap_at_words() {
        let lines = wrap("one two three four five six seven eight nine ten", 60);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|l| !l.ends_with(' ')));
    }
}
