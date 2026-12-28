//! Turns the notch's Tauri window into an overlay that sits over the menu
//! bar on every Space, including over full-screen apps.

use std::ffi::c_void;

use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject},
    ClassType, MainThreadMarker,
};
use objc2_foundation::NSString;
use objc2_app_kit::{NSPanel, NSScreen, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use super_notch_core::Rect;

/// Above the menu bar (`NSMainMenuWindowLevel` + 3) but below the screen saver.
const ABOVE_MENU_BAR: isize = 24 + 3;

/// # Safety
/// `ns_window` must be a live `NSWindow`, e.g. from Tauri's `ns_window()`.
unsafe fn window<'a>(ns_window: *mut c_void) -> &'a NSWindow {
    &*(ns_window as *const NSWindow)
}

extern "C" {
    fn object_setClass(object: *mut c_void, class: *const AnyClass) -> *const AnyClass;
}

/// Only a non-activating panel can join a full-screen app's Space; a plain
/// window stays on the desktop Space behind it. Tauri creates a window, so
/// its class is swapped for `NSPanel` (the window adds no instance variables
/// of its own, so the object layout is the same).
///
/// # Safety
/// See [`window`].
pub unsafe fn make_overlay(ns_window: *mut c_void, _mtm: MainThreadMarker) {
    object_setClass(ns_window, NSPanel::class());
    let w = window(ns_window);
    w.setStyleMask(w.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    w.setLevel(ABOVE_MENU_BAR);
    set_stationary(ns_window, false);
    w.setHasShadow(false);
    w.setMovable(false);
}

#[link(name = "QuartzCore", kind = "framework")]
extern "C" {}

/// `frame` (global points, origin top left) in Cocoa's coordinates.
fn cocoa_rect(frame: Rect, mtm: MainThreadMarker) -> Option<NSRect> {
    let main_height = NSScreen::screens(mtm).iter().next().map(|s| s.frame().size.height)?;
    Some(NSRect::new(
        NSPoint::new(frame.x, main_height - frame.y - frame.height),
        NSSize::new(frame.width, frame.height),
    ))
}

/// How the window behaves when Spaces change. Over a camera notch it is
/// `stationary`: it stays put while the desktop slides, like the hardware
/// notch it covers (otherwise a copy of the notch would slide in with the new
/// Space). A drawn notch is transient, moving with the Spaces. Neither is
/// left to Mission Control: notch.rs tucks the notch away itself.
///
/// # Safety
/// See [`window`].
pub unsafe fn set_stationary(ns_window: *mut c_void, stationary: bool) {
    let space = if stationary { NSWindowCollectionBehavior::Stationary } else { NSWindowCollectionBehavior::Transient };
    window(ns_window).setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | space
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
}

/// Moves the window to `frame` (global points, origin top left). Unlike
/// Tauri's `set_position`, this is not kept below the menu bar.
///
/// # Safety
/// See [`window`].
pub unsafe fn set_frame(ns_window: *mut c_void, frame: Rect, mtm: MainThreadMarker) {
    if let Some(rect) = cocoa_rect(frame, mtm) {
        window(ns_window).setFrame_display(rect, true);
    }
}

/// Slides the window to `frame` while fading it to `alpha`, animated by the
/// window server (Core Animation), so the page does not redraw a single
/// frame and the motion runs at the display's refresh rate. `ease_in`
/// accelerates (for leaving), otherwise it decelerates (for arriving).
///
/// # Safety
/// See [`window`].
pub unsafe fn animate(ns_window: *mut c_void, frame: Rect, alpha: f64, seconds: f64, ease_in: bool, mtm: MainThreadMarker) {
    let Some(rect) = cocoa_rect(frame, mtm) else { return };
    let (Some(context_class), Some(timing_class)) = (AnyClass::get(c"NSAnimationContext"), AnyClass::get(c"CAMediaTimingFunction"))
    else {
        set_frame(ns_window, frame, mtm);
        return;
    };
    let name = NSString::from_str(if ease_in { "easeIn" } else { "easeOut" });
    let timing: Retained<AnyObject> = msg_send![timing_class, functionWithName: &*name];
    let _: () = msg_send![context_class, beginGrouping];
    let context: Retained<AnyObject> = msg_send![context_class, currentContext];
    let _: () = msg_send![&*context, setDuration: seconds];
    let _: () = msg_send![&*context, setTimingFunction: &*timing];
    let animator: Retained<AnyObject> = msg_send![window(ns_window), animator];
    let _: () = msg_send![&*animator, setFrame: rect, display: true];
    let _: () = msg_send![&*animator, setAlphaValue: alpha];
    let _: () = msg_send![context_class, endGrouping];
}

/// Shows the window without activating the app; an accessory app's window
/// shown the usual way can stay behind until the app is activated.
///
/// # Safety
/// See [`window`].
pub unsafe fn show(ns_window: *mut c_void, _mtm: MainThreadMarker) {
    window(ns_window).orderFrontRegardless();
}


