//! Output volume and mute of the default output device via CoreAudio.

use std::{ffi::c_void, mem::size_of, ptr};

type AudioObjectId = u32;

#[repr(C)]
struct PropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectHasProperty(id: AudioObjectId, address: *const PropertyAddress) -> u8;
    fn AudioObjectGetPropertyData(
        id: AudioObjectId,
        address: *const PropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
        id: AudioObjectId,
        address: *const PropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: u32,
        data: *const c_void,
    ) -> i32;
}

const fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

const SYSTEM_OBJECT: AudioObjectId = 1;
const DEFAULT_OUTPUT_DEVICE: u32 = fourcc(b"dOut");
const VIRTUAL_MAIN_VOLUME: u32 = fourcc(b"vmvc");
const VOLUME_SCALAR: u32 = fourcc(b"volm");
const MUTE: u32 = fourcc(b"mute");
const SCOPE_GLOBAL: u32 = fourcc(b"glob");
const SCOPE_OUTPUT: u32 = fourcc(b"outp");
const ELEMENT_MAIN: u32 = 0;

fn address(selector: u32, scope: u32, element: u32) -> PropertyAddress {
    PropertyAddress { selector, scope, element }
}

fn get<T: Default>(id: AudioObjectId, addr: &PropertyAddress) -> Option<T> {
    let mut value = T::default();
    let mut size = size_of::<T>() as u32;
    let status = unsafe {
        AudioObjectGetPropertyData(id, addr, 0, ptr::null(), &mut size, &mut value as *mut T as *mut c_void)
    };
    (status == 0).then_some(value)
}

fn set<T>(id: AudioObjectId, addr: &PropertyAddress, value: T) -> bool {
    let status = unsafe {
        AudioObjectSetPropertyData(id, addr, 0, ptr::null(), size_of::<T>() as u32, &value as *const T as *const c_void)
    };
    status == 0
}

fn has(id: AudioObjectId, addr: &PropertyAddress) -> bool {
    unsafe { AudioObjectHasProperty(id, addr) != 0 }
}

fn default_output() -> Option<AudioObjectId> {
    get::<AudioObjectId>(SYSTEM_OBJECT, &address(DEFAULT_OUTPUT_DEVICE, SCOPE_GLOBAL, ELEMENT_MAIN))
        .filter(|&id| id != 0)
}

/// Volume properties to use: the virtual main volume, or per-channel (L/R)
/// volumes for devices that do not expose one.
fn volume_addresses(device: AudioObjectId) -> Vec<PropertyAddress> {
    let main = address(VIRTUAL_MAIN_VOLUME, SCOPE_OUTPUT, ELEMENT_MAIN);
    if has(device, &main) {
        return vec![main];
    }
    [1, 2]
        .into_iter()
        .map(|channel| address(VOLUME_SCALAR, SCOPE_OUTPUT, channel))
        .filter(|a| has(device, a))
        .collect()
}

/// Current output volume `0.0..=1.0`, or `None` if the device has no volume control.
pub fn get_volume() -> Option<f32> {
    let device = default_output()?;
    let addrs = volume_addresses(device);
    let values: Vec<f32> = addrs.iter().filter_map(|a| get::<f32>(device, a)).collect();
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f32>() / values.len() as f32)
}

/// Sets the output volume; mutes at 0 and unmutes above it. Returns whether it worked.
pub fn set_volume(volume: f32) -> bool {
    let Some(device) = default_output() else {
        return false;
    };
    let volume = volume.clamp(0.0, 1.0);
    let ok = volume_addresses(device)
        .iter()
        .fold(false, |ok, a| set(device, a, volume) || ok);

    let mute = address(MUTE, SCOPE_OUTPUT, ELEMENT_MAIN);
    if has(device, &mute) {
        set::<u32>(device, &mute, (volume <= 0.001) as u32);
    }
    ok
}

pub fn is_muted() -> bool {
    let mute = address(MUTE, SCOPE_OUTPUT, ELEMENT_MAIN);
    default_output()
        .filter(|&device| has(device, &mute))
        .and_then(|device| get::<u32>(device, &mute))
        .is_some_and(|m| m != 0)
}

/// Mutes or unmutes without touching the volume. Returns whether it worked.
pub fn set_muted(muted: bool) -> bool {
    let mute = address(MUTE, SCOPE_OUTPUT, ELEMENT_MAIN);
    default_output()
        .filter(|&device| has(device, &mute))
        .is_some_and(|device| set::<u32>(device, &mute, muted as u32))
}

