//! What must draw without Bevel95's shared art file (decisions.md, "The shared art file"): Setup's
//! windows before anything is installed (the one file started from a download folder) and the
//! look's own message box Setup shows, in the three classic looks at every color depth. Without
//! the file the XP style falls back to the 2000 look's classic frame (`bevel_winkit::look`), so
//! these are all Setup ever draws then. Each is drawn on a thread that acts as if the file were
//! not there (`art_file::without_file`): one picture of the file asked for fails the test.

use bevel_core::art_file::{available, without_file};
use bevel_core::fb::Framebuffer;
use bevel_core::kit::Form;
use bevel_core::setup::{Age, Finished, Setup, SetupKind, SetupWindow};
use bevel_core::text::{self, Fonts};
use bevel_core::theme::{self, Depth, Era};

#[test]
fn setup_and_its_messages_draw_without_the_art_file() {
    let mut drawn = 0;
    for era in [Era::Win95, Era::Win98, Era::Win2000] {
        for depth in [Depth::TrueColor, Depth::TwoFiftySix, Depth::Sixteen] {
            without_file(|| {
                assert!(!available(), "the pictures of the file are refused here");
                let theme = theme::theme_in(era, depth);
                let regular = text::stored(theme.font_face, theme.font_px, false).expect("the look's letters are in every program");
                let bold = text::stored(theme.font_face, theme.font_px, true).expect("and its bold");
                let fonts = Fonts { regular: &regular, bold: &bold };
                let pages = [
                    Setup::in_look(SetupKind::FirstRun, era),
                    {
                        let mut s = Setup::in_look(SetupKind::FirstRun, era);
                        s.ok();
                        s
                    },
                    Setup::in_look(SetupKind::OtherCopy { age: Age::Newer, can_run: false }, era),
                    Setup::in_look(SetupKind::OtherCopy { age: Age::Older, can_run: true }, era),
                    // The repair of an installed copy whose art file is missing (finding 8).
                    Setup::in_look(SetupKind::OtherCopy { age: Age::Same, can_run: false }, era),
                    Setup::in_look(SetupKind::Installed, era),
                    Setup::finished(Finished::Installed, era),
                    Setup::finished(Finished::Updated, era),
                ];
                for page in pages {
                    let mut w = SetupWindow::new(page, fonts.regular);
                    w.layout(&fonts);
                    let (width, height) = w.size();
                    let mut fb = Framebuffer::new(width, height, 0);
                    w.paint(&mut fb, theme, &fonts);
                    drawn += 1;
                }
                let mut message = bevel_core::disk_box::DiskBox::message(era, "Bevel95", "Bevel95 0.1.10 is already installed and running.", 800, &regular);
                message.layout(&fonts);
                let (width, height) = message.size();
                let mut fb = Framebuffer::new(width, height, 0);
                message.paint(&mut fb, theme, &fonts);
                drawn += 1;
            });
        }
    }
    assert_eq!(drawn, 3 * 3 * 9);
    assert!(available(), "outside, the file's pictures are there (a build for the tests)");
}

/// The check itself works: an XP window's frame, one of the file's pictures, is refused on such a
/// thread (so the test above would fail if Setup drew one).
#[test]
fn a_picture_of_the_file_is_refused_without_it() {
    let refused = std::panic::catch_unwind(|| without_file(|| bevel_core::luna_scroll::picture(bevel_core::luna::Part::ScrollArrow).width));
    assert!(refused.is_err());
    assert!(bevel_core::luna_scroll::picture(bevel_core::luna::Part::ScrollArrow).width > 0);
}
