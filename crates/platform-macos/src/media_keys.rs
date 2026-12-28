//! An active event tap on the volume and brightness keys, so the notch can
//! show their level instead of the system HUD. A swallowed key never
//! reaches macOS, so the app then changes the volume or brightness itself.
//!
//! The same tap notices the shortcuts that switch Spaces (⌃ + arrow or
//! digit), which it lets through, so the notch can tuck in before the
//! desktop slides. (Trackpad swipes never reach a tap; see `swipes`.)
//!
//! Creating the tap needs the Accessibility permission; [`start`] keeps
//! retrying until it is granted.

use std::{
    ffi::c_void,
    ptr,
    sync::{
        atomic::{AtomicPtr, Ordering},
        OnceLock,
    },
    thread,
    time::Duration,
};

use core_foundation_sys::{
    base::kCFAllocatorDefault,
    runloop::{kCFRunLoopCommonModes, CFRunLoopAddSource, CFRunLoopGetMain},
};
use objc2_app_kit::NSEvent;
use objc2_core_graphics::CGEvent;

type EventRef = *mut c_void;
type MachPortRef = *mut c_void;
type TapCallback = extern "C" fn(*mut c_void, u32, EventRef, *mut c_void) -> EventRef;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> MachPortRef;
    fn CGEventTapEnable(tap: MachPortRef, enable: bool);
    fn CGEventGetFlags(event: EventRef) -> u64;
    fn CGEventGetIntegerValueField(event: EventRef, field: u32) -> i64;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: MachPortRef,
        order: isize,
    ) -> *mut c_void;
}

const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const TAP_DEFAULT: u32 = 0;
/// `NSEventTypeSystemDefined`, which carries media and other aux keys.
const SYSTEM_DEFINED: u32 = 14;
const KEY_DOWN: u32 = 10;
const KEYCODE_FIELD: u32 = 9; // kCGKeyboardEventKeycode
/// With Control: left and right arrows and the number row 1–9, 0 switch
/// Spaces; up and down open Mission Control and App Exposé.
const SPACE_KEYS: [i64; 12] = [123, 124, 18, 19, 20, 21, 23, 22, 26, 28, 25, 29];
const OVERVIEW_KEYS: [i64; 2] = [125, 126];
/// The Mission Control key (F3 on Mac keyboards), alone.
const MISSION_CONTROL_KEY: i64 = 160;
const CONTROL: u64 = 0x0004_0000;
const COMMAND_OR_OPTION: u64 = 0x0010_0000 | 0x0008_0000;
/// `NSSystemDefined` subtype for aux control buttons.
const AUX_CONTROL_BUTTONS: i16 = 8;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

// NX_KEYTYPE_* from IOKit/hidsystem/ev_keymap.h.
const NX_KEYTYPE_SOUND_UP: isize = 0;
const NX_KEYTYPE_SOUND_DOWN: isize = 1;
const NX_KEYTYPE_BRIGHTNESS_UP: isize = 2;
const NX_KEYTYPE_BRIGHTNESS_DOWN: isize = 3;
const NX_KEYTYPE_MUTE: isize = 7;

const SHIFT: u64 = 0x0002_0000;
const OPTION: u64 = 0x0008_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKey {
    VolumeUp,
    VolumeDown,
    Mute,
    BrightnessUp,
    BrightnessDown,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub key: MediaKey,
    /// Pressed (or repeating); false when released.
    pub down: bool,
    /// ⇧⌥ held: change in quarter steps, like macOS.
    pub fine: bool,
}

type Handler = Box<dyn Fn(KeyEvent) -> bool + Send + Sync>;

static TAP: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
static HANDLER: OnceLock<Handler> = OnceLock::new();
static ON_SPACE_KEY: OnceLock<Box<dyn Fn(SpaceKey) + Send + Sync>> = OnceLock::new();

/// A shortcut that makes the desktop slide or zoom out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceKey {
    /// To another Space.
    Switch,
    /// Mission Control or App Exposé.
    Overview,
}

/// Calls `f` (on the main thread) when a Space or Mission Control shortcut
/// is pressed.
pub fn on_space_key(f: impl Fn(SpaceKey) + Send + Sync + 'static) {
    let _ = ON_SPACE_KEY.set(Box::new(f));
}

/// Whether the event tap is installed (i.e. Accessibility was granted).
pub fn is_active() -> bool {
    !TAP.load(Ordering::SeqCst).is_null()
}

/// Installs the tap, retrying every 2 s (on a thread of its own) until the
/// Accessibility permission allows it. The tap itself runs on the main
/// thread: AppKit has to read the events there (making an NSEvent out of a
/// Caps Lock press, which switches the input language, aborts the app on
/// any other thread). `handler` runs for every press,
/// repeat and release and returns whether to swallow the key; it should
/// swallow a release exactly when it swallowed the press, so apps never see
/// half a key press.
pub fn start(handler: impl Fn(KeyEvent) -> bool + Send + Sync + 'static) {
    if HANDLER.set(Box::new(handler)).is_err() {
        return;
    }
    thread::spawn(|| loop {
        let tap = unsafe {
            CGEventTapCreate(
                SESSION_EVENT_TAP,
                HEAD_INSERT,
                TAP_DEFAULT,
                1 << SYSTEM_DEFINED | 1 << KEY_DOWN,
                callback,
                ptr::null_mut(),
            )
        };
        if tap.is_null() {
            thread::sleep(Duration::from_secs(2));
            continue;
        }
        TAP.store(tap, Ordering::SeqCst);
        eprintln!("media keys: tap installed");
        unsafe {
            let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0);
            CFRunLoopAddSource(CFRunLoopGetMain(), source.cast(), kCFRunLoopCommonModes);
            CGEventTapEnable(tap, true);
        }
        return;
    });
}

fn decode(event: EventRef) -> Option<(MediaKey, bool)> {
    let cg = unsafe { &*(event as *const CGEvent) };
    let ns = NSEvent::eventWithCGEvent(cg)?;
    if ns.subtype().0 != AUX_CONTROL_BUTTONS {
        return None;
    }
    let data = ns.data1();
    let key = match (data & 0xFFFF_0000) >> 16 {
        NX_KEYTYPE_SOUND_UP => MediaKey::VolumeUp,
        NX_KEYTYPE_SOUND_DOWN => MediaKey::VolumeDown,
        NX_KEYTYPE_MUTE => MediaKey::Mute,
        NX_KEYTYPE_BRIGHTNESS_UP => MediaKey::BrightnessUp,
        NX_KEYTYPE_BRIGHTNESS_DOWN => MediaKey::BrightnessDown,
        _ => return None,
    };
    let down = (data & 0xFF00) >> 8 == 0xA;
    Some((key, down))
}

extern "C" fn callback(_proxy: *mut c_void, kind: u32, event: EventRef, _: *mut c_void) -> EventRef {
    if kind == TAP_DISABLED_BY_TIMEOUT || kind == TAP_DISABLED_BY_USER_INPUT {
        let tap = TAP.load(Ordering::SeqCst);
        if !tap.is_null() {
            unsafe { CGEventTapEnable(tap, true) };
        }
        return event;
    }
    if kind == KEY_DOWN {
        let flags = unsafe { CGEventGetFlags(event) };
        let key = unsafe { CGEventGetIntegerValueField(event, KEYCODE_FIELD) };
        let control = flags & CONTROL != 0 && flags & COMMAND_OR_OPTION == 0;
        let space_key = if control && SPACE_KEYS.contains(&key) {
            Some(SpaceKey::Switch)
        } else if (control && OVERVIEW_KEYS.contains(&key)) || key == MISSION_CONTROL_KEY {
            Some(SpaceKey::Overview)
        } else {
            None
        };
        if let (Some(space_key), Some(f)) = (space_key, ON_SPACE_KEY.get()) {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(space_key)));
        }
        return event;
    }
    if kind != SYSTEM_DEFINED {
        return event;
    }
    let Some((key, down)) = decode(event) else {
        return event;
    };
    let Some(handler) = HANDLER.get() else {
        return event;
    };
    let flags = unsafe { CGEventGetFlags(event) };
    let press = KeyEvent { key, down, fine: flags & (SHIFT | OPTION) == SHIFT | OPTION };
    // Never let a panic unwind into CoreGraphics.
    let swallow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handler(press))).unwrap_or(false);
    if swallow { ptr::null_mut() } else { event }
}
