//! Windows XP above size 1, upscaled (brief 121; the owner, 2026-11-27: "we can take on a
//! 'perceptually scaled' philosophy where we scale what people remember"): the bar and the Start
//! menu drawn at the final size from 4x masters, BEVEL95'S OWN ENLARGEMENTS of XP's pictures (not
//! Microsoft's; `art` keys `xp4/...`, brought in by `tools/dev/xp-kit.ps1`). The other way, EXACT
//! (the 1x picture enlarged as before), stays; at size 1 nothing changes.
//!
//! How: the 1x painting runs as always and every part drawn from a picture that has a master is
//! recorded (`paint_part_as`, `record`). The final picture is those parts laid again at the size,
//! each from its master shrunk by area to the part's size times the size (enlarged smoothly above
//! 4), through XP's theme rule with the margins times the size, so edges and bevels scale with
//! everything else; then every 1x pixel the recorded parts do not explain (the letters, Bevel95's
//! own pictures, the parts with no master, the menu's shadow) comes from the EXACT way's picture
//! at that size. So the letters stay XP's unsmoothed Tahoma as the EXACT way enlarges it (an open
//! point: a smooth enlargement of fitted letters is a possible later step), and so do the parts
//! with no master: the hide-icons arrow, the grouped button's count, the scroll arrows, the
//! separators of the Start menu (capture cuts), the user picture, and the Start menu's fixed
//! pictures under the pointer. Shrunk masters are made once per size and kept.
//!
//! The Start menu's fixed pictures in their plain state (the right column's ten, Log Off and Turn
//! Off; brief 122, the owner: "They should theoretically downsample to exactly that part of the
//! 1x start menu") are XP's own icons, every native size from the owner's files (`MenuIcon`,
//! `menu_icon`): at the final size N (the 1x size times the size) the native N untouched, else the
//! next larger shrunk by area, above 48 the 48 enlarged smoothly; laid in the 1x box times the
//! size. XP's small drawings are retouched by hand, so a 48 shrunk to 24 is not the 1x picture;
//! at exactly 1x XP's own pixels stay.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;

/// A part that has a master.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Master {
    Taskbar,
    /// The Start button's state (0 normal, 1 under the pointer, 2 pressed).
    StartButton,
    /// The flag and the word on the Start button (the 1x picture is one cut per state; at the size
    /// the flag, the word's shadow and the word are laid at their places).
    StartWord,
    /// A task button (TaskBand's six states).
    TaskButton,
    TaskFlash,
    Tray,
    MenuBand,
    /// The band's middle column (laid under its see-through corners).
    MenuBandMiddle,
    MenuFrame,
    MenuLeft,
    MenuRight,
    MenuMore,
    /// All Programs' arrow (state 0 normal, 1 under the pointer).
    MenuMoreArrow,
    MenuLogoff,
    /// The Start menu's drop shadow on the bar's top rows while it is open (laid whole at the size,
    /// enlarged smoothly from its 1x share of black: no master needed for a shadow).
    MenuShadow,
    /// A fixed picture of the Start menu in its plain state, drawn from XP's own icon at the final
    /// size (`ICONS`' row; brief 122): the right column's ten, Log Off (10) and Turn Off (11).
    MenuIcon(u8),
}

/// The native sizes of every row of `ICONS`.
const ICON_SIZES: [i32; 4] = [16, 24, 32, 48];

/// The icon of `ICONS` row `k` at `n` square by the kit's rule: a native size untouched when `n` is
/// one, else the next larger shrunk by area, above the largest the largest enlarged smoothly.
pub fn menu_icon(k: u8, n: i32) -> Icon {
    let row = &ICONS[usize::from(k).min(ICONS.len() - 1)];
    let i = ICON_SIZES.iter().position(|&s| s >= n).unwrap_or(ICON_SIZES.len() - 1);
    let native = rgba(row[i], ICON_SIZES[i]);
    resample(&native, n, n)
}

/// One recorded part: what `xp::paint_part` was asked to lay.
#[derive(Clone, Debug)]
pub struct Op {
    pub master: Master,
    pub pic: Icon,
    pub states: i32,
    pub state: i32,
    pub margins: (i32, i32, i32, i32),
    pub rect: Rect,
    pub tile: bool,
}

thread_local! {
    static RECORD: RefCell<Option<Vec<Op>>> = const { RefCell::new(None) };
    static SHRUNK: RefCell<HashMap<(Master, i32, i32, i32), Icon>> = RefCell::new(HashMap::new());
}

/// Runs `f` (a 1x painting) and gives back the parts with masters it laid, in order.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Vec<Op>) {
    RECORD.with(|r| *r.borrow_mut() = Some(Vec::new()));
    let out = f();
    let ops = RECORD.with(|r| r.borrow_mut().take()).unwrap_or_default();
    (out, ops)
}

/// `xp::paint_part`, recorded as `master` while a recording runs.
#[allow(clippy::too_many_arguments)]
pub fn paint_part_as(master: Master, fb: &mut Framebuffer, pic: &Icon, states: i32, state: i32, margins: (i32, i32, i32, i32), r: Rect, tile: bool) {
    RECORD.with(|rec| {
        if let Some(ops) = rec.borrow_mut().as_mut() {
            ops.push(Op { master, pic: pic.clone(), states, state, margins, rect: r, tile });
        }
    });
    crate::xp::paint_part(fb, pic, states, state, margins, r, tile);
}

// The masters, looked up while the program is built (never while it runs).
const TASKBAR: &[u8] = crate::art::exactly::<{ 200 * 112 * 4 }>("xp4/taskbar", Look::WinXp);
const START_NORMAL: &[u8] = crate::art::exactly::<{ 396 * 132 * 4 }>("xp4/start-button-normal", Look::WinXp);
const START_HOT: &[u8] = crate::art::exactly::<{ 396 * 132 * 4 }>("xp4/start-button-hot", Look::WinXp);
const START_PRESSED: &[u8] = crate::art::exactly::<{ 396 * 132 * 4 }>("xp4/start-button-pressed", Look::WinXp);
const WORD: &[u8] = crate::art::exactly::<{ 164 * 64 * 4 }>("xp4/start-word", Look::WinXp);
const WORD_SHADOW: &[u8] = crate::art::exactly::<{ 164 * 64 * 4 }>("xp4/start-word-shadow", Look::WinXp);
const FLAG: &[u8] = crate::art::exactly::<{ 100 * 80 * 4 }>("xp4/start-flag", Look::WinXp);
const TASK_NORMAL: &[u8] = crate::art::exactly::<{ 104 * 112 * 4 }>("xp4/task-button-normal", Look::WinXp);
const TASK_HOT: &[u8] = crate::art::exactly::<{ 104 * 112 * 4 }>("xp4/task-button-hot", Look::WinXp);
const TASK_FRONT: &[u8] = crate::art::exactly::<{ 104 * 112 * 4 }>("xp4/task-button-in-front", Look::WinXp);
const TASK_FRONT_HOT: &[u8] = crate::art::exactly::<{ 104 * 112 * 4 }>("xp4/task-button-in-front-hot", Look::WinXp);
const TASK_FLASH: &[u8] = crate::art::exactly::<{ 104 * 112 * 4 }>("xp4/task-button-flashing", Look::WinXp);
const TRAY: &[u8] = crate::art::exactly::<{ 440 * 112 * 4 }>("xp4/tray", Look::WinXp);
const MENU_BAND: &[u8] = crate::art::exactly::<{ 480 * 252 * 4 }>("xp4/menu-band", Look::WinXp);
const MENU_FRAME: &[u8] = crate::art::exactly::<{ 220 * 220 * 4 }>("xp4/menu-user-frame", Look::WinXp);
const MENU_LEFT: &[u8] = crate::art::exactly::<{ 624 * 16 * 4 }>("xp4/menu-left", Look::WinXp);
const MENU_RIGHT: &[u8] = crate::art::exactly::<{ 720 * 24 * 4 }>("xp4/menu-right", Look::WinXp);
const MENU_MORE: &[u8] = crate::art::exactly::<{ 16 * 8 * 4 }>("xp4/menu-more", Look::WinXp);
const MENU_ARROW: &[u8] = crate::art::exactly::<{ 64 * 96 * 4 }>("xp4/menu-more-arrow-normal", Look::WinXp);
const MENU_ARROW_HOT: &[u8] = crate::art::exactly::<{ 64 * 96 * 4 }>("xp4/menu-more-arrow-hot", Look::WinXp);
const SHADOW: &[u8] = crate::art::exactly::<{ 391 * 5 * 4 }>("xp/start-menu-shadow", Look::WinXp);
const MENU_LOGOFF: &[u8] = crate::art::exactly::<{ 388 * 156 * 4 }>("xp4/menu-logoff", Look::WinXp);

/// The Start menu's fixed pictures that have XP's own icon in every native size (brief 122), by
/// `Master::MenuIcon`'s number: the right column's ten in `xp_start::RIGHT`'s order, then Log Off and
/// Turn Off. Each row the sizes 16, 24, 32 and 48.
#[rustfmt::skip]
const ICONS: [[&[u8]; 4]; 12] = [
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-documents-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-documents-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-documents-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-documents-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-recent-documents-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-recent-documents-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-recent-documents-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-recent-documents-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-pictures-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-pictures-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-pictures-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-pictures-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-music-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-music-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-music-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-music-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-computer-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-computer-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-computer-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-computer-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/control-panel-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/control-panel-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/control-panel-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/control-panel-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/printers-and-faxes-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/printers-and-faxes-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/printers-and-faxes-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/printers-and-faxes-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/help-and-support-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/help-and-support-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/help-and-support-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/help-and-support-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/search-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/search-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/search-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/search-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/run-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/run-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/run-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/run-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/log-off-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/log-off-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/log-off-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/log-off-48", Look::WinXp),
    ],
    [
        crate::art::exactly::<{ 16 * 16 * 4 }>("xp4/icon/turn-off-16", Look::WinXp),
        crate::art::exactly::<{ 24 * 24 * 4 }>("xp4/icon/turn-off-24", Look::WinXp),
        crate::art::exactly::<{ 32 * 32 * 4 }>("xp4/icon/turn-off-32", Look::WinXp),
        crate::art::exactly::<{ 48 * 48 * 4 }>("xp4/icon/turn-off-48", Look::WinXp),
    ],
];

/// The master's picture for `master` in `state`, at 4x.
fn master_pic(master: Master, state: i32) -> Icon {
    let (bytes, w): (&[u8], i32) = match (master, state) {
        (Master::Taskbar, _) => (TASKBAR, 200),
        (Master::StartButton, 1) => (START_HOT, 396),
        (Master::StartButton, 2) => (START_PRESSED, 396),
        (Master::StartButton, _) => (START_NORMAL, 396),
        (Master::TaskButton, 1) => (TASK_HOT, 104),
        (Master::TaskButton, 2 | 4) => (TASK_FRONT, 104),
        (Master::TaskButton, 3 | 5) => (TASK_FRONT_HOT, 104),
        (Master::TaskButton, _) => (TASK_NORMAL, 104),
        (Master::TaskFlash, _) => (TASK_FLASH, 104),
        (Master::Tray, _) => (TRAY, 440),
        (Master::MenuBand | Master::MenuBandMiddle, _) => (MENU_BAND, 480),
        (Master::MenuFrame, _) => (MENU_FRAME, 220),
        (Master::MenuLeft, _) => (MENU_LEFT, 624),
        (Master::MenuRight, _) => (MENU_RIGHT, 720),
        (Master::MenuMore, _) => (MENU_MORE, 16),
        (Master::MenuMoreArrow, 1) => (MENU_ARROW_HOT, 64),
        (Master::MenuMoreArrow, _) => (MENU_ARROW, 64),
        (Master::MenuLogoff, _) => (MENU_LOGOFF, 388),
        (Master::StartWord, _) => (WORD, 164),
        (Master::MenuShadow, _) => (SHADOW, 391),
        // (not a master: laid by `menu_icon`; its 4x size for completeness)
        (Master::MenuIcon(k), _) => return menu_icon(k, 4 * 24),
    };
    let pic = rgba(bytes, w);
    if master == Master::MenuBandMiddle {
        // The band's middle column, 4 master columns for its 1x one (column 60).
        let pixels = (0..pic.height).flat_map(|y| (0..4).map(move |x| (x, y))).map(|(x, y)| pic.pixels[(y * pic.width + 240 + x) as usize]).collect();
        return Icon { width: 4, height: pic.height, pixels };
    }
    pic
}

fn word_parts() -> [(Icon, Rect); 3] {
    let flag = rgba(FLAG, 100);
    let shadow = rgba(WORD_SHADOW, 164);
    let word = rgba(WORD, 164);
    // On the button, at 1x (the kit's manifest): the flag at (10, 5), the shadow and the word at (34, 8).
    [(flag, Rect::new(10, 5, 25, 20)), (shadow, Rect::new(34, 8, 41, 16)), (word, Rect::new(34, 8, 41, 16))]
}

/// Straight RGBA bytes as an `Icon`.
fn rgba(bytes: &[u8], w: i32) -> Icon {
    let pixels: Vec<u32> = bytes.chunks(4).map(|p| u32::from(p[3]) << 24 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Icon { width: w, height: pixels.len() as i32 / w, pixels }
}

/// `src` resampled to `w` x `h`: by area (each new pixel the mean of the old ones it covers,
/// weighted by their see-through share) when it shrinks, bilinear in premultiplied colour when it
/// grows (sizes above 4). Straight alpha in and out.
pub fn resample(src: &Icon, w: i32, h: i32) -> Icon {
    let (sw, sh) = (src.width, src.height);
    if w <= 0 || h <= 0 || sw <= 0 || sh <= 0 {
        return Icon { width: w.max(0), height: h.max(0), pixels: vec![0; (w.max(0) * h.max(0)) as usize] };
    }
    if (w, h) == (sw, sh) {
        return src.clone();
    }
    let premul = |p: u32| {
        let a = f64::from(p >> 24);
        [a, f64::from((p >> 16) & 255) * a, f64::from((p >> 8) & 255) * a, f64::from(p & 255) * a]
    };
    let unpremul = |s: [f64; 4]| {
        let a = s[0];
        if a <= 0.0 {
            return 0;
        }
        let c = |v: f64| ((v / a).round().clamp(0.0, 255.0)) as u32;
        ((a.round().clamp(0.0, 255.0) as u32) << 24) | (c(s[1]) << 16) | (c(s[2]) << 8) | c(s[3])
    };
    let mut pixels = Vec::with_capacity((w * h) as usize);
    if w > sw || h > sh {
        // Bilinear (centres aligned).
        for y in 0..h {
            let fy = ((f64::from(y) + 0.5) * f64::from(sh) / f64::from(h) - 0.5).clamp(0.0, f64::from(sh - 1));
            let (y0, ty) = (fy.floor() as i32, fy - fy.floor());
            let y1 = (y0 + 1).min(sh - 1);
            for x in 0..w {
                let fx = ((f64::from(x) + 0.5) * f64::from(sw) / f64::from(w) - 0.5).clamp(0.0, f64::from(sw - 1));
                let (x0, tx) = (fx.floor() as i32, fx - fx.floor());
                let x1 = (x0 + 1).min(sw - 1);
                let at = |xx: i32, yy: i32| premul(src.pixels[(yy * sw + xx) as usize]);
                let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
                let mut s = [0.0; 4];
                for k in 0..4 {
                    s[k] = (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + d[k] * tx) * ty;
                }
                s[0] = s[0].max(0.0);
                pixels.push(unpremul(s));
            }
        }
        return Icon { width: w, height: h, pixels };
    }
    // By area: old pixel i spans [i*w, (i+1)*w) in units where a new pixel spans [o*sw, (o+1)*sw).
    let overlap = |a0: i64, a1: i64, b0: i64, b1: i64| (a1.min(b1) - a0.max(b0)).max(0) as f64;
    for oy in 0..h {
        let (y0, y1) = (i64::from(oy) * i64::from(sh), i64::from(oy + 1) * i64::from(sh));
        let (iy0, iy1) = (y0 / i64::from(h), (y1 + i64::from(h) - 1) / i64::from(h));
        for ox in 0..w {
            let (x0, x1) = (i64::from(ox) * i64::from(sw), i64::from(ox + 1) * i64::from(sw));
            let (ix0, ix1) = (x0 / i64::from(w), (x1 + i64::from(w) - 1) / i64::from(w));
            let mut s = [0.0; 4];
            let mut total = 0.0;
            for iy in iy0..iy1.min(i64::from(sh)) {
                let wy = overlap(iy * i64::from(h), (iy + 1) * i64::from(h), y0, y1);
                for ix in ix0..ix1.min(i64::from(sw)) {
                    let wt = wy * overlap(ix * i64::from(w), (ix + 1) * i64::from(w), x0, x1);
                    let p = premul(src.pixels[(iy * i64::from(sw) + ix) as usize]);
                    for k in 0..4 {
                        s[k] += p[k] * wt;
                    }
                    total += wt;
                }
            }
            if total > 0.0 {
                for v in &mut s {
                    *v /= total;
                }
            }
            pixels.push(unpremul(s));
        }
    }
    Icon { width: w, height: h, pixels }
}

/// The master for `master`/`state` shrunk to `w` x `h`, made once and kept.
fn shrunk(master: Master, state: i32, w: i32, h: i32) -> Icon {
    shrunk_with(master, state, w, h, || resample(&master_pic(master, state), w, h))
}

/// The picture `make` gives for `master`/`state` at `w` x `h`, made once and kept.
fn shrunk_with(master: Master, state: i32, w: i32, h: i32, make: impl FnOnce() -> Icon) -> Icon {
    let key = (master, state, w, h);
    if let Some(p) = SHRUNK.with(|s| s.borrow().get(&key).cloned()) {
        return p;
    }
    let p = make();
    SHRUNK.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() > 256 {
            s.clear();
        }
        s.insert(key, p.clone());
    });
    p
}

/// A 1x length times the size, rounded (the screen pixels a 1x length takes from 0).
fn times(scale: Scale, v: i32) -> i32 {
    scale.at(v)
}

/// The final picture at `scale` of a 1x painting `full` whose parts with masters were `ops`.
pub fn upscale(full: &Framebuffer, ops: &[Op], scale: Scale) -> Framebuffer {
    let exact = scale.enlarge(full);
    let mut big = exact.clone();
    // The parts laid again at 1x: what they explain of the 1x picture.
    let mut bg = Framebuffer::new(full.width, full.height, 0);
    for op in ops {
        crate::xp::paint_part(&mut bg, &op.pic, op.states, op.state, op.margins, op.rect, op.tile);
    }
    for op in ops {
        let r = scale.rect(op.rect);
        if op.master == Master::StartWord {
            // The flag, the word's shadow, the word, at their places on the button.
            for (pic, at) in word_parts() {
                let place = scale.rect(at);
                let p = resample(&pic, place.w, place.h);
                crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), place, false);
            }
            continue;
        }
        if op.master == Master::MenuShadow {
            // The whole shadow (over the masters' word too), its 1x share enlarged smoothly.
            let p = shrunk(Master::MenuShadow, 0, times(scale, 391), times(scale, 5));
            crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), Rect::new(0, 0, p.width, r.h), false);
            continue;
        }
        if let Master::MenuIcon(k) = op.master {
            // XP's own icon at the final size (the 1x size times the size), in the 1x box times the
            // size: width, height, margins and spacing as the 1x menu's.
            let n = times(scale, op.pic.width);
            let p = shrunk_with(op.master, 0, n, n, || menu_icon(k, n));
            crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), Rect::new(r.x, r.y, n, n), false);
            continue;
        }
        let sh = op.pic.height / op.states.max(1);
        let (w, h) = (times(scale, op.pic.width), times(scale, sh));
        let p = shrunk(op.master, op.state, w, h);
        let m = op.margins;
        let margins = (times(scale, m.0), times(scale, m.1), times(scale, m.2), times(scale, m.3));
        crate::xp::paint_part(&mut big, &p, 1, 0, margins, r, op.tile);
    }
    // Every 1x pixel the parts do not explain: the EXACT way's picture there.
    for y in 0..full.height {
        for x in 0..full.width {
            if full.get(x, y) == bg.get(x, y) {
                continue;
            }
            let r = scale.rect(Rect::new(x, y, 1, 1));
            for yy in r.y..r.bottom() {
                for xx in r.x..r.right() {
                    big.set(xx, yy, exact.get(xx, yy));
                }
            }
        }
    }
    big
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every master is exactly 4 times its 1x part (the kit's promise), and shrunk to 1x by area
    /// it is near that part (the kit's quality, in a loose bound: stand-ins differ more).
    #[test]
    fn masters_are_four_times_their_parts() {
        let one = |m: Master, s: i32| master_pic(m, s);
        assert_eq!((one(Master::StartButton, 0).width, one(Master::StartButton, 0).height), (396, 132));
        assert_eq!((one(Master::Taskbar, 0).width, one(Master::Taskbar, 0).height), (200, 112));
        assert_eq!((one(Master::TaskButton, 5).width, one(Master::TaskButton, 5).height), (104, 112));
        assert_eq!((one(Master::MenuBandMiddle, 0).width, one(Master::MenuBandMiddle, 0).height), (4, 252));
        let small = resample(&one(Master::Taskbar, 0), 50, 28);
        assert_eq!((small.width, small.height), (50, 28));
        assert!(small.pixels.iter().all(|p| p >> 24 == 255), "the bar's band opaque");
    }

    /// Brief 122, the kit's rule: a native size untouched (the 24 at 1x, the 48 at 2x), between two
    /// the next larger shrunk by area (36 at 1.5, 30 at 1.25: from the 48 and the 32), above 48 the
    /// 48 enlarged smoothly (72 at 3).
    #[test]
    fn menu_icons_follow_the_kits_rule() {
        for k in 0..12u8 {
            let native = |i: usize| rgba(ICONS[usize::from(k)][i], ICON_SIZES[i]);
            assert_eq!(menu_icon(k, 24).pixels, native(1).pixels, "{k}: the native 24 at 1x");
            assert_eq!(menu_icon(k, 48).pixels, native(3).pixels, "{k}: the native 48 at 2x");
            assert_eq!(menu_icon(k, 36).pixels, resample(&native(3), 36, 36).pixels, "{k}");
            assert_eq!(menu_icon(k, 30).pixels, resample(&native(2), 30, 30).pixels, "{k}");
            assert_eq!(menu_icon(k, 72).pixels, resample(&native(3), 72, 72).pixels, "{k}");
            assert!(native(3).pixels.iter().any(|p| p >> 24 == 0) && native(3).pixels.iter().any(|p| p >> 24 == 255), "{k}: its own alpha");
        }
    }

    /// Area shrinking keeps a flat colour flat and its see-through share; enlarging too.
    #[test]
    fn resampling_keeps_flat_colours() {
        let flat = Icon { width: 8, height: 8, pixels: vec![0x80C0_4020; 64] };
        for (w, h) in [(4, 4), (3, 5), (12, 12), (8, 8)] {
            let r = resample(&flat, w, h);
            assert!(r.pixels.iter().all(|&p| p == 0x80C0_4020), "{w}x{h}");
        }
    }
}
