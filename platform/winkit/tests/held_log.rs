//! A first run of Setup has no place yet: its log lines are held back (`log::hold_lines`) and
//! written only once it has one (`write_held`), or dropped (`drop_held`), so a Cancel leaves
//! nothing behind, not even the installed folder (the round of 2026-12-03: a window of Setup's that
//! came forward with the input joined wrote one line and made the folder). Tried in this test's own
//! process (the hold is the process's), on a scratch %LOCALAPPDATA%.

use bevel_winkit::log;

#[test]
fn held_lines_are_written_only_when_setup_has_a_place() {
    let base = std::env::temp_dir().join(format!("bevel95-held-log-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    // SAFETY: the only test of this program; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("LOCALAPPDATA", &base) };
    let dir = log::installed_dir();
    assert!(dir.starts_with(&base), "a scratch place");
    let file = dir.join("bevel95.log");

    // Held, then dropped (Setup cancelled): nothing written, no folder made.
    log::hold_lines();
    log::log("a window came forward only with the input joined (time 1)");
    assert!(!dir.exists(), "no folder while the lines are held");
    log::drop_held();
    assert!(!dir.exists(), "nothing after they are dropped");

    // Held, then written (Setup chose Install): both lines, in their order, then the next at once.
    log::hold_lines();
    log::log("held one");
    log::log("held two");
    assert!(!dir.exists());
    log::write_held();
    log::log("at once");
    let text = std::fs::read_to_string(&file).unwrap();
    let lines: Vec<&str> = text.lines().map(|l| l.split_once("] ").map_or(l, |(_, m)| m)).collect();
    assert_eq!(lines, ["held one", "held two", "at once"]);
    assert!(!text.contains("input joined"), "the dropped line never came");
    let _ = std::fs::remove_dir_all(&base);
}
