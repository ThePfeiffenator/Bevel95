//! Work done on a thread of its own whose answer comes back to the window's thread: a file
//! window of Windows' (Paint's Open and Save As), a file read or written, anything that may wait
//! on a slow drive or a shell extension. The window's thread never waits: it gets the answer by a
//! message to a message-only window of its own (made at the first use), and `then` runs there,
//! with nothing borrowed, like a click's action.
//!
//! An answer whose thread could not post it (the message queue full, the program ending) is
//! dropped with its `then`; the log says so.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HWND_MESSAGE, PostMessageW, RegisterClassW, WM_APP, WNDCLASSW,
};

use crate::log::{log, log_win32};

/// An answer is here: wParam its number, lParam a `Box<Box<dyn Any + Send>>`.
const WM_ANSWER: u32 = WM_APP + 0x97;
const CLASS: &str = "Bevel95OffThread";

type Then = Box<dyn FnOnce(Box<dyn Any + Send>)>;

thread_local! {
    static BACK: Cell<HWND> = const { Cell::new(null_mut()) };
    static WAITING: RefCell<HashMap<usize, Then>> = RefCell::new(HashMap::new());
    static NEXT: Cell<usize> = const { Cell::new(1) };
    static ON_FAILURE: Cell<Option<fn()>> = const { Cell::new(None) };
}

/// The answer of a work that panicked (its `then` cannot run: there is no answer).
struct Panicked;

/// What runs on this thread when a work started here panicked instead of answering (the review of
/// 2026-12-01, finding 7): Paint and Notepad give their window back and say so, so the picture or
/// text is never shut inside a window nothing can reach. Without one, nothing runs (the panic rule
/// closes the program's windows as before).
pub fn on_failure(f: fn()) {
    ON_FAILURE.with(|c| c.set(Some(f)));
}

/// This thread's message-only window for the answers.
fn back_window() -> Option<HWND> {
    let h = BACK.with(Cell::get);
    if !h.is_null() {
        return Some(h);
    }
    static REGISTERED: std::sync::Once = std::sync::Once::new();
    let name = crate::util::wide(CLASS);
    REGISTERED.call_once(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(back_proc),
            // SAFETY: our own module.
            hInstance: unsafe { GetModuleHandleW(null()) },
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        // SAFETY: a fully initialized class description (the name is copied by Windows).
        if unsafe { RegisterClassW(&class) } == 0 {
            log_win32("RegisterClassW(off-thread answers)");
        }
    });
    // SAFETY: a message-only window of the class just registered, on this thread.
    let h = unsafe {
        CreateWindowExW(0, name.as_ptr(), null(), 0, 0, 0, 0, 0, HWND_MESSAGE, null_mut(), GetModuleHandleW(null()), null())
    };
    if h.is_null() {
        log_win32("CreateWindowExW(off-thread answers)");
        return None;
    }
    BACK.with(|b| b.set(h));
    Some(h)
}

unsafe extern "system" fn back_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_ANSWER && lparam != 0 {
        // SAFETY: made by Box::into_raw in `run` and posted once.
        let answer = unsafe { Box::from_raw(lparam as *mut Box<dyn Any + Send>) };
        if let Some(then) = WAITING.with(|w| w.borrow_mut().remove(&wparam)) {
            if answer.is::<Panicked>() {
                drop(then);
                if let Some(f) = ON_FAILURE.with(Cell::get) {
                    f();
                }
            } else {
                then(*answer);
            }
        }
        return 0;
    }
    // SAFETY: the default for every other message.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Runs `work` on a thread named `name`; `then` gets its answer on this thread later. False (and
/// `then` dropped) when the thread could not start.
pub fn run<T: Send + 'static>(
    name: &str,
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(T) + 'static,
) -> bool {
    let Some(back) = back_window() else {
        log("off-thread: no window to hear the answer; nothing was started");
        return false;
    };
    let id = NEXT.with(|n| {
        let id = n.get();
        n.set(id.wrapping_add(1).max(1));
        id
    });
    let boxed: Then = Box::new(move |any| {
        if let Ok(t) = any.downcast::<T>() {
            then(*t);
        }
    });
    WAITING.with(|w| w.borrow_mut().insert(id, boxed));
    let back = back as usize; // a window's id travels to the thread as a number
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        // A panic is caught (after the hook logged it) and answered as `Panicked`.
        let answer: Box<dyn Any + Send> = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
            Ok(t) => Box::new(t),
            Err(_) => Box::new(Panicked),
        };
        let raw = Box::into_raw(Box::new(answer));
        // SAFETY: posting to this program's own window; the box is taken back if not posted.
        if unsafe { PostMessageW(back as HWND, WM_ANSWER, id, raw as LPARAM) } == 0 {
            log_win32("off-thread: the answer could not be posted");
            drop(unsafe { Box::from_raw(raw) });
        }
    });
    if let Err(e) = spawned {
        log(&format!("off-thread: could not start a thread: {e}"));
        WAITING.with(|w| w.borrow_mut().remove(&id));
        return false;
    }
    true
}

/// Whether an answer is still awaited on this thread.
pub fn waiting() -> bool {
    WAITING.with(|w| !w.borrow().is_empty())
}

/// A program's window takes no input while a file window, a reading or a saving runs for it
/// (`busy`), and takes it again after. Disabling a window that has the keyboard takes the
/// keyboard away (Windows gives it to nobody), and enabling it again does not give it back: so
/// the window is brought forward and given the keyboard, else no key reaches it until it is
/// activated again (found live in Notepad, the same in Paint: decisions.md, "Notepad", the shared hold).
pub fn hold_window(hwnd: HWND, busy: bool) {
    hold(hwnd, busy, true);
}

/// `hold_window`; `forward` false only in the test (which must never take the person's window
/// out of the front).
fn hold(hwnd: HWND, busy: bool, forward: bool) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
    use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    // SAFETY: the caller's own window; each call only fails harmlessly on a gone window.
    unsafe {
        EnableWindow(hwnd, i32::from(!busy));
        if !busy {
            if forward {
                SetForegroundWindow(hwnd);
            }
            SetFocus(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage};

    /// The answer comes back on the asking thread, to the right `then`, each once.
    #[test]
    fn answers_come_back_to_the_asking_thread() {
        let me = std::thread::current().id();
        let got = std::rc::Rc::new(RefCell::new(Vec::new()));
        for n in 0..3 {
            let got = got.clone();
            assert!(run("test", move || n * 10, move |v: i32| {
                assert_eq!(std::thread::current().id(), me);
                got.borrow_mut().push(v);
            }));
        }
        let mut msg = MSG::default();
        while waiting() {
            // SAFETY: this thread's own message loop.
            unsafe {
                GetMessageW(&mut msg, null_mut(), 0, 0);
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let mut v = got.borrow().clone();
        v.sort();
        assert_eq!(v, vec![0, 10, 20]);
    }

    /// A work that panics answers through `on_failure`; its `then` never runs.
    #[test]
    fn a_panicking_work_calls_the_failure_handler() {
        thread_local! { static FAILED: Cell<u32> = const { Cell::new(0) }; }
        on_failure(|| FAILED.with(|f| f.set(f.get() + 1)));
        let ran = std::rc::Rc::new(Cell::new(false));
        let r = ran.clone();
        assert!(run("test panic", || -> i32 { panic!("a test's own panic") }, move |_| r.set(true)));
        let mut msg = MSG::default();
        while waiting() {
            // SAFETY: this thread's own message loop.
            unsafe {
                GetMessageW(&mut msg, null_mut(), 0, 0);
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        assert!(!ran.get());
        assert_eq!(FAILED.with(Cell::get), 1);
    }

    /// A window held while a file is read has the keyboard again afterwards.
    #[test]
    fn a_held_window_gets_the_keyboard_back() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
        use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyWindow, WS_OVERLAPPEDWINDOW};
        let class = crate::util::wide("STATIC");
        // SAFETY: a plain window of this thread, destroyed at the end.
        let h = unsafe {
            CreateWindowExW(0, class.as_ptr(), null(), WS_OVERLAPPEDWINDOW, 0, 0, 10, 10, null_mut(), null_mut(), GetModuleHandleW(null()), null())
        };
        assert!(!h.is_null());
        // SAFETY: this thread's own window.
        unsafe { SetFocus(h) };
        assert_eq!(unsafe { GetFocus() }, h, "the window has the keyboard to begin with");
        hold(h, true, false);
        assert!(unsafe { GetFocus() }.is_null(), "disabling took the keyboard away");
        hold(h, false, false);
        assert_eq!(unsafe { GetFocus() }, h, "the window has the keyboard again");
        // SAFETY: the window made above.
        unsafe { DestroyWindow(h) };
    }
}
