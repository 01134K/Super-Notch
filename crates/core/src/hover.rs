//! Decides when the notch opens and closes from where the pointer is.
//! Fed about 60 times a second with the pointer's position relative to the
//! notch; it never looks at the clock itself, so it can be tested.

use std::time::{Duration, Instant};

use crate::config::OpenTrigger;

/// One sample of the pointer.
#[derive(Debug, Clone, Copy, Default)]
pub struct HoverInput {
    /// Over the closed notch (slightly enlarged so it is easy to hit).
    pub over_closed: bool,
    /// Over the open notch, with a small margin.
    pub over_open: bool,
    /// Near enough to drop files onto the notch.
    pub over_drop_zone: bool,
    pub button_down: bool,
    /// Files are being dragged (another app started a drag with files).
    pub dragging_files: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverEvent {
    Open { for_drop: bool },
    Close,
}

/// How long the pointer may be outside the open notch before it closes.
pub const CLOSE_DELAY: Duration = Duration::from_millis(280);

#[derive(Debug)]
pub struct Hover {
    open: bool,
    /// Since when the pointer has been resting on the closed notch.
    entered_at: Option<Instant>,
    /// Since when the pointer has been outside the open notch.
    left_at: Option<Instant>,
    was_down: bool,
    /// After closing, the pointer must leave the notch before it can open
    /// it again, or it would reopen at once.
    armed: bool,
    /// Kept open regardless of the pointer (e.g. while a file dialog is up).
    pinned: bool,
}

impl Default for Hover {
    fn default() -> Self {
        Self { open: false, entered_at: None, left_at: None, was_down: false, armed: true, pinned: false }
    }
}

impl Hover {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_pinned(&mut self, pinned: bool) {
        self.pinned = pinned;
    }

    /// Opens or closes on request (a click, a shortcut, a finished action).
    pub fn force(&mut self, open: bool) -> Option<HoverEvent> {
        if open == self.open {
            return None;
        }
        self.open = open;
        self.entered_at = None;
        self.left_at = None;
        if open {
            Some(HoverEvent::Open { for_drop: false })
        } else {
            self.armed = false;
            Some(HoverEvent::Close)
        }
    }

    pub fn update(
        &mut self,
        input: HoverInput,
        now: Instant,
        trigger: OpenTrigger,
        delay: Duration,
        open_on_drag: bool,
    ) -> Option<HoverEvent> {
        let pressed = input.button_down && !self.was_down;
        self.was_down = input.button_down;
        if self.open { self.update_open(input, now, pressed, trigger) } else { self.update_closed(input, now, pressed, trigger, delay, open_on_drag) }
    }

    fn update_closed(
        &mut self,
        input: HoverInput,
        now: Instant,
        pressed: bool,
        trigger: OpenTrigger,
        delay: Duration,
        open_on_drag: bool,
    ) -> Option<HoverEvent> {
        if !input.over_closed && !input.over_drop_zone {
            self.armed = true;
        }
        if open_on_drag && input.dragging_files && input.over_drop_zone {
            self.open = true;
            self.entered_at = None;
            return Some(HoverEvent::Open { for_drop: true });
        }
        if !input.over_closed || !self.armed {
            self.entered_at = None;
            return None;
        }
        let open = match trigger {
            OpenTrigger::Click => pressed,
            // Dragging a window or selecting text up into the notch should not open it.
            OpenTrigger::Hover if input.button_down => {
                self.entered_at = None;
                false
            }
            OpenTrigger::Hover => now.duration_since(*self.entered_at.get_or_insert(now)) >= delay,
        };
        if open {
            self.open = true;
            self.entered_at = None;
            self.left_at = None;
            return Some(HoverEvent::Open { for_drop: false });
        }
        None
    }

    fn update_open(&mut self, input: HoverInput, now: Instant, pressed: bool, trigger: OpenTrigger) -> Option<HoverEvent> {
        if self.pinned || input.over_open {
            self.left_at = None;
            return None;
        }
        let close = match trigger {
            OpenTrigger::Click if pressed => true,
            // A drag that started inside (moving a file out of the shelf,
            // scrubbing the song) keeps it open until the button is released.
            _ if input.button_down => {
                self.left_at = None;
                false
            }
            OpenTrigger::Click => false,
            OpenTrigger::Hover => now.duration_since(*self.left_at.get_or_insert(now)) >= CLOSE_DELAY,
        };
        if close { self.force(false) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELAY: Duration = Duration::from_millis(100);

    fn over() -> HoverInput {
        HoverInput { over_closed: true, over_open: true, over_drop_zone: true, ..Default::default() }
    }

    fn away() -> HoverInput {
        HoverInput::default()
    }

    fn step(h: &mut Hover, input: HoverInput, t: Instant, trigger: OpenTrigger) -> Option<HoverEvent> {
        h.update(input, t, trigger, DELAY, true)
    }

    #[test]
    fn hover_opens_after_delay_and_closes_after_leaving() {
        let mut h = Hover::default();
        let t = Instant::now();
        assert_eq!(step(&mut h, over(), t, OpenTrigger::Hover), None);
        assert_eq!(step(&mut h, over(), t + DELAY, OpenTrigger::Hover), Some(HoverEvent::Open { for_drop: false }));
        let t = t + DELAY;
        assert_eq!(step(&mut h, away(), t, OpenTrigger::Hover), None);
        assert_eq!(step(&mut h, away(), t + CLOSE_DELAY, OpenTrigger::Hover), Some(HoverEvent::Close));
    }

    #[test]
    fn passing_by_quickly_does_not_open() {
        let mut h = Hover::default();
        let t = Instant::now();
        step(&mut h, over(), t, OpenTrigger::Hover);
        step(&mut h, away(), t + DELAY / 2, OpenTrigger::Hover);
        assert_eq!(step(&mut h, over(), t + DELAY, OpenTrigger::Hover), None);
    }

    #[test]
    fn coming_back_in_time_keeps_it_open() {
        let mut h = Hover::default();
        let t = Instant::now();
        h.force(true);
        step(&mut h, away(), t, OpenTrigger::Hover);
        assert_eq!(step(&mut h, over(), t + CLOSE_DELAY / 2, OpenTrigger::Hover), None);
        assert_eq!(step(&mut h, away(), t + CLOSE_DELAY, OpenTrigger::Hover), None);
        assert!(h.is_open());
    }

    #[test]
    fn must_leave_before_reopening() {
        let mut h = Hover::default();
        let t = Instant::now();
        h.force(true);
        h.force(false);
        assert_eq!(step(&mut h, over(), t, OpenTrigger::Hover), None);
        assert_eq!(step(&mut h, over(), t + DELAY * 3, OpenTrigger::Hover), None);
        step(&mut h, away(), t + DELAY * 4, OpenTrigger::Hover);
        step(&mut h, over(), t + DELAY * 5, OpenTrigger::Hover);
        assert!(step(&mut h, over(), t + DELAY * 6, OpenTrigger::Hover).is_some());
    }

    #[test]
    fn holding_the_button_neither_opens_nor_closes() {
        let mut h = Hover::default();
        let t = Instant::now();
        let held = HoverInput { button_down: true, ..over() };
        step(&mut h, held, t, OpenTrigger::Hover);
        assert_eq!(step(&mut h, held, t + DELAY * 2, OpenTrigger::Hover), None);

        h.force(true);
        let dragging_out = HoverInput { button_down: true, ..away() };
        assert_eq!(step(&mut h, dragging_out, t + DELAY * 10, OpenTrigger::Hover), None);
        assert!(h.is_open());
    }

    #[test]
    fn dragging_files_opens_for_drop() {
        let mut h = Hover::default();
        let input = HoverInput { over_drop_zone: true, button_down: true, dragging_files: true, ..Default::default() };
        assert_eq!(step(&mut h, input, Instant::now(), OpenTrigger::Click), Some(HoverEvent::Open { for_drop: true }));

        let mut h = Hover::default();
        assert_eq!(h.update(input, Instant::now(), OpenTrigger::Hover, DELAY, false), None);
    }

    #[test]
    fn click_mode_opens_on_press_and_closes_on_outside_press() {
        let mut h = Hover::default();
        let t = Instant::now();
        assert_eq!(step(&mut h, over(), t + DELAY * 5, OpenTrigger::Click), None);
        let press = HoverInput { button_down: true, ..over() };
        assert!(step(&mut h, press, t, OpenTrigger::Click).is_some());
        step(&mut h, over(), t, OpenTrigger::Click);
        // Leaving alone does not close it in click mode.
        assert_eq!(step(&mut h, away(), t + CLOSE_DELAY * 4, OpenTrigger::Click), None);
        let outside_press = HoverInput { button_down: true, ..away() };
        assert_eq!(step(&mut h, outside_press, t + CLOSE_DELAY * 5, OpenTrigger::Click), Some(HoverEvent::Close));
    }

    #[test]
    fn pinned_stays_open() {
        let mut h = Hover::default();
        let t = Instant::now();
        h.force(true);
        h.set_pinned(true);
        step(&mut h, away(), t, OpenTrigger::Hover);
        assert_eq!(step(&mut h, away(), t + CLOSE_DELAY * 3, OpenTrigger::Hover), None);
    }
}
