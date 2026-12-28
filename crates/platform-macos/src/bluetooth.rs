//! Paired Bluetooth devices, their connection and (for AirPods and other
//! Apple accessories) battery, via IOBluetooth. The first call shows the
//! Bluetooth permission prompt (`NSBluetoothAlwaysUsageDescription`).

use objc2::{msg_send, rc::Retained, runtime::{AnyClass, AnyObject}};
use objc2_foundation::{NSArray, NSNumber, NSString};
use super_notch_core::DeviceKind;

#[link(name = "IOBluetooth", kind = "framework")]
extern "C" {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub address: String,
    pub name: String,
    pub kind: DeviceKind,
    pub connected: bool,
    pub battery: Option<u8>,
}

// Bluetooth class of device: major classes and peripheral minor bits.
const MAJOR_PERIPHERAL: u32 = 0x05;
const MAJOR_AUDIO: u32 = 0x04;
const MINOR_KEYBOARD: u32 = 0x10;
const MINOR_POINTING: u32 = 0x20;

/// Reads a property through key-value coding, which also reaches the
/// private battery properties and returns `nil` instead of crashing when a
/// device lacks one.
fn number(device: &AnyObject, key: &str) -> Option<Retained<NSNumber>> {
    let key = NSString::from_str(key);
    let value: Option<Retained<AnyObject>> = unsafe { msg_send![device, valueForKey: &*key] };
    value.and_then(|v| v.downcast::<NSNumber>().ok())
}

fn kind(device: &AnyObject, name: &str) -> DeviceKind {
    let major = number(device, "deviceClassMajor").map_or(0, |n| n.unsignedIntValue());
    let minor = number(device, "deviceClassMinor").map_or(0, |n| n.unsignedIntValue()) << 2;
    let lower = name.to_lowercase();
    if major == MAJOR_AUDIO || lower.contains("airpods") || lower.contains("beats") {
        DeviceKind::Headphones
    } else if major == MAJOR_PERIPHERAL && minor & MINOR_KEYBOARD != 0 || lower.contains("keyboard") {
        DeviceKind::Keyboard
    } else if major == MAJOR_PERIPHERAL && minor & MINOR_POINTING != 0
        || lower.contains("mouse")
        || lower.contains("trackpad")
    {
        DeviceKind::Mouse
    } else {
        DeviceKind::Other
    }
}

/// Lowest known battery level: for AirPods the lower bud, else the device's own.
fn battery(device: &AnyObject) -> Option<u8> {
    let single = ["batteryPercentSingle", "batteryPercentCombined"]
        .iter()
        .filter_map(|k| number(device, k))
        .map(|n| n.unsignedIntValue())
        .find(|&v| v > 0);
    let buds = ["batteryPercentLeft", "batteryPercentRight"]
        .iter()
        .filter_map(|k| number(device, k))
        .map(|n| n.unsignedIntValue())
        .filter(|&v| v > 0)
        .min();
    buds.or(single).map(|v| v.min(100) as u8)
}

pub fn paired_devices() -> Vec<Device> {
    let Some(class) = AnyClass::get(c"IOBluetoothDevice") else {
        return Vec::new();
    };
    let devices: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![class, pairedDevices] };
    let Some(devices) = devices else { return Vec::new() };
    devices
        .iter()
        .filter_map(|d| {
            let name: Option<Retained<NSString>> = unsafe { msg_send![&*d, name] };
            let address: Option<Retained<NSString>> = unsafe { msg_send![&*d, addressString] };
            let connected: bool = unsafe { msg_send![&*d, isConnected] };
            let name = name?.to_string();
            Some(Device {
                address: address?.to_string(),
                kind: kind(&d, &name),
                battery: if connected { battery(&d) } else { None },
                name,
                connected,
            })
        })
        .collect()
}
