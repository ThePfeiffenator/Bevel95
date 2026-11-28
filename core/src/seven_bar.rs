//! Windows 7 Basic's taskbar in the bar (brief 114): the bar's own data (`paint::Bar`) put into
//! `seven`'s slots and painted by `seven::paint`, laid out into the same `BarLayout` the classic
//! bar fills, so the bar's clicks, menus and tooltips work as before.
//!
//! The slots, as Windows 7 shipped (large icons, always combined, no labels): first the pinned
//! programs (Quick Launch's shortcuts, in their order), a running one framed in its own place;
//! then every running program that is not pinned, in the order of its first window. A program
//! whose window is in front gets the lighter frame; a flashing one the lighter frame in the half
//! of its flashing that shows (the platform alternates at the classic rate: PROVISIONAL).
//!
//! When room is short, as Windows 7 does it (brief 116, measured on the owner's own PC): the slots
//! narrow, sharing the room to the notification area, down to 48 wide; past that the bar pages
//! with Windows' own small up and down arrows, every slot in its order on some page (so nothing is
//! hidden for another: the review of brief 114, finding 1).

use crate::fb::{Framebuffer, Icon, Rect};
use crate::layout::BarLayout;
use crate::paint::{Bar, LiveIcon, PointerPart, TaskState};
use crate::seven::{self, Orb, Press, SevenBar, Slot, SlotKind};
use crate::text::Fonts;

/// What a slot is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotOf {
    /// Pinned program `k` (an index into `Bar::pinned`), with its running task if it runs.
    Pinned(usize, Option<usize>),
    /// A running program that is not pinned (an index into `Bar::tasks`).
    Task(usize),
}

/// The slots in order (`SlotOf`): the pinned programs, then the running ones not pinned. A task
/// claimed by two pinned shortcuts stands in the first one's place only.
pub fn slots(bar: &Bar) -> Vec<SlotOf> {
    let mut claimed = vec![false; bar.tasks.len()];
    let mut out = Vec::with_capacity(bar.pinned.len() + bar.tasks.len());
    for (k, p) in bar.pinned.iter().enumerate() {
        let task = p.task.filter(|&t| t < bar.tasks.len() && !claimed[t]);
        if let Some(t) = task {
            claimed[t] = true;
        }
        out.push(SlotOf::Pinned(k, task));
    }
    out.extend((0..bar.tasks.len()).filter(|&t| !claimed[t]).map(SlotOf::Task));
    out
}

/// Which running program (an index into `programs`, the tasks' program files) each pinned
/// shortcut is (`targets`: the program files the shortcuts point at; `None`: unreadable, never
/// matches): whole paths compared, case aside.
pub fn pin_tasks(targets: &[Option<String>], programs: &[String]) -> Vec<Option<usize>> {
    targets
        .iter()
        .map(|t| t.as_ref().and_then(|t| programs.iter().position(|p| !p.is_empty() && p.eq_ignore_ascii_case(t))))
        .collect()
}

/// The clock's letters at the bar's scale: Windows 7's own Segoe UI with ClearType (brief 120;
/// drawn anew at their size, never enlarged).
fn letters(bar: &Bar) -> &'static crate::text::Font {
    bar.seven_dpi.letters(false)
}

/// The clock's space for the bar's two lines.
fn clock_space(_fonts: &Fonts, bar: &Bar) -> i32 {
    if bar.clock.is_empty() { 0 } else { seven::clock_space_for(letters(bar), &bar.clock, &bar.date) }
}

/// What the bar shows: the slots in order, and when they do not fit the page shown, the pages and
/// the slots a page holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub shown: Vec<SlotOf>,
    pub pages: Option<(usize, usize, usize)>,
}

/// The slots shown on a bar whose notification area begins at `zone`, page `page` when they need
/// pages, as Windows 7 does it (brief 116, the owner's captures): every slot while they fit,
/// narrowed down to 48 wide (`seven::slot_widths`); past that, pages of what fits before the page
/// arrows (`seven::per_page`), all slots in their order, pinned ones too. Nothing is ever hidden
/// for another (the review of brief 114, finding 1): every slot is on some page.
pub fn plan(dpi: seven::Dpi, order: &[SlotOf], zone: i32, page: usize) -> Plan {
    if seven::slot_widths(dpi, seven::slot_room(dpi, zone, false), order.len()).is_some() {
        return Plan { shown: order.to_vec(), pages: None };
    }
    let per = seven::per_page(dpi, zone);
    if per == 0 {
        // No room at all: nothing shown (the arrows would hold nothing).
        return Plan { shown: Vec::new(), pages: None };
    }
    let pages = order.len().div_ceil(per);
    let page = page.min(pages - 1);
    Plan { shown: order.iter().skip(page * per).take(per).copied().collect(), pages: Some((page, pages, per)) }
}

/// The plan and the 7 layout of `bar` on a bar `width` wide.
fn planned(fonts: &Fonts, width: i32, bar: &Bar) -> (Plan, seven::Layout) {
    let space = clock_space(fonts, bar);
    let dpi = bar.seven_dpi;
    // (the hidden-icons arrow only while some icon is hidden: brief 125)
    let arrow = !bar.tray_all_shown;
    let zone = seven::layout_with(dpi, width, 0, bar.tray.len(), space, arrow).zone;
    let p = plan(dpi, &slots(bar), zone, bar.row);
    let mut l = if p.pages.is_some() {
        seven::layout_paged_with(dpi, width, p.shown.len(), bar.tray.len(), space, arrow)
    } else {
        seven::layout_with(dpi, width, p.shown.len(), bar.tray.len(), space, arrow)
    };
    l.thick = seven::thick_lines(dpi, bar.seven_thick);
    (p, l)
}

/// The page each task's slot is on (all 0 while the slots fit).
fn task_pages(bar: &Bar, per: Option<usize>) -> Vec<usize> {
    let mut pages = vec![0; bar.tasks.len()];
    if let Some(per) = per.filter(|&p| p > 0) {
        for (i, s) in slots(bar).iter().enumerate() {
            if let SlotOf::Pinned(_, Some(t)) | SlotOf::Task(t) = *s {
                pages[t] = i / per;
            }
        }
    }
    pages
}

/// Where everything of `bar` goes on a 7 bar `width` wide.
pub fn bar_layout(fonts: &Fonts, width: i32, bar: &Bar) -> BarLayout {
    let (p, l) = planned(fonts, width, bar);
    let none = Rect::new(0, 0, 0, 0);
    let mut tasks = vec![none; bar.tasks.len()];
    let mut pinned = vec![none; bar.pinned.len()];
    for (s, &r) in p.shown.iter().zip(&l.slots) {
        match *s {
            SlotOf::Pinned(k, task) => {
                pinned[k] = r;
                if let Some(t) = task {
                    tasks[t] = r;
                }
            }
            SlotOf::Task(t) => tasks[t] = r,
        }
    }
    let scroll = p.pages.zip(l.pages).map(|((row, rows, per_row), a)| {
        let h = l.height / 2;
        crate::layout::TaskScroll { up: Rect::new(a.x, 0, a.w, h), down: Rect::new(a.x, h, a.w, l.height - h), row, rows, per_row }
    });
    let task_pages = task_pages(bar, p.pages.map(|(_, _, per)| per));
    let clock = Rect::new(l.clock.0, 0, (l.clock.1 - l.clock.0 + 1).max(0), l.height);
    BarLayout {
        // The orb's place on the bar: the left zone (56 at 100%).
        start: Rect::new(0, 0, l.dpi.left_zone_end() + 1, l.height),
        tasks,
        first_task: 0,
        scroll,
        well: Rect::new(l.zone, 0, width - seven::SHOW_DESKTOP_W - l.zone, l.height),
        tray: l.tray_icons.clone(),
        clock,
        number: None,
        quick: None,
        task_band: None,
        pinned,
        show_desktop: Some(l.show_desktop),
        tray_arrow: l.arrow_shown.then_some(l.arrow_button),
        task_pages,
    }
}

/// A 16×16 picture with every pixel doubled (a task without its 32×32 picture).
fn doubled(icon: &Icon) -> Icon {
    let (w, h) = (icon.width * 2, icon.height * 2);
    let pixels = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| icon.pixels[((y / 2) * icon.width + x / 2) as usize]).collect();
    Icon { width: w, height: h, pixels }
}

thread_local! {
    /// How many 7 bars this thread has painted (a test proves the classic and XP bars paint none,
    /// so they never ask a Windows 7 picture: every one is read in `seven::paint`).
    static PAINTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many 7 bars this thread has painted so far.
pub fn painted() -> usize {
    PAINTED.with(std::cell::Cell::get)
}

/// Whether a release over a pinned slot starts its program: not when the same one started less
/// than the double-click time `wait` ago (the second click of a double click; the review of brief
/// 114, finding 4).
pub fn start_due(last: Option<(&str, std::time::Instant)>, link: &str, now: std::time::Instant, wait: std::time::Duration) -> bool {
    !last.is_some_and(|(l, at)| l == link && now.saturating_duration_since(at) < wait)
}

/// The live picture a slot shows: a pinned program's own (also while it runs), else the task's.
fn live_icon_of(s: &SlotOf) -> LiveIcon {
    match *s {
        SlotOf::Pinned(k, _) => LiveIcon::Pinned(k),
        SlotOf::Task(t) => LiveIcon::Task(t),
    }
}

/// How many windows a slot's program has (1 for a pinned one not running).
fn windows_of(bar: &Bar, s: &SlotOf) -> usize {
    match *s {
        SlotOf::Pinned(_, None) => 1,
        SlotOf::Pinned(_, Some(t)) | SlotOf::Task(t) => bar.task_windows.get(t).copied().unwrap_or(1),
    }
}

/// The 1x boxes of the slots' program pictures (32×32, 4 from the top, centred in each shown
/// slot's frame: `seven::icon_x`).
pub fn live_icon_boxes(fonts: &Fonts, width: i32, bar: &Bar) -> Vec<(LiveIcon, Rect)> {
    let (p, l) = planned(fonts, width, bar);
    p.shown
        .iter()
        .zip(&l.slots)
        .map(|(s, r)| {
            let side = l.dpi.icon();
            (live_icon_of(s), Rect::new(r.x + seven::icon_x(l.dpi, r.w, windows_of(bar, s)), r.y + (r.h - side) / 2, side, side))
        })
        .collect()
}

/// Paints the 7 bar (the framebuffer 40 tall) and returns where everything went.
pub fn paint_bar(fb: &mut Framebuffer, fonts: &Fonts, bar: &Bar) -> BarLayout {
    PAINTED.with(|p| p.set(p.get() + 1));
    let space = clock_space(fonts, bar);
    let (p, l) = planned(fonts, fb.width, bar);
    let task_icon = |t: usize| -> Option<Icon> {
        bar.big_icons.get(t).cloned().flatten().or_else(|| bar.tasks.get(t).and_then(|task| task.icon.as_ref()).map(doubled))
    };
    let kind_of = |t: usize| match bar.tasks.get(t).map(|task| task.state) {
        Some(TaskState::Active | TaskState::Flashing) => SlotKind::Front,
        _ => SlotKind::Running,
    };
    // A picture the caller draws at the final size is left out here (`Bar::drawn_later`).
    let later = |s: &SlotOf| bar.drawn_later.contains(&live_icon_of(s));
    // Under the pointer and held (brief 116).
    let at = |part: PointerPart| (bar.pointer == Some(part), bar.pointer == Some(part) && bar.pointer_down);
    let seven_slots: Vec<Slot> = p
        .shown
        .iter()
        .map(|s| {
            let (part, task) = match *s {
                SlotOf::Pinned(k, None) => (PointerPart::Pinned(k), None),
                SlotOf::Pinned(_, Some(t)) | SlotOf::Task(t) => (PointerPart::Task(t), Some(t)),
            };
            let icon = match *s {
                SlotOf::Pinned(k, None) => bar.pinned[k].icon.clone(),
                SlotOf::Pinned(k, Some(t)) => bar.pinned[k].icon.clone().or_else(|| task_icon(t)),
                SlotOf::Task(t) => task_icon(t),
            };
            let (hot, pressed) = at(part);
            let mut slot = Slot::new(task.map_or(SlotKind::Pinned, kind_of), icon);
            slot.hot = hot;
            slot.pressed = pressed;
            if let Some(t) = task {
                slot.windows = bar.task_windows.get(t).copied().unwrap_or(1);
                slot.flashing = bar.tasks.get(t).is_some_and(|task| task.state == TaskState::Flashing);
            }
            if later(s) { Slot { icon: None, ..slot } } else { slot }
        })
        .collect();
    let blank = Icon { width: 16, height: 16, pixels: vec![0; 256] };
    let press = |part: PointerPart| match at(part) {
        (_, true) => Press::Pressed,
        (true, false) => Press::Hot,
        _ => Press::Normal,
    };
    let orb = match (bar.start_pressed, at(PointerPart::Start)) {
        (true, _) => Orb::MenuOpen,
        (false, (_, true)) => Orb::Pressed,
        (false, (true, false)) => Orb::Hot,
        _ => Orb::Normal,
    };
    let seven_bar = SevenBar {
        orb,
        slots: seven_slots,
        tray_icons: bar.tray.iter().map(|i| i.clone().unwrap_or_else(|| blank.clone())).collect(),
        arrow: press(PointerPart::TrayArrow),
        arrow_open: bar.tray_box_open,
        show_desktop: press(PointerPart::ShowDesktop),
        pages: if bar.scroll_pressed.is_some() { Press::Pressed } else { press(PointerPart::Pages) },
        time: bar.clock.clone(),
        date: bar.date.clone(),
        clock_space: space,
    };
    seven::paint(fb, &seven_bar, &l, letters(bar));
    bar_layout(fonts, fb.width, bar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::{Pinned, Task};

    fn task(state: TaskState) -> Task {
        Task { title: "W".into(), icon: None, state }
    }

    /// Which slot a window gets: pinned and running in the pinned place, several windows of one
    /// program are one task (the platform combines them), a program not pinned after the pinned
    /// ones in its first window's order, a shortcut whose target could not be read never matches
    /// (the platform gives it no task), a task claimed twice stands in the first place only.
    #[test]
    fn each_program_gets_its_slot() {
        let bar = Bar {
            tasks: vec![task(TaskState::Normal), task(TaskState::Active), task(TaskState::Normal)],
            pinned: vec![Pinned { icon: None, task: Some(1) }, Pinned { icon: None, task: None }, Pinned { icon: None, task: Some(1) }],
            ..Bar::default()
        };
        assert_eq!(slots(&bar), [SlotOf::Pinned(0, Some(1)), SlotOf::Pinned(1, None), SlotOf::Pinned(2, None), SlotOf::Task(0), SlotOf::Task(2)]);
        let none = Bar { tasks: vec![task(TaskState::Normal)], ..Bar::default() };
        assert_eq!(slots(&none), [SlotOf::Task(0)]);
        // The matching: whole paths, case aside; an unreadable shortcut never matches; a
        // program's several windows are one task (one key).
        let programs = ["C:\\Windows\\notepad.exe".to_string(), "C:\\Tools\\paint.exe".to_string()];
        let targets = [Some("c:\\windows\\NOTEPAD.EXE".to_string()), None, Some("C:\\Tools\\paint".to_string()), Some("C:\\Tools\\paint.exe".to_string())];
        assert_eq!(pin_tasks(&targets, &programs), [Some(0), None, None, Some(1)]);
        assert_eq!(pin_tasks(&[Some(String::new())], &[String::new()]), [None], "an empty program path never matches");
    }

    /// The layout at several widths: the orb, slots 60 wide every 62 from 59 (a running pinned
    /// one's task has the pinned place), the clock and Show desktop at the right; slots past the
    /// fade are not shown (no rectangle to click).
    #[test]
    fn the_bar_is_laid_out_in_slots() {
        let regular = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px.font")).unwrap();
        let bold = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px-bold.font")).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let bar = Bar {
            tasks: vec![task(TaskState::Normal), task(TaskState::Active)],
            pinned: vec![Pinned { icon: None, task: None }, Pinned { icon: None, task: Some(1) }],
            tray: vec![None, None],
            clock: "3:45 PM".into(),
            date: "11/25/2026".into(),
            ..Bar::default()
        };
        for width in [800, 1440, 1920] {
            let l = bar_layout(&fonts, width, &bar);
            assert_eq!(l.start, Rect::new(0, 0, 56, 40));
            assert_eq!(l.pinned, [Rect::new(59, 0, 60, 40), Rect::new(121, 0, 60, 40)]);
            assert_eq!(l.tasks, [Rect::new(183, 0, 60, 40), Rect::new(121, 0, 60, 40)], "the running pinned one in its place");
            assert_eq!(l.show_desktop, Some(Rect::new(width - 15, 0, 15, 40)));
            assert!(l.clock.right() <= width - 15 && l.tray.len() == 2);
        }
        // The classic and XP bars never reach the 7 painting (nor its pictures).
        let before = painted();
        for theme in [&crate::theme::WIN95, &crate::theme::WIN98, &crate::theme::WIN2000, &crate::theme::WINXP] {
            let mut fb = Framebuffer::new(800, theme.bar.height, 0);
            crate::paint::paint_bar(&mut fb, theme, &fonts, &bar);
        }
        assert_eq!(painted(), before);
        let mut fb = Framebuffer::new(800, 40, 0);
        crate::paint::paint_bar(&mut fb, &crate::theme::WIN7, &fonts, &bar);
        assert_eq!(painted(), before + 1);
        let full = Bar { tasks: (0..40).map(|_| task(TaskState::Normal)).collect(), ..bar.clone() };
        let l = bar_layout(&fonts, 800, &full);
        let s = l.scroll.expect("the page arrows");
        assert!(l.tasks.iter().chain(&l.pinned).filter(|r| r.w > 0).all(|r| r.right() < s.up.x), "the shown ones before the arrows");
        assert_eq!((s.up.w, s.up.h, s.down.y, s.down.h), (17, 20, 20, 20));
        // The first page holds the pinned ones first, in their order.
        assert_eq!(l.pinned[0], Rect::new(59, 0, l.pinned[0].w, 40));
        // The next page shows the next slots; every task is on the page `row_of` says.
        let next = bar_layout(&fonts, 800, &Bar { row: 1, ..full.clone() });
        assert_eq!(next.scroll.unwrap().row, 1);
        assert_ne!(next.tasks, l.tasks);
        for t in 0..full.tasks.len() {
            let page = crate::layout::row_of(&l, t);
            let on = bar_layout(&fonts, 800, &Bar { row: page, ..full.clone() });
            assert!(on.tasks[t].w > 0, "task {t} on page {page}");
        }
    }

    /// Brief 116: a full bar as Windows 7 does it, at several rooms (the zone at 864 is the
    /// owner's bar; 1920 at size 1 and 3, a wide tray, none): every slot shown while they fit,
    /// narrowed; past that, pages holding every slot in order (none hidden for another: the review
    /// of brief 114, finding 1); a page past the end is the last; no room shows nothing and does
    /// not fail.
    #[test]
    fn a_full_bar_narrows_then_pages() {
        let order = |pinned_idle: usize, running: usize| -> Vec<SlotOf> {
            (0..pinned_idle).map(|k| SlotOf::Pinned(k, None)).chain((0..running).map(SlotOf::Task)).collect()
        };
        for dpi in [seven::Dpi::P100, seven::Dpi::P125, seven::Dpi::P150, seven::Dpi::P200] {
            for zone in [1810, 864, 663, 360, 150, 60, 0, -50] {
                for (idle, running) in [(9, 3), (3, 9), (12, 12), (0, 40), (30, 0), (0, 0)] {
                    let all = order(idle, running);
                    let fits = seven::slot_widths(dpi, seven::slot_room(dpi, zone, false), all.len()).is_some();
                    let per = seven::per_page(dpi, zone);
                    let p = plan(dpi, &all, zone, 0);
                    if fits {
                        assert_eq!((p.shown.clone(), p.pages), (all.clone(), None), "{zone} {idle} {running}");
                    } else if per > 0 {
                        let (_, pages, n) = p.pages.expect("pages");
                        assert_eq!((n, pages), (per, all.len().div_ceil(per)));
                        let seen: Vec<SlotOf> = (0..pages).flat_map(|k| plan(dpi, &all, zone, k).shown).collect();
                        assert_eq!(seen, all, "{zone} {idle} {running}: every slot on a page, in order");
                    } else {
                        assert!(p.shown.is_empty() && p.pages.is_none(), "no room at all");
                    }
                }
            }
        }
        // The owner's bar: 16 fit narrowed, 17 page 15 + 2; a page past the end is the last.
        let p100 = seven::Dpi::P100;
        assert!(plan(p100, &order(3, 13), 864, 0).pages.is_none());
        let p = plan(p100, &order(3, 14), 864, 9);
        assert_eq!(p.pages, Some((1, 2, 15)));
        assert_eq!(p.shown, [SlotOf::Task(12), SlotOf::Task(13)]);
        // The second click of a double click starts nothing; another slot or later does.
        let t0 = std::time::Instant::now();
        let wait = std::time::Duration::from_millis(500);
        assert!(start_due(None, "a.lnk", t0, wait));
        assert!(!start_due(Some(("a.lnk", t0)), "a.lnk", t0 + std::time::Duration::from_millis(200), wait));
        assert!(start_due(Some(("a.lnk", t0)), "b.lnk", t0 + std::time::Duration::from_millis(200), wait));
        assert!(start_due(Some(("a.lnk", t0)), "a.lnk", t0 + std::time::Duration::from_millis(900), wait));
    }

    /// The owner, 2026-11-25 ("icons at 2x on 7"): a live picture's 1x box and the place and size
    /// of its true picture on the enlarged bar at 1, 1.5, 1.75, 2 and 3: 7's 32 and XP's 16 boxes.
    #[test]
    fn live_pictures_take_their_boxes_enlarged_place() {
        use crate::paint::{draw_final_icon, live_icon_boxes};
        use crate::scale::Scale;
        let seven = Rect::new(73, 4, 32, 32);
        let xp = Rect::new(108, 4, 16, 16);
        for (q, s7, sxp) in [
            (4, Rect::new(73, 4, 32, 32), Rect::new(108, 4, 16, 16)),
            (6, Rect::new(109, 6, 48, 48), Rect::new(162, 6, 24, 24)),
            (7, Rect::new(128, 7, 56, 56), Rect::new(189, 7, 28, 28)),
            (8, Rect::new(146, 8, 64, 64), Rect::new(216, 8, 32, 32)),
            (12, Rect::new(219, 12, 96, 96), Rect::new(324, 12, 48, 48)),
        ] {
            let scale = Scale::from_quarters(q);
            assert_eq!((scale.rect(seven), scale.rect(xp)), (s7, sxp), "{q} quarters");
            assert_eq!(scale.len(32), s7.w);
        }
        // A picture of the final size is drawn as it is; a larger one shrunk; a smaller one not.
        let pic = |side: i32| Icon { width: side, height: side, pixels: vec![0xFF11_2233; (side * side) as usize] };
        let mut fb = Framebuffer::new(400, 80, 0);
        assert!(draw_final_icon(&mut fb, Scale::whole(2), seven, &pic(64)));
        assert_eq!((fb.get(146, 8), fb.get(209, 71), fb.get(210, 71)), (0xFF11_2233, 0xFF11_2233, 0));
        assert!(draw_final_icon(&mut fb, Scale::from_quarters(7), seven, &pic(64)));
        assert!(!draw_final_icon(&mut fb, Scale::whole(2), seven, &pic(32)), "the enlarged one stays");
        // The bar's boxes: each slot's 32 at 14, 4.
        let regular = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px.font")).unwrap();
        let bold = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px-bold.font")).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let bar = Bar {
            tasks: vec![task(TaskState::Normal)],
            pinned: vec![crate::paint::Pinned { icon: None, task: None }],
            ..Bar::default()
        };
        let boxes = live_icon_boxes(&crate::theme::WIN7, &fonts, 800, &bar);
        assert_eq!(boxes, [(LiveIcon::Pinned(0), Rect::new(73, 4, 32, 32)), (LiveIcon::Task(0), Rect::new(135, 4, 32, 32))]);
        // Under the classic looks: none.
        assert!(live_icon_boxes(&crate::theme::WIN2000, &fonts, 800, &bar).is_empty());
    }

    /// Brief 125: the arrow is a place on the bar (its clicks open the box) only while an icon is
    /// hidden; with none hidden it is not laid out, and the icons keep their places.
    #[test]
    fn the_arrow_is_laid_out_only_with_something_hidden() {
        let regular = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px.font")).unwrap();
        let bold = crate::text::Font::parse(include_str!("../tests/fixtures/tahoma-11px-bold.font")).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let hidden = Bar { tray: vec![None, None], clock: "3:45 PM".into(), ..Bar::default() };
        let all = Bar { tray_all_shown: true, ..hidden.clone() };
        let (a, b) = (bar_layout(&fonts, 1024, &hidden), bar_layout(&fonts, 1024, &all));
        assert!(a.tray_arrow.is_some_and(|r| r.w > 0));
        assert_eq!(b.tray_arrow, None);
        assert_eq!(a.tray, b.tray);
        assert!(b.well.x > a.well.x, "the area starts later without the arrow");
    }
}
