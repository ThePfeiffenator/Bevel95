//! Which notification icons show (GitHub issue 13; the owner, 2026-12-03: "hiding certain icons
//! if it were in a settings area rather than make the system tray menus less faithful").
//!
//! One remembered list for every look: per icon one of three choices, the look's own rule
//! (`Choice::Default`), always shown, or hidden. What each look then does with a choice is its
//! `Rule`: the 95, 98 and 2000 looks had no hiding at all, so by default every icon shows and a
//! hidden one is simply not drawn; Windows XP hid inactive icons behind its round arrow ("Hide
//! inactive icons", ticked by default); a fresh Windows 7 put every program's icon into the box its
//! arrow opens.
//!
//! An icon is known by what it is, never by where it is: its program's file and the icon's own id
//! (its GUID where the program gave one, else its number), not its place or its tooltip
//! (`Identity`). The list is kept in `FILE` in the data folder, written whole and never replaced
//! unread (the platform's `state_file`); it holds the names of the person's programs, so nothing
//! of it is ever logged.

/// The state file's name in Bevel95's data folder.
pub const FILE: &str = "notification-icons.txt";
/// Its first line (a file without it is not Bevel95's: kept as it is, never written).
pub const HEADER: &str = "Bevel95 notification icons 1";

/// Under the XP style, an icon counts as inactive once it has had no click and no change of its
/// picture or tooltip for this long (PROVISIONAL: XP's own time was not measured; Microsoft's
/// documentation only says "icons that you have not used recently").
pub const XP_INACTIVE_AFTER_MS: u64 = 60_000;
/// Under the XP style, the opened area closes again this long after the pointer last was over the
/// notification area (PROVISIONAL: not measured on the XP PC).
pub const XP_OPEN_FOR_MS: u64 = 5_000;

/// What the person chose for one icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    /// The look's own rule (XP's "Hide when inactive").
    #[default]
    Default,
    /// Always shown (XP's "Always show"; on 7's bar, not in the box).
    Show,
    /// Hidden (XP's "Always hide"; in 7's box; not drawn in the classic looks).
    Hide,
}

impl Choice {
    fn word(self) -> &'static str {
        match self {
            Choice::Default => "default",
            Choice::Show => "show",
            Choice::Hide => "hide",
        }
    }
}

/// An icon's own id within its program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconId {
    /// The GUID the program gave it (NIF_GUID), as Windows keeps it (little-endian fields).
    Guid([u8; 16]),
    /// Its number (the uID of Shell_NotifyIcon) when it has no GUID.
    Number(u32),
}

/// What an icon is: its program's file and its own id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// The program's full path as Windows gives it (compared without regard to case).
    pub program: String,
    pub id: IconId,
}

impl Identity {
    /// The identity of an icon of `program` with `guid` (all zeros: none) and `number`.
    pub fn new(program: &str, guid: [u8; 16], number: u32) -> Identity {
        let id = if guid == [0; 16] { IconId::Number(number) } else { IconId::Guid(guid) };
        Identity { program: program.trim().to_string(), id }
    }

    /// The same icon (the path's case does not count, as on Windows' disks).
    pub fn same(&self, other: &Identity) -> bool {
        self.id == other.id && self.program.to_lowercase() == other.program.to_lowercase()
    }
}

/// One remembered choice, with the program's name as it was last seen (for the list of icons whose
/// program is not running now).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub who: Identity,
    pub choice: Choice,
    pub name: String,
}

/// The remembered list. Only `Show` and `Hide` are kept: `Default` is no line at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub entries: Vec<Entry>,
}

/// A GUID in its usual written form (as `tray::guid_text`).
pub fn guid_text(g: &[u8; 16]) -> String {
    let d1 = u32::from_le_bytes([g[0], g[1], g[2], g[3]]);
    let d2 = u16::from_le_bytes([g[4], g[5]]);
    let d3 = u16::from_le_bytes([g[6], g[7]]);
    format!(
        "{d1:08x}-{d2:04x}-{d3:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        g[8], g[9], g[10], g[11], g[12], g[13], g[14], g[15]
    )
}

/// `guid_text` read back.
pub fn parse_guid(text: &str) -> Option<[u8; 16]> {
    let hex: String = text.chars().filter(|&c| c != '-').collect();
    if hex.len() != 32 || text.len() != 36 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok();
    let raw: Vec<u8> = (0..16).map(byte).collect::<Option<_>>()?;
    let mut g = [0u8; 16];
    // The first three fields are written as numbers, kept little-endian.
    g[..4].copy_from_slice(&[raw[3], raw[2], raw[1], raw[0]]);
    g[4..6].copy_from_slice(&[raw[5], raw[4]]);
    g[6..8].copy_from_slice(&[raw[7], raw[6]]);
    g[8..].copy_from_slice(&raw[8..]);
    Some(g)
}

fn clean(text: &str) -> String {
    text.chars().map(|c| if c == '\t' || c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}

impl Choices {
    /// Reads the file's text. `None`: a text that is not Bevel95's list (no header): it is kept as
    /// it is and never written over. An empty text is an empty list. Lines it does not know are
    /// skipped.
    pub fn parse(text: &str) -> Option<Choices> {
        let mut lines = text.lines();
        match lines.next().map(str::trim) {
            None | Some("") if text.trim().is_empty() => return Some(Choices::default()),
            Some(HEADER) => {}
            _ => return None,
        }
        let mut entries: Vec<Entry> = Vec::new();
        for line in lines {
            let mut f = line.split('\t');
            let (Some(word), Some(id), Some(program)) = (f.next(), f.next(), f.next()) else { continue };
            let name = f.next().unwrap_or("").to_string();
            let choice = match word {
                "show" => Choice::Show,
                "hide" => Choice::Hide,
                _ => continue,
            };
            let id = if let Some(g) = id.strip_prefix("guid:") {
                match parse_guid(g) {
                    Some(g) => IconId::Guid(g),
                    None => continue,
                }
            } else if let Some(n) = id.strip_prefix("id:") {
                match n.parse() {
                    Ok(n) => IconId::Number(n),
                    Err(_) => continue,
                }
            } else {
                continue;
            };
            if program.trim().is_empty() {
                continue;
            }
            let who = Identity { program: program.to_string(), id };
            entries.retain(|e| !e.who.same(&who));
            entries.push(Entry { who, choice, name });
        }
        Some(Choices { entries })
    }

    /// The file's text.
    pub fn text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        for e in self.entries.iter().filter(|e| e.choice != Choice::Default) {
            let id = match e.who.id {
                IconId::Guid(g) => format!("guid:{}", guid_text(&g)),
                IconId::Number(n) => format!("id:{n}"),
            };
            out.push_str(&format!("{}\t{id}\t{}\t{}\n", e.choice.word(), clean(&e.who.program), clean(&e.name)));
        }
        out
    }

    /// The choice for an icon (`Default` when the list does not name it).
    pub fn choice(&self, who: &Identity) -> Choice {
        self.entries.iter().find(|e| e.who.same(who)).map_or(Choice::Default, |e| e.choice)
    }

    /// Sets an icon's choice (`Default` takes its line away); `name` is its program's name now.
    pub fn set(&mut self, who: &Identity, name: &str, choice: Choice) {
        self.entries.retain(|e| !e.who.same(who));
        if choice != Choice::Default {
            self.entries.push(Entry { who: who.clone(), choice, name: name.to_string() });
        }
    }

    /// XP's Restore Defaults: every icon back to the look's own rule.
    pub fn restore_defaults(&mut self) {
        self.entries.clear();
    }

    /// The remembered icons that are not among `present` (their program is not running now).
    pub fn past<'a>(&'a self, present: &'a [Identity]) -> impl Iterator<Item = &'a Entry> + 'a {
        self.entries.iter().filter(move |e| !present.iter().any(|p| p.same(&e.who)))
    }
}

/// What a look does with a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Windows 95, 98 and 2000: no hiding; a hidden icon is not drawn and takes no room.
    Classic,
    /// Windows XP: behind the round arrow; by default hidden while inactive when Taskbar
    /// Properties' "Hide inactive icons" is ticked.
    Xp { hide_inactive: bool },
    /// Windows 7: in the box the arrow opens; by default every program's icon is there.
    Seven,
}

impl Rule {
    /// Whether an icon with `choice` is hidden (not on the bar), `inactive` saying whether it has
    /// been inactive for long enough (XP's rule only).
    pub fn hides(self, choice: Choice, inactive: bool) -> bool {
        match (choice, self) {
            (Choice::Show, _) => false,
            (Choice::Hide, _) => true,
            (Choice::Default, Rule::Classic) => false,
            (Choice::Default, Rule::Xp { hide_inactive }) => hide_inactive && inactive,
            (Choice::Default, Rule::Seven) => true,
        }
    }

    /// A tick box "show" in Bevel95's own list (the classic looks and 7): ticked while the icon
    /// shows when it is active.
    pub fn ticked(self, choice: Choice) -> bool {
        !self.hides(choice, false)
    }

    /// The choice a tick box sets: the look's own rule where that gives what the box says, else
    /// the explicit choice (so a classic list ticked back leaves no line, and 7's unticked one
    /// neither).
    pub fn choice_for(self, ticked: bool) -> Choice {
        if self.ticked(Choice::Default) == ticked {
            Choice::Default
        } else if ticked {
            Choice::Show
        } else {
            Choice::Hide
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUID: [u8; 16] = [0x73, 0xae, 0x20, 0x78, 0xe3, 0x23, 0x29, 0x42, 0x82, 0xc1, 0xe4, 0x1c, 0xb6, 0x7d, 0x5b, 0x9c];

    #[test]
    fn the_three_choices_under_each_looks_rule() {
        let xp = Rule::Xp { hide_inactive: true };
        let xp_off = Rule::Xp { hide_inactive: false };
        for inactive in [false, true] {
            for rule in [Rule::Classic, xp, xp_off, Rule::Seven] {
                assert!(!rule.hides(Choice::Show, inactive), "{rule:?}: shown is shown");
                assert!(rule.hides(Choice::Hide, inactive), "{rule:?}: hidden is hidden");
            }
            assert!(!Rule::Classic.hides(Choice::Default, inactive), "95, 98, 2000: every icon shows");
            assert!(Rule::Seven.hides(Choice::Default, inactive), "7: every program's icon in the box");
            assert!(!xp_off.hides(Choice::Default, inactive), "XP without Hide inactive icons: shown");
        }
        assert!(!xp.hides(Choice::Default, false) && xp.hides(Choice::Default, true), "XP: hidden while inactive");
    }

    #[test]
    fn a_tick_box_sets_the_looks_rule_where_it_agrees() {
        assert_eq!(Rule::Classic.choice_for(true), Choice::Default);
        assert_eq!(Rule::Classic.choice_for(false), Choice::Hide);
        assert_eq!(Rule::Seven.choice_for(true), Choice::Show);
        assert_eq!(Rule::Seven.choice_for(false), Choice::Default);
        assert!(Rule::Classic.ticked(Choice::Show) && !Rule::Seven.ticked(Choice::Default));
    }

    #[test]
    fn an_icon_is_known_by_its_program_and_id_not_its_place_or_tooltip() {
        let mut c = Choices::default();
        let a = Identity::new(r"C:\Programs\Chat\chat.exe", [0; 16], 1);
        c.set(&a, "Chat", Choice::Hide);
        // The program restarted: a new window, the same file and number (the path's case aside).
        assert_eq!(c.choice(&Identity::new(r"c:\programs\chat\CHAT.EXE", [0; 16], 1)), Choice::Hide);
        // Its second icon is another one.
        assert_eq!(c.choice(&Identity::new(r"C:\Programs\Chat\chat.exe", [0; 16], 2)), Choice::Default);
        // Another program's icon 1 is another one.
        assert_eq!(c.choice(&Identity::new(r"C:\Programs\Mail\mail.exe", [0; 16], 1)), Choice::Default);
        // An icon with a GUID is known by it, whatever number it has this time.
        let g = Identity::new(r"C:\Windows\explorer.exe", GUID, 100);
        c.set(&g, "Windows Explorer", Choice::Show);
        assert_eq!(c.choice(&Identity::new(r"C:\Windows\explorer.exe", GUID, 7)), Choice::Show);
        assert_eq!(c.choice(&Identity::new(r"C:\Windows\explorer.exe", [0; 16], 100)), Choice::Default);
        // Back to the rule: the line goes.
        c.set(&a, "Chat", Choice::Default);
        assert_eq!(c.entries.len(), 1);
    }

    #[test]
    fn the_file_is_read_back() {
        let mut c = Choices::default();
        c.set(&Identity::new(r"C:\A\a.exe", [0; 16], 3), "A\tprogram", Choice::Hide);
        c.set(&Identity::new(r"C:\B\b.exe", GUID, 0), "B", Choice::Show);
        let text = c.text();
        assert!(text.starts_with(HEADER) && text.contains("guid:7820ae73-23e3-4229-82c1-e41cb67d5b9c"));
        let back = Choices::parse(&text).unwrap();
        assert_eq!(back.choice(&Identity::new(r"C:\A\a.exe", [0; 16], 3)), Choice::Hide);
        assert_eq!(back.choice(&Identity::new(r"C:\B\b.exe", GUID, 9)), Choice::Show);
        assert_eq!(back.entries[0].name, "A program", "a tab in a name becomes a space");
        assert_eq!(Choices::parse("").unwrap(), Choices::default());
        assert_eq!(Choices::parse(&format!("{HEADER}\r\nhide\tid:x\tC:\\a.exe\tA\r\nodd line\r\n")).unwrap(), Choices::default());
    }

    #[test]
    fn a_text_that_is_not_the_list_is_not_taken_for_one() {
        assert_eq!(Choices::parse("hide\tid:1\tC:\\a.exe\tA\n"), None);
        assert_eq!(Choices::parse("something else\n"), None);
    }

    #[test]
    fn guids_are_written_as_windows_writes_them() {
        assert_eq!(guid_text(&GUID), "7820ae73-23e3-4229-82c1-e41cb67d5b9c");
        assert_eq!(parse_guid(&guid_text(&GUID)), Some(GUID));
        assert_eq!(parse_guid("7820ae73-23e3-4229-82c1-e41cb67d5b9"), None);
    }

    #[test]
    fn icons_whose_program_is_not_running_are_listed_from_the_file() {
        let mut c = Choices::default();
        let (a, b) = (Identity::new(r"C:\a.exe", [0; 16], 1), Identity::new(r"C:\b.exe", [0; 16], 1));
        c.set(&a, "A", Choice::Hide);
        c.set(&b, "B", Choice::Hide);
        let present = [a];
        assert_eq!(c.past(&present).map(|e| e.name.as_str()).collect::<Vec<_>>(), ["B"]);
    }
}
