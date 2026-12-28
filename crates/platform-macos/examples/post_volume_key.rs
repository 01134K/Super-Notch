//! Posts one volume-up and one volume-down key, to test the media key tap:
//! `cargo run -p super-notch-macos --example post_volume_key`

use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_core_graphics::{CGEvent, CGEventTapLocation};
use objc2_foundation::NSPoint;

fn key(code: isize) {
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
            (code << 16) | (state << 8),
            -1,
        );
        if let Some(cg) = event.and_then(|e| e.CGEvent()) {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&cg));
        }
    }
}

fn main() {
    let before = super_notch_macos::volume::get_volume();
    key(0);
    std::thread::sleep(std::time::Duration::from_millis(400));
    let up = super_notch_macos::volume::get_volume();
    key(1);
    std::thread::sleep(std::time::Duration::from_millis(400));
    println!("volume {before:?} → up {up:?} → down {:?}", super_notch_macos::volume::get_volume());
}
