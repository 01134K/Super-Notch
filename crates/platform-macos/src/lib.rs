//! macOS platform layer: screens and the notch window, pointer state, media
//! keys, volume and brightness, battery, Bluetooth, calendar, system stats,
//! files and haptics.

#[cfg(target_os = "macos")]
pub mod battery;
#[cfg(target_os = "macos")]
pub mod ble_battery;
#[cfg(target_os = "macos")]
pub mod bluetooth;
#[cfg(target_os = "macos")]
pub mod brightness;
#[cfg(target_os = "macos")]
pub mod calendar;
#[cfg(target_os = "macos")]
pub mod camera;
#[cfg(target_os = "macos")]
mod dl;
#[cfg(target_os = "macos")]
pub mod files;
#[cfg(target_os = "macos")]
pub mod haptics;
#[cfg(target_os = "macos")]
pub mod input;
#[cfg(target_os = "macos")]
pub mod media;
#[cfg(target_os = "macos")]
pub mod media_keys;
#[cfg(target_os = "macos")]
pub mod pasteboard;
#[cfg(target_os = "macos")]
pub mod screens;
#[cfg(target_os = "macos")]
pub mod spaces;
#[cfg(target_os = "macos")]
pub mod stats;
#[cfg(target_os = "macos")]
pub mod swipes;
#[cfg(target_os = "macos")]
pub mod volume;
#[cfg(target_os = "macos")]
pub mod window;
