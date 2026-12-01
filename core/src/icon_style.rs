//! Today's icons in the old style (the owner's choice, 2026-11-29: the study's recipe "R5").
//!
//! A picture that comes live from today's Windows for a program, file, shortcut or window, and that
//! Bevel95 does not replace by an original from `art/`, is shown in the 95, 98 and 2000 looks at True
//! Color the way the old icons were drawn: a hard edge, the old halftone colors with a light error
//! diffusion, and a one-pixel dark outline. The recipe is the study's own
//! (`private/probes/icon-style/round2/Round2.cs`, recipe R5), ported step by step so that it gives the
//! same pixels (`core/tests/icon_style.rs` compares it with the study's samples).
//!
//! The rule is by what a picture IS, not where it shows: only a picture read from Windows (a [`Live`])
//! can be converted ([`prepare`], called by the readers in `bevel-winkit` and the bar); the painters
//! ask [`shown`] for any picture they draw, and get the converted one only for a picture prepared
//! so. Originals from `art/` and Bevel95's own programs' pictures never are: they are never handed to
//! [`prepare`] as live, and a picture already of the old kind (no half-see-through pixel, at most 256
//! colors) is left as it is even when it comes from Windows (so Bevel95's own programs' icons, read
//! back from their files, stay as they are).
//!
//! Each picture is converted once and kept by its content (its size and pixels), never on the paint
//! path for a picture already seen. Not in the XP and 7 styles, and not at 16 or 256 colors (their
//! own rules stay: `colors16`). The settings.txt key `icon_style = modern` (by hand only) switches
//! it off.

use crate::fb::Icon;
use crate::theme::{BarStyle, Depth, Theme};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// The settings.txt key `icon_style`: `classic` (the default: today's icons in the old style) or
/// `modern` (today's pictures as Windows gives them). Written by nobody: a person adds it by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconStyle {
    Classic,
    Modern,
}

impl IconStyle {
    /// The key's value as settings.txt holds it; anything else is not a value (the default stays).
    pub fn from_setting(word: &str) -> Option<IconStyle> {
        match word.trim().to_ascii_lowercase().as_str() {
            "classic" => Some(IconStyle::Classic),
            "modern" => Some(IconStyle::Modern),
            _ => None,
        }
    }
}

/// The process's choice (read once at each program's start: `set_style`).
static MODERN: AtomicBool = AtomicBool::new(false);

/// Sets the process's choice (each program, from settings.txt at its start).
pub fn set_style(style: IconStyle) {
    MODERN.store(style == IconStyle::Modern, Ordering::Relaxed);
}

/// The process's choice (or, on a thread inside `with_style`, that one).
pub fn style() -> IconStyle {
    if let Some(style) = THREAD_STYLE.with(Cell::get) {
        return style;
    }
    if MODERN.load(Ordering::Relaxed) { IconStyle::Modern } else { IconStyle::Classic }
}

thread_local! {
    /// `with_style`'s choice for this thread only.
    static THREAD_STYLE: Cell<Option<IconStyle>> = const { Cell::new(None) };
}

/// Runs `f` with `style` in force on this thread only (the tests draw a scene both ways side by
/// side; no program uses it).
pub fn with_style<R>(style: IconStyle, f: impl FnOnce() -> R) -> R {
    let before = THREAD_STYLE.with(|s| s.replace(Some(style)));
    let out = f();
    THREAD_STYLE.with(|s| s.set(before));
    out
}

/// A picture as today's Windows gave it (read from a window, the shell's lists or a file). Only the
/// readers make one, and only a `Live` can be converted: an original from `art/` is an `Icon` and
/// can never be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live(Icon);

impl Live {
    /// A picture just read from Windows (never one of `art/`'s, never one of Bevel95's own).
    pub fn from_windows(icon: Icon) -> Live {
        Live(icon)
    }

    pub fn icon(&self) -> &Icon {
        &self.0
    }

    pub fn into_icon(self) -> Icon {
        self.0
    }
}

// ---------------------------------------------------------------------------------------------
// The measured numbers (the study's yardstick, `round2/yardstick.tsv`: the medians of eleven rich
// originals of Windows 98 and 2000).

/// The outline on the top and left sides: the fill beside it times this (lighter).
pub const OUTLINE_TOP_LEFT: f64 = 0.70;
/// The outline on the bottom and right sides: the fill beside it times this (near black).
pub const OUTLINE_BOTTOM_RIGHT: f64 = 0.12;
/// How much of each pixel's error is passed on (Floyd-Steinberg at half strength).
pub const DIFFUSION: f64 = 0.5;
/// A picture whose art reaches this alpha on its outer ring touches the border (no room for the
/// outline there): it is refitted from the largest picture.
pub const BORDER_ALPHA: u32 = 60;

// ---------------------------------------------------------------------------------------------
// The palette.

/// Windows' 20 static colors (the 16 and the four of the system palette's middle).
const STATIC20: [u32; 20] = [
    0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0xC0DCC0, 0xA6CAF0, 0xFFFBF0,
    0xA0A0A4, 0x808080, 0xFF0000, 0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
];

/// The old halftone palette as the project holds it (`private/probes/colors256/cut256.ps1`, the
/// study's `IconLab.Halftone`): the 6×6×6 cube, Internet Explorer's seven grays, and the static
/// colors not already in them; in that order (a tie goes to the first).
pub fn halftone() -> &'static [u32] {
    static PALETTE: OnceLock<Vec<u32>> = OnceLock::new();
    PALETTE.get_or_init(|| {
        let cube = [0u32, 0x33, 0x66, 0x99, 0xCC, 0xFF];
        let mut l = Vec::with_capacity(240);
        for r in cube {
            for g in cube {
                for b in cube {
                    l.push((r << 16) | (g << 8) | b);
                }
            }
        }
        for v in [0xF8u32, 0xF1, 0xEA, 0xE3, 0xDD, 0xD7, 0xCB] {
            l.push((v << 16) | (v << 8) | v);
        }
        for c in STATIC20 {
            if !l.contains(&c) {
                l.push(c);
            }
        }
        l
    })
}

/// The palette's color nearest to `p` (0xRRGGBB), by the study's weighted distance (3, 4, 2).
pub fn nearest(p: u32, pal: &[u32]) -> u32 {
    let (r, g, b) = (ch(p, 16), ch(p, 8), ch(p, 0));
    let mut best = pal[0];
    let mut bd = i32::MAX;
    for &c in pal {
        let (dr, dg, db) = (r - ch(c, 16), g - ch(c, 8), b - ch(c, 0));
        let d = dr * dr * 3 + dg * dg * 4 + db * db * 2;
        if d < bd {
            bd = d;
            best = c;
        }
    }
    best
}

fn ch(p: u32, shift: u32) -> i32 {
    ((p >> shift) & 0xFF) as i32
}

// ---------------------------------------------------------------------------------------------
// The steps.

fn alpha(im: &Icon, x: i32, y: i32) -> u32 {
    if x < 0 || y < 0 || x >= im.width || y >= im.height { 0 } else { im.pixels[(y * im.width + x) as usize] >> 24 }
}

fn opaque(im: &Icon, x: i32, y: i32) -> bool {
    alpha(im, x, y) >= 128
}

fn color(im: &Icon, x: i32, y: i32) -> u32 {
    im.pixels[(y * im.width + x) as usize] & 0x00FF_FFFF
}

fn empty(w: i32, h: i32) -> Icon {
    Icon { width: w, height: h, pixels: vec![0; (w * h).max(0) as usize] }
}

/// Whether the picture has art (alpha at least `cut`) on its outer ring: a full outline would not fit.
pub fn touches_border(im: &Icon, cut: u32) -> bool {
    (0..im.height).any(|y| {
        (0..im.width).any(|x| (x == 0 || y == 0 || x == im.width - 1 || y == im.height - 1) && alpha(im, x, y) >= cut)
    })
}

fn to_linear() -> &'static [f64; 256] {
    static TABLE: OnceLock<[f64; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = [0.0; 256];
        for (i, v) in t.iter_mut().enumerate() {
            let c = i as f64 / 255.0;
            *v = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        }
        t
    })
}

fn from_linear(l: f64) -> i32 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round_ties_even() as i32
}

/// The picture shrunk to `size`×`size` by an area average weighted by alpha, colors averaged in
/// linear light (the study's `IconLab.Shrink(.., linear: true)`, with its rounding: half to even).
pub fn shrink_linear(s: &Icon, size: i32) -> Icon {
    if s.width == size {
        return s.clone();
    }
    let lin = to_linear();
    let (w, h) = (s.width, s.height);
    let mut o = empty(size, size);
    for oy in 0..size {
        for ox in 0..size {
            let (y0, y1, x0, x1) = (oy * h, (oy + 1) * h, ox * w, (ox + 1) * w);
            let (mut sa, mut total) = (0.0f64, 0.0f64);
            let mut sc = [0.0f64; 3];
            for iy in y0 / size..(y1 + size - 1) / size {
                let wy = ((iy + 1) * size).min(y1) - (iy * size).max(y0);
                let wy = wy.max(0) as f64;
                for ix in x0 / size..(x1 + size - 1) / size {
                    let wx = ((ix + 1) * size).min(x1) - (ix * size).max(x0);
                    let wt = wy * wx.max(0) as f64;
                    let p = s.pixels[(iy * w + ix) as usize];
                    let a = (p >> 24) as f64 * wt;
                    sa += a;
                    total += wt;
                    for (k, c) in sc.iter_mut().enumerate() {
                        let v = ((p >> (16 - 8 * k)) & 255) as usize;
                        *c += lin[v] * a;
                    }
                }
            }
            let a = (sa / total.max(1.0)).round_ties_even() as i32;
            if a == 0 || sa == 0.0 {
                continue;
            }
            let mut px = (a as u32) << 24;
            for (k, c) in sc.iter().enumerate() {
                px |= (from_linear(c / sa).clamp(0, 255) as u32) << (16 - 8 * k);
            }
            o.pixels[(oy * size + ox) as usize] = px;
        }
    }
    o
}

/// The art of `big` cropped to what is visible (alpha at least 16), made square around its middle,
/// shrunk in linear light to `size - 2` and put in the middle of a `size` box: a full outline then
/// fits on every side.
pub fn fit_with_margin(big: &Icon, size: i32) -> Icon {
    let (mut x0, mut y0, mut x1, mut y1) = (big.width, big.height, -1, -1);
    for y in 0..big.height {
        for x in 0..big.width {
            if alpha(big, x, y) >= 16 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x1 < 0 {
        return empty(size, size);
    }
    let (cw, chh) = (x1 - x0 + 1, y1 - y0 + 1);
    let side = cw.max(chh);
    let mut sq = empty(side, side);
    let (ox, oy) = ((side - cw) / 2, (side - chh) / 2);
    for y in 0..chh {
        for x in 0..cw {
            sq.pixels[((y + oy) * side + x + ox) as usize] = big.pixels[((y0 + y) * big.width + x0 + x) as usize];
        }
    }
    let small = shrink_linear(&sq, size - 2);
    let mut o = empty(size, size);
    for y in 0..size - 2 {
        for x in 0..size - 2 {
            o.pixels[((y + 1) * size + x + 1) as usize] = small.pixels[(y * (size - 2) + x) as usize];
        }
    }
    o
}

/// Step 1, the source: the picture's own frame when its art leaves room for the outline, else the
/// largest picture (or, without one, the frame itself) fitted with a margin.
pub fn source(own: &Icon, big: Option<&Icon>) -> Icon {
    if !touches_border(own, BORDER_ALPHA) {
        return own.clone();
    }
    fit_with_margin(big.unwrap_or(own), own.width)
}

/// Step 2, the hard edge: alpha of 128 and more is kept; a pixel of alpha 48 and more that is a
/// ridge of alpha (no weaker than both its neighbours across some direction, both of them below the
/// cut) is kept too, so a thin stroke whose middle is below half does not vanish. The colors are
/// straight already (`bevel_winkit::icon` un-premultiplies them), so a kept edge pixel keeps its own
/// color: no dark fringe.
pub fn hard_edge(s: &Icon) -> Icon {
    let dirs = [(1, 0), (0, 1), (1, 1), (1, -1)];
    let mut o = empty(s.width, s.height);
    for y in 0..s.height {
        for x in 0..s.width {
            let a = alpha(s, x, y);
            let mut keep = a >= 128;
            if !keep && a >= 48 {
                keep = dirs.iter().any(|&(dx, dy)| {
                    let (l, r) = (alpha(s, x - dx, y - dy), alpha(s, x + dx, y + dy));
                    a >= l && a >= r && l < 128 && r < 128
                });
            }
            if keep {
                o.pixels[(y * s.width + x) as usize] = s.pixels[(y * s.width + x) as usize] | 0xFF00_0000;
            }
        }
    }
    o
}

/// Step 4's cells, before their colors are snapped: every see-through pixel beside the art (its four
/// neighbours) with a dark shade of the fill beside it (the pixel two steps inside where there is
/// one): `top_left` times that color where the art lies to its right or below, `bottom_right` times
/// where it lies to its left or above. (pixel index, 0xRRGGBB)
pub fn outline_cells(art: &Icon, top_left: f64, bottom_right: f64) -> Vec<(usize, u32)> {
    let d = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut cells = Vec::new();
    for y in 0..art.height {
        for x in 0..art.width {
            if opaque(art, x, y) {
                continue;
            }
            let (mut r, mut g, mut b, mut n) = (0.0f64, 0.0f64, 0.0f64, 0);
            let mut shadow = false;
            for &(dx, dy) in &d {
                let (ax, ay) = (x + dx, y + dy);
                if !opaque(art, ax, ay) {
                    continue;
                }
                let (fx, fy) = (ax + dx, ay + dy);
                let f = if opaque(art, fx, fy) { color(art, fx, fy) } else { color(art, ax, ay) };
                r += ch(f, 16) as f64;
                g += ch(f, 8) as f64;
                b += ch(f, 0) as f64;
                n += 1;
                if dx == -1 || dy == -1 {
                    shadow = true;
                }
            }
            if n == 0 {
                continue;
            }
            let m = if shadow { bottom_right } else { top_left };
            let n = n as f64;
            let c = |v: f64| (v / n * m).min(255.0) as u32;
            cells.push(((y * art.width + x) as usize, (c(r) << 16) | (c(g) << 8) | c(b)));
        }
    }
    cells
}

fn round_clamp(v: f64) -> u32 {
    (v.round_ties_even() as i64).clamp(0, 255) as u32
}

/// Step 3: each art pixel the nearest color of `pal`, Floyd-Steinberg error diffusion at
/// `strength` (0..1), errors passed only between art pixels.
pub fn diffuse(art: &Icon, pal: &[u32], strength: f64) -> Icon {
    let (w, h) = (art.width, art.height);
    let mut o = art.clone();
    let mut err = vec![0.0f64; (w * h * 3) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let p = art.pixels[i];
            if p >> 24 < 128 {
                o.pixels[i] = 0;
                continue;
            }
            let r = ch(p, 16) as f64 + err[i * 3];
            let g = ch(p, 8) as f64 + err[i * 3 + 1];
            let b = ch(p, 0) as f64 + err[i * 3 + 2];
            let want = (round_clamp(r) << 16) | (round_clamp(g) << 8) | round_clamp(b);
            let q = nearest(want, pal);
            o.pixels[i] = 0xFF00_0000 | q;
            let er = (r - ch(q, 16) as f64) * strength;
            let eg = (g - ch(q, 8) as f64) * strength;
            let eb = (b - ch(q, 0) as f64) * strength;
            let mut push = |xx: i32, yy: i32, f: f64| {
                if xx < 0 || xx >= w || yy >= h {
                    return;
                }
                let j = (yy * w + xx) as usize;
                if art.pixels[j] >> 24 < 128 {
                    return;
                }
                err[j * 3] += er * f;
                err[j * 3 + 1] += eg * f;
                err[j * 3 + 2] += eb * f;
            };
            push(x + 1, y, 7.0 / 16.0);
            push(x - 1, y + 1, 3.0 / 16.0);
            push(x, y + 1, 5.0 / 16.0);
            push(x + 1, y + 1, 1.0 / 16.0);
        }
    }
    o
}

/// The whole recipe (R5) for one live picture: the source (refitted from `big` when the art
/// touches the border), the hard edge, the colors snapped to the halftone palette with diffusion at
/// half strength, and the outline (its colors snapped too).
pub fn convert(own: &Live, big: Option<&Live>) -> Icon {
    convert_icon(own.icon(), big.map(Live::icon))
}

fn convert_icon(own: &Icon, big: Option<&Icon>) -> Icon {
    convert_ways(own, big).0
}

/// Which form a picture was converted in (`convert_ways`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The whole recipe R5.
    Full,
    /// The hard edge and the palette, without the outline (a picture of thin lines whose gaps the
    /// outline would fill).
    NoOutline,
    /// The source with only its alpha cut at half (the hard edge itself closed the gaps).
    AlphaCut,
}

/// A picture needs at least this many enclosed see-through pixels (`enclosed`) before its
/// conversion is judged: a picture with fewer has no inner detail the outline could fill.
pub const ENCLOSED_MIN: usize = 6;

/// The see-through pixels of `im` enclosed by its art: not reachable from the picture's edge
/// through see-through pixels (four neighbours). The inner gaps of a picture drawn in lines.
pub fn enclosed(im: &Icon) -> usize {
    let (w, h) = (im.width, im.height);
    let clear = |x: i32, y: i32| im.pixels[(y * w + x) as usize] >> 24 < 128;
    let mut reached = vec![false; (w * h) as usize];
    let mut stack: Vec<(i32, i32)> = Vec::new();
    for x in 0..w {
        stack.push((x, 0));
        stack.push((x, h - 1));
    }
    for y in 0..h {
        stack.push((0, y));
        stack.push((w - 1, y));
    }
    while let Some((x, y)) = stack.pop() {
        if x < 0 || y < 0 || x >= w || y >= h || reached[(y * w + x) as usize] || !clear(x, y) {
            continue;
        }
        reached[(y * w + x) as usize] = true;
        stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| clear(x, y) && !reached[(y * w + x) as usize]).count()
}

/// A converted picture this dark (`dark_share`) or darker, having lost its inner gaps, is a blob.
pub const DARK_BLOB: f64 = 0.5;

/// Whether `result` became a dark blob of `before`: `before` has at least `ENCLOSED_MIN` enclosed
/// see-through pixels, `result` keeps fewer than half of them, and at least `DARK_BLOB` of
/// `result`'s opaque pixels are near-black. (The study's twelve: the most enclosed is the Microsoft
/// Store's 32 with 24, kept 0, but only 0.07 dark; Terminal's 32 is 0.60 dark with none enclosed.
/// Today's ChatGPT: 305 enclosed at 32, 96 kept, 1.00 dark; 58 at 16, 2 kept, 1.00 dark.)
pub fn lost_detail(before: &Icon, result: &Icon) -> bool {
    let had = enclosed(before);
    had >= ENCLOSED_MIN && enclosed(result) * 2 < had && dark_share(result) >= DARK_BLOB
}

/// The share (0..1) of `im`'s opaque pixels that are near-black (no channel above 63).
pub fn dark_share(im: &Icon) -> f64 {
    let opaque: Vec<u32> = im.pixels.iter().copied().filter(|p| p >> 24 >= 128).collect();
    if opaque.is_empty() {
        return 0.0;
    }
    opaque.iter().filter(|&&p| [16, 8, 0].iter().all(|&s| (p >> s) & 0xFF < 64)).count() as f64 / opaque.len() as f64
}

/// The source with only its alpha cut at half: what is 128 and more opaque in its own color, the
/// rest see-through.
pub fn alpha_cut(s: &Icon) -> Icon {
    let mut o = s.clone();
    for p in &mut o.pixels {
        *p = if *p >> 24 >= 128 { *p | 0xFF00_0000 } else { 0 };
    }
    o
}

/// The conversion and the form it took. R5 as the study made it, unless the outline filled most of
/// the hard-edged picture's enclosed gaps (`lost_detail`: a picture of thin lines turned into a dark
/// blob; the owner, 2026-12-01: "a fallback in that rare case"); then the hard edge and palette
/// without the outline, unless the hard edge itself already closed most of the alpha-cut source's
/// gaps; then the alpha-cut source alone.
pub fn convert_ways(own: &Icon, big: Option<&Icon>) -> (Icon, Way) {
    let src = source(own, big);
    let art = hard_edge(&src);
    let cells = outline_cells(&art, OUTLINE_TOP_LEFT, OUTLINE_BOTTOM_RIGHT);
    let pal = halftone();
    let plain = diffuse(&art, pal, DIFFUSION);
    let mut out = plain.clone();
    for (i, c) in cells {
        out.pixels[i] = 0xFF00_0000 | nearest(c, pal);
    }
    if !lost_detail(&art, &out) {
        return (out, Way::Full);
    }
    let cut = alpha_cut(&src);
    if !lost_detail(&cut, &plain) {
        return (plain, Way::NoOutline);
    }
    (cut, Way::AlphaCut)
}

/// A picture already of the old kind: no half-see-through pixel and at most 256 colors (every
/// original icon of Windows 95, 98 and 2000, Bevel95's own programs' pictures read back from their
/// files, an old program's icon). Left as it is.
pub fn already_old(icon: &Icon) -> bool {
    if icon.pixels.iter().any(|&p| !matches!(p >> 24, 0 | 0xFF)) {
        return false;
    }
    let mut colors: Vec<u32> = icon.pixels.iter().filter(|&&p| p >> 24 != 0).map(|&p| p & 0x00FF_FFFF).collect();
    colors.sort_unstable();
    colors.dedup();
    colors.len() <= 256
}

// ---------------------------------------------------------------------------------------------
// The store: each picture converted once, kept by its content.

/// At most this many converted pictures are kept (a 32×32 and its conversion: 8 KB); the least used
/// quarter goes when more come (as the shell pictures' store, `shell::STORE_MOST`).
pub const STORE_MOST: usize = 2048;

struct Entry {
    original: Icon,
    converted: Arc<Icon>,
    used: u64,
}

#[derive(Default)]
struct Store {
    map: HashMap<u64, Entry>,
    clock: u64,
}

static STORE: Mutex<Option<Store>> = Mutex::new(None);

/// A fingerprint of a picture's size and pixels (FNV-1a over whole pixels: quick on the paint
/// path); a hit is checked against the picture itself.
fn key(icon: &Icon) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: u32| {
        h ^= v as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    eat(icon.width as u32);
    eat(icon.height as u32);
    for &p in &icon.pixels {
        eat(p);
    }
    h
}

fn lookup(icon: &Icon) -> Option<Arc<Icon>> {
    let k = key(icon);
    let mut store = STORE.lock().ok()?;
    let s = store.as_mut()?;
    s.clock += 1;
    let now = s.clock;
    let e = s.map.get_mut(&k)?;
    if e.original != *icon {
        return None;
    }
    e.used = now;
    Some(e.converted.clone())
}

fn insert(original: Icon, converted: Icon) -> Arc<Icon> {
    let converted = Arc::new(converted);
    let k = key(&original);
    if let Ok(mut store) = STORE.lock() {
        let s = store.get_or_insert_with(Store::default);
        s.clock += 1;
        let used = s.clock;
        s.map.insert(k, Entry { original, converted: converted.clone(), used });
        if s.map.len() > STORE_MOST {
            let mut uses: Vec<(u64, u64)> = s.map.iter().map(|(&k, e)| (e.used, k)).collect();
            uses.sort_unstable();
            for (_, k) in uses.into_iter().take(STORE_MOST / 4) {
                s.map.remove(&k);
            }
        }
    }
    converted
}

/// How many converted pictures the store holds (for the tests and the log).
pub fn store_size() -> usize {
    STORE.lock().ok().and_then(|s| s.as_ref().map(|s| s.map.len())).unwrap_or(0)
}

/// Called by every reader of a live picture, off the paint path: converts it once (its largest
/// picture asked from `big` only when its art touches the border and it was not converted before)
/// and keeps the result by its content. Hands the picture back unchanged: what is stored where it
/// was read stays today's picture (16 and 256 colors convert that by their own rule); the painters
/// find the conversion through `shown`. Does nothing with `icon_style = modern`, or for a picture
/// already of the old kind.
pub fn prepare(own: Live, big: impl FnOnce() -> Option<Live>) -> Icon {
    let icon = own.icon();
    if style() == IconStyle::Modern
        || icon.width != icon.height
        || icon.width < 3
        || lookup(icon).is_some()
        || already_old(icon)
    {
        return own.into_icon();
    }
    let big = if touches_border(icon, BORDER_ALPHA) { big() } else { None };
    let converted = convert(&own, big.as_ref());
    let icon = own.into_icon();
    insert(icon.clone(), converted);
    icon
}

/// Whether `theme` shows today's pictures in the old style: the 95, 98 and 2000 looks (the classic
/// bar style) at True Color, unless `icon_style = modern`.
pub fn applies(theme: &Theme) -> bool {
    theme.depth == Depth::TrueColor && theme.bar_style == BarStyle::Classic && style() == IconStyle::Classic
}

/// The picture as `theme` draws it if it is a prepared live picture: its conversion. `None` for
/// every other picture (an original, Bevel95's own, one never read live) and where the conversion
/// does not apply. A lookup only, never a conversion.
pub fn shown(theme: &Theme, icon: &Icon) -> Option<Arc<Icon>> {
    if !applies(theme) {
        return None;
    }
    // A program of the icon pack: its hand-made picture (`icon_pack`).
    if let Some(packed) = crate::icon_pack::shown_any(icon, icon.width) {
        return Some(packed);
    }
    lookup(icon)
}

/// A small picture made from a live large one (a folder's Small Icons, List and Details views
/// showing a picture read only at 32×32): `small` is `large` averaged down. When `large` was
/// prepared (so it is live), the small one is converted too, refitted from `large` as the study's
/// 16×16 pictures are from the largest; once, then kept like any other.
pub fn shown_small(theme: &Theme, large: &Icon, small: &Icon) -> Option<Arc<Icon>> {
    if !applies(theme) {
        return None;
    }
    if let Some(packed) = crate::icon_pack::shown_any(large, small.width) {
        return Some(packed);
    }
    if let Some(done) = lookup(small) {
        return Some(done);
    }
    lookup(large)?;
    if already_old(small) {
        return None;
    }
    let converted = convert_icon(small, Some(large));
    Some(insert(small.clone(), converted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: i32, color: u32) -> Icon {
        Icon { width: w, height: w, pixels: vec![color; (w * w) as usize] }
    }

    /// A square of `color` with see-through around it (`margin` pixels).
    fn square(size: i32, margin: i32, color: u32) -> Icon {
        let mut im = empty(size, size);
        for y in margin..size - margin {
            for x in margin..size - margin {
                im.pixels[(y * size + x) as usize] = color;
            }
        }
        im
    }

    /// Every see-through 4-neighbour of the art is an outline pixel after, and no art pixel has a
    /// neighbour outside the box (the study's `MissingOutline`).
    fn missing_outline(art: &Icon, done: &Icon) -> usize {
        let mut missing = 0;
        for y in 0..art.height {
            for x in 0..art.width {
                if !opaque(art, x, y) {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= art.width || ny >= art.height {
                        missing += 1;
                    } else if !opaque(art, nx, ny) && !opaque(done, nx, ny) {
                        missing += 1;
                    }
                }
            }
        }
        missing
    }

    #[test]
    fn the_palette_is_the_cube_the_grays_and_the_static_colors() {
        let p = halftone();
        assert_eq!(p.len(), 216 + 7 + 12);
        assert_eq!(p[0], 0x000000);
        assert_eq!(p[215], 0xFFFFFF);
        assert_eq!(p[216], 0xF8F8F8);
        assert_eq!(p[223], 0x800000);
        for c in STATIC20 {
            assert!(p.contains(&c), "{c:06X}");
        }
    }

    #[test]
    fn the_palette_snap_keeps_its_own_colors_and_takes_the_nearest() {
        let p = halftone();
        for &c in p {
            assert_eq!(nearest(c, p), c);
        }
        assert_eq!(nearest(0x101010, p), 0x000000);
        assert_eq!(nearest(0x7E8081, p), 0x808080);
        assert_eq!(nearest(0xC1C0C2, p), 0xC0C0C0);
        // A pale blue goes to the static sky blue, not to aqua.
        assert_eq!(nearest(0xA8C8F0, p), 0xA6CAF0);
    }

    #[test]
    fn the_hard_edge_cuts_at_half_and_keeps_colors_without_a_fringe() {
        // A soft edge 0, 40, 140, 255 of pure red: 40 goes (below 48), 140 is kept opaque and
        // pure red (straight colors: no dark fringe).
        let alphas = [0u32, 40, 140, 255];
        let row = Icon { width: 4, height: 1, pixels: alphas.iter().map(|&a| (a << 24) | 0xFF0000).collect() };
        assert_eq!(hard_edge(&row).pixels, vec![0, 0, 0xFFFF_0000, 0xFFFF_0000]);
        // A pixel of 90 among stronger ones (140 around it) is no ridge: cut.
        let mut im = Icon { width: 3, height: 3, pixels: vec![(140 << 24) | 0x00FF00; 9] };
        im.pixels[4] = (90 << 24) | 0x00FF00;
        let hard = hard_edge(&im);
        assert_eq!(hard.pixels[4], 0);
        assert_eq!(hard.pixels[0], 0xFF00_FF00);
    }

    #[test]
    fn a_thin_stroke_below_half_is_kept() {
        // A vertical line of alpha 90 between pixels of alpha 30: a ridge, kept.
        let mut im = empty(5, 5);
        for y in 0..5 {
            for x in 0..5 {
                let a: u32 = if x == 2 {
                    90
                } else if x == 1 || x == 3 {
                    30
                } else {
                    0
                };
                im.pixels[(y * 5 + x) as usize] = (a << 24) | 0x123456;
            }
        }
        let hard = hard_edge(&im);
        for y in 0..5 {
            assert_eq!(hard.pixels[(y * 5 + 2) as usize], 0xFF12_3456);
            assert_eq!(hard.pixels[(y * 5 + 1) as usize], 0);
        }
        // Too faint (below 48): gone.
        let faint = Icon { width: 3, height: 1, pixels: vec![0, 40 << 24, 0] };
        assert_eq!(hard_edge(&faint).pixels, vec![0, 0, 0]);
    }

    #[test]
    fn the_diffusion_runs_at_half_strength() {
        // 1A1A1A lies between black and 333333 (nearer the latter).
        let im = flat(16, 0xFF1A_1A1A);
        let count = |s: f64| diffuse(&im, halftone(), s).pixels.iter().filter(|&&p| p == 0xFF00_0000).count();
        assert_eq!(count(0.0), 0);
        assert!(count(0.5) > 0);
        assert_ne!(diffuse(&im, halftone(), 0.5), diffuse(&im, halftone(), 1.0));
        // The first pixels by hand: 26 -> 333333 (error -25, half -12.5); the next gets 7/16 of it:
        // 26 - 5.47 = 20.5 -> black.
        let d = diffuse(&im, halftone(), 0.5);
        assert_eq!(d.pixels[0], 0xFF33_3333);
        assert_eq!(d.pixels[1], 0xFF00_0000);
        assert_eq!(DIFFUSION, 0.5);
    }

    #[test]
    fn errors_pass_only_between_art_pixels() {
        let mut im = flat(4, 0xFF1A_1A1A);
        im.pixels[1] = 0;
        let d = diffuse(&im, halftone(), 0.5);
        assert_eq!(d.pixels[1], 0);
        // Pixel 2 got nothing from pixel 0 across the see-through one, nor from pixel 1.
        assert_eq!(d.pixels[2], 0xFF33_3333);
    }

    #[test]
    fn the_outline_is_lighter_top_left_and_near_black_bottom_right() {
        let art = square(8, 2, 0xFF80_8080);
        let cells: HashMap<usize, u32> =
            outline_cells(&art, OUTLINE_TOP_LEFT, OUTLINE_BOTTOM_RIGHT).into_iter().collect();
        // Left of the square: 128 × 0.70 = 89.6 -> 89 (59); right of it: 128 × 0.12 = 15.36 -> 15.
        assert_eq!(cells[&(3 * 8 + 1)], 0x595959);
        assert_eq!(cells[&(1 * 8 + 3)], 0x595959);
        assert_eq!(cells[&(3 * 8 + 6)], 0x0F0F0F);
        assert_eq!(cells[&(6 * 8 + 3)], 0x0F0F0F);
        // Diagonal corners are no outline (four neighbours only); 4 sides × 4 cells.
        assert!(!cells.contains_key(&(1 * 8 + 1)));
        assert_eq!(cells.len(), 16);
        // Snapped: 595959 -> 666666, 0F0F0F -> black.
        let out = convert_icon(&art, None);
        assert_eq!(out.pixels[3 * 8 + 1], 0xFF66_6666);
        assert_eq!(out.pixels[3 * 8 + 6], 0xFF00_0000);
        assert_eq!(out.pixels[3 * 8 + 3], 0xFF80_8080);
    }

    #[test]
    fn art_touching_the_border_is_refitted_and_the_outline_is_complete() {
        // A full 32×32 picture with a soft gradient, and a larger one of the same.
        let grad = |size: i32| Icon {
            width: size,
            height: size,
            pixels: (0..size * size).map(|i| 0xFF00_0000 | ((i % size * 255 / size) as u32) << 16 | 0x40A0).collect(),
        };
        let own = grad(32);
        assert!(touches_border(&own, BORDER_ALPHA));
        let out = convert(&Live::from_windows(own.clone()), Some(&Live::from_windows(grad(64))));
        let art = hard_edge(&source(&own, Some(&grad(64))));
        assert!(!touches_border(&art, 1));
        assert_eq!(missing_outline(&art, &out), 0);
        // The outer ring is the outline, the corners see-through.
        assert_eq!(out.pixels[0], 0);
        assert!(out.pixels[1] >> 24 == 0xFF);
        // Without a larger picture, the frame itself is fitted.
        let alone = convert(&Live::from_windows(own.clone()), None);
        assert_eq!(missing_outline(&hard_edge(&source(&own, None)), &alone), 0);
        // At 16 too.
        let small = grad(16);
        let out16 = convert(&Live::from_windows(small.clone()), Some(&Live::from_windows(grad(64))));
        assert_eq!(missing_outline(&hard_edge(&source(&small, Some(&grad(64)))), &out16), 0);
    }

    #[test]
    fn a_picture_of_the_old_kind_is_left_alone() {
        // Hard alpha, four colors: as an original (or Bevel95's own program read back) is.
        let mut old = square(16, 1, 0xFF00_0080);
        old.pixels[20] = 0xFFFF_FFFF;
        assert!(already_old(&old));
        let before = store_size();
        let back = prepare(Live::from_windows(old.clone()), || panic!("no larger picture is asked for"));
        assert_eq!(back, old);
        assert!(lookup(&old).is_none());
        assert!(store_size() <= before + 1);
        // A soft pixel makes it today's.
        old.pixels[0] = 0x8000_0000;
        assert!(!already_old(&old));
    }

    #[test]
    fn a_prepared_picture_shows_converted_only_where_it_applies() {
        // Made-up, soft-edged, unlike any other test's.
        let mut live = square(16, 3, 0xFF3A_7BD5);
        for (i, p) in live.pixels.iter_mut().enumerate() {
            if *p == 0 && i % 3 == 0 {
                *p = 0x6011_2233;
            }
        }
        let back = prepare(Live::from_windows(live.clone()), || None);
        assert_eq!(back, live, "the reader keeps today's picture");
        let c = shown(&crate::theme::WIN98, &live).expect("converted in 98 at True Color");
        assert_ne!(*c, live);
        assert!(shown(&crate::theme::WIN95, &live).is_some());
        assert!(shown(&crate::theme::WIN2000, &live).is_some());
        assert!(shown(&crate::theme::WIN98_16, &live).is_none());
        assert!(shown(&crate::theme::WIN98_256, &live).is_none());
        assert!(shown(&crate::theme::WINXP, &live).is_none());
        assert!(shown(&crate::theme::WIN7, &live).is_none());
        // A picture never prepared (an original) is never converted.
        let art = square(16, 3, 0xFF3A_7BD6);
        assert!(shown(&crate::theme::WIN98, &art).is_none());
        // Its small form, made from it, converts once.
        let large = square(32, 4, 0x80FF_0000 | 0x0055AA);
        let large_live = prepare(Live::from_windows(large.clone()), || None);
        let small = large_live.downscaled(16);
        assert!(shown_small(&crate::theme::WIN98, &large, &small).is_some());
        assert!(shown_small(&crate::theme::WIN98, &art, &art).is_none());
    }

    #[test]
    fn the_setting_reads_its_two_words() {
        assert_eq!(IconStyle::from_setting("classic"), Some(IconStyle::Classic));
        assert_eq!(IconStyle::from_setting(" Modern "), Some(IconStyle::Modern));
        assert_eq!(IconStyle::from_setting("old"), None);
        assert_eq!(style(), IconStyle::Classic);
    }
}
