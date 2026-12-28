//! The file shelf: files dropped on the notch wait there until dragged out
//! again. The list survives restarts (`shelf.json` next to the config).

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

use serde::Serialize;
use super_notch_core::Peek;
use super_notch_macos::files;
use tauri::{AppHandle, Emitter};

use crate::{config_store, notch};

const EVENT: &str = "shelf";
const ICON_SIZE: f64 = 48.0;
const MAX_ITEMS: usize = 40;

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    path: String,
    name: String,
    /// PNG `data:` URL of the Finder icon.
    icon: Option<String>,
}

static ITEMS: Mutex<Vec<Item>> = Mutex::new(Vec::new());

pub fn base64(bytes: &[u8]) -> String {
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

/// The Finder icon of a file or app as a PNG `data:` URL.
pub fn icon_url(path: &Path, size: f64) -> Option<String> {
    files::icon_png(path, size).map(|png| format!("data:image/png;base64,{}", base64(&png)))
}

fn item(path: &Path) -> Item {
    Item {
        path: path.to_string_lossy().into_owned(),
        name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        icon: icon_url(path, ICON_SIZE),
    }
}

pub fn list() -> Vec<Item> {
    ITEMS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn save_and_emit(app: &AppHandle, items: &[Item]) {
    if let Some(path) = config_store::sibling(app, "shelf.json") {
        let paths: Vec<&str> = items.iter().map(|i| i.path.as_str()).collect();
        if let Err(e) = fs::write(path, serde_json::to_string_pretty(&paths).unwrap_or_default()) {
            eprintln!("shelf: {e}");
        }
    }
    let _ = app.emit(EVENT, items);
}

/// Loads the saved shelf, dropping files that no longer exist.
pub fn init(app: &AppHandle) {
    let paths: Vec<String> = config_store::sibling(app, "shelf.json")
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default();
    let items: Vec<Item> = paths.iter().map(Path::new).filter(|p| p.exists()).map(item).collect();
    *ITEMS.lock().unwrap_or_else(|e| e.into_inner()) = items;
}

pub fn add(app: &AppHandle, paths: Vec<PathBuf>) {
    let mut items = ITEMS.lock().unwrap_or_else(|e| e.into_inner());
    let mut added = 0;
    for path in paths.iter().filter(|p| p.exists()) {
        let key = path.to_string_lossy();
        if items.iter().any(|i| i.path == key) {
            continue;
        }
        items.push(item(path));
        added += 1;
    }
    if items.len() > MAX_ITEMS {
        let excess = items.len() - MAX_ITEMS;
        items.drain(..excess);
    }
    let snapshot = items.clone();
    drop(items);
    save_and_emit(app, &snapshot);
    if added > 0 && !notch::is_open() {
        notch::peek(Peek::ShelfAdded { count: added });
    }
}

pub fn remove(app: &AppHandle, path: &str) {
    let mut items = ITEMS.lock().unwrap_or_else(|e| e.into_inner());
    items.retain(|i| i.path != path);
    let snapshot = items.clone();
    drop(items);
    save_and_emit(app, &snapshot);
}

pub fn clear(app: &AppHandle) {
    ITEMS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    save_and_emit(app, &[]);
}

pub fn open(path: &str, reveal: bool) {
    let mut cmd = Command::new("/usr/bin/open");
    if reveal {
        cmd.arg("-R");
    }
    if let Err(e) = cmd.arg(path).spawn() {
        eprintln!("open {path}: {e}");
    }
}

/// The Finder icon of the first file, for the drag image.
pub fn drag_image(path: &Path) -> Option<Vec<u8>> {
    files::icon_png(path, 32.0)
}
