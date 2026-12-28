//! Media commands sent from the app's own process, used when the Now Playing
//! helper (see `crates/media-helper`) is not running. Sending commands, unlike
//! reading what plays, still works without Apple's entitlement.

use std::{ffi::c_void, sync::OnceLock};

use crate::dl::Library;

/// MRCommand values from MediaRemote.framework.
pub const PLAY: u32 = 0;
pub const PAUSE: u32 = 1;
pub const TOGGLE_PLAY_PAUSE: u32 = 2;
pub const NEXT_TRACK: u32 = 4;
pub const PREVIOUS_TRACK: u32 = 5;

type SendCommandFn = unsafe extern "C" fn(u32, *const c_void) -> bool;

/// Returns false if MediaRemote is unavailable or refused the command.
pub fn send_command(command: u32) -> bool {
    static SEND: OnceLock<Option<SendCommandFn>> = OnceLock::new();
    let send = SEND.get_or_init(|| {
        let lib = Library::open(c"/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote").ok()?;
        unsafe { lib.symbol(c"MRMediaRemoteSendCommand").ok() }
    });
    send.is_some_and(|send| unsafe { send(command, std::ptr::null()) })
}
