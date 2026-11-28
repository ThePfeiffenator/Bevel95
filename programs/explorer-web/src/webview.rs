//! The page's web engine: Windows' own WebView2 (the Edge engine every Windows 11 has), reached
//! through its COM interfaces written out here by hand (windows-sys has no wrappers for them), the
//! way `bevel_winkit::dragdrop` writes out drag and drop.
//!
//! No loader library is shipped: Microsoft's WebView2Loader.dll only finds the installed runtime
//! and calls its client library. Here the runtime's folder is read from its documented registry
//! key (`...\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}`: `location` and `pv`, read
//! only), its client library `EBWebView\<arch>\EmbeddedBrowserWebView.dll` is loaded at run time,
//! and the function it exports for that, `CreateWebViewEnvironmentWithOptionsInternal`, makes the
//! environment. Every interface's methods are in the order of Microsoft's WebView2.idl (checked
//! against the interop metadata of Microsoft.Web.WebView2.Core.dll 1.0.2903.40 on this PC).
//!
//! Everything here runs on the window's thread (an apartment-threaded COM thread): the engine calls
//! the handlers back from that thread's message loop. A handler only notes what happened (`Event`)
//! for the window's timer to take up: nothing of Bevel95's windows is touched from inside a call
//! of the engine.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::rc::Rc;

use bevel_winkit::com::{method, release};
use bevel_winkit::util::wide;
use windows_sys::Win32::Foundation::{HMODULE, HWND, RECT};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::core::{GUID, HRESULT};

const S_OK: HRESULT = 0;
const E_NOINTERFACE: HRESULT = 0x8000_4002_u32 as i32;

/// The runtime's registry key (per machine, then per user), as Microsoft documents it for finding
/// an installed WebView2 runtime.
const CLIENT_KEY: &str = "SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
const CLIENT_KEY_USER: &str = "Software\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID { data1, data2, data3, data4 }
}

const IID_IUNKNOWN: GUID = guid(0x0000_0000, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_ENV_COMPLETED: GUID = guid(0x4E8A_3389, 0xC9D8, 0x4BD2, [0xB6, 0xB5, 0x12, 0x4F, 0xEE, 0x6C, 0xC1, 0x4D]);
const IID_CONTROLLER_COMPLETED: GUID = guid(0x6C48_19F3, 0xC9B7, 0x4260, [0x81, 0x27, 0xC9, 0xF5, 0xBD, 0xE7, 0xF6, 0x8C]);
const IID_NAVIGATION_STARTING: GUID = guid(0x9ADB_E429, 0xF36D, 0x432B, [0x9D, 0xDC, 0xF8, 0x88, 0x1F, 0xBD, 0x76, 0xE3]);
const IID_CONTENT_LOADING: GUID = guid(0x3644_71E7, 0xF2BE, 0x4910, [0xBD, 0xBA, 0xD7, 0x20, 0x77, 0xD5, 0x1C, 0x4B]);
const IID_SOURCE_CHANGED: GUID = guid(0x3C06_7F9F, 0x5388, 0x4772, [0x8B, 0x48, 0x79, 0xF7, 0xEF, 0x1A, 0xB3, 0x7C]);
const IID_HISTORY_CHANGED: GUID = guid(0xC79A_420C, 0xEFD9, 0x4058, [0x92, 0x95, 0x3E, 0x8B, 0x4B, 0xCA, 0xB6, 0x45]);
const IID_NAVIGATION_COMPLETED: GUID = guid(0xD33A_35BF, 0x1C49, 0x4F98, [0x93, 0xAB, 0x00, 0x6E, 0x05, 0x33, 0xFE, 0x1C]);
const IID_NEW_WINDOW_REQUESTED: GUID = guid(0xD4C1_85FE, 0xC81C, 0x4989, [0x97, 0xAD, 0x2D, 0x3F, 0xA7, 0xAB, 0x56, 0x51]);
const IID_TITLE_CHANGED: GUID = guid(0xF5F2_B923, 0x953E, 0x4042, [0x9F, 0x95, 0xF3, 0xA1, 0x18, 0xE1, 0xAF, 0xD4]);
const IID_STATUS_TEXT_CHANGED: GUID = guid(0xA5E3_B0D0, 0x10DF, 0x4156, [0xBF, 0xAD, 0x3B, 0x43, 0x86, 0x7A, 0xCA, 0xC6]);
const IID_WINDOW_CLOSE_REQUESTED: GUID = guid(0x5C19_E9E0, 0x092F, 0x486B, [0xAF, 0xFA, 0xCA, 0x82, 0x31, 0x91, 0x30, 0x39]);
/// ICoreWebView2_12 (the status bar's text, for the link under the pointer).
const IID_WEBVIEW_12: GUID = guid(0x35D6_9927, 0xBCFA, 0x4566, [0x93, 0x49, 0x6B, 0x3E, 0x0D, 0x15, 0x4C, 0xAC]);
/// ICoreWebView2_11 (the request for a right-click menu).
const IID_WEBVIEW_11: GUID = guid(0x0BE7_8E56, 0xC193, 0x4051, [0xB9, 0x43, 0x23, 0xB4, 0x60, 0xC0, 0x8B, 0xDB]);
const IID_CONTEXT_MENU_REQUESTED: GUID = guid(0x04D3_FE1D, 0xAB87, 0x42FB, [0xA8, 0x98, 0xDA, 0x24, 0x1D, 0x35, 0xB6, 0x3C]);
const IID_WEB_MESSAGE_RECEIVED: GUID = guid(0x5721_3F19, 0x00E6, 0x49FA, [0x8E, 0x07, 0x89, 0x8E, 0xA0, 0x1E, 0xCB, 0xD2]);
const IID_EXECUTE_SCRIPT_COMPLETED: GUID = guid(0x4951_1172, 0xCC67, 0x4BCA, [0x99, 0x23, 0x13, 0x71, 0x12, 0xF4, 0xC4, 0xCC]);
const IID_ADD_SCRIPT_COMPLETED: GUID = guid(0xB993_69F3, 0x9B11, 0x47B5, [0xBC, 0x6F, 0x8E, 0x78, 0x95, 0xFC, 0xEA, 0x17]);

// The method slots (IUnknown's three come first).
mod slot {
    pub const QUERY_INTERFACE: usize = 0;
    // ICoreWebView2Environment
    pub const ENV_CREATE_CONTROLLER: usize = 3;
    // ICoreWebView2Controller
    pub const CTL_PUT_IS_VISIBLE: usize = 4;
    pub const CTL_PUT_BOUNDS: usize = 6;
    pub const CTL_MOVE_FOCUS: usize = 12;
    pub const CTL_NOTIFY_POSITION: usize = 23;
    pub const CTL_CLOSE: usize = 24;
    pub const CTL_GET_WEBVIEW: usize = 25;
    // ICoreWebView2
    pub const WV_GET_SETTINGS: usize = 3;
    pub const WV_GET_SOURCE: usize = 4;
    pub const WV_NAVIGATE: usize = 5;
    pub const WV_NAVIGATE_TO_STRING: usize = 6;
    pub const WV_ADD_NAVIGATION_STARTING: usize = 7;
    pub const WV_ADD_CONTENT_LOADING: usize = 9;
    pub const WV_ADD_SOURCE_CHANGED: usize = 11;
    pub const WV_ADD_HISTORY_CHANGED: usize = 13;
    pub const WV_ADD_NAVIGATION_COMPLETED: usize = 15;
    pub const WV_ADD_SCRIPT: usize = 27;
    pub const WV_REMOVE_SCRIPT: usize = 28;
    pub const WV_EXECUTE_SCRIPT: usize = 29;
    pub const WV_RELOAD: usize = 31;
    pub const WV_ADD_WEB_MESSAGE: usize = 34;
    pub const WV_GET_CAN_GO_BACK: usize = 38;
    pub const WV_GET_CAN_GO_FORWARD: usize = 39;
    pub const WV_GO_BACK: usize = 40;
    pub const WV_GO_FORWARD: usize = 41;
    pub const WV_STOP: usize = 43;
    pub const WV_ADD_NEW_WINDOW_REQUESTED: usize = 44;
    pub const WV_ADD_TITLE_CHANGED: usize = 46;
    pub const WV_GET_TITLE: usize = 48;
    pub const WV_ADD_WINDOW_CLOSE_REQUESTED: usize = 59;
    // ICoreWebView2_11: after ICoreWebView2's 58 methods and _2.._10's 38.
    pub const WV11_ADD_CONTEXT_MENU: usize = 100;
    // ICoreWebView2ContextMenuRequestedEventArgs
    pub const CM_ARGS_GET_ITEMS: usize = 3;
    pub const CM_ARGS_GET_TARGET: usize = 4;
    pub const CM_ARGS_GET_LOCATION: usize = 5;
    pub const CM_ARGS_PUT_SELECTED: usize = 6;
    pub const CM_ARGS_PUT_HANDLED: usize = 8;
    pub const CM_ARGS_GET_DEFERRAL: usize = 10;
    // ICoreWebView2ContextMenuTarget
    pub const CM_TARGET_KIND: usize = 3;
    pub const CM_TARGET_EDITABLE: usize = 4;
    pub const CM_TARGET_HAS_LINK: usize = 8;
    pub const CM_TARGET_LINK: usize = 9;
    pub const CM_TARGET_HAS_SELECTION: usize = 14;
    // ICoreWebView2ContextMenuItemCollection, ICoreWebView2ContextMenuItem, ICoreWebView2Deferral
    pub const CM_ITEMS_COUNT: usize = 3;
    pub const CM_ITEMS_AT: usize = 4;
    pub const CM_ITEM_NAME: usize = 3;
    pub const CM_ITEM_COMMAND: usize = 5;
    pub const CM_ITEM_ENABLED: usize = 10;
    pub const DEFERRAL_COMPLETE: usize = 3;
    // ICoreWebView2WebMessageReceivedEventArgs
    pub const MSG_ARGS_TRY_STRING: usize = 5;
    // ICoreWebView2_12: after ICoreWebView2's 58 methods and _2.._11's 41.
    pub const WV12_ADD_STATUS_TEXT_CHANGED: usize = 102;
    pub const WV12_GET_STATUS_TEXT: usize = 104;
    // ICoreWebView2Settings
    pub const SET_PUT_STATUS_BAR: usize = 10;
    // ICoreWebView2NavigationStartingEventArgs
    pub const NAV_ARGS_GET_URI: usize = 3;
    // ICoreWebView2NewWindowRequestedEventArgs
    pub const NEW_ARGS_GET_URI: usize = 3;
    pub const NEW_ARGS_PUT_HANDLED: usize = 6;
    pub const NEW_ARGS_GET_USER_INITIATED: usize = 8;
}

type Unknown = *mut c_void;
type CreateEnvironment = unsafe extern "system" fn(u32, i32, *const u16, Unknown, Unknown) -> HRESULT;

// ---- a handler the engine calls back: one shape for all of them ----

type Invoke = Box<dyn FnMut(usize, Unknown) -> HRESULT>;

#[repr(C)]
struct HandlerVtbl {
    query_interface: unsafe extern "system" fn(*mut Handler, *const GUID, *mut Unknown) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut Handler) -> u32,
    release: unsafe extern "system" fn(*mut Handler) -> u32,
    /// Invoke(first, second): a completed handler's (HRESULT, result) or an event's (sender, args).
    invoke: unsafe extern "system" fn(*mut Handler, usize, Unknown) -> HRESULT,
}

#[repr(C)]
struct Handler {
    vtbl: *const HandlerVtbl,
    refs: Cell<u32>,
    iid: GUID,
    invoke: RefCell<Invoke>,
}

static HANDLER_VTBL: HandlerVtbl = HandlerVtbl { query_interface: handler_qi, add_ref: handler_add_ref, release: handler_release, invoke: handler_invoke };

fn same(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

unsafe extern "system" fn handler_qi(this: *mut Handler, iid: *const GUID, out: *mut Unknown) -> HRESULT {
    // SAFETY: the engine passes our own object, a valid IID and an out-pointer.
    unsafe {
        if same(&*iid, &IID_IUNKNOWN) || same(&*iid, &(*this).iid) {
            handler_add_ref(this);
            *out = this.cast();
            S_OK
        } else {
            *out = null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn handler_add_ref(this: *mut Handler) -> u32 {
    // SAFETY: our own live object (single-threaded apartment: `Cell` is enough).
    unsafe {
        let n = (*this).refs.get() + 1;
        (*this).refs.set(n);
        n
    }
}

unsafe extern "system" fn handler_release(this: *mut Handler) -> u32 {
    // SAFETY: our own live object; freed when its last reference goes (made by `Box::into_raw`).
    unsafe {
        let n = (*this).refs.get() - 1;
        (*this).refs.set(n);
        if n == 0 {
            drop(Box::from_raw(this));
        }
        n
    }
}

unsafe extern "system" fn handler_invoke(this: *mut Handler, first: usize, second: Unknown) -> HRESULT {
    // SAFETY: our own live object; held for the call. A handler called again from inside itself
    // (the engine never does) is refused rather than borrowed twice.
    unsafe {
        handler_add_ref(this);
        let answer = match (*this).invoke.try_borrow_mut() {
            Ok(mut f) => f(first, second),
            Err(_) => S_OK,
        };
        handler_release(this);
        answer
    }
}

/// A new handler for `iid` (one reference: the caller's, given up with `release` once the engine
/// holds its own).
fn handler(iid: GUID, f: impl FnMut(usize, Unknown) -> HRESULT + 'static) -> Unknown {
    let h = Box::new(Handler { vtbl: &HANDLER_VTBL, refs: Cell::new(1), iid, invoke: RefCell::new(Box::new(f)) });
    Box::into_raw(h).cast()
}

// ---- small helpers ----

/// A string the engine hands over (allocated with CoTaskMemAlloc), read and freed.
///
/// # Safety
/// `p` is null or a NUL-terminated wide string from the COM allocator.
unsafe fn take_string(p: *mut u16) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: as the caller promises.
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
        CoTaskMemFree(p as *const c_void);
        s
    }
}

/// A string property: method `slot` of `object`, `get_X(LPWSTR*)`.
fn get_string(object: Unknown, slot: usize) -> Option<String> {
    if object.is_null() {
        return None;
    }
    let mut p: *mut u16 = null_mut();
    // SAFETY: a live interface whose method `slot` is a string getter.
    let hr = unsafe { method::<unsafe extern "system" fn(Unknown, *mut *mut u16) -> HRESULT>(object, slot)(object, &mut p) };
    // SAFETY: what the getter returned.
    let s = unsafe { take_string(p) };
    (hr >= 0).then_some(s)
}

fn get_bool(object: Unknown, slot: usize) -> bool {
    if object.is_null() {
        return false;
    }
    let mut b = 0i32;
    // SAFETY: a live interface whose method `slot` is a BOOL getter.
    let hr = unsafe { method::<unsafe extern "system" fn(Unknown, *mut i32) -> HRESULT>(object, slot)(object, &mut b) };
    hr >= 0 && b != 0
}

fn call0(object: Unknown, slot: usize) -> HRESULT {
    if object.is_null() {
        return E_NOINTERFACE;
    }
    // SAFETY: a live interface whose method `slot` takes no argument.
    unsafe { method::<unsafe extern "system" fn(Unknown) -> HRESULT>(object, slot)(object) }
}

fn add_ref(object: Unknown) {
    // SAFETY: a live interface; IUnknown's AddRef is its second method.
    unsafe { method::<unsafe extern "system" fn(Unknown) -> u32>(object, 1)(object) };
}

/// Registers `handler` for an event (`add_X(handler, token*)`) and gives up our reference to it.
fn subscribe(object: Unknown, slot: usize, iid: GUID, f: impl FnMut(usize, Unknown) -> HRESULT + 'static) -> bool {
    let h = handler(iid, f);
    let mut token = 0i64;
    // SAFETY: a live interface whose method `slot` is an event's add method; the engine takes its
    // own reference to the handler.
    let hr = unsafe { method::<unsafe extern "system" fn(Unknown, Unknown, *mut i64) -> HRESULT>(object, slot)(object, h, &mut token) };
    // SAFETY: our reference, given up.
    unsafe { release(h) };
    hr >= 0
}

// ---- finding and starting the engine ----

fn reg_string(root: HKEY, key: &str, name: &str) -> Option<String> {
    let (key, name) = (wide(key), wide(name));
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: a plain read of a string value into a buffer whose size is given in bytes.
    let r = unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    if r != 0 {
        return None;
    }
    let n = (size as usize / 2).saturating_sub(1).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').to_string())
}

/// The runtime's client library: `<location>\<pv>\EBWebView\<arch>\EmbeddedBrowserWebView.dll`.
pub fn client_library() -> Result<PathBuf, String> {
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else if cfg!(target_arch = "x86") { "x86" } else { "x64" };
    for (root, key) in [(HKEY_LOCAL_MACHINE, CLIENT_KEY), (HKEY_CURRENT_USER, CLIENT_KEY_USER)] {
        let (Some(location), Some(version)) = (reg_string(root, key, "location"), reg_string(root, key, "pv")) else { continue };
        if version.is_empty() || version.starts_with("0.0.0") {
            continue;
        }
        let dll = Path::new(&location).join(&version).join("EBWebView").join(arch).join("EmbeddedBrowserWebView.dll");
        if dll.is_file() {
            return Ok(dll);
        }
    }
    Err("Windows' WebView2 runtime was not found".into())
}

/// What a finished environment request left.
pub enum EnvResult {
    Ready(Unknown),
    Failed(String),
}

/// Loads the runtime's client library and asks it for an environment whose data (cookies, cache)
/// goes to `data_folder`; `done` hears the result from the message loop.
pub fn create_environment(data_folder: &Path, done: impl FnOnce(EnvResult) + 'static) -> Result<(), String> {
    let dll = client_library()?;
    let path = wide(&dll.to_string_lossy());
    // SAFETY: a full path; its own folder is searched for what it needs (LOAD_WITH_ALTERED_SEARCH_PATH).
    let module: HMODULE = unsafe { LoadLibraryExW(path.as_ptr(), null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
    if module.is_null() {
        return Err("the WebView2 runtime's client library could not be loaded".into());
    }
    // SAFETY: a loaded module and a NUL-terminated ASCII name.
    let proc = unsafe { GetProcAddress(module, c"CreateWebViewEnvironmentWithOptionsInternal".as_ptr().cast()) };
    let Some(proc) = proc else { return Err("the WebView2 runtime has no function to start it".into()) };
    // SAFETY: the export's signature as Microsoft's loader calls it: (check for a running
    // instance, the runtime's kind (1: the installed runtime), the data folder, options (none),
    // the completed handler).
    let create: CreateEnvironment = unsafe { std::mem::transmute(proc) };
    let done = RefCell::new(Some(done));
    let h = handler(IID_ENV_COMPLETED, move |first, env| {
        let hr = first as u32 as i32;
        if let Some(done) = done.borrow_mut().take() {
            if hr >= 0 && !env.is_null() {
                add_ref(env);
                done(EnvResult::Ready(env));
            } else {
                done(EnvResult::Failed(format!("the WebView2 environment could not be made (0x{:08X})", hr as u32)));
            }
        }
        S_OK
    });
    let folder = wide(&data_folder.to_string_lossy());
    // SAFETY: the function found above, a NUL-terminated folder, our handler (the engine takes
    // its own reference).
    let hr = unsafe { create(1, 1, folder.as_ptr(), null_mut(), h) };
    // SAFETY: our reference, given up.
    unsafe { release(h) };
    if hr < 0 {
        return Err(format!("the WebView2 runtime refused to start (0x{:08X})", hr as u32));
    }
    Ok(())
}

// ---- one window's page ----

/// A right-click the engine asked a menu for, held open (its deferral) until the program's own menu
/// has been shown and an entry chosen: then the engine carries out the chosen command of its own
/// (`choose`), or none. Given back to the engine when dropped.
pub struct MenuRequest {
    args: Unknown,
    deferral: Unknown,
    /// What was clicked: a picture, a text box, a link (its address), selected text.
    pub picture: bool,
    pub editable: bool,
    pub link: Option<String>,
    pub selection: bool,
    /// The engine's own commands for this click: (name, command id), the usable ones only.
    pub commands: Vec<(String, i32)>,
    /// Where it was asked, in the page view's pixels.
    pub at: (i32, i32),
}

impl std::fmt::Debug for MenuRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MenuRequest")
    }
}

impl MenuRequest {
    /// The engine carries out its command `id` once the request is given back.
    pub fn choose(&self, id: i32) {
        if !self.args.is_null() {
            // SAFETY: live event arguments held by us.
            unsafe { method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(self.args, slot::CM_ARGS_PUT_SELECTED)(self.args, id) };
        }
    }

    /// The command id of the engine's command `name`, if it offered it.
    pub fn command(&self, name: &str) -> Option<i32> {
        self.commands.iter().find(|(n, _)| n == name).map(|&(_, id)| id)
    }
}

impl Drop for MenuRequest {
    fn drop(&mut self) {
        if !self.deferral.is_null() {
            call0(self.deferral, slot::DEFERRAL_COMPLETE);
            // SAFETY: the reference GetDeferral gave us.
            unsafe { release(self.deferral) };
        }
        if !self.args.is_null() {
            // SAFETY: the reference we took.
            unsafe { release(self.args) };
        }
    }
}

/// What the engine said happened, for the window's timer to take up.
#[derive(Debug)]
pub enum Event {
    /// The page view is there (the window then shows its first page).
    Ready,
    Failed(String),
    Starting(String),
    ContentLoading,
    SourceChanged,
    HistoryChanged,
    TitleChanged,
    Completed,
    StatusText,
    /// A link asked to open in a new window (only when the person clicked it).
    NewWindow(String),
    /// The page asked to close its window (window.close()).
    CloseRequested,
    /// The page's scroll report (`bevel_core::web::scroll::PageScroll::parse` reads it).
    Scroll(String),
    /// A right-click: the program's own menu is shown for it.
    ContextMenu(MenuRequest),
}

/// One window's page view.
pub struct Page {
    controller: Unknown,
    webview: Unknown,
    webview12: Unknown,
    webview11: Unknown,
    /// The id of the script added to every document (`add_script`), for taking it away again.
    script_id: Option<String>,
    pub events: Vec<Event>,
    /// The pane's place in the window (client pixels), kept for when the view arrives.
    pub bounds: RECT,
    pub visible: bool,
}

pub type Shared = Rc<RefCell<Page>>;

impl Page {
    /// A window's page view to come (shown once it is there).
    pub fn new() -> Shared {
        Rc::new(RefCell::new(Page {
            controller: null_mut(),
            webview: null_mut(),
            webview12: null_mut(),
            webview11: null_mut(),
            script_id: None,
            events: Vec::new(),
            bounds: RECT::default(),
            visible: true,
        }))
    }
}

/// Asks the environment for a page view in `parent`; it arrives as `Event::Ready`.
pub fn create_page(env: Unknown, parent: HWND, page: &Shared) {
    let weak = Rc::downgrade(page);
    let h = handler(IID_CONTROLLER_COMPLETED, move |first, controller| {
        let hr = first as u32 as i32;
        let Some(page) = weak.upgrade() else { return S_OK };
        if hr < 0 || controller.is_null() {
            page.borrow_mut().events.push(Event::Failed(format!("the page view could not be made (0x{:08X})", hr as u32)));
            return S_OK;
        }
        add_ref(controller);
        let mut webview: Unknown = null_mut();
        // SAFETY: a live controller; get_CoreWebView2 hands us a reference.
        unsafe { method::<unsafe extern "system" fn(Unknown, *mut Unknown) -> HRESULT>(controller, slot::CTL_GET_WEBVIEW)(controller, &mut webview) };
        let (mut webview12, mut webview11): (Unknown, Unknown) = (null_mut(), null_mut());
        if !webview.is_null() {
            // SAFETY: QueryInterface on a live interface; an older runtime answers with an error
            // (then the status text, or the engine's own right-click menu, stays as it is).
            unsafe {
                let qi = method::<unsafe extern "system" fn(Unknown, *const GUID, *mut Unknown) -> HRESULT>(webview, slot::QUERY_INTERFACE);
                qi(webview, &IID_WEBVIEW_12, &mut webview12);
                qi(webview, &IID_WEBVIEW_11, &mut webview11);
            };
        }
        let (bounds, visible) = {
            let mut p = page.borrow_mut();
            p.controller = controller;
            p.webview = webview;
            p.webview12 = webview12;
            p.webview11 = webview11;
            (p.bounds, p.visible)
        };
        set_bounds(controller, bounds);
        set_visible(controller, visible);
        subscribe_all(&page, webview, webview12);
        subscribe_page_talk(&page, webview, webview11);
        page.borrow_mut().events.push(Event::Ready);
        S_OK
    });
    // SAFETY: a live environment, our window, our handler (the engine takes its own reference).
    let hr = unsafe { method::<unsafe extern "system" fn(Unknown, HWND, Unknown) -> HRESULT>(env, slot::ENV_CREATE_CONTROLLER)(env, parent, h) };
    // SAFETY: our reference, given up.
    unsafe { release(h) };
    if hr < 0 {
        page.borrow_mut().events.push(Event::Failed(format!("the page view was refused (0x{:08X})", hr as u32)));
    }
}

/// The engine's own status line (the link's address in a corner of the page) is switched off: the
/// window's status bar shows it, as Internet Explorer did.
fn subscribe_all(page: &Shared, webview: Unknown, webview12: Unknown) {
    if webview.is_null() {
        return;
    }
    let mut settings: Unknown = null_mut();
    // SAFETY: a live webview; get_Settings hands us a reference, released after use.
    unsafe {
        method::<unsafe extern "system" fn(Unknown, *mut Unknown) -> HRESULT>(webview, slot::WV_GET_SETTINGS)(webview, &mut settings);
        if !settings.is_null() && !webview12.is_null() {
            method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(settings, slot::SET_PUT_STATUS_BAR)(settings, 0);
        }
        if !settings.is_null() {
            release(settings);
        }
    }
    let note = |event: fn(Unknown) -> Event| {
        let weak = Rc::downgrade(page);
        move |_sender: usize, args: Unknown| {
            if let Some(p) = weak.upgrade()
                && let Ok(mut p) = p.try_borrow_mut()
            {
                p.events.push(event(args));
            }
            S_OK
        }
    };
    subscribe(webview, slot::WV_ADD_NAVIGATION_STARTING, IID_NAVIGATION_STARTING, note(|args| Event::Starting(get_string(args, slot::NAV_ARGS_GET_URI).unwrap_or_default())));
    subscribe(webview, slot::WV_ADD_CONTENT_LOADING, IID_CONTENT_LOADING, note(|_| Event::ContentLoading));
    subscribe(webview, slot::WV_ADD_SOURCE_CHANGED, IID_SOURCE_CHANGED, note(|_| Event::SourceChanged));
    subscribe(webview, slot::WV_ADD_HISTORY_CHANGED, IID_HISTORY_CHANGED, note(|_| Event::HistoryChanged));
    subscribe(webview, slot::WV_ADD_NAVIGATION_COMPLETED, IID_NAVIGATION_COMPLETED, note(|_| Event::Completed));
    subscribe(webview, slot::WV_ADD_TITLE_CHANGED, IID_TITLE_CHANGED, note(|_| Event::TitleChanged));
    subscribe(webview, slot::WV_ADD_WINDOW_CLOSE_REQUESTED, IID_WINDOW_CLOSE_REQUESTED, note(|_| Event::CloseRequested));
    // A link "in a new window": a window of Bevel95's own when the person clicked it; a window a
    // page opens by itself is left to the engine's own handling.
    let weak = Rc::downgrade(page);
    subscribe(webview, slot::WV_ADD_NEW_WINDOW_REQUESTED, IID_NEW_WINDOW_REQUESTED, move |_sender, args| {
        if !get_bool(args, slot::NEW_ARGS_GET_USER_INITIATED) {
            return S_OK;
        }
        let uri = get_string(args, slot::NEW_ARGS_GET_URI).unwrap_or_default();
        // SAFETY: live event arguments; put_Handled(TRUE): the engine opens no window of its own.
        unsafe { method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(args, slot::NEW_ARGS_PUT_HANDLED)(args, 1) };
        if let Some(p) = weak.upgrade()
            && let Ok(mut p) = p.try_borrow_mut()
        {
            p.events.push(Event::NewWindow(uri));
        }
        S_OK
    });
    if !webview12.is_null() {
        subscribe(webview12, slot::WV12_ADD_STATUS_TEXT_CHANGED, IID_STATUS_TEXT_CHANGED, note(|_| Event::StatusText));
    }
}

/// The two new ways the page and the program talk: the scroll report of the script the program adds
/// (`ICoreWebView2::add_WebMessageReceived`; only a text message of the report's own form is kept,
/// and all it can do is move the window's scroll bars), and the engine's request for a right-click
/// menu (`ICoreWebView2_11::add_ContextMenuRequested`; without ICoreWebView2_11, an older runtime,
/// the engine's own menu stays).
fn subscribe_page_talk(page: &Shared, webview: Unknown, webview11: Unknown) {
    if webview.is_null() {
        return;
    }
    let weak = Rc::downgrade(page);
    subscribe(webview, slot::WV_ADD_WEB_MESSAGE, IID_WEB_MESSAGE_RECEIVED, move |_sender, args| {
        // TryGetWebMessageAsString fails for anything but text: those are dropped.
        let Some(text) = get_string(args, slot::MSG_ARGS_TRY_STRING) else { return S_OK };
        if text.len() > 160 || !text.starts_with("bevel95-scroll ") {
            return S_OK;
        }
        if let Some(p) = weak.upgrade()
            && let Ok(mut p) = p.try_borrow_mut()
        {
            // Only the latest report counts.
            p.events.retain(|e| !matches!(e, Event::Scroll(_)));
            p.events.push(Event::Scroll(text));
        }
        S_OK
    });
    if webview11.is_null() {
        return;
    }
    let weak = Rc::downgrade(page);
    subscribe(webview11, slot::WV11_ADD_CONTEXT_MENU, IID_CONTEXT_MENU_REQUESTED, move |_sender, args| {
        let Some(p) = weak.upgrade() else { return S_OK };
        let mut target: Unknown = null_mut();
        let mut items: Unknown = null_mut();
        let mut deferral: Unknown = null_mut();
        let mut at = windows_sys::Win32::Foundation::POINT::default();
        // SAFETY: live event arguments; each getter hands us a reference, released below (the
        // deferral is kept by the request and given back when it is dropped).
        unsafe {
            method::<unsafe extern "system" fn(Unknown, *mut Unknown) -> HRESULT>(args, slot::CM_ARGS_GET_TARGET)(args, &mut target);
            method::<unsafe extern "system" fn(Unknown, *mut Unknown) -> HRESULT>(args, slot::CM_ARGS_GET_ITEMS)(args, &mut items);
            method::<unsafe extern "system" fn(Unknown, *mut windows_sys::Win32::Foundation::POINT) -> HRESULT>(args, slot::CM_ARGS_GET_LOCATION)(args, &mut at);
        }
        let mut kind = 0i32;
        if !target.is_null() {
            // SAFETY: a live target; get_Kind writes an enum value.
            unsafe { method::<unsafe extern "system" fn(Unknown, *mut i32) -> HRESULT>(target, slot::CM_TARGET_KIND)(target, &mut kind) };
        }
        let link = get_bool(target, slot::CM_TARGET_HAS_LINK).then(|| get_string(target, slot::CM_TARGET_LINK)).flatten();
        let (editable, selection) = (get_bool(target, slot::CM_TARGET_EDITABLE), get_bool(target, slot::CM_TARGET_HAS_SELECTION));
        let mut commands = Vec::new();
        if !items.is_null() {
            let mut count = 0u32;
            // SAFETY: a live collection; each item fetched is released after reading.
            unsafe {
                method::<unsafe extern "system" fn(Unknown, *mut u32) -> HRESULT>(items, slot::CM_ITEMS_COUNT)(items, &mut count);
                for i in 0..count.min(64) {
                    let mut item: Unknown = null_mut();
                    method::<unsafe extern "system" fn(Unknown, u32, *mut Unknown) -> HRESULT>(items, slot::CM_ITEMS_AT)(items, i, &mut item);
                    if item.is_null() {
                        continue;
                    }
                    let mut id = 0i32;
                    method::<unsafe extern "system" fn(Unknown, *mut i32) -> HRESULT>(item, slot::CM_ITEM_COMMAND)(item, &mut id);
                    if let Some(name) = get_string(item, slot::CM_ITEM_NAME)
                        && get_bool(item, slot::CM_ITEM_ENABLED)
                    {
                        commands.push((name, id));
                    }
                    release(item);
                }
            }
        }
        // SAFETY: live event arguments: the engine shows no menu of its own, and waits for the
        // deferral (the program's menu runs outside this call); references given back.
        unsafe {
            method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(args, slot::CM_ARGS_PUT_HANDLED)(args, 1);
            method::<unsafe extern "system" fn(Unknown, *mut Unknown) -> HRESULT>(args, slot::CM_ARGS_GET_DEFERRAL)(args, &mut deferral);
            for object in [target, items] {
                if !object.is_null() {
                    release(object);
                }
            }
        }
        add_ref(args);
        let request = MenuRequest { args, deferral, picture: kind == 1, editable, link, selection, commands, at: (at.x, at.y) };
        match p.try_borrow_mut() {
            Ok(mut p) => p.events.push(Event::ContextMenu(request)),
            Err(_) => drop(request),
        }
        S_OK
    });
}

/// A handler for a call whose answer is a string or nothing (ExecuteScript's, AddScript's).
fn string_done(iid: GUID, f: impl FnOnce(Option<String>) + 'static) -> Unknown {
    let f = RefCell::new(Some(f));
    handler(iid, move |first, second| {
        let hr = first as u32 as i32;
        if let Some(f) = f.borrow_mut().take() {
            // The string is the engine's (not ours to free): copied here.
            let text = (hr >= 0 && !second.is_null()).then(|| {
                let p = second as *const u16;
                let mut n = 0;
                // SAFETY: a NUL-terminated string the engine passes for this call only.
                unsafe {
                    while *p.add(n) != 0 && n < 4096 {
                        n += 1;
                    }
                    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
                }
            });
            f(text);
        }
        S_OK
    })
}

/// Adds `script` to every document from now on (taking away the one added before).
pub fn add_script(page: &Shared, script: &str) {
    remove_script(page);
    let w = pointers(page).1;
    if w.is_null() {
        return;
    }
    let weak = Rc::downgrade(page);
    let h = string_done(IID_ADD_SCRIPT_COMPLETED, move |id| {
        if let (Some(p), Some(id)) = (weak.upgrade(), id)
            && let Ok(mut p) = p.try_borrow_mut()
        {
            p.script_id = Some(id);
        }
    });
    let s = wide(script);
    // SAFETY: a live webview, NUL-terminated text, our handler (the engine takes a reference).
    unsafe {
        method::<unsafe extern "system" fn(Unknown, *const u16, Unknown) -> HRESULT>(w, slot::WV_ADD_SCRIPT)(w, s.as_ptr(), h);
        release(h);
    }
}

/// Takes the script added to every document away again (documents shown already keep it).
pub fn remove_script(page: &Shared) {
    let id = page.borrow_mut().script_id.take();
    let w = pointers(page).1;
    if let (Some(id), false) = (id, w.is_null()) {
        let id = wide(&id);
        // SAFETY: a live webview and a NUL-terminated id it gave us.
        unsafe { method::<unsafe extern "system" fn(Unknown, *const u16) -> HRESULT>(w, slot::WV_REMOVE_SCRIPT)(w, id.as_ptr()) };
    }
}

/// Runs `script` in the page shown now (its answer is not wanted).
pub fn execute_script(page: &Shared, script: &str) {
    let w = pointers(page).1;
    if w.is_null() {
        return;
    }
    let h = string_done(IID_EXECUTE_SCRIPT_COMPLETED, |_| {});
    let s = wide(script);
    // SAFETY: a live webview, NUL-terminated text, our handler (the engine takes a reference).
    unsafe {
        method::<unsafe extern "system" fn(Unknown, *const u16, Unknown) -> HRESULT>(w, slot::WV_EXECUTE_SCRIPT)(w, s.as_ptr(), h);
        release(h);
    }
}

fn set_bounds(controller: Unknown, r: RECT) {
    if controller.is_null() {
        return;
    }
    // SAFETY: a live controller; put_Bounds takes the RECT by value.
    unsafe { method::<unsafe extern "system" fn(Unknown, RECT) -> HRESULT>(controller, slot::CTL_PUT_BOUNDS)(controller, r) };
}

fn set_visible(controller: Unknown, visible: bool) {
    if controller.is_null() {
        return;
    }
    // SAFETY: a live controller.
    unsafe { method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(controller, slot::CTL_PUT_IS_VISIBLE)(controller, i32::from(visible)) };
}

/// What the page view is asked to do (each takes the pointers out first and calls the engine with
/// nothing borrowed: an engine may call a handler back before it returns).
fn pointers(page: &Shared) -> (Unknown, Unknown, Unknown) {
    let p = page.borrow();
    (p.controller, p.webview, p.webview12)
}

pub fn place(page: &Shared, r: RECT) {
    page.borrow_mut().bounds = r;
    set_bounds(pointers(page).0, r);
}

pub fn show(page: &Shared, visible: bool) {
    page.borrow_mut().visible = visible;
    set_visible(pointers(page).0, visible);
}

pub fn moved(page: &Shared) {
    call0(pointers(page).0, slot::CTL_NOTIFY_POSITION);
}

/// The page takes the keyboard (as after Enter in the address bar).
pub fn focus(page: &Shared) {
    let c = pointers(page).0;
    if !c.is_null() {
        // SAFETY: a live controller; reason 0: programmatic.
        unsafe { method::<unsafe extern "system" fn(Unknown, i32) -> HRESULT>(c, slot::CTL_MOVE_FOCUS)(c, 0) };
    }
}

pub fn navigate(page: &Shared, uri: &str) -> bool {
    let w = pointers(page).1;
    if w.is_null() {
        return false;
    }
    let u = wide(uri);
    // SAFETY: a live webview and a NUL-terminated address.
    unsafe { method::<unsafe extern "system" fn(Unknown, *const u16) -> HRESULT>(w, slot::WV_NAVIGATE)(w, u.as_ptr()) >= 0 }
}

pub fn navigate_to_string(page: &Shared, html: &str) -> bool {
    let w = pointers(page).1;
    if w.is_null() {
        return false;
    }
    let h = wide(html);
    // SAFETY: a live webview and NUL-terminated text.
    unsafe { method::<unsafe extern "system" fn(Unknown, *const u16) -> HRESULT>(w, slot::WV_NAVIGATE_TO_STRING)(w, h.as_ptr()) >= 0 }
}

pub fn back(page: &Shared) {
    call0(pointers(page).1, slot::WV_GO_BACK);
}

pub fn forward(page: &Shared) {
    call0(pointers(page).1, slot::WV_GO_FORWARD);
}

pub fn stop(page: &Shared) {
    call0(pointers(page).1, slot::WV_STOP);
}

pub fn reload(page: &Shared) {
    call0(pointers(page).1, slot::WV_RELOAD);
}

pub fn source(page: &Shared) -> Option<String> {
    get_string(pointers(page).1, slot::WV_GET_SOURCE)
}

pub fn title(page: &Shared) -> Option<String> {
    get_string(pointers(page).1, slot::WV_GET_TITLE)
}

pub fn status_text(page: &Shared) -> Option<String> {
    get_string(pointers(page).2, slot::WV12_GET_STATUS_TEXT)
}

pub fn history(page: &Shared) -> (bool, bool) {
    let w = pointers(page).1;
    (get_bool(w, slot::WV_GET_CAN_GO_BACK), get_bool(w, slot::WV_GET_CAN_GO_FORWARD))
}

/// The window is going: the page view closes and every reference is given up.
pub fn close(page: &Shared) {
    let (c, w, w12, w11, events) = {
        let mut p = page.borrow_mut();
        let all = (p.controller, p.webview, p.webview12, p.webview11, std::mem::take(&mut p.events));
        p.controller = null_mut();
        p.webview = null_mut();
        p.webview12 = null_mut();
        p.webview11 = null_mut();
        all
    };
    // A right-click still waiting is given back before the view goes.
    drop(events);
    call0(c, slot::CTL_CLOSE);
    for object in [w11, w12, w, c] {
        if !object.is_null() {
            // SAFETY: references we held.
            unsafe { release(object) };
        }
    }
}

/// The data folder's name inside Bevel95's data folder.
pub const DATA_FOLDER: &str = "Web data";
