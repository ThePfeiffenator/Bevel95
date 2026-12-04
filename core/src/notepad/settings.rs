//! What Notepad remembers between runs (notepad.txt beside settings.txt; "state persists", the
//! owner's rule: 95's and 98's Notepad remembered nothing, XP's kept its window and Word Wrap in the
//! registry): the window's restored place, whether it was maximized, Word Wrap, the last folder.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The window's restored place: its corner in screen pixels, its size in 1x pixels; `None`
    /// before the first run (98's 600 x 411 at Windows' next place).
    pub window: Option<(i32, i32, i32, i32)>,
    pub maximized: bool,
    pub word_wrap: bool,
    /// XP's View > Status Bar (written only when on).
    pub status_bar: bool,
    /// The folder a file was last opened from or saved in (the file windows open there).
    pub folder: Option<String>,
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "window" => {
                    let n: Option<Vec<i32>> = value.split(',').map(|v| v.trim().parse().ok()).collect();
                    if let Some(&[x, y, w, h]) = n.as_deref()
                        && w > 0
                        && h > 0
                    {
                        s.window = Some((x, y, w, h));
                    }
                }
                "maximized" => s.maximized = value == "1",
                "word_wrap" => s.word_wrap = value == "1",
                "status_bar" => s.status_bar = value == "1",
                "folder" if !value.is_empty() => s.folder = Some(value.to_string()),
                _ => {}
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = String::from("# Notepad's own settings (Bevel95)\r\n");
        if let Some((x, y, w, h)) = self.window {
            t += &format!("window = {x},{y},{w},{h}\r\n");
        }
        t += &format!("maximized = {}\r\nword_wrap = {}\r\n", u8::from(self.maximized), u8::from(self.word_wrap));
        if self.status_bar {
            t += "status_bar = 1\r\n";
        }
        if let Some(f) = &self.folder {
            t += &format!("folder = {f}\r\n");
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_reads_back_and_rubbish_is_left_out() {
        let s = Settings { window: Some((-5, 10, 600, 411)), maximized: true, word_wrap: true, status_bar: true, folder: Some("C:\\Docs".into()) };
        assert_eq!(Settings::parse(&s.to_text()), s);
        let r = Settings::parse("window = 1,2,0,4\r\nword_wrap = yes\r\nnonsense\r\n");
        assert_eq!(r, Settings::default());
    }
}
