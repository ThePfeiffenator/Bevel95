//! XP's own pictures for the kinds of file, by the 2000 look's picture name (`file_kinds`'s tables):
//! the sizes the owner's XP has (`xp_icons::icon` makes the others). Written by
//! `private/probes/xp-folders/to-art-kinds.ps1`.

use crate::art::Look;

/// One size of a kind's picture: its size in pixels and its bytes.
pub type KindSize = (i32, &'static [u8]);

#[rustfmt::skip]
pub const KINDS: &[(&str, &[KindSize])] = &[
    ("explorer-100", &[(16, crate::art::bytes("xp4/kind/explorer-100-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/explorer-100-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/explorer-100-48", Look::WinXp))]),
    ("explorer-103", &[(16, crate::art::bytes("xp4/kind/explorer-103-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/explorer-103-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/explorer-103-48", Look::WinXp))]),
    ("iexplore-32528", &[(16, crate::art::bytes("xp4/kind/iexplore-32528-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/iexplore-32528-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/iexplore-32528-48", Look::WinXp))]),
    ("iexplore-32529", &[(16, crate::art::bytes("xp4/kind/iexplore-32529-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/iexplore-32529-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/iexplore-32529-48", Look::WinXp))]),
    ("iexplore-32540", &[(16, crate::art::bytes("xp4/kind/iexplore-32540-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/iexplore-32540-32", Look::WinXp))]),
    ("iexplore-32541", &[(16, crate::art::bytes("xp4/kind/iexplore-32541-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/iexplore-32541-32", Look::WinXp))]),
    ("iexplore-32554", &[(16, crate::art::bytes("xp4/kind/iexplore-32554-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/iexplore-32554-32", Look::WinXp))]),
    ("msimn-4", &[(16, crate::art::bytes("xp4/kind/msimn-4-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/msimn-4-32", Look::WinXp))]),
    ("msimn-5", &[(16, crate::art::bytes("xp4/kind/msimn-5-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/msimn-5-32", Look::WinXp))]),
    ("mspaint-2", &[(16, crate::art::bytes("xp4/kind/mspaint-2-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/mspaint-2-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/mspaint-2-48", Look::WinXp))]),
    ("mydocs-100", &[(16, crate::art::bytes("xp4/kind/mydocs-100-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/mydocs-100-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/mydocs-100-48", Look::WinXp))]),
    ("netshell-1", &[(16, crate::art::bytes("xp4/kind/netshell-1-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/netshell-1-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/netshell-1-48", Look::WinXp))]),
    ("netshell-121", &[(32, crate::art::bytes("xp4/kind/netshell-121-32", Look::WinXp))]),
    ("shell32-133", &[(16, crate::art::bytes("xp4/kind/shell32-133-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-133-32", Look::WinXp))]),
    ("shell32-151", &[(16, crate::art::bytes("xp4/kind/shell32-151-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-151-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-151-48", Look::WinXp))]),
    ("shell32-152", &[(16, crate::art::bytes("xp4/kind/shell32-152-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-152-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-152-48", Look::WinXp))]),
    ("shell32-153", &[(16, crate::art::bytes("xp4/kind/shell32-153-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-153-32", Look::WinXp))]),
    ("shell32-154", &[(16, crate::art::bytes("xp4/kind/shell32-154-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-154-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-154-48", Look::WinXp))]),
    ("shell32-155", &[(16, crate::art::bytes("xp4/kind/shell32-155-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-155-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-155-48", Look::WinXp))]),
    ("shell32-156", &[(16, crate::art::bytes("xp4/kind/shell32-156-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-156-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-156-48", Look::WinXp))]),
    ("shell32-157", &[(16, crate::art::bytes("xp4/kind/shell32-157-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-157-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-157-48", Look::WinXp))]),
    ("shell32-178", &[(16, crate::art::bytes("xp4/kind/shell32-178-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-178-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-178-48", Look::WinXp))]),
    ("shell32-2", &[(16, crate::art::bytes("xp4/kind/shell32-2-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-2-32", Look::WinXp))]),
    ("shell32-24", &[(16, crate::art::bytes("xp4/kind/shell32-24-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-24-32", Look::WinXp)), (48, crate::art::bytes("xp4/kind/shell32-24-48", Look::WinXp))]),
    ("shell32-3", &[(16, crate::art::bytes("xp4/kind/shell32-3-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-3-32", Look::WinXp))]),
    ("shell32-43", &[(16, crate::art::bytes("xp4/kind/shell32-43-16", Look::WinXp)), (32, crate::art::bytes("xp4/kind/shell32-43-32", Look::WinXp))]),
];