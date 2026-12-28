//! Sizes of the notch's black shape in each state and where it sits on
//! screen. All values are in points, in global display coordinates with the
//! origin at the top left of the main display (y grows downwards).

use serde::Serialize;

use crate::{
    activity::{ClosedView, Peek},
    config::IdleItem,
};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }

    /// Grows the rect by `dx` on both sides and `dy` at the bottom. The top
    /// stays put: it is the edge of the screen.
    pub fn grown(&self, dx: f64, dy: f64) -> Self {
        Self::new(self.x - dx, self.y, self.width + 2.0 * dx, self.height + dy)
    }
}

/// Size of the camera notch, or of the drawn notch on other displays.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct NotchSize {
    pub width: f64,
    pub height: f64,
}

impl Default for NotchSize {
    /// The notch of a 14" MacBook Pro.
    fn default() -> Self {
        Self { width: 185.0, height: 32.0 }
    }
}

/// Size of the black shape, centered under the top edge of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Shape {
    pub width: f64,
    pub height: f64,
}

/// Width of the open notch with a 3-slot page; each slot more adds
/// `SLOT_STEP` (a slot and the gap before it).
pub const OPEN_WIDTH: f64 = 640.0;
const SLOT_STEP: f64 = (OPEN_WIDTH - 36.0 + 12.0) / 3.0;
/// Height of the open notch below the camera row.
pub const OPEN_BODY_HEIGHT: f64 = 172.0;
/// The window is fixed in size and transparent around the shape, so the
/// shape can animate without the window resizing. It has room for the open
/// shape, its rounded "ears" and its shadow.
pub const WINDOW_WIDTH: f64 = 930.0;
pub const WINDOW_HEIGHT: f64 = 270.0;

/// Width of each wing beside the camera for a closed view.
fn wing(notch: NotchSize, view: &ClosedView) -> f64 {
    match view {
        ClosedView::Idle => 0.0,
        // A square for the album art.
        ClosedView::Media => notch.height + 2.0,
        ClosedView::Timer => 62.0,
        ClosedView::Peek { peek } => match peek {
            Peek::Volume { .. } | Peek::Brightness { .. } => 104.0,
            Peek::Device { .. } => 128.0,
            _ => 96.0,
        },
    }
}

/// Room each idle item takes in the drawn notch.
fn item_width(item: IdleItem) -> f64 {
    match item {
        IdleItem::Clock => 40.0,
        IdleItem::Date => 84.0,
        IdleItem::NowPlaying => 150.0,
        IdleItem::Battery => 52.0,
        IdleItem::Cpu => 54.0,
        IdleItem::Memory => 54.0,
    }
}

/// Padding at each end of the drawn notch and between its items.
const DRAWN_PADDING: f64 = 14.0;
const DRAWN_GAP: f64 = 14.0;
/// Title width beside the artwork in the drawn notch.
const DRAWN_TITLE: f64 = 150.0;

impl Shape {
    /// The closed shape around a camera notch: content goes in wings on
    /// either side of the camera.
    pub fn closed(notch: NotchSize, view: &ClosedView) -> Self {
        Self { width: notch.width + 2.0 * wing(notch, view), height: notch.height }
    }

    /// The closed shape on a display without a camera notch. Nothing hides
    /// the middle, so content sits side by side and the shape is only as wide
    /// as it needs to be (but at least `notch.width`). Idle, it shows `items`.
    /// `hidden` collapses it to nothing (zero height).
    pub fn closed_drawn(notch: NotchSize, view: &ClosedView, items: &[IdleItem], hidden: bool) -> Self {
        if hidden {
            return Self { width: notch.width, height: 0.0 };
        }
        let content = match view {
            ClosedView::Idle if items.is_empty() => 0.0,
            ClosedView::Idle => {
                items.iter().copied().map(item_width).sum::<f64>() + DRAWN_GAP * (items.len() - 1) as f64
            }
            // Artwork, title, level meter.
            ClosedView::Media => (notch.height - 10.0) + 8.0 + DRAWN_TITLE + 12.0 + 20.0,
            // Both wings next to each other.
            _ => 2.0 * wing(notch, view),
        };
        Self { width: notch.width.max(content + 2.0 * DRAWN_PADDING), height: notch.height }
    }

    /// The open shape, for a page `slots` wide, at `scale` times the
    /// normal size. The camera row stays the notch's height.
    pub fn open(notch: NotchSize, slots: u8, scale: f64) -> Self {
        let width = (OPEN_WIDTH + (slots.max(3) - 3) as f64 * SLOT_STEP) * scale;
        Self {
            width: width.round().max(notch.width + 360.0),
            height: (notch.height + OPEN_BODY_HEIGHT * scale).round(),
        }
    }

    /// Where the shape is on a screen whose frame is `screen`.
    pub fn on(&self, screen: Rect) -> Rect {
        Rect::new(screen.x + (screen.width - self.width) / 2.0, screen.y, self.width, self.height)
    }
}

/// Where the window goes on a screen whose frame is `screen`, with room for
/// the open notch at `scale` times the normal size.
pub fn window_frame(screen: Rect, scale: f64) -> Rect {
    let (width, height) = ((WINDOW_WIDTH * scale.max(1.0)).round(), (WINDOW_HEIGHT * scale.max(1.0)).round());
    Rect::new(screen.x + (screen.width - width) / 2.0, screen.y, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_is_just_the_notch() {
        let n = NotchSize::default();
        assert_eq!(Shape::closed(n, &ClosedView::Idle), Shape { width: n.width, height: n.height });
    }

    #[test]
    fn wings_grow_symmetrically_and_fit_the_window() {
        let n = NotchSize::default();
        let screen = Rect::new(0.0, 0.0, 1512.0, 982.0);
        let notch = Shape::closed(n, &ClosedView::Idle).on(screen);
        let media = Shape::closed(n, &ClosedView::Media).on(screen);
        assert!((notch.x + notch.width / 2.0 - (media.x + media.width / 2.0)).abs() < 1e-9);
        let open = Shape::open(n, 3, 1.0);
        assert_eq!(open.width, OPEN_WIDTH);
        let wide = Shape::open(n, 4, 1.0);
        assert_eq!(wide.width, 845.0);
        assert!(wide.width + 40.0 <= WINDOW_WIDTH);
        assert!(open.height + 30.0 <= WINDOW_HEIGHT);
        // Larger, the window grows with it.
        let screen = Rect::new(0.0, 0.0, 1512.0, 982.0);
        for scale in [0.9, 1.15, 1.3] {
            let open = Shape::open(n, 4, scale);
            let frame = window_frame(screen, scale);
            assert!(open.width + 40.0 <= frame.width && open.height + 30.0 <= frame.height, "{scale}");
        }
    }

    #[test]
    fn shape_on_second_display() {
        let screen = Rect::new(-1920.0, -200.0, 1920.0, 1080.0);
        let r = Shape { width: 200.0, height: 30.0 }.on(screen);
        assert_eq!(r, Rect::new(-1060.0, -200.0, 200.0, 30.0));
        assert!(r.contains(-1000.0, -190.0));
        assert!(!r.contains(-1000.0, -170.0));
    }

    #[test]
    fn drawn_notch_fits_its_content() {
        let n = NotchSize { width: 120.0, height: 24.0 };
        let idle = Shape::closed_drawn(n, &ClosedView::Idle, &[], false);
        assert_eq!(idle, Shape { width: 120.0, height: 24.0 });
        let clock = Shape::closed_drawn(n, &ClosedView::Idle, &[IdleItem::Clock], false);
        assert_eq!(clock.width, 120.0);
        let three = [IdleItem::Clock, IdleItem::NowPlaying, IdleItem::Battery];
        let wide = Shape::closed_drawn(n, &ClosedView::Idle, &three, false);
        assert_eq!(wide.width, 40.0 + 150.0 + 52.0 + 2.0 * 14.0 + 2.0 * 14.0);
        assert!(wide.width + 40.0 <= WINDOW_WIDTH);
        // No camera to go around: a peek is narrower than around a real notch.
        let peek = ClosedView::Peek { peek: Peek::TimerDone };
        assert!(Shape::closed_drawn(n, &peek, &[], false).width < Shape::closed(n, &peek).width);
    }

    #[test]
    fn hidden_drawn_notch_has_no_height() {
        let n = NotchSize { width: 190.0, height: 24.0 };
        assert_eq!(Shape::closed_drawn(n, &ClosedView::Idle, &[IdleItem::Clock], true).height, 0.0);
        assert_eq!(Shape::closed_drawn(n, &ClosedView::Media, &[], true).height, 0.0);
        assert_eq!(Shape::closed_drawn(n, &ClosedView::Media, &[], false).height, 24.0);
    }

    #[test]
    fn grown_keeps_top_edge() {
        let r = Rect::new(10.0, 0.0, 100.0, 30.0).grown(5.0, 8.0);
        assert_eq!(r, Rect::new(5.0, 0.0, 110.0, 38.0));
    }
}
