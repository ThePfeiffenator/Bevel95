//! Windows XP's own Run, Turn off computer and Log Off Windows under the XP style (2026-12-04):
//! their golden pictures (`tests/golden/winxp-dialog-*.png`, written only by the ignored
//! `write_xp_dialog_goldens`), the cut of XP's two windows from the owner's XP Reference PC (ignored:
//! `cut_xp_dialog_art`, it writes `art/assets/xp/turn-off-window.rgba` and `log-off-window.rgba`),
//! and the comparison with the owner's captures (ignored: it needs `private/`):
//!
//!     cargo test -p bevel-core --test xp_dialogs -- --ignored --nocapture xp_dialogs_match

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::dialog::{Dialog, DialogKind, DialogWindow, Part};
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::luna;
use bevel_core::text::Fonts;
use bevel_core::theme::WINXP_DIALOGS;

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

/// The dialog painted as the window host paints it under the XP style: XP's dialog colours and
/// Luna's controls, XP's frame around it when the form draws a frame (Run), none for XP's two
/// windows of their own.
fn paint(dialog: Dialog) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let mut w = DialogWindow::new(dialog, Vec::new());
    w.layout(&f);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    let ((), recs) = luna::record(|| w.paint(&mut fb, &WINXP_DIALOGS, &f));
    let Some(rec) = luna::window_frame(recs, (width, height)) else { return fb };
    let mut out = Framebuffer::new(width, height + rec.taller(), 0);
    out.blit(&fb, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    out
}

/// Run's message under the XP style for `typed` on a screen `screen_w` wide: XP's words in the
/// message box, XP's frame and error picture.
fn run_message(typed: &str, screen_w: i32) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let (title, text) = bevel_core::dialog::run_not_found(true, typed);
    let mut w = bevel_core::disk_box::DiskBox::message(bevel_core::theme::Era::Win2000, &title, &text, screen_w, &regular);
    w.layout(&f);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    let ((), recs) = luna::record(|| w.paint(&mut fb, &WINXP_DIALOGS, &f));
    let Some(rec) = luna::window_frame(recs, (width, height)) else { return fb };
    let mut out = Framebuffer::new(width, height + rec.taller(), 0);
    out.blit(&fb, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    out
}

fn with_keys(kind: DialogKind, focus: Part) -> Dialog {
    let mut d = Dialog::new_xp(kind);
    d.show_keys = true;
    d.focus = focus;
    d
}

fn goldens() -> Vec<(&'static str, Framebuffer)> {
    vec![
        ("winxp-dialog-run", paint(Dialog::new_xp(DialogKind::Run))),
        ("winxp-dialog-turn-off", paint(Dialog::new_xp(DialogKind::ShutDown))),
        ("winxp-dialog-turn-off-keys", paint(with_keys(DialogKind::ShutDown, Part::Option(0)))),
        ("winxp-dialog-turn-off-cancel-held", paint({
            let mut d = Dialog::new_xp(DialogKind::ShutDown);
            d.pressed = Some(Part::Cancel);
            d
        })),
        ("winxp-dialog-log-off", paint(Dialog::new_xp(DialogKind::LogOff))),
        ("winxp-dialog-log-off-keys", paint(with_keys(DialogKind::LogOff, Part::Option(1)))),
        ("winxp-dialog-run-not-found", run_message("nosuchprogram", 800)),
    ]
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(format!("{name}.png"))
}

#[test]
fn xp_dialog_golden_images_match() {
    for (name, image) in goldens() {
        let path = golden_path(name);
        assert!(path.exists(), "{name} missing; `cargo test -p bevel-core --test xp_dialogs -- --ignored write_xp_dialog_goldens` writes it");
        let expected = read_png(&path);
        let opaque: Vec<u32> = image.pixels.iter().map(|p| p | 0xFF00_0000).collect();
        if expected.pixels != opaque || (expected.width, expected.height) != (image.width, image.height) {
            write_png(&path.with_extension("actual.png"), &image);
            panic!("{name} differs from its golden picture (the actual one written beside it)");
        }
    }
}

#[test]
#[ignore = "writes tests/golden/winxp-dialog-*.png (only these); run it on request"]
fn write_xp_dialog_goldens() {
    for (name, image) in goldens() {
        write_png(&golden_path(name), &image);
        println!("wrote {}", golden_path(name).display());
    }
}

/// XP's two windows are what the PC drew, and Bevel95 acts on them as XP did: a click on a picture
/// carries out its choice, Enter the focused one, Esc closes; the arrows move between them.
#[test]
fn xp_turn_off_and_log_off_act_as_xp_did() {
    use bevel_core::dialog::{ShutDownChoice, xp_choices};
    use bevel_core::kit::{Controller, Effect, Key, Mods};
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    assert_eq!(xp_choices(DialogKind::ShutDown).iter().map(|c| c.0).collect::<Vec<_>>(), [ShutDownChoice::StandBy, ShutDownChoice::ShutDown, ShutDownChoice::Restart]);
    assert_eq!(xp_choices(DialogKind::LogOff).iter().map(|c| c.0).collect::<Vec<_>>(), [ShutDownChoice::SwitchUser, ShutDownChoice::LogOff]);
    let mut w = DialogWindow::new(Dialog::new_xp(DialogKind::ShutDown), Vec::new());
    w.layout(&f);
    let mut c = Controller::default();
    assert_eq!(w.size(), (314, 200));
    assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Option(1))], "Turn Off has the focus");
    c.key(&mut w, Key::Left, Mods::default());
    assert_eq!(c.key(&mut w, Key::Enter, Mods::default()), vec![Effect::Activate(Part::Option(0))]);
    assert_eq!(c.key(&mut w, Key::Escape, Mods::default()), vec![Effect::Activate(Part::TitleClose)]);
    let r = w.layout.rect(Part::Option(2)).unwrap();
    let mut effects = c.mouse_down(&mut w, r.x + r.w / 2, r.y + 10);
    effects.extend(c.mouse_up(&mut w, r.x + r.w / 2, r.y + 10));
    assert!(effects.contains(&Effect::Activate(Part::Option(2))), "{effects:?}");
    assert_eq!(c.access(&mut w, 'u'), vec![Effect::Activate(Part::Option(1))]);
    let cancel = w.layout.rect(Part::Cancel).unwrap();
    let mut effects = c.mouse_down(&mut w, cancel.x + 5, cancel.y + 5);
    effects.extend(c.mouse_up(&mut w, cancel.x + 5, cancel.y + 5));
    assert!(effects.contains(&Effect::Activate(Part::Cancel)));
    let mut w = DialogWindow::new(Dialog::new_xp(DialogKind::LogOff), Vec::new());
    w.layout(&f);
    assert_eq!(c.access(&mut w, 's'), vec![Effect::Activate(Part::Option(0))]);
    assert!(w.layout.rect(Part::TitleClose).is_none(), "no title bar buttons");
}

fn captures() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("reference").join("refs").join("vm")).find(|d| d.exists())
}

/// `r` cut out of `fb`.
fn cut(fb: &Framebuffer, r: Rect) -> Framebuffer {
    let mut out = Framebuffer::new(r.w, r.h, 0);
    for y in 0..r.h {
        for x in 0..r.w {
            out.set(x, y, fb.get(r.x + x, r.y + y));
        }
    }
    out
}

/// Where XP's two windows stand in the captures.
const XP_WINDOW: Rect = Rect { x: 244, y: 134, w: 314, h: 200 };

#[test]
#[ignore = "cuts XP's Turn off computer and Log Off Windows from the owner's captures into art/assets/xp; run it on request"]
fn cut_xp_dialog_art() {
    let dir = captures().expect("private/reference/refs/vm");
    for (capture, file) in [("winxp-truecolor-turnoff-window", "turn-off-window"), ("winxp-truecolor-logoff-window", "log-off-window")] {
        let window = cut(&read_png(&dir.join(format!("{capture}.png"))), XP_WINDOW);
        let bytes: Vec<u8> = window.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]).collect();
        let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("xp").join(format!("{file}.rgba"));
        std::fs::write(&out, bytes).unwrap();
        println!("wrote {}", out.display());
    }
}

/// (compared, differing, largest difference) inside `r`.
fn count(a: &Framebuffer, b: &Framebuffer, r: Rect) -> (u32, u32, u32) {
    let mut c = (0, 0, 0);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if x >= a.width.min(b.width) || y >= a.height.min(b.height) {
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

/// Against the owner's XP: each window whole and its parts, honest counts.
#[test]
#[ignore = "needs the private captures of the owner's XP"]
fn xp_dialogs_match_the_owners_xp() {
    let dir = captures().expect("private/reference/refs/vm");
    let keep = std::env::var("BEVEL95_KEEP").is_ok();
    let report = |name: &str, ours: &Framebuffer, theirs: &Framebuffer, parts: &[(&str, Rect)]| {
        println!("{name}: size ours {}x{}, XP {}x{}", ours.width, ours.height, theirs.width, theirs.height);
        let c = count(ours, theirs, Rect::new(0, 0, theirs.width, theirs.height));
        println!("  whole {}/{} differ (max {})", c.1, c.0, c.2);
        for (part, r) in parts {
            let c = count(ours, theirs, *r);
            println!("  {part}: {}/{} differ (max {})", c.1, c.0, c.2);
        }
        if keep {
            write_png(&std::env::temp_dir().join(format!("ours-{name}.png")), ours);
            write_png(&std::env::temp_dir().join(format!("xp-{name}.png")), theirs);
        }
    };
    for (kind, capture) in [(DialogKind::ShutDown, "winxp-truecolor-turnoff-window"), (DialogKind::LogOff, "winxp-truecolor-logoff-window")] {
        let theirs = cut(&read_png(&dir.join(format!("{capture}.png"))), XP_WINDOW);
        report(capture, &paint(Dialog::new_xp(kind)), &theirs, &[]);
    }
    // Run: the capture `winxp-truecolor-ctl-run` (the window at 3, 380 with its frame); its caret
    // blinks, and the pointer is not over it.
    let shot = read_png(&dir.join("winxp-truecolor-ctl-run.png"));
    // (opened from the keyboard: the access keys shown)
    let ours = paint(with_keys(DialogKind::Run, Part::Command));
    let theirs = cut(&shot, Rect::new(RUN_AT.0, RUN_AT.1, ours.width, ours.height));
    report("winxp-truecolor-ctl-run", &ours, &theirs, &[
        ("title bar and frame", Rect::new(0, 0, 347, 29)),
        ("client (inside XP's frame)", Rect::new(3, 29, 341, 154)),
        ("picture", Rect::new(14, 47, 32, 33)),
        ("text", Rect::new(57, 47, 260, 30)),
        ("field", Rect::new(57, 89, 275, 21)),
        ("buttons", Rect::new(96, 143, 240, 23)),
    ]);
}

/// Run's message when what was typed cannot be started, against each Windows' own (the classic
/// looks: `<era>-truecolor-msgbox-not-found`, "winmine" typed, the box at 155, 249 on an 800-wide
/// screen; XP: `ctl-msgbox-error`, "nosuchprogram", the window cut alone by the controls survey).
#[test]
#[ignore = "needs the private captures of the Reference PCs"]
fn run_messages_match_the_reference_pcs() {
    use bevel_core::theme::{Depth, Era};
    let dir = captures().expect("private/reference/refs/vm");
    for era in [Era::Win95, Era::Win98] {
        let theme = bevel_core::theme::theme_in(era, Depth::TrueColor);
        let (regular, bold) = (bevel_core::text::stored(theme.font_face, theme.font_px, false).unwrap(), bevel_core::text::stored(theme.font_face, theme.font_px, true).unwrap());
        let f = Fonts { regular: &regular, bold: &bold };
        let (title, text) = bevel_core::dialog::run_not_found(false, "winmine");
        let mut w = bevel_core::disk_box::DiskBox::message(era, &title, &text, 800, &regular);
        w.layout(&f);
        let (width, height) = w.size();
        let mut ours = Framebuffer::new(width, height, 0);
        w.paint(&mut ours, theme, &f);
        let name = format!("{}-truecolor-msgbox-not-found", if era == Era::Win95 { "win95" } else { "win98" });
        let theirs = cut(&read_png(&dir.join(format!("{name}.png"))), Rect::new(155, 249, width, height));
        let c = count(&ours, &theirs, Rect::new(0, 0, width, height));
        println!("{name}: ours {width}x{height}; {}/{} differ (max {})", c.1, c.0, c.2);
        if std::env::var("BEVEL95_KEEP").is_ok() {
            write_png(&std::env::temp_dir().join(format!("ours-{name}.png")), &ours);
            write_png(&std::env::temp_dir().join(format!("xp-{name}.png")), &theirs);
        }
    }
    let whole = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("probes").join("xp-programs").join("whole").join("ctl-msgbox-error.png")).find(|p| p.exists());
    if let Some(path) = whole {
        let theirs = read_png(&path);
        let ours = run_message("nosuchprogram", 800);
        let c = count(&ours, &theirs, Rect::new(0, 0, theirs.width, theirs.height));
        println!("winxp ctl-msgbox-error: ours {}x{}, XP {}x{}; {}/{} differ (max {})", ours.width, ours.height, theirs.width, theirs.height, c.1, c.0, c.2);
        let client = count(&ours, &theirs, Rect::new(3, 29, theirs.width - 6, theirs.height - 32));
        println!("  inside the frame: {}/{} differ (max {})", client.1, client.0, client.2);
    }
}

/// Where the Run window's corner stands in `winxp-truecolor-ctl-run` (measured).
const RUN_AT: (i32, i32) = (3, 380);
