//! hearts.txt beside settings.txt: what the original kept in the registry (the person's name, the
//! three computer players' names, the animation speed), and the Sound choice, which Bevel95
//! remembers too (what a person sets is kept between runs). From the pull request this program
//! builds on; the sound line added.

/// The Options dialog's Animation speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Speed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl Speed {
    /// How fast a card slides across the table, in pixels per millisecond, as measured on the
    /// Windows 98 Reference PC (a 250-pixel slide took about 260 ms at Slow, 70 ms at Normal and
    /// 35 ms at Fast: decisions.md, "Hearts").
    pub fn pixels_per_ms(self) -> f64 {
        match self {
            Speed::Slow => 1.0,
            Speed::Normal => 3.5,
            Speed::Fast => 7.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub name: String,
    pub names: [String; 3],
    pub speed: Speed,
    pub sound: bool,
}

pub const DEFAULT_NAMES: [&str; 3] = ["Pauline", "Michele", "Ben"];

impl Default for State {
    fn default() -> State {
        State { name: String::new(), names: DEFAULT_NAMES.map(String::from), speed: Speed::Normal, sound: true }
    }
}

/// The keys hearts.txt holds, in the order they are written.
const KEYS: [&str; 6] = ["name", "p1name", "p2name", "p3name", "speed", "sound"];

impl State {
    /// Each key's line, in the order of `KEYS`.
    fn lines(&self) -> [String; 6] {
        let speed = match self.speed {
            Speed::Slow => "Slow",
            Speed::Normal => "Normal",
            Speed::Fast => "Fast",
        };
        let values =
            [&*self.name, &*self.names[0], &*self.names[1], &*self.names[2], speed, if self.sound { "on" } else { "off" }];
        std::array::from_fn(|i| format!("{} = {}\r\n", KEYS[i], values[i]))
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("# Hearts settings.\r\n");
        for line in self.lines() {
            out.push_str(&line);
        }
        out
    }

    /// hearts.txt's text `existing` with this state's values (Solitaire's way of saving): each
    /// key's first line replaced in its place, a repeated one dropped, every other line (the
    /// person's own notes, keys a later Bevel95 may add) kept as it was, a missing key added at
    /// the end. An empty file gets the whole text.
    pub fn merged_into(&self, existing: &str) -> String {
        if existing.trim().is_empty() {
            return self.to_text();
        }
        let lines = self.lines();
        let mut written = [false; 6];
        let mut out = String::new();
        for row in existing.lines() {
            let key = row.split_once(" = ").map(|(key, _)| key.trim());
            match key.and_then(|key| KEYS.iter().position(|&k| k == key)) {
                Some(i) => {
                    if !written[i] {
                        out.push_str(&lines[i]);
                        written[i] = true;
                    }
                }
                None => {
                    out.push_str(row);
                    out.push_str("\r\n");
                }
            }
        }
        for (line, _) in lines.iter().zip(written).filter(|(_, done)| !done) {
            out.push_str(line);
        }
        out
    }

    /// Reads what the file carries; defaults stand where a line or a value is missing.
    pub fn parse(text: &str) -> State {
        let mut state = State::default();
        for row in text.lines() {
            let Some((key, value)) = row.split_once(" = ") else { continue };
            let value = value.trim();
            match key.trim() {
                "name" => state.name = value.chars().take(15).collect(),
                "p1name" if !value.is_empty() => state.names[0] = value.chars().take(15).collect(),
                "p2name" if !value.is_empty() => state.names[1] = value.chars().take(15).collect(),
                "p3name" if !value.is_empty() => state.names[2] = value.chars().take(15).collect(),
                "speed" => {
                    state.speed = match value {
                        "Slow" => Speed::Slow,
                        "Fast" => Speed::Fast,
                        _ => Speed::Normal,
                    }
                }
                "sound" => state.sound = value != "off",
                _ => {}
            }
        }
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_field() {
        let state = State {
            name: "Matt".into(),
            names: ["A".into(), "B".into(), "C".into()],
            speed: Speed::Fast,
            sound: false,
        };
        let text = state.to_text();
        assert!(text.starts_with("# Hearts settings.\r\n"));
        assert_eq!(State::parse(&text), state);
    }

    #[test]
    fn a_save_keeps_the_persons_own_lines_and_replaces_only_the_keys() {
        let state = State { name: "Matt".into(), names: ["A".into(), "B".into(), "C".into()], speed: Speed::Slow, sound: false };
        let existing = "# my note\r\nname = Old\r\nspeed = Fast\r\nlater = kept\r\nname = Twice\r\n";
        let merged = state.merged_into(existing);
        assert_eq!(
            merged,
            "# my note\r\nname = Matt\r\nspeed = Slow\r\nlater = kept\r\np1name = A\r\np2name = B\r\np3name = C\r\nsound = off\r\n"
        );
        assert_eq!(State::parse(&merged), state);
        assert_eq!(state.merged_into(""), state.to_text(), "a new file gets the whole text");
    }

    #[test]
    fn defaults_stand_where_lines_are_missing() {
        let read = State::parse("name = You\r\njunk line\r\np2name = \r\n");
        assert_eq!(read.name, "You");
        assert_eq!(read.names, State::default().names);
        assert_eq!(read.speed, Speed::Normal);
        assert!(read.sound);
    }
}
