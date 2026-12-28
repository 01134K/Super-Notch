//! Menu bar (tray) icon and its menu.

use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Listener, Wry,
};

use super_notch_core::{Config, Language};

use crate::{config_store, permissions, show_settings};

struct Labels {
    enabled: &'static str,
    accessibility_ok: &'static str,
    accessibility_missing: &'static str,
    settings: &'static str,
    quit: &'static str,
}

fn labels(language: Language) -> Labels {
    match language {
        Language::En => Labels {
            enabled: "Enabled",
            accessibility_ok: "Accessibility: Allowed",
            accessibility_missing: "Allow Accessibility (volume keys)…",
            settings: "Settings…",
            quit: "Quit Super-Notch",
        },
        Language::Th => Labels {
            enabled: "เปิดใช้งาน",
            accessibility_ok: "Accessibility: อนุญาตแล้ว",
            accessibility_missing: "ขอสิทธิ์ Accessibility (ปุ่มเสียง)…",
            settings: "ตั้งค่า…",
            quit: "ปิด Super-Notch",
        },
    }
}

struct Items {
    enabled: CheckMenuItem<Wry>,
    accessibility: MenuItem<Wry>,
    settings: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl Items {
    /// Brings every label and state in line with the config and permission.
    fn refresh(&self, config: &Config, trusted: bool) {
        let l = labels(config.language);
        let _ = self.enabled.set_text(l.enabled);
        let _ = self.enabled.set_checked(config.enabled);
        let _ = self
            .accessibility
            .set_text(if trusted { l.accessibility_ok } else { l.accessibility_missing });
        let _ = self.accessibility.set_enabled(!trusted);
        let _ = self.settings.set_text(l.settings);
        let _ = self.quit.set_text(l.quit);
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let title = MenuItem::with_id(app, "title", "Super-Notch", false, None::<&str>)?;
    let items = Items {
        enabled: CheckMenuItem::with_id(app, "enabled", "", true, false, None::<&str>)?,
        accessibility: MenuItem::with_id(app, "accessibility", "", false, None::<&str>)?,
        settings: MenuItem::with_id(app, "settings", "", true, Some("CmdOrCtrl+,"))?,
        quit: MenuItem::with_id(app, "quit", "", true, Some("CmdOrCtrl+Q"))?,
    };
    let trusted = permissions::is_trusted();
    items.refresh(&config_store::current(), trusted);

    let menu = Menu::with_items(
        app,
        &[
            &title,
            &PredefinedMenuItem::separator(app)?,
            &items.enabled,
            &items.accessibility,
            &items.settings,
            &PredefinedMenuItem::separator(app)?,
            &items.quit,
        ],
    )?;

    TrayIconBuilder::with_id("main")
        .icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip("Super-Notch")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "enabled" => {
                let config = config_store::current();
                let toggled = Config { enabled: !config.enabled, ..(*config).clone() };
                if let Err(e) = config_store::update(app, toggled) {
                    eprintln!("{e}");
                }
            }
            "accessibility" => permissions::request(),
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    let items = Arc::new(Mutex::new(items));

    // Follow changes made in the settings window (language, enabled).
    {
        let items = items.clone();
        app.listen(config_store::CONFIG_CHANGED_EVENT, move |event| {
            if let Ok(config) = serde_json::from_str::<Config>(event.payload()) {
                let items = items.lock().unwrap_or_else(|e| e.into_inner());
                items.refresh(&config, permissions::is_trusted());
            }
        });
    }

    // Follow the permission after the user grants it in System Settings.
    thread::spawn(move || {
        let mut last = trusted;
        loop {
            thread::sleep(Duration::from_secs(2));
            let now = permissions::is_trusted();
            if now != last {
                let items = items.lock().unwrap_or_else(|e| e.into_inner());
                items.refresh(&config_store::current(), now);
                last = now;
            }
        }
    });

    Ok(())
}
