//! hearts.txt in Bevel95's data folder, saved as Solitaire saves solitaire.txt, through the shared
//! safe way of writing a state file: read with a size limit; a file that cannot be read is logged,
//! kept as it is and never saved over (also later, once it can be read: this program's picture
//! of it is then only the defaults, `state_file::save`); a save replaces only Hearts' own lines
//! and keeps every other line of the person's; the file is written whole.

use std::io;
use std::path::Path;

use bevel_core::hearts::state::State;
use bevel_winkit::log::data_dir;
use bevel_winkit::state_file::{self, Read};

const FILE: &str = "hearts.txt";
/// hearts.txt holds six short lines; a larger file is not Hearts' and is left alone.
const AT_MOST: u64 = 64 * 1024;

pub fn load() -> State {
    load_at(&data_dir().join(FILE))
}

pub fn save(state: &State) -> io::Result<()> {
    save_at(&data_dir().join(FILE), state)
}

fn load_at(path: &Path) -> State {
    State::parse(&state_file::load_at_most(path, AT_MOST).text().unwrap_or_default())
}

fn save_at(path: &Path, state: &State) -> io::Result<()> {
    let existing = match state_file::read_at_most(path, AT_MOST) {
        Read::Text(text) => text,
        Read::Missing => String::new(),
        Read::Unreadable(why) => return Err(io::Error::other(format!("not saved, the file is kept as it is: {why}"))),
    };
    state_file::save(path, &state.merged_into(&existing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::current_exe().unwrap().with_file_name(format!("hearts-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// F6 of the review of 2026-12-05: a file that could not be read at the start is never
    /// replaced by the defaults, even once it can be read again; the person's own lines stay.
    #[test]
    fn an_unreadable_file_is_kept_and_the_persons_lines_stay() {
        let dir = scratch("settings");
        let file = dir.join(FILE);
        fs::write(&file, b"name = Matt\0\r\n").unwrap();
        assert_eq!(load_at(&file), State::default(), "unreadable: the defaults");
        fs::write(&file, "# my note\r\nname = Matt\r\np1name = Ann\r\n").unwrap();
        assert!(save_at(&file, &State::default()).is_err(), "never saved over after a failed load");
        assert_eq!(fs::read_to_string(&file).unwrap(), "# my note\r\nname = Matt\r\np1name = Ann\r\n");

        let mut state = load_at(&file);
        assert_eq!((state.name.as_str(), state.names[0].as_str()), ("Matt", "Ann"));
        state.sound = false;
        save_at(&file, &state).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("# my note\r\nname = Matt\r\np1name = Ann\r\n"), "{text}");
        assert!(text.ends_with("sound = off\r\n"), "{text}");

        fs::write(&file, vec![b'#'; AT_MOST as usize + 1]).unwrap();
        assert_eq!(load_at(&file), State::default(), "too large: the defaults");
        assert!(save_at(&file, &state).is_err(), "and kept");
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&dir).unwrap();
    }
}
