//! Now Playing reader, run inside `/usr/bin/perl`.
//!
//! Since macOS 15.4, MediaRemote only tells Apple-signed processes what is
//! playing. `/usr/bin/perl` is one of them and can load this library, so the
//! app runs
//!
//! ```text
//! /usr/bin/perl -e '<loader>' media-helper.dylib
//! ```
//!
//! and the loader calls [`super_notch_media_stream`]. It prints one JSON
//! object per line on stdout whenever something changes and reads commands
//! from stdin (`cmd <MRCommand>`, `seek <seconds>`).
//!
//! The library has no dependencies, so `src-tauri/build.rs` can compile it
//! with plain `rustc` for both architectures; it uses only the C APIs of
//! CoreFoundation (NSDictionary and friends are toll-free bridged) and
//! hand-made global blocks.

use std::{
    ffi::{c_char, c_void, CStr},
    io::{BufRead, Write},
    sync::{mpsc, Mutex},
    thread,
    time::Duration,
};

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFDictionaryRef = *const c_void;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(alloc: CFTypeRef, s: *const c_char, encoding: u32) -> CFStringRef;
    fn CFStringGetCString(s: CFStringRef, buf: *mut c_char, size: isize, encoding: u32) -> bool;
    fn CFStringGetTypeID() -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFDataGetTypeID() -> usize;
    fn CFDateGetTypeID() -> usize;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFDictionaryGetValue(dict: CFDictionaryRef, key: CFTypeRef) -> CFTypeRef;
    fn CFNumberGetValue(number: CFTypeRef, kind: isize, value: *mut c_void) -> bool;
    fn CFDataGetLength(data: CFTypeRef) -> isize;
    fn CFDataGetBytePtr(data: CFTypeRef) -> *const u8;
    fn CFDateGetAbsoluteTime(date: CFTypeRef) -> f64;
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRetain(cf: CFTypeRef) -> CFTypeRef;
    fn CFRelease(cf: CFTypeRef);
}

extern "C" {
    fn dlopen(path: *const c_char, mode: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dispatch_get_global_queue(identifier: isize, flags: usize) -> *mut c_void;
    static _NSConcreteGlobalBlock: [*const c_void; 32];
}

const UTF8: u32 = 0x0800_0100;
const NUMBER_DOUBLE: isize = 13; // kCFNumberDoubleType

// ---- Blocks ---------------------------------------------------------------
// MediaRemote takes Objective-C blocks. A global block (no captured
// variables) is a static struct; its results go through statics instead.

#[repr(C)]
struct BlockDescriptor {
    reserved: usize,
    size: usize,
}

#[repr(C)]
struct Block<F> {
    isa: *const c_void,
    flags: i32,
    reserved: i32,
    invoke: F,
    descriptor: *const BlockDescriptor,
}

// The blocks are immutable statics shared with MediaRemote's queue.
unsafe impl<F> Sync for Block<F> {}

const BLOCK_IS_GLOBAL: i32 = 1 << 28;
static DESCRIPTOR: BlockDescriptor = BlockDescriptor { reserved: 0, size: std::mem::size_of::<Block<usize>>() };

macro_rules! global_block {
    ($name:ident, $arg:ty, $body:expr) => {
        static $name: Block<extern "C" fn(*const c_void, $arg)> = Block {
            isa: unsafe { &_NSConcreteGlobalBlock as *const _ as *const c_void },
            flags: BLOCK_IS_GLOBAL,
            reserved: 0,
            invoke: {
                extern "C" fn invoke(_block: *const c_void, arg: $arg) {
                    #[allow(clippy::redundant_closure_call)]
                    ($body)(arg)
                }
                invoke
            },
            descriptor: &DESCRIPTOR,
        };
    };
}

/// Owned CoreFoundation object, sent from MediaRemote's queue.
struct Owned(CFTypeRef);
unsafe impl Send for Owned {}
impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) };
        }
    }
}

static INFO_TX: Mutex<Option<mpsc::Sender<Owned>>> = Mutex::new(None);
static PLAYING_TX: Mutex<Option<mpsc::Sender<bool>>> = Mutex::new(None);
static CLIENT_TX: Mutex<Option<mpsc::Sender<Option<String>>>> = Mutex::new(None);

fn send<T>(tx: &Mutex<Option<mpsc::Sender<T>>>, value: T) {
    if let Some(tx) = tx.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.send(value);
    }
}

global_block!(INFO_BLOCK, CFDictionaryRef, |dict: CFDictionaryRef| {
    let owned = if dict.is_null() { Owned(dict) } else { Owned(unsafe { CFRetain(dict) }) };
    send(&INFO_TX, owned);
});
global_block!(PLAYING_BLOCK, u8, |playing: u8| send(&PLAYING_TX, playing != 0));
global_block!(CLIENT_BLOCK, CFTypeRef, |client: CFTypeRef| {
    let bundle = media_remote().and_then(|mr| {
        if client.is_null() {
            return None;
        }
        // Web players report the browser as their parent app.
        let parent = unsafe { (mr.parent_bundle_id)(client) };
        let own = unsafe { (mr.bundle_id)(client) };
        string(if parent.is_null() { own } else { parent })
    });
    send(&CLIENT_TX, bundle);
});

// ---- MediaRemote ----------------------------------------------------------

type GetFn<B> = unsafe extern "C" fn(*mut c_void, *const B);
type InfoBlock = Block<extern "C" fn(*const c_void, CFDictionaryRef)>;
type PlayingBlock = Block<extern "C" fn(*const c_void, u8)>;
type ClientBlock = Block<extern "C" fn(*const c_void, CFTypeRef)>;

struct MediaRemote {
    get_info: GetFn<InfoBlock>,
    get_playing: GetFn<PlayingBlock>,
    get_client: GetFn<ClientBlock>,
    bundle_id: unsafe extern "C" fn(CFTypeRef) -> CFStringRef,
    parent_bundle_id: unsafe extern "C" fn(CFTypeRef) -> CFStringRef,
    send_command: unsafe extern "C" fn(u32, CFTypeRef) -> bool,
    set_elapsed: unsafe extern "C" fn(f64),
}

fn media_remote() -> Option<&'static MediaRemote> {
    static MR: std::sync::OnceLock<Option<MediaRemote>> = std::sync::OnceLock::new();
    MR.get_or_init(|| unsafe {
        let lib = dlopen(c"/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote".as_ptr(), 2);
        if lib.is_null() {
            return None;
        }
        let sym = |name: &CStr| {
            let p = dlsym(lib, name.as_ptr());
            (!p.is_null()).then_some(p)
        };
        Some(MediaRemote {
            get_info: std::mem::transmute::<*mut c_void, _>(sym(c"MRMediaRemoteGetNowPlayingInfo")?),
            get_playing: std::mem::transmute::<*mut c_void, _>(sym(c"MRMediaRemoteGetNowPlayingApplicationIsPlaying")?),
            get_client: std::mem::transmute::<*mut c_void, _>(sym(c"MRMediaRemoteGetNowPlayingClient")?),
            bundle_id: std::mem::transmute::<*mut c_void, _>(sym(c"MRNowPlayingClientGetBundleIdentifier")?),
            parent_bundle_id: std::mem::transmute::<*mut c_void, _>(sym(c"MRNowPlayingClientGetParentAppBundleIdentifier")?),
            send_command: std::mem::transmute::<*mut c_void, _>(sym(c"MRMediaRemoteSendCommand")?),
            set_elapsed: std::mem::transmute::<*mut c_void, _>(sym(c"MRMediaRemoteSetElapsedTime")?),
        })
    })
    .as_ref()
}

// ---- CoreFoundation helpers ------------------------------------------------

fn string(s: CFStringRef) -> Option<String> {
    if s.is_null() || unsafe { CFGetTypeID(s) != CFStringGetTypeID() } {
        return None;
    }
    let mut buf = vec![0 as c_char; 4096];
    unsafe { CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) }
        .then(|| unsafe { CStr::from_ptr(buf.as_ptr()) }.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
}

struct Info(CFDictionaryRef);

impl Info {
    fn get(&self, key: &CStr) -> CFTypeRef {
        unsafe {
            let k = CFStringCreateWithCString(std::ptr::null(), key.as_ptr(), UTF8);
            let v = CFDictionaryGetValue(self.0, k);
            CFRelease(k);
            v
        }
    }

    fn text(&self, key: &CStr) -> Option<String> {
        string(self.get(key))
    }

    fn number(&self, key: &CStr) -> Option<f64> {
        let v = self.get(key);
        if v.is_null() || unsafe { CFGetTypeID(v) != CFNumberGetTypeID() } {
            return None;
        }
        let mut out = 0f64;
        unsafe { CFNumberGetValue(v, NUMBER_DOUBLE, &mut out as *mut f64 as *mut c_void) }.then_some(out)
    }

    fn date(&self, key: &CStr) -> Option<f64> {
        let v = self.get(key);
        (!v.is_null() && unsafe { CFGetTypeID(v) == CFDateGetTypeID() }).then(|| unsafe { CFDateGetAbsoluteTime(v) })
    }

    fn data(&self, key: &CStr) -> Option<&[u8]> {
        let v = self.get(key);
        if v.is_null() || unsafe { CFGetTypeID(v) != CFDataGetTypeID() } {
            return None;
        }
        let len = unsafe { CFDataGetLength(v) } as usize;
        (len > 0).then(|| unsafe { std::slice::from_raw_parts(CFDataGetBytePtr(v), len) })
    }
}

// ---- Snapshot and JSON -------------------------------------------------------

#[derive(PartialEq, Default)]
struct Snapshot {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    bundle: Option<String>,
    duration: f64,
    /// Elapsed seconds, rounded to whole seconds so playback alone does not
    /// count as a change more than once a second.
    elapsed: i64,
    playing: bool,
    artwork_id: u64,
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3))
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { ABC[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

fn json_string(s: &Option<String>) -> String {
    let Some(s) = s else { return "null".into() };
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn wait<T>(rx: &mpsc::Receiver<T>) -> Option<T> {
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

/// Reads stdin commands until the app closes the pipe.
fn read_commands(mr: &'static MediaRemote) {
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let mut parts = line.split_whitespace();
        match (parts.next(), parts.next()) {
            (Some("cmd"), Some(n)) => {
                if let Ok(n) = n.parse() {
                    unsafe { (mr.send_command)(n, std::ptr::null()) };
                }
            }
            (Some("seek"), Some(s)) => {
                if let Ok(s) = s.parse::<f64>() {
                    unsafe { (mr.set_elapsed)(s.max(0.0)) };
                }
            }
            _ => {}
        }
    }
    std::process::exit(0);
}

/// Entry point, installed by perl as an XSUB (its two arguments are perl's
/// interpreter and CV, which are not needed). Never returns.
#[no_mangle]
pub extern "C" fn super_notch_media_stream(_perl: *mut c_void, _cv: *mut c_void) {
    let Some(mr) = media_remote() else {
        println!(r#"{{"error":"MediaRemote is not available"}}"#);
        std::process::exit(1);
    };
    let (info_tx, info_rx) = mpsc::channel();
    let (playing_tx, playing_rx) = mpsc::channel();
    let (client_tx, client_rx) = mpsc::channel();
    *INFO_TX.lock().unwrap() = Some(info_tx);
    *PLAYING_TX.lock().unwrap() = Some(playing_tx);
    *CLIENT_TX.lock().unwrap() = Some(client_tx);
    thread::spawn(move || read_commands(mr));

    let queue = unsafe { dispatch_get_global_queue(0, 0) };
    let mut last = None;
    let mut stdout = std::io::stdout().lock();
    loop {
        unsafe { (mr.get_info)(queue, &INFO_BLOCK) };
        let info = wait(&info_rx);
        unsafe { (mr.get_playing)(queue, &PLAYING_BLOCK) };
        let playing = wait(&playing_rx).unwrap_or(false);
        unsafe { (mr.get_client)(queue, &CLIENT_BLOCK) };
        let bundle = wait(&client_rx).flatten();

        let (snapshot, artwork, rate, elapsed) = match info.as_ref().filter(|i| !i.0.is_null()) {
            Some(Owned(dict)) => {
                let i = Info(*dict);
                let rate = i.number(c"kMRMediaRemoteNowPlayingInfoPlaybackRate").unwrap_or(0.0);
                let mut elapsed = i.number(c"kMRMediaRemoteNowPlayingInfoElapsedTime").unwrap_or(0.0);
                // Elapsed time is as of the timestamp; bring it up to now.
                if let Some(ts) = i.date(c"kMRMediaRemoteNowPlayingInfoTimestamp") {
                    if playing {
                        elapsed += (unsafe { CFAbsoluteTimeGetCurrent() } - ts) * rate.max(0.0);
                    }
                }
                let artwork = i.data(c"kMRMediaRemoteNowPlayingInfoArtworkData");
                let snapshot = Snapshot {
                    title: i.text(c"kMRMediaRemoteNowPlayingInfoTitle"),
                    artist: i.text(c"kMRMediaRemoteNowPlayingInfoArtist"),
                    album: i.text(c"kMRMediaRemoteNowPlayingInfoAlbum"),
                    bundle,
                    duration: i.number(c"kMRMediaRemoteNowPlayingInfoDuration").unwrap_or(0.0),
                    elapsed: elapsed as i64,
                    playing,
                    artwork_id: artwork.map(fnv).unwrap_or(0),
                };
                let mime = i.text(c"kMRMediaRemoteNowPlayingInfoArtworkMIMEType");
                (snapshot, artwork.map(|a| (a.to_vec(), mime)), rate, elapsed)
            }
            None => (Snapshot::default(), None, 0.0, 0.0),
        };

        if last.as_ref() != Some(&snapshot) {
            let artwork_json = match &artwork {
                Some((bytes, mime)) if last.as_ref().is_none_or(|l: &Snapshot| l.artwork_id != snapshot.artwork_id) => {
                    let mime = mime.clone().unwrap_or_else(|| "image/jpeg".into());
                    format!(r#","artwork":"data:{mime};base64,{}""#, base64(bytes))
                }
                _ => String::new(),
            };
            let line = format!(
                r#"{{"title":{},"artist":{},"album":{},"bundle":{},"duration":{},"elapsed":{},"rate":{},"playing":{},"artwork_id":"{:x}"{}}}"#,
                json_string(&snapshot.title),
                json_string(&snapshot.artist),
                json_string(&snapshot.album),
                json_string(&snapshot.bundle),
                snapshot.duration,
                elapsed,
                rate,
                snapshot.playing,
                snapshot.artwork_id,
                artwork_json,
            );
            if writeln!(stdout, "{line}").and_then(|_| stdout.flush()).is_err() {
                // The app is gone.
                std::process::exit(0);
            }
            last = Some(snapshot);
        }
        thread::sleep(Duration::from_millis(if playing { 500 } else { 1000 }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn json_escapes() {
        assert_eq!(json_string(&Some("a\"b\\c\n".into())), r#""a\"b\\c\u000a""#);
        assert_eq!(json_string(&None), "null");
    }
}
