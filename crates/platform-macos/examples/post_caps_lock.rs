//! Posts Caps Lock twice as the system-defined key event macOS sends (it
//! switches the input language, so twice leaves it as it was), to check the
//! media key tap survives it: `cargo run -p super-notch-macos --example post_caps_lock`

use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_core_graphics::{CGEvent, CGEventTapLocation};
use objc2_foundation::NSPoint;

const NX_KEYTYPE_CAPS_LOCK: isize = 4;

fn main() {
    for _ in 0..2 {
        for down in [true, false] {
            let state: isize = if down { 0xa } else { 0xb };
            let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
                NSEventType::SystemDefined,
                NSPoint::new(0.0, 0.0),
                NSEventModifierFlags(if down { 0xa00 } else { 0xb00 }),
                0.0,
                0,
                None,
                8,
                (NX_KEYTYPE_CAPS_LOCK << 16) | (state << 8),
                -1,
            );
            if let Some(cg) = event.and_then(|e| e.CGEvent()) {
                CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&cg));
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
}
