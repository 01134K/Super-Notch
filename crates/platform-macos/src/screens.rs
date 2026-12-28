//! Displays, their frames and the size of their camera notch.

use objc2::{rc::Retained, MainThreadMarker};
use objc2_app_kit::NSScreen;
use objc2_foundation::{NSNumber, NSString};
use super_notch_core::{NotchSize, Rect};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGDisplayIsBuiltin(display: u32) -> u32;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    pub id: u32,
    /// Frame in global points, origin at the top left of the main display.
    pub frame: Rect,
    /// The camera notch, if the display has one.
    pub notch: Option<NotchSize>,
    pub menu_bar_height: f64,
    pub builtin: bool,
    /// Holds the menu bar.
    pub main: bool,
}

fn display_id(screen: &NSScreen) -> u32 {
    let description = screen.deviceDescription();
    description
        .objectForKey(&NSString::from_str("NSScreenNumber"))
        .and_then(|n| n.downcast::<NSNumber>().ok())
        .map(|n: Retained<NSNumber>| n.unsignedIntValue())
        .unwrap_or(0)
}

/// Every connected display. AppKit only answers on the main thread.
pub fn screens(mtm: MainThreadMarker) -> Vec<Screen> {
    let all = NSScreen::screens(mtm);
    // The first screen holds the menu bar; Cocoa's y axis starts at its bottom.
    let Some(main_height) = all.iter().next().map(|s| s.frame().size.height) else {
        return Vec::new();
    };
    all.iter()
        .enumerate()
        .map(|(i, s)| {
            let f = s.frame();
            let top = f.origin.y + f.size.height;
            let frame = Rect::new(f.origin.x, main_height - top, f.size.width, f.size.height);
            let inset = s.safeAreaInsets().top;
            let notch = (inset > 0.0).then(|| {
                let left = s.auxiliaryTopLeftArea().size.width;
                let right = s.auxiliaryTopRightArea().size.width;
                NotchSize { width: (f.size.width - left - right).max(80.0), height: inset }
            });
            let v = s.visibleFrame();
            let menu_bar = top - (v.origin.y + v.size.height);
            let id = display_id(&s);
            Screen {
                id,
                frame,
                notch,
                // An auto-hidden menu bar leaves no gap; use the usual height.
                menu_bar_height: if menu_bar >= 18.0 { menu_bar } else { notch.map_or(24.0, |n| n.height) },
                builtin: unsafe { CGDisplayIsBuiltin(id) != 0 },
                main: i == 0,
            }
        })
        .collect()
}
