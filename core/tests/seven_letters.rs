//! Windows 7's own letters (brief 120): Segoe UI 9 pt with ClearType at 100, 125, 150, 175 and
//! 200% (12, 15, 18, 21, 24 px), drawn by the owner's Windows 7 Reference PC itself and captured
//! (`private/probes/win7-pc/letters.ps1`, the PC's `A:\g.ps1`), made into stored letters with a
//! coverage per pixel for each of red, green and blue. Every test here is ignored: the captures
//! are private (BEVEL95_PRIVATE or the `private` folder above this checkout). The probes that
//! found the blend (`probe_*`) are kept as the record of how.
#![allow(clippy::needless_range_loop, clippy::unnecessary_sort_by)]

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("private"))
        .find(|d| d.join("probes").join("win7-pc").exists())
        .expect("the private folder with probes/win7-pc")
}

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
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

fn shots() -> PathBuf {
    private().join("reference").join("refs").join("vm").join("win7-letters")
}

/// The letters the PC drew, in its order (chars.txt, then printable ASCII again in italic).
fn chars() -> Vec<(char, bool)> {
    let list = std::fs::read_to_string(private().join("reference").join("vm").join("win7-letters").join("chars.txt")).unwrap();
    let mut out: Vec<(char, bool)> =
        list.lines().filter(|l| !l.trim().is_empty()).map(|l| (char::from_u32(u32::from_str_radix(l.trim(), 16).unwrap()).unwrap(), false)).collect();
    out.extend((0x20u8..=0x7E).map(|b| (b as char, true)));
    out
}

/// The grid of `g.ps1`: a cell's side, columns, cells per page.
fn grid(px: i32) -> (i32, i32, i32) {
    let cw = px * 3 / 2 + 4;
    let cols = 1024 / cw;
    (cw, cols, cols * (690 / cw))
}

fn rgb(p: u32) -> [i32; 3] {
    [((p >> 16) & 0xFF) as i32, ((p >> 8) & 0xFF) as i32, (p & 0xFF) as i32]
}

/// The pairs (white on black's value, black on white's 255 − value) at one size: how many values
/// there are, and whether each value has one partner (then both come from one coverage level).
#[test]
#[ignore = "a probe: prints what it finds in the owner's private Windows 7 captures; asserts nothing"]
fn probe_levels() {
    let px: i32 = std::env::var("PX").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let list = chars();
    let (cw, cols, per) = grid(px);
    let mut pairs: std::collections::BTreeMap<i32, std::collections::BTreeMap<i32, usize>> = Default::default();
    let pages = (list.len() as i32 + per - 1) / per;
    for page in 0..pages {
        let (b, w) = (read_png(&shots().join(format!("seg-{px}-0-{page}.png"))), read_png(&shots().join(format!("seg-{px}-1-{page}.png"))));
        for k in 0..per.min(list.len() as i32 - page * per) {
            let (x0, y0) = ((k % cols) * cw, (k / cols) * cw);
            for y in y0..y0 + cw {
                for x in x0..x0 + cw {
                    let (cb, cw_) = (rgb(b.get(x, y)), rgb(w.get(x, y)));
                    for c in 0..3 {
                        *pairs.entry(cw_[c]).or_default().entry(255 - cb[c]).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{} values", pairs.len());
    for (v, m) in &pairs {
        println!("  {v:3}: {m:?}");
    }
}

/// One size's letters from the captures: (character, italic) → (advance, ink_x, ink_w, levels),
/// the cell's height and ascent, and the count of channel values black on white disagreed with.
#[allow(clippy::type_complexity)]
fn letters_at(px: i32) -> (Vec<((char, bool), (i32, i32, i32, Vec<u8>))>, i32, i32, usize) {
    let list = chars();
    let (cw, cols, per) = grid(px);
    let pages = (list.len() as i32 + per - 1) / per;
    let metrics = read_png(&shots().join(format!("seg-{px}-0-0.png")));
    let level = |v: i32| LEVELS.iter().position(|&l| l == v).map(|k| k as u8);
    let mut out = Vec::new();
    let (mut height, mut ascent) = (0, 0);
    let disagree = std::cell::Cell::new(0usize);
    let mut spilled = false;
    for page in 0..pages {
        let (b, w) = (read_png(&shots().join(format!("seg-{px}-0-{page}.png"))), read_png(&shots().join(format!("seg-{px}-1-{page}.png"))));
        for k in 0..per.min(list.len() as i32 - page * per) {
            let i = (page * per + k) as usize;
            let m = rgb(metrics.get(4 * (i as i32 % 256), 700 + 2 * (i as i32 / 256)));
            let e = rgb(metrics.get(4 * (i as i32 % 256) + 1, 700 + 2 * (i as i32 / 256)));
            if e[0] != 255 {
                continue; // the font has no such letter: it falls back
            }
            (ascent, height) = (e[1], e[2]);
            let advance = (m[0] - 128) + m[1] + (m[2] - 128);
            let (x0, y0) = ((k % cols) * cw, (k / cols) * cw);
            let (pen, top) = (x0 + px / 2, y0 + 2);
            let lv = |x: i32, y: i32| -> [u8; 3] {
                let (wv, bv) = (rgb(w.get(x, y)), rgb(b.get(x, y)));
                let mut out = [0u8; 3];
                for c in 0..3 {
                    let a = level(wv[c]).unwrap_or_else(|| panic!("{px} px {:?}: {} is no level", list[i], wv[c]));
                    // Black on white shows the same level as the mirror value.
                    if bv[c] != LEVELS[6 - usize::from(a)] {
                        disagree.set(disagree.get() + 1);
                    }
                    out[c] = a;
                }
                out
            };
            let cols_inked: Vec<i32> = (x0..x0 + cw).filter(|&x| (top..top + height).any(|y| lv(x, y) != [0, 0, 0])).collect();
            if !(top..y0 + cw).all(|y| lv(x0, y) == [0, 0, 0] && lv(x0 + cw - 1, y) == [0, 0, 0]) {
                println!("TOUCHES {px} {:04X} {}", list[i].0 as u32, list[i].1);
                spilled = true;
                continue;
            }
            // The letter after one that ran over its cell may hold that one's ink: left out too.
            if std::mem::take(&mut spilled) {
                println!("AFTER A SPILL {px} {:04X} {}", list[i].0 as u32, list[i].1);
                continue;
            }
            let (first, last) = (cols_inked.first().copied().unwrap_or(pen), cols_inked.last().copied().unwrap_or(pen - 1));
            let ink_w = last - first + 1;
            let mut levels = Vec::new();
            for y in top..top + height {
                for x in first..=last {
                    levels.extend(lv(x, y));
                }
            }
            // Nothing below the cell's rows.
            assert!((top + height..y0 + cw).all(|y| (x0..x0 + cw).all(|x| lv(x, y) == [0, 0, 0])), "{px} px {:?} below its cell", list[i]);
            out.push((list[i], (advance, first - pen, ink_w.max(0), levels)));
        }
    }
    (out, height, ascent, disagree.get())
}

/// The letters wider than the grid's cells (per mille, S caron, single left angle quotation mark),
/// from mode 5's capture (`seg-12-5-0.png`: row r for the r-th size, white on black at x = c × 100,
/// the pen 20 in, the cell's top 2 down), their advances from the size's metrics strip.
#[allow(clippy::type_complexity)]
fn wide_letters(px: i32, height: i32) -> Vec<((char, bool), (i32, i32, i32, Vec<u8>))> {
    let shot = read_png(&shots().join("seg-12-5-0.png"));
    let metrics = read_png(&shots().join(format!("seg-{px}-0-0.png")));
    let list = chars();
    let r = [12, 15, 18, 21, 24].iter().position(|&p| p == px).unwrap() as i32;
    let level = |v: i32| LEVELS.iter().position(|&l| l == v).map(|k| k as u8).unwrap_or_else(|| panic!("{v} is no level"));
    ['\u{2030}', '\u{0160}', '\u{2039}']
        .iter()
        .enumerate()
        .map(|(c, &ch)| {
            let i = list.iter().position(|&(l, it)| l == ch && !it).unwrap() as i32;
            let m = rgb(metrics.get(4 * (i % 256), 700 + 2 * (i / 256)));
            let advance = (m[0] - 128) + m[1] + (m[2] - 128);
            let (x0, top, pen) = (c as i32 * 100, r * 60 + 2, c as i32 * 100 + 20);
            let lv = |x: i32, y: i32| rgb(shot.get(x, y)).map(level);
            let inked: Vec<i32> = (x0..x0 + 100).filter(|&x| (top..top + height).any(|y| lv(x, y) != [0, 0, 0])).collect();
            let (first, last) = (inked[0], *inked.last().unwrap());
            let mut levels = Vec::new();
            for y in top..top + height {
                for x in first..=last {
                    levels.extend(lv(x, y));
                }
            }
            ((ch, false), (advance, first - pen, last - first + 1, levels))
        })
        .collect()
}

/// Writes art/assets/fonts/segoe-ui-<px>px-cleartype.glyphs and the italic's from the captures.
#[test]
#[ignore = "writes art/assets/fonts from the owner's Windows 7; run on request"]
fn make_seven_letters() {
    use bevel_core::text::{Font, Glyph};
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("fonts");
    for px in [12, 15, 18, 21, 24] {
        let (mut all, height, ascent, disagree) = letters_at(px);
        for wide in wide_letters(px, height) {
            all.retain(|(c, _)| *c != wide.0);
            all.push(wide);
        }
        for italic in [false, true] {
            let glyphs: Vec<(Glyph, Vec<u8>)> = all
                .iter()
                .filter(|((_, it), _)| *it == italic)
                .map(|((ch, _), (advance, ink_x, ink_w, l))| (Glyph { ch: *ch, advance: *advance, ink_x: *ink_x, ink_w: *ink_w, ink: Vec::new() }, l.clone()))
                .collect();
            let name = if italic { "Segoe UI Italic" } else { "Segoe UI" };
            let font = Font::new_smooth(name.into(), height, ascent, glyphs).unwrap();
            let file = format!("segoe-ui{}-{px}px-cleartype.glyphs", if italic { "-italic" } else { "" });
            let bytes = font.to_stored_smooth().unwrap();
            assert_eq!(Font::from_stored_smooth(&bytes, name).unwrap(), font, "round trip");
            std::fs::write(dir.join(&file), &bytes).unwrap();
            println!("{file}: {} letters, height {height}, ascent {ascent}, {} bytes", font.glyphs().len(), bytes.len());
        }
        println!("{px} px: {disagree} channel values where black on white was not the mirror");
    }
}

/// "WMag" at 12 px as `g.ps1`'s patches draw it, from the stored letters: (x, y) → levels.
fn wmag() -> std::collections::BTreeMap<(i32, i32), [u8; 3]> {
    let (all, height, _, _) = letters_at(12);
    let mut out: std::collections::BTreeMap<(i32, i32), [u8; 3]> = std::collections::BTreeMap::new();
    let mut pen = 2;
    for ch in "WMag".chars() {
        let (_, (advance, ink_x, ink_w, l)) = all.iter().find(|((c, it), _)| *c == ch && !it).unwrap();
        for y in 0..height {
            for x in 0..*ink_w {
                let p = ((y * ink_w + x) * 3) as usize;
                let k = [l[p], l[p + 1], l[p + 2]];
                if k != [0, 0, 0] {
                    let e = out.entry((pen + ink_x + x, y)).or_default();
                    for c in 0..3 {
                        e[c] = e[c].max(k[c]);
                    }
                }
            }
        }
        pen += advance;
    }
    out
}

/// Mode 3: Windows' own blend for the four inks over every grey (the table `cleartype::channel`
/// reads), checked on mode 4's coloured backgrounds; writes art/assets/fonts/cleartype-blend.bin.
#[test]
#[ignore = "reads the owner's private Windows 7 captures; writes art/assets/fonts"]
fn make_blend_table() {
    let inks = bevel_core::cleartype::MEASURED_INKS;
    let cover = wmag();
    // Every value seen for each (ink, grey, level); the most often seen is the table's.
    let mut seen: Vec<std::collections::BTreeMap<u8, usize>> = vec![Default::default(); inks.len() * 256 * 7];
    for page in 0..3 {
        let shot = read_png(&shots().join(format!("seg-12-3-{page}.png")));
        for i in 0..1024 {
            let (ink, grey) = (page * 4 + i / 256, i % 256);
            let (x0, y0) = ((i % 25) * 40, (i / 25) * 16);
            for (&(x, y), k) in &cover {
                if y >= 16 {
                    continue;
                }
                let v = rgb(shot.get(x0 + x, y0 + y));
                for c in 0..3 {
                    *seen[((ink * 256 + grey) * 7 + i32::from(k[c])) as usize].entry(v[c] as u8).or_default() += 1;
                }
            }
        }
    }
    // Full coverage shows ink 282828 as 39 at some pixels of the patch and 40 at others (a step
    // Windows keeps below the seven levels): the value seen most often is the table's.
    let table: Vec<Option<u8>> = seen.iter().map(|m| m.iter().max_by_key(|(_, n)| **n).map(|(v, _)| *v)).collect();
    let clash: usize = seen.iter().map(|m| m.values().sum::<usize>() - m.values().max().copied().unwrap_or(0)).sum();
    let total: usize = seen.iter().map(|m| m.values().sum::<usize>()).sum();
    for (s, m) in seen.iter().enumerate().filter(|(_, m)| m.len() > 1).take(12) {
        println!("  two values: ink {:02X} grey {} level {}: {m:?}", inks[s / (256 * 7)], s / 7 % 256, s % 7);
    }
    let missing = table.iter().filter(|t| t.is_none()).count();
    println!("{clash} of {total} channels not the most often seen value, {missing} entries not seen");
    // Mode 4: coloured backgrounds, the table read channel by channel.
    let shot4 = read_png(&shots().join("seg-12-4-0.png"));
    let (mut ok, mut bad) = (0, 0);
    for i in 0..1024i32 {
        let ink = (i % 4) as usize;
        let (x0, y0) = ((i % 25) * 40, (i / 25) * 16);
        // The patch's colour as the screen shows it (beside the letters).
        let back = rgb(shot4.get(x0 + 39, y0));
        for (&(x, y), k) in &cover {
            if y >= 16 {
                continue;
            }
            let v = rgb(shot4.get(x0 + x, y0 + y));
            for c in 0..3 {
                let want = table[((ink as i32 * 256 + back[c]) * 7 + i32::from(k[c])) as usize].map_or(-1, i32::from);
                if want == v[c] {
                    ok += 1
                } else {
                    bad += 1;
                    if bad < 40 {
                        println!("  patch {i} ink {:02X} back {back:?} channel {c} levels {k:?}: seen {}, table {want}", inks[ink], v[c]);
                    }
                }
            }
        }
    }
    println!("coloured backgrounds: {ok} channels as the table says, {bad} not");
    if missing == 0 {
        let bytes: Vec<u8> = table.iter().map(|t| t.unwrap()).collect();
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("fonts").join("cleartype-blend.bin");
        std::fs::write(&path, bytes).unwrap();
        println!("wrote {}", path.display());
    }
}

/// A line of letters from the stored letters: white on black as `Font::draw` lays it, against
/// Windows' own "Shut down WMag" (mode 2, white on the black band) at every size.
#[test]
#[ignore = "reads the owner's private Windows 7 captures"]
fn stored_letters_make_windows_lines() {
    let mut wrong = Vec::new();
    for px in [12, 15, 18, 21, 24] {
        let shot = read_png(&shots().join(format!("seg-{px}-2-0.png")));
        let font = bevel_core::text::segoe(px, false);
        // Every ink over every band: black, white and the grey bands, and the coloured ones.
        for (b, &back) in BACKS.iter().enumerate() {
            let (mut eq, mut ne) = (0, 0);
            for (i, &ink) in INKS.iter().enumerate() {
                let mut fb = Framebuffer::new(250, 60, 0xFF00_0000 | back);
                font.draw(&mut fb, 0, 2, "Shut down WMag", 0xFF00_0000 | ink);
                for y in 0..60 {
                    for x in 0..250 {
                        let (mine, seen) = (rgb(fb.get(x, y)), rgb(shot.get(4 + 256 * i as i32 + x, b as i32 * 64 + y)));
                        if mine == seen {
                            eq += 1
                        } else {
                            ne += 1;
                            if px == 12 && ne < 25 && std::env::var_os("SHOW").is_some() {
                                println!("  ink {ink:06X} over {back:06X} at {x},{y}: mine {mine:?} seen {seen:?}");
                            }
                        }
                    }
                }
            }
            println!("{px} px over {back:06X}: {eq} equal, {ne} differ");
            if ne > 0 && (back & 0xFF) == ((back >> 8) & 0xFF) && (back & 0xFF) == (back >> 16) {
                wrong.push(format!("{px} over {back:06X}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The white-on-black values of the 7 coverage levels (k of 6) GDI's ClearType gives.
const LEVELS: [i32; 7] = [0, 114, 155, 186, 212, 234, 255];

const BACKS: [u32; 12] = [0x000000, 0xFFFFFF, 0x404040, 0x808080, 0xC0C0C0, 0x434D58, 0xA7C0DC, 0xF1F5FB, 0x3A6EA5, 0xFF0000, 0x00FF00, 0x0000FF];
const INKS: [u32; 4] = [0x000000, 0xFFFFFF, 0x6D6D6D, 0x575757];

/// Mode 2 (`g.ps1`): "Shut down WMag" in four inks over twelve backgrounds. The coverage levels
/// come from white on black; every other ink and background is then a witness for the blend:
/// (ink channel, background channel, level) and the outputs seen.
fn blend_witnesses(px: i32) -> std::collections::BTreeMap<(i32, i32, i32), std::collections::BTreeMap<i32, usize>> {
    let shot = read_png(&shots().join(format!("seg-{px}-2-0.png")));
    let bh = 768 / 12;
    let (w, h) = (250, px * 2);
    // The levels of each pixel channel from white on black (band 0, ink 1).
    let level = |v: i32| LEVELS.iter().position(|&l| l == v);
    let mut out: std::collections::BTreeMap<(i32, i32, i32), std::collections::BTreeMap<i32, usize>> = Default::default();
    for y in 0..h {
        for x in 0..w {
            let base = rgb(shot.get(4 + 256 + x, 2 + y));
            for c in 0..3 {
                let Some(k) = level(base[c]) else { continue };
                for (b, &back) in BACKS.iter().enumerate() {
                    for (i, &ink) in INKS.iter().enumerate() {
                        let v = rgb(shot.get(4 + 256 * i as i32 + x, b as i32 * bh + 2 + y))[c];
                        let ch = |p: u32| ((p >> (16 - 8 * c)) & 0xFF) as i32;
                        *out.entry((ch(ink), ch(back), k as i32)).or_default().entry(v).or_default() += 1;
                    }
                }
            }
        }
    }
    out
}

#[test]
#[ignore = "a probe: prints what it finds in the owner's private Windows 7 captures; asserts nothing"]
fn probe_blend() {
    let px: i32 = std::env::var("PX").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
    let w = blend_witnesses(px);
    let mut ambiguous = 0;
    for ((ink, back, k), outs) in &w {
        if outs.len() > 1 {
            ambiguous += 1;
        }
        if std::env::var_os("ALL").is_some() || outs.len() > 1 {
            println!("ink {ink:3} back {back:3} k {k}: {outs:?}");
        }
    }
    println!("{} witnesses, {ambiguous} with more than one output", w.len());
    // Candidates: gamma g, blend in linear light, rounded.
    for g10 in [10, 12, 14, 16, 18, 20, 22, 23, 24] {
        let g = f64::from(g10) / 10.0;
        let (mut ok, mut bad) = (0, 0);
        for ((ink, back, k), outs) in &w {
            let dec = |v: i32| (f64::from(v) / 255.0).powf(g);
            let lin = (dec(*ink) * f64::from(*k) + dec(*back) * f64::from(6 - k)) / 6.0;
            let v = (lin.powf(1.0 / g) * 255.0).round() as i32;
            for (&o, &n) in outs {
                if o == v { ok += n } else { bad += n }
            }
        }
        println!("gamma {g}: {ok} exact, {bad} not");
    }
    // Tables as a blender would keep them: decode to N steps (rounded or floored), blend the
    // integers, encode back by the table's inverse (the nearest entry, or the last not above).
    let mut best = Vec::new();
    for g100 in (180..=260).step_by(2) {
        let g = f64::from(g100) / 100.0;
        for n in [255i64, 1023, 4095, 65535] {
            for dec_mode in 0..2 {
                let dec: Vec<i64> = (0..256)
                    .map(|v| {
                        let x = (f64::from(v) / 255.0).powf(g) * n as f64;
                        if dec_mode == 0 { x.round() as i64 } else { x.floor() as i64 }
                    })
                    .collect();
                for blend_mode in 0..2 {
                    for enc_mode in 0..3 {
                        let enc = |l: i64| -> i32 {
                            match enc_mode {
                                0 => (((l as f64) / n as f64).powf(1.0 / g) * 255.0).round() as i32,
                                1 => (0..256).rev().find(|&v| dec[v as usize] <= l).unwrap_or(0),
                                _ => (0..256).min_by_key(|&v| (dec[v as usize] - l).abs()).unwrap_or(0),
                            }
                        };
                        let (mut ok, mut bad) = (0usize, 0usize);
                        for ((ink, back, k), outs) in &w {
                            let s = dec[*ink as usize] * i64::from(*k) + dec[*back as usize] * i64::from(6 - k);
                            let l = if blend_mode == 0 { (s + 3) / 6 } else { s / 6 };
                            let v = enc(l);
                            for (&o, &c) in outs {
                                if o == v { ok += c } else { bad += c }
                            }
                        }
                        best.push((bad, format!("gamma {g} steps {n} dec {dec_mode} blend {blend_mode} enc {enc_mode}: {ok} exact")));
                    }
                }
            }
        }
    }
    // Eight-bit ramps both ways (the way Wine copies Windows: decode, blend with an alpha of
    // 0..255, encode).
    for g100 in (100..=260).step_by(5) {
        let g = f64::from(g100) / 100.0;
        let dec: Vec<i64> = (0..256).map(|v| ((f64::from(v) / 255.0).powf(g) * 255.0).round() as i64).collect();
        let enc: Vec<i32> = (0..256).map(|v| ((f64::from(v) / 255.0).powf(1.0 / g) * 255.0).round() as i32).collect();
        for amode in 0..3 {
            let alpha = |k: i32| -> i64 {
                match amode {
                    0 => (i64::from(k) * 255 + 3) / 6,
                    1 => i64::from(k) * 255 / 6,
                    _ => i64::from(k) * 256 / 6,
                }
                .min(255)
            };
            let (mut ok, mut bad) = (0usize, 0usize);
            for ((ink, back, k), outs) in &w {
                let a = alpha(*k);
                let l = (dec[*back as usize] * (255 - a) + dec[*ink as usize] * a + 127) / 255;
                let v = enc[l as usize];
                for (&o, &c) in outs {
                    if o == v { ok += c } else { bad += c }
                }
            }
            best.push((bad, format!("8-bit ramps gamma {g} alpha {amode}: {ok} exact")));
        }
    }
    // Floating point, fine gammas, and the sRGB curve; rounded, floored or ceiled at the end.
    let srgb_dec = |v: i32| {
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let srgb_enc = |l: f64| if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    for g1000 in (2100..=2350).step_by(10).chain([0]) {
        for end in 0..3 {
            let (mut ok, mut bad) = (0usize, 0usize);
            for ((ink, back, k), outs) in &w {
                let f = if g1000 == 0 {
                    srgb_enc((srgb_dec(*ink) * f64::from(*k) + srgb_dec(*back) * f64::from(6 - k)) / 6.0) * 255.0
                } else {
                    let g = f64::from(g1000) / 1000.0;
                    let dec = |v: i32| (f64::from(v) / 255.0).powf(g);
                    ((dec(*ink) * f64::from(*k) + dec(*back) * f64::from(6 - k)) / 6.0).powf(1.0 / g) * 255.0
                };
                let v = match end {
                    0 => f.round(),
                    1 => f.floor(),
                    _ => (f - 0.5).ceil(),
                } as i32;
                for (&o, &c) in outs {
                    if o == v { ok += c } else { bad += c }
                }
            }
            best.push((bad, format!("float gamma {} end {end}: {ok} exact", if g1000 == 0 { "sRGB".to_string() } else { format!("{}", f64::from(g1000) / 1000.0) })));
        }
    }
    best.sort();
    for b in best.iter().take(10) {
        println!("{} not exact: {}", b.0, b.1);
    }
    let g = 2.2f64;
    for ((ink, back, k), outs) in &w {
        let dec = |v: i32| (f64::from(v) / 255.0).powf(g);
        let lin = (dec(*ink) * f64::from(*k) + dec(*back) * f64::from(6 - k)) / 6.0;
        let f = lin.powf(1.0 / g) * 255.0;
        let o = *outs.keys().next().unwrap();
        if o != f.round() as i32 && *k > 0 && *k < 6 {
            println!("miss: ink {ink} back {back} k {k}: seen {o}, gamma 2.2 gives {f:.2}");
        }
    }
}

/// Coverage from black on white and from white on black, compared: per size the count of pixels
/// whose channels differ and the largest difference.
#[test]
#[ignore = "a probe: prints what it finds in the owner's private Windows 7 captures; asserts nothing"]
fn probe_coverage_agrees() {
    let list = chars();
    for px in [12, 15, 18, 21, 24] {
        let (cw, cols, per) = grid(px);
        let pages = (list.len() as i32 + per - 1) / per;
        let (mut same, mut differ, mut worst, mut inked) = (0, 0, 0, 0);
        let mut hist = std::collections::BTreeMap::new();
        for page in 0..pages {
            let (b, w) = (shots().join(format!("seg-{px}-0-{page}.png")), shots().join(format!("seg-{px}-1-{page}.png")));
            if !b.exists() || !w.exists() {
                println!("{px}: page {page} missing");
                continue;
            }
            let (b, w) = (read_png(&b), read_png(&w));
            for k in 0..per {
                if page * per + k >= list.len() as i32 {
                    break;
                }
                let (x0, y0) = ((k % cols) * cw, (k / cols) * cw);
                for y in y0..y0 + cw {
                    for x in x0..x0 + cw {
                        let (cb, cw_) = (rgb(b.get(x, y)), rgb(w.get(x, y)));
                        for c in 0..3 {
                            let (a, bb) = (255 - cb[c], cw_[c]);
                            if a == 0 && bb == 0 {
                                continue;
                            }
                            inked += 1;
                            if a == bb {
                                same += 1;
                            } else {
                                differ += 1;
                                worst = worst.max((a - bb).abs());
                                *hist.entry((bb, a)).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
        }
        println!("{px} px: {inked} inked channels, {same} agree, {differ} differ, worst {worst}");
        let mut top: Vec<_> = hist.into_iter().collect();
        top.sort_by(|a, b| b.1.cmp(&a.1));
        println!("  most often (white-on-black value, black-on-white coverage): {:?}", &top[..top.len().min(12)]);
    }
}
