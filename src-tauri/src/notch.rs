//! The notch window: places it over the camera notch, watches the pointer
//! to open and close it, and tells the page what to draw.
//!
//! The window is fixed in size, transparent and ignores the mouse while the
//! notch is closed, so the menu bar under it keeps working. A loop samples
//! the pointer (60 Hz near the notch, 20 Hz elsewhere) and feeds
//! [`Hover`]; the black shape itself animates in CSS.

use std::{
    sync::{LazyLock, Mutex},
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use super_notch_core::{
    geometry::window_frame, Activities, ClosedView, Config, DisplayChoice, DrawnVisibility, Hover, HoverEvent, HoverInput,
    IdleItem, NotchSize, Peek, Rect, Shape, Widget,
};
use super_notch_macos::{
    haptics, input,
    media_keys::{self, SpaceKey},
    screens::Screen,
    spaces::{self, FullScreen},
    swipes::{self, Swipe},
    window,
};
use tauri::{AppHandle, Emitter, Manager};

use crate::{config_store, live, media, on_main, timer};

pub const NOTCH_WINDOW: &str = "notch";
const STATE_EVENT: &str = "notch-state";
const FRAME: Duration = Duration::from_millis(16);
const IDLE_FRAME: Duration = Duration::from_millis(50);
/// Displays are re-read this often, to follow monitors being plugged in or
/// rearranged.
const SCREEN_CHECK: Duration = Duration::from_secs(2);
/// How often to look for Mission Control and full-screen apps; more often
/// while a display shows a full-screen app, to follow its menu bar closely.
const MISSION_CONTROL_CHECK: Duration = Duration::from_millis(200);
const FULL_SCREEN_CHECK: Duration = Duration::from_millis(50);
/// While nothing shows (the camera notch hides an idle shape) and the pointer
/// is far away, hiding for Mission Control would change nothing, so it is
/// looked for less often. It is looked for again at once when that ends.
const QUIET_CHECK: Duration = Duration::from_secs(1);
/// A Space shortcut or swipe tucks the notch away until the switch is done
/// (each swipe event extends it); this brings it back if no switch follows
/// (e.g. already on the last Space, or a swipe let go of halfway). macOS
/// says the Space changed only once its slide is over, about 1.1 s after a
/// shortcut, so this has to be longer than that: shorter, the notch came
/// back mid-slide and hid again when the switch was announced.
const SPACE_KEY_TUCK: Duration = Duration::from_millis(1500);
/// A Mission Control shortcut or swipe tucks the notch away at once, before
/// the overview shows; once it does, the overview keeps it away. This
/// brings it back if none opens (e.g. the swipe was let go of).
const OVERVIEW_TUCK: Duration = Duration::from_millis(1000);
/// After the Space changed, the notch comes back almost at once.
const SPACE_CHANGED_TUCK: Duration = Duration::from_millis(60);
/// In "only when pointing" mode the drawn notch stays out this long after
/// the pointer leaves, so it does not flicker at the edge of its zone.
const REVEAL_LINGER: Duration = Duration::from_millis(400);

/// Tucking away a drawn notch lifts the whole window this far while fading
/// it out.
const TUCK_LIFT: f64 = 60.0;
const TUCK_OUT_SECONDS: f64 = 0.15;
const TUCK_IN_SECONDS: f64 = 0.25;

/// Everything the page needs to draw the notch.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotchPayload {
    open: bool,
    /// Index into `Config::pages`.
    tab: usize,
    view: ClosedView,
    notch: NotchSize,
    /// Size of the closed shape (with wings) and of the open one.
    closed: Shape,
    expanded: Shape,
    /// False on displays without a camera notch, where it is drawn.
    has_notch: bool,
    /// Tucked into the top edge: Mission Control is up, the Space is
    /// switching, or a full-screen app's menu bar is away.
    hidden: bool,
    /// What the drawn notch shows when idle (only those with something to show).
    items: Vec<IdleItem>,
}

struct State {
    hover: Hover,
    activities: Activities,
    /// Page on show, as an index into `Config::pages`.
    tab: usize,
    screens: Vec<Screen>,
    screens_at: Option<Instant>,
    /// Display the notch is on; kept while open so it does not jump away.
    screen_id: Option<u32>,
    placed: Option<Rect>,
    /// Whether the window currently stays put across Space changes (over a
    /// camera notch).
    stationary: Option<bool>,
    /// Whether the window is currently lifted away (see `TUCK_LIFT`); only a
    /// drawn notch is, a camera notch tucks its wings in behind itself.
    tucked: bool,
    ignoring: Option<bool>,
    visible: bool,
    /// Drag pasteboard count when the button went down.
    press_drag_count: Option<isize>,
    mission_control: bool,
    /// Displays showing a full-screen app.
    full_screen: Vec<FullScreen>,
    mission_control_at: Option<Instant>,
    /// Whether the last frame was quiet (see `QUIET_CHECK`).
    quiet: bool,
    /// Tucked away until then, around a Space switch.
    tucked_until: Option<Instant>,
    /// A drawn notch shown only on hover stays out until then.
    revealed_until: Option<Instant>,
    /// Width of a wider page shown before, kept as the area that holds the
    /// notch open until the pointer is inside the narrower shape, so the
    /// pointer is not left outside when it shrinks.
    held_width: Option<f64>,
    last: Option<NotchPayload>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        hover: Hover::default(),
        activities: Activities::default(),
        tab: 0,
        screens: Vec::new(),
        screens_at: None,
        screen_id: None,
        placed: None,
        tucked: false,
        stationary: None,
        ignoring: None,
        visible: false,
        press_drag_count: None,
        mission_control: false,
        full_screen: Vec::new(),
        mission_control_at: None,
        quiet: false,
        tucked_until: None,
        revealed_until: None,
        held_width: None,
        last: None,
    })
});

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shows a live activity in the closed notch.
pub fn peek(peek: Peek) {
    state().activities.push(peek, Instant::now());
}

pub fn is_open() -> bool {
    state().hover.is_open()
}

pub fn tab() -> usize {
    state().tab
}

pub fn set_open(open: bool) {
    state().hover.force(open);
}

pub fn set_tab(tab: usize) {
    state().tab = tab;
}

/// The payload last sent to the page.
pub fn current() -> Option<NotchPayload> {
    state().last.clone()
}

/// The drawn notch is showing CPU or memory use, so they need sampling.
pub fn shows_idle_stats() -> bool {
    state().last.as_ref().is_some_and(|p| {
        !p.open
            && !p.has_notch
            && p.view == ClosedView::Idle
            && p.closed.height > 0.0
            && p.items.iter().any(|i| matches!(i, IdleItem::Cpu | IdleItem::Memory))
    })
}

/// The configured idle items that have something to show right now.
fn idle_items(config: &Config) -> Vec<IdleItem> {
    config
        .drawn_items
        .iter()
        .copied()
        .filter(|item| match item {
            IdleItem::NowPlaying => config.now_playing && media::has_track(),
            IdleItem::Battery => live::battery().is_some(),
            _ => true,
        })
        .collect()
}

fn choose(screens: &[Screen], choice: DisplayChoice, cursor: (f64, f64)) -> Option<&Screen> {
    let main = || screens.iter().find(|s| s.main).or(screens.first());
    match choice {
        DisplayChoice::Notch => screens.iter().find(|s| s.notch.is_some()).or_else(main),
        DisplayChoice::Main => main(),
        DisplayChoice::Cursor => screens.iter().find(|s| s.frame.contains(cursor.0, cursor.1)).or_else(main),
    }
}

fn notch_size(screen: &Screen, config: &Config) -> NotchSize {
    screen
        .notch
        .unwrap_or(NotchSize { width: config.fake_notch_width as f64, height: screen.menu_bar_height })
}

/// Tucks the notch away for `duration` from now, replacing any earlier time.
fn tuck(duration: Duration) {
    state().tucked_until = Some(Instant::now() + duration);
}

/// Tucks the notch away for Mission Control about to open. Not while it is
/// open: then the gesture closes it, and the notch comes back as it goes.
fn tuck_for_overview() {
    let mut s = state();
    if !s.mission_control {
        s.tucked_until = Some(Instant::now() + OVERVIEW_TUCK);
    }
}

pub fn init(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(mtm) = objc2::MainThreadMarker::new() else { return };
        if let Some(w) = handle.get_webview_window(NOTCH_WINDOW) {
            if let Ok(ns) = w.ns_window() {
                unsafe { window::make_overlay(ns, mtm) };
            }
        }
        spaces::on_space_change(|| tuck(SPACE_CHANGED_TUCK), mtm);
    });
    media_keys::on_space_key(|key| match key {
        SpaceKey::Switch => tuck(SPACE_KEY_TUCK),
        SpaceKey::Overview => tuck_for_overview(),
    });
    if let Err(e) = swipes::start(|swipe| match swipe {
        Swipe::Sideways => tuck(SPACE_KEY_TUCK),
        Swipe::Vertical => tuck_for_overview(),
    }) {
        eprintln!("swipes: {e}");
    }
    let app = app.clone();
    thread::spawn(move || loop {
        let fast = tick(&app);
        thread::sleep(if fast { FRAME } else { IDLE_FRAME });
    });
}

/// Things to do once the state lock is released.
#[derive(Default)]
struct Effects {
    frame: Option<Rect>,
    stationary: Option<bool>,
    /// Slide the window to this frame and opacity, tucking it away or back.
    tuck: Option<(Rect, bool)>,
    show: Option<bool>,
    ignore: Option<bool>,
    emit: Option<NotchPayload>,
    haptic: bool,
}

/// One frame of the loop. Returns whether the pointer is near enough to the
/// notch to sample quickly.
fn tick(app: &AppHandle) -> bool {
    let config = config_store::current();
    let now = Instant::now();

    let stale = state().screens_at.is_none_or(|t| now.duration_since(t) >= SCREEN_CHECK);
    if stale {
        if let Some(screens) = on_main(app, super_notch_macos::screens::screens) {
            let mut s = state();
            s.screens = screens;
            s.screens_at = Some(now);
        }
    }

    let check_mission_control = {
        let s = state();
        let every = if !s.full_screen.is_empty() {
            FULL_SCREEN_CHECK
        } else if s.quiet {
            QUIET_CHECK
        } else {
            MISSION_CONTROL_CHECK
        };
        s.mission_control_at.is_none_or(|t| now.duration_since(t) >= every)
    };
    if check_mission_control {
        let frames: Vec<Rect> = state().screens.iter().map(|x| x.frame).collect();
        let scan = spaces::scan(&frames, &state().full_screen);
        let mut s = state();
        s.mission_control = scan.mission_control;
        s.full_screen = scan.full_screen;
        s.mission_control_at = Some(now);
    }

    // Follow a full-screen app's menu bar closely as it slides away again,
    // between scans.
    let menu_bars: Vec<(u32, Rect)> = state().full_screen.iter().filter_map(|f| Some((f.menu_bar?, f.frame))).collect();
    for (id, frame) in menu_bars {
        if !spaces::menu_bar_down(id, frame) {
            let mut s = state();
            if let Some(f) = s.full_screen.iter_mut().find(|f| f.frame == frame) {
                f.menu_bar = None;
            }
        }
    }

    let cursor = input::cursor();
    let button = input::left_button_down();
    let media_playing = config.now_playing && config.media_wings && media::is_playing();
    let timer_active = timer::is_active();

    let mut effects = Effects::default();
    let fast = {
        let mut s = state();
        if !config.enabled {
            if s.visible {
                s.visible = false;
                s.hover.force(false);
                effects.show = Some(false);
            }
            drop(s);
            apply(app, effects);
            return false;
        }

        // Stay on the same display while open.
        let kept = s.screen_id.filter(|_| s.hover.is_open()).and_then(|id| s.screens.iter().find(|x| x.id == id));
        let Some(screen) = kept.or_else(|| choose(&s.screens, config.display, cursor)).cloned() else {
            return false;
        };
        s.screen_id = Some(screen.id);
        let notch = notch_size(&screen, &config);
        let hidden = s.mission_control || s.tucked_until.is_some_and(|t| now < t);
        // Behind a camera notch, tucking away just pulls the wings back in:
        // the shape shrinks to the notch, which hides it, and grows back out
        // from behind it. A drawn notch has nothing to hide behind, so its
        // window slides up out of sight instead (see `lifted` below).
        let behind_notch = hidden && screen.notch.is_some();
        let lift = hidden && screen.notch.is_none();
        let mut view = if behind_notch { ClosedView::Idle } else { s.activities.closed_view(now, timer_active, media_playing) };
        let items = if screen.notch.is_some() { Vec::new() } else { idle_items(&config) };
        // Where it would be if shown: pointing there (or a little to the
        // side, at the top of the screen) brings out a notch that hides.
        let shown = match screen.notch {
            Some(_) => Shape::closed(notch, &view),
            None => Shape::closed_drawn(notch, &view, &items, false),
        };
        if shown.on(screen.frame).grown(40.0, 10.0).contains(cursor.0, cursor.1) {
            s.revealed_until = Some(now + REVEAL_LINGER);
        }
        let pointed_at = s.revealed_until.is_some_and(|t| now < t);
        let open = s.hover.is_open();
        // Over a full-screen app it keeps out of the way, coming and going
        // with the app's menu bar (or staying away, if so set): a drawn
        // notch hides, a camera notch keeps its wings in.
        let full_screen_hidden = !open
            && s.full_screen.iter().any(|f| f.frame == screen.frame && (!config.full_screen || f.menu_bar.is_none()));
        let closed = match screen.notch {
            Some(_) if full_screen_hidden => {
                view = ClosedView::Idle;
                Shape::closed(notch, &view)
            }
            Some(_) => shown,
            None => {
                let hidden_by_setting = match config.drawn_visibility {
                    DrawnVisibility::Always => false,
                    DrawnVisibility::UntilActivity => view == ClosedView::Idle && !pointed_at,
                    DrawnVisibility::OnHover => !pointed_at,
                };
                let collapsed = full_screen_hidden || (!open && hidden_by_setting);
                if collapsed { Shape::closed_drawn(notch, &view, &items, true) } else { shown }
            }
        };
        // As wide as the page on show; switching to a page of another width
        // animates the shape (see ui/notch).
        let expanded = Shape::open(notch, config.pages.get(s.tab).map_or(3, |p| p.width()), config.open_scale());
        let closed_rect = closed.on(screen.frame);
        let open_rect = expanded.on(screen.frame);
        if !s.hover.is_open() || open_rect.contains(cursor.0, cursor.1) {
            s.held_width = None;
        }
        if let Some(before) = s.last.as_ref().filter(|p| p.open && s.hover.is_open()).map(|p| p.expanded.width) {
            if before > expanded.width {
                s.held_width = Some(s.held_width.unwrap_or(0.0).max(before));
            }
        }
        let hold_rect = Shape { width: s.held_width.unwrap_or(0.0).max(expanded.width), ..expanded }.on(screen.frame);

        if !button {
            s.press_drag_count = None;
        } else if s.press_drag_count.is_none() {
            s.press_drag_count = Some(input::drag_change_count());
        }
        let dragging = s.press_drag_count.is_some_and(|c| c != input::drag_change_count());
        let sample = HoverInput {
            // Hidden over a full-screen app, it waits for the menu bar.
            over_closed: !full_screen_hidden && closed_rect.grown(10.0, 6.0).contains(cursor.0, cursor.1),
            over_open: hold_rect.grown(18.0, 18.0).contains(cursor.0, cursor.1),
            over_drop_zone: closed_rect.grown(80.0, 60.0).contains(cursor.0, cursor.1),
            button_down: button,
            dragging_files: dragging,
        };
        let delay = Duration::from_millis(config.hover_delay_ms as u64);
        // Files dragged to the notch go to the Shelf or AirDrop; stay on the
        // current page if it has either.
        let takes_files = |i: usize| config.pages.get(i).is_some_and(|p| p.widgets.iter().any(|w| matches!(w, Widget::Shelf | Widget::Airdrop)));
        let drop_page = if takes_files(s.tab) {
            Some(s.tab)
        } else {
            config.page_of(Widget::Shelf).or(config.page_of(Widget::Airdrop))
        };
        let event = if hidden {
            // Tucked away: closed, and nothing opens it until it is back.
            s.hover.force(false)
        } else {
            s.hover.update(sample, now, config.open_trigger, delay, drop_page.is_some() && config.open_on_drag)
        };
        match event {
            Some(HoverEvent::Open { for_drop }) => {
                if let Some(page) = drop_page.filter(|_| for_drop) {
                    s.tab = page;
                }
                effects.haptic = config.haptics && !for_drop;
            }
            Some(HoverEvent::Close) | None => {}
        }

        let frame = window_frame(screen.frame, config.open_scale());
        let lifted = Rect { y: frame.y - TUCK_LIFT, ..frame };
        if s.placed != Some(frame) {
            s.placed = Some(frame);
            effects.frame = Some(if s.tucked { lifted } else { frame });
        }
        let stationary = screen.notch.is_some();
        if s.stationary != Some(stationary) {
            s.stationary = Some(stationary);
            effects.stationary = Some(stationary);
        }
        if s.tucked != lift {
            s.tucked = lift;
            effects.tuck = Some((if lift { lifted } else { frame }, lift));
        }
        if !s.visible {
            s.visible = true;
            effects.show = Some(true);
        }
        let ignore = !s.hover.is_open();
        if s.ignoring != Some(ignore) {
            s.ignoring = Some(ignore);
            effects.ignore = Some(ignore);
        }
        // Pages may have been removed in the settings.
        if s.tab >= config.pages.len() {
            s.tab = 0;
        }
        let payload = NotchPayload {
            open: s.hover.is_open(),
            tab: s.tab,
            view,
            notch,
            closed,
            expanded,
            has_notch: screen.notch.is_some(),
            // Hides as quickly as the menu bar does.
            hidden: hidden || full_screen_hidden,
            items,
        };
        if s.last.as_ref() != Some(&payload) {
            s.last = Some(payload.clone());
            effects.emit = Some(payload);
        }
        // Sample quickly while tucked away too, so it comes back on time.
        // And while a full-screen app's menu bar is down, to hide with it.
        let menu_bar_down = s.full_screen.iter().any(|f| f.menu_bar.is_some());
        let fast = hidden || menu_bar_down || s.hover.is_open() || dragging || open_rect.grown(120.0, 80.0).contains(cursor.0, cursor.1);
        let quiet = !fast && s.full_screen.is_empty() && s.last.as_ref().is_some_and(|p| p.has_notch && !p.open && !p.hidden && p.view == ClosedView::Idle);
        if s.quiet && !quiet {
            // Something may show from now on: look at once.
            s.mission_control_at = None;
        }
        s.quiet = quiet;
        fast
    };
    apply(app, effects);
    fast
}

fn apply(app: &AppHandle, effects: Effects) {
    let Some(w) = app.get_webview_window(NOTCH_WINDOW) else { return };
    if let Some(frame) = effects.frame {
        let w = w.clone();
        let _ = app.run_on_main_thread(move || {
            if let (Ok(ns), Some(mtm)) = (w.ns_window(), objc2::MainThreadMarker::new()) {
                unsafe { window::set_frame(ns, frame, mtm) };
            }
        });
    }
    if let Some(stationary) = effects.stationary {
        let w = w.clone();
        let _ = app.run_on_main_thread(move || {
            if let Ok(ns) = w.ns_window() {
                unsafe { window::set_stationary(ns, stationary) };
            }
        });
    }
    if let Some((frame, away)) = effects.tuck {
        let w = w.clone();
        let _ = app.run_on_main_thread(move || {
            if let (Ok(ns), Some(mtm)) = (w.ns_window(), objc2::MainThreadMarker::new()) {
                let (alpha, seconds) = if away { (0.0, TUCK_OUT_SECONDS) } else { (1.0, TUCK_IN_SECONDS) };
                unsafe { window::animate(ns, frame, alpha, seconds, away, mtm) };
            }
        });
    }
    if let Some(ignore) = effects.ignore {
        let _ = w.set_ignore_cursor_events(ignore);
    }
    if let Some(payload) = effects.emit {
        let _ = app.emit_to(NOTCH_WINDOW, STATE_EVENT, payload);
    }
    match effects.show {
        Some(true) => {
            let _ = w.show();
            let w = w.clone();
            let _ = app.run_on_main_thread(move || {
                if let (Ok(ns), Some(mtm)) = (w.ns_window(), objc2::MainThreadMarker::new()) {
                    unsafe { window::show(ns, mtm) };
                }
            });
        }
        Some(false) => {
            let _ = w.hide();
        }
        None => {}
    }
    if effects.haptic {
        haptics::tick();
    }
}
