//! Brightness of the built-in display via Apple's private `DisplayServices`
//! (the same path the brightness keys take).

use std::sync::OnceLock;

use crate::dl::Library;

type DisplayId = u32;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGGetOnlineDisplayList(max: u32, displays: *mut DisplayId, count: *mut u32) -> i32;
    fn CGDisplayIsBuiltin(display: DisplayId) -> u32;
}

type GetFn = unsafe extern "C" fn(DisplayId, *mut f32) -> i32;
type SetFn = unsafe extern "C" fn(DisplayId, f32) -> i32;

struct DisplayServices {
    get: GetFn,
    set: SetFn,
}

fn display_services() -> Option<&'static DisplayServices> {
    static DS: OnceLock<Option<DisplayServices>> = OnceLock::new();
    DS.get_or_init(|| {
        let lib = Library::open(
            c"/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices",
        )
        .ok()?;
        unsafe {
            Some(DisplayServices {
                get: lib.symbol(c"DisplayServicesGetBrightness").ok()?,
                set: lib.symbol(c"DisplayServicesSetBrightness").ok()?,
            })
        }
    })
    .as_ref()
}

fn builtin_display() -> Option<DisplayId> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    if unsafe { CGGetOnlineDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) } != 0 {
        return None;
    }
    ids[..count as usize].iter().copied().find(|&id| unsafe { CGDisplayIsBuiltin(id) != 0 })
}

/// Built-in display brightness `0.0..=1.0`, or `None` without one (e.g. a
/// closed MacBook on an external monitor).
pub fn get() -> Option<f32> {
    let ds = display_services()?;
    let id = builtin_display()?;
    let mut value = 0.0f32;
    (unsafe { (ds.get)(id, &mut value) } == 0).then_some(value)
}

/// Sets the built-in display brightness. Returns whether it worked.
pub fn set(value: f32) -> bool {
    let (Some(ds), Some(id)) = (display_services(), builtin_display()) else {
        return false;
    };
    unsafe { (ds.set)(id, value.clamp(0.0, 1.0)) == 0 }
}
