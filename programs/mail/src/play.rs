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
            let path = store.root.join(FolderKind::Inbox.name()).join(format!("1{EXT}"));
            state_file::write_whole(&path, welcome(now()).to_text().as_bytes()).map_err(|e| plain(&e))?;
        }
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

    fn read(path: &Path) -> Result<StoredMessage, StoreError> {
        let text = std::fs::read_to_string(path).map_err(|e| plain(&e))?;
        StoredMessage::parse(&text).ok_or_else(|| StoreError::new("The message's file is not one the play mailbox can read."))
    }

    fn write(path: &Path, m: &StoredMessage) -> Result<(), StoreError> {
        state_file::write_whole(path, m.to_text().as_bytes()).map_err(|e| plain(&e))
    }

    /// A free name in `dir`: one more than the highest.
    fn next_name(dir: &Path) -> Result<String, StoreError> {
        let top = Self::files(dir)?.iter().filter_map(|n| n.strip_suffix(EXT)?.parse::<u64>().ok()).max().unwrap_or(0);
        Ok(format!("{}{EXT}", top + 1))
    }

    fn add(&mut self, kind: FolderKind, m: &StoredMessage) -> Result<MessageId, StoreError> {
        let dir = self.root.join(kind.name());
        let name = Self::next_name(&dir)?;
        Self::write(&dir.join(&name), m)?;
        Ok(MessageId(format!("{}/{name}", kind.name())))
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
                let names = Self::files(&dir)?;
                let unread = names.iter().filter(|n| Self::read(&dir.join(n)).is_ok_and(|m| !m.flags.read)).count();
                Ok(FolderInfo { id: FolderId(k.name().into()), name: k.name().into(), kind: k, total: names.len(), unread })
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
        let name = Self::next_name(&dir)?;
        // A rename never replaces: a name taken meanwhile fails and is said.
        let target = dir.join(&name);
        if target.exists() {
            return Err(StoreError::new("The message could not be moved just now; try again."));
        }
        std::fs::rename(&from, &target).map_err(|e| plain(&e))?;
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

    #[test]
    fn an_id_cannot_reach_outside_the_mailbox() {
        let mut s = PlayStore::open(scratch("ids"), now).unwrap();
        for bad in ["..\\x.mail", "Inbox/../../settings.txt", "Inbox/1.text", "Elsewhere/1.mail", "Inbox/a1.mail", "Inbox/"] {
            assert!(s.body(&MessageId(bad.into())).is_err(), "{bad}");
        }
    }
}
