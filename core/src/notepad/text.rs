//! Notepad's text: lines kept in blocks of at most `BLOCK` lines (a two-level list), so that no key
//! costs work proportional to the whole file: an edit changes one block (and splits or drops a block
//! when it grows or empties), and finding line n walks the blocks' counts (a 100 MB file of 60-byte
//! lines has about 3,300 blocks), remembering the block last found. Each block keeps its lines'
//! widths in cells (tabs every 8) and, with Word Wrap, how many rows each line wraps into; a block is
//! measured for Word Wrap only when it is shown or by the pass that goes on in the background
//! (`measure_some`); until then each of its lines counts as one row.

use std::cell::Cell;

/// Lines per block before it is split.
pub const BLOCK: usize = 512;
/// Tab stops: every 8 cells.
pub const TAB: usize = 8;

/// A place in the text: a line and a byte offset in it (always on a character's start).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    pub line: usize,
    pub byte: usize,
}

impl Pos {
    pub const fn new(line: usize, byte: usize) -> Pos {
        Pos { line, byte }
    }
}

#[derive(Clone, Debug, Default)]
struct Block {
    lines: Vec<String>,
    widths: Vec<u32>,
    max_w: u32,
    /// Rows per line with Word Wrap (empty: not measured yet).
    rows: Vec<u32>,
    rows_total: u64,
}

impl Block {
    fn new(lines: Vec<String>, unit: &Widths) -> Block {
        let widths: Vec<u32> = lines.iter().map(|l| unit.width(l) as u32).collect();
        let max_w = widths.iter().copied().max().unwrap_or(0);
        Block { lines, widths, max_w, rows: Vec::new(), rows_total: 0 }
    }

    fn measured(&self) -> bool {
        !self.rows.is_empty()
    }

    /// Its rows: measured, or one per line until it is.
    fn rows(&self) -> u64 {
        if self.measured() { self.rows_total } else { self.lines.len() as u64 }
    }

    fn forget_rows(&mut self) {
        self.rows = Vec::new();
        self.rows_total = 0;
    }

    fn measure(&mut self, wrap: usize, unit: &Widths) {
        self.rows = self.lines.iter().map(|l| unit.breaks(l, wrap).len() as u32).collect();
        self.rows_total = self.rows.iter().map(|&r| u64::from(r)).sum();
    }

    fn bytes(&self) -> usize {
        self.lines.iter().map(String::len).sum()
    }
}

/// The width of `line` in cells (a tab to the next multiple of 8, every other character one cell).
pub fn width_of(line: &str) -> usize {
    Widths::Cells.width(line)
}

/// Where the rows of `line` begin with Word Wrap at `width` cells (Notepad's Fixedsys cells).
pub fn breaks(line: &str, width: usize) -> Vec<usize> {
    Widths::Cells.breaks(line, width)
}

/// Tab stops of an editor in proportional letters (Outlook Express's message body), in pixels: 8
/// average characters of MS Sans Serif, as Windows' edit box sets them by default (32 dialog units;
/// PROVISIONAL, not measured in OE 4).
pub const LETTER_TAB: usize = 48;

/// What a character's width is counted in: Notepad's Fixedsys cells (every character one cell, tabs
/// every 8), or the pixels of proportional letters (the editor hosted in Outlook Express's New
/// Message window: each character its glyph's advance).
#[derive(Clone, Default)]
pub enum Widths {
    #[default]
    Cells,
    Letters(std::sync::Arc<crate::text::Font>),
}

impl std::fmt::Debug for Widths {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Widths::Cells => write!(f, "Cells"),
            Widths::Letters(font) => write!(f, "Letters({})", font.name),
        }
    }
}

impl Widths {
    /// One character's width (not a tab).
    pub fn advance(&self, c: char) -> usize {
        match self {
            Widths::Cells => 1,
            Widths::Letters(font) => font.glyph(c).advance.max(0) as usize,
        }
    }

    /// The width after `c`, from `w`.
    pub fn step(&self, w: usize, c: char) -> usize {
        if c == '\t' {
            let tab = match self {
                Widths::Cells => TAB,
                Widths::Letters(_) => LETTER_TAB,
            };
            (w / tab + 1) * tab
        } else {
            w + self.advance(c)
        }
    }

    /// The width of `line`.
    pub fn width(&self, line: &str) -> usize {
        line.chars().fold(0, |w, c| self.step(w, c))
    }

    /// Where the rows of `line` begin with Word Wrap at `width` (the first always 0), as Windows'
    /// edit box wraps: a row ends after the last space or tab that lets the words before it fit;
    /// spaces at a break hang past the edge; a word longer than the row is broken at the edge. Tabs
    /// are counted from each row's own start.
    pub fn breaks(&self, line: &str, width: usize) -> Vec<usize> {
        let width = width.max(1);
        let mut starts = vec![0];
        let mut row_start = 0;
        let mut w = 0;
        // The byte after the last space run in this row (where the row may end), if any.
        let mut opening: Option<usize> = None;
        let mut iter = line.char_indices().peekable();
        while let Some((i, c)) = iter.next() {
            if c == ' ' || c == '\t' {
                w = self.step(w, c);
                let next = iter.peek().map_or(line.len(), |&(j, _)| j);
                if !iter.peek().is_some_and(|&(_, d)| d == ' ' || d == '\t') {
                    opening = Some(next);
                }
                continue;
            }
            let adv = self.advance(c);
            if w + adv > width && i > row_start {
                let at = match opening {
                    Some(o) if o > row_start && o <= i => o,
                    _ => i,
                };
                starts.push(at);
                row_start = at;
                opening = None;
                // The row so far, counted again from its new start (only the word that moved down).
                w = self.width(&line[row_start..i]);
            }
            w += adv;
        }
        starts
    }
}

/// The whole text.
#[derive(Debug)]
pub struct Text {
    blocks: Vec<Block>,
    lines: usize,
    /// Word Wrap's width in cells (`None`: off).
    wrap: Option<usize>,
    /// The block last found: (block, its first line).
    found: Cell<(usize, usize)>,
    /// What widths are counted in (Notepad's cells unless an embedding form says otherwise).
    unit: Widths,
}

impl Default for Text {
    fn default() -> Text {
        Text::new(vec![String::new()])
    }
}

impl Text {
    /// What widths are counted in.
    pub fn unit(&self) -> &Widths {
        &self.unit
    }

    /// Counts widths in `unit` from now on (every line measured again).
    pub fn set_unit(&mut self, unit: Widths) {
        self.unit = unit;
        for b in &mut self.blocks {
            let lines = std::mem::take(&mut b.lines);
            *b = Block::new(lines, &self.unit);
        }
    }

    pub fn new(lines: Vec<String>) -> Text {
        let mut lines = lines;
        if lines.is_empty() {
            lines.push(String::new());
        }
        let n = lines.len();
        let mut blocks = Vec::with_capacity(n.div_ceil(BLOCK));
        let mut it = lines.into_iter();
        loop {
            let chunk: Vec<String> = it.by_ref().take(BLOCK).collect();
            if chunk.is_empty() {
                break;
            }
            blocks.push(Block::new(chunk, &Widths::Cells));
        }
        Text { blocks, lines: n, wrap: None, found: Cell::new((0, 0)), unit: Widths::Cells }
    }

    pub fn line_count(&self) -> usize {
        self.lines
    }

    /// The block holding `line` and its index in it.
    fn locate(&self, line: usize) -> (usize, usize) {
        let line = line.min(self.lines - 1);
        let (mut b, mut first) = self.found.get();
        if b >= self.blocks.len() {
            (b, first) = (0, 0);
        }
        if line < first {
            if first - line > line {
                (b, first) = (0, 0);
            } else {
                while line < first {
                    b -= 1;
                    first -= self.blocks[b].lines.len();
                }
            }
        }
        while line >= first + self.blocks[b].lines.len() {
            first += self.blocks[b].lines.len();
            b += 1;
        }
        self.found.set((b, first));
        (b, line - first)
    }

    pub fn line(&self, line: usize) -> &str {
        let (b, i) = self.locate(line);
        &self.blocks[b].lines[i]
    }

    pub fn line_width(&self, line: usize) -> usize {
        let (b, i) = self.locate(line);
        self.blocks[b].widths[i] as usize
    }

    /// The widest line's width in cells.
    pub fn max_width(&self) -> usize {
        self.blocks.iter().map(|b| b.max_w).max().unwrap_or(0) as usize
    }

    /// Every line in order.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.blocks.iter().flat_map(|b| b.lines.iter().map(String::as_str))
    }

    /// The text's size in bytes of UTF-8, line breaks counted as two.
    pub fn bytes(&self) -> usize {
        self.blocks.iter().map(Block::bytes).sum::<usize>() + 2 * (self.lines - 1)
    }

    pub fn is_empty(&self) -> bool {
        self.lines == 1 && self.line(0).is_empty()
    }

    pub fn end(&self) -> Pos {
        Pos::new(self.lines - 1, self.line(self.lines - 1).len())
    }

    /// `p` kept inside the text and on a character's start.
    pub fn clamp(&self, p: Pos) -> Pos {
        let line = p.line.min(self.lines - 1);
        let s = self.line(line);
        let mut byte = p.byte.min(s.len());
        while !s.is_char_boundary(byte) {
            byte -= 1;
        }
        Pos::new(line, byte)
    }

    /// The text from `a` to `b` (a before b) as lines.
    pub fn slice(&self, a: Pos, b: Pos) -> Vec<String> {
        if a.line == b.line {
            return vec![self.line(a.line)[a.byte..b.byte].to_string()];
        }
        let mut out = Vec::with_capacity(b.line - a.line + 1);
        out.push(self.line(a.line)[a.byte..].to_string());
        for l in a.line + 1..b.line {
            out.push(self.line(l).to_string());
        }
        out.push(self.line(b.line)[..b.byte].to_string());
        out
    }

    /// The text from `a` to `b` with CRLF between lines (the clipboard's form).
    pub fn slice_text(&self, a: Pos, b: Pos) -> String {
        let lines = self.slice(a, b);
        let mut s = String::with_capacity(lines.iter().map(|l| l.len() + 2).sum());
        for (k, l) in lines.iter().enumerate() {
            if k > 0 {
                s.push_str("\r\n");
            }
            s.push_str(l);
        }
        s
    }

    /// Replaces the text from `a` to `b` by `new` (lines; at least one) and gives where it ends.
    pub fn replace(&mut self, a: Pos, b: Pos, new: &[String]) -> Pos {
        let (a, b) = (self.clamp(a), self.clamp(b));
        let (a, b) = if b < a { (b, a) } else { (a, b) };
        let head = self.line(a.line)[..a.byte].to_string();
        let tail = self.line(b.line)[b.byte..].to_string();
        let mut lines: Vec<String> = Vec::with_capacity(new.len().max(1));
        let n = new.len().max(1);
        for k in 0..n {
            let piece = new.get(k).map_or("", String::as_str);
            let mut s = if k == 0 { head.clone() } else { String::new() };
            s.push_str(piece);
            lines.push(s);
        }
        let end = Pos::new(a.line + n - 1, lines[n - 1].len());
        lines[n - 1].push_str(&tail);
        self.splice(a.line, b.line - a.line + 1, lines);
        end
    }

    /// Lines `first..first + count` replaced by `lines`, inside the blocks.
    fn splice(&mut self, first: usize, count: usize, lines: Vec<String>) {
        let wrap = self.wrap;
        let (mut b, i) = self.locate(first);
        let mut remove = count;
        let mut at = i;
        let mut new = lines.into_iter();
        // The first block takes the new lines in place of its own.
        let take = remove.min(self.blocks[b].lines.len() - at);
        let block = &mut self.blocks[b];
        let added: Vec<String> = new.by_ref().collect();
        let added_n = added.len();
        block.lines.splice(at..at + take, added);
        remove -= take;
        at += added_n;
        // Lines removed beyond the first block come out of the next ones.
        let mut nb = b + 1;
        while remove > 0 && nb < self.blocks.len() {
            let k = remove.min(self.blocks[nb].lines.len());
            self.blocks[nb].lines.drain(0..k);
            remove -= k;
            nb += 1;
        }
        let _ = at;
        self.lines = self.lines + added_n - count;
        // Refresh what each touched block knows, split a big one, drop empty ones.
        for k in (b..nb).rev() {
            if self.blocks[k].lines.is_empty() {
                self.blocks.remove(k);
                continue;
            }
            let lines = std::mem::take(&mut self.blocks[k].lines);
            let mut parts: Vec<Block> = Vec::new();
            let mut it = lines.into_iter();
            loop {
                let chunk: Vec<String> = it.by_ref().take(BLOCK).collect();
                if chunk.is_empty() {
                    break;
                }
                let mut nbk = Block::new(chunk, &self.unit);
                if let Some(w) = wrap {
                    nbk.measure(w, &self.unit);
                }
                parts.push(nbk);
            }
            self.blocks.splice(k..k + 1, parts);
        }
        if self.blocks.is_empty() {
            self.blocks.push(Block::new(vec![String::new()], &self.unit));
            self.lines = 1;
            if let Some(w) = wrap {
                self.blocks[0].measure(w, &self.unit);
            }
        }
        if b >= self.blocks.len() {
            b = 0;
        }
        let first_line: usize = self.blocks[..b].iter().map(|x| x.lines.len()).sum();
        self.found.set((b, first_line));
    }

    // Word Wrap.

    pub fn wrap(&self) -> Option<usize> {
        self.wrap
    }

    /// Word Wrap at `width` cells, or off: every block is to be measured again (lazily).
    pub fn set_wrap(&mut self, wrap: Option<usize>) {
        if wrap == self.wrap {
            return;
        }
        self.wrap = wrap;
        for b in &mut self.blocks {
            b.forget_rows();
        }
    }

    /// Whether some block is not yet measured for Word Wrap.
    pub fn wrap_pending(&self) -> bool {
        self.wrap.is_some() && self.blocks.iter().any(|b| !b.measured())
    }

    /// Measures blocks not yet measured until about `budget` bytes are done; true if more are left.
    pub fn measure_some(&mut self, budget: usize) -> bool {
        let Some(w) = self.wrap else { return false };
        let mut done = 0;
        let unit = &self.unit;
        for b in &mut self.blocks {
            if !b.measured() {
                b.measure(w, unit);
                done += b.bytes() + b.lines.len();
                if done >= budget {
                    break;
                }
            }
        }
        self.wrap_pending()
    }

    /// Measures the block of `line` now (it is about to be shown).
    fn measure_line_block(&mut self, line: usize) {
        if let Some(w) = self.wrap {
            let (b, _) = self.locate(line);
            if !self.blocks[b].measured() {
                let unit = self.unit.clone();
                self.blocks[b].measure(w, &unit);
            }
        }
    }

    /// Measures every block from `line` on that `rows` rows will show.
    pub fn measure_shown(&mut self, line: usize, rows: usize) {
        if self.wrap.is_none() {
            return;
        }
        let mut l = line.min(self.lines - 1);
        let mut left = rows as i64 + 1;
        while left > 0 && l < self.lines {
            self.measure_line_block(l);
            left -= i64::from(self.rows_of(l));
            l += 1;
        }
    }

    /// The rows line `line` takes (1 without Word Wrap, and before its block is measured).
    pub fn rows_of(&self, line: usize) -> u32 {
        let (b, i) = self.locate(line);
        let block = &self.blocks[b];
        if block.measured() { block.rows[i] } else { 1 }
    }

    /// The row starts of line `line` (`[0]` without Word Wrap).
    pub fn row_starts(&self, line: usize) -> Vec<usize> {
        match self.wrap {
            Some(w) => self.unit.breaks(self.line(line), w),
            None => vec![0],
        }
    }

    /// All rows (an estimate while blocks are unmeasured).
    pub fn total_rows(&self) -> u64 {
        self.blocks.iter().map(Block::rows).sum()
    }

    /// The rows before line `line`.
    pub fn rows_before(&self, line: usize) -> u64 {
        let (b, i) = self.locate(line);
        let before: u64 = self.blocks[..b].iter().map(Block::rows).sum();
        let block = &self.blocks[b];
        before + if block.measured() { block.rows[..i].iter().map(|&r| u64::from(r)).sum() } else { i as u64 }
    }

    /// The line row `row` belongs to, and which of its rows it is.
    pub fn line_at_row(&self, row: u64) -> (usize, u32) {
        let mut first = 0usize;
        let mut left = row;
        for block in &self.blocks {
            let r = block.rows();
            if left < r {
                if !block.measured() {
                    return (first + left as usize, 0);
                }
                for (i, &n) in block.rows.iter().enumerate() {
                    if left < u64::from(n) {
                        return (first + i, left as u32);
                    }
                    left -= u64::from(n);
                }
            }
            left -= r.min(left);
            first += block.lines.len();
        }
        let last = self.lines - 1;
        (last, self.rows_of(last).saturating_sub(1))
    }
}

/// One step of Undo: at `at`, `inserted` took the place of `removed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub at: Pos,
    pub removed: Vec<String>,
    pub inserted: Vec<String>,
    kind: Kind,
}

/// What kind of change a step is (typing letters goes on in one step, as Backspaces and Deletes do).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Typing,
    Backspace,
    Delete,
    Other,
}

/// Where `lines` placed at `at` end.
pub fn end_of(at: Pos, lines: &[String]) -> Pos {
    match lines.len() {
        0 | 1 => Pos::new(at.line, at.byte + lines.first().map_or(0, String::len)),
        n => Pos::new(at.line + n - 1, lines[n - 1].len()),
    }
}

/// How many steps Undo keeps (a deliberate departure from 98's one: decisions.md, "Notepad").
pub const UNDO_DEPTH: usize = 50;

/// Undo and Redo.
#[derive(Clone, Debug, Default)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The last step may still grow (typing goes on).
    open: bool,
    /// Counts every change, undone and redone (the "changed" mark compares it).
    pub changes: u64,
}

impl History {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// The step being typed is finished (the caret moved, another kind of change came).
    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.open = false;
    }

    /// A change was made: `inserted` at `at` in place of `removed`.
    pub fn record(&mut self, at: Pos, removed: Vec<String>, inserted: Vec<String>, kind: Kind) {
        self.changes += 1;
        self.redo.clear();
        if self.open
            && let Some(last) = self.undo.last_mut()
            && last.kind == kind
        {
            let joined = match kind {
                // A letter typed right after the last one.
                Kind::Typing if removed == [""] && end_of(last.at, &last.inserted) == at => {
                    join(&mut last.inserted, &inserted);
                    true
                }
                // A Backspace right before the last one's place.
                Kind::Backspace if inserted == [""] && end_of(at, &removed) == last.at => {
                    let mut r = removed.clone();
                    join(&mut r, &last.removed);
                    last.removed = r;
                    last.at = at;
                    true
                }
                // A Delete at the same place.
                Kind::Delete if inserted == [""] && at == last.at => {
                    join(&mut last.removed, &removed);
                    true
                }
                _ => false,
            };
            if joined {
                return;
            }
        }
        self.undo.push(Step { at, removed, inserted, kind });
        if self.undo.len() > UNDO_DEPTH {
            self.undo.remove(0);
        }
        self.open = kind != Kind::Other;
    }

    /// The step to take back (moved to Redo).
    pub fn take_undo(&mut self) -> Option<Step> {
        self.open = false;
        let s = self.undo.pop()?;
        self.redo.push(s.clone());
        self.changes += 1;
        Some(s)
    }

    /// The step to do again (moved back to Undo).
    pub fn take_redo(&mut self) -> Option<Step> {
        self.open = false;
        let s = self.redo.pop()?;
        self.undo.push(s.clone());
        self.changes += 1;
        Some(s)
    }
}

/// `b` joined to the end of `a` (lines: the last of `a` continues with the first of `b`).
fn join(a: &mut Vec<String>, b: &[String]) {
    if let Some((first, rest)) = b.split_first() {
        if let Some(last) = a.last_mut() {
            last.push_str(first);
        } else {
            a.push(first.clone());
        }
        a.extend(rest.iter().cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("line {i}")).collect()
    }

    fn all(t: &Text) -> Vec<String> {
        t.lines().map(str::to_string).collect()
    }

    #[test]
    fn edits_across_blocks_keep_every_line_in_order() {
        let mut model = lines(3 * BLOCK + 7);
        let mut t = Text::new(model.clone());
        // Join lines across a block's edge, split one into many, take a whole block out.
        let ops: [(Pos, Pos, Vec<String>); 4] = [
            (Pos::new(BLOCK - 1, 2), Pos::new(BLOCK + 1, 3), vec!["X".into()]),
            (Pos::new(10, 0), Pos::new(10, 0), (0..BLOCK + 5).map(|i| format!("n{i}")).collect()),
            (Pos::new(3, 1), Pos::new(3 + BLOCK + 2, 0), vec!["".into(), "".into()]),
            (Pos::new(0, 0), Pos::new(usize::MAX, usize::MAX), vec!["".into()]),
        ];
        for (a, b, new) in ops {
            let (a, b) = (t.clamp(a), t.clamp(b));
            // The same edit on a plain list of lines.
            let head = model[a.line][..a.byte].to_string();
            let tail = model[b.line][b.byte..].to_string();
            let mut repl: Vec<String> = new.clone();
            repl[0] = head + &repl[0];
            let last = repl.len() - 1;
            repl[last].push_str(&tail);
            model.splice(a.line..=b.line, repl);
            let end = t.replace(a, b, &new);
            assert_eq!(all(&t), model);
            assert_eq!(t.line_count(), model.len());
            assert_eq!(end, t.clamp(end));
            for (k, l) in model.iter().enumerate().step_by(97) {
                assert_eq!(t.line(k), l);
            }
        }
        assert!(t.is_empty());
    }

    #[test]
    fn word_wrap_breaks_after_spaces_and_inside_long_words() {
        // 98's LONG.TXT: words of 10 cells, 71 cells a row: 7 words a row.
        let line: String = (1..=30).map(|i| format!("word{i:02}abc ")).collect();
        let b = breaks(&line, 71);
        assert_eq!(b[1], 70);
        assert_eq!(b[2], 140);
        // A word longer than the row is broken at the edge.
        assert_eq!(breaks(&"x".repeat(25), 10), vec![0, 10, 20]);
        // Spaces hang past the edge; no empty row for them.
        assert_eq!(breaks("abcd      efgh", 5), vec![0, 10]);
        assert_eq!(breaks("", 5), vec![0]);
        assert_eq!(width_of("a\tb"), 9);
    }

    #[test]
    fn rows_are_counted_lazily_and_found_both_ways() {
        let mut t = Text::new((0..2000).map(|i| if i % 2 == 0 { "x".repeat(25) } else { "y".into() }).collect());
        t.set_wrap(Some(10));
        assert!(t.wrap_pending());
        assert_eq!(t.total_rows(), 2000, "unmeasured: a row a line");
        t.measure_shown(0, 24);
        assert_eq!(t.rows_of(0), 3);
        while t.measure_some(1000) {}
        assert_eq!(t.total_rows(), 1000 * 3 + 1000);
        assert_eq!(t.rows_before(4), 8);
        assert_eq!(t.line_at_row(8), (4, 0));
        assert_eq!(t.line_at_row(10), (4, 2));
        assert_eq!(t.line_at_row(11), (5, 0));
        // An edit measures its own block again.
        let e = t.end();
        t.replace(Pos::new(1, 0), Pos::new(1, 1), &["z".repeat(30)]);
        assert_eq!(t.rows_of(1), 3);
        assert_eq!(t.total_rows(), 4002);
        assert_eq!(t.end(), e);
    }

    #[test]
    fn typing_is_one_step_and_undo_takes_back_fifty() {
        let mut h = History::default();
        h.record(Pos::new(0, 0), vec!["".into()], vec!["a".into()], Kind::Typing);
        h.record(Pos::new(0, 1), vec!["".into()], vec!["b".into()], Kind::Typing);
        h.record(Pos::new(0, 2), vec!["".into()], vec!["".into(), "".into()], Kind::Typing);
        let s = h.take_undo().unwrap();
        assert_eq!((s.at, s.inserted), (Pos::new(0, 0), vec!["ab".to_string(), String::new()]));
        assert!(!h.can_undo() && h.can_redo());
        for i in 0..UNDO_DEPTH + 5 {
            h.record(Pos::new(i, 0), vec!["x".into()], vec!["y".into()], Kind::Other);
        }
        assert!(!h.can_redo(), "a new change forgets what was undone");
        let mut n = 0;
        while h.take_undo().is_some() {
            n += 1;
        }
        assert_eq!(n, UNDO_DEPTH);
    }
}
