//! Hearts: The Microsoft Hearts Network of Windows 95 and 98 (Windows 2000 had no Hearts), played
//! against three computer players. It builds on pull request 21 by its contributor (mattisking):
//! the saved settings and the score sheet's form come from there; the rules, the computer
//! players, the table and its timing, the dialogs and the pictures were done again from the
//! Reference PCs (private/decisions.md, "Hearts").

pub mod ai;
pub mod art;
pub mod audio;
pub mod dialogs;
pub mod game;
pub mod help;
pub mod menu;
pub mod sheet;
pub mod state;
pub mod table;
