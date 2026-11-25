//! Windows 7 Basic's Start menu (`bevel_core::seven::menu`): its golden picture (a new file
//! `tests/golden/seven-start-menu.png`, written only by the ignored `write_seven_menu_golden`).
//! The comparison with the owner's own Windows 7 is in `seven_pc.rs` (brief 116; the published
//! screenshot it was first measured from serves there only as the second height).

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon};
use bevel_core::seven::menu::{self, ProgramRow, RightEntry, SevenMenu};
use bevel_core::text::{self, Font};

/// The stand-in for Windows 7's Segoe UI 9 pt (PROVISIONAL), as for the bar's clock.
fn font() -> Font {
    text::stored("Tahoma", 11, false).expect("Tahoma 11 is stored")
}

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => panic!("{}: {other:?}", path.display()),
    };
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

/// A 32x32 stand-in for a program's picture (not Windows'): a colored square.
fn square(color: u32) -> Icon {
    let pixels = (0..32 * 32)
        .map(|i| {
            let (x, y) = (i % 32, i / 32);
            if (3..29).contains(&x) && (3..29).contains(&y) { 0xFF00_0000 | color } else { 0 }
        })
        .collect();
    Icon { width: 32, height: 32, pixels }
}

fn draw(m: &SevenMenu) -> Framebuffer {
    let l = menu::layout(m, 860);
    let mut fb = Framebuffer::new(menu::W, m.height, 0xFF00_0000);
    menu::paint(&mut fb, m, &l, &font());
    fb
}

fn golden_menu() -> SevenMenu {
    let colors = [0x2D6FD0, 0x40A040, 0xE87020, 0xE8C040, 0x8050C0, 0xC03030, 0x30A0A0, 0x909090];
    let names = [
        "Getting Started",
        "Media Center",
        "Calculator",
        "Sticky Notes",
        "Snipping Tool",
        "Paint",
        "Remote Desktop",
        "Magnifier",
    ];
    let item = |s: &str| RightEntry::Item(s.into());
    SevenMenu {
        programs: names
            .iter()
            .zip(colors)
            .enumerate()
            .map(|(k, (n, c))| ProgramRow { name: (*n).into(), icon: Some(square(c)), submenu: k == 0 })
            .collect(),
        user: "User".into(),
        right: vec![
            item("Documents"),
            item("Pictures"),
            item("Music"),
            RightEntry::Separator,
            item("Games"),
            item("Computer"),
            RightEntry::Separator,
            item("Control Panel"),
            item("Devices and Printers"),
            item("Default Programs"),
            item("Help and Support"),
        ],
        ..Default::default()
    }
}

/// The golden menus: as it opens, and (brief 116) with parts under the pointer: a program row,
/// All Programs, a right-column entry, Shut down pressed (shown in three pictures).
fn goldens() -> Vec<(&'static str, Framebuffer)> {
    let with = |hot, pressed| draw(&SevenMenu { hot: Some(hot), pressed, ..golden_menu() });
    vec![
        ("seven-start-menu", draw(&golden_menu())),
        ("seven-start-menu-hot-row", with(menu::Hot::Program(2), false)),
        ("seven-start-menu-hot-all-programs", with(menu::Hot::AllPrograms, false)),
        ("seven-start-menu-hot-right", with(menu::Hot::Right(1), false)),
        ("seven-start-menu-shutdown-pressed", with(menu::Hot::ShutDown, true)),
    ]
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(format!("{name}.png"))
}

#[test]
fn seven_menu_golden_image_matches() {
    for (name, image) in goldens() {
        let path = golden_path(name);
        assert!(
            path.exists(),
            "{name} missing; `cargo test -p bevel-core --test seven_menu -- --ignored write_seven_menu_golden` writes it"
        );
        let expected = read_png(&path);
        let differ = expected.pixels.iter().zip(&image.pixels).filter(|(a, b)| (*a ^ *b) & 0xFF_FFFF != 0).count();
        if (expected.width, expected.height) != (image.width, image.height) || differ > 0 {
            write_png(&path.with_extension("actual.png"), &image);
            panic!("{name}: {differ} pixels differ");
        }
    }
}

#[test]
#[ignore = "writes tests/golden/seven-start-menu*.png (only these); run it on request"]
fn write_seven_menu_golden() {
    for (name, image) in goldens() {
        write_png(&golden_path(name), &image);
        println!("wrote {}", golden_path(name).display());
    }
}

