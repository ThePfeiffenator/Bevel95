//! The Text tool as the owner cut it (2026-12-01: "Let's just make the text tool have the font we
//! have saved and maybe the size can scale that only"): the look's stored letters (`core::text`:
//! MS Sans Serif 8 in 95 and 98, Tahoma 8 in 2000), each letter pixel drawn as a block of 1 to 8
//! picture pixels; Bold and Underline honest (the stored bold letters; a line one block high under
//! the base line), Italic grayed (no stored italic). The box wraps its text at its width (at a
//! space where it can, else inside the word) and clips what does not fit.

use super::picture::Picture;
use crate::fb::Rect;
use crate::text::Font;
use crate::theme::Era;

/// The sizes the toolbar's list offers: 8 points times 1 to 8 (each a whole-number enlargement).
pub const SIZES: [i32; 8] = [8, 16, 24, 32, 40, 48, 56, 64];

/// The text's look: how many picture pixels a letter pixel is (1..=8), Bold, Underline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub size: i32,
    pub bold: bool,
    pub underline: bool,
}

impl Default for Style {
    fn default() -> Style {
        Style { size: 1, bold: false, underline: false }
    }
}

/// The look's face (the stored letters at 8 points: 11 pixels).
pub fn face(era: Era) -> &'static str {
    if era == Era::Win2000 { "Tahoma" } else { "MS Sans Serif" }
}

/// The stored letters of the look's face, regular or bold.
pub fn font(era: Era, bold: bool) -> Font {
    crate::text::stored(face(era), 11, bold).or_else(|| crate::text::stored("MS Sans Serif", 11, bold)).expect("the stored MS Sans Serif letters")
}

/// Whether the stored letters have `ch` (the others are not typed).
pub fn has(font: &Font, ch: char) -> bool {
    font.glyphs().binary_search_by_key(&ch, |g| g.ch).is_ok()
}

/// A text box: its place in the picture, its text, the caret (a character index), and the picture
/// before it (it is drawn into the picture afresh at every change; committed it is one Undo step).
#[derive(Clone, Debug)]
pub struct TextBox {
    pub rect: Rect,
    pub text: Vec<char>,
    pub caret: usize,
    pub before: Picture,
    /// Where it was drawn last (put back from `before` before it is drawn again).
    pub shown: Rect,
}

fn advance(font: &Font, ch: char) -> i32 {
    font.glyph(ch).advance
}

/// The lines of `text` in a box `width` picture pixels wide: (first, end) character ranges, the
/// end before the line's break ("\n" or the space it wrapped at, which stays at the line's end).
pub fn lines(font: &Font, size: i32, text: &[char], width: i32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut x = 0;
    let mut last_space: Option<usize> = None;
    let mut i = 0;
    while i < text.len() {
        let ch = text[i];
        if ch == '\n' {
            out.push((start, i));
            start = i + 1;
            x = 0;
            last_space = None;
            i += 1;
            continue;
        }
        let w = advance(font, ch) * size;
        if x + w > width && i > start && ch != ' ' {
            // Wrap after the last space on this line, or before this character.
            let at = last_space.filter(|&s| s > start).unwrap_or(i);
            out.push((start, at));
            start = at;
            x = text[start..i].iter().map(|&c| advance(font, c) * size).sum();
            last_space = None;
            continue;
        }
        x += w;
        if ch == ' ' {
            last_space = Some(i + 1);
        }
        i += 1;
    }
    out.push((start, text.len()));
    out
}

/// The caret's line and its x (picture pixels from the box's left).
pub fn caret_place(font: &Font, size: i32, b: &TextBox) -> (usize, i32) {
    let ls = lines(font, size, &b.text, b.rect.w);
    // At a wrap the caret belongs to the next line's start.
    let k = ls.iter().rposition(|&(s, e)| s <= b.caret && b.caret <= e).unwrap_or(0);
    let (s, _) = ls[k];
    (k, b.text[s..b.caret].iter().map(|&c| advance(font, c) * size).sum())
}

/// The character index nearest picture point (x, y) of the box (a click places the caret there).
pub fn index_at(font: &Font, size: i32, b: &TextBox, x: i32, y: i32) -> usize {
    let ls = lines(font, size, &b.text, b.rect.w);
    let k = ((y - b.rect.y) / (font.height * size).max(1)).clamp(0, ls.len() as i32 - 1) as usize;
    let (s, e) = ls[k];
    let mut pen = b.rect.x;
    for i in s..e {
        let w = advance(font, b.text[i]) * size;
        if x < pen + w / 2 {
            return i;
        }
        pen += w;
    }
    e
}

/// The caret moved by a key: left, right, up, down, to the line's start or end.
pub fn moved(font: &Font, size: i32, b: &TextBox, key: crate::kit::Key) -> usize {
    use crate::kit::Key;
    let ls = lines(font, size, &b.text, b.rect.w);
    let (k, x) = caret_place(font, size, b);
    let line_h = font.height * size;
    match key {
        Key::Left => b.caret.saturating_sub(1),
        Key::Right => (b.caret + 1).min(b.text.len()),
        Key::Home => ls[k].0,
        Key::End => ls[k].1,
        Key::Up if k > 0 => index_at(font, size, b, b.rect.x + x, b.rect.y + (k as i32 - 1) * line_h),
        Key::Down if k + 1 < ls.len() => index_at(font, size, b, b.rect.x + x, b.rect.y + (k as i32 + 1) * line_h),
        _ => b.caret,
    }
}

/// Draws the box's text into `p` (opaque: the box filled with `bg` first), clipped to the box and
/// the picture. Returns the place drawn.
pub fn render(p: &mut Picture, b: &TextBox, font: &Font, style: Style, color: u32, bg: Option<u32>) -> Rect {
    let r = b.rect;
    let clip = super::select::intersect(r, Rect::new(0, 0, p.w, p.h));
    if let Some(bg) = bg {
        for y in clip.y..clip.bottom() {
            for x in clip.x..clip.right() {
                p.set(x, y, bg);
            }
        }
    }
    let n = style.size.clamp(1, 8);
    let block = |p: &mut Picture, bx: i32, by: i32| {
        for y in by.max(clip.y)..(by + n).min(clip.bottom()) {
            for x in bx.max(clip.x)..(bx + n).min(clip.right()) {
                p.set(x, y, color);
            }
        }
    };
    for (k, (s, e)) in lines(font, n, &b.text, r.w).into_iter().enumerate() {
        let top = r.y + k as i32 * font.height * n;
        let mut pen = r.x;
        for &ch in &b.text[s..e] {
            let g = font.glyph(ch);
            for iy in 0..font.height {
                for ix in 0..g.ink_w {
                    if g.ink[(iy * g.ink_w + ix) as usize] {
                        block(p, pen + (g.ink_x + ix) * n, top + iy * n);
                    }
                }
            }
            if style.underline {
                for ux in 0..g.advance {
                    block(p, pen + ux * n, top + (font.ascent + 1) * n);
                }
            }
            pen += g.advance * n;
        }
    }
    clip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boxed(text: &str, w: i32) -> TextBox {
        TextBox { rect: Rect::new(2, 3, w, 40), text: text.chars().collect(), caret: 0, before: Picture::new(80, 60, 0xFFFFFF), shown: Rect::new(0, 0, 0, 0) }
    }

    #[test]
    fn lines_wrap_at_spaces_and_newlines_and_inside_long_words() {
        let f = font(Era::Win98, false);
        let t: Vec<char> = "ab cd\nef".chars().collect();
        assert_eq!(lines(&f, 1, &t, 1000), vec![(0, 5), (6, 8)]);
        let w = f.measure("ab ");
        assert_eq!(lines(&f, 1, &t, w + 1), vec![(0, 3), (3, 5), (6, 8)], "wrapped after the space");
        let long: Vec<char> = "abcdefgh".chars().collect();
        let ls = lines(&f, 1, &long, f.measure("abc"));
        assert_eq!(ls[0], (0, 3));
        assert_eq!(ls.last().unwrap().1, 8);
        assert_eq!(lines(&f, 2, &long, 2 * f.measure("abc")), ls, "twice as big in a box twice as wide: the same lines");
    }

    #[test]
    fn letters_are_blocks_of_the_size_and_underline_is_one_block_high() {
        let f = font(Era::Win98, false);
        let mut p = Picture::new(80, 60, 0xFFFFFF);
        let b = boxed("I", 70);
        render(&mut p, &b, &f, Style { size: 1, ..Style::default() }, 0x000000, None);
        let one = p.px.iter().filter(|&&c| c == 0xFF00_0000).count();
        assert!(one > 0);
        let mut q = Picture::new(80, 60, 0xFFFFFF);
        render(&mut q, &b, &f, Style { size: 3, ..Style::default() }, 0x000000, None);
        assert_eq!(q.px.iter().filter(|&&c| c == 0xFF00_0000).count(), one * 9);
        let mut u = Picture::new(80, 60, 0xFFFFFF);
        render(&mut u, &b, &f, Style { size: 2, underline: true, ..Style::default() }, 0x000000, Some(0xFFFF00));
        let row = 3 + (f.ascent + 1) * 2;
        assert_eq!(u.get(2, row), Some(0xFF00_0000), "the underline's first block");
        assert_eq!(u.get(73, 10), Some(0xFFFF_FFFF), "outside the box nothing");
        assert_eq!(u.get(60, 10), Some(0xFFFF_FF00), "opaque: the box in the background color");
    }

    #[test]
    fn the_caret_moves_by_keys_and_lands_where_clicked() {
        use crate::kit::Key;
        let f = font(Era::Win98, false);
        let mut b = boxed("ab\ncd", 100);
        b.caret = 1;
        assert_eq!(moved(&f, 1, &b, Key::Down), 4);
        b.caret = 4;
        assert_eq!(moved(&f, 1, &b, Key::Up), 1);
        assert_eq!(moved(&f, 1, &b, Key::Home), 3);
        assert_eq!(moved(&f, 1, &b, Key::End), 5);
        assert_eq!(index_at(&f, 1, &b, 2, 3), 0);
        assert_eq!(index_at(&f, 1, &b, 99, 3 + f.height), 5);
    }
}
