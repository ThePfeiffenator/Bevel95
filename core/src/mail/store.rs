//! What Outlook Express's windows know of a mailbox: the `Store` trait, and the plain-text form of
//! one message as the play mailbox keeps it (decisions.md, "Outlook Express (the look, over a play
//! mailbox)").
//!
//! **No mail is sent or fetched by anything here.** The windows talk only to a `Store`; the first
//! one (the Windows side's play mailbox, `programs/mail`) keeps messages as files in Bevel95's data
//! folder and opens no connection. A real mail store (the owner's plan: a bundled command-line mail
//! tool behind it, later a sign-in tool) is a second implementation of the same trait, and the
//! windows do not change:
//!
//! - Every call may be slow (a server far away) and may fail with a plain reason (`StoreError`): the
//!   Windows side calls it on a thread of its own and the window draws "loading" meanwhile.
//! - Folders come with their counts; a folder's messages come as envelopes (from, to, subject, date,
//!   flags) without their bodies, so a list of thousands shows at once; a body is asked for when a
//!   message is shown.
//! - A message is known by its id, never by its place in a list (a list may change under it).

/// A folder's identity, as the store names it ("Inbox", "Outbox", ... for the five of Outlook
/// Express; a real store may have others).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FolderId(pub String);

/// A message's identity in its store (the play mailbox: "<folder>/<file>").
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageId(pub String);

/// The five folders Outlook Express 4 always has, each with its own picture; `Other` for a folder of
/// the store's own (a real store's), drawn as Inbox's kind of folder (PROVISIONAL).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FolderKind {
    Inbox,
    Outbox,
    Sent,
    Deleted,
    Drafts,
    Other,
}

impl FolderKind {
    /// The folder's name as Outlook Express 4 shows it.
    pub fn name(self) -> &'static str {
        match self {
            FolderKind::Inbox => "Inbox",
            FolderKind::Outbox => "Outbox",
            FolderKind::Sent => "Sent Items",
            FolderKind::Deleted => "Deleted Items",
            FolderKind::Drafts => "Drafts",
            FolderKind::Other => "Folder",
        }
    }

    /// The five, in the folder list's order.
    pub const FIVE: [FolderKind; 5] = [FolderKind::Inbox, FolderKind::Outbox, FolderKind::Sent, FolderKind::Deleted, FolderKind::Drafts];

    /// Folders whose list shows whom a message went to ("To", "Sent") rather than "From", "Received".
    pub fn outgoing(self) -> bool {
        matches!(self, FolderKind::Outbox | FolderKind::Sent | FolderKind::Drafts)
    }
}

/// A folder and its counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderInfo {
    pub id: FolderId,
    pub name: String,
    pub kind: FolderKind,
    pub total: usize,
    pub unread: usize,
}

/// A date and time as a message carries it (the PC's local time).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct When {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

impl When {
    /// Outlook Express 4's list form, Windows 98's short date and time: "12/1/26 8:54 PM".
    pub fn short(self) -> String {
        let h12 = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        let ampm = if self.hour < 12 { "AM" } else { "PM" };
        format!("{}/{}/{:02} {h12}:{:02} {ampm}", self.month, self.day, self.year % 100, self.minute)
    }

    /// The read window's form, Windows 98's long date and time: "Tuesday, December 01, 2026 8:53 PM"
    /// (`read-message-window`).
    pub fn long(self) -> String {
        const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
        const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        // Sakamoto's day of the week (0 = Sunday).
        let (m, d) = (i32::from(self.month.clamp(1, 12)), i32::from(self.day));
        let y = i32::from(self.year) - i32::from(m < 3);
        let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let dow = (y + y / 4 - y / 100 + y / 400 + t[(m - 1) as usize] + d).rem_euclid(7) as usize;
        let h12 = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        let ampm = if self.hour < 12 { "AM" } else { "PM" };
        format!("{}, {} {:02}, {} {h12}:{:02} {ampm}", DAYS[dow], MONTHS[(m - 1) as usize], self.day, self.year, self.minute)
    }

    /// The play mailbox's form: "2026-12-01 20:54".
    pub fn stored(self) -> String {
        format!("{:04}-{:02}-{:02} {:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute)
    }

    pub fn parse(s: &str) -> Option<When> {
        let (date, time) = s.trim().split_once(' ')?;
        let mut d = date.split('-').map(|p| p.parse::<u16>().ok());
        let mut t = time.split(':').map(|p| p.parse::<u8>().ok());
        let w = When { year: d.next()??, month: d.next()?? as u8, day: d.next()?? as u8, hour: t.next()??, minute: t.next()?? };
        ((1..=12).contains(&w.month) && (1..=31).contains(&w.day) && w.hour < 24 && w.minute < 60).then_some(w)
    }
}

/// A message's priority (the list's "!" column).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

/// What the list shows of a message's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Flags {
    pub read: bool,
    pub replied: bool,
    pub attachment: bool,
    pub priority: Priority,
}

/// A message without its body: what a list shows and sorts by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub id: MessageId,
    pub from: String,
    pub to: String,
    /// Whom a copy went to (Reply to All answers them too).
    pub cc: String,
    pub subject: String,
    pub date: When,
    pub flags: Flags,
}

/// A message being written (the New Message window), to save as a draft or to queue for sending.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    pub body: String,
}

/// Why a store could not do what was asked, in words a person can read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError(pub String);

impl StoreError {
    pub fn new(reason: impl Into<String>) -> StoreError {
        StoreError(reason.into())
    }
}

/// A mailbox. Every call may take long and may fail; the Windows side calls it off the window's
/// thread. Ids stay valid until the message is moved (a move gives its new id) or deleted.
pub trait Store: Send {
    /// The folders with their counts, in the order the folder list shows them.
    fn folders(&mut self) -> Result<Vec<FolderInfo>, StoreError>;
    /// A folder's messages without their bodies (in no particular order: the window sorts).
    fn envelopes(&mut self, folder: &FolderId) -> Result<Vec<Envelope>, StoreError>;
    /// A message's body as plain text.
    fn body(&mut self, id: &MessageId) -> Result<String, StoreError>;
    /// A message as a draft to edit again (its To, Cc, Bcc, Subject and body: a draft opened from
    /// Drafts; also how a window makes sure the draft it replaces is still the one it saved).
    fn draft(&mut self, id: &MessageId) -> Result<Draft, StoreError>;
    /// Marks a message read or unread.
    fn set_read(&mut self, id: &MessageId, read: bool) -> Result<(), StoreError>;
    /// Moves a message to another folder; its new id.
    fn move_to(&mut self, id: &MessageId, to: &FolderId) -> Result<MessageId, StoreError>;
    /// Deletes a message for good (Deleted Items' Empty Folder only).
    fn delete_forever(&mut self, id: &MessageId) -> Result<(), StoreError>;
    /// Keeps a draft in Drafts (`replacing`: the earlier copy of the same draft, which goes); its id.
    fn save_draft(&mut self, draft: &Draft, replacing: Option<&MessageId>) -> Result<MessageId, StoreError>;
    /// Puts a message in the Outbox to be sent; its id. (Nothing sends it yet: no store sends mail.)
    fn queue(&mut self, draft: &Draft) -> Result<MessageId, StoreError>;
}

/// One message as a file of the play mailbox: a few header lines ("From: ", "To: ", "Cc: ",
/// "Subject: ", "Date: ", "Flags: "), an empty line, the body. Plain UTF-8 text a person can read;
/// lines end in CRLF when written (any ending is read).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredMessage {
    pub from: String,
    pub to: String,
    pub cc: String,
    /// Kept only on the writer's own copies (Drafts, Outbox): "Bcc: " is written when not empty.
    pub bcc: String,
    pub subject: String,
    pub date: When,
    pub flags: Flags,
    pub body: String,
}

impl StoredMessage {
    /// Reads a message file's text; `None` when it has no header at all.
    pub fn parse(text: &str) -> Option<StoredMessage> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let (head, body) = match text.find("\r\n\r\n") {
            Some(i) => (&text[..i], &text[i + 4..]),
            None => match text.find("\n\n") {
                Some(i) => (&text[..i], &text[i + 2..]),
                None => (text, ""),
            },
        };
        let mut m = StoredMessage { body: body.replace("\r\n", "\n"), ..Default::default() };
        let mut any = false;
        for line in head.lines() {
            let Some((key, value)) = line.split_once(':') else { continue };
            let value = value.trim().to_string();
            any = true;
            match key.trim().to_ascii_lowercase().as_str() {
                "from" => m.from = value,
                "to" => m.to = value,
                "cc" => m.cc = value,
                "bcc" => m.bcc = value,
                "subject" => m.subject = value,
                "date" => m.date = When::parse(&value).unwrap_or_default(),
                "flags" => {
                    for f in value.split_whitespace() {
                        match f {
                            "read" => m.flags.read = true,
                            "replied" => m.flags.replied = true,
                            "attachment" => m.flags.attachment = true,
                            "high" => m.flags.priority = Priority::High,
                            "low" => m.flags.priority = Priority::Low,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        any.then_some(m)
    }

    /// The file's text.
    pub fn to_text(&self) -> String {
        let mut flags = Vec::new();
        if self.flags.read {
            flags.push("read");
        }
        if self.flags.replied {
            flags.push("replied");
        }
        if self.flags.attachment {
            flags.push("attachment");
        }
        match self.flags.priority {
            Priority::High => flags.push("high"),
            Priority::Low => flags.push("low"),
            Priority::Normal => {}
        }
        let one = |s: &str| s.replace(['\r', '\n'], " ");
        let mut t = format!("From: {}\r\nTo: {}\r\n", one(&self.from), one(&self.to));
        if !self.cc.is_empty() {
            t.push_str(&format!("Cc: {}\r\n", one(&self.cc)));
        }
        if !self.bcc.is_empty() {
            t.push_str(&format!("Bcc: {}\r\n", one(&self.bcc)));
        }
        t.push_str(&format!("Subject: {}\r\nDate: {}\r\nFlags: {}\r\n\r\n", one(&self.subject), self.date.stored(), flags.join(" ")));
        t.push_str(&self.body.replace("\r\n", "\n").replace('\n', "\r\n"));
        t
    }

    /// Its envelope under `id`.
    pub fn envelope(&self, id: MessageId) -> Envelope {
        Envelope { id, from: self.from.clone(), to: self.to.clone(), cc: self.cc.clone(), subject: self.subject.clone(), date: self.date, flags: self.flags }
    }

    /// The message as a draft to edit again (a draft opened from Drafts).
    pub fn draft(&self) -> Draft {
        Draft { to: self.to.clone(), cc: self.cc.clone(), bcc: self.bcc.clone(), subject: self.subject.clone(), body: self.body.clone() }
    }
}

/// The one message the play mailbox starts with, in Bevel95's own words (not Microsoft's welcome
/// message): what this is and what it is not.
pub fn welcome(now: When) -> StoredMessage {
    StoredMessage {
        from: "Bevel95".into(),
        to: "You".into(),
        cc: String::new(),
        bcc: String::new(),
        subject: "Welcome to Outlook Express in Bevel95".into(),
        date: now,
        flags: Flags::default(),
        body: WELCOME_BODY.into(),
    }
}

const WELCOME_BODY: &str = "Hello,

This window is the look of Outlook Express 4 from Windows 98, rebuilt by Bevel95.

It is not connected to any real mail yet. Nothing you write here is sent, and no mail arrives: the folders on the left are a play mailbox, kept as plain text files in the Mail folder of Bevel95's own data folder on this PC.

What you can do with it:
- Read this message, and mark it read or unread.
- Write a new message. Send puts it in the Outbox, where it stays.
- Save a message as a draft, or delete one (it goes to Deleted Items first).

Real mail may come in a later version of Bevel95. Until then, nothing leaves this PC.

Bevel95
";

/// The plain words said when the person sends a message (once, and in the status bar).
pub const NOT_CONNECTED: &str = "Real mail is not connected yet: the message waits in the Outbox and is not sent.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_file_goes_back_and_forth() {
        let m = StoredMessage {
            from: "A".into(),
            to: "B".into(),
            cc: "C".into(),
            bcc: String::new(),
            subject: "Hi\nthere".into(),
            date: When { year: 2026, month: 12, day: 1, hour: 20, minute: 54 },
            flags: Flags { read: true, replied: false, attachment: false, priority: Priority::High },
            body: "line one\nline two\n".into(),
        };
        let t = m.to_text();
        assert!(t.starts_with("From: A\r\nTo: B\r\nCc: C\r\nSubject: Hi there\r\nDate: 2026-12-01 20:54\r\nFlags: read high\r\n\r\n"));
        let back = StoredMessage::parse(&t).unwrap();
        assert_eq!(back.subject, "Hi there");
        assert_eq!(back.body, "line one\nline two\n");
        assert_eq!(back.flags, m.flags);
        assert_eq!(back.date, m.date);
        assert_eq!(StoredMessage::parse("no header here"), None);
    }

    #[test]
    fn dates_as_98_shows_them() {
        let w = When { year: 2026, month: 12, day: 1, hour: 20, minute: 54 };
        assert_eq!(w.short(), "12/1/26 8:54 PM");
        assert_eq!(When { minute: 53, ..w }.long(), "Tuesday, December 01, 2026 8:53 PM");
        assert_eq!(When { hour: 0, minute: 5, ..w }.short(), "12/1/26 12:05 AM");
        assert_eq!(When::parse("2026-12-01 20:54"), Some(w));
        assert_eq!(When::parse("2026-13-01 20:54"), None);
    }

    #[test]
    fn the_welcome_says_what_it_is_not() {
        let w = welcome(When::default());
        assert!(w.body.contains("not connected to any real mail"));
        assert!(w.body.contains("Nothing you write here is sent"));
        assert!(!w.flags.read);
    }
}
