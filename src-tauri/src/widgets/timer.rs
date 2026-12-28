//! The countdown timer in the notch's Tools tab and closed wings.

use std::{
    process::Command,
    sync::{Mutex, OnceLock},
    thread::{self, Thread},
    time::{Duration, Instant},
};

use super_notch_core::{Peek, Timer, TimerSnapshot};
use super_notch_macos::haptics;
use tauri::{AppHandle, Emitter};

use crate::notch;

const EVENT: &str = "timer";
const DONE_SOUND: &str = "/System/Library/Sounds/Glass.aiff";

static TIMER: Mutex<Timer> = Mutex::new(Timer::new());
/// The thread that counts down; it sleeps while no timer runs.
static TICKER: OnceLock<Thread> = OnceLock::new();

fn timer() -> std::sync::MutexGuard<'static, Timer> {
    TIMER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Running or paused.
pub fn is_active() -> bool {
    timer().is_active()
}

pub fn snapshot() -> TimerSnapshot {
    timer().snapshot(Instant::now())
}

fn emit(app: &AppHandle) {
    let _ = app.emit(EVENT, snapshot());
}

pub fn init(app: &AppHandle) {
    let app = app.clone();
    let ticker = thread::spawn(move || {
        let mut last_second = None;
        loop {
            if timer().is_running() {
                thread::sleep(Duration::from_millis(200));
            } else {
                // Until `update` starts or resumes one.
                thread::park();
                continue;
            }
            let now = Instant::now();
            let (done, active, second) = {
                let mut t = timer();
                let done = t.tick(now);
                (done, t.is_running(), t.remaining(now).as_secs())
            };
            if done {
                notch::peek(Peek::TimerDone);
                haptics::tick();
                let _ = Command::new("/usr/bin/afplay").arg(DONE_SOUND).spawn();
                emit(&app);
                last_second = None;
            } else if active && last_second != Some(second) {
                last_second = Some(second);
                emit(&app);
            }
        }
    });
    let _ = TICKER.set(ticker.thread().clone());
}

/// Applies `f` to the timer and tells every window.
pub fn update(app: &AppHandle, f: impl FnOnce(&mut Timer, Instant)) -> TimerSnapshot {
    let now = Instant::now();
    f(&mut timer(), now);
    if let Some(ticker) = TICKER.get() {
        ticker.unpark();
    }
    emit(app);
    snapshot()
}
