//! Taps the Force Touch trackpad's haptic engine when the notch opens. Uses
//! `MultitouchSupport.framework`'s actuator API, which, unlike
//! `NSHapticFeedbackManager`, also works while another app is in front.
//! Trackpads without Force Touch are silently ignored.

use std::{
    ffi::c_void,
    sync::{Mutex, OnceLock},
};

use crate::dl::Library;

type ActuatorRef = *mut c_void;
type CreateDefaultFn = unsafe extern "C" fn() -> *mut c_void;
type GetDeviceIdFn = unsafe extern "C" fn(*mut c_void, *mut u64) -> i32;
type CreateFn = unsafe extern "C" fn(u64) -> ActuatorRef;
type OpenFn = unsafe extern "C" fn(ActuatorRef) -> i32;
type ActuateFn = unsafe extern "C" fn(ActuatorRef, i32, u32, f32, f32) -> i32;

/// Actuation pattern for a light tick (as used by HapticKey).
const WEAK: i32 = 3;

struct Api {
    create_default: CreateDefaultFn,
    get_device_id: GetDeviceIdFn,
    create: CreateFn,
    open: OpenFn,
    actuate: ActuateFn,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let lib = Library::open(
            c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport",
        )
        .ok()?;
        unsafe {
            Some(Api {
                create_default: lib.symbol(c"MTDeviceCreateDefault").ok()?,
                get_device_id: lib.symbol(c"MTDeviceGetDeviceID").ok()?,
                create: lib.symbol(c"MTActuatorCreateFromDeviceID").ok()?,
                open: lib.symbol(c"MTActuatorOpen").ok()?,
                actuate: lib.symbol(c"MTActuatorActuate").ok()?,
            })
        }
    })
    .as_ref()
}

/// Actuator of the default trackpad, opened once; 0 if it has none.
static ACTUATOR: Mutex<Option<usize>> = Mutex::new(None);

/// Plays a light tick on the built-in (or default) trackpad.
pub fn tick() -> bool {
    let Some(api) = api() else { return false };
    let mut actuator = ACTUATOR.lock().unwrap_or_else(|e| e.into_inner());
    let actuator = *actuator.get_or_insert_with(|| unsafe {
        let device = (api.create_default)();
        let mut id = 0u64;
        if device.is_null() || (api.get_device_id)(device, &mut id) != 0 {
            return 0;
        }
        let actuator = (api.create)(id);
        if actuator.is_null() || (api.open)(actuator) != 0 {
            return 0;
        }
        actuator as usize
    });
    actuator != 0 && unsafe { (api.actuate)(actuator as ActuatorRef, WEAK, 0, 0.0, 2.0) } == 0
}
