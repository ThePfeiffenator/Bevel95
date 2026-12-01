//! What a shortcut points at, as it stands in the shortcut (moved here from the bar's Quick Search
//! for the folder program's readers too: the icon pack, `bevel_core::icon_pack`).

use std::ffi::c_void;
use std::ptr::null_mut;

use crate::com::{method, release};
use crate::util::wide;
/// What a shortcut was found to point at.
pub enum Link {
    /// A file or folder, as the shortcut names it, and whether the shortcut recorded it as a
    /// folder (the target's attributes kept in the shortcut when it was made).
    Path { path: String, folder: bool },
    /// Windows Installer's advertised shortcut (SLDF_HAS_DARWINID): a program of an installed
    /// package.
    Advertised,
}

/// IID_IShellLinkW, IID_IPersistFile and IID_IShellLinkDataList (ShObjIdl.h, ObjIdl.h).
const IID_SHELL_LINK: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x000214F9_0000_0000_C000_000000000046);
const IID_PERSIST_FILE: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x0000010B_0000_0000_C000_000000000046);
const IID_SHELL_LINK_DATA_LIST: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x45E2B4AE_B1C3_11D0_B92F_00A0C90312E1);
/// IShellLinkW::GetPath is the first method after IUnknown's three; IPersistFile::Load the
/// third after them (GetClassID, IsDirty, Load); IShellLinkDataList::GetFlags the fourth
/// (AddDataBlock, CopyDataBlock, RemoveDataBlock, GetFlags).
const GET_PATH: usize = 3;
const LOAD: usize = 5;
const GET_FLAGS: usize = 6;
/// SHELL_LINK_DATA_FLAGS' SLDF_HAS_DARWINID (ShlObj_core.h): an advertised shortcut.
const HAS_DARWIN_ID: u32 = 0x1000;
type QueryInterface = unsafe extern "system" fn(*mut c_void, *const windows_sys::core::GUID, *mut *mut c_void) -> windows_sys::core::HRESULT;
type Load = unsafe extern "system" fn(*mut c_void, windows_sys::core::PCWSTR, u32) -> windows_sys::core::HRESULT;
type GetPath = unsafe extern "system" fn(*mut c_void, *mut u16, i32, *mut c_void, u32) -> windows_sys::core::HRESULT;
type GetFlags = unsafe extern "system" fn(*mut c_void, *mut u32) -> windows_sys::core::HRESULT;

/// The program file the shortcut `link` points at (`None`: it cannot be read, is advertised or
/// points at a folder: it then never matches a window; brief 114). Read only on the Windows 7
/// store's own thread (`seven_store`: a shortcut on a network place that does not answer must
/// never hold the bar's thread). COM must be usable on the calling thread.
pub fn read_shortcut_program(link: &str) -> Option<String> {
    match link_target(link) {
        Some(Link::Path { path, folder: false }) => Some(path),
        _ => None,
    }
}

/// What the shortcut `link` points at, as it stands in the shortcut (nothing is searched for
/// or repaired: the shortcut is only read). `None` when it cannot be read or has no file
/// target. COM must be usable on this thread.
pub fn link_target(link: &str) -> Option<Link> {
    use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, WIN32_FIND_DATAW};
    use windows_sys::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, STGM_READ};
    use windows_sys::Win32::UI::Shell::ShellLink;
    let mut shell_link: *mut c_void = null_mut();
    // SAFETY: CoCreateInstance with valid GUIDs and out-pointer; every method is called through
    // IShellLinkW's or IPersistFile's documented table with valid buffers, and every reference
    // obtained is released.
    unsafe {
        let hr = CoCreateInstance(&ShellLink, null_mut(), CLSCTX_INPROC_SERVER, &IID_SHELL_LINK, &mut shell_link);
        if hr < 0 || shell_link.is_null() {
            return None;
        }
        let mut persist: *mut c_void = null_mut();
        let hr = method::<QueryInterface>(shell_link, 0)(shell_link, &IID_PERSIST_FILE, &mut persist);
        let mut found = None;
        if hr >= 0 && !persist.is_null() {
            let name = wide(link);
            if method::<Load>(persist, LOAD)(persist, name.as_ptr(), STGM_READ) >= 0 {
                let mut data_list: *mut c_void = null_mut();
                let mut flags = 0u32;
                if method::<QueryInterface>(shell_link, 0)(shell_link, &IID_SHELL_LINK_DATA_LIST, &mut data_list) >= 0
                    && !data_list.is_null()
                {
                    if method::<GetFlags>(data_list, GET_FLAGS)(data_list, &mut flags) < 0 {
                        flags = 0;
                    }
                    release(data_list);
                }
                let mut buf = [0u16; 1024];
                // 0: the long path, environment names expanded. The find data is the target's
                // as the shortcut recorded it (MS-SHLLINK's header keeps its attributes); the
                // target itself is not asked (only Resolve would look for it).
                let mut data: WIN32_FIND_DATAW = std::mem::zeroed();
                let hr = method::<GetPath>(shell_link, GET_PATH)(
                    shell_link,
                    buf.as_mut_ptr(),
                    buf.len() as i32,
                    (&mut data as *mut WIN32_FIND_DATAW).cast(),
                    0,
                );
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                if flags & HAS_DARWIN_ID != 0 {
                    found = Some(Link::Advertised);
                } else if hr == 0 && len > 0 {
                    let folder = data.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0;
                    found = Some(Link::Path { path: String::from_utf16_lossy(&buf[..len]), folder });
                }
            }
            release(persist);
        }
        release(shell_link);
        found
    }
}

/// IShellLinkW::GetIDList: the second method after IUnknown's three (GetPath, GetIDList).
const GET_ID_LIST: usize = 4;
type GetIdList = unsafe extern "system" fn(*mut c_void, *mut *mut windows_sys::Win32::UI::Shell::Common::ITEMIDLIST) -> windows_sys::core::HRESULT;

/// The Store-style app the shortcut `link` points at, as `programs::APP_PREFIX` and the app's ID
/// (the form of the Programs menu's rows): a shortcut whose target is an item directly inside
/// Windows' list of apps (FOLDERID_AppsFolder), its ID that item's parsing name in the list, and of
/// a packaged app's form (`programs::is_store_app`). `None` for any other shortcut. Only the
/// shortcut's own item list is read (nothing is started or resolved). COM must be usable here.
pub fn link_app(link: &str) -> Option<String> {
    use windows_sys::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, STGM_READ};
    use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_AppsFolder, ILFree, ILIsParent, SHGetKnownFolderIDList, SHGetNameFromIDList, SIGDN_PARENTRELATIVEPARSING,
        ShellLink,
    };
    let mut shell_link: *mut c_void = null_mut();
    // SAFETY: CoCreateInstance with valid GUIDs and out-pointer; IShellLinkW's and IPersistFile's
    // methods through their documented places with valid buffers; every item list the shell hands
    // out is freed (ILFree, CoTaskMemFree for the name) and every reference released.
    unsafe {
        let hr = CoCreateInstance(&ShellLink, null_mut(), CLSCTX_INPROC_SERVER, &IID_SHELL_LINK, &mut shell_link);
        if hr < 0 || shell_link.is_null() {
            return None;
        }
        let mut found = None;
        let mut persist: *mut c_void = null_mut();
        if method::<QueryInterface>(shell_link, 0)(shell_link, &IID_PERSIST_FILE, &mut persist) >= 0 && !persist.is_null() {
            let name = wide(link);
            let mut target: *mut ITEMIDLIST = null_mut();
            if method::<Load>(persist, LOAD)(persist, name.as_ptr(), STGM_READ) >= 0
                && method::<GetIdList>(shell_link, GET_ID_LIST)(shell_link, &mut target) == 0
                && !target.is_null()
            {
                let mut apps: *mut ITEMIDLIST = null_mut();
                if SHGetKnownFolderIDList(&FOLDERID_AppsFolder, 0, null_mut(), &mut apps) == 0 && !apps.is_null() {
                    // TRUE: the target must be the list's own item, not deeper.
                    if ILIsParent(apps, target, 1) != 0 {
                        let mut text: windows_sys::core::PWSTR = null_mut();
                        if SHGetNameFromIDList(target, SIGDN_PARENTRELATIVEPARSING, &mut text) == 0 && !text.is_null() {
                            let len = (0..).take_while(|&i| *text.add(i) != 0).count();
                            let id = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
                            CoTaskMemFree(text as *const c_void);
                            if bevel_core::programs::is_store_app(&id) {
                                found = Some(format!("{}{id}", bevel_core::programs::APP_PREFIX));
                            }
                        }
                    }
                    ILFree(apps);
                }
                ILFree(target);
            }
            release(persist);
        }
        release(shell_link);
        found
    }
}

/// The program file a picture read for `path` belongs to, for the icon pack
/// (`bevel_core::icon_pack`): a program file itself (".exe"); a shortcut's target program as the
/// shortcut names it (a shortcut that cannot be read, is advertised or points at a folder: none);
/// nothing for any other file (a document is never its program). A Store-style app
/// (`programs::APP_PREFIX` and its ID: the Programs menu's and Quick Search's rows) is itself, and
/// so is a shortcut to one (`link_app`): the pack matches those by the app's package name. Nothing
/// is read while the pack is empty. COM must be usable on the calling thread for a shortcut (else:
/// none).
pub fn pack_program(path: &str) -> Option<String> {
    if bevel_core::icon_pack::pack().is_empty() {
        return None;
    }
    let lower = path.to_lowercase();
    if lower.ends_with(".exe") || lower.starts_with(&bevel_core::programs::APP_PREFIX.to_lowercase()) {
        return Some(path.to_string());
    }
    if lower.ends_with(".lnk") {
        return read_shortcut_program(path).filter(|p| p.to_lowercase().ends_with(".exe")).or_else(|| link_app(path));
    }
    None
}

/// `icon` read for `path`, marked for the icon pack when it belongs to a program of the pack.
pub fn pack_marked(icon: bevel_core::fb::Icon, path: &str) -> bevel_core::fb::Icon {
    match pack_program(path) {
        Some(program) => bevel_core::icon_pack::mark(icon, &program),
        None => icon,
    }
}
#[cfg(test)]
mod tests {
    /// Prints what `link_app` reads from the shortcut named in `BEVEL95_TEST_LINK` (a live check on
    /// a real Store-style app's shortcut; nothing is changed).
    #[test]
    #[ignore = "reads a shortcut named by BEVEL95_TEST_LINK"]
    fn reads_an_app_shortcut() {
        use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        let Some(link) = std::env::var_os("BEVEL95_TEST_LINK") else { return };
        // SAFETY: COM for this test thread.
        unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        println!("link_app: {:?}", super::link_app(&link.to_string_lossy()));
        println!("pack: {:?}", super::pack_program(&link.to_string_lossy()).and_then(|p| bevel_core::icon_pack::for_program(&p)).map(|p| p.id));
    }
}