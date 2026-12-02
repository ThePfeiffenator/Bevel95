//! What Outlook Express remembers between runs (mail.txt beside settings.txt; "state persists", the
//! owner's rule; 98's OE kept its layout in the registry): the window's restored place, whether it
//! was maximized, the folder list's width, the message list's height, the status bar.

use super::window::{LIST_H, TREE_W};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// The window's restored place: its corner in screen pixels, its size in 1x pixels; `None`
    /// before the first run (98's 600 x 411).
    pub window: Option<(i32, i32, i32, i32)>,
    pub maximized: bool,
    pub tree_w: i32,
    pub list_h: i32,
    pub status_bar: bool,
    /// The plain message about the Outbox ("real mail is not connected yet") was shown once.
    pub told_outbox: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { window: None, maximized: false, tree_w: TREE_W, list_h: LIST_H, status_bar: true, told_outbox: false }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (key.trim(), value.trim());
            let number = value.parse::<i32>().ok().filter(|n| (20..=4000).contains(n));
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
                "folder_list_width" => s.tree_w = number.unwrap_or(TREE_W),
                "message_list_height" => s.list_h = number.unwrap_or(LIST_H),
                "status_bar" => s.status_bar = value != "0",
                "told_outbox" => s.told_outbox = value == "1",
                _ => {}
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let mut t = String::from("# Outlook Express's own settings (Bevel95): its window and layout\r\n");
        if let Some((x, y, w, h)) = self.window {
            t += &format!("window = {x},{y},{w},{h}\r\n");
        }
        t += &format!(
            "maximized = {}\r\nfolder_list_width = {}\r\nmessage_list_height = {}\r\nstatus_bar = {}\r\n",
            u8::from(self.maximized),
            self.tree_w,
            self.list_h,
            u8::from(self.status_bar)
        );
        t += &format!("told_outbox = {}\r\n", u8::from(self.told_outbox));
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_reads_back_and_rubbish_is_left_out() {
        let s = Settings { window: Some((-5, 10, 600, 411)), maximized: true, tree_w: 180, list_h: 150, status_bar: false, told_outbox: true };
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse("window = 1,2,0,4\r\nfolder_list_width = 5\r\nnonsense\r\n"), Settings::default());
    }
}
