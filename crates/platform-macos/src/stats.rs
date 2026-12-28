//! CPU and GPU load, memory use and network throughput, as Activity
//! Monitor shows them.

// libc deprecates its Mach bindings in favour of the `mach2` crate, but they
// still work and save a dependency.
#![allow(deprecated)]

use std::{ffi::c_void, mem, ptr, time::Instant};

use core_foundation::{
    base::{CFType, TCFType},
    dictionary::CFDictionary,
    number::CFNumber,
    string::{CFString, CFStringRef},
};

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOServiceMatching(name: *const std::ffi::c_char) -> *mut c_void;
    fn IOServiceGetMatchingServices(main_port: u32, matching: *mut c_void, iterator: *mut u32) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IORegistryEntryCreateCFProperty(entry: u32, key: CFStringRef, allocator: *const c_void, options: u32) -> *const c_void;
}

#[derive(Debug, Clone, Copy, Default)]
struct Sample {
    /// CPU ticks: busy, total.
    busy: u64,
    total: u64,
    rx: u64,
    tx: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stats {
    /// 0.0–1.0
    pub cpu: f32,
    /// 0.0–1.0; `None` when the GPU does not report it.
    pub gpu: Option<f32>,
    pub memory_used: u64,
    pub memory_total: u64,
    /// Bytes per second.
    pub net_in: f64,
    pub net_out: f64,
}


fn cpu_ticks() -> (u64, u64) {
    let mut info: libc::host_cpu_load_info = unsafe { mem::zeroed() };
    let mut count = libc::HOST_CPU_LOAD_INFO_COUNT;
    let ok = unsafe {
        libc::host_statistics(
            libc::mach_host_self(),
            libc::HOST_CPU_LOAD_INFO,
            &mut info as *mut _ as *mut i32,
            &mut count,
        )
    } == 0;
    if !ok {
        return (0, 0);
    }
    // user, system, idle, nice
    let t = info.cpu_ticks.map(|v| v as u64);
    (t[0] + t[1] + t[3], t.iter().sum())
}

/// GPU load as Activity Monitor's GPU History shows it: the busiest GPU's
/// "Device Utilization %" from its IOAccelerator statistics.
fn gpu() -> Option<f32> {
    let mut iterator = 0u32;
    // IOServiceGetMatchingServices takes ownership of the matching dictionary.
    if unsafe { IOServiceGetMatchingServices(0, IOServiceMatching(c"IOAccelerator".as_ptr()), &mut iterator) } != 0 {
        return None;
    }
    let key = CFString::new("PerformanceStatistics");
    let mut busiest: Option<f32> = None;
    loop {
        let entry = unsafe { IOIteratorNext(iterator) };
        if entry == 0 {
            break;
        }
        let stats = unsafe { IORegistryEntryCreateCFProperty(entry, key.as_concrete_TypeRef(), ptr::null(), 0) };
        unsafe { IOObjectRelease(entry) };
        if stats.is_null() {
            continue;
        }
        let stats = unsafe { CFType::wrap_under_create_rule(stats) };
        let percent = stats
            .downcast::<CFDictionary>()
            .and_then(|d| {
                d.find(CFString::new("Device Utilization %").as_CFTypeRef() as *const c_void)
                    .map(|v| unsafe { CFNumber::wrap_under_get_rule(*v as _) })
            })
            .and_then(|n| n.to_f64());
        if let Some(p) = percent {
            let load = (p / 100.0).clamp(0.0, 1.0) as f32;
            busiest = Some(busiest.map_or(load, |b| b.max(load)));
        }
    }
    unsafe { IOObjectRelease(iterator) };
    busiest
}

/// Used memory as Activity Monitor counts it: app memory + wired + compressed.
fn memory() -> (u64, u64) {
    let mut total = 0u64;
    let mut size = mem::size_of::<u64>();
    unsafe {
        libc::sysctlbyname(c"hw.memsize".as_ptr(), &mut total as *mut u64 as *mut _, &mut size, ptr::null_mut(), 0);
    }
    let mut vm: libc::vm_statistics64 = unsafe { mem::zeroed() };
    let mut count = libc::HOST_VM_INFO64_COUNT;
    let ok = unsafe {
        libc::host_statistics64(libc::mach_host_self(), libc::HOST_VM_INFO64, &mut vm as *mut _ as *mut i32, &mut count)
    } == 0;
    if !ok {
        return (0, total);
    }
    let page = unsafe { libc::vm_page_size } as u64;
    let app = (vm.internal_page_count as u64).saturating_sub(vm.purgeable_count as u64);
    let used = (app + vm.wire_count as u64 + vm.compressor_page_count as u64) * page;
    (used.min(total), total)
}

/// Bytes received and sent on every interface but loopback. The counters
/// are 32-bit and wrap, so only differences between samples are meaningful.
fn network() -> (u64, u64) {
    let mut addrs: *mut libc::ifaddrs = ptr::null_mut();
    if unsafe { libc::getifaddrs(&mut addrs) } != 0 {
        return (0, 0);
    }
    let (mut rx, mut tx) = (0u64, 0u64);
    let mut cur = addrs;
    while !cur.is_null() {
        let a = unsafe { &*cur };
        let is_link = !a.ifa_addr.is_null() && unsafe { (*a.ifa_addr).sa_family } as i32 == libc::AF_LINK;
        let loopback = a.ifa_flags & libc::IFF_LOOPBACK as u32 != 0;
        if is_link && !loopback && !a.ifa_data.is_null() {
            let data = unsafe { &*(a.ifa_data as *const libc::if_data) };
            rx += data.ifi_ibytes as u64;
            tx += data.ifi_obytes as u64;
        }
        cur = a.ifa_next;
    }
    unsafe { libc::freeifaddrs(addrs) };
    (rx, tx)
}

fn sample() -> Sample {
    let (busy, total) = cpu_ticks();
    let (rx, tx) = network();
    Sample { busy, total, rx, tx }
}

/// Keeps the previous sample, since load and throughput are differences.
pub struct Sampler {
    last: Sample,
    at: Instant,
}

impl Default for Sampler {
    fn default() -> Self {
        Self { last: sample(), at: Instant::now() }
    }
}

/// Difference of two wrapping 32-bit interface counters summed into u64s.
fn counter_delta(now: u64, before: u64) -> u64 {
    if now >= before { now - before } else { (now + (1 << 32)).saturating_sub(before) }
}

impl Sampler {
    pub fn read(&mut self) -> Stats {
        let now = sample();
        let secs = self.at.elapsed().as_secs_f64().max(0.001);
        let total = now.total.saturating_sub(self.last.total);
        let cpu = if total == 0 { 0.0 } else { now.busy.saturating_sub(self.last.busy) as f32 / total as f32 };
        let (memory_used, memory_total) = memory();
        let stats = Stats {
            cpu: cpu.clamp(0.0, 1.0),
            gpu: gpu(),
            memory_used,
            memory_total,
            net_in: counter_delta(now.rx, self.last.rx) as f64 / secs,
            net_out: counter_delta(now.tx, self.last.tx) as f64 / secs,
        };
        self.last = now;
        self.at = Instant::now();
        stats
    }
}
