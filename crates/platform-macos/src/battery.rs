//! Internal battery level and charger state via IOKit's power sources.

use core_foundation::{
    array::{CFArray, CFArrayRef},
    base::{CFType, CFTypeRef, TCFType},
    boolean::CFBoolean,
    dictionary::{CFDictionary, CFDictionaryRef},
    number::CFNumber,
    string::CFString,
};

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
    fn IOPSCopyPowerSourcesList(blob: CFTypeRef) -> CFArrayRef;
    fn IOPSGetPowerSourceDescription(blob: CFTypeRef, source: CFTypeRef) -> CFDictionaryRef;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
    /// On the charger, charging or not (e.g. held at 80%).
    pub plugged: bool,
}

/// The internal battery, or `None` on Macs without one.
pub fn read() -> Option<Battery> {
    unsafe {
        let blob = IOPSCopyPowerSourcesInfo();
        if blob.is_null() {
            return None;
        }
        let blob = CFType::wrap_under_create_rule(blob);
        let list = IOPSCopyPowerSourcesList(blob.as_CFTypeRef());
        if list.is_null() {
            return None;
        }
        let list: CFArray<CFType> = CFArray::wrap_under_create_rule(list);
        list.iter().find_map(|source| {
            let desc = IOPSGetPowerSourceDescription(blob.as_CFTypeRef(), source.as_CFTypeRef());
            if desc.is_null() {
                return None;
            }
            let desc: CFDictionary<CFString, CFType> = CFDictionary::wrap_under_get_rule(desc);
            let get = |key: &str| desc.find(CFString::new(key)).map(|v| v.clone());
            let text = |key: &str| get(key).and_then(|v| v.downcast::<CFString>()).map(|s| s.to_string());
            let number = |key: &str| get(key).and_then(|v| v.downcast::<CFNumber>()).and_then(|n| n.to_i64());
            if text("Type").as_deref() != Some("InternalBattery") {
                return None;
            }
            let current = number("Current Capacity")?;
            let max = number("Max Capacity").filter(|&m| m > 0).unwrap_or(100);
            Some(Battery {
                percent: (current * 100 / max).clamp(0, 100) as u8,
                charging: get("Is Charging").and_then(|v| v.downcast::<CFBoolean>()).is_some_and(bool::from),
                plugged: text("Power Source State").as_deref() == Some("AC Power"),
            })
        })
    }
}
