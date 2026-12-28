//! Platform-independent logic for Super-Notch.
//!
//! Nothing in this crate talks to the OS, so the notch's layout, hover
//! behaviour, live activities and timer can be unit-tested anywhere.

pub mod activity;
pub mod config;
pub mod geometry;
pub mod hover;
pub mod timer;

pub use activity::{Activities, ClosedView, DeviceKind, Peek};
pub use config::{Config, DisplayChoice, DrawnVisibility, IdleItem, Language, OpenTrigger, Page, TitleScroll, Widget, WidgetSettings, AppItem, AUTO_SLOTS, is_web_link};
pub use geometry::{NotchSize, Rect, Shape};
pub use hover::{Hover, HoverEvent, HoverInput};
pub use timer::{Timer, TimerSnapshot};
