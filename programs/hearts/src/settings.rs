//! hearts.txt in Bevel95's data folder, through the shared safe way of writing a state file: read
//! first (a file that cannot be read is kept as it is and not saved over), then written whole.

use std::io;

use bevel_core::hearts::state::State;
use bevel_winkit::log::data_dir;
use bevel_winkit::state_file::{self, Read};

const FILE: &str = "hearts.txt";

pub fn load() -> State {
    State::parse(&state_file::load(&data_dir().join(FILE)).text().unwrap_or_default())
}

pub fn save(state: &State) -> io::Result<()> {
    let path = data_dir().join(FILE);
    if let Read::Unreadable(why) = state_file::read(&path) {
        return Err(io::Error::other(format!("not saved, the file is kept as it is: {why}")));
    }
    state_file::write_whole(&path, state.to_text().as_bytes())
}
