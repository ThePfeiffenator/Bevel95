//! A timing note, not a check: how long a big folder takes to list (names at once, each kind's
//! picture read once) and to get its pictures, with today's icons in the old style (`icon_style`)
//! or without. Runs only with BEVEL95_TIMED=1; BEVEL95_ICON_STYLE=modern measures without the
//! conversion. Each way needs its own run (the shell pictures' store keeps what one run read):
//!
//! ```text
//! $env:BEVEL95_TIMED = '1'; cargo test -p bevel-winkit --test icon_style_timing -- --nocapture
//! $env:BEVEL95_ICON_STYLE = 'modern'; cargo test -p bevel-winkit --test icon_style_timing -- --nocapture
//! ```
//!
//! The folder is made in the temporary folder (300 empty files of 30 kinds) and removed after.

use bevel_core::desktop_icons::Picture;
use bevel_core::icon_style::{IconStyle, with_style};
use bevel_core::theme::Era;
use bevel_winkit::shell;
use std::collections::HashMap;
use std::time::Instant;

const KINDS: [&str; 30] = [
    "pdf", "json", "md", "py", "rs", "zip", "mp4", "png", "docx", "xlsx", "pptx", "csv", "xml", "html", "jpg", "mp3",
    "7z", "iso", "svg", "webp", "toml", "yaml", "log", "msi", "ps1", "bat", "js", "ts", "css", "gif",
];

#[test]
fn a_big_folder_with_and_without_the_old_style() {
    if std::env::var("BEVEL95_TIMED").as_deref() != Ok("1") {
        return;
    }
    let style = if std::env::var("BEVEL95_ICON_STYLE").as_deref() == Ok("modern") {
        IconStyle::Modern
    } else {
        IconStyle::Classic
    };
    let dir = std::env::temp_dir().join(format!("bevel95-icon-timing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..300 {
        std::fs::write(dir.join(format!("file {i:03}.{}", KINDS[i % KINDS.len()])), b"").unwrap();
    }
    bevel_winkit::com::init();
    with_style(style, || {
        let t0 = Instant::now();
        let (seen, _) = shell::list_folder(&dir).expect("the folder");
        let mut kinds = HashMap::new();
        let items: Vec<_> = seen.iter().map(|s| shell::quick_item(s, &mut kinds, Era::Win98)).collect();
        let names = t0.elapsed();
        let t1 = Instant::now();
        let mut own = 0;
        for s in &seen {
            let path = s.path.to_string_lossy();
            let kind = shell::kind_index(&s.path, &mut kinds);
            own += usize::from(shell::own_picture(&path, kind).is_some());
        }
        let pictures = t1.elapsed();
        // The painters' lookups: every large picture shown ten times.
        let larges: Vec<_> = items
            .iter()
            .filter_map(|i| if let Picture::Shell(p) = &i.picture { p.large.clone() } else { None })
            .collect();
        let t2 = Instant::now();
        let mut hits = 0;
        for _ in 0..10 {
            for l in &larges {
                hits += usize::from(bevel_core::icon_style::shown(&bevel_core::theme::WIN98, l).is_some());
            }
        }
        let lookups = t2.elapsed();
        // What the conversion itself costs, apart from the shell: each kind's largest picture read
        // again, and each kind's 32 and 16 converted again (already in the store: done here anew).
        let indexes: Vec<i32> = {
            let mut v: Vec<i32> = kinds.values().filter_map(|k| k.index).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let t3 = Instant::now();
        let bigs: Vec<_> = indexes.iter().map(|&i| shell::biggest_at(i)).collect();
        let reading_big = t3.elapsed();
        let t4 = Instant::now();
        for (l, b) in larges.iter().take(indexes.len()).zip(&bigs) {
            let live = bevel_core::icon_style::Live::from_windows(l.clone());
            let big = b.clone().map(bevel_core::icon_style::Live::from_windows);
            std::hint::black_box(bevel_core::icon_style::convert(&live, big.as_ref()));
            let small = bevel_core::icon_style::Live::from_windows(l.downscaled(16));
            std::hint::black_box(bevel_core::icon_style::convert(&small, big.as_ref()));
        }
        let converting = t4.elapsed();
        println!(
            "  {} kinds: their largest pictures read in {:.1} ms; their 32 and 16 converted in {:.1} ms",
            indexes.len(),
            reading_big.as_secs_f64() * 1000.0,
            converting.as_secs_f64() * 1000.0
        );
        println!(
            "icon_style {style:?}: {} items listed with their kinds' pictures in {:.1} ms; own pictures of all ({own} found) in {:.1} ms; {} lookups in {:.2} ms ({hits} converted); {} pictures converted",
            items.len(),
            names.as_secs_f64() * 1000.0,
            pictures.as_secs_f64() * 1000.0,
            larges.len() * 10,
            lookups.as_secs_f64() * 1000.0,
            bevel_core::icon_style::store_size()
        );
    });
    let _ = std::fs::remove_dir_all(&dir);
}
