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
    /// 35 ms at Fast: private/decisions.md, "Hearts").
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

impl State {
    pub fn to_text(&self) -> String {
        let speed = match self.speed {
            Speed::Slow => "Slow",
            Speed::Normal => "Normal",
            Speed::Fast => "Fast",
        };
        let mut out = String::from("# Hearts settings.\r\n");
        let mut line = |key: &str, value: &str| out.push_str(&format!("{key} = {value}\r\n"));
        line("name", &self.name);
        line("p1name", &self.names[0]);
        line("p2name", &self.names[1]);
        line("p3name", &self.names[2]);
        line("speed", speed);
        line("sound", if self.sound { "on" } else { "off" });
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
    fn defaults_stand_where_lines_are_missing() {
        let read = State::parse("name = You\r\njunk line\r\np2name = \r\n");
        assert_eq!(read.name, "You");
        assert_eq!(read.names, State::default().names);
        assert_eq!(read.speed, Speed::Normal);
        assert!(read.sound);
    }
}
