//! What the browser remembers between runs (brief 124, the owner's rule "state persists"): the
//! last window's place and size and whether it was maximized, and View's Status Bar and Classic
//! Scroll Bars. Kept in `explorer-web.txt` in Bevel95's data folder (written whole through
//! `winkit::state_file` by the program); nothing of the pages is in it.
//!
//! ```text
//! place = 120 80
//! size = 600 411
//! maximized = no
//! status_bar = yes
//! classic_scroll_bars = yes
//! ```
//! `place` is the window's top-left corner on the screen (screen pixels); `size` its size in the
//! look's 1x pixels (so it follows a change of Bevel95's size).

/// The browser's remembered state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remembered {
    pub place: Option<(i32, i32)>,
    pub size: Option<(i32, i32)>,
    pub maximized: bool,
    pub status_bar: bool,
    pub classic: bool,
}

impl Default for Remembered {
    fn default() -> Remembered {
        Remembered { place: None, size: None, maximized: false, status_bar: true, classic: true }
    }
}

/// The smallest size remembered (the window's own least size, 1x).
pub const LEAST: (i32, i32) = (250, 200);
/// The largest (a size past it is a damaged file's).
pub const MOST: (i32, i32) = (8000, 8000);

fn pair(value: &str) -> Option<(i32, i32)> {
    let mut parts = value.split_whitespace().map(str::parse::<i32>);
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b)), None) => Some((a, b)),
        _ => None,
    }
}

fn yes_no(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

impl Remembered {
    /// Reads the file's text; a line it does not know, or a value out of reach, is passed over
    /// (that setting keeps its default).
    pub fn parse(text: &str) -> Remembered {
        let mut r = Remembered::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.trim() {
                "place" => r.place = pair(value).filter(|&(x, y)| x.abs() <= 100_000 && y.abs() <= 100_000),
                "size" => {
                    r.size = pair(value).filter(|&(w, h)| (LEAST.0..=MOST.0).contains(&w) && (LEAST.1..=MOST.1).contains(&h));
                }
                "maximized" => r.maximized = yes_no(value).unwrap_or(r.maximized),
                "status_bar" => r.status_bar = yes_no(value).unwrap_or(r.status_bar),
                "classic_scroll_bars" => r.classic = yes_no(value).unwrap_or(r.classic),
                _ => {}
            }
        }
        r
    }

    /// The file's text.
    pub fn to_text(&self) -> String {
        let yn = |b: bool| if b { "yes" } else { "no" };
        let mut out = String::from("# Bevel95's Internet Explorer: what it remembers between runs\n");
        if let Some((x, y)) = self.place {
            out.push_str(&format!("place = {x} {y}\n"));
        }
        if let Some((w, h)) = self.size {
            out.push_str(&format!("size = {w} {h}\n"));
        }
        out.push_str(&format!("maximized = {}\n", yn(self.maximized)));
        out.push_str(&format!("status_bar = {}\n", yn(self.status_bar)));
        out.push_str(&format!("classic_scroll_bars = {}\n", yn(self.classic)));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is written is read back; the defaults are the browser's (status bar and classic bars
    /// on); bad lines and sizes out of reach are passed over.
    #[test]
    fn what_is_remembered_is_read_back() {
        let r = Remembered { place: Some((-20, 35)), size: Some((640, 480)), maximized: true, status_bar: false, classic: false };
        assert_eq!(Remembered::parse(&r.to_text()), r);
        assert_eq!(Remembered::parse(""), Remembered::default());
        assert!(Remembered::default().status_bar && Remembered::default().classic);
        let bad = Remembered::parse("place = 1\nsize = 10 10\nmaximized = maybe\nstatus_bar = no\nnonsense\nsize = 99999 300\n");
        assert_eq!(bad, Remembered { status_bar: false, ..Remembered::default() });
        assert_eq!(Remembered::parse("size = 250 200").size, Some(LEAST));
    }
}
