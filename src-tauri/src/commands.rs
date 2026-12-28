//! Commands the settings window and the notch page call.

use std::{path::PathBuf, time::Duration};

use serde::Serialize;
use super_notch_core::{Config, TimerSnapshot};
use super_notch_macos::{calendar, camera, files, media_keys};
use tauri::{AppHandle, Emitter, WebviewWindow};

use crate::{ai_usage, apps, clipboard, config_store, devices, links, live, login, media, notch, permissions, shelf, timer, weather};

#[tauri::command]
pub fn get_config() -> Config {
    (*config_store::current()).clone()
}

#[tauri::command]
pub fn save_config(app: AppHandle, config: Config) -> Result<Config, String> {
    let previous = config_store::current();
    let saved = config_store::update(&app, config)?;
    if saved.launch_at_login != previous.launch_at_login {
        login::set(saved.launch_at_login).map_err(|e| format!("launch at login: {e}"))?;
    }
    Ok((*saved).clone())
}

#[tauri::command]
pub fn reset_config(app: AppHandle) -> Result<Config, String> {
    // Keep the choices that are not about the notch itself.
    let current = config_store::current();
    let defaults = Config {
        language: current.language,
        launch_at_login: current.launch_at_login,
        ..Config::default()
    };
    save_config(app, defaults)
}

/// Saves the whole config (pages included) to a file the user picks.
/// Returns false if they cancelled. Runs on the main thread, as the panel
/// requires.
#[tauri::command]
pub fn export_config() -> Result<bool, String> {
    let mtm = objc2::MainThreadMarker::new().ok_or("not on the main thread")?;
    let Some(path) = files::save_panel("Super-Notch settings.json", mtm) else {
        return Ok(false);
    };
    std::fs::write(&path, config_store::current().to_json()).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Loads a config exported by [`export_config`] and applies it. Open at login
/// stays as it is on this Mac. `None` if the user cancelled.
#[tauri::command]
pub fn import_config(app: AppHandle) -> Result<Option<Config>, String> {
    let mtm = objc2::MainThreadMarker::new().ok_or("not on the main thread")?;
    let Some(path) = files::open_panel(mtm) else {
        return Ok(None);
    };
    let json = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let imported = Config::from_json(&json).map_err(|e| format!("not a Super-Notch settings file ({e})"))?;
    let config = Config { launch_at_login: config_store::current().launch_at_login, ..imported };
    save_config(app, config).map(Some)
}

#[derive(Serialize)]
pub struct Permissions {
    accessibility: bool,
    /// The volume/brightness key tap is installed.
    media_keys: bool,
    /// "granted", "denied" or "not_determined".
    calendar: &'static str,
    camera: &'static str,
}

fn access_name(access: calendar::Access) -> &'static str {
    match access {
        calendar::Access::Granted => "granted",
        calendar::Access::Denied => "denied",
        calendar::Access::NotDetermined => "not_determined",
    }
}

#[tauri::command]
pub async fn permissions_status() -> Permissions {
    Permissions {
        accessibility: permissions::is_trusted(),
        media_keys: media_keys::is_active(),
        calendar: access_name(calendar::access()),
        camera: access_name(camera::access()),
    }
}

#[tauri::command]
pub fn request_accessibility() {
    permissions::request();
}

#[tauri::command]
pub fn show_settings(app: AppHandle) {
    notch::set_open(false);
    crate::show_settings(&app);
}

/// The settings page saved what was waiting after its window was closed.
#[tauri::command]
pub fn close_settings(app: AppHandle) {
    crate::destroy_settings(&app);
}

// ---- Notch -------------------------------------------------------------------

#[tauri::command]
pub fn notch_state() -> Option<notch::NotchPayload> {
    notch::current()
}

#[tauri::command]
pub fn notch_set_open(open: bool) {
    notch::set_open(open);
}

#[tauri::command]
pub fn notch_set_tab(tab: usize) {
    notch::set_tab(tab);
}

// ---- Now Playing -------------------------------------------------------------

#[tauri::command]
pub fn get_now_playing() -> Option<media::NowPlaying> {
    media::current()
}

#[tauri::command]
pub fn media_command(command: String) {
    media::command(&command);
}

#[tauri::command]
pub fn media_seek(position: f64) {
    media::seek(position);
}

#[tauri::command]
pub async fn media_app_icon(bundle: String) -> Option<String> {
    media::app_icon(&bundle)
}

#[tauri::command]
pub fn media_open_app() {
    notch::set_open(false);
    media::open_app();
}

// ---- Shelf -------------------------------------------------------------------

#[tauri::command]
pub fn shelf_list() -> Vec<shelf::Item> {
    shelf::list()
}

#[tauri::command]
pub fn shelf_add(app: AppHandle, paths: Vec<String>) {
    shelf::add(&app, paths.into_iter().map(PathBuf::from).collect());
}

#[tauri::command]
pub fn shelf_remove(app: AppHandle, path: String) {
    shelf::remove(&app, &path);
}

#[tauri::command]
pub fn shelf_clear(app: AppHandle) {
    shelf::clear(&app);
}

#[tauri::command]
pub fn shelf_open(path: String) {
    notch::set_open(false);
    shelf::open(&path, false);
}

#[tauri::command]
pub fn shelf_reveal(path: String) {
    notch::set_open(false);
    shelf::open(&path, true);
}

/// Runs on the main thread (synchronous commands do), as AppKit requires.
#[tauri::command]
pub fn shelf_airdrop(paths: Vec<String>) -> Result<(), String> {
    let mtm = objc2::MainThreadMarker::new().ok_or("not on the main thread")?;
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let refs: Vec<&std::path::Path> = paths.iter().map(PathBuf::as_path).collect();
    notch::set_open(false);
    if files::airdrop(&refs, mtm) { Ok(()) } else { Err("AirDrop is not available".into()) }
}

/// Starts dragging shelf files out of the notch into another app. Runs on
/// the main thread, during the page's mouse-down.
#[tauri::command]
pub fn shelf_drag(window: WebviewWindow, paths: Vec<String>) -> Result<(), String> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    let image = paths.first().and_then(|p| shelf::drag_image(p)).ok_or("nothing to drag")?;
    drag::start_drag(&window, drag::DragItem::Files(paths), drag::Image::Raw(image), |_, _| {}, Default::default())
        .map_err(|e| e.to_string())
}

// ---- Apps --------------------------------------------------------------------

/// Every installed app, for the picker (without icons, which take time).
#[tauri::command]
pub async fn list_apps() -> Vec<apps::AppEntry> {
    apps::list()
}

/// The chosen apps with their icons.
#[tauri::command]
pub async fn app_entries(paths: Vec<String>) -> Vec<apps::AppEntry> {
    apps::entries(&paths)
}

#[tauri::command]
pub fn open_app(path: String) {
    notch::set_open(false);
    shelf::open(&path, false);
}

/// Checks a web link for the Apps widget; errors are "not_web" or "unreachable".
#[tauri::command]
pub async fn link_info(url: String) -> Result<links::LinkInfo, String> {
    links::info(&url)
}

#[tauri::command]
pub async fn link_icons(urls: Vec<String>) -> Vec<Option<String>> {
    urls.iter().map(|u| links::icon(u)).collect()
}

#[tauri::command]
pub fn open_link(url: String) {
    notch::set_open(false);
    links::open(&url);
}

// ---- Timer -------------------------------------------------------------------

#[tauri::command]
pub fn timer_state() -> TimerSnapshot {
    timer::snapshot()
}

#[tauri::command]
pub fn timer_start(app: AppHandle, minutes: f64) -> TimerSnapshot {
    let duration = Duration::from_secs_f64((minutes * 60.0).clamp(1.0, 24.0 * 3600.0));
    timer::update(&app, |t, now| t.start(duration, now))
}

#[tauri::command]
pub fn timer_pause(app: AppHandle) -> TimerSnapshot {
    timer::update(&app, |t, now| t.pause(now))
}

#[tauri::command]
pub fn timer_resume(app: AppHandle) -> TimerSnapshot {
    timer::update(&app, |t, now| t.resume(now))
}

#[tauri::command]
pub fn timer_cancel(app: AppHandle) -> TimerSnapshot {
    timer::update(&app, |t, _| t.cancel())
}

#[tauri::command]
pub fn timer_add(app: AppHandle, minutes: f64) -> TimerSnapshot {
    let extra = Duration::from_secs_f64((minutes * 60.0).clamp(0.0, 3600.0));
    timer::update(&app, |t, _| t.add(extra))
}

// ---- Calendar ----------------------------------------------------------------

#[derive(Serialize)]
pub struct CalendarEvent {
    title: String,
    start: f64,
    end: f64,
    all_day: bool,
    calendar: String,
    color: String,
}

#[derive(Serialize)]
pub struct CalendarPayload {
    access: &'static str,
    events: Vec<CalendarEvent>,
}

/// Events from now until the end of tomorrow (the page groups them by day).
#[tauri::command]
pub async fn calendar_events() -> CalendarPayload {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let events = calendar::upcoming(now, now + 2.0 * 86_400.0, 4)
        .into_iter()
        .map(|e| CalendarEvent {
            title: e.title,
            start: e.start,
            end: e.end,
            all_day: e.all_day,
            calendar: e.calendar,
            color: e.color,
        })
        .collect();
    CalendarPayload { access: access_name(calendar::access()), events }
}

#[tauri::command]
pub fn calendar_request(app: AppHandle) {
    calendar::request(move |granted| {
        let _ = app.emit("calendar-access", granted);
    });
}

/// Shows the camera permission prompt (for the Mirror widget).
#[tauri::command]
pub fn camera_request(app: AppHandle) {
    camera::request(move |granted| {
        let _ = app.emit("camera-access", granted);
    });
}

#[tauri::command]
pub fn camera_access() -> &'static str {
    access_name(camera::access())
}

/// Opens Privacy & Security → Camera, where a denied permission is changed.
#[tauri::command]
pub fn camera_settings() {
    notch::set_open(false);
    let _ = std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Camera").status();
}

#[tauri::command]
pub fn calendar_open() {
    notch::set_open(false);
    let _ = std::process::Command::new("/usr/bin/open").args(["-a", "Calendar"]).spawn();
}

#[tauri::command]
pub fn get_battery() -> Option<live::BatteryPayload> {
    live::battery()
}




// ---- Weather, Clipboard and Devices ---------------------------------

#[tauri::command]
pub fn weather_state() -> std::collections::HashMap<String, weather::WeatherState> {
    weather::state()
}

#[tauri::command]
pub async fn weather_search(query: String) -> Result<Vec<weather::Place>, String> {
    let language = if config_store::current().language == super_notch_core::Language::Th { "th" } else { "en" };
    weather::search(&query, language)
}

#[tauri::command]
pub fn clipboard_list() -> Vec<clipboard::Item> {
    clipboard::list()
}

#[tauri::command]
pub fn clipboard_copy(app: AppHandle, index: usize) -> bool {
    clipboard::copy(&app, index)
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle) {
    clipboard::clear(&app);
}

#[tauri::command]
pub fn ai_usage_state() -> ai_usage::Usage {
    ai_usage::state()
}

#[tauri::command]
pub async fn devices_list(app: AppHandle) -> Vec<devices::Device> {
    // Ask the devices for their battery again; the answers arrive in the
    // background and show on the next refresh.
    let _ = app.run_on_main_thread(|| {
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            super_notch_macos::ble_battery::refresh(mtm);
        }
    });
    devices::devices()
}
