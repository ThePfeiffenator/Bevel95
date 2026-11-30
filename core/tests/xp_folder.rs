//! Windows XP's folder window (XP folder windows: `bevel_core::folder::xp_bar`, the 2000 folder
//! window under XP's bar style, framed by `luna`): its golden pictures (`tests/golden/winxp-folder-*.png`,
//! written only by the ignored `write_xp_folder_goldens`), and the comparison with the owner's XP
//! Reference PC (ignored: it needs the private captures `private/probes/xp-folders/whole/*.png`):
//!
//!     cargo test -p bevel-core --test xp_folder -- --ignored --nocapture xp_folder_matches

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::folder::FolderWindow;
use bevel_core::folder::explorer::Tool;
use bevel_core::desktop_icons::{Item, Picture, ViewMode};
use bevel_core::file_kinds::Kind;
use bevel_core::folder::art::DriveKind;
use bevel_core::folder::menus::Nav;
use bevel_core::folder::web::{Kind as WebKind, WebFonts};
use bevel_core::folder::xp_tasks::{Hit, Parent, Section, Task};
use bevel_core::folder::tabs::{CloseAt, Place, Row, Tab};
use bevel_core::kit::Form;
use bevel_core::luna;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, WINXP};

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]))
        .collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn write_png(path: &Path, fb: &Framebuffer) {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    std::fs::write(path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("Tahoma", 11, false).unwrap(), bevel_core::text::stored("Tahoma", 11, true).unwrap())
}

fn my_computer() -> Icon {
    bevel_core::xp4::menu_icon(4, 16)
}

/// XP's My Computer window `w` x `h` (XP's window: the classic picture is `TALLER` rows shorter),
/// empty, Back and Forward grayed, after `change`; framed by XP's frame.
fn window(w: i32, h: i32, change: impl FnOnce(&mut FolderWindow)) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let icon = my_computer();
    let mut form = FolderWindow::new(Era::Win2000, "My Computer", icon.clone(), false, (w, h - luna::TALLER));
    form.set_xp(true);
    form.layout(&f);
    form.show_place("My Computer", icon.clone(), false, "My Computer", icon.clone());
    form.set_nav(Nav { up: true, at_my_computer: true, ..Nav::default() });
    change(&mut form);
    form.layout(&f);
    let (cw, chh) = form.size_now();
    let mut classic = Framebuffer::new(cw, chh, 0);
    let ((), recs) = luna::record(|| form.paint(&mut classic, &WINXP, &f));
    let rec = luna::window_frame(recs, (cw, chh)).expect("the frame was recorded");
    let mut out = Framebuffer::new(cw, chh + rec.taller(), 0);
    out.blit(&classic, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    out
}

fn file(id: &str, folder: bool) -> Item {
    let name = id.rsplit('\\').next().unwrap().to_string();
    Item {
        id: id.into(),
        name,
        picture: if folder { Picture::Folder } else { Picture::Kind(Kind::Ending) },
        shortcut: false,
        folder,
        type_name: if folder { "File Folder".into() } else { "Text Document".into() },
        size: if folder { 0 } else { 2048 },
        modified: 0,
    }
}

/// A folder of two folders and three files in `mode`, the second file selected; `active`: the
/// window in front.
fn files(mode: ViewMode, active: bool) -> Framebuffer {
    window(520, 260, |w| {
        w.files = true;
        w.set_items(vec![
            file("C:\\T\\Letters", true),
            file("C:\\T\\Pictures", true),
            file("C:\\T\\Notes.txt", false),
            file("C:\\T\\Plan.txt", false),
            file("C:\\T\\Setup.exe", false),
        ]);
        w.set_view_mode(mode);
        w.view.select_only(Some(3));
        w.set_active(active);
    })
}

/// Three tabs (My Computer, a drive, a folder) in `place`, the second in front; the X on the tab or
/// at the row's end; `close_look`: the X plain, under the pointer or held.
fn tabbed(place: Place, close_at: CloseAt, close_look: u8) -> Framebuffer {
    window(520, 240, |w| {
        let tab = |id: u64, title: &str, tip: &str| Tab { id, title: title.into(), tip: tip.into() };
        let tabs = vec![tab(1, "My Computer", "My Computer"), tab(2, "Local Disk (C:)", "C:\\"), tab(3, "Projects", "C:\\Projects")];
        w.set_tabs(place, Row { tabs, front: 1, close_at, close_look, xp: false });
    })
}
/// A folder full of plain folders (two hidden, one selected), shown as the folder program shows a
/// place (`show_place` after `set_xp`), in `mode`; framed, at whole `size` as the window host draws
/// it (`luna::with_icons`, `Scale::enlarge`, `luna::lay_icons`; `xp_drawn = upscaled`).
fn folders_at(mode: ViewMode, size: i32) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let folder = bevel_core::folder::art::small_in(Era::Win2000, true, bevel_core::folder::art::Small::Folder);
    let mut form = FolderWindow::new(Era::Win2000, "Windows", folder.clone(), true, (360, 220 - luna::TALLER));
    form.set_xp(true);
    form.layout(&f);
    form.show_place("Windows", folder.clone(), true, "C:\\Windows", folder);
    form.set_items((0..9).map(|k| file(&format!("C:\\Windows\\Folder {k}"), true)).collect());
    form.view.set_hidden(["C:\\Windows\\Folder 2".to_string(), "C:\\Windows\\Folder 5".to_string()]);
    form.set_view_mode(mode);
    form.view.select_only(Some(4));
    form.layout(&f);
    let (cw, chh) = form.size_now();
    let mut classic = Framebuffer::new(cw, chh, 0);
    let (((), recs), notes) = luna::with_icons(size, || luna::record(|| form.paint(&mut classic, &WINXP, &f)));
    let rec = luna::window_frame(recs, (cw, chh)).expect("the frame was recorded");
    let mut out = Framebuffer::new(cw, chh + rec.taller(), 0);
    out.blit(&classic, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    if size == 1 {
        return out;
    }
    let mut big = bevel_core::scale::Scale::whole(size).enlarge(&out);
    luna::lay_icons(&mut big, &notes, size, (0, rec.taller()));
    big
}

/// A folder of 30 text files in Details (the header, both of the file area's scroll bars and the
/// task pane), 520 x 300, with three tabs, framed and drawn at `quarters` as the window host draws it
/// in the upscaled way (`luna::parts`, `with_icons`, `Scale::enlarge`, `lay_masters`, `lay_icons`),
/// the window's shape cut (`luna::corner_insets`: nothing outside it).
fn masters_at(quarters: i32) -> Framebuffer {
    luna::set_upscaled(true);
    luna::use_folder_masters();
    let scale = bevel_core::scale::Scale::from_quarters(quarters);
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let folder = bevel_core::folder::art::small_in(Era::Win2000, true, bevel_core::folder::art::Small::Folder);
    let mut form = FolderWindow::new(Era::Win2000, "Test Folder", folder.clone(), true, (560, 320 - luna::TALLER));
    form.set_xp(true);
    form.layout(&f);
    form.show_place("Test Folder", folder.clone(), true, "E:\\Test Folder", folder);
    form.set_items((0..30).map(|k| file(&format!("E:\\Test Folder\\File {k}.txt"), false)).collect());
    form.set_view_mode(ViewMode::Details);
    form.view.select_only(Some(2));
    let tab = |id: u64, title: &str, tip: &str| Tab { id, title: title.into(), tip: tip.into() };
    let tabs = vec![tab(1, "My Computer", "My Computer"), tab(2, "Test Folder", "E:\\Test Folder")];
    form.set_tabs(Place::OverFiles, Row { tabs, front: 1, close_at: CloseAt::Tab, close_look: 0, xp: false });
    form.layout(&f);
    let (cw, chh) = form.size_now();
    let whole = if quarters % 4 == 0 { quarters / 4 } else { 1 };
    let mut classic = Framebuffer::new(cw, chh, 0);
    let ((((), recs), notes), form_ops) = luna::parts(true, || luna::with_icons(whole, || luna::record(|| form.paint(&mut classic, &WINXP, &f))));
    let rec = luna::window_frame(recs, (cw, chh)).expect("the frame was recorded");
    let taller = rec.taller();
    let mut out = Framebuffer::new(cw, chh + taller, 0);
    out.blit(&classic, 0, taller);
    let mut ops: Vec<luna::Op> = form_ops.into_iter().map(|op| op.moved(0, taller)).collect();
    ops.extend(luna::paint(&mut out, &rec, None, &regular));
    let mut big = scale.enlarge(&out);
    luna::lay_masters(&mut big, &out, &ops, scale);
    if whole > 1 {
        luna::lay_icons(&mut big, &notes, whole, (0, taller));
    }
    for (y, (l, r)) in luna::corner_insets(scale).into_iter().enumerate() {
        for x in (0..l).chain(big.width - r..big.width) {
            big.set(x, y as i32, 0);
        }
    }
    big
}

/// The masters' way changes nothing at size 1: the picture is the 1x painting itself, its corners
/// XP's own cut.
#[test]
fn masters_leave_size_1_alone() {
    let one = masters_at(4);
    let scale = bevel_core::scale::Scale::whole(1);
    let mut same = one.clone();
    luna::lay_masters(&mut same, &one, &[], scale);
    assert_eq!(same.pixels, one.pixels);
    assert!(luna::corner_insets(scale).iter().map(|r| r.0).eq([5, 3, 2, 1, 1]));
}

#[test]
#[ignore = "writes tests/golden/winxp-folder-masters-*.png (only these); run it on request"]
fn write_xp_masters_goldens() {
    for (name, image) in goldens().into_iter().filter(|(n, _)| n.starts_with("winxp-folder-masters")) {
        write_png(&golden_path(name), &image);
        println!("wrote {}", golden_path(name).display());
    }
}

/// Under XP's style a folder window's folders are XP's own (shell32 4), never the 2000 look's: the
/// owner's windows showed the 2000 look's folder (the view's XP switch was lost at every place
/// shown), and its caption and address bar the 2000 look's small folder.
#[test]
fn xp_folders_are_xps_own() {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    for mode in [ViewMode::Large, ViewMode::Small, ViewMode::List, ViewMode::Details] {
        let mut form = FolderWindow::new(Era::Win2000, "Windows", my_computer(), true, (360, 220));
        form.set_xp(true);
        form.layout(&f);
        form.show_place("Windows", my_computer(), true, "C:\\Windows", my_computer());
        assert!(form.view.xp_window, "{mode:?}: the view keeps XP's pictures after a place is shown");
        form.set_items(vec![file("C:\\Windows\\Folder", true)]);
        form.set_view_mode(mode);
        form.layout(&f);
        let mut fb = Framebuffer::new(form.size_now().0, form.size_now().1, 0);
        form.paint(&mut fb, &WINXP, &f);
        let r = form.view.icon_rect(0);
        let n = r.w;
        let xp = bevel_core::xp_icons::icon(bevel_core::xp_icons::XpIcon::Folder, n);
        let mut want = Framebuffer::new(n, n, 0xFFFF_FFFF);
        want.draw_icon(&xp, 0, 0);
        let mut got = Framebuffer::new(n, n, 0);
        got.blit_part(&fb, r, 0, 0);
        assert_eq!(got.pixels, want.pixels, "{mode:?}: the folder at {r:?} is XP's own ({n})");
    }
    use bevel_core::folder::art::{Small, small, small_in, listed_in};
    for s in [Small::Folder, Small::ClosedFolder, Small::MyComputer, Small::MyDocuments, Small::Drive(bevel_core::folder::art::DriveKind::Fixed)] {
        assert_ne!(small_in(Era::Win2000, true, s).pixels, small(Era::Win2000, s).pixels, "{s:?}: XP's own in the caption");
        assert_eq!(listed_in(Era::Win2000, true, s).pixels, small_in(Era::Win2000, true, s).pixels, "{s:?}: the address bar's too");
    }
}

fn goldens() -> Vec<(&'static str, Framebuffer)> {
    let s = |change: fn(&mut FolderWindow)| window(520, 200, change);
    vec![
        ("winxp-folder-rebar", s(|_| {})),
        ("winxp-folder-menu-hot", s(|w| w.bar.hot_title = Some(0))),
        ("winxp-folder-up-hot", s(|w| w.bar.hot_tool = Some((Tool::Up, false)))),
        ("winxp-folder-search-hot", s(|w| w.bar.hot_tool = Some((Tool::Search, false)))),
        ("winxp-folder-folders-checked", s(|w| w.bar.checked = vec![Tool::Folders])),
        ("winxp-folder-views-open", s(|w| w.bar.open_list = Some(Tool::Views))),
        (
            "winxp-folder-back-hot",
            s(|w| {
                w.set_nav(Nav { back: true, forward: true, up: true, ..Nav::default() });
                w.bar.hot_tool = Some((Tool::Back, false));
            }),
        ),
        ("winxp-folder-go-hot", s(|w| w.bar.hot_go = true)),
        ("winxp-folder-tabs-over-files", tabbed(Place::OverFiles, CloseAt::Tab, 0)),
        ("winxp-folder-tabs-under-address", tabbed(Place::UnderAddress, CloseAt::Tab, 1)),
        ("winxp-folder-tabs-under-menu", tabbed(Place::UnderMenu, CloseAt::End, 0)),
        ("winxp-folder-tabs-above-menu", tabbed(Place::AboveMenu, CloseAt::End, 2)),        ("winxp-folder-files-icons", files(ViewMode::Large, true)),
        ("winxp-folder-files-list", files(ViewMode::List, true)),
        ("winxp-folder-files-details", files(ViewMode::Details, true)),
        ("winxp-folder-files-details-behind", files(ViewMode::Details, false)),
        ("winxp-folder-tasks-mycomputer", window(520, 480, |w| with_pane(w, WebKind::MyComputer))),
        ("winxp-folder-tasks-folder", test_folder(520, 480, |_| {})),
        ("winxp-folder-tasks-file", test_folder(520, 480, |w| {
            let mut notes = file("E:\\Test Folder\\Notes.txt", false);
            notes.modified = bevel_core::desktop_icons::local_filetime(2026, 11, 29, 19, 53);
            w.set_items(vec![file("E:\\Test Folder\\Sub Folder", true), notes]);
            w.view.select_only(Some(1));
            w.toggle_task_box(Section::Details);
            w.tasks.hot = Some(Hit::Task(Task::Copy));
        })),
        ("winxp-folder-tasks-several-hot-header", test_folder(520, 480, |w| {
            w.set_items(vec![file("E:\\Test Folder\\Sub Folder", true), file("E:\\Test Folder\\Notes.txt", false)]);
            w.view.select_only(Some(0));
            w.view.key(bevel_core::desktop_icons::Key::SelectAll);
            w.tasks.hot = Some(Hit::Header(Section::Places));
            w.toggle_task_box(Section::Files);
        })),
        ("winxp-folder-tasks-scrolled", test_folder(520, 300, |w| {
            w.set_items(vec![file("E:\\Test Folder\\Notes.txt", false)]);
            w.view.select_only(Some(0));
            w.toggle_task_box(Section::Details);
        })),
        ("winxp-folder-folders-icons", folders_at(ViewMode::Large, 1)),
        ("winxp-folder-folders-icons-200", folders_at(ViewMode::Large, 2)),
        ("winxp-folder-folders-list-200", folders_at(ViewMode::List, 2)),
        ("winxp-folder-files-scrolled", window(360, 240, |w| {
            w.set_items((0..30).map(|k| file(&format!("C:\\T\\File {k}.txt"), false)).collect());
            w.set_view_mode(ViewMode::Details);
        })),
        ("winxp-folder-masters-150", masters_at(6)),
        ("winxp-folder-masters-200", masters_at(8)),
        ("winxp-folder-masters-300", masters_at(12)),
    ]
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(format!("{name}.png"))
}

#[test]
fn xp_folder_golden_images_match() {
    for (name, image) in goldens() {
        let path = golden_path(name);
        assert!(path.exists(), "{name} missing; `cargo test -p bevel-core --test xp_folder -- --ignored write_xp_folder_goldens` writes it");
        let expected = read_png(&path);
        let differ = expected.pixels.iter().zip(&image.pixels).filter(|(a, b)| (*a ^ *b) & 0xFF_FFFF != 0).count();
        if (expected.width, expected.height) != (image.width, image.height) || differ > 0 {
            write_png(&path.with_extension("actual.png"), &image);
            panic!("{name}: {differ} pixels differ");
        }
    }
}

#[test]
#[ignore = "writes tests/golden/winxp-folder-*.png (only these); run it on request"]
fn write_xp_folder_goldens() {
    for (name, image) in goldens() {
        write_png(&golden_path(name), &image);
        println!("wrote {}", golden_path(name).display());
    }
}

/// XP's measured places in an 800-wide window (the owner's XP): the bands' rows, the buttons, the
/// address box and Go, the file area's top.
#[test]
fn xp_folder_geometry() {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut form = FolderWindow::new(Era::Win2000, "My Computer", my_computer(), false, (800, 593));
    form.set_xp(true);
    form.layout(&f);
    let t = luna::TALLER;
    let ch = form.chrome();
    assert_eq!((ch.rebar.y + t, ch.rebar.bottom() + t), (30, 116));
    assert_eq!((ch.tool_band.y + t, ch.tool_band.h, ch.address_band.y + t), (54, 38, 94));
    let at = |tool: Tool| ch.buttons.iter().find(|b| b.tool == tool).unwrap().main;
    assert_eq!((at(Tool::Up).x, at(Tool::Up).w), (134, 32));
    assert_eq!((at(Tool::Search).x, at(Tool::Search).w), (172, 72));
    assert_eq!((at(Tool::Folders).x, at(Tool::Folders).w), (244, 74));
    assert_eq!((at(Tool::Views).x, at(Tool::Views).w), (324, 39));
    assert_eq!(ch.combo, Rect::new(53, 94 - t, 686, 22));
    assert_eq!(ch.go, Some(Rect::new(741, 94 - t, 51, 22)));
    assert_eq!(ch.titles[0], Rect::new(6, 31 - t, 32, 19));
    assert_eq!(ch.list_top() + t, 116);
}

fn whole(scene: &str) -> Option<Framebuffer> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("probes").join("xp-folders").join("whole")).find(|d| d.exists())?;
    Some(read_png(&dir.join(format!("{scene}.png"))))
}

/// (compared, differing, largest difference) inside `r`, leaving out `masks`.
fn count(a: &Framebuffer, b: &Framebuffer, r: Rect, masks: &[Rect]) -> (u32, u32, u32) {
    let mut c = (0, 0, 0);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if masks.iter().any(|m| m.contains(x, y)) || x >= a.width.min(b.width) || y >= a.height.min(b.height) {
                continue;
            }
            let (p, q) = (a.get(x, y), b.get(x, y));
            let d = [16, 8, 0].iter().map(|&k| (((p >> k) & 0xFF) as i32 - ((q >> k) & 0xFF) as i32).unsigned_abs()).max().unwrap();
            c.0 += 1;
            if d > 0 {
                c.1 += 1;
                c.2 = c.2.max(d);
            }
        }
    }
    c
}

/// The task pane switched on (the web view on, its fonts given) for a place of `kind`.
fn with_pane(w: &mut FolderWindow, kind: WebKind) {
    let (regular, bold) = fonts();
    w.web.fonts = Some(std::sync::Arc::new(WebFonts { body: regular, bold: bold.clone(), title: bold }));
    w.web.kind = kind;
    // XP's status bar is off by default (the survey, section 7).
    w.status_bar = false;
    w.set_web(true);
}

/// A plain folder ("Test Folder" on the drive E:, as the survey's) with the task pane, after `change`.
fn test_folder(w: i32, h: i32, change: impl FnOnce(&mut FolderWindow)) -> Framebuffer {
    window(w, h, |f| {
        f.show_place("Test Folder", my_computer(), true, "E:\\Test Folder", my_computer());
        f.tasks.parent = Some(("QEMU VVFAT (E:)".into(), Parent::Drive(DriveKind::Fixed)));
        f.tasks.printable = Some(|n| n.to_lowercase().ends_with(".txt"));
        with_pane(f, WebKind::Folder);
        change(f);
    })
}

/// The task pane against the owner's XP: My Computer's, a plain folder's (nothing selected; a
/// box folded; a header and a link under the pointer). Each scene's pane, x 4..213 from row 116.
#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn xp_task_pane_matches_the_owners_xp() {
    let pane = Rect::new(4, 116, 210, 480);
    let scenes: Vec<(&str, Framebuffer, Vec<Rect>)> = vec![
        ("folder-mycomputer", window(800, 600, |w| with_pane(w, WebKind::MyComputer)), vec![]),
        ("folder-test-tiles", test_folder(800, 600, |_| {}), vec![]),
        (
            "folder-test-tiles-file-selected",
            test_folder(800, 600, |w| {
                let mut notes = file("E:\\Test Folder\\Notes.txt", false);
                notes.name = "Notes".into();
                notes.size = 3113;
                notes.modified = bevel_core::desktop_icons::local_filetime(2026, 11, 29, 19, 53);
                w.set_items(vec![notes]);
                w.view.select_only(Some(0));
                w.toggle_task_box(Section::Details);
            }),
            // Publish is greyed in Bevel95 (blue in XP): left out.
            vec![Rect::new(26, 222, 160, 30)],
        ),
        (
            "folder-taskpane-link-hot",
            window(800, 600, |w| {
                with_pane(w, WebKind::MyComputer);
                w.tasks.hot = Some(Hit::Task(Task::SystemInformation));
            }),
            vec![Rect::new(124, 168, 90, 50)],
        ),
        (
            "folder-taskpane-header-hot",
            window(800, 600, |w| {
                with_pane(w, WebKind::MyComputer);
                w.tasks.hot = Some(Hit::Header(Section::System));
            }),
            vec![],
        ),
        (
            "folder-taskpane-collapsed",
            window(800, 600, |w| {
                with_pane(w, WebKind::MyComputer);
                w.toggle_task_box(Section::System);
            }),
            vec![],
        ),
    ];
    let mut out = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("private").join("probes").join("xp-folders").join("ours");
    let _ = std::fs::create_dir_all(&out);
    for (scene, ours, masks) in scenes {
        let Some(xp) = whole(scene) else {
            println!("{scene}: no capture");
            continue;
        };
        out.push(format!("pane-{scene}.png"));
        write_png(&out, &ours);
        out.pop();
        let (n, d, m) = count(&ours, &xp, pane, &masks);
        println!("{scene}: task pane: {d} of {n} differ, at most {m}");
    }
}

/// Against the owner's XP, band by band (the captures' file area shows XP's task pane and Tiles,
/// not compared here). A hot capture has XP's pointer drawn in: reported apart.
#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn xp_folder_matches_the_owners_xp() {
    let scenes: [(&str, fn(&mut FolderWindow), Option<Rect>); 8] = [
        ("folder-mycomputer", |_| {}, None),
        ("folder-menubar-hot-file", |w| w.bar.hot_title = Some(0), Some(Rect::new(20, 40, 14, 24))),
        ("folder-toolbar-hot-up", |w| w.bar.hot_tool = Some((Tool::Up, false)), Some(Rect::new(150, 70, 30, 46))),
        ("folder-toolbar-hot-search", |w| w.bar.hot_tool = Some((Tool::Search, false)), Some(Rect::new(180, 70, 40, 46))),
        ("folder-toolbar-hot-folders", |w| w.bar.hot_tool = Some((Tool::Folders, false)), Some(Rect::new(250, 70, 40, 46))),
        ("folder-toolbar-hot-views", |w| w.bar.hot_tool = Some((Tool::Views, false)), Some(Rect::new(330, 70, 60, 46))),
        ("folder-toolbar-pressed-folders", |w| w.bar.pressed_tool = Some(Tool::Folders), Some(Rect::new(250, 70, 40, 46))),
        ("folder-toolbar-hot-go", |w| w.bar.hot_go = true, Some(Rect::new(745, 98, 50, 18))),
    ];
    let mut out = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("private").join("probes").join("xp-folders").join("ours");
    let _ = std::fs::create_dir_all(&out);
    for (scene, change, pointer) in scenes {
        let Some(xp) = whole(scene) else {
            println!("{scene}: no capture");
            continue;
        };
        let ours = window(800, 600, change);
        out.push(format!("{scene}.png"));
        write_png(&out, &ours);
        out.pop();
        let masks: Vec<Rect> = pointer.into_iter().collect();
        let bands = [
            ("menu band", Rect::new(4, 30, 792, 22)),
            ("lines", Rect::new(4, 52, 792, 2)),
            ("toolbar", Rect::new(4, 54, 792, 38)),
            ("lines", Rect::new(4, 92, 792, 2)),
            ("address band", Rect::new(4, 94, 792, 22)),
        ];
        for (name, r) in bands {
            let (n, d, m) = count(&ours, &xp, r, &masks);
            println!("{scene}: {name}: {d} of {n} differ, at most {m}");
        }
        if let Some(p) = pointer {
            let (n, d, m) = count(&ours, &xp, p, &[]);
            println!("{scene}: under the pointer: {d} of {n} differ, at most {m}");
        }
    }
}
