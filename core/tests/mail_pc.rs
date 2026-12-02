//! Outlook Express's main window against Windows 98's (`private/probes/outlook-express/notes.md`,
//! capture `private/reference/refs/vm/win98-truecolor-oe-inbox-list-focused.png`: the Inbox maximized
//! on an 800 x 600 screen, the list with the keyboard, its second message selected). Ignored: it needs
//! the private captures. The capture shows Microsoft's two welcome messages (HTML pages) where Bevel95
//! has its own one: the list's rows, the preview's band and body, the status bar's words are left out
//! and the chrome around them compared; the toolbar buttons Bevel95 shows grey (not working yet) are
//! counted apart. Honest counts, printed; BEVEL95_MAIL_DIFF=<file.png> writes the differences.
//!
//!     cargo test -p bevel-core --test mail_pc -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::{Form, Key, Mods};
use bevel_core::mail::MailWindow;
use bevel_core::mail::store::{Envelope, FolderId, FolderInfo, FolderKind, MessageId, When, welcome};
use bevel_core::mail::window::{Answer, Pane};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private")).find(|d| d.join("probes").join("outlook-express").exists()).expect("the private folder")
}

fn png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize].chunks(step).map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

/// Our window as the first start shows it, maximized on 98's 800 x 600 screen (the work area 800 x
/// 572), the welcome message selected with the list having the keyboard.
fn ours() -> (MailWindow, Framebuffer) {
    let r = bevel_core::text::stored("MS Sans Serif", 11, false).unwrap();
    let b = bevel_core::text::stored("MS Sans Serif", 11, true).unwrap();
    let fonts = bevel_core::text::Fonts { regular: &r, bold: &b };
    let mut w = MailWindow::new(bevel_core::theme::Era::Win98, bevel_core::mail::icon(16));
    w.set_size((800, 572), true);
    w.layout(&fonts);
    let folders: Vec<FolderInfo> = FolderKind::FIVE.iter().map(|&k| FolderInfo { id: FolderId(k.name().into()), name: k.name().into(), kind: k, total: 0, unread: 0 }).collect();
    let mut folders = folders;
    folders[0].unread = 2;
    w.answer(Answer::Folders(Ok(folders)));
    let m = welcome(When { year: 2026, month: 12, day: 1, hour: 20, minute: 54 });
    let e: Envelope = m.envelope(MessageId("Inbox/1".into()));
    // A second unread message, as the capture has one (its row is left out of the comparison): the
    // folder list shows "Inbox (1)" as 98's does.
    let mut other = m.envelope(MessageId("Inbox/0".into()));
    other.date.minute = 53;
    w.answer(Answer::List(FolderId("Inbox".into()), Ok(vec![e, other])));
    w.focus = Pane::List;
    w.key(Key::End, Mods::default());
    w.answer(Answer::Body(MessageId("Inbox/1".into()), Ok(m.body.clone())));
    let mut fb = Framebuffer::new(800, 572, 0);
    w.paint(&mut fb, &bevel_core::theme::WIN98, &fonts);
    (w, fb)
}

fn write_png(path: &str, fb: &Framebuffer) {
    let out = File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(out), fb.width as u32, fb.height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    writer.write_image_data(&data).unwrap();
}

/// The empty New Message window against 98's (`new-message`: 530 x 430 at (44, 44), To with the
/// keyboard and the caret on). Compared exactly: everything above the HTML formatting bar (frame,
/// title, menu bar, toolbar, header box) and below the body (status bar, frame), and the frame's
/// sides between. Counted apart: the rows of 98's formatting bar and the body, which here starts
/// where the bar was (plain text, a written departure), and the toolbar buttons grey here (not
/// built yet) and usable there. BEVEL95_MAIL_DIFF=<file.png> writes the differences.
#[test]
#[ignore = "needs the private captures"]
fn the_new_message_window_is_98s() {
    use bevel_core::mail::compose::ComposeWindow;
    let theirs = png(&private().join("reference").join("refs").join("vm").join("win98-truecolor-oe-new-message.png"));
    let r = bevel_core::text::stored("MS Sans Serif", 11, false).unwrap();
    let b = bevel_core::text::stored("MS Sans Serif", 11, true).unwrap();
    let fonts = bevel_core::text::Fonts { regular: &r, bold: &b };
    let mut w = ComposeWindow::new(bevel_core::theme::Era::Win98, bevel_core::mail::compose_icon(16), Default::default(), None);
    w.layout(&fonts);
    let (ww, wh) = w.size();
    let mut o = Framebuffer::new(ww, wh, 0);
    w.paint(&mut o, &bevel_core::theme::WIN98, &fonts);
    let (ox, oy) = (44, 44);
    // The rows of 98's formatting bar and body (here: the body), inside the frame.
    let apart = Rect::new(4, 172, ww - 8, 405 - 172);
    // Usable there, grey here: Check Names, Select Recipients | Insert File | Digitally Sign, Encrypt.
    let grey = [Rect::new(185, 44, 54, 22), Rect::new(247, 44, 27, 22), Rect::new(309, 44, 54, 22)];
    let (mut n, mut bad, mut apart_n, mut apart_bad, mut grey_n, mut grey_bad) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut diff = Framebuffer::new(ww, wh, 0);
    let mut rows: std::collections::BTreeMap<i32, (i32, usize)> = Default::default();
    for y in 0..wh {
        for x in 0..ww {
            let (a, t) = (o.get(x, y) & 0xFF_FFFF, theirs.get(x + ox, y + oy) & 0xFF_FFFF);
            diff.set(x, y, 0xFF00_0000 | (((t >> 2) & 0x3F3F3F) + 0x404040));
            if apart.contains(x, y) {
                apart_n += 1;
                apart_bad += usize::from(a != t);
                continue;
            }
            if grey.iter().any(|g| g.contains(x, y)) {
                grey_n += 1;
                grey_bad += usize::from(a != t);
                continue;
            }
            n += 1;
            if a != t {
                bad += 1;
                diff.set(x, y, 0xFFFF_0000);
                rows.entry(y).or_insert((x, 0)).1 += 1;
            }
        }
    }
    println!("the New Message window: {n} pixels compared, {bad} differ");
    println!("the formatting bar's and the body's rows (plain text here): {apart_n} pixels, {apart_bad} differ");
    println!("the buttons grey here and usable there: {grey_n} pixels, {grey_bad} differ");
    for (y, (x, k)) in rows.iter().take(40) {
        println!("  row {y}: {k} differ, first at x {x}");
    }
    if let Ok(path) = std::env::var("BEVEL95_MAIL_DIFF") {
        write_png(&path, &diff);
        write_png(&path.replace(".png", "-ours.png"), &o);
    }
}

#[test]
#[ignore = "needs the private captures"]
fn the_main_window_is_98s() {
    let theirs = png(&private().join("reference").join("refs").join("vm").join("win98-truecolor-oe-inbox-list-focused.png"));
    let (_w, o) = ours();
    let masked = [
        // The list's rows (Microsoft's two messages there, Bevel95's one here).
        Rect::new(206, 117, 592, 205),
        // The preview's band text and its body (an HTML page there, plain text here).
        Rect::new(207, 330, 590, 36),
        Rect::new(206, 368, 592, 182),
        // The status bar's words ("2 message(s), 1 unread" there) and its connection picture.
        Rect::new(2, 555, 410, 15),
        Rect::new(731, 555, 20, 16),
    ];
    // Grey here (not working yet), usable there: Compose Message and its arrow, Reply to Author,
    // Reply to All, Forward Message, Send and Receive, Address Book.
    let grey = [Rect::new(2, 40, 253, 53), Rect::new(263, 40, 60, 53), Rect::new(399, 40, 60, 53)];
    let (mut n, mut bad, mut grey_n, mut grey_bad) = (0usize, 0usize, 0usize, 0usize);
    let mut diff = Framebuffer::new(800, 572, 0);
    let mut rows: std::collections::BTreeMap<i32, (i32, usize)> = Default::default();
    for y in 0..572 {
        for x in 0..800 {
            let (a, t) = (o.get(x, y) & 0xFF_FFFF, theirs.get(x, y) & 0xFF_FFFF);
            let is_masked = masked.iter().any(|r| r.contains(x, y));
            let is_grey = grey.iter().any(|r| r.contains(x, y));
            let dim = 0xFF00_0000 | (((t >> 2) & 0x3F3F3F) + 0x404040);
            diff.set(x, y, dim);
            if is_masked {
                diff.set(x, y, 0xFF20_2060);
                continue;
            }
            if is_grey {
                grey_n += 1;
                if a != t {
                    grey_bad += 1;
                }
                continue;
            }
            n += 1;
            if a != t {
                bad += 1;
                diff.set(x, y, 0xFFFF_0000);
                let e = rows.entry(y).or_insert((x, 0));
                e.1 += 1;
            }
        }
    }
    println!("the chrome: {n} pixels compared, {bad} differ");
    println!("the buttons grey here and usable there: {grey_n} pixels, {grey_bad} differ");
    for (y, (x, k)) in rows.iter().take(40) {
        println!("  row {y}: {k} differ, first at x {x}");
    }
    if let Ok(path) = std::env::var("BEVEL95_MAIL_DIFF") {
        let out = File::create(&path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(out), 800, 572);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        let data: Vec<u8> = diff.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
        writer.write_image_data(&data).unwrap();
        let ours_path = path.replace(".png", "-ours.png");
        let out = File::create(&ours_path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(out), 800, 572);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        let data: Vec<u8> = o.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
        writer.write_image_data(&data).unwrap();
    }
}
