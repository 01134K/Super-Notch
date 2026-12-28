//! Live activities from the system: the charger, a low battery, Bluetooth
//! devices connecting, and the volume and brightness keys.

use std::{
    collections::HashMap,
    sync::Mutex,
    thread,
    time::Duration,
};

use serde::Serialize;
use super_notch_core::Peek;
use super_notch_macos::{
    battery::{self, Battery},
    bluetooth, brightness,
    media_keys::{self, KeyEvent, MediaKey},
    volume,
};
use tauri::{AppHandle, Emitter};

use crate::{config_store, notch};

const BATTERY_EVERY: Duration = Duration::from_secs(5);
const BLUETOOTH_EVERY: Duration = Duration::from_secs(4);
/// Percentages that warn once on the way down, while on battery.
const LOW_BATTERY: [u8; 2] = [20, 10];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BatteryPayload {
    pub percent: u8,
    pub charging: bool,
    pub plugged: bool,
}

static BATTERY: Mutex<Option<BatteryPayload>> = Mutex::new(None);

pub fn battery() -> Option<BatteryPayload> {
    *BATTERY.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn start(app: &AppHandle) {
    let handle = app.clone();
    thread::spawn(move || watch_battery(&handle));
    thread::spawn(watch_bluetooth);
    media_keys::start(on_key);
}

fn watch_battery(app: &AppHandle) {
    let mut last: Option<Battery> = None;
    loop {
        let now = battery::read();
        let payload = now.map(|b| BatteryPayload { percent: b.percent, charging: b.charging, plugged: b.plugged });
        let changed = {
            let mut stored = BATTERY.lock().unwrap_or_else(|e| e.into_inner());
            let changed = *stored != payload;
            *stored = payload;
            changed
        };
        if changed {
            let _ = app.emit("battery", payload);
        }
        let config = config_store::current();
        if let (Some(before), Some(b)) = (last, now) {
            if config.battery_alerts {
                if before.plugged != b.plugged {
                    notch::peek(Peek::Power { percent: b.percent, charging: b.plugged });
                } else if !b.plugged && LOW_BATTERY.iter().any(|&l| before.percent > l && b.percent <= l) {
                    notch::peek(Peek::LowBattery { percent: b.percent });
                }
            }
        }
        last = now;
        thread::sleep(BATTERY_EVERY);
    }
}

fn watch_bluetooth() {
    // Connected devices by address, from the previous poll. `None` until the
    // first poll, so devices already connected at launch do not announce.
    let mut known: Option<HashMap<String, bool>> = None;
    loop {
        thread::sleep(BLUETOOTH_EVERY);
        let config = config_store::current();
        if !(config.enabled && config.bluetooth_alerts) {
            known = None;
            continue;
        }
        let devices = bluetooth::paired_devices();
        if let Some(before) = &known {
            for d in &devices {
                let was = before.get(&d.address).copied().unwrap_or(false);
                if was != d.connected {
                    notch::peek(Peek::Device {
                        name: d.name.clone(),
                        device: d.kind,
                        connected: d.connected,
                        battery: d.battery,
                    });
                }
            }
        }
        known = Some(devices.into_iter().map(|d| (d.address, d.connected)).collect());
    }
}

/// Moves `value` one step along macOS' 16-step (or 64-step) scale.
fn step(value: f32, up: bool, fine: bool) -> f32 {
    let steps = if fine { 64.0 } else { 16.0 };
    let current = (value * steps).round();
    ((current + if up { 1.0 } else { -1.0 }) / steps).clamp(0.0, 1.0)
}

/// Takes over the volume and brightness keys while `replace_hud` is on.
/// Keys the app cannot handle itself (an output without volume control, no
/// built-in display) are left to macOS.
fn on_key(event: KeyEvent) -> bool {
    let config = config_store::current();
    if !(config.enabled && config.replace_hud) {
        return false;
    }
    match event.key {
        MediaKey::VolumeUp | MediaKey::VolumeDown | MediaKey::Mute => {
            let Some(value) = volume::get_volume() else { return false };
            if !event.down {
                return true;
            }
            let muted = volume::is_muted();
            let (value, muted) = match event.key {
                MediaKey::Mute => {
                    volume::set_muted(!muted);
                    (value, !muted)
                }
                key => {
                    let up = key == MediaKey::VolumeUp;
                    // Like macOS: the first press on a muted output only unmutes.
                    let new = if muted && up { value } else { step(value, up, event.fine) };
                    volume::set_volume(new);
                    (new, new <= 0.001)
                }
            };
            notch::peek(Peek::Volume { value, muted });
            true
        }
        MediaKey::BrightnessUp | MediaKey::BrightnessDown => {
            let Some(value) = brightness::get() else { return false };
            if !event.down {
                return true;
            }
            let new = step(value, event.key == MediaKey::BrightnessUp, event.fine);
            brightness::set(new);
            notch::peek(Peek::Brightness { value: new });
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn steps_snap_to_the_scale() {
        assert_eq!(step(0.5, true, false), 0.5625);
        assert_eq!(step(0.51, false, false), 0.4375);
        assert_eq!(step(1.0, true, false), 1.0);
        assert_eq!(step(0.0, false, true), 0.0);
        assert_eq!(step(0.5, true, true), 0.515625);
    }
}
