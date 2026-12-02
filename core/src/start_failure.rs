//! When Bevel95 cannot start, it says so (decisions.md, "When Bevel95 cannot start"; GitHub issue
//! 16: a person double-clicked Bevel95 and saw nothing at all). The words of the one message box a
//! failed start shows, the log's first lines that a helper reads to judge a report, and the check
//! that a bar which started also shows. Fixed words and numbers only: no text from outside
//! Bevel95 (the log's rule, "Milestone 1 decisions"); the box may name the log's own path.

/// A step of the bar's start whose failure keeps the bar from showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The bar's place: the named lock that keeps two bars apart (`bar::take_place`).
    Place,
    /// The bar's window class (RegisterClassExW).
    WindowClass,
    /// The bar's window (CreateWindowExW).
    Window,
    /// The bar's window exists but stayed invisible after a second try.
    Showing,
}

impl Step {
    /// The step's name, as the box and the log say it.
    pub fn name(self) -> &'static str {
        match self {
            Step::Place => "place",
            Step::WindowClass => "window class",
            Step::Window => "window",
            Step::Showing => "showing",
        }
    }

    /// What could not be done, in plain words.
    pub fn plain(self) -> &'static str {
        match self {
            Step::Place => "Windows did not let Bevel95 make the lock that keeps two Bevel95 taskbars apart.",
            Step::WindowClass => "Windows did not let Bevel95 register its taskbar's kind of window.",
            Step::Window => "Windows did not let Bevel95 make its taskbar window.",
            Step::Showing => "Bevel95's taskbar window was made, but Windows did not show it, even after a second try.",
        }
    }
}

/// Where the log of this run is, as a person can find it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogPlace {
    /// The installed copy's (or a not-yet-installed start's) log: its full path.
    Installed(String),
    /// A portable copy's log: its full path, in the copy's own folder.
    Portable(String),
    /// Not decided yet (the start ended before its data folder was known): nothing was logged.
    NotKnown,
}

impl LogPlace {
    fn said(&self) -> String {
        match self {
            LogPlace::Installed(path) => format!("What happened is written in Bevel95's log:\n{path}"),
            LogPlace::Portable(path) => {
                format!("What happened is written in Bevel95's log, in the folder of this portable copy, beside bevel95.exe:\n{path}")
            }
            LogPlace::NotKnown => "Nothing could be written to Bevel95's log this time.".to_string(),
        }
    }
}

/// What became of Windows' own taskbar before the box showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taskbar {
    /// It was hidden, or may have been: it was given back first.
    GivenBack,
    /// Bevel95 had not touched it.
    Untouched,
}

impl Taskbar {
    fn said(self) -> &'static str {
        match self {
            Taskbar::GivenBack => "Windows' own taskbar was given back.",
            Taskbar::Untouched => "Windows' own taskbar was not changed.",
        }
    }
}

/// The title of the box.
pub fn title() -> String {
    format!("{} could not start", crate::about::NAME)
}

/// The box's text for a step that failed with Windows' error number `error` (`None`: Windows gave
/// none, as for a window that does not show).
pub fn message(step: Step, error: Option<u32>, log: &LogPlace, taskbar: Taskbar) -> String {
    let error = match error {
        Some(e) => format!("Windows' error number: {e}."),
        None => "Windows gave no error number.".to_string(),
    };
    format!(
        "{name} could not start.\n\n{what}\nStep: {step}. {error}\n\n{taskbar}\n\n{log}",
        name = crate::about::NAME,
        what = step.plain(),
        step = step.name(),
        taskbar = taskbar.said(),
        log = log.said()
    )
}

/// The box's text for a panic before the bar showed: only where it happened (the thread's name and
/// the place in Bevel95's source), never its message (`winkit::panic`'s rule).
pub fn panic_message(thread: &str, at: &str, log: &LogPlace, taskbar: Taskbar) -> String {
    format!(
        "{name} could not start.\n\nAn error in Bevel95's own program stopped it before its taskbar showed.\nStep: start \
         (thread \"{thread}\", at {at}).\n\n{taskbar}\n\n{log}",
        name = crate::about::NAME,
        taskbar = taskbar.said(),
        log = log.said()
    )
}

// ---- The log's first lines ----

/// One screen, as Windows reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    pub width: i32,
    pub height: i32,
    pub dpi: u32,
    pub main: bool,
}

/// What a helper needs to judge a report, in numbers and fixed words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Windows' version: major, minor, build (RtlGetVersion).
    pub windows: Option<(u32, u32, u32)>,
    /// Windows' revision of that build (the registry's UBR).
    pub revision: Option<u32>,
    /// The processor's own kind ("x64", "ARM64", "x86", or "machine <n>").
    pub processor: String,
    /// What this program was built for ("x64", "ARM64", "x86").
    pub program: &'static str,
    /// Whether this program runs emulated (`None`: Windows could not say).
    pub emulated: Option<bool>,
    pub screens: Vec<Screen>,
    /// "installed copy", "portable copy".
    pub copy: &'static str,
}

/// The processor kind of an IMAGE_FILE_MACHINE value.
pub fn machine_name(machine: u16) -> String {
    match machine {
        0x8664 => "x64".to_string(),
        0xAA64 => "ARM64".to_string(),
        0x014C => "x86".to_string(),
        0x01C4 => "ARM".to_string(),
        other => format!("machine {other:#06x}"),
    }
}

/// The facts as log lines (each starts "start facts:").
pub fn fact_lines(f: &Facts) -> Vec<String> {
    let windows = match (f.windows, f.revision) {
        (Some((major, minor, build)), Some(rev)) => format!("Windows {major}.{minor} build {build}.{rev}"),
        (Some((major, minor, build)), None) => format!("Windows {major}.{minor} build {build} (revision not known)"),
        (None, _) => "Windows' version not known".to_string(),
    };
    let emulated = match f.emulated {
        Some(true) => "runs emulated",
        Some(false) => "runs natively",
        None => "emulation not known",
    };
    let screens = if f.screens.is_empty() {
        "no screen found".to_string()
    } else {
        let list: Vec<String> = f
            .screens
            .iter()
            .map(|s| format!("{}x{} at {} DPI{}", s.width, s.height, s.dpi, if s.main { " (main)" } else { "" }))
            .collect();
        format!("{} screen{}: {}", f.screens.len(), if f.screens.len() == 1 { "" } else { "s" }, list.join(", "))
    };
    vec![
        format!("start facts: {windows}; processor {}, this program {} ({emulated})", f.processor, f.program),
        format!("start facts: {screens}; {}", f.copy),
    ]
}

/// How a start step went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Ok,
    Error(u32),
    /// Not done, without an error number of Windows' (the watchdog that did not start).
    NotDone,
}

/// The start's steps, each "ok" or its error number, in the order they ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    list: Vec<(&'static str, Outcome)>,
}

impl Steps {
    pub fn ok(&mut self, name: &'static str) {
        self.list.push((name, Outcome::Ok));
    }
    pub fn failed(&mut self, name: &'static str, error: u32) {
        self.list.push((name, Outcome::Error(error)));
    }
    pub fn not_done(&mut self, name: &'static str) {
        self.list.push((name, Outcome::NotDone));
    }
    /// `ok` or `failed` by `done`.
    pub fn record(&mut self, name: &'static str, done: bool, error: u32) {
        if done { self.ok(name) } else { self.failed(name, error) }
    }
    /// The log line: "start steps: place ok, window error 1407, ...".
    pub fn line(&self) -> String {
        let items: Vec<String> = self
            .list
            .iter()
            .map(|(name, e)| match e {
                Outcome::Ok => format!("{name} ok"),
                Outcome::Error(code) => format!("{name} error {code}"),
                Outcome::NotDone => format!("{name} NOT done"),
            })
            .collect();
        format!("start steps: {}", items.join(", "))
    }
}

// ---- A start that succeeds but shows nothing ----

/// A rectangle by its edges, as Windows gives one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Edges {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    fn overlap(&self, other: &Edges) -> bool {
        self.left.max(other.left) < self.right.min(other.right) && self.top.max(other.top) < self.bottom.min(other.bottom)
    }
    fn said(&self) -> String {
        format!("{},{} {}x{}", self.left, self.top, self.width(), self.height())
    }
}

/// What the bar's window looks like some seconds after the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sight {
    /// The bar is Bevel95's (not switched to Windows' taskbar).
    pub ours: bool,
    /// Windows says the window is visible (IsWindowVisible).
    pub visible: bool,
    pub window: Edges,
    /// The screen the bar belongs on, and its work area.
    pub screen: Edges,
    pub work: Edges,
    /// The bar stepped behind a fullscreen window.
    pub behind_fullscreen: bool,
}

/// The judgement of a `Sight`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// On the screen and visible.
    Shown,
    /// Switched to Windows' taskbar on purpose: nothing to judge.
    NotOurs,
    /// Behind a fullscreen window, as the bar does on purpose.
    BehindFullscreen,
    /// Windows says it is not visible.
    NotVisible,
    /// No width or no height.
    NoSize,
    /// Nowhere on its screen.
    OffScreen,
}

impl Seen {
    /// Whether the bar should try once to put itself right.
    pub fn wrong(self) -> bool {
        matches!(self, Seen::NotVisible | Seen::NoSize | Seen::OffScreen)
    }
    /// Whether the window truly cannot be shown (after the second try: the box and the end). Off
    /// its screen is only logged: a screen that changes meanwhile is not worth ending the bar for.
    pub fn cannot_show(self) -> bool {
        matches!(self, Seen::NotVisible | Seen::NoSize)
    }
    pub fn said(self) -> &'static str {
        match self {
            Seen::Shown => "shows",
            Seen::NotOurs => "is switched to Windows' taskbar",
            Seen::BehindFullscreen => "is behind a fullscreen window",
            Seen::NotVisible => "does NOT show: Windows says its window is not visible",
            Seen::NoSize => "does NOT show: its window has no size",
            Seen::OffScreen => "does NOT show: its window is off its screen",
        }
    }
}

pub fn judge(s: &Sight) -> Seen {
    if !s.ours {
        Seen::NotOurs
    } else if s.window.width() <= 0 || s.window.height() <= 0 {
        Seen::NoSize
    } else if !s.visible {
        Seen::NotVisible
    } else if s.screen.width() > 0 && !s.window.overlap(&s.screen) {
        Seen::OffScreen
    } else if s.behind_fullscreen {
        Seen::BehindFullscreen
    } else {
        Seen::Shown
    }
}

/// Windows' own taskbar windows as found by their class names: the main one and the others.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaskbarWindows {
    pub main: bool,
    pub secondary: usize,
}

/// The log line of a look at the bar (`when`: "10 s after the start", "after the second try").
pub fn sight_line(when: &str, s: &Sight, scale: &str, style: &str, taskbar: TaskbarWindows) -> String {
    let seen = judge(s);
    format!(
        "{when}: the bar {}; window {}, visible {}; screen {}, work area {}; scale {scale}; style {style}; behind a \
         fullscreen window {}; Windows' taskbar window (Shell_TrayWnd) {}, {} more (Shell_SecondaryTrayWnd)",
        seen.said(),
        s.window.said(),
        yes(s.visible),
        s.screen.said(),
        s.work.said(),
        yes(s.behind_fullscreen),
        if taskbar.main { "found" } else { "NOT found" },
        taskbar.secondary
    )
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_says_what_the_step_and_the_number_and_where_the_log_is() {
        let log = LogPlace::Installed(r"C:\Users\someone\AppData\Local\Bevel95\bevel95.log".to_string());
        let m = message(Step::Window, Some(1407), &log, Taskbar::GivenBack);
        assert!(m.starts_with("Bevel95 could not start."), "{m}");
        assert!(m.contains("make its taskbar window"));
        assert!(m.contains("Step: window. Windows' error number: 1407."));
        assert!(m.contains("Windows' own taskbar was given back."));
        assert!(m.ends_with(r"C:\Users\someone\AppData\Local\Bevel95\bevel95.log"));
        let p = message(Step::Place, Some(5), &LogPlace::Portable(r"D:\Bevel95\bevel95.log".to_string()), Taskbar::Untouched);
        assert!(p.contains("portable copy, beside bevel95.exe:\nD:\\Bevel95\\bevel95.log"), "{p}");
        assert!(p.contains("was not changed"));
        let s = message(Step::Showing, None, &LogPlace::NotKnown, Taskbar::GivenBack);
        assert!(s.contains("Nothing could be written") && s.contains("Step: showing. Windows gave no error number."), "{s}");
        let panic = panic_message("main", r"platform\win\src\bar.rs:700", &log, Taskbar::GivenBack);
        assert!(panic.contains("Step: start (thread \"main\", at platform\\win\\src\\bar.rs:700)."), "{panic}");
        assert_eq!(title(), "Bevel95 could not start");
    }

    #[test]
    fn the_first_lines_hold_numbers_and_fixed_words() {
        let f = Facts {
            windows: Some((10, 0, 26300)),
            revision: Some(9974),
            processor: machine_name(0xAA64),
            program: "x64",
            emulated: Some(true),
            screens: vec![Screen { width: 2560, height: 1600, dpi: 168, main: true }, Screen { width: 1920, height: 1080, dpi: 96, main: false }],
            copy: "portable copy",
        };
        let lines = fact_lines(&f);
        assert_eq!(lines[0], "start facts: Windows 10.0 build 26300.9974; processor ARM64, this program x64 (runs emulated)");
        assert_eq!(lines[1], "start facts: 2 screens: 2560x1600 at 168 DPI (main), 1920x1080 at 96 DPI; portable copy");
        let none = fact_lines(&Facts { processor: machine_name(7), program: "x64", copy: "installed copy", ..Facts::default() });
        assert!(none[0].contains("version not known") && none[0].contains("machine 0x0007") && none[0].contains("emulation not known"));
        assert!(none[1].contains("no screen found"));
        let mut steps = Steps::default();
        steps.ok("place");
        steps.record("hotkey Ctrl+Win+T", false, 1409);
        steps.not_done("watchdog");
        assert_eq!(steps.line(), "start steps: place ok, hotkey Ctrl+Win+T error 1409, watchdog NOT done");
    }

    #[test]
    fn a_bar_that_does_not_show_is_found() {
        let screen = Edges { left: 0, top: 0, right: 1920, bottom: 1080 };
        let work = Edges { bottom: 1052, ..screen };
        let bar = Edges { left: 0, top: 1052, right: 1920, bottom: 1080 };
        let shown = Sight { ours: true, visible: true, window: bar, screen, work, behind_fullscreen: false };
        assert_eq!(judge(&shown), Seen::Shown);
        assert_eq!(judge(&Sight { visible: false, ..shown }), Seen::NotVisible);
        assert_eq!(judge(&Sight { window: Edges { top: 1080, ..bar }, ..shown }), Seen::NoSize);
        let away = Edges { left: -32000, top: -32000, right: -30080, bottom: -31972 };
        assert_eq!(judge(&Sight { window: away, ..shown }), Seen::OffScreen);
        assert_eq!(judge(&Sight { behind_fullscreen: true, ..shown }), Seen::BehindFullscreen);
        assert_eq!(judge(&Sight { ours: false, visible: false, ..shown }), Seen::NotOurs);
        assert!(Seen::OffScreen.wrong() && !Seen::OffScreen.cannot_show());
        assert!(Seen::NoSize.cannot_show() && !Seen::Shown.wrong() && !Seen::BehindFullscreen.wrong());
        let line = sight_line("10 s after the start", &Sight { visible: false, ..shown }, "1", "classic", TaskbarWindows { main: true, secondary: 1 });
        assert_eq!(
            line,
            "10 s after the start: the bar does NOT show: Windows says its window is not visible; window 0,1052 1920x28, visible no; \
             screen 0,0 1920x1080, work area 0,0 1920x1052; scale 1; style classic; behind a fullscreen window no; Windows' \
             taskbar window (Shell_TrayWnd) found, 1 more (Shell_SecondaryTrayWnd)"
        );
    }
}
