// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config_store;
mod live;
mod login;
mod notch;
mod permissions;
mod tray;
mod widgets;

// The rest of the app refers to widget modules as `crate::media` and so on.
use widgets::{ai_usage, apps, artwork, clipboard, devices, links, media, shelf, stats, timer, weather};

use std::{sync::mpsc, time::Duration};

use objc2::MainThreadMarker;
use tauri::{DragDropEvent, Emitter, Manager, WindowEvent};

pub const SETTINGS_WINDOW: &str = "settings";

pub fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Runs `f` on the main thread (AppKit only answers there) and waits for
/// its result. Never call it while holding a lock a command might need.
pub fn on_main<T: Send + 'static>(
    app: &tauri::AppHandle,
    f: impl FnOnce(MainThreadMarker) -> T + Send + 'static,
) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(f(MainThreadMarker::new().expect("run_on_main_thread runs on the main thread")));
    })
    .ok()?;
    rx.recv_timeout(Duration::from_secs(2)).ok()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // Live in the menu bar only (Info.plist also sets LSUIElement).
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let first_launch = config_store::init(app.handle());
            if config_store::current().launch_at_login {
                // Refresh the agent in case the app moved since it was enabled.
                if let Err(e) = login::set(true) {
                    eprintln!("launch at login: {e}");
                }
            }
            tray::create(app.handle())?;
            notch::init(app.handle());
            media::start(app.handle());
            live::start(app.handle());
            shelf::init(app.handle());
            timer::init(app.handle());
            stats::start(app.handle());
            weather::start(app.handle());
            clipboard::start(app.handle());
            ai_usage::start(app.handle());

            if first_launch {
                show_settings(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing the settings window only hides it; the app keeps running.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            // The page decides where dropped files go (the Shelf or AirDrop),
            // since it knows what is under the pointer.
            WindowEvent::DragDrop(drop) if window.label() == notch::NOTCH_WINDOW => {
                let app = window.app_handle();
                let scale = window.scale_factor().unwrap_or(1.0);
                let at = |p: &tauri::PhysicalPosition<f64>| (p.x / scale, p.y / scale);
                let _ = match drop {
                    DragDropEvent::Enter { position, .. } | DragDropEvent::Over { position } => {
                        app.emit_to(notch::NOTCH_WINDOW, "drop-hover", Some(at(position)))
                    }
                    DragDropEvent::Leave => app.emit_to(notch::NOTCH_WINDOW, "drop-hover", None::<(f64, f64)>),
                    DragDropEvent::Drop { paths, position } => {
                        let _ = app.emit_to(notch::NOTCH_WINDOW, "drop-hover", None::<(f64, f64)>);
                        app.emit_to(notch::NOTCH_WINDOW, "files-dropped", (paths, at(position)))
                    }
                    _ => Ok(()),
                };
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::reset_config,
            commands::export_config,
            commands::import_config,
            commands::permissions_status,
            commands::request_accessibility,
            commands::show_settings,
            commands::notch_state,
            commands::notch_set_open,
            commands::notch_set_tab,
            commands::get_now_playing,
            commands::media_command,
            commands::media_seek,
            commands::media_open_app,
            commands::media_app_icon,
            commands::shelf_list,
            commands::shelf_add,
            commands::shelf_remove,
            commands::shelf_clear,
            commands::shelf_open,
            commands::shelf_reveal,
            commands::shelf_airdrop,
            commands::shelf_drag,
            commands::list_apps,
            commands::app_entries,
            commands::open_app,
            commands::link_info,
            commands::link_icons,
            commands::open_link,
            commands::timer_state,
            commands::timer_start,
            commands::timer_pause,
            commands::timer_resume,
            commands::timer_cancel,
            commands::timer_add,
            commands::calendar_events,
            commands::calendar_request,
            commands::calendar_open,
            commands::camera_request,
            commands::camera_access,
            commands::camera_settings,
            commands::get_battery,
            commands::weather_state,
            commands::weather_search,
            commands::clipboard_list,
            commands::clipboard_copy,
            commands::clipboard_clear,
            commands::devices_list,
            commands::ai_usage_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Super-Notch");
}
