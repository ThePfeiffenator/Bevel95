//! What a helper needs to judge a report like GitHub issue 16 ("nothing opens at all"), read from
//! Windows by documented means and written as the log's first lines at the bar's start
//! (`bevel_core::start_failure::fact_lines`): Windows' version and revision, the processor and
//! whether this program runs emulated, the screens with their sizes and scales. Numbers and fixed
//! words only (the log's rule).

use bevel_core::start_failure::{Facts, Screen, machine_name};
use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows_sys::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::{IMAGE_FILE_MACHINE_UNKNOWN, OSVERSIONINFOW};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, IsWow64Process2};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use crate::util::wide;

/// What this program was built for.
pub const PROGRAM: &str = if cfg!(target_arch = "x86_64") {
    "x64"
} else if cfg!(target_arch = "aarch64") {
    "ARM64"
} else if cfg!(target_arch = "x86") {
    "x86"
} else {
    "another processor"
};

/// The IMAGE_FILE_MACHINE value of what this program was built for.
const PROGRAM_MACHINE: u16 = if cfg!(target_arch = "x86_64") {
    0x8664
} else if cfg!(target_arch = "aarch64") {
    0xAA64
} else {
    0x014C
};

/// Windows' version: major, minor and build (RtlGetVersion: not shaped by the program's manifest).
pub fn windows_version() -> Option<(u32, u32, u32)> {
    let mut v = OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32, ..unsafe { std::mem::zeroed() } };
    // SAFETY: a correctly sized structure.
    (unsafe { RtlGetVersion(&mut v) } == 0).then_some((v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber))
}

/// The revision of Windows' build (the "UBR" number Windows Update keeps in the registry; read only).
pub fn windows_revision() -> Option<u32> {
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = wide("UBR");
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: null-terminated names, a buffer of the size given.
    let r = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&raw mut data).cast(), &mut size)
    };
    (r == 0).then_some(data)
}

/// The processor's own kind and whether this program runs emulated (an x64 program on an ARM64
/// PC is not "WOW64": Windows reports its own machine, and this program's kind is known here).
pub fn processor() -> (String, Option<bool>) {
    let (mut process, mut native) = (IMAGE_FILE_MACHINE_UNKNOWN, IMAGE_FILE_MACHINE_UNKNOWN);
    // SAFETY: this process's own pseudo-handle and two out-values.
    if unsafe { IsWow64Process2(GetCurrentProcess(), &mut process, &mut native) } == 0 {
        return ("not known".to_string(), None);
    }
    let emulated = process != IMAGE_FILE_MACHINE_UNKNOWN || native != PROGRAM_MACHINE;
    (machine_name(native), Some(emulated))
}

/// Every screen: its size, its scale and whether it is the main one (call after the program's DPI
/// awareness is set, or the sizes are Windows' scaled ones).
pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: `data` is the Vec below, alive for the call; the structure is correctly sized.
        unsafe {
            let list = &mut *(data as *mut Vec<Screen>);
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                let (mut dpi, mut _y) = (96u32, 96u32);
                if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y) != 0 {
                    dpi = 0;
                }
                let r = info.rcMonitor;
                list.push(Screen { width: r.right - r.left, height: r.bottom - r.top, dpi, main: info.dwFlags & MONITORINFOF_PRIMARY != 0 });
            }
        }
        1
    }
    let mut list: Vec<Screen> = Vec::new();
    // SAFETY: the callback only uses the list passed, which outlives the call.
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(each), (&raw mut list) as LPARAM) };
    list
}

/// All the facts, for `copy` ("installed copy", "portable copy").
pub fn facts(copy: &'static str) -> Facts {
    let (processor, emulated) = processor();
    Facts { windows: windows_version(), revision: windows_revision(), processor, program: PROGRAM, emulated, screens: screens(), copy }
}

/// The copy's kind as the log says it.
pub fn copy_kind() -> &'static str {
    match crate::log::home() {
        crate::log::Home::Portable(_) => "portable copy",
        crate::log::Home::Installed => "installed copy",
        crate::log::Home::NotKnown => "copy not known",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn this_pc_answers() {
        let f = super::facts("installed copy");
        let (major, _, build) = f.windows.expect("RtlGetVersion");
        assert!(major >= 10 && build > 10000, "{f:?}");
        assert!(f.emulated.is_some() && !f.screens.is_empty(), "{f:?}");
        assert!(f.screens.iter().any(|s| s.main));
    }
}
