//! Swapping between the main window and the pill. They're the same exe with
//! different arguments: each starts the other, then goes away once it's up.

use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};

use eframe::egui::{Context, Pos2, Vec2, ViewportBuilder, pos2, vec2};

pub const OVERLAY: &str = "--overlay";
/// Tells the new copy that this one is making way for it.
pub const SWAP: &str = "--swap";
const PLACE: &str = "--place=";

/// Keeps a debug build's console from staying open after the swap.
const DETACHED_PROCESS: u32 = 0x8;

/// Where the main window was, so it comes back just as it was left. The pill
/// holds on to this while it's open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub section: usize,
    corner: Pos2,
    size: Vec2,
    maximized: bool,
}

impl Place {
    pub fn of(ctx: &Context, section: usize) -> Option<Self> {
        ctx.input(|i| {
            let window = i.viewport();
            let (outer, inner) = (window.outer_rect?, window.inner_rect?);
            Some(Self { section, corner: outer.min, size: inner.size(), maximized: window.maximized == Some(true) })
        })
    }

    pub fn from_args() -> Option<Self> {
        std::env::args().find_map(|arg| Self::parse(arg.strip_prefix(PLACE)?))
    }

    fn parse(text: &str) -> Option<Self> {
        let numbers: Vec<f32> = text.split(',').map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let &[section, x, y, width, height, maximized] = numbers.as_slice() else { return None };
        let corner = pos2(x, y);
        Some(Self { section: section as usize, corner, size: vec2(width, height), maximized: maximized == 1.0 })
    }

    fn to_arg(self) -> String {
        let Self { section, corner, size, maximized } = self;
        format!("{PLACE}{section},{},{},{},{},{}", corner.x, corner.y, size.x, size.y, u8::from(maximized))
    }

    pub fn apply(self, window: ViewportBuilder) -> ViewportBuilder {
        // A maximized window keeps its usual size for when it's restored.
        if self.maximized {
            window.with_maximized(true)
        } else {
            window.with_position(self.corner).with_inner_size(self.size)
        }
    }
}

/// Starts the pill, or the main window if `overlay` is false.
pub fn start(overlay: bool, place: Option<Place>) -> io::Result<Child> {
    Command::new(std::env::current_exe()?)
        .arg(SWAP)
        .args(overlay.then_some(OVERLAY))
        .args(place.map(Place::to_arg))
        .creation_flags(DETACHED_PROCESS)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

/// Whether something started here has quit or can't be checked on.
pub fn has_quit(child: &mut Child) -> bool {
    !matches!(child.try_wait(), Ok(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_round_trip() {
        let place = Place { section: 3, corner: pos2(-1200.5, 40.0), size: vec2(1120.0, 760.0), maximized: false };
        assert_eq!(Place::parse(place.to_arg().strip_prefix(PLACE).unwrap()), Some(place));
        assert_eq!(Place::parse("1,2,3"), None);
        assert_eq!(Place::parse("a,b,c,d,e,f"), None);
    }
}
