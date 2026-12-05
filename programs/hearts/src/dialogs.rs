//! The game owns each dialog: the start dialog, Options, Quote, About, the score sheet and the
//! play-again question. Cancel leaves everything as it was.

use bevel_core::hearts::dialogs::{self, HeartsDialog, Kind};
use bevel_core::hearts::sheet::{self, ScoreSheet};
use bevel_core::kit::Form;
use bevel_winkit::kit::{self, Hosted};
use bevel_winkit::log::log;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

use super::{Game, on_screen};

struct DialogWindow(HeartsDialog);
struct SheetWindow(ScoreSheet, bool);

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
                    Kind::PlayAgain => kit::update::<Game>(|g| g.form.new_game()),
                    _ => {}
                }
            }
            dialogs::Part::Cancel | dialogs::Part::Close => {
                kit::close::<Self>();
                if kind == Kind::Welcome && part == dialogs::Part::Cancel {
                    kit::close::<Game>();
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
    fn activate(_part: sheet::Part) {
        let after_hand = kit::with::<Self, _>(|s| s.1).unwrap_or(false);
        kit::close::<Self>();
        if after_hand {
            if kit::with::<Game, _>(|g| g.form.game_over()) == Some(true) {
                open(Kind::PlayAgain, false);
            } else {
                kit::update::<Game>(|g| g.form.next_hand());
            }
        }
    }
}

pub(super) fn close() {
    kit::close::<DialogWindow>();
    kit::close::<SheetWindow>();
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

/// The score sheet: after a hand (`after_hand`: its OK deals the next) or from Score....
pub(super) fn score(after_hand: bool) {
    let Some((era, names, rows, over)) =
        kit::with::<Game, _>(|g| (g.form.era, g.form.names.clone(), g.form.history.clone(), g.form.game_over()))
    else {
        return;
    };
    present(SheetWindow(ScoreSheet::new(era, names, rows, over), after_hand), false, sheet::ORIGIN);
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
