//! Windows XP's window frame (Luna) around a Bevel95 window (`bevel_core::luna`, XP folder windows): its
//! golden pictures (`tests/golden/winxp-frame-*.png`, written only by the ignored
//! `write_xp_frame_goldens`), and the comparison with the owner's XP Reference PC (ignored: it
//! needs the private captures, `private/probes/xp-folders/whole/*.png`, each window cut alone):
//!
//!     cargo test -p bevel-core --test xp_frame -- --ignored --nocapture xp_frame_matches

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::luna::{self, Kind, Record, TALLER};
use bevel_core::text::Fonts;
use bevel_core::theme::WINXP;
use bevel_core::window::{self, ButtonLook, Frame, TitleButton};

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

/// A classic sizable window `w` x `h` (the classic picture, `TALLER` rows shorter than XP's
/// window), its contents a plain white area, framed by XP's frame. `hot`: the button under the
/// pointer; `pressed`: the one held.
#[allow(clippy::too_many_arguments)] // a scene's facts, each one a test varies
fn sizable(w: i32, h: i32, title: &str, icon: &Icon, active: bool, maximized: bool, hot: Option<TitleButton>, pressed: Option<TitleButton>) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut classic = Framebuffer::new(w, h - TALLER, 0xFFFF_FFFF);
    let ((), recs) = luna::record(|| window::paint_sizable_frame(&mut classic, &WINXP, &f, WINXP.era, title, icon, active, pressed, maximized));
    let rec = luna::window_frame(recs, (classic.width, classic.height)).expect("the frame was recorded");
    framed(&classic, &rec, hot)
}

/// A classic dialog `w` x `h` with "?" and "X" (Folder Options), framed by XP's frame.
fn dialog(w: i32, h: i32, title: &str, active: bool, hot: Option<TitleButton>) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut classic = Framebuffer::new(w, h - TALLER, 0xFFEC_E9D8);
    let buttons = [TitleButton::Help, TitleButton::Close]
        .map(|button| ButtonLook { button, rect: window::title_button_rect(w, button), pressed: false, enabled: true });
    let frame = Frame { era: WINXP.era, title, icon: None, active, buttons: &buttons };
    let ((), recs) = luna::record(|| window::paint_frame(&mut classic, &WINXP, &f, &frame));
    let rec = luna::window_frame(recs, (classic.width, classic.height)).expect("the frame was recorded");
    framed(&classic, &rec, hot)
}

/// A classic fixed program window `w` x `h` with a menu bar (Minesweeper's: Game, Help; its
/// Maximize greyed), framed by XP's frame and menu bar (8 rows taller). `open`: the title shown
/// open.
fn program(w: i32, h: i32, icon: &Icon, active: bool, open: Option<usize>) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut classic = Framebuffer::new(w, h - TALLER - 1, 0xFFC0_C0C0);
    let buttons = [TitleButton::Minimize, TitleButton::Maximize, TitleButton::Close].map(|button| ButtonLook {
        button,
        rect: window::title_button_rect(w, button),
        pressed: false,
        enabled: button != TitleButton::Maximize,
    });
    let titles = ["&Game", "&Help"];
    let rects = window::menu_bar_layout(&f, &titles);
    let looks: Vec<_> = (0..2).map(|i| if open == Some(i) { window::TitleLook::Chosen } else { window::TitleLook::Plain }).collect();
    let ((), recs) = luna::record(|| {
        window::paint_frame(&mut classic, &WINXP, &f, &Frame { era: WINXP.era, title: "Minesweeper", icon: Some(icon), active, buttons: &buttons });
        window::paint_menu_bar(&mut classic, &WINXP, &f, WINXP.era, &titles, &rects, &looks, false, active);
    });
    let rec = luna::window_frame(recs, (classic.width, classic.height)).expect("the frame was recorded");
    assert_eq!(rec.taller(), TALLER + 1);
    framed(&classic, &rec, None)
}

/// XP's folder View menu as a flat menu (`theme::WINXP_MENUS`); `hover`: the entry under the
/// pointer.
fn view_menu(hover: Option<usize>) -> Framebuffer {
    use bevel_core::paint::{self, Mark, Menu, MenuEntry, MenuStyle};
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut entries = vec![
        MenuEntry::submenu("Toolbars", None),
        MenuEntry::item("Status Bar", None),
        MenuEntry::submenu("Explorer Bar", None),
        MenuEntry::separator(),
    ];
    for v in ["Thumbnails", "Tiles", "Icons", "List", "Details"] {
        let mut e = MenuEntry::item(v, None);
        if v == "Tiles" {
            e.mark = Some(Mark::Bullet);
        }
        entries.push(e);
    }
    entries.extend([
        MenuEntry::separator(),
        MenuEntry::submenu("Arrange Icons by", None),
        MenuEntry::separator(),
        MenuEntry::item("Choose Details...", None),
        MenuEntry::submenu("Go To", None),
        MenuEntry::item("Refresh", None),
    ]);
    let mut menu = Menu::new(entries);
    menu.hover = hover;
    let theme = &bevel_core::theme::WINXP_MENUS;
    let layout = paint::layout_menu(theme, &f, &menu, MenuStyle::Popup, 600);
    let mut fb = Framebuffer::new(layout.width, layout.height, 0);
    paint::paint_menu(&mut fb, theme, &f, &menu, MenuStyle::Popup, &layout);
    fb
}

fn framed(classic: &Framebuffer, rec: &Record, hot: Option<TitleButton>) -> Framebuffer {
    let mut out = Framebuffer::new(classic.width, classic.height + rec.taller(), 0);
    out.blit(classic, 0, rec.taller());
    luna::paint(&mut out, rec, hot, &fonts().0);
    out
}

fn my_computer() -> Icon {
    bevel_core::xp4::menu_icon(4, 16)
}

fn goldens() -> Vec<(&'static str, Framebuffer)> {
    let icon = my_computer();
    let s = |active, maximized, hot, pressed| sizable(320, 120, "My Computer", &icon, active, maximized, hot, pressed);
    vec![
        ("winxp-frame-active", s(true, false, None, None)),
        ("winxp-frame-inactive", s(false, false, None, None)),
        ("winxp-frame-maximized", s(true, true, None, None)),
        ("winxp-frame-minimize-hot", s(true, false, Some(TitleButton::Minimize), None)),
        ("winxp-frame-maximize-hot", s(true, false, Some(TitleButton::Maximize), None)),
        ("winxp-frame-close-hot", s(true, false, Some(TitleButton::Close), None)),
        ("winxp-frame-close-pressed", s(true, false, Some(TitleButton::Close), Some(TitleButton::Close))),
        ("winxp-frame-minimize-pressed", s(true, false, Some(TitleButton::Minimize), Some(TitleButton::Minimize))),
        ("winxp-frame-inactive-close-hot", s(false, false, Some(TitleButton::Close), None)),
        ("winxp-frame-dialog", dialog(260, 90, "Folder Options", true, None)),
        ("winxp-frame-dialog-inactive", dialog(260, 90, "Folder Options", false, None)),
        ("winxp-frame-program-menu-bar", program(170, 259, &icon, true, None)),
        ("winxp-frame-program-menu-open", program(170, 259, &icon, true, Some(0))),
        ("winxp-frame-program-inactive", program(170, 259, &icon, false, None)),
        ("winxp-flat-menu", view_menu(None)),
        ("winxp-flat-menu-hot", view_menu(Some(5))),
        (
            "winxp-frame-long-title",
            sizable(200, 80, "A title much too long for its window's caption", &icon, true, false, None, None),
        ),
    ]
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(format!("{name}.png"))
}

#[test]
fn xp_frame_golden_images_match() {
    for (name, image) in goldens() {
        let path = golden_path(name);
        assert!(path.exists(), "{name} missing; `cargo test -p bevel-core --test xp_frame -- --ignored write_xp_frame_goldens` writes it");
        let expected = read_png(&path);
        let differ = expected.pixels.iter().zip(&image.pixels).filter(|(a, b)| (*a ^ *b) & 0xFF_FFFF != 0).count();
        if (expected.width, expected.height) != (image.width, image.height) || differ > 0 {
            write_png(&path.with_extension("actual.png"), &image);
            panic!("{name}: {differ} pixels differ");
        }
    }
}

#[test]
#[ignore = "writes tests/golden/winxp-frame-*.png (only these); run it on request"]
fn write_xp_frame_goldens() {
    for (name, image) in goldens() {
        write_png(&golden_path(name), &image);
        println!("wrote {}", golden_path(name).display());
    }
}

/// XP's geometry, measured: the buttons at 727, 750 and 773 in an 800-wide window, rows 6 to 26; a
/// dialog's "?" and "X" at 337 and 360 in a 386-wide one, rows 5 to 25; the caption 30, 29 and 26
/// rows; a press on XP's caption goes to the classic caption (a button's middle for a button).
#[test]
fn xp_frame_geometry() {
    assert_eq!(luna::button_rect(Kind::Sizable, 800, 0), Rect::new(773, 6, 21, 21));
    assert_eq!(luna::button_rect(Kind::Sizable, 800, 1), Rect::new(750, 6, 21, 21));
    assert_eq!(luna::button_rect(Kind::Sizable, 800, 2), Rect::new(727, 6, 21, 21));
    assert_eq!(luna::button_rect(Kind::Fixed, 386, 1), Rect::new(337, 5, 21, 21));
    assert_eq!(luna::button_rect(Kind::Fixed, 386, 0), Rect::new(360, 5, 21, 21));
    assert_eq!((Kind::Sizable.caption_h(), Kind::Fixed.caption_h(), Kind::Maximized.caption_h()), (30, 29, 26));
    let icon = my_computer();
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut classic = Framebuffer::new(800, 593, 0);
    let ((), recs) = luna::record(|| window::paint_sizable_frame(&mut classic, &WINXP, &f, WINXP.era, "My Computer", &icon, true, None, false));
    let rec = luna::window_frame(recs, (800, 593)).unwrap();
    // XP's Close (773..793, rows 6..26 of the window: classic rows -1..19) goes to the classic Close.
    let close = rec.buttons.iter().find(|b| b.button == TitleButton::Close).unwrap().rect;
    assert_eq!(luna::classic_point(&rec, 780, 10), (close.x + close.w / 2, close.y + close.h / 2));
    // The title goes to the classic caption's middle row, left of the classic buttons.
    let first = rec.buttons.iter().map(|b| b.rect.x).min().unwrap();
    assert_eq!(luna::classic_point(&rec, 100, -5), (100, 13));
    assert_eq!(luna::classic_point(&rec, 748, 2).0, first - 3, "between XP's buttons: the caption");
    assert!(luna::in_caption(&rec, 22) && !luna::in_caption(&rec, 23), "the contents start where the classic ones did");
    // A classic painting outside a recording notes nothing.
    window::paint_sizable_frame(&mut classic, &WINXP, &f, WINXP.era, "x", &icon, true, None, false);
    assert_eq!(luna::record(|| ()).1.len(), 0);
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

/// The corners XP cuts (the desktop shows there).
fn corners(w: i32) -> Vec<Rect> {
    luna::CORNER.iter().enumerate().flat_map(|(y, &i)| [Rect::new(0, y as i32, i, 1), Rect::new(w - i, y as i32, i, 1)]).collect()
}

/// Against the owner's XP: each part's differing pixels. The caption icon is reported apart (XP's
/// own icon from the Start menu's set, `xp4::menu_icon`), and so is the pointer's place in the
/// captures of a button under it (the pointer is drawn into those captures).
#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn xp_frame_matches_the_owners_xp() {
    let icon = my_computer();
    let mut worst = 0;
    type Scene<'a> = (&'a str, bool, bool, Option<TitleButton>, Option<TitleButton>);
    let scenes: [Scene; 7] = [
        ("folder-mycomputer", true, false, None, None),
        ("folder-mycomputer-inactive", false, false, None, None),
        ("folder-mycomputer-maximized", true, true, None, None),
        ("folder-min-hot", true, false, Some(TitleButton::Minimize), None),
        ("folder-max-hot", true, false, Some(TitleButton::Maximize), None),
        ("folder-close-hot", true, false, Some(TitleButton::Close), None),
        ("folder-close-pressed", true, false, Some(TitleButton::Close), Some(TitleButton::Close)),
    ];
    for (scene, active, maximized, hot, pressed) in scenes {
        let Some(xp) = whole(scene) else {
            println!("{scene}: no capture");
            continue;
        };
        let (w, h) = if maximized { (1024, 746 - 8) } else { (xp.width, xp.height) };
        let ours = sizable(w, h, "My Computer", &icon, active, maximized, hot, pressed);
        let kind = if maximized { Kind::Maximized } else { Kind::Sizable };
        let f = kind.frame();
        let ch = kind.caption_h();
        let icon_box = Rect::new(f + 2, f + 4, 16, 16);
        let text_box = Rect::new(f + 20, f + 6, 100, 15);
        let buttons = Rect::new(w - f - 2 - 3 * 23 + 2, f + 2, 3 * 23 - 2, 21);
        // The pointer in a capture of a button under it (its arrow over the button's lower right).
        let pointer: Vec<Rect> = hot.map(|b| {
            let i = match b { TitleButton::Close => 0, TitleButton::Maximize => 1, _ => 2 };
            let r = luna::button_rect(kind, w, i);
            // its arrow from about the button's middle, its tooltip below it
            Rect::new(r.x + 7, r.y + 7, 60, 60)
        }).into_iter().collect();
        let mut masks = corners(w);
        masks.extend(pointer.iter().copied());
        let caption = count(&ours, &xp, Rect::new(0, 0, w, ch), &[masks.clone(), vec![icon_box, text_box, buttons]].concat());
        let text = count(&ours, &xp, text_box, &masks);
        let icon_c = count(&ours, &xp, icon_box, &masks);
        let btn = count(&ours, &xp, buttons, &masks);
        let sides = if f > 0 { count(&ours, &xp, Rect::new(0, ch, f, h - ch - f), &[]).1 + count(&ours, &xp, Rect::new(w - f, ch, f, h - ch - f), &[]).1 } else { 0 };
        let sides_max = if f > 0 { count(&ours, &xp, Rect::new(0, ch, f, h - ch - f), &[]).2.max(count(&ours, &xp, Rect::new(w - f, ch, f, h - ch - f), &[]).2) } else { 0 };
        let bottom = if f > 0 { count(&ours, &xp, Rect::new(0, h - f, w, f), &[]) } else { (0, 0, 0) };
        println!(
            "{scene}: caption {}/{} (max {}), title {}/{} (max {}), icon {}/{} (max {}), buttons {}/{} (max {}), sides {} (max {}), bottom {}/{} (max {})",
            caption.1, caption.0, caption.2, text.1, text.0, text.2, icon_c.1, icon_c.0, icon_c.2, btn.1, btn.0, btn.2, sides, sides_max, bottom.1, bottom.0, bottom.2
        );
        if std::env::var("BEVEL95_KEEP").is_ok() {
            write_png(&std::env::temp_dir().join(format!("ours-{scene}.png")), &ours);
            if let Some(b) = hot {
                let i = match b { TitleButton::Close => 0, TitleButton::Maximize => 1, _ => 2 };
                let r = luna::button_rect(kind, w, i);
                for y in r.y..r.bottom() {
                    let row: String = (r.x..r.right()).map(|x| if ours.get(x, y) == xp.get(x, y) { '.' } else { '#' }).collect();
                    println!("{scene} {y:2} {row}");
                }
            }
            if scene == "folder-mycomputer" {
                // The shadow alone (no text over it): its share against XP's level.
                let font = bevel_core::text::xp_caption();
                let mut white = Framebuffer::new(w, 40, 0xFF00_0000);
                font.draw(&mut white, 26, 8, "My Computer", 0xFFFF_FFFF);
                let mut seen = std::collections::BTreeMap::<u32, Vec<(u32, u32)>>::new();
                let blank = sizable(w, h, "", &icon, active, maximized, hot, pressed);
                for y in 8..30 {
                    for x in 26..110 {
                        let (t, s) = (white.get(x, y) & 0xFF, white.get(x - 1, y - 1) & 0xFF);
                        if t != 0 || s == 0 {
                            continue;
                        }
                        seen.entry(s).or_default().push((blank.get(x, y), xp.get(x, y)));
                    }
                }
                // Green and blue only (the shadow is darker there; red is lighter, at the share).
                let blend = |back: u32, a: u32| {
                    let a = a + 1;
                    let mix = |s: u32| ((((back >> s) & 255) * (256 - a) + ((0x0A1883 >> s) & 255) * a) >> 8) << s;
                    mix(8) | mix(0)
                };
                for (s, px) in seen {
                    let best = (0..256u32).max_by_key(|&a| px.iter().filter(|(b, o)| blend(*b, a) == *o & 0xFFFF).count()).unwrap();
                    let hits = px.iter().filter(|(b, o)| blend(*b, best) == *o & 0xFFFF).count();
                    let range: Vec<u32> = (0..256u32).filter(|&a| px.iter().filter(|(b, o)| blend(*b, a) == *o & 0xFFFF).count() == hits).collect();
                    println!("shadow share {s}: {best} ({hits} of {}) range {:?}..{:?}", px.len(), range.first(), range.last());
                }
            }
        }
        worst = worst.max(caption.1 + text.1 + btn.1);
    }
    // XP's flat menu: the folder window's View menu (`menu-view`, 127x237 and its shadow).
    if let Some(xp) = whole("menu-view") {
        let ours = view_menu(None);
        let c = count(&ours, &xp, Rect::new(0, 0, 127, 237), &[]);
        println!("menu-view: size {}x{} (XP 127x237), {}/{} differ (max {})", ours.width, ours.height, c.1, c.0, c.2);
    }
    // A fixed program window with a menu bar (the XP programs' survey: Minesweeper, 170x259).
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("probes").join("xp-programs").join("whole")).find(|d| d.exists());
    for (scene, open) in [("mine-new", None), ("mine-menu-game", Some(0))] {
        let Some(xp) = programs.as_ref().map(|d| read_png(&d.join(format!("{scene}.png")))) else { break };
        let ours = program(170, 259, &icon, true, open);
        let masks = [corners(170), vec![Rect::new(3, 7, 18, 18)]].concat();
        let caption = count(&ours, &xp, Rect::new(0, 0, 170, 29), &[masks.clone(), vec![Rect::new(20, 5, 75, 21)]].concat());
        let title = count(&ours, &xp, Rect::new(20, 5, 75, 21), &masks);
        let bar = count(&ours, &xp, Rect::new(3, 29, 164, 20), &[]);
        let bar19 = count(&ours, &xp, Rect::new(3, 29, 164, 19), &[]);
        println!("{scene}: the menu bar's 19 rows alone {}/{} (max {})", bar19.1, bar19.0, bar19.2);
        let sides = count(&ours, &xp, Rect::new(0, 49, 3, 207), &[]);
        println!("{scene}: caption {}/{} (max {}), title {}/{} (max {}), menu bar and white row {}/{} (max {}), left side {}/{}", caption.1, caption.0, caption.2, title.1, title.0, title.2, bar.1, bar.0, bar.2, sides.1, sides.0);
    }
    if let Some(xp) = whole("folder-options-general") {
        let ours = dialog(xp.width, xp.height, "Folder Options", true, None);
        let masks = corners(xp.width);
        let (title, buttons) = (Rect::new(5, 5, 120, 21), Rect::new(xp.width - 50, 5, 45, 21));
        let caption = count(&ours, &xp, Rect::new(0, 0, xp.width, 29), &[masks.clone(), vec![title, buttons]].concat());
        let t = count(&ours, &xp, title, &masks);
        let b = count(&ours, &xp, buttons, &masks);
        println!("folder-options-general: title {}/{} (max {}), buttons {}/{} (max {})", t.1, t.0, t.2, b.1, b.0, b.2);
        let sides = count(&ours, &xp, Rect::new(0, 29, 3, xp.height - 32), &[]);
        let bottom = count(&ours, &xp, Rect::new(0, xp.height - 3, xp.width, 3), &[]);
        println!("folder-options-general: caption {}/{} (max {}), left side {}/{} (max {}), bottom {}/{} (max {})", caption.1, caption.0, caption.2, sides.1, sides.0, sides.2, bottom.1, bottom.0, bottom.2);
        if std::env::var("BEVEL95_KEEP").is_ok() {
            write_png(&std::env::temp_dir().join("ours-folder-options-general.png"), &ours);
        }
    }
    println!("worst caption+title+buttons count: {worst}");
}
