use super::{Desk, Place};
use crate::window_list;
use windows_sys::{
    core::BOOL,
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::{Dwm::DwmGetWindowAttribute, Gdi::{GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTONULL, MonitorFromWindow}},
        UI::WindowsAndMessaging::*,
    },
};

/// The real windows.
pub(super) struct Live;

impl Desk for Live {
    fn open(&self) -> Vec<isize> {
        open_windows()
    }

    fn place(&self, h: isize) -> Place {
        let h = h as HWND;
        if unsafe { IsWindow(h) } == 0 || !eligible(h) || !on_primary(h) {
            Place::Other
        } else if unsafe { IsIconic(h) } != 0 {
            Place::Iconic
        } else {
            Place::Open
        }
    }

    fn exists(&self, h: isize) -> bool {
        unsafe { IsWindow(h as HWND) != 0 }
    }

    fn iconic(&self, h: isize) -> bool {
        unsafe { IsIconic(h as HWND) != 0 }
    }

    fn hung(&self, h: isize) -> bool {
        unsafe { IsHungAppWindow(h as HWND) != 0 }
    }

    fn minimize(&mut self, h: isize) {
        unsafe { ShowWindowAsync(h as HWND, SW_MINIMIZE) };
    }

    fn restore(&mut self, h: isize) {
        unsafe { ShowWindowAsync(h as HWND, SW_RESTORE) };
    }
}

/// On the primary monitor now. For a minimized window MonitorFromWindow uses its rectangle from before the minimize,
/// which is where SW_RESTORE puts it back. No monitor or no answer: not primary.
fn on_primary(h: HWND) -> bool {
    unsafe {
        let m = MonitorFromWindow(h, MONITOR_DEFAULTTONULL);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        !m.is_null() && GetMonitorInfoW(m, &mut mi) != 0 && mi.dwFlags & MONITORINFOF_PRIMARY != 0
    }
}

/// Open app windows on every monitor, front first.
fn open_windows() -> Vec<isize> {
    let mut v: Vec<isize> = vec![];
    unsafe { EnumWindows(Some(collect), &mut v as *mut _ as LPARAM) };
    v
}

unsafe extern "system" fn collect(h: HWND, lp: LPARAM) -> BOOL {
    unsafe {
        if IsIconic(h) == 0 && eligible(h) {
            (*(lp as *mut Vec<isize>)).push(h as isize);
        }
        1
    }
}

/// An app window the toggles may minimize (minimized or not): what the bar lists, never the desktop.
fn eligible(h: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32; // DWMWA_CLOAKED: UWP ghosts that are "visible" but not on screen
        DwmGetWindowAttribute(h, 14, &mut cloaked as *mut _ as _, 4);
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        IsWindowVisible(h) != 0 && window_list::app_style(ex) && cloaked == 0 && window_list::owner_allows(!GetWindow(h, GW_OWNER).is_null(), ex) && window_list::listed(GetWindowTextLengthW(h) > 0, ex, GetWindowLongW(h, GWL_STYLE) as u32) && !is_desktop(h)
    }
}

/// The desktop itself (Explorer's, or the rust-explorer one, which also registers as "Progman") must never be minimized.
fn is_desktop(h: HWND) -> bool {
    let mut cls = [0u16; 32];
    let n = unsafe { GetClassNameW(h, cls.as_mut_ptr(), cls.len() as i32) } as usize;
    is_desktop_class(&String::from_utf16_lossy(&cls[..n]))
}

pub(super) fn is_desktop_class(c: &str) -> bool {
    matches!(c, "Progman" | "WorkerW")
}
