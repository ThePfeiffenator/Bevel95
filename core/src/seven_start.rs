//! Windows 7 Basic's Start menu in the bar (brief 114): an ordinary `Menu` of the bar's menu
//! machinery (`MenuStyle::SevenStart`), its entries in a fixed order (`menu`), laid out from
//! `seven::menu::layout` and painted by `seven::menu::paint`, so the pointer, the keys and the
//! cascades work as the classic Start menu's do. Since brief 119 it is laid out and drawn at the
//! scale in force, in the screen's own pixels (`seven::Dpi`): the platform shows its window
//! unenlarged.
//!
//! The entries, in order: the programs started most often (often.txt), a separator, All Programs
//! (the Programs cascade, 2000's look: PROVISIONAL), the search box (a click opens Quick Search:
//! PROVISIONAL), the user's name (their profile folder), Documents, Pictures, Music, a separator,
//! Computer, a separator, Control Panel, Devices and Printers, Default Programs, Help and Support,
//! Shut down and its arrow (both the classic Shut Down window: PROVISIONAL). "Games" is left out:
//! today's Windows has no such place. A separator stands where it belongs also after an empty
//! list: `item_at` counts on it.
//!
//! The search box chosen by the keys: no picture exists; a one-pixel frame in `HOT_FRAME`
//! (PROVISIONAL, Bevel95's choice) marks it so the menu can be used with the keys.

use crate::fb::{Framebuffer, Icon, Rect};
use crate::paint::{EntryKind, Menu, MenuEntry, MenuLayout};
use crate::seven::Dpi;
use crate::seven::menu::{self as sm, ProgramRow, RightEntry, SevenMenu};
use crate::text::Fonts;

/// The right column's entries below the user's name, top to bottom (`None`: a separator).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Right {
    Documents,
    Pictures,
    Music,
    Computer,
    ControlPanel,
    Devices,
    DefaultPrograms,
    Help,
}

const RIGHT: [Option<(Right, &str)>; 10] = [
    Some((Right::Documents, "Documents")),
    Some((Right::Pictures, "Pictures")),
    Some((Right::Music, "Music")),
    None,
    Some((Right::Computer, "Computer")),
    None,
    Some((Right::ControlPanel, "Control Panel")),
    Some((Right::Devices, "Devices and Printers")),
    Some((Right::DefaultPrograms, "Default Programs")),
    Some((Right::Help, "Help and Support")),
];

/// What an entry of the 7 Start menu is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Program(usize),
    AllPrograms,
    Search,
    User,
    Right(Right),
    ShutDown,
}

/// The mark of the search box chosen by the keys (PROVISIONAL: no picture exists).
pub const HOT_FRAME: u32 = 0xFF7D_A2CE;

/// A 7 Start menu's shape (`Menu::seven`): the scale in quarters, its height, how many of the
/// right column's lines it keeps, and whether the user tile shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub quarters: i32,
    pub height: i32,
    pub right: usize,
    pub tile: bool,
}

impl Shape {
    fn dpi(self) -> Dpi {
        Dpi::from_quarters(self.quarters).unwrap_or_default()
    }
}

fn right_list() -> Vec<RightEntry> {
    RIGHT.iter().map(|e| e.map_or(RightEntry::Separator, |(_, l)| RightEntry::Item(l.into()))).collect()
}

/// The menu's shape and how many programs it keeps in a room `max_h` rows high (the screen above
/// the bar, in the screen's own pixels) at `dpi`: Windows' own height (room for ten programs) while
/// it fits; shorter, the programs go first, then the user tile, then the right column's lines from
/// its bottom (`seven::menu::fit`); All Programs, the search box and Shut down always stay.
pub fn fit(dpi: Dpi, programs: usize, max_h: i32) -> (Shape, usize) {
    let (height, p, right, tile) = sm::fit(dpi, programs, &right_list(), max_h);
    (Shape { quarters: dpi.quarters(), height, right, tile }, p)
}

/// The 7 Start menu for the Windows user `user` and the programs started most often (names,
/// pictures of the scale's size), for a room `max_h` rows high at `dpi`.
pub fn menu(user: &str, programs: &[(String, Option<Icon>)], max_h: i32, dpi: Dpi) -> Menu {
    let (shape, p) = fit(dpi, programs.len(), max_h);
    let mut entries: Vec<MenuEntry> = programs[..p].iter().map(|(n, i)| MenuEntry::item(n, i.clone())).collect();
    entries.push(MenuEntry::separator());
    entries.push(MenuEntry::submenu("All Programs", None));
    entries.push(MenuEntry::item("Search programs and files", None));
    entries.push(MenuEntry::item(user, None));
    for e in sm::trimmed(&right_list(), shape.right) {
        entries.push(match e {
            RightEntry::Item(label) => MenuEntry::item(&label, None),
            RightEntry::Separator => MenuEntry::separator(),
        });
    }
    entries.push(MenuEntry::item("Shut down", None));
    entries.push(MenuEntry::item("Shut down options", None));
    Menu { entries, user: user.to_string(), seven: Some(shape), ..Menu::default() }
}

fn shape(menu: &Menu) -> Shape {
    menu.seven.unwrap_or(Shape { quarters: 4, height: sm::MEASURED_H, right: RIGHT.len(), tile: true })
}

fn programs_of(menu: &Menu) -> usize {
    menu.entries.iter().position(|e| e.kind == EntryKind::Separator).unwrap_or(0)
}

/// What entry `index` of a menu made by `menu` is (`None`: a separator).
pub fn item_at(menu: &Menu, index: usize) -> Option<Item> {
    let p = programs_of(menu);
    if index < p {
        return Some(Item::Program(index));
    }
    let mut tail: Vec<Option<Item>> = vec![None, Some(Item::AllPrograms), Some(Item::Search), Some(Item::User)];
    // The right column's entries are `RIGHT`'s first ones, in its order (only trailing lines left out).
    let shown = sm::trimmed(&right_list(), shape(menu).right).len();
    tail.extend(RIGHT.iter().take(shown).map(|e| e.map(|(r, _)| Item::Right(r))));
    tail.extend([Some(Item::ShutDown), Some(Item::ShutDown)]);
    tail.get(index - p).copied().flatten()
}

/// The `SevenMenu` the core paints for `menu`.
fn seven_of(menu: &Menu) -> SevenMenu {
    let s = shape(menu);
    let p = programs_of(menu);
    let programs = menu.entries[..p].iter().map(|e| ProgramRow { name: e.label.clone(), icon: e.icon.clone(), submenu: false }).collect();
    let n = menu.entries.len();
    // The entry under the pointer or chosen by keys, as Windows 7 draws it (brief 116).
    let hot = menu.hover.and_then(|i| match i {
        i if i < p => Some(sm::Hot::Program(i)),
        i if i == p + 1 => Some(sm::Hot::AllPrograms),
        i if i == p + 2 => Some(sm::Hot::Search),
        i if i + 2 == n => Some(sm::Hot::ShutDown),
        i if i + 1 == n => Some(sm::Hot::ShutDownArrow),
        i if i >= p + 3 => Some(sm::Hot::Right(i - (p + 3))),
        _ => None,
    });
    SevenMenu {
        programs,
        user: menu.user.clone(),
        right: sm::trimmed(&right_list(), s.right),
        height: s.height,
        hot,
        dpi: s.dpi(),
        tile: s.tile,
        ..SevenMenu::default()
    }
}

/// Where each entry goes (one rectangle per entry, the part for pointing; a separator's empty), in
/// the screen's own pixels at the menu's scale.
pub fn layout(menu: &Menu) -> MenuLayout {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let p = seven.programs.len();
    let none = Rect::new(0, 0, 0, 0);
    let mut rects: Vec<Rect> = l.program_rows.clone();
    rects.extend([none, l.all_programs, l.search_box]);
    let mut rows = l.entry_rows.iter();
    rects.push(rows.next().copied().unwrap_or(none));
    for e in &seven.right {
        rects.push(match e {
            RightEntry::Item(_) => rows.next().copied().unwrap_or(none),
            RightEntry::Separator => none,
        });
    }
    // For pointing: the button's and the arrow's faces inside their light rings.
    rects.extend([l.shut_down.inset(1, 1, 0, 1), l.shut_down_arrow.inset(0, 1, 1, 1)]);
    debug_assert_eq!(rects.len(), menu.entries.len(), "{p} programs");
    let w = l.geo.width;
    MenuLayout { width: w, height: seven.height, rects, shortcut_x: 0, frame: 0, columns: vec![(0, w)], lines: Vec::new(), scroll: None }
}

/// The boxes of the program rows' pictures (the scale's icon size), by entry index: the caller
/// draws a true picture of that size there (the owner, 2026-11-25).
pub fn live_icon_boxes(menu: &Menu) -> Vec<(usize, Rect)> {
    let seven = seven_of(menu);
    sm::layout(&seven, seven.height).program_icons.into_iter().enumerate().collect()
}

/// The letters the menu is drawn with at its scale: the stand-in Tahoma at `Dpi::letters_px`
/// (drawn anew at their size, never enlarged), or `None` for the caller's own at 100%.
pub fn letters(menu: &Menu) -> Option<crate::text::Font> {
    let px = shape(menu).dpi().letters_px();
    if px == 11 { None } else { crate::text::stored("Tahoma", px, false) }
}

/// Paints the 7 Start menu (`fb` as `layout` makes it).
pub fn paint(fb: &mut Framebuffer, fonts: &Fonts, menu: &Menu, layout: &MenuLayout) {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let scaled = letters(menu);
    sm::paint(fb, &seven, &l, scaled.as_ref().unwrap_or(fonts.regular));
    // The search box chosen by keys has no picture of its own in the captures: the old frame.
    if seven.hot == Some(sm::Hot::Search)
        && let Some(r) = menu.hover.and_then(|i| layout.rects.get(i)).copied().filter(|r| r.w > 0)
    {
        fb.frame(r, HOT_FRAME, HOT_FRAME);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: usize) -> Vec<(String, Option<Icon>)> {
        (0..n).map(|i| (format!("Program {i}"), None)).collect()
    }

    /// Every entry by its place, with and without programs, at every measured scale; the layout
    /// gives each a place inside the menu, found again by the pointer; separators are none.
    #[test]
    fn every_entry_is_known_and_found() {
        use crate::paint::MenuStyle;
        for q in 4..=8 {
            let dpi = Dpi::from_quarters(q).unwrap();
            for n in [0, 3, 9] {
                let m = menu("User", &names(n), 2000, dpi);
                let l = layout(&m);
                assert_eq!(l.rects.len(), m.entries.len());
                let kinds: Vec<Option<Item>> = (0..m.entries.len()).map(|i| item_at(&m, i)).collect();
                assert!(kinds.contains(&Some(Item::AllPrograms)) && kinds.contains(&Some(Item::Search)) && kinds.contains(&Some(Item::User)));
                assert!(kinds.contains(&Some(Item::Right(Right::Help))) && kinds.contains(&Some(Item::ShutDown)));
                for (i, e) in m.entries.iter().enumerate() {
                    if m.selectable(i, MenuStyle::SevenStart) {
                        let r = l.rects[i];
                        assert!(r.w > 0 && r.bottom() <= l.height && r.right() <= l.width, "{q} {n} {i} {:?}", e.label);
                        assert_eq!(l.hit(&m, MenuStyle::SevenStart, r.x + 3, r.y + 3), Some(i), "{q} {n} {i}");
                    }
                }
            }
        }
        let m = menu("User", &names(2), 485, Dpi::P100);
        assert_eq!(item_at(&m, 0), Some(Item::Program(0)));
        assert_eq!(item_at(&m, 2), None);
        assert_eq!(item_at(&m, 6), Some(Item::Right(Right::Documents)));
        assert_eq!(item_at(&m, 9), None, "the separator after Music");
        assert_eq!(item_at(&m, 10), Some(Item::Right(Right::Computer)));
    }

    /// A short screen: the menu shortens to its room, programs first, then the tile, then the right
    /// column's lines from its bottom; All Programs, the search box and Shut down stay.
    #[test]
    fn the_menu_shortens_to_a_short_screen() {
        // The owner's PC: 476 rows at 100% (room for Windows' ten programs; brief 116).
        let (s, p) = fit(Dpi::P100, 10, 900);
        assert_eq!((s.height, p, s.right, s.tile), (476, 10, 10, true));
        for dpi in [Dpi::P100, Dpi::P150, Dpi::P200, Dpi::from_quarters(12).unwrap()] {
            let mut last = (usize::MAX, usize::MAX);
            for room in [1400, 900, 700, 476, 420, 354, 300, 250] {
                let (s, p) = fit(dpi, 9, room);
                assert!(p <= last.0 && s.right <= last.1, "{dpi:?} {room}");
                last = (p, s.right);
                let m = menu("User", &names(9), room, dpi);
                let l = layout(&m);
                assert!(l.height <= room.max(l.height.min(room + 400)), "{dpi:?} {room}");
                let kinds: Vec<Option<Item>> = (0..m.entries.len()).map(|i| item_at(&m, i)).collect();
                assert!(kinds.contains(&Some(Item::AllPrograms)) && kinds.contains(&Some(Item::ShutDown)), "{room}");
            }
        }
    }
}
