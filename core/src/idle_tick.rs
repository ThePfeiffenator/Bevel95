//! When timers may rest (the audit of 2026-12-02, finding 8: timers ran while nothing happened).

/// Whether the bar's 100 ms tick runs: not while the screen is off or the session is locked (no
/// one sees the bar then; back on, it runs at once and catches up within one tick).
pub fn runs(screen_off: bool, locked: bool) -> bool {
    !screen_off && !locked
}

/// What a window's timer does from now on, given whether it runs and whether its window needs it:
/// `Some(true)` start it, `Some(false)` stop it, `None` leave it as it is.
pub fn change(running: bool, needed: bool) -> Option<bool> {
    (running != needed).then_some(needed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tick_rests_while_no_one_can_see_the_bar() {
        assert!(runs(false, false));
        assert!(!runs(true, false), "screen off");
        assert!(!runs(false, true), "session locked");
        assert!(!runs(true, true));
    }

    #[test]
    fn a_timer_starts_and_stops_only_when_its_need_changes() {
        assert_eq!(change(false, true), Some(true));
        assert_eq!(change(true, false), Some(false));
        assert_eq!(change(true, true), None);
        assert_eq!(change(false, false), None);
    }
}
