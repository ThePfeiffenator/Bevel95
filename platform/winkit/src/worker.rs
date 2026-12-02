//! Every worker thread of Bevel95's programs starts here (the audit of 2026-12-02, finding 7).
//!
//! A panic on a worker thread first runs the program's panic hook (`panic::install`: it logs the
//! place and runs the program's panic rule: the bar gives the screen back and closes, the other
//! programs close their windows). Then the thread unwinds; here that end is caught, so the thread
//! ends quietly, and one more line names the thread and the place (fixed words only: never the
//! panic's message, which can hold a person's text). Nothing here waits for the main thread.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread::JoinHandle;

use crate::log::log;

/// Starts `work` on a thread named `name`. Its answer is `Some` when it ended normally and `None`
/// when it panicked (the panic rule has acted by then).
pub fn spawn<T: Send + 'static>(name: &str, work: impl FnOnce() -> T + Send + 'static) -> std::io::Result<JoinHandle<Option<T>>> {
    let owned = name.to_string();
    std::thread::Builder::new().name(owned.clone()).spawn(move || match catch_unwind(AssertUnwindSafe(work)) {
        Ok(answer) => Some(answer),
        Err(_) => {
            log(&ended_words(&owned, crate::panic::last_place().map(|(_, at)| at)));
            None
        }
    })
}

/// The log's line for a worker thread a panic ended: its name and the place, nothing else.
fn ended_words(thread: &str, at: Option<String>) -> String {
    format!(
        "the worker thread \"{thread}\" ended by a panic at {}; the program's panic rule acts",
        at.as_deref().unwrap_or("an unknown place")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A worker's answer comes back; a panicking worker ends quietly with `None` (the test's own
    /// panic: no hook of a program is installed in a test).
    #[test]
    fn a_worker_answers_or_ends_quietly() {
        assert_eq!(spawn("test worker", || 7).unwrap().join().unwrap(), Some(7));
        let ended = spawn("test worker panic", || -> u8 { panic!("a test's own panic") }).unwrap().join();
        assert_eq!(ended.unwrap(), None, "caught: the thread itself ended normally");
        let words = ended_words("apps list", Some("src\\apps.rs:93".into()));
        assert_eq!(words, "the worker thread \"apps list\" ended by a panic at src\\apps.rs:93; the program's panic rule acts");
    }
}
