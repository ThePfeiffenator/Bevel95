//! A message in its own window (`bevel_core::mail::read`): one at a time (PROVISIONAL: 98 opened one
//! per message). It shows the main window's selected message: Previous, Next and Delete act on the
//! main window's list, and the window follows what is selected there (`follow`).

use bevel_core::mail::compose::Answering;
use bevel_core::mail::menus::Command as MainCommand;
use bevel_core::mail::read::{Command, Part, READ_MIN, ReadWindow};
use bevel_core::mail::store::Envelope;
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::log;
use bevel_winkit::{look, menu};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, SW_MINIMIZE, SetWindowTextW, ShowWindow};

pub(crate) struct Read {
    pub form: ReadWindow,
}

impl Hosted for Read {
    type F = ReadWindow;

    fn form(&self) -> &ReadWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut ReadWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Minimize => {
                if let Some(hwnd) = kit::hwnd::<Read>() {
                    // SAFETY: our own window.
                    unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
                }
            }
            Part::Maximize => kit::toggle_maximize::<Read>(),
            Part::Close => kit::close::<Read>(),
            Part::Menu(first) => crate::menu_bar::<Read>(first),
            Part::Icon => menu::track_window::<Read>(Part::Icon, |f| f.era, false, false),
            Part::TitleMenu => menu::track_window::<Read>(Part::Icon, |f| f.era, true, false),
            Part::KeyMenu => menu::track_window::<Read>(Part::Icon, |f| f.era, false, true),
            Part::Ask(c) => run(c),
            _ => {}
        }
    }
    fn resized(&mut self, size: (i32, i32), maximized: bool) {
        self.form.set_size(size, maximized);
    }
    fn minimum_size(&self) -> (i32, i32) {
        READ_MIN
    }
    fn look_changed() {
        let (era, paints) = look::load();
        kit::with::<Read, _>(|p| p.form.set_era(era));
        kit::retheme_with::<Read>(paints, |w, h, old| crate::on_screen((old.left, old.top), w, h));
    }
}

impl crate::Bar for Read {
    fn count() -> usize {
        bevel_core::mail::read::TITLES.len()
    }
    fn bar_show(&mut self, title: Option<usize>) {
        self.form.show_menu(title);
    }
    fn bar_menu(&self, title: usize) -> bevel_core::paint::Menu {
        self.form.rows_menu(self.form.menu_rows(title))
    }
    fn bar_rect(&self, i: usize) -> Option<bevel_core::fb::Rect> {
        self.form.title_rect(i)
    }
    fn bar_keyboard(&mut self, keyboard: bool) {
        self.form.reached_by_keyboard(keyboard);
    }
    fn bar_back(&mut self, i: usize) {
        self.form.back_to_bar(i);
    }
    fn bar_chosen(title: usize, row: usize) {
        use bevel_core::mail::read;
        if let Some(c) = read::command(read::rows(title), row) {
            Self::activate(Part::Ask(c));
        }
    }
}

/// Opens message `e` (its text `body`) in its own window, over the main window.
pub(crate) fn open(e: Envelope, body: &str) {
    if kit::hwnd::<Read>().is_some() {
        kit::update::<Read>(|p| p.form.show(e.clone(), body));
        refresh_flags();
        show_title();
        return;
    }
    let (era, paints) = look::load();
    let form = ReadWindow::new(era, bevel_core::mail::read_icon(16), e, body);
    let kind = Kind::ResizableProgram {
        small: Some(bevel_core::mail::read_icon(16)),
        big: Some(bevel_core::mail::read_icon(32)),
    };
    let corner = kit::hwnd::<crate::Mail>().map(|h| {
        let mut r = RECT::default();
        // SAFETY: our own window and a local rectangle.
        unsafe { GetWindowRect(h, &mut r) };
        (r.left, r.top)
    });
    // At the main window's corner (98's at (0, 0) over the main window at (0, 0): PROVISIONAL).
    let place = move |w: i32, h: i32| {
        let at = corner.unwrap_or_else(|| {
            let work = look::main_screen().0;
            (work.left, work.top)
        });
        crate::on_screen(at, w, h)
    };
    if kit::open_as(kind, Read { form }, paints, place).is_none() {
        log("Outlook Express: a message's window could not be made");
        return;
    }
    refresh_flags();
}

fn show_title() {
    let (Some(hwnd), Some(title)) = (
        kit::hwnd::<Read>(),
        kit::with::<Read, _>(|p| bevel_winkit::util::wide(bevel_core::kit::Form::title(&p.form))),
    ) else {
        return;
    };
    // SAFETY: our own window and a NUL-terminated title.
    unsafe { SetWindowTextW(hwnd, title.as_ptr()) };
}

/// Previous and Next as the main window's list allows.
fn refresh_flags() {
    let flags = kit::with::<crate::Mail, _>(|m| {
        (m.form.enabled(MainCommand::PreviousMessage), m.form.enabled(MainCommand::NextMessage))
    });
    if let Some((p, n)) = flags {
        kit::update::<Read>(|r| {
            r.form.can_previous = p;
            r.form.can_next = n;
        });
    }
}

/// After the main window changed: the window shows the message selected there once its text is
/// here; with nothing selected any more (the last message deleted) it closes.
pub(crate) fn follow() {
    if kit::hwnd::<Read>().is_none() {
        return;
    }
    let Some(now) = kit::with::<crate::Mail, _>(|m| (m.form.answer_source(), m.form.selected_message().is_some()))
    else {
        kit::close::<Read>();
        return;
    };
    match now {
        (Some((e, body)), _) => {
            let changed = kit::with::<Read, _>(|r| r.form.id() != &e.id || r.form.envelope != e).unwrap_or(false);
            if changed {
                kit::update::<Read>(|r| r.form.show(e, &body));
                show_title();
            }
            refresh_flags();
        }
        (None, false) => kit::close::<Read>(),
        (None, true) => refresh_flags(),
    }
}

/// Carries out a command of the window for the Windows side.
fn run(c: Command) {
    let main = |mc: MainCommand| {
        // While "delete for good?" is open the main list stays as the question found it.
        if crate::asking() {
            return;
        }
        kit::update::<crate::Mail>(|m| {
            m.form.command(mc);
        });
        crate::flush();
    };
    match c {
        Command::Close => kit::close::<Read>(),
        Command::About => crate::message("About Outlook Express", crate::ABOUT),
        Command::Previous => main(MainCommand::PreviousMessage),
        Command::Next => main(MainCommand::NextMessage),
        Command::Delete => crate::delete_selected(),
        Command::Reply | Command::ReplyAll | Command::Forward => {
            let how = match c {
                Command::Reply => Answering::Reply,
                Command::ReplyAll => Answering::ReplyAll,
                _ => Answering::Forward,
            };
            if let Some((e, body)) = kit::with::<Read, _>(|r| (r.form.envelope.clone(), r.form.body.whole_text())) {
                crate::compose::answer(how, &e, &body);
            }
        }
        _ => {
            let mut copied = None;
            kit::update::<Read>(|r| {
                if r.form.command(c).contains(&bevel_core::kit::Effect::Copy) {
                    copied = bevel_core::kit::Form::take_copy(&mut r.form);
                }
            });
            if let (Some(text), Some(hwnd)) = (copied, kit::hwnd::<Read>()) {
                bevel_winkit::clipboard::set_text(hwnd, &text);
            }
        }
    }
}
