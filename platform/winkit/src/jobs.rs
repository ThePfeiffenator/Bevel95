//! Bevel95's file jobs outlive their window (the safety review of 2026-11-18, A2): a copy, move,
//! rename, delete or Undo runs on a thread of its own (`file_ops::on_thread`), and a program that
//! ended while one ran cut it short (a half-written file, a folder half in each place, no Undo
//! step). Every such job is counted here from the moment it is asked for until its thread is done
//! (also when it panics). Windows' progress window of a copy and its questions belong to that
//! thread (they show while its copy runs) and are covered by it. Nothing else counts: a
//! Properties window or another dialog of Windows' closes with the program, as it did before
//! 2026-11-18 (the second safety review of 2026-11-18, B1: counting them kept a program's
//! process, and with it the bar's place, for as long as such a window was left open). A program
//! asked to end first lets its own windows go, then waits here (`wait_while_busy`, its messages
//! still handled) until no job runs any more, and only then ends.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{CreateEventW, OpenEventW, SYNCHRONIZATION_SYNCHRONIZE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MSG, MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, TranslateMessage,
};

static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// The mark "finishing file jobs" (`finishing_name`) this program holds while any of its file
/// operations runs (its handle as a number; 0: none), so that Setup never ends a program in the
/// middle of a copy (decisions.md, "Setup closes the open programs", 2026-12-03), and the number of
/// file operations running. Changed together, under the lock. Since the review of 2026-12-03
/// (finding 2) only a real file operation (copy, move, delete, rename, paste, a drop, a shortcut
/// made, the Recycle Bin emptied, Undo) puts it up: a job that only hands something to Windows or
/// waits on the person (Explore, Properties, Print, E-mail) is counted, but holds no mark.
static MARK: std::sync::Mutex<(usize, usize)> = std::sync::Mutex::new((0, 0));

/// One running job: counted while this lives (made before its thread starts, dropped when the
/// thread's work is done or unwinds). `files`: a file operation, which holds the mark.
pub(crate) struct Running {
    counter: &'static AtomicUsize,
    files: bool,
}

/// Why a file operation was not started: Setup is ending this program just now, after the
/// person's Yes (`ending_name`).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BeingEnded;

impl Running {
    /// A file operation of this program starts: counted, and the program's mark is up while any
    /// runs. Refused (`BeingEnded`) while Setup is ending this program: the mark is put up FIRST and
    /// Setup's word "being ended" asked after, while Setup puts up its word first and asks the mark
    /// after (`may_end`), so either Setup sees the mark and does not end the program, or the job
    /// sees the word and never starts (the review of 2026-12-03, finding 3).
    pub(crate) fn start_files() -> Result<Running, BeingEnded> {
        Running::start_files_as(std::process::id())
    }

    /// `start_files`, asking Setup's word for process `pid` (this program's own; another number
    /// only in the tests).
    fn start_files_as(pid: u32) -> Result<Running, BeingEnded> {
        let mut mark = MARK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if mark.1 == 0 && mark.0 == 0 {
            mark.0 = put_up_mark() as usize;
        }
        mark.1 += 1;
        if being_ended(pid) {
            mark.1 -= 1;
            take_down_if_last(&mut mark);
            return Err(BeingEnded);
        }
        RUNNING.fetch_add(1, Ordering::SeqCst);
        Ok(Running { counter: &RUNNING, files: true })
    }

    /// A job that is no file operation (Explore, Properties, Print, E-mail): counted, so the program
    /// does not end in the middle of it, but it puts up no mark.
    pub(crate) fn start_other() -> Running {
        RUNNING.fetch_add(1, Ordering::SeqCst);
        Running { counter: &RUNNING, files: false }
    }

    #[cfg(test)]
    fn on(counter: &'static AtomicUsize) -> Running {
        counter.fetch_add(1, Ordering::SeqCst);
        Running { counter, files: false }
    }
}

/// Takes the mark down when no file operation runs any more.
fn take_down_if_last(mark: &mut (usize, usize)) {
    if mark.1 == 0 && mark.0 != 0 {
        // SAFETY: the handle `put_up_mark` opened, closed once (the number is cleared with it).
        unsafe { CloseHandle(mark.0 as windows_sys::Win32::Foundation::HANDLE) };
        mark.0 = 0;
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.files {
            self.counter.fetch_sub(1, Ordering::SeqCst);
            return;
        }
        let mut mark = MARK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        self.counter.fetch_sub(1, Ordering::SeqCst);
        mark.1 -= 1;
        take_down_if_last(&mut mark);
    }
}

/// How many file operations (`Running::start_files`) run in this program now.
pub fn file_operations() -> usize {
    MARK.lock().unwrap_or_else(std::sync::PoisonError::into_inner).1
}

/// Opens this program's mark "finishing file jobs" (`finishing_name`) and returns its handle (null
/// when Windows refused, which is logged).
fn put_up_mark() -> windows_sys::Win32::Foundation::HANDLE {
    let name: Vec<u16> = finishing_name(std::process::id()).encode_utf16().chain([0]).collect();
    // SAFETY: a null-terminated name; the caller keeps the handle and closes it.
    let h = unsafe { CreateEventW(null(), 1, 1, name.as_ptr()) };
    if h.is_null() {
        crate::log::log_win32("CreateEventW(the mark of a program running a file job)");
    }
    h
}

/// How many file jobs run in this program now.
pub fn running() -> usize {
    RUNNING.load(Ordering::SeqCst)
}

/// Whether a file job runs in this program.
pub fn busy() -> bool {
    running() > 0
}

/// The name of the mark a program holds while a file job of its runs (since 2026-12-03, windows or
/// not: `Running`), and the bar from the moment it gave up its place until it ends
/// (`mark_finishing`): Setup and `tools\install.ps1` read it, so they say "still finishing a copy
/// or move" only when that is true (the second safety review of 2026-11-18, B1), and Setup never
/// ends such a program by force.
pub fn finishing_name(pid: u32) -> String {
    format!("Local\\Bevel95.FinishingFileJobs.{pid}")
}

/// Puts up this program's mark "finishing file jobs" (`finishing_name`); it stays until the
/// program ends.
pub fn mark_finishing() {
    let name: Vec<u16> = finishing_name(std::process::id()).encode_utf16().chain([0]).collect();
    // SAFETY: a null-terminated name; the handle is kept open on purpose until the process ends.
    if unsafe { CreateEventW(null(), 1, 1, name.as_ptr()) }.is_null() {
        crate::log::log_win32("CreateEventW(the mark of a program finishing its file jobs)");
    }
}

/// Whether process `pid` holds the mark "finishing file jobs". Only Windows' "not found" means it
/// does not: any other answer (access denied, for one: a program running elevated while the asker
/// does not) counts as the mark being up, so a program is never ended on a guess (the review of
/// 2026-12-03, finding 4).
pub fn is_finishing(pid: u32) -> bool {
    named_event_exists(&finishing_name(pid))
}

/// Whether the named event `name` exists: true unless Windows answers "not found".
fn named_event_exists(name: &str) -> bool {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, GetLastError};
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a null-terminated name; a handle opened is closed at once.
    unsafe {
        let mark = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr());
        if mark.is_null() {
            return GetLastError() != ERROR_FILE_NOT_FOUND;
        }
        CloseHandle(mark);
        true
    }
}

/// The name of Setup's word "this program is being ended now", put up for process `pid` just
/// before Setup asks its mark a last time and ends it (`may_end`).
fn ending_name(pid: u32) -> String {
    format!("Local\\Bevel95.BeingEnded.{pid}")
}

/// Whether Setup is ending process `pid` just now (any answer but "not found" counts as yes: a
/// file operation refused then is logged, and the program is about to end anyway).
fn being_ended(pid: u32) -> bool {
    named_event_exists(&ending_name(pid))
}

/// Setup's word that it is ending a program (`may_end`): held while this lives.
pub struct Ending(windows_sys::Win32::Foundation::HANDLE);

impl Drop for Ending {
    fn drop(&mut self) {
        // SAFETY: the handle `may_end` opened, closed once.
        unsafe { CloseHandle(self.0) };
    }
}

/// Before Setup ends process `pid` by force (after the person's Yes): puts up the word "being
/// ended" FIRST, then asks the program's mark. `Some`: no file operation runs and none can start
/// while the returned word is held (a job asked for from now on is refused: `Running::start_files`),
/// so the program may be ended now; drop the word after ending it. `None`: a file operation runs
/// (or Windows refused the word): the program must not be ended. This closes the gap between the
/// last look at the mark and the end (the review of 2026-12-03, finding 3).
pub fn may_end(pid: u32) -> Option<Ending> {
    let name: Vec<u16> = ending_name(pid).encode_utf16().chain([0]).collect();
    // SAFETY: a null-terminated name; the handle is kept in `Ending` and closed by it.
    let word = unsafe { CreateEventW(null(), 1, 1, name.as_ptr()) };
    if word.is_null() {
        crate::log::log_win32("CreateEventW(Setup's word that it ends a program)");
        return None;
    }
    let word = Ending(word);
    if is_finishing(pid) { None } else { Some(word) }
}

/// Handles this thread's messages while `busy`, so whatever windows it still has keep answering.
/// Returns true as soon as `stop` says so (a folder window was opened again meanwhile), false
/// once nothing is busy any more.
pub fn wait_while_busy(stop: impl Fn() -> bool) -> bool {
    let mut msg = MSG::default();
    loop {
        if stop() {
            return true;
        }
        if !busy() {
            return false;
        }
        // SAFETY: a plain wait and the standard handling of this thread's messages. A WM_QUIT
        // that comes meanwhile is let go: the program is already ending.
        unsafe {
            MsgWaitForMultipleObjects(0, null_mut(), 0, 200, QS_ALLINPUT);
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A job is counted from the moment it is asked for until its thread is done, also when it
    /// panics; the wait ends when the last one ends.
    #[test]
    fn jobs_are_counted_until_their_threads_are_done() {
        // A counter of the test's own (the other tests start jobs of their own meanwhile).
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let job = Running::on(&COUNT);
        assert_eq!(COUNT.load(Ordering::SeqCst), 1);
        let t = std::thread::spawn(move || {
            let _job = job;
            wait.recv().unwrap();
        });
        let panicking = Running::on(&COUNT);
        let p = std::thread::spawn(move || {
            let _job = panicking;
            panic!("a job that panics");
        });
        assert!(p.join().is_err());
        assert_eq!(COUNT.load(Ordering::SeqCst), 1, "a panicking job is no longer counted");
        go.send(()).unwrap();
        t.join().unwrap();
        assert_eq!(COUNT.load(Ordering::SeqCst), 0);
    }

    /// While a file operation runs, the program holds the mark "finishing file jobs" (Setup reads it
    /// and never ends such a program: decisions.md, "Setup closes the open programs"). A job that is
    /// no file operation is counted but puts up no mark of its own.
    #[test]
    fn a_running_job_puts_up_the_mark() {
        let me = std::process::id();
        let job = Running::start_files().unwrap();
        assert!(is_finishing(me), "the mark is up while a job runs");
        assert!(file_operations() >= 1);
        drop(job);
        let before = file_operations();
        let other = Running::start_other();
        assert!(running() >= 1, "counted");
        assert_eq!(file_operations(), before, "but no file operation (other tests may run theirs meanwhile)");
        drop(other);
        // (Other tests of this program run jobs, and `mark_finishing` holds it for good, so that it
        // is down again afterwards is not asked here.)
    }

    /// Setup's word "being ended" and the mark close the gap between Setup's last look and the end
    /// (the review of 2026-12-03, finding 3): while the word is up, no file operation starts; while a
    /// file operation runs, Setup gets no leave to end. Asked of a made-up process number (no such
    /// mark exists, so this test program's own jobs, run by other tests meanwhile, are never
    /// refused), standing for the program Setup ends.
    #[test]
    fn setup_and_a_starting_job_never_both_go_ahead() {
        let nobody = 0xFFFF_FFF0u32;
        assert!(!is_finishing(nobody), "not found: no job");
        let word = may_end(nobody).expect("no mark: leave to end");
        assert!(being_ended(nobody), "the word is up while held");
        assert_eq!(Running::start_files_as(nobody).err(), Some(BeingEnded), "no file operation starts while Setup ends it");
        drop(word);
        assert!(!being_ended(nobody), "and gone when dropped");
        let job = Running::start_files_as(nobody).expect("the word gone: it starts");
        drop(job);
        // A program holding the mark gets no leave to end.
        let marked = 0xFFFF_FFE0u32;
        let name: Vec<u16> = finishing_name(marked).encode_utf16().chain([0]).collect();
        // SAFETY: a null-terminated name; closed below.
        let mark = unsafe { CreateEventW(null(), 1, 1, name.as_ptr()) };
        assert!(!mark.is_null());
        assert!(may_end(marked).is_none(), "a file operation runs: no leave to end");
        // SAFETY: the handle opened above.
        unsafe { CloseHandle(mark) };
        assert!(may_end(marked).is_some());
    }

    /// The mark "finishing file jobs" is seen for the program that put it up, and only for it.
    #[test]
    fn the_finishing_mark_is_seen_by_process() {
        let me = std::process::id();
        // (Not "no mark before it is put up" for this process: a file job another test runs at the
        // same time in this process holds the same mark while it runs, so that check raced.)
        assert!(!is_finishing(me ^ 0x80), "no mark for a process that put none up");
        mark_finishing();
        assert!(is_finishing(me));
        assert!(!is_finishing(me ^ 0x40), "another process's number");
    }
}
