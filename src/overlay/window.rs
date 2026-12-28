//! The few Windows calls the pill needs. Everything is in real screen pixels,
//! which keeps dragging steady across monitors with different scaling.

use eframe::egui::{Rect, Vec2, pos2, vec2};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWINDOWATTRIBUTE,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BLACK_BRUSH, FillRect, GetDC, GetMonitorInfoW, GetStockObject, HBRUSH, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, ReleaseDC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, GW_HWNDPREV, GWL_EXSTYLE, GetClientRect, GetCursorPos, GetWindow,
    GetWindowLongPtrW, HWND_TOPMOST, IsWindowVisible, PostMessageW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WM_CLOSE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};
use windows::core::HSTRING;

use super::TITLE;

#[derive(Clone, Copy)]
pub struct Window(HWND);

impl Window {
    pub fn find() -> Option<Self> {
        unsafe { FindWindowW(None, &HSTRING::from(TITLE)) }.ok().map(Self)
    }

    pub fn is_visible(self) -> bool {
        unsafe { IsWindowVisible(self.0) }.as_bool()
    }

    /// Leaves only what the pill draws: no Windows border, and nothing behind
    /// its round corners. Call every frame, as Windows brings the backing back.
    pub fn clear_backing(self) {
        self.set(DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
        self.set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND.0 as u32);
        unsafe {
            let mut area = RECT::default();
            let _ = GetClientRect(self.0, &mut area);
            let canvas = GetDC(Some(self.0));
            // To Windows this black is see-through. Without it the corners are white.
            FillRect(canvas, &area, HBRUSH(GetStockObject(BLACK_BRUSH).0));
            ReleaseDC(Some(self.0), canvas);
        }
    }

    /// Windows 10 doesn't have these settings, and doesn't need them.
    fn set(self, attribute: DWMWINDOWATTRIBUTE, value: u32) {
        let _ = unsafe { DwmSetWindowAttribute(self.0, attribute, (&raw const value).cast(), size_of::<u32>() as u32) };
    }

    /// Clicking it won't take focus from what you're typing in, and Alt+Tab skips it.
    /// Call every frame: the window library resets this when it shows the window.
    pub fn never_take_focus(self) {
        unsafe {
            let old = GetWindowLongPtrW(self.0, GWL_EXSTYLE);
            let new = old | (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize;
            if new != old {
                SetWindowLongPtrW(self.0, GWL_EXSTYLE, new);
            }
        }
    }

    /// Windows sometimes drops the pill behind normal windows while still calling it
    /// "always on top", and leaves it there. This puts it back.
    pub fn stay_on_top(self) {
        if self.is_buried() {
            // Failing only means it stays covered until the next try.
            let _ = unsafe {
                SetWindowPos(self.0, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE)
            };
        }
    }

    /// Whether a normal window is in front. Others that are always on top may be,
    /// or the pill would keep fighting them for the top spot.
    fn is_buried(self) -> bool {
        let in_front = |window: &Self| unsafe { GetWindow(window.0, GW_HWNDPREV) }.ok().map(Self);
        std::iter::successors(in_front(&self), in_front).any(|window| window.is_visible() && !window.is_topmost())
    }

    fn is_topmost(self) -> bool {
        let style = unsafe { GetWindowLongPtrW(self.0, GWL_EXSTYLE) };
        style & WS_EX_TOPMOST.0 as isize != 0
    }

    pub fn move_to(self, position: Vec2) {
        let (x, y) = (position.x.round() as i32, position.y.round() as i32);
        // Failing only means the pill skips a frame of movement.
        let _ = unsafe { SetWindowPos(self.0, None, x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER) };
    }

    pub fn close(self) {
        // Fails only if it's already gone.
        let _ = unsafe { PostMessageW(Some(self.0), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

/// Lets a program we started come to the front, which Windows otherwise may block.
pub fn let_in_front(process: u32) {
    // Failing only means it might open behind other windows.
    let _ = unsafe { AllowSetForegroundWindow(process) };
}

/// `None` while Windows hides it, such as on the lock screen.
pub fn cursor() -> Option<Vec2> {
    let mut point = POINT::default();
    unsafe { GetCursorPos(&mut point) }.ok()?;
    Some(vec2(point.x as f32, point.y as f32))
}

/// The screen the mouse is on, without the taskbar.
pub fn screen() -> Rect {
    let mouse = cursor().unwrap_or_default();
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: mouse.x as i32, y: mouse.y as i32 }, MONITOR_DEFAULTTONEAREST);
        // On failure the area stays zero, which puts the pill at the main screen's corner.
        let _ = GetMonitorInfoW(monitor, &mut info);
    }
    let RECT { left, top, right, bottom } = info.rcWork;
    Rect::from_min_max(pos2(left as f32, top as f32), pos2(right as f32, bottom as f32))
}

#[cfg(test)]
mod tests {
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, HWND_BOTTOM, WINDOW_EX_STYLE, WS_POPUP,
    };
    use windows::core::w;

    use super::*;

    #[test]
    fn comes_back_on_top() {
        // Never shown, but Windows still gives it a place in the stack.
        let handle = unsafe {
            CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None)
        };
        let window = Window(handle.unwrap());
        let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
        unsafe { SetWindowPos(window.0, Some(HWND_BOTTOM), 0, 0, 0, 0, flags) }.unwrap();
        assert!(window.is_buried());
        window.stay_on_top();
        assert!(window.is_topmost() && !window.is_buried());
        unsafe { DestroyWindow(window.0) }.unwrap();
    }
}
