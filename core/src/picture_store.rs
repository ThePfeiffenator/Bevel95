//! The rule of the bar's store of live pictures under the XP and 7 styles (brief 125, the owner:
//! "Sometimes the XP high res look has my own icons on the left of start menu at low res and other
//! times it's high res"): when a program's picture at a size is read, read again, or left as it is.
//! The platform's store (`platform/win/src/seven_store.rs`) keeps one `State` per file and size and
//! asks `needs_read` before each read; what a row shows meanwhile is a stand-in (the small picture
//! enlarged, or the default program's), never kept as the final answer while tries remain.

use std::time::Duration;

/// How often a picture that could not be read is tried in all (the first read and two more), and
/// how long after a failed try the next may be: a program that truly has no picture of that size
/// costs three reads, not one at every opening of the menu or paint of the bar.
pub const TRIES: u8 = 3;
pub const RETRY_AFTER: Duration = Duration::from_secs(2);

/// What is known of one file's picture at one size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Never read (wanted, not yet reached).
    Unread,
    /// Read: the picture is there.
    Have,
    /// Read `tries` times without a picture, the last `since` ago.
    Missing { tries: u8, since: Duration },
}

/// What a row or slot shows for a file in `state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Its own picture at the size.
    Own,
    /// A stand-in for now (the store will read it, or read it again).
    StandInForNow,
    /// A stand-in for good: the file truly has no picture of that size (every try spent).
    StandIn,
}

/// Whether the store reads the file (again) at its next look.
pub fn needs_read(state: State) -> bool {
    match state {
        State::Unread => true,
        State::Have => false,
        State::Missing { tries, since } => tries < TRIES && since >= RETRY_AFTER,
    }
}

/// The state after a read that `found` a picture or not (`before`: the state it was read from).
pub fn after_read(before: State, found: bool) -> State {
    if found {
        return State::Have;
    }
    let tries = match before {
        State::Missing { tries, .. } => tries.saturating_add(1),
        _ => 1,
    };
    State::Missing { tries, since: Duration::ZERO }
}

/// What is shown for a file in `state`.
pub fn shown(state: State) -> Shown {
    match state {
        State::Have => Shown::Own,
        State::Missing { tries, .. } if tries >= TRIES => Shown::StandIn,
        _ => Shown::StandInForNow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unread: a stand-in for now, read at the next look. It arrives (read while the menu is open):
    /// its own picture from then on, never read again.
    #[test]
    fn a_picture_shows_a_stand_in_until_it_arrives() {
        assert!(needs_read(State::Unread));
        assert_eq!(shown(State::Unread), Shown::StandInForNow);
        let s = after_read(State::Unread, true);
        assert_eq!(s, State::Have);
        assert_eq!(shown(s), Shown::Own);
        assert!(!needs_read(s));
    }

    /// A read that failed (a slow or busy file): the stand-in is not the final answer; after a
    /// short wait it is read again, and found then.
    #[test]
    fn a_failed_read_is_tried_again_and_can_still_arrive() {
        let s = after_read(State::Unread, false);
        assert_eq!(s, State::Missing { tries: 1, since: Duration::ZERO });
        assert_eq!(shown(s), Shown::StandInForNow);
        assert!(!needs_read(s), "not at once again");
        let later = State::Missing { tries: 1, since: RETRY_AFTER };
        assert!(needs_read(later), "at the next opening after the wait");
        assert_eq!(after_read(later, true), State::Have);
    }

    /// A file that truly has no picture of the size: three reads in all, then the stand-in for
    /// good and no more reads.
    #[test]
    fn a_file_with_no_picture_costs_three_reads() {
        let mut s = State::Unread;
        let mut reads = 0;
        for _ in 0..10 {
            if let State::Missing { tries, .. } = s {
                s = State::Missing { tries, since: RETRY_AFTER * 10 };
            }
            if needs_read(s) {
                reads += 1;
                s = after_read(s, false);
            }
        }
        assert_eq!(reads, usize::from(TRIES));
        assert_eq!(shown(s), Shown::StandIn);
    }
}
