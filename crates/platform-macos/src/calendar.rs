//! Upcoming events from the Calendar app via EventKit. EventKit is called
//! through the Objective-C runtime, so no extra binding crate is needed.
//! Asking for access shows the Calendar permission prompt
//! (`NSCalendarsFullAccessUsageDescription`).

use std::sync::{Mutex, OnceLock};

use block2::RcBlock;
use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Bool},
};
use objc2_app_kit::{NSColor, NSColorSpace};
use objc2_foundation::{NSArray, NSDate, NSError, NSString};

#[link(name = "EventKit", kind = "framework")]
extern "C" {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Granted,
    Denied,
    NotDetermined,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub title: String,
    /// Seconds since 1970.
    pub start: f64,
    pub end: f64,
    pub all_day: bool,
    pub calendar: String,
    /// `#rrggbb`
    pub color: String,
}

const ENTITY_EVENT: isize = 0; // EKEntityTypeEvent
// EKAuthorizationStatus
const NOT_DETERMINED: isize = 0;
const FULL_ACCESS: isize = 3;

fn class() -> Option<&'static AnyClass> {
    AnyClass::get(c"EKEventStore")
}

/// The app's event store, created once (it is expensive and thread-safe).
struct Store(Retained<AnyObject>);
unsafe impl Send for Store {}
unsafe impl Sync for Store {}

fn store() -> Option<&'static AnyObject> {
    static STORE: OnceLock<Option<Store>> = OnceLock::new();
    STORE
        .get_or_init(|| {
            let class = class()?;
            let store: Retained<AnyObject> = unsafe { msg_send![class, new] };
            Some(Store(store))
        })
        .as_ref()
        .map(|s| &*s.0)
}

pub fn access() -> Access {
    let Some(class) = class() else { return Access::Denied };
    let status: isize = unsafe { msg_send![class, authorizationStatusForEntityType: ENTITY_EVENT] };
    match status {
        FULL_ACCESS => Access::Granted,
        NOT_DETERMINED => Access::NotDetermined,
        _ => Access::Denied,
    }
}

/// Shows the permission prompt; `done` receives whether access was granted.
pub fn request(done: impl FnOnce(bool) + Send + 'static) {
    let Some(store) = store() else {
        done(false);
        return;
    };
    let done = Mutex::new(Some(done));
    let block = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
        if let Some(done) = done.lock().unwrap_or_else(|e| e.into_inner()).take() {
            done(granted.as_bool());
        }
    });
    let sel = objc2::sel!(requestFullAccessToEventsWithCompletion:);
    let responds: bool = unsafe { msg_send![store, respondsToSelector: sel] };
    unsafe {
        if responds {
            let _: () = msg_send![store, requestFullAccessToEventsWithCompletion: &*block];
        } else {
            let _: () = msg_send![store, requestAccessToEntityType: ENTITY_EVENT, completion: &*block];
        }
    }
}

fn hex(color: Option<Retained<NSColor>>) -> String {
    let rgb = color.and_then(|c| c.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()));
    let Some(c) = rgb else { return "#8e8e93".into() };
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(c.redComponent()), byte(c.greenComponent()), byte(c.blueComponent()))
}

/// Events that have not ended yet, from now until `until` (seconds since
/// 1970), soonest first. Empty without access.
pub fn upcoming(now: f64, until: f64, limit: usize) -> Vec<Event> {
    if access() != Access::Granted {
        return Vec::new();
    }
    let Some(store) = store() else { return Vec::new() };
    let start = NSDate::dateWithTimeIntervalSince1970(now);
    let end = NSDate::dateWithTimeIntervalSince1970(until);
    let none: Option<&NSArray<AnyObject>> = None;
    let events: Option<Retained<NSArray<AnyObject>>> = unsafe {
        let predicate: Retained<AnyObject> =
            msg_send![store, predicateForEventsWithStartDate: &*start, endDate: &*end, calendars: none];
        msg_send![store, eventsMatchingPredicate: &*predicate]
    };
    let mut events: Vec<Event> = events
        .map(|list| list.to_vec())
        .unwrap_or_default()
        .iter()
        .filter_map(|e| unsafe {
            let title: Option<Retained<NSString>> = msg_send![&**e, title];
            let start: Retained<NSDate> = msg_send![&**e, startDate];
            let end: Retained<NSDate> = msg_send![&**e, endDate];
            let all_day: bool = msg_send![&**e, isAllDay];
            let calendar: Option<Retained<AnyObject>> = msg_send![&**e, calendar];
            let (calendar, color) = match calendar {
                Some(c) => {
                    let name: Option<Retained<NSString>> = msg_send![&*c, title];
                    let color: Option<Retained<NSColor>> = msg_send![&*c, color];
                    (name.map(|n| n.to_string()).unwrap_or_default(), hex(color))
                }
                None => (String::new(), hex(None)),
            };
            Some(Event {
                title: title.map(|t| t.to_string()).unwrap_or_default(),
                start: start.timeIntervalSince1970(),
                end: end.timeIntervalSince1970(),
                all_day,
                calendar,
                color,
            })
        })
        .filter(|e| e.end > now)
        .collect();
    // All-day events first, then by start time.
    events.sort_by(|a, b| b.all_day.cmp(&a.all_day).then(a.start.total_cmp(&b.start)));
    events.truncate(limit);
    events
}
