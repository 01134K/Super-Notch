//! Notices a Space-switching or Mission Control swipe the moment it starts,
//! from the raw finger positions of every trackpad (Apple's private
//! `MultitouchSupport`). The Dock takes these swipes before an event tap sees
//! them, and macOS only reports the Space change once it is done, too late to
//! tuck the notch in. Only the finger counts the trackpad settings give these
//! gestures count, so a three-finger drag is not taken for one.
//!
//! Struct layout follows the reverse-engineered headers used by MiddleClick
//! and OpenMultitouchSupport (as in Super-Touchpad).

use std::{
    ffi::c_void,
    os::raw::c_int,
    panic::{self, AssertUnwindSafe},
    slice,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use core_foundation::{
    base::{CFType, TCFType},
    boolean::CFBoolean,
    number::CFNumber,
    string::{CFString, CFStringRef},
};
use core_foundation_sys::{
    array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef},
    base::CFTypeRef,
};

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

/// A swipe with three or more fingers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swipe {
    /// Switches Spaces.
    Sideways,
    /// Opens or closes Mission Control (up) or App Exposé (down).
    Vertical,
}

type Handler = Box<dyn Fn(Swipe) + Send + Sync>;
static HANDLER: OnceLock<Handler> = OnceLock::new();

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFPreferencesCopyAppValue(key: CFStringRef, app: CFStringRef) -> CFTypeRef;
    fn CFPreferencesAppSynchronize(app: CFStringRef) -> u8;
}

/// Which finger counts the trackpad settings give the gestures, for three
/// fingers and for four (System Settings → Trackpad → More Gestures).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Gestures {
    sideways: [bool; 2],
    vertical: [bool; 2],
}

impl Gestures {
    /// Whether `fingers` swiping as `swipe` is one of the gestures.
    fn takes(&self, swipe: Swipe, fingers: usize) -> bool {
        let by_count = match swipe {
            Swipe::Sideways => self.sideways,
            Swipe::Vertical => self.vertical,
        };
        match fingers {
            3 => by_count[0],
            n => n >= 4 && by_count[1],
        }
    }
}

/// Built-in trackpads and Magic Trackpads keep their settings apart; a
/// gesture on in either counts.
const TRACKPAD_DOMAINS: [&str; 2] = ["com.apple.AppleMultitouchTrackpad", "com.apple.driver.AppleBluetoothMultitouch.trackpad"];

fn read_gestures() -> Gestures {
    let value = |key: &str| -> Vec<i64> {
        TRACKPAD_DOMAINS.iter().map(|domain| unsafe {
            let domain = CFString::new(domain);
            CFPreferencesAppSynchronize(domain.as_concrete_TypeRef());
            let v = CFPreferencesCopyAppValue(CFString::new(key).as_concrete_TypeRef(), domain.as_concrete_TypeRef());
            if v.is_null() {
                return 0;
            }
            // A number, or a boolean when set as one.
            let v = CFType::wrap_under_create_rule(v);
            if let Some(n) = v.downcast::<CFNumber>() {
                n.to_i64().unwrap_or(0)
            } else {
                v.downcast::<CFBoolean>().map_or(0, |b| bool::from(b) as i64)
            }
        })
        .collect()
    };
    // 2: switches Spaces (sideways) or opens Mission Control (up).
    let on = |key: &str| value(key).contains(&2);
    // Three-finger drag takes three fingers for itself.
    let three_free = value("TrackpadThreeFingerDrag").iter().all(|&v| v == 0);
    Gestures {
        sideways: [three_free && on("TrackpadThreeFingerHorizSwipeGesture"), on("TrackpadFourFingerHorizSwipeGesture")],
        vertical: [three_free && on("TrackpadThreeFingerVertSwipeGesture"), on("TrackpadFourFingerVertSwipeGesture")],
    }
}

/// The settings, read again at most this often (when fingers touch down),
/// to follow changes in System Settings.
const GESTURES_FRESH: Duration = Duration::from_secs(3);
static GESTURES: Mutex<Option<(Gestures, Instant)>> = Mutex::new(None);

fn gestures() -> Gestures {
    let mut cached = GESTURES.lock().unwrap_or_else(|e| e.into_inner());
    match *cached {
        Some((g, at)) if at.elapsed() < GESTURES_FRESH => g,
        _ => {
            let g = read_gestures();
            *cached = Some((g, Instant::now()));
            g
        }
    }
}
/// Where the fingers' centre was when enough of them touched down.
static START: Mutex<Option<(f32, f32)>> = Mutex::new(None);

/// How fingers that started at `start` and are now at `now` are swiping,
/// once they have travelled far enough.
fn swipe(start: (f32, f32), now: (f32, f32)) -> Option<Swipe> {
    let (dx, dy) = ((now.0 - start.0).abs(), (now.1 - start.1).abs());
    if dx >= SWIPE_TRAVEL && dx > dy {
        Some(Swipe::Sideways)
    } else if dy >= SWIPE_TRAVEL && dy > dx {
        Some(Swipe::Vertical)
    } else {
        None
    }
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
    let touched_down = start.is_none();
    let from = *start.get_or_insert(centre);
    drop(start);
    if touched_down {
        // Read the settings now, not while the fingers move.
        gestures();
    }
    let swipe = swipe(from, centre).filter(|&s| gestures().takes(s, down.len()));
    if let (Some(swipe), Some(handler)) = (swipe, HANDLER.get()) {
        // Never unwind across the C boundary.
        let _ = panic::catch_unwind(AssertUnwindSafe(|| handler(swipe)));
    }
    0
}

/// Calls `handler` (on a background thread, for every frame of the swipe)
/// while three or more fingers swipe on any trackpad. Needs no permission.
/// Can only be called once.
pub fn start(handler: impl Fn(Swipe) + Send + Sync + 'static) -> Result<(), String> {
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
    use super::{swipe, Gestures, Swipe};

    #[test]
    fn only_the_set_finger_counts_take_a_swipe() {
        // Three-finger drag on: only four fingers switch Spaces.
        let g = Gestures { sideways: [false, true], vertical: [false, true] };
        assert!(!g.takes(Swipe::Sideways, 3));
        assert!(g.takes(Swipe::Sideways, 4));
        assert!(g.takes(Swipe::Vertical, 5));
        let g = Gestures { sideways: [true, false], vertical: [true, true] };
        assert!(g.takes(Swipe::Sideways, 3));
        assert!(!g.takes(Swipe::Sideways, 4));
    }

    #[test]
    fn swipes_by_direction() {
        assert_eq!(swipe((0.5, 0.5), (0.44, 0.51)), Some(Swipe::Sideways));
        assert_eq!(swipe((0.5, 0.5), (0.58, 0.5)), Some(Swipe::Sideways));
        assert_eq!(swipe((0.5, 0.5), (0.52, 0.5)), None); // too little
        assert_eq!(swipe((0.5, 0.5), (0.44, 0.40)), Some(Swipe::Vertical)); // mostly up: Mission Control
        assert_eq!(swipe((0.5, 0.5), (0.51, 0.56)), Some(Swipe::Vertical));
    }
}
