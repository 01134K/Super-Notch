//! Permission to use the camera (for the Mirror widget), via AVFoundation.
//! The web view shows the camera itself; it only works once this is granted.

use std::sync::Mutex;

use block2::RcBlock;
use objc2::{msg_send, runtime::{AnyClass, Bool}};
use objc2_foundation::NSString;

#[link(name = "AVFoundation", kind = "framework")]
extern "C" {}

pub use crate::calendar::Access;

/// `AVMediaTypeVideo`.
const VIDEO: &str = "vide";
const NOT_DETERMINED: isize = 0;
const AUTHORIZED: isize = 3;

fn device_class() -> Option<&'static AnyClass> {
    AnyClass::get(c"AVCaptureDevice")
}

pub fn access() -> Access {
    let Some(class) = device_class() else { return Access::Denied };
    let status: isize = unsafe { msg_send![class, authorizationStatusForMediaType: &*NSString::from_str(VIDEO)] };
    match status {
        AUTHORIZED => Access::Granted,
        NOT_DETERMINED => Access::NotDetermined,
        _ => Access::Denied,
    }
}

/// Shows the permission prompt; `done` receives whether access was granted.
pub fn request(done: impl FnOnce(bool) + Send + 'static) {
    let Some(class) = device_class() else {
        done(false);
        return;
    };
    let done = Mutex::new(Some(done));
    let block = RcBlock::new(move |granted: Bool| {
        if let Some(done) = done.lock().unwrap_or_else(|e| e.into_inner()).take() {
            done(granted.as_bool());
        }
    });
    unsafe {
        let _: () = msg_send![class, requestAccessForMediaType: &*NSString::from_str(VIDEO), completionHandler: &*block];
    }
}
