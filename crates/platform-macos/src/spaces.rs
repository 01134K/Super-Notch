//! Spaces, Mission Control and full-screen apps: when the desktop is about
//! to slide away or be zoomed out, or an app covers the whole display, so the
//! notch can keep out of the way.

use std::{ffi::c_void, ptr::NonNull};

use block2::RcBlock;
use core_foundation::{
    array::{CFArray, CFArrayRef},
    base::{CFType, TCFType},
    dictionary::CFDictionary,
    number::CFNumber,
    string::CFString,
};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSWorkspace, NSWorkspaceActiveSpaceDidChangeNotification};
use objc2_foundation::NSNotification;
use super_notch_core::Rect;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFArrayRef;
}

const ON_SCREEN_ONLY: u32 = 1; // kCGWindowListOptionOnScreenOnly
const INCLUDING_WINDOW: u32 = 8; // kCGWindowListOptionIncludingWindow
/// `kCGDockWindowLevel`: the Dock draws the Mission Control overview here.
const DOCK_LEVEL: i64 = 20;

/// What the window server shows right now.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scan {
    /// Mission Control (or App Exposé) is showing.
    pub mission_control: bool,
    /// Displays (by frame) showing a full-screen app, with its menu bar
    /// window while that is down.
    pub full_screen: Vec<FullScreen>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FullScreen {
    pub frame: Rect,
    /// The menu bar window, while the menu bar is down over the app.
    pub menu_bar: Option<u32>,
}

struct Window {
    id: u32,
    owner: String,
    name: String,
    layer: i64,
    bounds: Rect,
}

fn windows(option: u32, relative_to: u32) -> Vec<Window> {
    let list = unsafe { CGWindowListCopyWindowInfo(option, relative_to) };
    if list.is_null() {
        return Vec::new();
    }
    let list: CFArray<CFDictionary<CFString, CFType>> = unsafe { CFArray::wrap_under_create_rule(list) };
    list.iter()
        .map(|w| {
            let get = |key: &str| w.find(CFString::new(key)).map(|v| v.clone());
            let text = |key: &str| get(key).and_then(|v| v.downcast::<CFString>()).map(|s| s.to_string()).unwrap_or_default();
            let bounds = get("kCGWindowBounds").and_then(|v| v.downcast::<CFDictionary>());
            let number = |key: &str| {
                bounds
                    .as_ref()
                    .and_then(|b| b.find(CFString::new(key).as_CFTypeRef() as *const c_void))
                    .map(|v| unsafe { CFNumber::wrap_under_get_rule(*v as _) })
                    .and_then(|n| n.to_f64())
                    .unwrap_or(0.0)
            };
            let integer = |key: &str| get(key).and_then(|v| v.downcast::<CFNumber>()).and_then(|n| n.to_i64()).unwrap_or(0);
            Window {
                id: integer("kCGWindowNumber") as u32,
                owner: text("kCGWindowOwnerName"),
                name: text("kCGWindowName"),
                layer: integer("kCGWindowLayer"),
                bounds: Rect::new(number("X"), number("Y"), number("Width"), number("Height")),
            }
        })
        .collect()
}

const MAIN_MENU_LEVEL: i64 = 24; // kCGMainMenuWindowLevel
const NORMAL_LEVEL: i64 = 0;

fn near(a: f64, b: f64, slack: f64) -> bool {
    (a - b).abs() <= slack
}

/// Looks for Mission Control and full-screen apps on `screens` (display
/// frames). Neither has an API:
///
/// - While Mission Control (or App Exposé) is up, the Dock covers a whole
///   display with a window at the Dock's level; the Dock itself is never
///   that big in both directions.
/// - A display shows a full-screen app when its menu bar is gone and an app
///   window spans its full width down to the bottom, starting at the top
///   (or just under the camera notch). It still does while the menu bar
///   slides down over the app, so a display in `previous` stays full screen
///   while that window is there.
pub fn scan(screens: &[Rect], previous: &[FullScreen]) -> Scan {
    let windows = windows(ON_SCREEN_ONLY, 0);
    let mission_control = windows.iter().any(|w| {
        w.owner == "Dock" && w.layer == DOCK_LEVEL && w.bounds.width >= 400.0 && w.bounds.height >= 300.0
    });
    Scan { mission_control, full_screen: full_screen(screens, &windows, previous) }
}

/// Whether the menu bar window `id` is all the way down on `screen`. Much
/// cheaper than a whole `scan`, so it can run every frame to see the menu
/// bar start sliding away.
pub fn menu_bar_down(id: u32, screen: Rect) -> bool {
    windows(INCLUDING_WINDOW, id).iter().any(|w| w.id == id && is_menu_bar_on(w, screen))
}

fn is_menu_bar_on(w: &Window, s: Rect) -> bool {
    w.layer == MAIN_MENU_LEVEL && w.name == "Menubar" && near(w.bounds.x, s.x, 1.0) && near(w.bounds.y, s.y, 1.0)
}

fn full_screen(screens: &[Rect], windows: &[Window], previous: &[FullScreen]) -> Vec<FullScreen> {
    screens
        .iter()
        .filter_map(|s| {
            let menu_bar = windows.iter().find(|w| is_menu_bar_on(w, *s)).map(|w| w.id);
            let app = windows.iter().any(|w| {
                let b = w.bounds;
                w.layer == NORMAL_LEVEL
                    && near(b.x, s.x, 1.0)
                    && near(b.width, s.width, 1.0)
                    && near(b.y + b.height, s.y + s.height, 1.0)
                    && b.y <= s.y + 40.0
            });
            let was = previous.iter().any(|f| f.frame == *s);
            (app && (menu_bar.is_none() || was)).then_some(FullScreen { frame: *s, menu_bar })
        })
        .collect()
}

/// Calls `f` on the main thread every time the active Space changes (after
/// a ⌃-arrow, a trackpad swipe, or entering or leaving a full-screen app).
pub fn on_space_change(f: impl Fn() + 'static, _mtm: MainThreadMarker) {
    let block = RcBlock::new(move |_: NonNull<NSNotification>| f());
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    let observer = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceActiveSpaceDidChangeNotification),
            None,
            None,
            &block,
        )
    };
    // Observes for the life of the app.
    std::mem::forget(observer);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(owner: &str, name: &str, layer: i64, x: f64, y: f64, w: f64, h: f64) -> Window {
        Window { id: 0, owner: owner.into(), name: name.into(), layer, bounds: Rect::new(x, y, w, h) }
    }

    // The ultrawide main display and a 14" MacBook below it.
    const MAIN: Rect = Rect { x: 0.0, y: 0.0, width: 3440.0, height: 1440.0 };
    const BUILTIN: Rect = Rect { x: 892.0, y: 1440.0, width: 1512.0, height: 982.0 };

    #[test]
    fn normal_desktop_is_not_full_screen() {
        let windows = [
            window("Window Server", "Menubar", 24, 0.0, 0.0, 3440.0, 30.0),
            window("Window Server", "Menubar", 24, 892.0, 1440.0, 1512.0, 33.0),
            // A zoomed window fills the display below the menu bar.
            window("Code", "", 0, 0.0, 30.0, 3440.0, 1410.0),
        ];
        assert!(full_screen(&[MAIN, BUILTIN], &windows, &[]).is_empty());
    }

    #[test]
    fn full_screen_app_without_menu_bar() {
        let windows = [
            window("Window Server", "Menubar", 24, 0.0, 0.0, 3440.0, 30.0),
            // Firefox full screen on the MacBook, below the camera notch.
            window("Firefox", "", 0, 892.0, 1472.0, 1512.0, 950.0),
        ];
        assert_eq!(full_screen(&[MAIN, BUILTIN], &windows, &[]), vec![FullScreen { frame: BUILTIN, menu_bar: None }]);
    }

    #[test]
    fn menu_bar_over_full_screen_app_keeps_it_full_screen() {
        let mut menu_bar = window("Window Server", "Menubar", 24, 892.0, 1440.0, 1512.0, 33.0);
        menu_bar.id = 7;
        let windows = [menu_bar, window("Firefox", "", 0, 892.0, 1472.0, 1512.0, 950.0)];
        let before = [FullScreen { frame: BUILTIN, menu_bar: None }];
        assert_eq!(full_screen(&[BUILTIN], &windows, &before), vec![FullScreen { frame: BUILTIN, menu_bar: Some(7) }]);
        // Not right after a zoomed window gets the menu bar, though.
        assert!(full_screen(&[BUILTIN], &windows, &[]).is_empty());
    }

    #[test]
    fn hidden_menu_bar_alone_is_not_full_screen() {
        // Auto-hidden menu bar, ordinary window.
        let windows = [window("Notes", "", 0, 200.0, 200.0, 800.0, 600.0)];
        assert!(full_screen(&[MAIN], &windows, &[]).is_empty());
    }
}
