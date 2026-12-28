//! Now Playing, read by the helper library in `crates/media-helper` running
//! inside `/usr/bin/perl` (see its docs for why). The helper is embedded in
//! the app, written to the cache directory and restarted if it exits.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use super_notch_macos::media as remote;
use tauri::{AppHandle, Emitter, Manager};

use crate::{artwork, config_store, notch::NOTCH_WINDOW};

static HELPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/media-helper.dylib"));

/// Loads the helper and calls its entry point as a perl XSUB.
const LOADER: &str = r#"use DynaLoader;
my $h = DynaLoader::dl_load_file($ARGV[0], 0) or die DynaLoader::dl_error();
my $s = DynaLoader::dl_find_symbol($h, "super_notch_media_stream") or die DynaLoader::dl_error();
DynaLoader::dl_install_xsub("main::stream", $s);
stream();"#;

const EVENT: &str = "now-playing";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NowPlaying {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    /// App playing, e.g. `com.spotify.client` (the browser for web players).
    bundle: Option<String>,
    duration: f64,
    elapsed: f64,
    rate: f64,
    playing: bool,
    artwork_id: String,
    /// `data:` URL; the helper only sends it when the artwork changes.
    #[serde(default)]
    artwork: Option<String>,
}

static CURRENT: Mutex<Option<NowPlaying>> = Mutex::new(None);
static PLAYING: AtomicBool = AtomicBool::new(false);
/// Something is loaded in a player, playing or paused.
static HAS_TRACK: AtomicBool = AtomicBool::new(false);
static CHILD: Mutex<Option<(Child, ChildStdin)>> = Mutex::new(None);

pub fn is_playing() -> bool {
    PLAYING.load(Ordering::Relaxed)
}

pub fn has_track() -> bool {
    HAS_TRACK.load(Ordering::Relaxed)
}

/// What is playing, with its artwork.
pub fn current() -> Option<NowPlaying> {
    CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn helper_path(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_cache_dir().ok()?;
    fs::create_dir_all(&dir).ok()?;
    let path = dir.join("media-helper.dylib");
    if fs::read(&path).ok().as_deref() != Some(HELPER) {
        fs::write(&path, HELPER).ok()?;
    }
    Some(path)
}

/// The helper's id for a song without artwork.
const NO_ARTWORK: &str = "0";

/// Fills in artwork found online for a song whose player sent none, or
/// starts looking for it.
fn fill_missing_artwork(app: &AppHandle, u: &mut NowPlaying) {
    let Some(title) = u.title.clone().filter(|_| u.artwork_id == NO_ARTWORK) else { return };
    let artist = u.artist.clone().unwrap_or_default();
    if let Some((id, url)) = artwork::cached(&title, &artist) {
        u.artwork_id = id;
        u.artwork = Some(url);
    } else if config_store::current().artwork_lookup {
        let app = app.clone();
        let song = title.clone();
        artwork::find(&song, &artist, move || {
            // Show it if the song is still playing.
            let current = CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone();
            if let Some(c) = current.filter(|c| c.title.as_deref() == Some(&title) && c.artwork_id == NO_ARTWORK) {
                set(&app, Some(c));
            }
        });
    }
}

fn set(app: &AppHandle, mut update: Option<NowPlaying>) {
    if let Some(u) = update.as_mut() {
        fill_missing_artwork(app, u);
    }
    let mut current = CURRENT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(u) = update.as_mut() {
        if u.artwork.is_none() {
            // Same artwork as before: keep it, but send the page only the change.
            u.artwork = current.as_ref().filter(|c| c.artwork_id == u.artwork_id).and_then(|c| c.artwork.clone());
        }
    }
    let artwork_changed = current.as_ref().map(|c| &c.artwork_id) != update.as_ref().map(|u| &u.artwork_id);
    PLAYING.store(update.as_ref().is_some_and(|u| u.playing && u.title.is_some()), Ordering::Relaxed);
    HAS_TRACK.store(update.as_ref().is_some_and(|u| u.title.is_some()), Ordering::Relaxed);
    *current = update.clone();
    drop(current);

    let mut payload = update.filter(|u| u.title.is_some());
    if let Some(p) = payload.as_mut().filter(|_| !artwork_changed) {
        p.artwork = None;
    }
    #[derive(Serialize, Clone)]
    struct Event {
        now_playing: Option<NowPlaying>,
        artwork_changed: bool,
    }
    let _ = app.emit_to(NOTCH_WINDOW, EVENT, Event { now_playing: payload, artwork_changed });
}

fn spawn(path: &PathBuf) -> std::io::Result<(Child, ChildStdin, std::process::ChildStdout)> {
    let mut child = Command::new("/usr/bin/perl")
        .args(["-e", LOADER])
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let stdin = child.stdin.take().expect("piped");
    let stdout = child.stdout.take().expect("piped");
    Ok((child, stdin, stdout))
}

fn stop() {
    if let Some((mut child, _)) = CHILD.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Reads the helper's output until it exits or is stopped. Returns how
/// many updates it sent.
fn read(app: &AppHandle, stdout: std::process::ChildStdout) -> usize {
    let mut lines = 0;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        match serde_json::from_str::<NowPlaying>(&line) {
            Ok(np) => set(app, Some(np)),
            Err(_) => eprintln!("now playing: {line}"),
        }
        lines += 1;
    }
    lines
}

/// Keeps the helper running while Now Playing is turned on.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let Some(path) = helper_path(&app) else {
            eprintln!("now playing: could not write the helper");
            return;
        };
        let mut backoff = Duration::from_secs(1);
        let mut reader: Option<thread::JoinHandle<usize>> = None;
        loop {
            let config = config_store::current();
            let wanted = config.enabled && config.now_playing;
            if !wanted {
                // Killing the helper ends the reader below.
                stop();
            }
            if let Some(r) = reader.take_if(|r| r.is_finished()) {
                let lines = r.join().unwrap_or(0);
                stop();
                set(&app, None);
                // Restart quickly after a working session, slowly after a failure.
                backoff = if lines > 1 { Duration::from_secs(1) } else { (backoff * 2).min(Duration::from_secs(60)) };
                if wanted {
                    thread::sleep(backoff);
                }
            }
            if wanted && reader.is_none() {
                match spawn(&path) {
                    Ok((child, stdin, stdout)) => {
                        *CHILD.lock().unwrap_or_else(|e| e.into_inner()) = Some((child, stdin));
                        let app = app.clone();
                        reader = Some(thread::spawn(move || read(&app, stdout)));
                    }
                    Err(e) => {
                        eprintln!("now playing: {e}");
                        thread::sleep(Duration::from_secs(30));
                    }
                }
            }
            thread::sleep(Duration::from_millis(500));
        }
    });
}

fn send(line: &str) -> bool {
    let mut child = CHILD.lock().unwrap_or_else(|e| e.into_inner());
    child.as_mut().is_some_and(|(_, stdin)| writeln!(stdin, "{line}").and_then(|_| stdin.flush()).is_ok())
}

/// `toggle`, `play`, `pause`, `next` or `previous`.
pub fn command(name: &str) {
    let code = match name {
        "play" => remote::PLAY,
        "pause" => remote::PAUSE,
        "next" => remote::NEXT_TRACK,
        "previous" => remote::PREVIOUS_TRACK,
        _ => remote::TOGGLE_PLAY_PAUSE,
    };
    if !send(&format!("cmd {code}")) {
        remote::send_command(code);
    }
}

pub fn seek(seconds: f64) {
    send(&format!("seek {seconds}"));
}

/// Icon of the app that is playing, shown when a song has no artwork.
pub fn app_icon(bundle: &str) -> Option<String> {
    static ICONS: Mutex<Option<std::collections::HashMap<String, Option<String>>>> = Mutex::new(None);
    let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
    icons
        .get_or_insert_with(Default::default)
        .entry(bundle.to_string())
        .or_insert_with(|| super_notch_macos::files::app_path(bundle).and_then(|p| crate::shelf::icon_url(&p, 64.0)))
        .clone()
}

/// Brings the app that is playing to the front.
pub fn open_app() {
    if let Some(bundle) = current().and_then(|c| c.bundle) {
        let _ = Command::new("/usr/bin/open").args(["-b", &bundle]).spawn();
    }
}
