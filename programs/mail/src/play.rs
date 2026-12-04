//! The play mailbox: the first `Store` behind Outlook Express's windows (decisions.md, "Outlook Express
//! (the look, over a play mailbox)"). **It opens no connection and sends nothing**: it is a folder of
//! plain text files in Bevel95's data folder, `Mail\`, one subfolder per folder of Outlook Express
//! (Inbox, Outbox, Sent Items, Deleted Items, Drafts) and **one file per message** (`<n>.mail`,
//! `store::StoredMessage`'s text): marking one message read rewrites that one small file (through
//! `state_file::write_whole`: whole or not at all), a move is one rename, a damaged file costs one
//! message, never a folder; and it is the shape a real mail store's local copy may take later.
//!
//! The first start (no `Mail` folder yet) makes the five folders and puts Bevel95's own welcome
//! message in the Inbox (`store::welcome`). Ids are "<folder>/<n>.mail"; an id of any other form is
//! refused, so no id can reach outside the mailbox.

use std::path::{Path, PathBuf};

use bevel_core::mail::store::{Draft, Envelope, FolderId, FolderInfo, FolderKind, MessageId, Store, StoreError, StoredMessage, When, welcome};
use bevel_winkit::state_file;

pub struct PlayStore {
    root: PathBuf,
    now: fn() -> When,
}

const EXT: &str = ".mail";
/// The largest message file the play mailbox reads (finding 14 of the review of 2026-12-02), and
/// since 2026-12-03 also the largest it writes (`text_within`).
const MAX_MESSAGE: u64 = 4 * 1024 * 1024;
/// What the play mailbox says of a message too large to keep (PROVISIONAL: Bevel95's own words).
const TOO_LARGE: &str = "This message is too large for the play mailbox, which keeps messages of up to 4 MB. Nothing was saved; shorten the message and try again.";
/// How many numbers a new message tries when others take them meanwhile.
const TRIES: usize = 20;
static SERIAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `from` renamed to `to`, failing when `to` exists (MoveFileExW without replacing: Rust's rename
/// replaces on Windows).
fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW};
    let w = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    let (f, t) = (w(from), w(to));
    // SAFETY: two NUL-terminated paths that live through the call.
    if unsafe { MoveFileExW(f.as_ptr(), t.as_ptr(), MOVEFILE_WRITE_THROUGH) } != 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

/// Whether `name` is a temporary file of a message's writing: `<digits>.mail.<digits>.<digits>.tmp`.
fn is_leftover(name: &str) -> bool {
    let Some(rest) = name.strip_suffix(".tmp") else { return false };
    let parts: Vec<&str> = rest.split('.').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    matches!(parts.as_slice(), [n, "mail", p, k] if digits(n) && digits(p) && digits(k))
}

fn plain(e: &std::io::Error) -> StoreError {
    StoreError::new(match e.kind() {
        std::io::ErrorKind::NotFound => "The message is no longer there.".to_string(),
        std::io::ErrorKind::PermissionDenied => "Windows did not allow the play mailbox's file to be changed.".to_string(),
        _ => format!("The play mailbox could not be read or written (Windows' error {}).", e.raw_os_error().unwrap_or(0)),
    })
}

impl PlayStore {
    /// The play mailbox in `root` (Bevel95's data folder's `Mail`); made, with the welcome message,
    /// when it is not there yet.
    pub fn open(root: PathBuf, now: fn() -> When) -> Result<PlayStore, StoreError> {
        let fresh = !root.exists();
        for k in FolderKind::FIVE {
            std::fs::create_dir_all(root.join(k.name())).map_err(|e| plain(&e))?;
        }
        let store = PlayStore { root, now };
        if fresh {
            Self::add_in(&store.root.join(FolderKind::Inbox.name()), &welcome(now()))?;
        }
        store.clear_leftovers();
        Ok(store)
    }

    fn kind_of(folder: &str) -> Option<FolderKind> {
        FolderKind::FIVE.into_iter().find(|k| k.name() == folder)
    }

    /// The file of message `id`, when the id has the mailbox's own form.
    fn path_of(&self, id: &MessageId) -> Result<PathBuf, StoreError> {
        let bad = || StoreError::new("The message is not one of this mailbox's.");
        let (folder, file) = id.0.split_once('/').ok_or_else(bad)?;
        let digits = file.strip_suffix(EXT).ok_or_else(bad)?;
        if Self::kind_of(folder).is_none() || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        Ok(self.root.join(folder).join(file))
    }

    fn folder_path(&self, id: &FolderId) -> Result<PathBuf, StoreError> {
        Self::kind_of(&id.0).map(|k| self.root.join(k.name())).ok_or_else(|| StoreError::new("There is no such folder."))
    }

    /// The message files of a folder, by name.
    fn files(dir: &Path) -> Result<Vec<String>, StoreError> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .map_err(|e| plain(&e))?
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.strip_suffix(EXT).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())))
            .collect();
        names.sort();
        Ok(names)
    }

    /// A message's file, refused when it is larger than any message of this mailbox can be
    /// (`MAX_MESSAGE`: a file put there by hand is never read whole into memory; finding 14).
    fn read(path: &Path) -> Result<StoredMessage, StoreError> {
        let len = std::fs::metadata(path).map_err(|e| plain(&e))?.len();
        if len > MAX_MESSAGE {
            return Err(StoreError::new("The message's file is too large for the play mailbox."));
        }
        let text = std::fs::read_to_string(path).map_err(|e| plain(&e))?;
        StoredMessage::parse(&text).ok_or_else(|| StoreError::new("The message's file is not one the play mailbox can read."))
    }

    /// A message's text, refused before anything is written or deleted when its file would be larger
    /// than the play mailbox reads back (`MAX_MESSAGE`): a message saved that could not be opened
    /// again would be lost, and Save Draft deleted the old draft after writing the new (an outside
    /// audit of 2026-12-03).
    fn text_within(m: &StoredMessage) -> Result<String, StoreError> {
        let text = m.to_text();
        if text.len() as u64 > MAX_MESSAGE {
            return Err(StoreError::new(TOO_LARGE));
        }
        Ok(text)
    }

    /// Writes an existing message's own file again (a read mark): whole or not at all.
    fn write(path: &Path, m: &StoredMessage) -> Result<(), StoreError> {
        let text = Self::text_within(m)?;
        state_file::write_whole(path, text.as_bytes()).map_err(|e| plain(&e))
    }

    /// A free name in `dir`: one more than the highest.
    fn next_name(dir: &Path) -> Result<String, StoreError> {
        let top = Self::files(dir)?.iter().filter_map(|n| n.strip_suffix(EXT)?.parse::<u64>().ok()).max().unwrap_or(0);
        Ok(format!("{}{EXT}", top + 1))
    }

    /// Puts `from` in `dir` under the next free number, never replacing a file there: a number
    /// taken meanwhile (another program's message) is skipped (the review of 2026-12-02, finding 3:
    /// a rename on Windows replaces). `from` is moved, not copied.
    fn place(from: &Path, dir: &Path) -> Result<String, StoreError> {
        for _ in 0..TRIES {
            let name = Self::next_name(dir)?;
            match move_new(from, &dir.join(&name)) {
                Ok(()) => return Ok(name),
                Err(e) if matches!(e.raw_os_error(), Some(80 | 183)) => continue,
                Err(e) => return Err(plain(&e)),
            }
        }
        Err(StoreError::new("The message could not be put in its folder just now; try again."))
    }

    /// A new message's file in `dir`: written whole under a temporary name, then put in place under
    /// a free number (`place`).
    fn add_in(dir: &Path, m: &StoredMessage) -> Result<String, StoreError> {
        // The size first: nothing is written for a message the mailbox could not read back.
        let text = Self::text_within(m)?;
        let temp = dir.join(format!("0{EXT}.{}.{}.tmp", std::process::id(), SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let written = (|| {
            use std::io::Write;
            let mut f = std::fs::File::create_new(&temp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()
        })();
        let placed = written.map_err(|e| plain(&e)).and_then(|()| Self::place(&temp, dir));
        if placed.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        placed
    }

    fn add(&mut self, kind: FolderKind, m: &StoredMessage) -> Result<MessageId, StoreError> {
        let dir = self.root.join(kind.name());
        let name = Self::add_in(&dir, m)?;
        Ok(MessageId(format!("{}/{name}", kind.name())))
    }

    /// Clears temporary files a killed Outlook Express left in the folders (`<n>.mail.<pid>.<k>.tmp`,
    /// made more than a day ago; nothing else is touched; finding 14).
    fn clear_leftovers(&self) {
        for k in FolderKind::FIVE {
            let Ok(entries) = std::fs::read_dir(self.root.join(k.name())) else { continue };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if !is_leftover(&name) {
                    continue;
                }
                let old = e.metadata().ok().filter(|m| m.is_file()).and_then(|m| m.created().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() >= 86_400);
                if old {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }

    fn message_of_draft(&self, d: &Draft, read: bool) -> StoredMessage {
        let mut m = StoredMessage { from: "You".into(), to: d.to.clone(), cc: d.cc.clone(), bcc: d.bcc.clone(), subject: d.subject.clone(), date: (self.now)(), body: d.body.clone(), ..Default::default() };
        m.flags.read = read;
        m
    }
}

impl Store for PlayStore {
    fn folders(&mut self) -> Result<Vec<FolderInfo>, StoreError> {
        FolderKind::FIVE
            .into_iter()
            .map(|k| {
                let dir = self.root.join(k.name());
                // Only what the list shows counts (a damaged or too large file is not listed).
                let read: Vec<StoredMessage> = Self::files(&dir)?.iter().filter_map(|n| Self::read(&dir.join(n)).ok()).collect();
                let unread = read.iter().filter(|m| !m.flags.read).count();
                Ok(FolderInfo { id: FolderId(k.name().into()), name: k.name().into(), kind: k, total: read.len(), unread })
            })
            .collect()
    }

    fn envelopes(&mut self, folder: &FolderId) -> Result<Vec<Envelope>, StoreError> {
        let dir = self.folder_path(folder)?;
        Ok(Self::files(&dir)?
            .into_iter()
            .filter_map(|n| Self::read(&dir.join(&n)).ok().map(|m| m.envelope(MessageId(format!("{}/{n}", folder.0)))))
            .collect())
    }

    fn body(&mut self, id: &MessageId) -> Result<String, StoreError> {
        Ok(Self::read(&self.path_of(id)?)?.body)
    }

    fn draft(&mut self, id: &MessageId) -> Result<Draft, StoreError> {
        Ok(Self::read(&self.path_of(id)?)?.draft())
    }

    fn set_read(&mut self, id: &MessageId, read: bool) -> Result<(), StoreError> {
        let path = self.path_of(id)?;
        let mut m = Self::read(&path)?;
        if m.flags.read != read {
            m.flags.read = read;
            Self::write(&path, &m)?;
        }
        Ok(())
    }

    fn move_to(&mut self, id: &MessageId, to: &FolderId) -> Result<MessageId, StoreError> {
        let from = self.path_of(id)?;
        let dir = self.folder_path(to)?;
        // Never over another message: a number taken meanwhile is skipped (`place`).
        let name = Self::place(&from, &dir)?;
        Ok(MessageId(format!("{}/{name}", to.0)))
    }

    fn delete_forever(&mut self, id: &MessageId) -> Result<(), StoreError> {
        std::fs::remove_file(self.path_of(id)?).map_err(|e| plain(&e))
    }

    fn save_draft(&mut self, draft: &Draft, replacing: Option<&MessageId>) -> Result<MessageId, StoreError> {
        let m = self.message_of_draft(draft, true);
        let id = self.add(FolderKind::Drafts, &m)?;
        if let Some(old) = replacing {
            let _ = self.delete_forever(old);
        }
        Ok(id)
    }

    fn queue(&mut self, draft: &Draft) -> Result<MessageId, StoreError> {
        let m = self.message_of_draft(draft, true);
        self.add(FolderKind::Outbox, &m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> When {
        When { year: 2026, month: 12, day: 1, hour: 9, minute: 30 }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = bevel_winkit::log::data_dir().join("mail-tests").join(name);
        assert!(!dir.to_string_lossy().contains("AppData\\Local\\Bevel95\\"), "a scratch data folder");
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_first_start_makes_five_folders_and_one_welcome() {
        let root = scratch("first");
        let mut s = PlayStore::open(root.clone(), now).unwrap();
        let f = s.folders().unwrap();
        assert_eq!(f.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Inbox", "Outbox", "Sent Items", "Deleted Items", "Drafts"]);
        assert_eq!((f[0].total, f[0].unread), (1, 1));
        let inbox = s.envelopes(&FolderId("Inbox".into())).unwrap();
        assert_eq!(inbox[0].from, "Bevel95");
        assert!(s.body(&inbox[0].id).unwrap().contains("not connected to any real mail"));
        // A second start makes no second welcome.
        drop(s);
        let mut s = PlayStore::open(root, now).unwrap();
        assert_eq!(s.folders().unwrap()[0].total, 1);
    }

    #[test]
    fn read_marks_moves_drafts_and_the_outbox() {
        let mut s = PlayStore::open(scratch("moves"), now).unwrap();
        let id = s.envelopes(&FolderId("Inbox".into())).unwrap()[0].id.clone();
        s.set_read(&id, true).unwrap();
        assert_eq!(s.folders().unwrap()[0].unread, 0);
        let moved = s.move_to(&id, &FolderId("Deleted Items".into())).unwrap();
        assert_eq!(moved.0, "Deleted Items/1.mail");
        assert!(s.body(&id).is_err(), "gone from the Inbox");
        s.delete_forever(&moved).unwrap();
        let d = Draft { to: "a@b".into(), subject: "Hi".into(), body: "words".into(), ..Default::default() };
        let first = s.save_draft(&d, None).unwrap();
        let second = s.save_draft(&d, Some(&first)).unwrap();
        assert_eq!(s.folders().unwrap()[4].total, 1, "the earlier copy went");
        assert_eq!(s.body(&second).unwrap(), "words");
        let queued = s.queue(&d).unwrap();
        assert!(queued.0.starts_with("Outbox/"));
    }

    /// The review of 2026-12-02, findings 3, 5 and 14: a number another program took meanwhile is
    /// skipped and its file stays; a move never replaces; the store's own copy of a draft (trimmed)
    /// is what a later Save replaces; a damaged or too large file is not counted; only temporary
    /// files of exactly the store's form are leftovers.
    #[test]
    fn nothing_is_written_over_and_only_what_is_listed_counts() {
        let root = scratch("taken");
        let mut s = PlayStore::open(root.clone(), now).unwrap();
        let drafts = root.join("Drafts");
        // Another program's message under the number this one would take next.
        let other = StoredMessage { subject: "theirs".into(), ..Default::default() }.to_text();
        std::fs::write(drafts.join("1.mail"), &other).unwrap();
        let d = Draft { subject: "Meeting about ".into(), body: "words".into(), ..Default::default() };
        let mine = s.save_draft(&d, None).unwrap();
        assert_eq!(mine.0, "Drafts/2.mail");
        assert_eq!(std::fs::read_to_string(drafts.join("1.mail")).unwrap(), other, "untouched");
        // A move into a folder skips a taken number too.
        std::fs::write(root.join("Deleted Items").join("1.mail"), &other).unwrap();
        let moved = s.move_to(&mine, &FolderId("Deleted Items".into())).unwrap();
        assert_eq!(moved.0, "Deleted Items/2.mail");
        assert_eq!(std::fs::read_to_string(root.join("Deleted Items").join("1.mail")).unwrap(), other);
        // The store keeps the subject trimmed: what main.rs compares before replacing is that copy.
        let first = s.save_draft(&d, None).unwrap();
        let stored = s.draft(&first).unwrap();
        assert_ne!(stored, d);
        assert_eq!(stored.subject, "Meeting about");
        assert_eq!(s.draft(&first).ok().as_ref(), Some(&stored), "a later Save finds its own copy");
        // A damaged file and one too large are neither listed nor counted.
        std::fs::write(drafts.join("9.mail"), b"not a message").unwrap();
        let big = std::fs::File::create(drafts.join("10.mail")).unwrap();
        big.set_len(MAX_MESSAGE + 1).unwrap();
        drop(big);
        let listed = s.envelopes(&FolderId("Drafts".into())).unwrap().len();
        assert_eq!(s.folders().unwrap()[4].total, listed);
        assert!(is_leftover("7.mail.1234.5.tmp") && !is_leftover("7.mail.tmp") && !is_leftover("notes.tmp") && !is_leftover("x.mail.1.2.tmp"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An outside audit of 2026-12-03: a message larger than the mailbox reads back is refused
    /// before anything is written or deleted, on every path (a draft saved over an older one, the
    /// Outbox, a read mark), with a plain message; the old draft stays and still opens; no temporary
    /// file is left. One just within the limit is kept and opens.
    #[test]
    fn a_message_too_large_is_never_written_and_the_old_draft_stays() {
        let root = scratch("too large");
        let mut s = PlayStore::open(root.clone(), now).unwrap();
        let small = Draft { to: "a@b".into(), subject: "Hi".into(), body: "the old draft".into(), ..Default::default() };
        let old = s.save_draft(&small, None).unwrap();
        let huge = Draft { body: "x".repeat(MAX_MESSAGE as usize + 1), ..small.clone() };
        let refused = s.save_draft(&huge, Some(&old)).unwrap_err();
        assert!(refused.0.contains("too large for the play mailbox"), "{}", refused.0);
        assert_eq!(s.body(&old).unwrap(), "the old draft", "the old draft stays and opens");
        assert_eq!(s.folders().unwrap()[4].total, 1, "nothing new in Drafts");
        assert!(s.queue(&huge).is_err(), "the Outbox refuses it too");
        assert_eq!(s.envelopes(&FolderId("Outbox".into())).unwrap().len(), 0);
        let leftovers = FolderKind::FIVE.iter().flat_map(|k| std::fs::read_dir(root.join(k.name())).unwrap().flatten()).filter(|e| e.file_name().to_string_lossy().ends_with(".tmp")).count();
        assert_eq!(leftovers, 0, "no temporary file");
        // A read mark that would make a file too large is refused too (the file as it was).
        let path = s.path_of(&old).unwrap();
        let before = std::fs::read(&path).unwrap();
        let mut m = PlayStore::read(&path).unwrap();
        m.body = "y".repeat(MAX_MESSAGE as usize);
        assert!(PlayStore::write(&path, &m).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        // Within the limit: kept, and it opens.
        let header = s.message_of_draft(&Draft { body: String::new(), ..small.clone() }, true).to_text().len();
        let fits = Draft { body: "z".repeat(MAX_MESSAGE as usize - header - 64), ..small.clone() };
        let kept = s.save_draft(&fits, Some(&old)).unwrap();
        assert_eq!(s.body(&kept).unwrap().len(), fits.body.len());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_id_cannot_reach_outside_the_mailbox() {
        let mut s = PlayStore::open(scratch("ids"), now).unwrap();
        for bad in ["..\\x.mail", "Inbox/../../settings.txt", "Inbox/1.text", "Elsewhere/1.mail", "Inbox/a1.mail", "Inbox/"] {
            assert!(s.body(&MessageId(bad.into())).is_err(), "{bad}");
        }
    }
}
