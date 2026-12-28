//! Clicks at a global point, like a real mouse: `click <x> <y>`. For testing
//! the UI.

use std::{ffi::c_void, thread, time::Duration};

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreateMouseEvent(source: *const c_void, kind: u32, at: CGPoint, button: u32) -> *mut c_void;
    fn CGEventPost(tap: u32, event: *mut c_void);
}

fn main() {
    let args: Vec<f64> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let at = CGPoint { x: args[0], y: args[1] };
    unsafe {
        for kind in [5, 1, 2] {
            // moved, left down, left up
            CGEventPost(0, CGEventCreateMouseEvent(std::ptr::null(), kind, at, 0));
            thread::sleep(Duration::from_millis(80));
        }
    }
}
