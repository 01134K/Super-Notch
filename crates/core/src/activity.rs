//! Live activities: what the closed notch shows beside the camera.
//!
//! Short-lived *peeks* (a volume change, a charger plugged in, AirPods
//! connecting) take turns; when none is showing, a running timer or the
//! music that is playing keeps the notch's wings out.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Headphones,
    Keyboard,
    Mouse,
    Other,
}

/// A short notice shown in the closed notch.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Peek {
    Volume { value: f32, muted: bool },
    Brightness { value: f32 },
    /// The charger was plugged in (`charging`) or pulled out.
    Power { percent: u8, charging: bool },
    LowBattery { percent: u8 },
    Device { name: String, device: DeviceKind, connected: bool, battery: Option<u8> },
    TimerDone,
    ShelfAdded { count: usize },
}

impl Peek {
    /// Volume and brightness follow the keys, so they show at once and
    /// replace each other instead of queueing.
    fn is_level(&self) -> bool {
        matches!(self, Peek::Volume { .. } | Peek::Brightness { .. })
    }

    fn duration(&self) -> Duration {
        match self {
            Peek::Volume { .. } | Peek::Brightness { .. } => Duration::from_millis(1500),
            Peek::TimerDone => Duration::from_secs(6),
            _ => Duration::from_millis(2800),
        }
    }
}

/// What the closed notch shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "view", rename_all = "snake_case")]
pub enum ClosedView {
    /// Just the notch.
    Idle,
    /// Album art on the left, a level meter on the right.
    Media,
    /// The time left on the right.
    Timer,
    Peek { peek: Peek },
}

/// Queue of peeks; at most one shows at a time.
#[derive(Debug, Default)]
pub struct Activities {
    current: Option<(Peek, Instant)>,
    queue: VecDeque<Peek>,
}

const MAX_QUEUED: usize = 4;

impl Activities {
    pub fn push(&mut self, peek: Peek, now: Instant) {
        self.advance(now);
        let until = now + peek.duration();
        match &self.current {
            None => self.current = Some((peek, until)),
            Some(_) if peek.is_level() => {
                // A key press interrupts whatever is showing; the interrupted
                // notice is dropped rather than shown again later.
                self.current = Some((peek, until));
            }
            Some((shown, _)) if shown.is_level() => {
                // Let the level finish; notices wait behind it.
                self.enqueue(peek);
            }
            Some(_) => self.enqueue(peek),
        }
    }

    fn enqueue(&mut self, peek: Peek) {
        // A newer notice of the same kind (e.g. two power changes) replaces the older.
        self.queue.retain(|p| std::mem::discriminant(p) != std::mem::discriminant(&peek));
        if self.queue.len() < MAX_QUEUED {
            self.queue.push_back(peek);
        }
    }

    fn advance(&mut self, now: Instant) {
        while self.current.as_ref().is_some_and(|(_, until)| now >= *until) {
            self.current = self.queue.pop_front().map(|p| {
                let until = now + p.duration();
                (p, until)
            });
        }
    }

    /// The peek on show right now, if any.
    pub fn current(&mut self, now: Instant) -> Option<&Peek> {
        self.advance(now);
        self.current.as_ref().map(|(p, _)| p)
    }

    /// Drops every peek, e.g. when the notch opens and shows everything anyway.
    pub fn clear(&mut self) {
        self.current = None;
        self.queue.clear();
    }

    pub fn closed_view(&mut self, now: Instant, timer_running: bool, media_playing: bool) -> ClosedView {
        if let Some(peek) = self.current(now) {
            return ClosedView::Peek { peek: peek.clone() };
        }
        if timer_running {
            ClosedView::Timer
        } else if media_playing {
            ClosedView::Media
        } else {
            ClosedView::Idle
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power() -> Peek {
        Peek::Power { percent: 50, charging: true }
    }

    #[test]
    fn falls_back_to_timer_then_media() {
        let mut a = Activities::default();
        let now = Instant::now();
        assert_eq!(a.closed_view(now, false, false), ClosedView::Idle);
        assert_eq!(a.closed_view(now, false, true), ClosedView::Media);
        assert_eq!(a.closed_view(now, true, true), ClosedView::Timer);
    }

    #[test]
    fn peeks_take_turns_and_expire() {
        let mut a = Activities::default();
        let t0 = Instant::now();
        a.push(power(), t0);
        a.push(Peek::TimerDone, t0);
        assert_eq!(a.current(t0), Some(&power()));
        let t1 = t0 + Duration::from_secs(3);
        assert_eq!(a.current(t1), Some(&Peek::TimerDone));
        let t2 = t1 + Duration::from_secs(7);
        assert_eq!(a.current(t2), None);
        assert_eq!(a.closed_view(t2, false, true), ClosedView::Media);
    }

    #[test]
    fn levels_interrupt_and_replace_each_other() {
        let mut a = Activities::default();
        let t0 = Instant::now();
        a.push(power(), t0);
        a.push(Peek::Volume { value: 0.5, muted: false }, t0);
        a.push(Peek::Volume { value: 0.6, muted: false }, t0);
        assert_eq!(a.current(t0), Some(&Peek::Volume { value: 0.6, muted: false }));
        a.push(Peek::Brightness { value: 0.3 }, t0);
        assert_eq!(a.current(t0), Some(&Peek::Brightness { value: 0.3 }));
        // The interrupted notice is not shown afterwards.
        assert_eq!(a.current(t0 + Duration::from_secs(2)), None);
    }

    #[test]
    fn notices_wait_behind_a_level() {
        let mut a = Activities::default();
        let t0 = Instant::now();
        a.push(Peek::Volume { value: 0.5, muted: false }, t0);
        a.push(power(), t0);
        assert!(matches!(a.current(t0), Some(Peek::Volume { .. })));
        assert_eq!(a.current(t0 + Duration::from_secs(2)), Some(&power()));
    }

    #[test]
    fn newer_notice_of_same_kind_replaces_queued() {
        let mut a = Activities::default();
        let t0 = Instant::now();
        a.push(Peek::TimerDone, t0);
        a.push(power(), t0);
        a.push(Peek::Power { percent: 51, charging: false }, t0);
        let t1 = t0 + Duration::from_secs(7);
        assert_eq!(a.current(t1), Some(&Peek::Power { percent: 51, charging: false }));
    }
}
