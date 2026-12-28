//! A countdown timer (e.g. for Pomodoro), shown in the notch.

use std::time::{Duration, Instant};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    Running { ends_at: Instant },
    Paused { remaining: Duration },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timer {
    state: State,
    total: Duration,
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

/// What the notch shows of the timer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct TimerSnapshot {
    /// "idle", "running" or "paused".
    pub state: &'static str,
    pub remaining_secs: f64,
    pub total_secs: f64,
}

impl Timer {
    pub const fn new() -> Self {
        Self { state: State::Idle, total: Duration::ZERO }
    }

    pub fn start(&mut self, duration: Duration, now: Instant) {
        self.total = duration;
        self.state = State::Running { ends_at: now + duration };
    }

    pub fn pause(&mut self, now: Instant) {
        if let State::Running { ends_at } = self.state {
            self.state = State::Paused { remaining: ends_at.saturating_duration_since(now) };
        }
    }

    pub fn resume(&mut self, now: Instant) {
        if let State::Paused { remaining } = self.state {
            self.state = State::Running { ends_at: now + remaining };
        }
    }

    pub fn cancel(&mut self) {
        self.state = State::Idle;
    }

    /// Adds time to a running or paused timer.
    pub fn add(&mut self, extra: Duration) {
        self.total += extra;
        match &mut self.state {
            State::Running { ends_at } => *ends_at += extra,
            State::Paused { remaining } => *remaining += extra,
            State::Idle => {}
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self.state, State::Running { .. })
    }

    /// Running or paused.
    pub fn is_active(&self) -> bool {
        self.state != State::Idle
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        match self.state {
            State::Idle => Duration::ZERO,
            State::Running { ends_at } => ends_at.saturating_duration_since(now),
            State::Paused { remaining } => remaining,
        }
    }

    /// Returns true once, when a running timer reaches zero.
    pub fn tick(&mut self, now: Instant) -> bool {
        match self.state {
            State::Running { ends_at } if now >= ends_at => {
                self.state = State::Idle;
                true
            }
            _ => false,
        }
    }

    pub fn snapshot(&self, now: Instant) -> TimerSnapshot {
        TimerSnapshot {
            state: match self.state {
                State::Idle => "idle",
                State::Running { .. } => "running",
                State::Paused { .. } => "paused",
            },
            remaining_secs: self.remaining(now).as_secs_f64(),
            total_secs: self.total.as_secs_f64(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn counts_down_and_fires_once() {
        let mut t = Timer::default();
        let t0 = Instant::now();
        t.start(MIN, t0);
        assert!(t.is_running());
        assert_eq!(t.remaining(t0 + MIN / 2), MIN / 2);
        assert!(!t.tick(t0 + MIN / 2));
        assert!(t.tick(t0 + MIN));
        assert!(!t.tick(t0 + MIN * 2));
        assert!(!t.is_active());
    }

    #[test]
    fn pause_freezes_remaining_time() {
        let mut t = Timer::default();
        let t0 = Instant::now();
        t.start(MIN, t0);
        t.pause(t0 + MIN / 4);
        assert_eq!(t.remaining(t0 + MIN * 10), MIN * 3 / 4);
        assert!(!t.tick(t0 + MIN * 10));
        t.resume(t0 + MIN * 10);
        assert!(t.tick(t0 + MIN * 10 + MIN * 3 / 4));
    }

    #[test]
    fn add_extends_running_and_paused() {
        let mut t = Timer::default();
        let t0 = Instant::now();
        t.start(MIN, t0);
        t.add(MIN);
        assert_eq!(t.remaining(t0), MIN * 2);
        t.pause(t0);
        t.add(MIN);
        assert_eq!(t.snapshot(t0).remaining_secs, 180.0);
        assert_eq!(t.snapshot(t0).total_secs, 180.0);
        assert_eq!(t.snapshot(t0).state, "paused");
    }
}
