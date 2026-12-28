//! The Batteries widget: the Mac and every connected Bluetooth device.

use serde::Serialize;
use serde_json::Value;
use super_notch_macos::ble_battery;

use std::process::{Command, Stdio};

use crate::live;

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct Device {
    name: String,
    /// "mac", "headphones", "keyboard", "mouse", "trackpad", "gamepad" or "other".
    kind: &'static str,
    /// `None` when the device does not tell macOS (many non-Apple ones).
    battery: Option<u8>,
    charging: bool,
}

/// The Mac (if it has a battery) and every connected Bluetooth device, with
/// its battery when macOS knows it. From System Information, which also
/// lists Bluetooth LE mice and keyboards that IOBluetooth leaves out.
pub fn devices() -> Vec<Device> {
    let mac = live::battery().map(|b| Device { name: String::new(), kind: "mac", battery: Some(b.percent), charging: b.charging });
    let json = run("/usr/sbin/system_profiler", &["SPBluetoothDataType", "-json"])
        .and_then(|out| serde_json::from_str::<Value>(&out).ok());
    let connected = json
        .as_ref()
        .and_then(|j| j["SPBluetoothDataType"][0]["device_connected"].as_array().cloned())
        .unwrap_or_default();
    mac.into_iter().chain(connected.iter().filter_map(|entry| entry.as_object()?.iter().next()).map(|(name, d)| device(name, d))).collect()
}

fn device(name: &str, d: &Value) -> Device {
    let kind = match d["device_minorType"].as_str().unwrap_or_default() {
        "Keyboard" => "keyboard",
        "Mouse" => "mouse",
        "Trackpad" => "trackpad",
        "Headphones" | "Headset" | "Speaker" => "headphones",
        "Gamepad" | "Joystick" => "gamepad",
        _ => "other",
    };
    // AirPods report each bud (and the case); show the lower bud.
    let level = |key: &str| d[key].as_str().and_then(|v| v.trim_end_matches('%').parse::<u8>().ok());
    let buds = ["device_batteryLevelLeft", "device_batteryLevelRight"].iter().filter_map(|k| level(k)).min();
    // Else what the device's own Battery Service said (see `ble_battery`).
    let battery = buds
        .or_else(|| level("device_batteryLevelMain"))
        .or_else(|| level("device_batteryLevel"))
        .or_else(|| ble_battery::level(name));
    Device { name: name.trim().to_string(), kind, battery: battery.map(|b| b.min(100)), charging: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_system_information_devices() {
        let mouse: Value = serde_json::from_str(r#"{"device_minorType": "Mouse", "device_services": "0x400020 < HID BLE >"}"#).unwrap();
        let d = device("ProtoArc EM04", &mouse);
        assert_eq!((d.kind, d.battery), ("mouse", None));
        let pods: Value = serde_json::from_str(
            r#"{"device_minorType": "Headphones", "device_batteryLevelLeft": "80%", "device_batteryLevelRight": "64%", "device_batteryLevelCase": "20%"}"#,
        )
        .unwrap();
        assert_eq!(device("AirPods Pro", &pods).battery, Some(64));
    }
}
