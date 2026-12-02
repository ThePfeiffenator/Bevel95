//! Showcase pictures of the XP style at size 2, painted by Bevel95's own code from made-up data
//! (never from anyone's screen). Not golden pictures: no test compares them, and nothing here runs
//! by default.
//!
//! Each scene is one composed XP screen at size 2 (the desktop with Bliss and its icons, a folder
//! window, the bar, the Start menu when open), cut to the scene's part and written twice with the
//! same layout, pixel for pixel:
//! - `<name>-sharp.png`: `xp_drawn = upscaled` (Bevel95's 4x masters, XP's large icons laid
//!   smooth, the larger Bliss on a screen above 800x600);
//! - `<name>-exact.png`: `xp_drawn = exact` (XP's own 1x pixels, each doubled; Bliss stretched by
//!   XP's own stretch from its 800x600).
//!
//! The parts are composed as the programs compose them on the screen: the desktop
//! (`xp_desktop::ground` and `paint`, as `desktop.rs`), the folder window as the window host draws
//! it (`luna::parts`, `with_icons`, `record`, `Scale::enlarge`, `lay_masters`, `lay_icons`, the
//! shape cut by `corner_insets`, as `kit.rs`'s paint), the bar (`xp4::record`, `xp4::upscale` or
//! `enlarge`, the program pictures at their final size by `draw_final_icon`, as `bar.rs`), the
//! Start menu (painted over black and over white, its coverage, laid premultiplied as Windows lays
//! a layered window, as `popup.rs`'s `present`). As in the programs, the pictures of today's
//! programs on the bar and in the Start menu are drawn at their final size in both ways.
//!
//! The scenes: `A-start` (a 640x480 screen whole, the Start menu open), `B-desktop` and `B-start`
//! (an 800x600 screen whole, the Start menu closed and open), `C-window` (the top of a folder
//! window on a 1024x768 screen). Each pair is checked to line up: the same size, no other offset
//! fitting better, and every letter pixel on a ground drawn alike in both the same in both.
//!
//! The two programs of today on the bar and in the Start menu are read from a folder of their own
//! (`BEVEL95_SHOWCASE_ICONS`, else `src` in the output folder): `programs.txt` (lines
//! `Title|stem`) and `<stem>-16.png`, `<stem>-256.png` (or the largest there is). Without it two
//! made-up programs with XP's own picture of a program stand in.
//!
//! Written into `BEVEL95_SHOWCASE_PICTURES` (else this build's temporary folder):
//!
//!     cargo test -p bevel-core --test showcase_pictures -- --ignored --exact write_showcase_pictures --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::desktop_icons::{Desktop, Item, Picture, ViewMode};
use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::folder::art::{DriveKind, Small};
use bevel_core::folder::menus::Nav;
use bevel_core::folder::web::{Kind as WebKind, WebFonts};
use bevel_core::folder::xp_tasks::Parent;
use bevel_core::folder::{FolderWindow, Space};
use bevel_core::kit::Form;
use bevel_core::luna;
use bevel_core::paint::{self, Bar, LiveIcon, MenuStyle, Task, TaskState};
use bevel_core::scale::Scale;
use bevel_core::text::{Font, Fonts};
use bevel_core::theme::{Era, WINXP};

/// Size 2: every scene is drawn at it.
const SIZE: i32 = 2;
const CLOCK: &str = "9:41 AM";
const WIDEST: &str = "12:00 AM";
/// The folders at the root of today's C: (Windows 10 and 11): XP had no PerfLogs, Program Files
/// (x86) or Users (its root held Documents and Settings).
const ROOT: [&str; 5] = ["PerfLogs", "Program Files", "Program Files (x86)", "Users", "Windows"];

thread_local! {
    /// While set, the letters have no ink (the same sizes and places): the alignment check paints
    /// a scene with and without them to find every pixel the letters draw.
    static INKLESS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn letters(bold: bool) -> Font {
    let font = bevel_core::text::stored(WINXP.font_face, WINXP.font_px, bold).expect("the stored letters");
    if !INKLESS.with(std::cell::Cell::get) {
        return font;
    }
    let glyphs =
        font.glyphs().iter().map(|g| bevel_core::text::Glyph { ink: vec![false; g.ink.len()], ..g.clone() }).collect();
    Font::new(font.name.clone(), font.bold, font.height, font.ascent, glyphs)
        .expect("the same letters without ink")
        .with_overhang(font.overhang)
}

fn png_bytes(fb: &Framebuffer) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    bytes
}

/// A PNG file as an `Icon` (straight alpha), `None` when it cannot be read.
fn read_icon(path: &Path) -> Option<Icon> {
    let file = BufReader::new(File::open(path).ok()?);
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let step = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        _ => return None,
    };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| {
            let a = if step == 4 { u32::from(c[3]) } else { 255 };
            a << 24 | u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2])
        })
        .collect();
    Some(Icon { width: info.width as i32, height: info.height as i32, pixels })
}

/// A program of today: its window's title, its 16x16 (the window's small icon) and its largest
/// picture (what the bar and the Start menu bring down to the box's size above size 1).
struct Program {
    title: String,
    small: Icon,
    largest: Icon,
}

fn icons_dir() -> PathBuf {
    match std::env::var_os("BEVEL95_SHOWCASE_ICONS") {
        Some(dir) => PathBuf::from(dir),
        None => out_dir().join("src"),
    }
}

fn programs() -> Vec<Program> {
    let dir = icons_dir();
    let listed: Vec<Program> = std::fs::read_to_string(dir.join("programs.txt"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (title, stem) = line.trim().split_once('|')?;
            let small = read_icon(&dir.join(format!("{stem}-16.png")))?;
            let largest = [256, 48, 32].iter().find_map(|n| read_icon(&dir.join(format!("{stem}-{n}.png"))))?;
            Some(Program { title: title.to_string(), small, largest })
        })
        .collect();
    if listed.len() >= 2 {
        return listed;
    }
    println!("no programs in {}: two made-up ones with XP's own picture of a program", dir.display());
    let xp = bevel_core::xp_start::default_program_icon();
    ["Notes", "Chat"]
        .iter()
        .map(|t| Program { title: t.to_string(), small: xp.downscaled(16), largest: xp.clone() })
        .collect()
}

/// The folder window "Local Disk (C:)": today's root folders in Tiles, XP's task pane (the drive's
/// Details box opened, as a person may leave it), `outer` its size with XP's frame.
fn folder_form(outer: (i32, i32), active: bool, fonts: &Fonts) -> FolderWindow {
    let name = "Local Disk (C:)";
    let drive = bevel_core::folder::art::small_in(Era::Win2000, true, Small::Drive(DriveKind::Fixed));
    let listed = bevel_core::folder::art::listed_in(Era::Win2000, true, Small::Drive(DriveKind::Fixed));
    let mut w = FolderWindow::new(Era::Win2000, name, drive.clone(), true, (outer.0, outer.1 - luna::TALLER));
    w.set_xp(true);
    w.layout(fonts);
    w.show_place(name, drive, true, "C:\\", listed);
    w.set_nav(Nav { back: true, up: true, ..Nav::default() });
    w.tasks.parent = Some(("My Computer".into(), Parent::MyComputer));
    w.tasks.drive = Some(DriveKind::Fixed);
    w.tasks.printable = Some(|n| n.to_lowercase().ends_with(".txt"));
    w.web.fonts = Some(std::sync::Arc::new(WebFonts {
        body: fonts.regular.clone(),
        bold: fonts.bold.clone(),
        title: fonts.bold.clone(),
    }));
    let space = Space { free: 312 << 30, capacity: 476 << 30 };
    w.set_web_known(WebKind::Drive, None, Some(space));
    // XP's status bar is off by default.
    w.status_bar = false;
    w.set_web(true);
    let item = |n: &str| Item {
        id: format!("C:\\{n}"),
        name: n.to_string(),
        picture: Picture::Folder,
        shortcut: false,
        folder: true,
        type_name: "File Folder".into(),
        size: 0,
        modified: 0,
    };
    w.set_items(ROOT.iter().map(|n| item(n)).collect());
    w.spaces.insert("C:\\".into(), space);
    w.disk_free = Some(space.free);
    w.set_view_mode(ViewMode::Tiles);
    w.set_active(active);
    w.layout(fonts);
    w
}

/// The folder window drawn at `SIZE` as the window host draws it (`kit.rs`'s paint) and the shape
/// it is cut to: each top row's (left, right) screen pixels left out.
fn folder_window(outer: (i32, i32), active: bool, upscaled: bool) -> (Framebuffer, Vec<(i32, i32)>) {
    luna::set_upscaled(upscaled);
    luna::use_folder_masters();
    let scale = Scale::whole(SIZE);
    let (regular, bold) = (letters(false), letters(true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let form = folder_form(outer, active, &fonts);
    let (cw, chh) = form.size_now();
    let mut fb = Framebuffer::new(cw, chh, 0);
    let ((((), recs), icons), form_ops) =
        luna::parts(upscaled, || luna::with_icons(SIZE, || luna::record(|| form.paint(&mut fb, &WINXP, &fonts))));
    let rec = luna::window_frame(recs, (cw, chh)).expect("the frame was recorded");
    let taller = rec.taller();
    let mut framed = Framebuffer::new(cw, chh + taller, 0);
    framed.blit(&fb, 0, taller);
    let mut ops: Vec<luna::Op> = form_ops.into_iter().map(|op| op.moved(0, taller)).collect();
    let (frame_ops, frame_icons) = luna::with_icons(SIZE, || luna::paint(&mut framed, &rec, None, &regular));
    ops.extend(frame_ops);
    let mut big = scale.enlarge(&framed);
    if upscaled && !ops.is_empty() {
        luna::lay_masters(&mut big, &framed, &ops, scale);
    }
    luna::lay_icons(&mut big, &icons, SIZE, (0, taller));
    luna::lay_icons(&mut big, &frame_icons, SIZE, (0, 0));
    (big, luna::corner_insets(scale))
}

/// XP's bar `width` wide (1x) at `SIZE`: the programs' buttons and the folder's (in front unless
/// the Start menu is open), Bevel95's own network and speaker pictures, the clock.
fn bar(width: i32, upscaled: bool, menu_open: bool, programs: &[Program]) -> Framebuffer {
    use bevel_core::status::{self, Network};
    let theme = &WINXP;
    let (regular, bold) = (letters(false), letters(true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let scale = Scale::whole(SIZE);
    let mut tasks: Vec<Task> = programs
        .iter()
        .map(|p| Task { title: p.title.clone(), icon: Some(p.small.clone()), state: TaskState::Normal })
        .collect();
    tasks.push(Task {
        title: "Local Disk (C:)".into(),
        icon: Some(bevel_core::folder::art::small_in(Era::Win2000, true, Small::Drive(DriveKind::Fixed))),
        // (the Start menu takes the focus: no window is in front while it is open)
        state: if menu_open { TaskState::Normal } else { TaskState::Active },
    });
    let net = Network { connected: true, ..Network::default() };
    let mut state = Bar {
        start_pressed: menu_open,
        tasks,
        tray: vec![Some(status::network_icon(Era::Win2000, &net)), Some(bevel_core::icons::speaker(false))],
        clock: CLOCK.into(),
        clock_widest: WIDEST.into(),
        ..Bar::default()
    };
    // The programs' pictures at their final size (`bar.rs`'s `final_pictures`: the program file's
    // largest brought down to the box); the folder window's is XP's own and stays as painted.
    let mut finals = Vec::new();
    for (which, r) in paint::live_icon_boxes(theme, &fonts, width, &state) {
        let LiveIcon::Task(t) = which else { continue };
        let side = scale.rect(r).w;
        if let Some(p) = programs.get(t).filter(|p| p.largest.width >= side) {
            state.drawn_later.push(which);
            finals.push((r, p.largest.downscaled(side)));
        }
    }
    let mut fb = Framebuffer::new(width, theme.bar.height, 0);
    let (_, ops) = bevel_core::xp4::record(|| paint::paint_bar(&mut fb, theme, &fonts, &state));
    let mut screen = if upscaled { bevel_core::xp4::upscale(&fb, &ops, scale) } else { scale.enlarge(&fb) };
    for (r, icon) in &finals {
        assert!(paint::draw_final_icon(&mut screen, scale, *r, icon));
    }
    screen
}

/// XP's Start menu for a room `room` rows high (1x), at `SIZE`, as the layered window shows it:
/// premultiplied pixels (`popup.rs`'s `present`: painted over black and over white).
fn start_menu(room: i32, upscaled: bool, programs: &[Program]) -> Framebuffer {
    let theme = &WINXP;
    let (regular, bold) = (letters(false), letters(true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let scale = Scale::whole(SIZE);
    // The programs started most often (made up: the two programs of today); no Quick Launch
    // shortcuts pinned. Their 1x pictures: the shell's 16x16 doubled (`popup.rs`'s `doubled`).
    let doubled = |i: &Icon| {
        let pixels = (0..32 * 32).map(|k| i.pixels[((k / 32 / 2) * i.width + (k % 32) / 2) as usize]).collect();
        Icon { width: 32, height: 32, pixels }
    };
    let often: Vec<(String, Option<Icon>)> =
        programs.iter().map(|p| (p.title.clone(), Some(doubled(&p.small)))).collect();
    let mut menu = bevel_core::xp_start::menu_in("User", &[], &often, room);
    let layout = bevel_core::xp_start::layout(&menu);
    // `start_finals`: each program row's picture at its final size, taken out of the 1x painting.
    let mut finals = Vec::new();
    for (i, r) in bevel_core::xp_start::live_icon_boxes(&menu, &layout) {
        let Some(bevel_core::xp_start::Item::Often(j)) = bevel_core::xp_start::item_at(&menu, i) else { continue };
        let side = scale.rect(r).w;
        if let Some(p) = programs.get(j).filter(|p| p.largest.width >= side) {
            menu.entries[i].icon = None;
            finals.push((r, p.largest.downscaled(side)));
        }
    }
    let render = |back: u32| {
        let under = Framebuffer::new(layout.width, layout.height, back);
        let mut fb = under.clone();
        let ((), ops) =
            bevel_core::xp4::record(|| paint::paint_menu(&mut fb, theme, &fonts, &menu, MenuStyle::XpStart, &layout));
        let mut big = if upscaled { bevel_core::xp4::upscale_on(&fb, &under, &ops, scale) } else { scale.enlarge(&fb) };
        for (r, icon) in &finals {
            paint::draw_final_icon(&mut big, scale, *r, icon);
        }
        big
    };
    let black = render(0xFF00_0000);
    let white = render(0xFFFF_FFFF);
    let coverage = bevel_core::fb::coverage(&black, &white);
    Framebuffer { width: black.width, height: black.height, pixels: bevel_core::fb::premultiplied(&black, &coverage) }
}

/// One XP screen `screen` (1x) at `SIZE`: Bliss and the desktop's icons, the folder window at
/// `window` (its place and outer size, 1x), the bar, the Start menu when `menu_open`.
fn compose(screen: (i32, i32), window: Rect, menu_open: bool, upscaled: bool, programs: &[Program]) -> Framebuffer {
    let scale = Scale::whole(SIZE);
    let bar_h = WINXP.bar.height;
    let (w, h) = (scale.len(screen.0), scale.len(screen.1));
    // The desktop (`desktop.rs`): its ground made once for the screen, every icon painted over it.
    let ground = bevel_core::xp_desktop::ground(w, h, &[], upscaled);
    let mut out = ground.clone();
    let mut d = Desktop::new_xp(Rect::new(0, 0, screen.0, screen.1 - bar_h));
    d.show_internet(true);
    bevel_core::xp_desktop::paint(
        &mut out,
        &ground,
        &d,
        &WINXP,
        &letters(false),
        scale,
        upscaled,
        Rect::new(0, 0, screen.0, screen.1),
    );
    // The folder window, its top corners cut (what is behind shows there).
    let (big, insets) = folder_window((window.w, window.h), !menu_open, upscaled);
    let (wx, wy) = (scale.len(window.x), scale.len(window.y));
    for y in 0..big.height {
        let (l, r) = insets.get(y as usize).copied().unwrap_or((0, 0));
        for x in l..big.width - r {
            out.set(wx + x, wy + y, big.get(x, y));
        }
    }
    // The bar along the bottom.
    out.blit(&bar(screen.0, upscaled, menu_open, programs), 0, scale.len(screen.1 - bar_h));
    if menu_open {
        let room = screen.1 - bar_h;
        let menu = start_menu(room, upscaled, programs);
        // (`layout::place_start_menu`: its left at the Start button's, its bottom on the bar)
        let top = scale.len(room) - menu.height;
        for y in 0..menu.height {
            for x in 0..menu.width {
                out.over_premultiplied(x, top + y, menu.get(x, y));
            }
        }
    }
    out
}

/// The part `r` (1x) of a screen drawn at `SIZE`.
fn cut(fb: &Framebuffer, r: Rect) -> Framebuffer {
    let s = Scale::whole(SIZE).rect(r);
    let mut out = Framebuffer::new(s.w, s.h, 0);
    out.blit_part(fb, s, 0, 0);
    out
}

/// How the twins line up, from the letters (which both ways draw from the same 1x pixels): a
/// letter pixel is one the letters draw (the scene painted with and without their ink, `INKLESS`,
/// each way). Returns [on the same ground in both twins, on a ground drawn differently (the
/// desktop's labels on the two Blisses, whose shadow is blended with it; letters on parts redrawn
/// from masters)], each (letter pixels, of them different in the twins), and the offset at which
/// most pixels of the twins agree.
fn alignment(
    sharp: &Framebuffer,
    exact: &Framebuffer,
    sharp_bare: &Framebuffer,
    exact_bare: &Framebuffer,
) -> ([(usize, usize); 2], (i32, i32)) {
    assert_eq!((sharp.width, sharp.height), (exact.width, exact.height), "the twins the same size");
    let mut counts = [(0, 0); 2];
    for y in 0..exact.height {
        for x in 0..exact.width {
            if exact_bare.get(x, y) == exact.get(x, y) && sharp_bare.get(x, y) == sharp.get(x, y) {
                continue;
            }
            let k = usize::from(sharp_bare.get(x, y) != exact_bare.get(x, y));
            counts[k].0 += 1;
            if sharp.get(x, y) != exact.get(x, y) {
                counts[k].1 += 1;
            }
        }
    }
    let mut best = ((0, 0), 0usize);
    for dy in -2..=2 {
        for dx in -2..=2 {
            let mut agree = 0;
            for y in (8..exact.height - 8).step_by(3) {
                for x in (8..exact.width - 8).step_by(3) {
                    if sharp.get(x + dx, y + dy) == exact.get(x, y) {
                        agree += 1;
                    }
                }
            }
            if agree > best.1 {
                best = ((dx, dy), agree);
            }
        }
    }
    (counts, best.0)
}

fn out_dir() -> PathBuf {
    match std::env::var_os("BEVEL95_SHOWCASE_PICTURES") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("showcase-pictures"),
    }
}

/// Writes every scene's twins (see the module's notes) and prints how they line up.
#[test]
#[ignore = "writes the showcase pictures into BEVEL95_SHOWCASE_PICTURES (else the build's temporary folder); run it on request"]
fn write_showcase_pictures() {
    let dir = out_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let programs = programs();
    // (scene, screen at 1x, the folder window's place and size, the Start menu open, the part cut)
    type Scene<'a> = (&'a str, (i32, i32), Rect, bool, Rect);
    let scenes: [Scene; 4] = [
        // A: a 640x480 screen whole (the XP Start menu is 478 rows: it and the bar fit no smaller
        // part of a larger screen), the window at the right running off the screen's edge.
        ("A-start", (640, 480), Rect::new(400, 12, 580, 300), true, Rect::new(0, 0, 640, 480)),
        // B: an 800x600 screen whole, the Start menu closed and open.
        ("B-desktop", (800, 600), Rect::new(112, 28, 580, 440), false, Rect::new(0, 0, 800, 600)),
        ("B-start", (800, 600), Rect::new(112, 28, 580, 440), true, Rect::new(0, 0, 800, 600)),
        // C: a taller window on a 1024x768 screen, its top (the caption, the menu bar with the
        // flag, the toolbar, the address bar with Go, the pane, the folders) with a little of Bliss
        // around it.
        ("C-window", (1024, 768), Rect::new(120, 40, 600, 620), false, Rect::new(96, 16, 640, 480)),
    ];
    for (name, screen, window, menu_open, part) in scenes {
        let sharp = cut(&compose(screen, window, menu_open, true, &programs), part);
        let exact = cut(&compose(screen, window, menu_open, false, &programs), part);
        INKLESS.with(|i| i.set(true));
        let sharp_bare = cut(&compose(screen, window, menu_open, true, &programs), part);
        let exact_bare = cut(&compose(screen, window, menu_open, false, &programs), part);
        INKLESS.with(|i| i.set(false));
        let ([(on_same, differ), (on_bliss, differ_bliss)], offset) =
            alignment(&sharp, &exact, &sharp_bare, &exact_bare);
        let same = sharp.pixels.iter().zip(&exact.pixels).filter(|(a, b)| a == b).count();
        println!(
            "{name}: {} x {} (both); letter pixels on the same ground {on_same}, different in the twins {differ}; on a ground drawn differently {on_bliss}, different {differ_bliss}; pixels equal in both {same} of {}; best offset {offset:?}",
            sharp.width,
            sharp.height,
            sharp.pixels.len()
        );
        assert_eq!((sharp.width, sharp.height), (exact.width, exact.height), "{name}: the twins the same size");
        assert_eq!(offset, (0, 0), "{name}: the twins line up");
        assert_eq!(differ, 0, "{name}: every letter where the other twin has it");
        for (way, fb) in [("sharp", &sharp), ("exact", &exact)] {
            let file = format!("{name}-{way}.png");
            std::fs::write(dir.join(&file), png_bytes(fb)).unwrap_or_else(|e| panic!("{file}: {e}"));
        }
    }
    println!("wrote {} pictures into {}", scenes.len() * 2, dir.display());
}
