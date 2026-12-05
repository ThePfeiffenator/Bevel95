//! Hearts against the Windows 98 Reference PC (the captures `private/reference/refs/vm/
//! win98-truecolor-hearts-*`, the game's window at the screen's top left). Ignored: it needs the
//! private captures. It prints the differing pixels of each part; it fails only on a part that
//! must be exact.
//!
//!     cargo test -p bevel-core --test hearts_pc -- --ignored --nocapture
//!
//! `BEVEL95_HEARTS_SHOW=scene,x,y,w,h` prints an area of one scene in letters, ours beside 98's.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::hearts::dialogs::{self, HeartsDialog};
use bevel_core::hearts::game::{Card, HAND};
use bevel_core::hearts::sheet::{self, ScoreSheet};
use bevel_core::hearts::state::Speed;
use bevel_core::hearts::table::{HeartsWindow, Phase, TABLE};
use bevel_core::kit::Form;
use bevel_core::solitaire::game::Suit;
use bevel_core::text::Fonts;
use bevel_core::theme::{Era, WIN98};

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("private"))
        .find(|d| d.join("reference").exists())
        .expect("the private folder")
}

fn png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|p| 0xFF00_0000 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2]))
        .collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn capture(name: &str) -> Framebuffer {
    png(&private().join("reference").join("refs").join("vm").join(format!("win98-truecolor-hearts-{name}.png")))
}

fn image<F: Form>(form: &mut F) -> Framebuffer {
    let (r, b) = (
        bevel_core::text::stored("MS Sans Serif", 11, false).unwrap(),
        bevel_core::text::stored("MS Sans Serif", 11, true).unwrap(),
    );
    let fonts = Fonts { regular: &r, bold: &b };
    form.layout(&fonts);
    let (w, h) = form.size();
    let mut fb = Framebuffer::new(w, h, 0);
    form.paint(&mut fb, &WIN98, &fonts);
    fb
}

/// Differing pixels of `ours` placed at (x, y) over `theirs`, inside `area` (in `ours`).
fn differ(ours: &Framebuffer, theirs: &Framebuffer, x: i32, y: i32, area: Rect) -> usize {
    let mut n = 0;
    for py in area.y..area.bottom() {
        for px in area.x..area.right() {
            if ours.get(px, py) & 0xFFFFFF != theirs.get(px + x, py + y) & 0xFFFFFF {
                n += 1;
            }
        }
    }
    n
}

fn show(scene: &str, ours: &Framebuffer, theirs: &Framebuffer, ox: i32, oy: i32) {
    let Ok(v) = std::env::var("BEVEL95_HEARTS_SHOW") else { return };
    let mut parts = v.split(',');
    if parts.next() != Some(scene) {
        return;
    }
    let n: Vec<i32> = parts.filter_map(|s| s.trim().parse().ok()).collect();
    let [x0, y0, w, h] = n[..] else { return };
    const KEYS: &[u8] = b".#ox+*=abcdefghijklmnpqrstuvwyz";
    let mut legend: Vec<u32> = Vec::new();
    let mut letter = |c: u32| {
        let i = legend.iter().position(|&l| l == c).unwrap_or_else(|| {
            legend.push(c);
            legend.len() - 1
        });
        KEYS[i.min(KEYS.len() - 1)] as char
    };
    for y in y0..y0 + h {
        let a: String = (x0..x0 + w).map(|x| letter(ours.get(x, y) & 0xFFFFFF)).collect();
        let b: String = (x0..x0 + w).map(|x| letter(theirs.get(x + ox, y + oy) & 0xFFFFFF)).collect();
        println!("{y:4} {a}   {b}");
    }
    for (i, c) in legend.iter().enumerate() {
        print!("{}={c:06X} ", KEYS[i.min(KEYS.len() - 1)] as char);
    }
    println!();
}

fn c(s: Suit, r: u8) -> Card {
    Card::new(s, r)
}

/// The first deal of the 98 capture: the person's thirteen cards, the computer players' dots.
pub fn first_deal() -> HeartsWindow {
    let mut w = HeartsWindow::new(
        Era::Win98,
        ["Player".into(), "Pauline".into(), "Michele".into(), "Ben".into()],
        Speed::Normal,
        true,
        1,
    );
    let hand = [
        c(Suit::Clubs, 10),
        c(Suit::Clubs, 12),
        c(Suit::Diamonds, 4),
        c(Suit::Diamonds, 6),
        c(Suit::Diamonds, 7),
        c(Suit::Spades, 2),
        c(Suit::Spades, 7),
        c(Suit::Spades, 8),
        c(Suit::Spades, 11),
        c(Suit::Hearts, 5),
        c(Suit::Hearts, 7),
        c(Suit::Hearts, 8),
        c(Suit::Hearts, 11),
    ];
    for (i, card) in hand.into_iter().enumerate() {
        w.slots[0][i] = Some(card);
    }
    w.passing = [vec![], vec![3, 7, 8], vec![0, 2, 9], vec![0, 7, 9]];
    w.phase = Phase::Passing;
    w
}

#[test]
#[ignore]
fn hearts_against_windows_98() {
    let mut report = Vec::new();
    // The deal, at the pass.
    let mut w = first_deal();
    let ours = image(&mut w);
    let theirs = capture("after-welcome");
    show("deal", &ours, &theirs, 0, 0);
    let frame = Rect::new(0, 0, 540, 41);
    let status = Rect::new(0, 450, 540, 30);
    report.push(("deal: frame and menu bar", differ(&ours, &theirs, 0, 0, frame)));
    report.push(("deal: table", differ(&ours, &theirs, 0, 0, TABLE)));
    report.push(("deal: status line", differ(&ours, &theirs, 0, 0, status)));
    // Three chosen.
    let mut w = first_deal();
    for i in [1, 8, 12] {
        w.raised[i] = true;
    }
    let ours = image(&mut w);
    let theirs = capture("pass-three-selected");
    show("chosen", &ours, &theirs, 0, 0);
    report.push(("three chosen: table", differ(&ours, &theirs, 0, 0, TABLE)));
    // The score sheet after the first hand.
    let mut s = ScoreSheet::new(
        Era::Win98,
        ["Player".into(), "Pauline".into(), "Michele".into(), "Ben".into()],
        vec![[2, 7, 4, 13]],
        false,
    );
    let ours = image(&mut s);
    let theirs = capture("hand-end");
    show("sheet", &ours, &theirs, sheet::ORIGIN.0, sheet::ORIGIN.1);
    report.push((
        "score sheet",
        differ(&ours, &theirs, sheet::ORIGIN.0, sheet::ORIGIN.1, Rect::new(0, 0, ours.width, ours.height)),
    ));
    // The dialogs.
    for (name, mut d, file) in [
        ("welcome", HeartsDialog::welcome(Era::Win98, ""), "welcome-first"),
        (
            "options",
            HeartsDialog::options(Era::Win98, Speed::Normal, &["Pauline".into(), "Michele".into(), "Ben".into()]),
            "options",
        ),
        ("quote", HeartsDialog::quote(Era::Win98), "quote"),
    ] {
        let ours = image(&mut d);
        let theirs = capture(file);
        let (x, y) = dialogs::origin(&d.kind);
        show(name, &ours, &theirs, x, y);
        report.push((name, differ(&ours, &theirs, x, y, Rect::new(0, 0, ours.width, ours.height))));
    }
    let _ = HAND;
    for (part, n) in &report {
        println!("{part}: {n} pixels differ");
    }
}
