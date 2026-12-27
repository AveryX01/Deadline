//! Keeps Deadline to one copy: opening it again asks the running one to show
//! its window. The main window and the pill both hold on to the same event, so
//! it outlives a swap between them.

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::w;

/// `None` inside if Windows wouldn't make the event. Then it just runs without.
pub struct Instance(Option<HANDLE>);

/// `None` if Deadline is already running, after telling it to show itself.
/// While `swapping`, the other copy is about to close, so that's fine.
pub fn claim(swapping: bool) -> Option<Instance> {
    unsafe {
        let Ok(event) = CreateEventW(None, false, false, w!(r"Local\Deadline.Show")) else {
            return Some(Instance(None));
        };
        if GetLastError() == ERROR_ALREADY_EXISTS && !swapping {
            // Failing only means it might open behind other windows.
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = SetEvent(event);
            return None;
        }
        Some(Instance(Some(event)))
    }
}

impl Instance {
    /// Calls `show` in the background whenever Deadline is opened again.
    pub fn listen(self, show: impl Fn() + Send + 'static) {
        let Some(event) = self.0 else { return };
        // Handles can't be sent between threads, but their numbers can. It stays open until we quit.
        let event = event.0 as usize;
        std::thread::spawn(move || {
            while unsafe { WaitForSingleObject(HANDLE(event as *mut _), INFINITE) }.0 == 0 {
                show();
            }
        });
    }
}
