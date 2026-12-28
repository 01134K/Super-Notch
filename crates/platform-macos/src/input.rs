//! Pointer state, read straight from the window server. Polling needs no
//! permission, unlike an event tap.

use std::ffi::c_void;

use objc2_app_kit::{NSPasteboard, NSPasteboardNameDrag};

#[repr(C)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *mut c_void) -> CGPoint;
    fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}

const HID_SYSTEM_STATE: i32 = 1; // kCGEventSourceStateHIDSystemState

/// Pointer position in global display points, origin at the top left of the
/// main display.
pub fn cursor() -> (f64, f64) {
    unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return (0.0, 0.0);
        }
        let p = CGEventGetLocation(event);
        CFRelease(event);
        (p.x, p.y)
    }
}

pub fn left_button_down() -> bool {
    unsafe { CGEventSourceButtonState(HID_SYSTEM_STATE, 0) }
}

/// Changes every time any app starts a drag, so a change while the button
/// is held means something (usually files) is being dragged.
pub fn drag_change_count() -> isize {
    NSPasteboard::pasteboardWithName(unsafe { NSPasteboardNameDrag }).changeCount()
}
