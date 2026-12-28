//! Loads and saves `config.json` in the app's config directory
//! (macOS: ~/Library/Application Support/com.supernotch.desktop/)
//! and keeps the live copy every part of the app reads from.

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, RwLock},
};

use super_notch_core::Config;
use tauri::{AppHandle, Emitter, Manager};

/// Event sent to every window after the config changes.
pub const CONFIG_CHANGED_EVENT: &str = "config-changed";

static CURRENT: RwLock<Option<Arc<Config>>> = RwLock::new(None);

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("config.json"))
}

/// Returns the saved config, or the defaults if it is missing or invalid.
fn load(app: &AppHandle) -> Config {
    path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|json| Config::from_json(&json).ok())
        .unwrap_or_default()
        .sanitized()
}

fn save(app: &AppHandle, config: &Config) -> std::io::Result<()> {
    let Some(p) = path(app) else {
        return Err(std::io::Error::other("no config directory"));
    };
    if let Some(dir) = p.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(p, config.to_json())
}

/// Loads the config at startup, writing the defaults on first launch so
/// users can find and edit the file. Returns whether this is the first launch.
pub fn init(app: &AppHandle) -> bool {
    let first = path(app).is_some_and(|p| !p.exists());
    if first {
        if let Err(e) = save(app, &Config::default()) {
            eprintln!("could not write default config: {e}");
        }
    }
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(load(app)));
    first
}

/// A file next to `config.json`, e.g. the shelf's.
pub fn sibling(app: &AppHandle, name: &str) -> Option<PathBuf> {
    path(app).and_then(|p| p.parent().map(|dir| dir.join(name)))
}

/// The config in effect right now. Cheap enough to call on every frame.
pub fn current() -> Arc<Config> {
    CURRENT
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// Saves a new config, applies it immediately and notifies every window.
pub fn update(app: &AppHandle, config: Config) -> Result<Arc<Config>, String> {
    let config = Arc::new(config.sanitized());
    save(app, &config).map_err(|e| e.to_string())?;
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(config.clone());
    let _ = app.emit(CONFIG_CHANGED_EVENT, &*config);
    Ok(config)
}
