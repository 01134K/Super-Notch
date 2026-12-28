//! Notices a Space-switching swipe the moment it starts, from the raw finger
//! positions of every trackpad (Apple's private `MultitouchSupport`). The
//! Dock takes these swipes before an event tap sees them, and macOS only
//! reports the Space change once it is done, too late to tuck the notch in.
//!
//! Struct layout follows the reverse-engineered headers used by MiddleClick
//! and OpenMultitouchSupport (as in Super-Touchpad).

use std::{
    ffi::c_void,
    os::raw::c_int,
    panic::{self, AssertUnwindSafe},
    slice,
    sync::{Mutex, OnceLock},
};

use core_foundation_sys::array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef};

use crate::dl::Library;

#[repr(C)]
#[derive(Clone, Copy)]
struct MtPoint {
    x: f32,
    y: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MtReadout {
    pos: MtPoint,
    vel: MtPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Finger {
    frame: c_int,
    timestamp: f64,
    identifier: c_int,
    state: c_int,
    finger_id: c_int,
    hand_id: c_int,
    /// 0..1, origin bottom-left.
    normalized: MtReadout,
    size: f32,
    zero1: c_int,
    angle: f32,
    major_axis: f32,
    minor_axis: f32,
    mm: MtReadout,
    zero2: [c_int; 2],
    unk2: f32,
}

const _: () = assert!(std::mem::size_of::<Finger>() == 96);

// MTTouchState: 3 = MakeTouch, 4 = Touching.
const STATE_MAKE_TOUCH: c_int = 3;
const STATE_TOUCHING: c_int = 4;
/// Spaces are switched with three or four fingers (System Settings).
const MIN_FINGERS: usize = 3;
/// Sideways travel of the fingers, as a fraction of the trackpad's width,
/// that makes a swipe.
const SWIPE_TRAVEL: f32 = 0.05;

type MtDeviceRef = *mut c_void;
type ContactCallback = extern "C" fn(MtDeviceRef, *const Finger, c_int, f64, c_int) -> c_int;
type CreateListFn = unsafe extern "C" fn() -> CFArrayRef;
type RegisterFn = unsafe extern "C" fn(MtDeviceRef, ContactCallback);
type StartFn = unsafe extern "C" fn(MtDeviceRef, c_int);

type Handler = Box<dyn Fn() + Send + Sync>;
static HANDLER: OnceLock<Handler> = OnceLock::new();
/// Where the fingers' centre was when enough of them touched down.
static START: Mutex<Option<(f32, f32)>> = Mutex::new(None);

/// Whether fingers that started at `start` and are now at `now` are swiping
/// sideways.
fn is_swipe(start: (f32, f32), now: (f32, f32)) -> bool {
    let (dx, dy) = ((now.0 - start.0).abs(), (now.1 - start.1).abs());
    dx >= SWIPE_TRAVEL && dx > dy
}

extern "C" fn on_contacts(_device: MtDeviceRef, fingers: *const Finger, count: c_int, _t: f64, _f: c_int) -> c_int {
    let fingers = if fingers.is_null() || count <= 0 { &[][..] } else { unsafe { slice::from_raw_parts(fingers, count as usize) } };
    let down: Vec<&Finger> = fingers.iter().filter(|f| matches!(f.state, STATE_MAKE_TOUCH | STATE_TOUCHING)).collect();
    let mut start = START.lock().unwrap_or_else(|e| e.into_inner());
    if down.len() < MIN_FINGERS {
        *start = None;
        return 0;
    }
    let n = down.len() as f32;
    let centre = (
        down.iter().map(|f| f.normalized.pos.x).sum::<f32>() / n,
        down.iter().map(|f| f.normalized.pos.y).sum::<f32>() / n,
    );
    let from = *start.get_or_insert(centre);
    drop(start);
    if is_swipe(from, centre) {
        if let Some(handler) = HANDLER.get() {
            // Never unwind across the C boundary.
            let _ = panic::catch_unwind(AssertUnwindSafe(handler));
        }
    }
    0
}

/// Calls `handler` (on a background thread, for every frame of the swipe)
/// while three or more fingers swipe sideways on any trackpad. Needs no
/// permission. Can only be called once.
pub fn start(handler: impl Fn() + Send + Sync + 'static) -> Result<(), String> {
    HANDLER.set(Box::new(handler)).map_err(|_| "swipes already started".to_string())?;
    let lib = Library::open(c"/System/Library/PrivateFrameworks/MultitouchSupport.framework/MultitouchSupport")?;
    unsafe {
        let create_list: CreateListFn = lib.symbol(c"MTDeviceCreateList")?;
        let register: RegisterFn = lib.symbol(c"MTRegisterContactFrameCallback")?;
        let start_device: StartFn = lib.symbol(c"MTDeviceStart")?;
        // The list is intentionally never released: devices must stay alive.
        let devices = create_list();
        if devices.is_null() {
            return Err("no trackpads".into());
        }
        for i in 0..CFArrayGetCount(devices) {
            let device = CFArrayGetValueAtIndex(devices, i) as MtDeviceRef;
            register(device, on_contacts);
            start_device(device, 0);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_swipe;

    #[test]
    fn sideways_travel_is_a_swipe() {
        assert!(is_swipe((0.5, 0.5), (0.44, 0.51)));
        assert!(is_swipe((0.5, 0.5), (0.58, 0.5)));
        assert!(!is_swipe((0.5, 0.5), (0.52, 0.5))); // too little
        assert!(!is_swipe((0.5, 0.5), (0.44, 0.40))); // mostly up: Mission Control
    }
}
