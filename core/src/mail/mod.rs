//! Outlook Express (2026-12-01; the owner: "outlook (basics only; i have an idea about how to power the
//! mail stuff)"): the look of Windows 98's Outlook Express 4.72, measured on the owner's Reference PC
//! (`private/probes/outlook-express/notes.md`), over a mailbox reached only through the `Store` trait
//! (`store`). **No mail is sent or fetched**: the first store is a local play mailbox (the Windows side,
//! `programs/mail`); a real one can replace it later without changing these windows (decisions.md,
//! "Outlook Express (the look, over a play mailbox)").

pub mod compose;
pub mod menus;
pub mod read;
pub mod settings;
pub mod store;
pub mod window;

pub use window::{MailWindow, Part};

/// The program's pictures (MSIMN.EXE group 2's 8-bit images), R G B A, 16x16 then 32x32.
const PROGRAM: &[u8] = crate::art::bytes("mail/program", crate::art::ANY);

const PROGRAM_4BIT: &[u8] = crate::art::bytes("mail/program-4bit", crate::art::ANY);

/// The window's picture at 16 or 32 (the caption and the taskbar: the 8-bit images, as 98's caption).
pub fn icon(size: i32) -> crate::fb::Icon {
    icon_from(PROGRAM, size)
}

const COMPOSE_ICON: &[u8] = crate::art::bytes("mail/compose-icon", crate::art::ANY);
const READ_ICON: &[u8] = crate::art::bytes("mail/read-icon", crate::art::ANY);

/// The New Message window's picture at 16 or 32.
pub fn compose_icon(size: i32) -> crate::fb::Icon {
    icon_from(COMPOSE_ICON, size)
}

/// A message's own window's picture at 16 or 32.
pub fn read_icon(size: i32) -> crate::fb::Icon {
    icon_from(READ_ICON, size)
}

/// The program's file, its Start menu entry and Quick Search (the 4-bit images).
pub fn file_icon(size: i32) -> crate::fb::Icon {
    icon_from(PROGRAM_4BIT, size)
}

fn icon_from(data: &[u8], size: i32) -> crate::fb::Icon {
    const SMALL: usize = 16 * 16 * 4;
    let (width, rgba) = if size == 32 { (32, &data[SMALL..]) } else { (16, &data[..SMALL]) };
    let pixels = rgba.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    crate::fb::Icon { width, height: width, pixels }
}

/// Outlook Express 4's pictures (kept in bevel-art, `art/src/mail.rs`); this module only draws them.
pub mod art {
    use super::store::FolderKind;
    use crate::fb::Framebuffer;

    const TOOLS_COLD: &[u8; 154 * 20 * 3] = crate::art::exactly("mail/toolbar-cold", crate::art::ANY);
    const TOOLS_HOT: &[u8; 154 * 20 * 3] = crate::art::exactly("mail/toolbar-hot", crate::art::ANY);
    const FOLDERS: &[u8; 96 * 16 * 3] = crate::art::exactly("mail/folders", crate::art::ANY);
    const STATES: &[u8; 256 * 16 * 3] = crate::art::exactly("mail/states", crate::art::ANY);
    const LOGO: &[u8; 38 * 38 * 3] = crate::art::exactly("mail/logo", crate::art::ANY);
    const KEY: u32 = 0xFF00FF;

    fn at(rgb: &[u8], width: i32, x: i32, y: i32) -> u32 {
        let i = ((y * width + x) * 3) as usize;
        u32::from_be_bytes([0, rgb[i], rgb[i + 1], rgb[i + 2]])
    }

    /// Draws (sx, w x h) of a strip at (x, y), FF00FF see-through.
    fn draw(fb: &mut Framebuffer, rgb: &[u8], width: i32, (sx, w, h): (i32, i32, i32), x: i32, y: i32) {
        for dy in 0..h {
            for dx in 0..w {
                let c = at(rgb, width, sx + dx, dy);
                if c != KEY {
                    fb.set(x + dx, y + dy, 0xFF00_0000 | c);
                }
            }
        }
    }

    /// How a toolbar picture shows.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Look {
        /// Grey, at rest (IE 4's).
        Cold,
        /// In color, under the pointer.
        Hot,
        /// Disabled: the grey picture's dark pixels etched, a white copy a pixel down and right
        /// under a grey one (Windows' disabled toolbar picture).
        Grey,
    }

    /// Toolbar picture `i` (Compose Message, Reply to Author, Reply to All, Forward Message, Send and
    /// Receive, Delete, Address Book), 22 x 20, at (x, y).
    pub fn tool(fb: &mut Framebuffer, i: usize, x: i32, y: i32, look: Look) {
        let sx = 22 * i as i32;
        match look {
            Look::Cold => draw(fb, TOOLS_COLD, 154, (sx, 22, 20), x, y),
            Look::Hot => draw(fb, TOOLS_HOT, 154, (sx, 22, 20), x, y),
            Look::Grey => {
                let ink = |c: u32| c != KEY && c != 0xC0C0C0 && c != 0xFFFFFF;
                for (dx0, color) in [(1, 0xFFFF_FFFF), (0, 0xFF80_8080)] {
                    for dy in 0..20 {
                        for dx in 0..22 {
                            if ink(at(TOOLS_COLD, 154, sx + dx, dy)) {
                                fb.set(x + dx + dx0, y + dy + dx0, color);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The logo at rest, 38 x 38, at (x, y).
    pub fn logo(fb: &mut Framebuffer, x: i32, y: i32) {
        for dy in 0..38 {
            for dx in 0..38 {
                fb.set(x + dx, y + dy, 0xFF00_0000 | at(LOGO, 38, dx, dy));
            }
        }
    }

    /// A folder's picture (16 x 16) at (x, y); `root`: Outlook Express itself.
    pub fn folder(fb: &mut Framebuffer, kind: FolderKind, root: bool, x: i32, y: i32) {
        let i = if root {
            0
        } else {
            match kind {
                FolderKind::Inbox | FolderKind::Other => 1,
                FolderKind::Outbox => 2,
                FolderKind::Sent => 3,
                FolderKind::Deleted => 4,
                FolderKind::Drafts => 5,
            }
        };
        draw(fb, FOLDERS, 96, (16 * i, 16, 16), x, y);
    }

    /// The message list's state picture `i` (16 x 16) at (x, y): 2/3 the sort triangles, 4 the header's
    /// "!", 5 its paperclip, 6/7 low and high priority, 8 an attachment, 9 unread, 10 read.
    pub fn state(fb: &mut Framebuffer, i: usize, x: i32, y: i32) {
        draw(fb, STATES, 256, (16 * i as i32, 16, 16), x, y);
    }

    const SMALL: &[u8; 20 * 16 * 16 * 3] = crate::art::exactly("mail/small-tools", crate::art::ANY);
    const CARD: &[u8; 16 * 16 * 3] = crate::art::exactly("mail/card", crate::art::ANY);
    const HEADER_LOGO: &[u8; 32 * 32 * 3] = crate::art::exactly("mail/header-logo", crate::art::ANY);

    /// The New Message and read windows' small toolbar picture `i` (16 x 16) at (x, y), in color or,
    /// `grey`, disabled (Windows' etched picture: the picture's ink, all but the face and white, a
    /// white copy a pixel down and right under a grey one). The pictures: 0 Send, 1 Undo, 2 Cut, 3 Copy,
    /// 4 Paste, 5 Check Names, 6 Select Recipients, 7 Insert File, 8 Insert Signature, 9 Digitally Sign,
    /// 10 Encrypt, 11 Save, 12 Print, 13 Delete, 14 Reply to Author, 15 Reply to All, 16 Forward, 17
    /// Previous, 18 Next, 19 Address Book.
    pub fn small_tool(fb: &mut Framebuffer, i: usize, x: i32, y: i32, grey: bool) {
        let sx = 16 * i as i32;
        if !grey {
            draw(fb, SMALL, 20 * 16, (sx, 16, 16), x, y);
            return;
        }
        let ink = |c: u32| c != KEY && c != 0xC0C0C0 && c != 0xFFFFFF;
        for (d, color) in [(1, 0xFFFF_FFFF), (0, 0xFF80_8080)] {
            for dy in 0..16 {
                for dx in 0..16 {
                    if ink(at(SMALL, 20 * 16, sx + dx, dy)) {
                        fb.set(x + dx + d, y + dy + d, color);
                    }
                }
            }
        }
    }

    /// The address card before To, Cc and Bcc (16 x 16) at (x, y).
    pub fn card(fb: &mut Framebuffer, x: i32, y: i32) {
        draw(fb, CARD, 16, (0, 16, 16), x, y);
    }

    /// The header's "e" (32 x 32) at (x, y).
    pub fn header_logo(fb: &mut Framebuffer, x: i32, y: i32) {
        draw(fb, HEADER_LOGO, 32, (0, 32, 32), x, y);
    }
}
