//! Installed apps, for the Apps widget and its picker in the settings.

use std::{collections::HashMap, env, fs, path::Path, sync::Mutex};

use serde::Serialize;

use crate::shelf;

const ICON_SIZE: f64 = 48.0;

#[derive(Debug, Clone, Serialize)]
pub struct AppEntry {
    name: String,
    path: String,
    /// PNG `data:` URL; only filled in by [`entries`].
    icon: Option<String>,
}

fn name(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Every app in the usual folders, by name.
pub fn list() -> Vec<AppEntry> {
    let home = env::var("HOME").unwrap_or_default();
    let dirs = [
        "/Applications".to_string(),
        "/Applications/Utilities".to_string(),
        "/System/Applications".to_string(),
        "/System/Applications/Utilities".to_string(),
        format!("{home}/Applications"),
    ];
    let mut apps: Vec<AppEntry> = dirs
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "app"))
        .map(|p| AppEntry { name: name(&p), path: p.to_string_lossy().into_owned(), icon: None })
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps.dedup_by(|a, b| a.name == b.name);
    apps
}

/// Icons are drawn once per app and kept.
static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// The given apps with their names and icons, skipping ones that are gone.
pub fn entries(paths: &[String]) -> Vec<AppEntry> {
    paths
        .iter()
        .map(Path::new)
        .filter(|p| p.exists())
        .map(|p| {
            let key = p.to_string_lossy().into_owned();
            let icon = {
                let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
                icons.get_or_insert_with(HashMap::new).entry(key.clone()).or_insert_with(|| shelf::icon_url(p, ICON_SIZE)).clone()
            };
            AppEntry { name: name(p), path: key, icon }
        })
        .collect()
}
