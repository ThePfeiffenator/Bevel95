//! Windows XP's own icons for the XP folder window's file area (XP folder windows, step 3): the
//! places, folders, drives and the kinds of file the survey proved (`private/probes/xp-folders/notes.md`,
//! section 11), each from the owner's XP file at its native sizes (16, 32, 48; My Computer, My
//! Documents and Control Panel also 24). A size that is not native is the next larger shrunk by
//! area (`xp4::resample`, the Start menu's rule).

use crate::art::Look;
use crate::fb::Icon;

/// What an XP icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum XpIcon {
    Folder,
    MyComputer,
    MyDocuments,
    ControlPanel,
    MyNetworkPlaces,
    RecycleEmpty,
    RecycleFull,
    DriveFloppy,
    DriveFixed,
    DriveCd,
    /// A text file (shell32 152).
    Text,
    /// A file of no known kind (shell32 1).
    Unknown,
    /// A program (user32 100).
    Program,
    /// Windows Explorer (explorer.exe's icon 101).
    WindowsExplorer,
    /// The open folder (shell32 5): a selected folder in the Folders tree.
    FolderOpen,
    /// The Desktop (shell32 35).
    Desktop,
}

macro_rules! sizes {
    ($($size:literal => $key:literal),* $(,)?) => {
        &[$(($size, const { crate::art::bytes($key, Look::WinXp) })),*]
    };
}

const FOLDER: &[(i32, &[u8])] = sizes![16 => "xp4/icon/folder-16", 32 => "xp4/icon/folder-32", 48 => "xp4/icon/folder-48"];
const MY_COMPUTER: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/my-computer-16", 24 => "xp4/icon/my-computer-24", 32 => "xp4/icon/my-computer-32", 48 => "xp4/icon/my-computer-48"];
const MY_DOCUMENTS: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/my-documents-16", 24 => "xp4/icon/my-documents-24", 32 => "xp4/icon/my-documents-32", 48 => "xp4/icon/my-documents-48"];
const CONTROL_PANEL: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/control-panel-16", 24 => "xp4/icon/control-panel-24", 32 => "xp4/icon/control-panel-32", 48 => "xp4/icon/control-panel-48"];
const NETWORK: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/my-network-places-16", 32 => "xp4/icon/my-network-places-32", 48 => "xp4/icon/my-network-places-48"];
const BIN_EMPTY: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/recycle-bin-empty-16", 32 => "xp4/icon/recycle-bin-empty-32", 48 => "xp4/icon/recycle-bin-empty-48"];
const BIN_FULL: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/recycle-bin-full-16", 32 => "xp4/icon/recycle-bin-full-32", 48 => "xp4/icon/recycle-bin-full-48"];
const FLOPPY: &[(i32, &[u8])] = sizes![16 => "xp4/icon/drive-floppy-16", 32 => "xp4/icon/drive-floppy-32", 48 => "xp4/icon/drive-floppy-48"];
const FIXED: &[(i32, &[u8])] = sizes![16 => "xp4/icon/drive-fixed-16", 32 => "xp4/icon/drive-fixed-32", 48 => "xp4/icon/drive-fixed-48"];
const CD: &[(i32, &[u8])] = sizes![16 => "xp4/icon/drive-cd-16", 32 => "xp4/icon/drive-cd-32", 48 => "xp4/icon/drive-cd-48"];
const TEXT: &[(i32, &[u8])] = sizes![16 => "xp4/icon/file-text-16", 32 => "xp4/icon/file-text-32", 48 => "xp4/icon/file-text-48"];
const UNKNOWN: &[(i32, &[u8])] = sizes![16 => "xp4/icon/file-unknown-16", 32 => "xp4/icon/file-unknown-32", 48 => "xp4/icon/file-unknown-48"];
const PROGRAM: &[(i32, &[u8])] = sizes![16 => "xp4/icon/file-program-16", 32 => "xp4/icon/file-program-32", 48 => "xp4/icon/file-program-48"];
const EXPLORER: &[(i32, &[u8])] =
    sizes![16 => "xp4/icon/windows-explorer-16", 32 => "xp4/icon/windows-explorer-32", 48 => "xp4/icon/windows-explorer-48"];
const FOLDER_OPEN: &[(i32, &[u8])] = sizes![16 => "xp4/icon/folder-open-16", 32 => "xp4/icon/folder-open-32", 48 => "xp4/icon/folder-open-48"];
const DESKTOP: &[(i32, &[u8])] = sizes![16 => "xp4/icon/task-desktop-16", 32 => "xp4/icon/desktop-32", 48 => "xp4/icon/desktop-48"];

/// `what` at `n` square: a native size as it is, else the next larger shrunk by area (above 48
/// the 48 enlarged smoothly).
pub fn icon(what: XpIcon, n: i32) -> Icon {
    let all = match what {
        XpIcon::Folder => FOLDER,
        XpIcon::MyComputer => MY_COMPUTER,
        XpIcon::MyDocuments => MY_DOCUMENTS,
        XpIcon::ControlPanel => CONTROL_PANEL,
        XpIcon::MyNetworkPlaces => NETWORK,
        XpIcon::RecycleEmpty => BIN_EMPTY,
        XpIcon::RecycleFull => BIN_FULL,
        XpIcon::DriveFloppy => FLOPPY,
        XpIcon::DriveFixed => FIXED,
        XpIcon::DriveCd => CD,
        XpIcon::Text => TEXT,
        XpIcon::Unknown => UNKNOWN,
        XpIcon::Program => PROGRAM,
        XpIcon::WindowsExplorer => EXPLORER,
        XpIcon::FolderOpen => FOLDER_OPEN,
        XpIcon::Desktop => DESKTOP,
    };
    let (size, bytes) = all.iter().copied().find(|&(s, _)| s >= n).unwrap_or(all[all.len() - 1]);
    let native = crate::luna::icon_of(bytes, size);
    if size == n { native } else { crate::xp4::resample(&native, n, n) }
}

/// XP's icon for a file of `name` the look drew by its kind, where the survey has XP's own: a text
/// file and a program; `None` for every other kind (PROVISIONAL: it keeps the 2000 look's picture).
pub fn for_file(name: &str, program: bool) -> Option<XpIcon> {
    if program {
        return Some(XpIcon::Program);
    }
    let ending = crate::file_kinds::ending(name)?;
    matches!(ending.as_str(), "txt").then_some(XpIcon::Text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_its_native_sizes() {
        for what in [XpIcon::Folder, XpIcon::DriveFixed, XpIcon::Text, XpIcon::Unknown, XpIcon::Program, XpIcon::MyComputer, XpIcon::WindowsExplorer, XpIcon::MyDocuments, XpIcon::FolderOpen, XpIcon::Desktop] {
            for n in [16, 32, 48] {
                let i = icon(what, n);
                assert_eq!((i.width, i.height), (n, n), "{what:?} {n}");
                assert!(i.pixels.iter().any(|p| p >> 24 != 0), "{what:?} {n} is not empty");
            }
        }
        assert_eq!(icon(XpIcon::Folder, 24).width, 24, "shrunk from 32");
        assert_eq!(for_file("Notes.TXT", false), Some(XpIcon::Text));
        assert_eq!(for_file("a.ini", false), None);
    }
}
