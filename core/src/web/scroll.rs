//! The page's classic scroll bars (the owner, 2026-11-27: "Anyway to have authentic scroll bars and
//! right click menus?").
//!
//! - The page's main bars are Bevel95's own, painted by the folder windows' scroll bar code
//!   (`folder::track`, `thumb`, `arrow`) in the frame's page area, where Internet Explorer had them:
//!   the vertical one always there (drawn idle, its arrows etched and no thumb, while the page fits,
//!   as IE 4 and 5 drew it: `*-truecolor-ie-page-local`), the horizontal one only while the page is
//!   wider than the view. The engine's own main bars are hidden by one rule on the top document
//!   (`html { scrollbar-width: none }`), which changes no layout; the page's size, the view's size
//!   and the scroll place come from a small script the program adds to every page (`PAGE_SCRIPT`),
//!   over the engine's message channel (`PageScroll::parse`); Bevel95's bar scrolls the page by
//!   asking the engine to run `scrollTo` with two whole numbers (`scroll_to_script`).
//! - Bars inside pages (frames, boxes that scroll, text areas) are the engine's, styled to look like
//!   the look's own as far as the engine's styling allows (`classic_css`): 16 CSS pixels wide, the
//!   track's checkerboard, the raised thumb and the arrow buttons as pictures painted by the same
//!   code. Not pixel-exact: the page is drawn at the screen's DPI, so a 16-pixel bar is 24 screen
//!   pixels at 150 % and its pictures are enlarged by the engine.
//!
//! Distances are the page's own CSS pixels throughout; only their ratios reach the screen.

use crate::fb::{Framebuffer, Rect};
use crate::folder::{self, Scroll};
use crate::theme::Theme;

/// A bar's width (and an arrow button's side).
pub const BAR: i32 = 16;
/// The smallest thumb Windows drew.
pub const MIN_THUMB: i32 = 8;
/// What an arrow press scrolls, and a turn of the wheel (CSS pixels).
pub const LINE: i64 = 40;
pub const WHEEL: i64 = 100;
/// Timer ticks (about 47 ms each) before a held arrow or track starts repeating (Windows: about
/// half a second, then every 50 ms).
pub const REPEAT_AFTER: u32 = 10;

/// What the page reported: where it is scrolled to, the view's size and the page's size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageScroll {
    pub x: i64,
    pub y: i64,
    pub view_w: i64,
    pub view_h: i64,
    pub doc_w: i64,
    pub doc_h: i64,
}

/// The largest size or place believed (anything larger is a page's nonsense).
const LIMIT: i64 = 50_000_000;

impl PageScroll {
    /// The script's message: `bevel95-scroll <x> <y> <view w> <view h> <page w> <page h>`, six
    /// numbers, nothing else (`None` for anything that is not exactly that).
    pub fn parse(message: &str) -> Option<PageScroll> {
        let mut words = message.split(' ');
        if words.next()? != "bevel95-scroll" {
            return None;
        }
        let mut n = [0i64; 6];
        for v in &mut n {
            let w = words.next()?;
            if w.is_empty() || w.len() > 12 || !w.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
                return None;
            }
            *v = w.parse::<i64>().ok()?.clamp(0, LIMIT);
        }
        if words.next().is_some() {
            return None;
        }
        Some(PageScroll { x: n[0], y: n[1], view_w: n[2], view_h: n[3], doc_w: n[4].max(n[2]), doc_h: n[5].max(n[3]) })
    }

    pub fn max_x(&self) -> i64 {
        (self.doc_w - self.view_w).max(0)
    }

    pub fn max_y(&self) -> i64 {
        (self.doc_h - self.view_h).max(0)
    }

    /// Whether there is anywhere to go down or across.
    pub fn can_v(&self) -> bool {
        self.max_y() > 0
    }

    pub fn can_h(&self) -> bool {
        self.max_x() > 0
    }

    /// A place, kept inside the page.
    pub fn clamped(&self, x: i64, y: i64) -> (i64, i64) {
        (x.clamp(0, self.max_x()), y.clamp(0, self.max_y()))
    }
}

/// The parts of a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollPart {
    Up,
    Down,
    PageUp,
    PageDown,
    ThumbV,
    Left,
    Right,
    PageLeft,
    PageRight,
    ThumbH,
}

impl ScrollPart {
    pub fn vertical(self) -> bool {
        matches!(self, ScrollPart::Up | ScrollPart::Down | ScrollPart::PageUp | ScrollPart::PageDown | ScrollPart::ThumbV)
    }
}

/// A bar: its place and which way it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    pub rect: Rect,
    pub vertical: bool,
}

impl Bar {
    fn length(&self) -> i32 {
        if self.vertical { self.rect.h } else { self.rect.w }
    }

    /// The track between the arrows (along the bar: its start and length).
    fn track(&self) -> (i32, i32) {
        let start = if self.vertical { self.rect.y } else { self.rect.x };
        (start + BAR, (self.length() - 2 * BAR).max(0))
    }

    /// The thumb (`None`: nothing to scroll, or no room for one): its length the track's share of
    /// the page shown (rounded as Windows' MulDiv, at least 8), its place following `pos`.
    pub fn thumb(&self, pos: i64, page: i64, total: i64) -> Option<Rect> {
        let (start, track) = self.track();
        let range = total - page;
        if range <= 0 || track < MIN_THUMB + 1 {
            return None;
        }
        let len = (((track as i64 * page + total / 2) / total.max(1)) as i32).clamp(MIN_THUMB, track);
        let at = start + (((track - len) as i64 * pos.clamp(0, range) + range / 2) / range) as i32;
        Some(if self.vertical { Rect::new(self.rect.x, at, BAR, len) } else { Rect::new(at, self.rect.y, len, BAR) })
    }

    /// Where the page goes when the thumb, grabbed at `grab_pos`, has been dragged `d` pixels along
    /// the bar: one page pixel per (range / free track), rounded.
    pub fn dragged(&self, grab_pos: i64, d: i32, page: i64, total: i64) -> i64 {
        let range = (total - page).max(0);
        let Some(t) = self.thumb(0, page, total) else { return 0 };
        let len = if self.vertical { t.h } else { t.w };
        let free = (self.track().1 - len).max(1) as i64;
        let delta = (d as i64 * range + d.signum() as i64 * free / 2) / free;
        (grab_pos + delta).clamp(0, range)
    }

    /// The part at (x, y), for a page at `pos` of `total`, `page` shown.
    pub fn hit(&self, x: i32, y: i32, pos: i64, page: i64, total: i64) -> Option<ScrollPart> {
        if !self.rect.contains(x, y) {
            return None;
        }
        let along = if self.vertical { y - self.rect.y } else { x - self.rect.x };
        let len = self.length();
        let (before, after, thumb_part, page_before, page_after) = if self.vertical {
            (ScrollPart::Up, ScrollPart::Down, ScrollPart::ThumbV, ScrollPart::PageUp, ScrollPart::PageDown)
        } else {
            (ScrollPart::Left, ScrollPart::Right, ScrollPart::ThumbH, ScrollPart::PageLeft, ScrollPart::PageRight)
        };
        if along < BAR {
            return Some(before);
        }
        if along >= len - BAR {
            return Some(after);
        }
        let t = self.thumb(pos, page, total)?;
        let (ts, te) = if self.vertical { (t.y, t.bottom()) } else { (t.x, t.right()) };
        let p = if self.vertical { y } else { x };
        Some(if p < ts {
            page_before
        } else if p >= te {
            page_after
        } else {
            thumb_part
        })
    }

    /// Paints it: the track's checkerboard (counted from the window's corner, as Windows does), the
    /// arrow buttons (pushed in while held; etched while there is nothing to scroll), the thumb.
    pub fn paint(&self, fb: &mut Framebuffer, theme: &Theme, pos: i64, page: i64, total: i64, held: Option<ScrollPart>) {
        let r = self.rect;
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let enabled = total > page;
        folder::track(fb, theme, r);
        let (a, b) = if self.vertical {
            (Rect::new(r.x, r.y, BAR, BAR.min(r.h)), Rect::new(r.x, (r.bottom() - BAR).max(r.y), BAR, BAR.min(r.h)))
        } else {
            (Rect::new(r.x, r.y, BAR.min(r.w), BAR), Rect::new((r.right() - BAR).max(r.x), r.y, BAR.min(r.w), BAR))
        };
        let (da, db, pa, pb) = if self.vertical {
            (Scroll::Up, Scroll::Down, ScrollPart::Up, ScrollPart::Down)
        } else {
            (Scroll::Left, Scroll::Right, ScrollPart::Left, ScrollPart::Right)
        };
        if enabled {
            folder::arrow(fb, theme, a, da, held == Some(pa));
            folder::arrow(fb, theme, b, db, held == Some(pb));
            if let Some(t) = self.thumb(pos, page, total) {
                folder::thumb(fb, theme, t);
            }
        } else {
            idle_arrow(fb, theme, a, da);
            idle_arrow(fb, theme, b, db);
        }
    }
}

/// An arrow button with nothing to scroll: raised, its triangle etched (gray over a white copy one
/// pixel down and right; `win2000-truecolor-ie-page-local`).
fn idle_arrow(fb: &mut Framebuffer, theme: &Theme, r: Rect, dir: Scroll) {
    let c = &theme.colors;
    fb.fill(r, c.face);
    fb.frame(r, c.light, c.dark_shadow);
    fb.frame(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2), c.highlight, c.shadow);
    for (shift, color) in [(1, c.highlight), (0, c.shadow)] {
        for row in 0..4 {
            let w = 2 * row + 1;
            match dir {
                Scroll::Up => fb.hline(r.x + 7 - w / 2 + shift, r.y + 6 + row + shift, w, color),
                Scroll::Down => fb.hline(r.x + 7 - (7 - 2 * row) / 2 + shift, r.y + 6 + row + shift, 7 - 2 * row, color),
                Scroll::Left => fb.vline(r.x + 5 + row + shift, r.y + 7 - w / 2 + shift, w, color),
                _ => fb.vline(r.x + 6 + row + shift, r.y + 7 - (7 - 2 * row) / 2 + shift, 7 - 2 * row, color),
            }
        }
    }
}

// ---- what is added to every page ----

/// The script the program adds to every document (`AddScriptToExecuteOnDocumentCreated`).
///
/// What it reads: the window's scroll place (`scrollX`, `scrollY`), the view's size (`innerWidth`,
/// `innerHeight`) and the page's size (the scrolling element's `scrollWidth`, `scrollHeight`). What
/// it sends: those six whole numbers, as one line of text, to the program over the engine's own
/// channel (`chrome.webview.postMessage`), which never leaves the computer; only from the top
/// document, on scroll, on resize, as the page grows and when it has loaded. It also adds one style
/// element (`classic_css`): in every document the inner bars' look, and in the top document the
/// rule that hides the engine's main bars. Nothing of the page's text, addresses, forms or
/// cookies is read. `window.__bevel95Off` (set by the program's View > Classic Scroll Bars) stops it.
pub const PAGE_SCRIPT: &str = r#"(function () {
  var w = window, d = document;
  var top = (w.top === w);
  var css = "@CSS@";
  var topCss = "html{scrollbar-width:none !important;}";
  var hook = w.chrome && w.chrome.webview;
  var send = (top && hook && hook.postMessage) ? hook.postMessage.bind(hook) : null;
  w.__bevel95Off = false;
  function style() {
    if (w.__bevel95Off || d.getElementById("bevel95-classic-scroll-bars")) return;
    var into = d.head || d.documentElement;
    if (!into) return;
    var s = d.createElement("style");
    s.id = "bevel95-classic-scroll-bars";
    s.textContent = (top ? topCss : "") + css;
    into.appendChild(s);
  }
  function report() {
    style();
    if (!send || w.__bevel95Off) return;
    var e = d.scrollingElement || d.documentElement;
    if (!e) return;
    send("bevel95-scroll " + [Math.round(w.scrollX), Math.round(w.scrollY), Math.round(w.innerWidth),
      Math.round(w.innerHeight), Math.round(e.scrollWidth), Math.round(e.scrollHeight)].join(" "));
  }
  if (w.__bevel95Installed) { report(); return; }
  w.__bevel95Installed = true;
  w.addEventListener("scroll", report, { passive: true });
  w.addEventListener("resize", report);
  w.addEventListener("load", report);
  d.addEventListener("DOMContentLoaded", function () {
    report();
    if (w.ResizeObserver && d.documentElement) new w.ResizeObserver(report).observe(d.documentElement);
  });
  report();
})();"#;

/// What View > Classic Scroll Bars off runs in the page shown: the script stops, its style goes (the
/// engine's own bars come back).
pub const OFF_SCRIPT: &str = r#"(function () { window.__bevel95Off = true; var s = document.getElementById("bevel95-classic-scroll-bars"); if (s) s.remove(); })();"#;

/// The script with the look's style in it.
pub fn page_script(theme: &Theme) -> String {
    PAGE_SCRIPT.replace("@CSS@", &classic_css(theme).replace('\\', "\\\\").replace('"', "\\\""))
}

/// The script that scrolls the page to (x, y): two whole numbers, nothing taken from a page.
pub fn scroll_to_script(x: i64, y: i64) -> String {
    format!("window.scrollTo({}, {});", x.clamp(0, LIMIT), y.clamp(0, LIMIT))
}

fn hex(c: u32) -> String {
    format!("#{:06X}", c & 0xFF_FFFF)
}

/// The inner bars' style: the engine's own bars dressed as the look's (`::-webkit-scrollbar`).
pub fn classic_css(theme: &Theme) -> String {
    let c = &theme.colors;
    let picture = |fb: &Framebuffer| format!("url(data:image/bmp;base64,{})", base64(&bmp(fb)));
    let button = |dir: Scroll, pressed: bool| {
        let mut fb = Framebuffer::new(BAR, BAR, c.face);
        folder::arrow(&mut fb, theme, Rect::new(0, 0, BAR, BAR), dir, pressed);
        picture(&fb)
    };
    let mut checker = Framebuffer::new(2, 2, c.face);
    checker.set(1, 0, c.highlight);
    checker.set(0, 1, c.highlight);
    let mut css = String::new();
    css += "::-webkit-scrollbar{width:16px;height:16px;}";
    css += &format!("::-webkit-scrollbar-track{{background:{} {} repeat;background-size:2px 2px;image-rendering:pixelated;}}", hex(c.face), picture(&checker));
    css += &format!(
        "::-webkit-scrollbar-thumb{{background:{};box-shadow:inset 1px 1px 0 {},inset -1px -1px 0 {},inset 2px 2px 0 {},inset -2px -2px 0 {};min-height:8px;min-width:8px;}}",
        hex(c.face),
        hex(c.light),
        hex(c.dark_shadow),
        hex(c.highlight),
        hex(c.shadow)
    );
    css += &format!("::-webkit-scrollbar-corner{{background:{};}}", hex(c.face));
    css += "::-webkit-scrollbar-button:single-button{display:block;width:16px;height:16px;background-size:16px 16px;image-rendering:pixelated;}";
    for (sel, dir) in [("vertical:decrement", Scroll::Up), ("vertical:increment", Scroll::Down), ("horizontal:decrement", Scroll::Left), ("horizontal:increment", Scroll::Right)] {
        css += &format!("::-webkit-scrollbar-button:single-button:{sel}{{background-image:{};}}", button(dir, false));
        css += &format!("::-webkit-scrollbar-button:single-button:{sel}:active{{background-image:{};}}", button(dir, true));
    }
    css
}

/// A picture as a 24-bit BMP file (bottom row first, rows padded to four bytes).
fn bmp(fb: &Framebuffer) -> Vec<u8> {
    let (w, h) = (fb.width.max(0) as u32, fb.height.max(0) as u32);
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(b"BM");
    for v in [size, 0, 54, 40] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    for v in [0u32, row * h, 2835, 2835, 0, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for y in (0..h as i32).rev() {
        let start = out.len();
        for x in 0..w as i32 {
            let p = fb.get(x, y);
            out.extend_from_slice(&[p as u8, (p >> 8) as u8, (p >> 16) as u8]);
        }
        out.resize(start + row as usize, 0);
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = u32::from(chunk[0]) << 16 | u32::from(*chunk.get(1).unwrap_or(&0)) << 8 | u32::from(*chunk.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= chunk.len() {
                s.push(ABC[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_s_report_is_read_strictly() {
        let s = PageScroll::parse("bevel95-scroll 0 120 800 600 800 2400").unwrap();
        assert_eq!((s.y, s.max_y(), s.can_v(), s.can_h()), (120, 1800, true, false));
        assert_eq!(PageScroll::parse("bevel95-scroll 0 0 800 600 800"), None, "five numbers");
        assert_eq!(PageScroll::parse("bevel95-scroll 0 0 800 600 800 600 7"), None, "seven");
        assert_eq!(PageScroll::parse("bevel95-scroll 0 0 800 600 800 6e3"), None, "not a whole number");
        assert_eq!(PageScroll::parse("navigate https://example.com"), None);
        assert_eq!(PageScroll::parse("bevel95-scroll -5 0 800 600 100 100").map(|s| (s.x, s.doc_w)), Some((0, 800)), "kept sane");
        assert_eq!(PageScroll::parse("bevel95-scroll 0 0 1 1 999999999999 1").map(|s| s.doc_w), Some(LIMIT));
    }

    #[test]
    fn the_thumb_follows_the_page_as_windows_drew_it() {
        // A bar 200 long: 168 of track. A page 1000 high, 250 shown: a thumb of 42.
        let bar = Bar { rect: Rect::new(100, 0, 16, 200), vertical: true };
        assert_eq!(bar.thumb(0, 250, 1000), Some(Rect::new(100, 16, 16, 42)));
        assert_eq!(bar.thumb(750, 250, 1000), Some(Rect::new(100, 16 + 126, 16, 42)), "at the end");
        assert_eq!(bar.thumb(0, 250, 250), None, "nothing to scroll");
        assert_eq!(bar.thumb(0, 10, 100_000).map(|t| t.h), Some(MIN_THUMB), "never under 8");
        // Dragged the whole free track: the end; half of it: the middle.
        assert_eq!(bar.dragged(0, 126, 250, 1000), 750);
        assert_eq!(bar.dragged(0, 63, 250, 1000), 375);
        assert_eq!(bar.dragged(375, -1000, 250, 1000), 0, "kept in the page");
        assert_eq!(bar.hit(105, 5, 0, 250, 1000), Some(ScrollPart::Up));
        assert_eq!(bar.hit(105, 195, 0, 250, 1000), Some(ScrollPart::Down));
        assert_eq!(bar.hit(105, 30, 0, 250, 1000), Some(ScrollPart::ThumbV));
        assert_eq!(bar.hit(105, 100, 0, 250, 1000), Some(ScrollPart::PageDown));
        assert_eq!(bar.hit(105, 30, 750, 250, 1000), Some(ScrollPart::PageUp));
        let across = Bar { rect: Rect::new(0, 300, 300, 16), vertical: false };
        assert_eq!(across.hit(290, 305, 0, 500, 1000), Some(ScrollPart::Right));
        assert_eq!(across.thumb(500, 500, 1000).map(|t| (t.x, t.w)), Some((150, 134)));
    }

    #[test]
    fn the_script_reads_and_sends_only_the_scroll_numbers() {
        // Its one message is the six numbers; it reads no text, address, form or cookie.
        // (It writes one textContent: its own style element's.)
        assert_eq!(PAGE_SCRIPT.matches("textContent").count(), 1);
        for never in ["innerHTML", "innerText", "outerHTML", "getSelection", "cookie", "location", "fetch(", "XMLHttpRequest", "localStorage", "sendBeacon", ".value", "eval("] {
            assert!(!PAGE_SCRIPT.contains(never), "the script must not use {never}");
        }
        assert_eq!(PAGE_SCRIPT.matches("send(").count(), 1, "one place sends");
        assert!(PAGE_SCRIPT.contains("\"bevel95-scroll \""));
        assert_eq!(scroll_to_script(10, -5), "window.scrollTo(10, 0);");
    }

    #[test]
    fn the_inner_bars_style_carries_the_look_s_pictures() {
        let css = classic_css(&crate::theme::WIN98);
        assert!(css.contains("width:16px") && css.contains("#C0C0C0"));
        assert_eq!(css.matches("data:image/bmp;base64,").count(), 9, "the checkerboard and eight buttons");
        assert!(!css.contains("http"), "nothing fetched for it");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(bmp(&Framebuffer::new(16, 16, 0)).len(), 54 + 48 * 16);
    }
}
