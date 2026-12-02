//! What Paint remembers between runs (paint.txt beside settings.txt), as 98's kept it in the
//! registry (`...\Applets\Paint`): the window's place and whether it was maximized, the size of the
//! last picture (File > New and the next start use it), which of the tool box, color box and status
//! bar show, and the recent files.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The window's restored place in screen pixels (left, top, width, height); `None` before the
    /// first run, when 98 opened its 275 x 400 window at the screen's corner.
    pub window: Option<(i32, i32, i32, i32)>,
    pub maximized: bool,
    pub picture: (i32, i32),
    pub tool_box: bool,
    pub color_box: bool,
    pub status_bar: bool,
    /// Full paths, the newest first (at most 4).
    pub recent: Vec<String>,
    /// How many steps Undo keeps, when written by hand (`paint_undo = 3` for 98's three); else `undo::DEPTH`.
    pub undo_depth: Option<usize>,
    /// The folder the last picture was opened from or saved in (the file windows open there).
    pub folder: Option<String>,
    /// View > Text Toolbar.
    pub text_toolbar: bool,
    /// The Text tool's size (1 to 8), Bold and Underline.
    pub text: (i32, bool, bool),
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            window: None,
            maximized: false,
            picture: super::PICTURE_SIZE,
            tool_box: true,
            color_box: true,
            status_bar: true,
            recent: Vec::new(),
            undo_depth: None,
            folder: None,
            text_toolbar: true,
            text: (1, false, false),
        }
    }
}

/// The largest picture Paint makes or keeps as its next size (a picture of 4096 x 4096 is 64 MB).
pub const MAX_SIDE: i32 = 4096;

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let numbers = |v: &str| v.split(',').map(|n| n.trim().parse::<i32>()).collect::<Result<Vec<_>, _>>().ok();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "window" => {
                    if let Some(&[x, y, w, h]) = numbers(value).as_deref()
                        && w > 0
                        && h > 0
                    {
                        s.window = Some((x, y, w, h));
                    }
                }
                "maximized" => s.maximized = value == "1",
                "picture" => {
                    if let Some(&[w, h]) = numbers(value).as_deref()
                        && (1..=MAX_SIDE).contains(&w)
                        && (1..=MAX_SIDE).contains(&h)
                    {
                        s.picture = (w, h);
                    }
                }
                "tool_box" => s.tool_box = value != "0",
                "color_box" => s.color_box = value != "0",
                "status_bar" => s.status_bar = value != "0",
                "paint_undo" => s.undo_depth = value.parse::<usize>().ok().filter(|&n| (1..=1000).contains(&n)),
                "recent" if !value.is_empty() && s.recent.len() < 4 => s.recent.push(value.to_string()),
                "folder" if !value.is_empty() => s.folder = Some(value.to_string()),
                "text_toolbar" => s.text_toolbar = value != "0",
                "text" => {
                    if let Some(&[n, b, u]) = numbers(value).as_deref()
                        && (1..=8).contains(&n)
                    {
                        s.text = (n, b == 1, u == 1);
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = String::from("# Paint's own settings (Bevel95)\r\n");
        if let Some((x, y, w, h)) = self.window {
            t += &format!("window = {x},{y},{w},{h}\r\n");
        }
        t += &format!("maximized = {}\r\n", u8::from(self.maximized));
        t += &format!("picture = {},{}\r\n", self.picture.0, self.picture.1);
        t += &format!("tool_box = {}\r\ncolor_box = {}\r\nstatus_bar = {}\r\n", u8::from(self.tool_box), u8::from(self.color_box), u8::from(self.status_bar));
        if let Some(n) = self.undo_depth {
            t += &format!("paint_undo = {n}\r\n");
        }
        for r in &self.recent {
            t += &format!("recent = {r}\r\n");
        }
        if let Some(f) = &self.folder {
            t += &format!("folder = {f}\r\n");
        }
        t += &format!("text_toolbar = {}\r\ntext = {},{},{}\r\n", u8::from(self.text_toolbar), self.text.0, u8::from(self.text.1), u8::from(self.text.2));
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_writes_and_skips_nonsense() {
        assert_eq!(Settings::parse(""), Settings::default());
        let s = Settings {
            window: Some((-5, 10, 640, 480)),
            maximized: true,
            picture: (7, 3),
            tool_box: false,
            color_box: true,
            status_bar: false,
            recent: vec!["C:\\a.bmp".into(), "D:\\b c.bmp".into()],
            undo_depth: Some(3),
            folder: Some("D:\\Drawings".into()),
            text_toolbar: false,
            text: (4, true, false),
        };
        assert_eq!(Settings::parse(&s.to_text()), s);
        let odd = Settings::parse("picture = 0,5\nwindow = 1,2,0,4\npicture = 99999,3\nrecent = \n");
        assert_eq!(odd, Settings::default());
    }
}
