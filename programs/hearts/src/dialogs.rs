//! The game owns each dialog: the start dialog, Options, Quote, About, the score sheet and the
//! play-again question. Cancel leaves everything as it was.

use bevel_core::hearts::dialogs::{self, HeartsDialog, Kind};
use bevel_core::hearts::sheet::{self, ScoreSheet};
use bevel_core::hearts::table::Owed;
use bevel_core::kit::Form;
use bevel_winkit::kit::{self, Hosted};
use bevel_winkit::log::log;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

use super::{Game, on_screen};

struct DialogWindow(HeartsDialog);
struct SheetWindow(ScoreSheet);

impl Hosted for DialogWindow {
    type F = HeartsDialog;
    fn form(&self) -> &HeartsDialog {
        &self.0
    }
    fn form_mut(&mut self) -> &mut HeartsDialog {
        &mut self.0
    }
    fn activate(part: dialogs::Part) {
        let Some((kind, fields, speed)) = kit::with::<Self, _>(|d| (d.0.kind.clone(), d.0.fields.clone(), d.0.speed))
        else {
            return;
        };
        match part {
            dialogs::Part::Ok => {
                kit::close::<Self>();
                match kind {
                    Kind::Welcome => kit::update::<Game>(|g| {
                        g.state.name = fields[0].clone();
                        g.form.names[0] = fields[0].clone();
                        g.save();
                    }),
                    Kind::Options => kit::update::<Game>(|g| {
                        for (i, name) in fields.iter().enumerate().take(3) {
                            if !name.is_empty() {
                                g.state.names[i] = name.clone();
                                g.form.names[i + 1] = name.clone();
                            }
                        }
                        g.state.speed = speed;
                        g.form.speed = speed;
                        g.save();
                    }),
                    Kind::PlayAgain => kit::update::<Game>(|g| g.form.play_again(true)),
                    _ => {}
                }
            }
            dialogs::Part::Cancel | dialogs::Part::Close => {
                kit::close::<Self>();
                if kind == Kind::Welcome && part == dialogs::Part::Cancel {
                    kit::close::<Game>();
                }
                if kind == Kind::PlayAgain {
                    kit::update::<Game>(|g| g.form.play_again(false));
                }
            }
            _ => {}
        }
    }
}

impl Hosted for SheetWindow {
    type F = ScoreSheet;
    fn form(&self) -> &ScoreSheet {
        &self.0
    }
    fn form_mut(&mut self) -> &mut ScoreSheet {
        &mut self.0
    }
    /// OK, the Close box and Esc all lead on as the original's OK did; what comes next follows
    /// from the game's state (`HeartsWindow::sheet_closed`), whichever sheet this is.
    fn activate(_part: sheet::Part) {
        kit::close::<Self>();
        kit::update::<Game>(|g| g.form.sheet_closed());
        show_owed();
    }
}

pub(super) fn close() {
    kit::close::<DialogWindow>();
    kit::close::<SheetWindow>();
}

/// Shows what the game owes the person after a hand (the score sheet, then the play-again
/// question) when it is not up: after the hand, and again on every tick of the game's clock, so
/// a sheet closed by a change of the bar's look comes back in the new look, and one owed while
/// Options or About is open comes once that is closed.
pub(super) fn show_owed() {
    let sheet_up = kit::hwnd::<SheetWindow>().is_some();
    let dialog_up = kit::hwnd::<DialogWindow>().is_some();
    match kit::with::<Game, _>(|g| g.form.to_show(sheet_up, dialog_up)).flatten() {
        Some(Owed::Sheet) => score(),
        Some(Owed::PlayAgain) => open(Kind::PlayAgain, false),
        _ => {}
    }
}

pub(super) fn open(kind: Kind, keyboard: bool) {
    let Some((era, name, speed, names)) =
        kit::with::<Game, _>(|g| (g.form.era, g.state.name.clone(), g.state.speed, g.state.names.clone()))
    else {
        return;
    };
    let form = match kind {
        Kind::Welcome => HeartsDialog::welcome(era, &name),
        Kind::Options => HeartsDialog::options(era, speed, &names),
        Kind::Quote => HeartsDialog::quote(era),
        Kind::PlayAgain => HeartsDialog::play_again(era),
        Kind::About { .. } => {
            let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
            // SAFETY: Windows receives a writable structure with the required length.
            let kib = (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullTotalPhys / 1024);
            HeartsDialog::about(era, kib)
        }
    };
    let at = dialogs::origin(&form.kind);
    present(DialogWindow(form), keyboard, at);
}

/// The score sheet, after a hand or from Score...; closing it leads on when the game owes it.
pub(super) fn score() {
    let Some((era, names, rows, over)) =
        kit::with::<Game, _>(|g| (g.form.era, g.form.names.clone(), g.form.history.clone(), g.form.game_over()))
    else {
        return;
    };
    present(SheetWindow(ScoreSheet::new(era, names, rows, over)), false, sheet::ORIGIN);
}

fn present<H: Hosted>(mut dialog: H, keyboard: bool, (dx, dy): (i32, i32)) {
    let (Some(owner), Some(look)) = (kit::hwnd::<Game>(), kit::look_of::<Game>()) else { return };
    if keyboard {
        dialog.form_mut().show_keys();
    }
    let mut bounds = RECT::default();
    // SAFETY: an owned HWND and an initialized writable rectangle.
    if unsafe { GetWindowRect(owner, &mut bounds) } == 0 {
        return;
    }
    let scale = look.scale;
    if kit::open_as(kit::Kind::Dialog { owner }, dialog, look, |w, h| {
        on_screen(bounds.left + scale.at(dx), bounds.top + scale.at(dy), w, h)
    })
    .is_none()
    {
        log("Hearts: could not show a dialog");
    }
}
