//! User configuration, stored as JSON so every platform can share it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Language of the menu, settings window and notch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    En,
    Th,
}

/// Which display the notch lives on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayChoice {
    /// The display with a camera notch, or the main display if none has one.
    Notch,
    /// The display that holds the menu bar.
    Main,
    /// Whichever display the pointer is on, so every display has one.
    #[default]
    Cursor,
}

/// How a title too long for its place is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitleScroll {
    /// Cut off with "…".
    Still,
    /// Scrolls one way and comes round again, like a ticker.
    #[default]
    Loop,
    /// Scrolls to the end, then back.
    Bounce,
}

/// When the drawn notch (on displays without a camera notch) is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawnVisibility {
    #[default]
    Always,
    /// Hidden while idle; shows for live activities and when opened.
    UntilActivity,
    /// Hidden, live activities included, until the pointer reaches the top
    /// of the screen where it sits.
    OnHover,
}

/// Something the drawn notch (on displays without a camera notch) shows
/// while nothing else is going on. Without a camera in the way, the whole
/// pill can hold content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdleItem {
    Clock,
    Date,
    NowPlaying,
    Battery,
    Cpu,
    Memory,
}

/// What opens the notch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenTrigger {
    #[default]
    Hover,
    Click,
}

/// Something that can be put on a page of the open notch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Widget {
    NowPlaying,
    Calendar,
    Shelf,
    /// A drop zone that sends files straight to AirDrop.
    Airdrop,
    /// Buttons that open the apps in `Config::apps`.
    Apps,
    Timer,
    Stats,
    /// Today's weather where `Config::weather_city` is, from Open-Meteo.
    Weather,
    /// What was copied lately, to copy again.
    Clipboard,
    /// The camera, as a mirror.
    Mirror,
    /// Battery of the Mac and of connected Bluetooth devices.
    Devices,
    /// The time in `Config::world_clocks`.
    WorldClock,
    /// Claude Code's limits (current session, week) and when they reset.
    ClaudeUsage,
    /// Codex's rate limits and when they reset, from its logs.
    CodexUsage,
}

/// A page (tab) of the open notch: the widgets it shows side by side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, from = "RawPage")]
pub struct Page {
    /// Shown on the tab. Empty: the first page is "Home", a page with one
    /// widget is named after it, others are numbered groups.
    pub name: String,
    /// Icon on the tab (a name from ui/shared/icons.js). Empty: Home's
    /// house, a single widget's own icon, or a toolbox for a group.
    pub icon: String,
    pub widgets: Vec<Widget>,
    /// Width of each widget in slots, matching `widgets`. Each widget has
    /// a layout made for each size it takes.
    pub sizes: Vec<u8>,
    /// Settings of each widget, matching `widgets` (used by Weather, World
    /// Clock and Apps; empty for the rest).
    pub settings: Vec<WidgetSettings>,
    /// How many slots wide the page is (3 or 4), or `AUTO_SLOTS`: as wide
    /// as its widgets need. The open notch is as wide as the page on show,
    /// so a 4-slot page makes it wider.
    pub slots: u8,
}

/// A page as stored, before widgets this version does not know (removed
/// ones, such as Toggles, or ones from a newer version) are dropped with
/// their size and settings, so the rest of the config still loads.
#[derive(Deserialize)]
#[serde(default)]
struct RawPage {
    name: String,
    icon: String,
    widgets: Vec<Value>,
    sizes: Vec<u8>,
    settings: Vec<WidgetSettings>,
    slots: u8,
}

impl Default for RawPage {
    fn default() -> Self {
        let page = Page::default();
        Self { name: page.name, icon: page.icon, widgets: Vec::new(), sizes: page.sizes, settings: page.settings, slots: page.slots }
    }
}

impl From<RawPage> for Page {
    fn from(raw: RawPage) -> Self {
        let mut page = Page { name: raw.name, icon: raw.icon, slots: raw.slots, ..Page::default() };
        for (k, value) in raw.widgets.into_iter().enumerate() {
            if let Ok(widget) = serde_json::from_value::<Widget>(value) {
                page.widgets.push(widget);
                // Sizes and settings may be missing; sanitizing fills them in.
                if let Some(&size) = raw.sizes.get(k) {
                    if page.sizes.len() == page.widgets.len() - 1 {
                        page.sizes.push(size);
                    }
                }
                page.settings.push(raw.settings.get(k).cloned().unwrap_or_default());
            }
        }
        page
    }
}

/// One widget's own settings. Empty values fall back to the app-wide ones
/// (`Config::weather_city`, `Config::world_clocks`, `Config::apps`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetSettings {
    /// Weather: the place's name, as picked from a search.
    pub city: String,
    /// Weather: where the place is. Set together when picked; `None` (with
    /// no city) is the city of the Mac's time zone.
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    /// World Clock: IANA time zones.
    pub zones: Vec<String>,
    /// Apps: apps and web links, in the order they are shown.
    pub apps: Vec<AppItem>,
    /// Claude Code and Codex: "bars" for bars instead of rings ("").
    pub style: String,
}

/// Something the Apps widget opens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AppItem {
    /// Path to an `.app` bundle (how apps were always stored).
    App(String),
    /// A web page, opened in the default browser.
    Link { url: String, name: String },
}

impl AppItem {
    /// What makes it unique in a list.
    pub fn key(&self) -> &str {
        match self {
            AppItem::App(path) => path,
            AppItem::Link { url, .. } => url,
        }
    }
}

/// Whether `url` is a web address the Apps widget may open: http(s) only,
/// so a link can never run something on the Mac (`file:`, `shortcuts:`…).
pub fn is_web_link(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/'))
        && url.len() <= 2048
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

const MAX_LINK_NAME: usize = 40;

impl WidgetSettings {
    fn sanitized(mut self) -> Self {
        self.city = self.city.trim().chars().take(60).collect();
        let valid = |v: Option<f64>, max: f64| v.filter(|v| v.is_finite() && v.abs() <= max);
        match (valid(self.latitude, 90.0), valid(self.longitude, 180.0)) {
            (Some(lat), Some(lon)) => (self.latitude, self.longitude) = (Some(lat), Some(lon)),
            _ => (self.latitude, self.longitude) = (None, None),
        }
        self.zones = unique(self.zones, MAX_WORLD_CLOCKS, 64);
        if self.style != "bars" {
            self.style.clear();
        }
        let mut seen = Vec::new();
        self.apps.retain_mut(|item| {
            let ok = match item {
                AppItem::App(path) => !path.is_empty() && path.len() <= 1024,
                AppItem::Link { url, name } => {
                    *name = name.trim().chars().take(MAX_LINK_NAME).collect();
                    is_web_link(url)
                }
            };
            let new = ok && !seen.contains(&item.key().to_string());
            seen.push(item.key().to_string());
            new
        });
        self.apps.truncate(MAX_APPS);
        self
    }
}

/// Drops empty, overlong and repeated entries, keeping at most `max`.
fn unique(items: Vec<String>, max: usize, max_len: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if !item.is_empty() && item.len() <= max_len && !out.contains(&item) {
            out.push(item);
        }
    }
    out.truncate(max);
    out
}

/// `Page::slots` for a page 3 slots wide that grows to 4 when its widgets
/// need the room.
pub const AUTO_SLOTS: u8 = 0;

impl Page {
    /// The most slots its widgets can take.
    pub fn capacity(&self) -> u8 {
        if self.slots == AUTO_SLOTS { *PAGE_SLOTS.end() } else { self.slots }
    }

    /// How many slots wide it is now.
    pub fn width(&self) -> u8 {
        if self.slots == AUTO_SLOTS {
            (self.sizes.iter().map(|&s| s as u32).sum::<u32>() as u8).clamp(*PAGE_SLOTS.start(), *PAGE_SLOTS.end())
        } else {
            self.slots
        }
    }
}

impl Default for Page {
    fn default() -> Self {
        Self { name: String::new(), icon: String::new(), widgets: Vec::new(), sizes: Vec::new(), settings: Vec::new(), slots: AUTO_SLOTS }
    }
}

/// Sizes the open notch can be, in percent.
pub const OPEN_SIZES: [u16; 4] = [90, 100, 115, 130];

impl Config {
    /// The open notch's size as a factor (1.0 is normal).
    pub fn open_scale(&self) -> f64 {
        self.open_size as f64 / 100.0
    }
}

/// How many slots wide a page can be.
pub const PAGE_SLOTS: std::ops::RangeInclusive<u8> = 3..=4;

impl Widget {
    /// Whether it can be on the notch more than once, each with its own
    /// settings (say, the weather in two cities). The others show the same
    /// thing wherever they are, so they are on one page only.
    pub fn repeatable(self) -> bool {
        matches!(self, Widget::Weather | Widget::WorldClock | Widget::Apps)
    }

    /// The most slots a widget has a layout for on a page `page_slots` wide.
    /// `ui/icons.js` repeats this table.
    pub fn max_slots(self, page_slots: u8) -> u8 {
        match self {
            Widget::Airdrop | Widget::Timer | Widget::Devices | Widget::CodexUsage => 2,
            _ => page_slots,
        }
    }

    /// Its size when first put on a page. `ui/icons.js` repeats this table.
    pub fn default_slots(self) -> u8 {
        match self {
            Widget::NowPlaying | Widget::Shelf | Widget::Mirror => 2,
            _ => 1,
        }
    }
}

/// Fits `sizes` (in slots) to `widgets` on a page `page_slots` wide: a
/// missing size becomes the widget's default, each is kept within what the
/// widget has layouts for, and the largest shrink until all fit.
pub fn fit_sizes(widgets: &[Widget], sizes: &[u8], page_slots: u8) -> Vec<u8> {
    let mut out: Vec<u8> = widgets
        .iter()
        .enumerate()
        .map(|(i, w)| sizes.get(i).copied().unwrap_or(w.default_slots()).clamp(1, w.max_slots(page_slots)))
        .collect();
    while out.iter().map(|&s| s as u32).sum::<u32>() > page_slots as u32 {
        let Some(largest) = out.iter_mut().filter(|s| **s > 1).max_by_key(|s| **s) else { break };
        *largest -= 1;
    }
    out
}

pub const MAX_PAGES: usize = 6;
pub const MAX_APPS: usize = 12;
pub const MAX_PAGE_NAME: usize = 24;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub enabled: bool,
    pub language: Language,
    pub launch_at_login: bool,
    pub display: DisplayChoice,
    pub open_trigger: OpenTrigger,
    /// How long the pointer rests on the notch before it opens.
    pub hover_delay_ms: u32,
    /// Size of the open notch and everything in it, in percent (one of
    /// `OPEN_SIZES`).
    pub open_size: u16,
    /// Tap the Force Touch trackpad when the notch opens.
    pub haptics: bool,
    /// Show the notch over full-screen apps, coming and going with their
    /// menu bar. Off, it stays hidden there.
    pub full_screen: bool,
    /// Smallest width of the notch drawn on displays without a camera notch,
    /// in points; it grows to fit what it shows.
    pub fake_notch_width: f32,
    /// What the drawn notch shows when idle, in this order. Empty (the
    /// default) draws a plain notch.
    pub drawn_items: Vec<IdleItem>,
    pub drawn_visibility: DrawnVisibility,

    pub now_playing: bool,
    /// Album art and a level meter beside the closed notch while music plays.
    pub media_wings: bool,
    /// How long titles show in full.
    pub title_scroll: TitleScroll,
    /// When the player sends no artwork (e.g. Firefox), look the song up in
    /// Apple's iTunes Search to find it. Sends the title and artist to Apple.
    pub artwork_lookup: bool,

    /// Volume and brightness keys show their level in the notch instead of
    /// the system HUD.
    pub replace_hud: bool,
    pub battery_alerts: bool,
    pub bluetooth_alerts: bool,

    /// Pages of the open notch, left to right. The first is Home and always
    /// exists. Each widget is on at most one page.
    pub pages: Vec<Page>,
    /// Open the notch on the Shelf's (or AirDrop's) page when files are
    /// dragged up to it.
    pub open_on_drag: bool,
    /// Apps the Apps widget opens, as paths to their `.app` bundles.
    pub apps: Vec<String>,
    /// Where the timer's slider starts, in minutes.
    pub timer_minutes: u32,
    /// The Weather widget's city. Empty: the city of the Mac's time zone.
    pub weather_city: String,
    pub fahrenheit: bool,
    /// Time zones of the World Clock widget (IANA names such as
    /// "Asia/Tokyo"), at most `MAX_WORLD_CLOCKS`.
    pub world_clocks: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            enabled: true,
            language: Language::En,
            launch_at_login: false,
            display: DisplayChoice::Cursor,
            open_trigger: OpenTrigger::Hover,
            hover_delay_ms: 120,
            open_size: 100,
            haptics: true,
            full_screen: true,
            fake_notch_width: 190.0,
            drawn_items: Vec::new(),
            drawn_visibility: DrawnVisibility::Always,
            now_playing: true,
            media_wings: true,
            title_scroll: TitleScroll::Loop,
            artwork_lookup: true,
            replace_hud: true,
            battery_alerts: true,
            bluetooth_alerts: true,
            pages: vec![Page {
                name: String::new(),
                icon: String::new(),
                widgets: vec![Widget::NowPlaying, Widget::Calendar],
                sizes: vec![2, 1],
                settings: vec![WidgetSettings::default(); 2],
                slots: AUTO_SLOTS,
            }],
            open_on_drag: true,
            apps: Vec::new(),
            timer_minutes: 25,
            weather_city: String::new(),
            fahrenheit: false,
            world_clocks: ["Europe/London", "America/New_York", "Asia/Tokyo"].map(String::from).to_vec(),
        }
    }
}

/// 2: page sizes are in slots, no longer in twelfths of the page.
pub const CONFIG_VERSION: u32 = 2;

/// Longest timer the slider offers, in minutes.
pub const MAX_TIMER_MINUTES: u32 = 120;
pub const MAX_DRAWN_ITEMS: usize = 3;
pub const MAX_WORLD_CLOCKS: usize = 4;

impl Config {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Config is always serializable")
    }

    /// Clamps values into usable ranges, so a hand-edited or UI-supplied
    /// config can never break the notch.
    pub fn sanitized(mut self) -> Self {
        self.hover_delay_ms = self.hover_delay_ms.min(1500);
        let size = self.open_size;
        self.open_size = *OPEN_SIZES.iter().min_by_key(|&&s| s.abs_diff(size)).unwrap_or(&100);
        self.fake_notch_width = finite_or(self.fake_notch_width, 190.0).clamp(120.0, 320.0);
        self.timer_minutes = self.timer_minutes.clamp(1, MAX_TIMER_MINUTES);
        self.drawn_items.sort_unstable();
        self.drawn_items.dedup();
        self.drawn_items.truncate(MAX_DRAWN_ITEMS);
        if self.version < 2 {
            // Twelfths to the nearest slots.
            for page in &mut self.pages {
                for size in &mut page.sizes {
                    *size = ((*size as u32 * 3 + 6) / 12).max(1) as u8;
                }
            }
        }
        self.version = CONFIG_VERSION;
        self.pages = sanitize_pages(self.pages);
        let mut seen = Vec::new();
        self.apps.retain(|a| !a.is_empty() && !seen.contains(a) && {
            seen.push(a.clone());
            true
        });
        self.apps.truncate(MAX_APPS);
        self.weather_city = self.weather_city.trim().chars().take(60).collect();
        self.world_clocks = unique(self.world_clocks, MAX_WORLD_CLOCKS, 64);
        self
    }
}

impl Config {
    /// Index of the page holding `widget`, if any.
    pub fn page_of(&self, widget: Widget) -> Option<usize> {
        self.pages.iter().position(|p| p.widgets.contains(&widget))
    }

    pub fn has_widget(&self, widget: Widget) -> bool {
        self.page_of(widget).is_some()
    }

    /// How many slots wide `widget` is, if it is on a page.
    pub fn widget_slots(&self, widget: Widget) -> Option<u8> {
        let page = &self.pages[self.page_of(widget)?];
        page.widgets.iter().position(|&w| w == widget).and_then(|i| page.sizes.get(i).copied())
    }
}

/// Keeps Home first, every widget on one page only, no more than fit each
/// page and short names. Empty pages stay: a group can be created first and
/// filled later.
fn sanitize_pages(pages: Vec<Page>) -> Vec<Page> {
    let mut seen = Vec::new();
    let mut out: Vec<Page> = Vec::new();
    for mut page in pages {
        // Widgets, sizes and settings stay in step: a size or settings entry
        // goes with its widget.
        let mut sizes = page.sizes.iter().copied().map(Some).chain(std::iter::repeat(None));
        let mut settings = std::mem::take(&mut page.settings).into_iter().map(Some).chain(std::iter::repeat_with(|| None));
        let kept: Vec<(Widget, Option<u8>, WidgetSettings)> = page
            .widgets
            .iter()
            .map(|&w| (w, sizes.next().flatten(), settings.next().flatten().unwrap_or_default()))
            .filter(|(w, _, _)| {
                let new = w.repeatable() || !seen.contains(w);
                seen.push(*w);
                new
            })
            .collect();
        page.widgets = kept.iter().map(|k| k.0).collect();
        page.sizes = kept.iter().map_while(|k| k.1).collect();
        page.settings = kept.into_iter().map(|k| k.2.sanitized()).collect();
        if page.slots != AUTO_SLOTS {
            page.slots = page.slots.clamp(*PAGE_SLOTS.start(), *PAGE_SLOTS.end());
        }
        page.widgets.truncate(page.capacity() as usize);
        page.name = page.name.trim().chars().take(MAX_PAGE_NAME).collect();
        // An icon is a short name; anything else falls back to the default.
        if page.icon.len() > 24 || !page.icon.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            page.icon.clear();
        }
        page.sizes = fit_sizes(&page.widgets, &page.sizes, page.capacity());
        page.settings.truncate(page.widgets.len());
        out.push(page);
    }
    if out.is_empty() {
        out.push(Page::default());
    }
    out.truncate(MAX_PAGES);
    out
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip() {
        let mut c = Config::default();
        c.display = DisplayChoice::Cursor;
        c.open_trigger = OpenTrigger::Click;
        c.language = Language::Th;
        assert_eq!(Config::from_json(&c.to_json()).unwrap(), c);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let c = Config::from_json(r#"{ "enabled": false }"#).unwrap();
        assert!(!c.enabled);
        assert_eq!(c.timer_minutes, 25);
        assert_eq!(c.open_trigger, OpenTrigger::Hover);
        assert!(c.drawn_items.is_empty());
    }

    #[test]
    fn sanitize_clamps() {
        let mut c = Config::default();
        c.hover_delay_ms = 99_999;
        c.fake_notch_width = f32::NAN;
        c.timer_minutes = 1000;
        let c = c.sanitized();
        assert_eq!(c.hover_delay_ms, 1500);
        assert_eq!(c.fake_notch_width, 190.0);
        assert_eq!(c.timer_minutes, MAX_TIMER_MINUTES);
        assert_eq!(Config { timer_minutes: 0, ..Config::default() }.sanitized().timer_minutes, 1);
        let c = Config {
            drawn_items: vec![IdleItem::Memory, IdleItem::Clock, IdleItem::Clock, IdleItem::Cpu, IdleItem::Date],
            ..Config::default()
        }
        .sanitized();
        assert_eq!(c.drawn_items, vec![IdleItem::Clock, IdleItem::Date, IdleItem::Cpu]);
        assert_eq!(Config::default().sanitized(), Config::default());
    }

    #[test]
    fn default_is_just_home() {
        let c = Config::default();
        assert_eq!(c.pages.len(), 1);
        assert_eq!(c.page_of(Widget::NowPlaying), Some(0));
        assert!(!c.has_widget(Widget::Shelf));
    }

    #[test]
    fn page_icons_are_kept_or_dropped() {
        let page = |icon: &str| Page { icon: icon.into(), widgets: vec![Widget::Shelf], ..Page::default() };
        let pages = Config { pages: vec![page("star"), page("../evil"), page("")], ..Config::default() }.sanitized().pages;
        assert_eq!(pages.iter().map(|p| p.icon.as_str()).collect::<Vec<_>>(), ["star", "", ""]);
        // Configs from before icons load with none.
        let old: Page = serde_json::from_str(r#"{"name":"Work","widgets":["shelf"],"sizes":[1]}"#).unwrap();
        assert_eq!(old.icon, "");
    }

    #[test]
    fn pages_are_sanitized() {
        let page = |name: &str, widgets: Vec<Widget>| Page { name: name.into(), icon: String::new(), widgets, sizes: vec![], settings: vec![], slots: 3 };
        let c = Config {
            pages: vec![
                page("", vec![]),
                page("  Work stuff that has a very long name indeed  ", vec![Widget::Shelf, Widget::Shelf, Widget::Timer]),
                page("Empty", vec![]),
                page("", vec![Widget::Timer, Widget::Stats]),
            ],
            ..Config::default()
        }
        .sanitized();
        // Empty pages stay (groups are filled later); Timer is only on its first page.
        assert_eq!(c.pages.len(), 4);
        assert_eq!(c.pages[1].name, "Work stuff that has a ve");
        assert_eq!(c.pages[1].widgets, vec![Widget::Shelf, Widget::Timer]);
        assert!(c.pages[2].widgets.is_empty());
        assert_eq!(c.pages[3].widgets, vec![Widget::Stats]);
        assert_eq!(c.page_of(Widget::Stats), Some(3));
        assert_eq!(Config { pages: vec![], ..Config::default() }.sanitized().pages, vec![Page::default()]);
    }

    #[test]
    fn sizes_fit_the_page() {
        use Widget::*;
        assert_eq!(fit_sizes(&[NowPlaying, Calendar], &[], 3), vec![2, 1]);
        assert_eq!(fit_sizes(&[NowPlaying, Calendar], &[1, 2], 3), vec![1, 2]);
        // Too big for the page: the largest gives way.
        assert_eq!(fit_sizes(&[NowPlaying, Calendar], &[3, 2], 3), vec![2, 1]);
        assert_eq!(fit_sizes(&[NowPlaying, Calendar], &[3, 1], 4), vec![3, 1]);
        // Only sizes the widget has a layout for.
        assert_eq!(fit_sizes(&[Timer], &[3], 4), vec![2]);
        assert_eq!(fit_sizes(&[Stats], &[0], 3), vec![1]);
        assert_eq!(fit_sizes(&[Shelf, Timer, Apps], &[], 3), vec![1, 1, 1]);
    }

    #[test]
    fn pages_follow_their_width() {
        use Widget::*;
        let page = |slots| Page { name: String::new(), icon: String::new(), widgets: vec![NowPlaying, Calendar, Shelf, Apps], sizes: vec![1, 1, 1, 1], settings: vec![], slots };
        let c = Config { pages: vec![page(4), page(3), page(9)], ..Config::default() }.sanitized();
        assert_eq!(c.pages[0].widgets.len(), 4);
        assert_eq!(c.pages[0].sizes, vec![1, 1, 1, 1]);
        // Each widget is on one page, but Apps can repeat.
        assert_eq!(c.pages[1].widgets, vec![Apps]);
        assert_eq!(c.pages[2].slots, 4);
        let c = Config { pages: vec![page(3)], ..Config::default() }.sanitized();
        assert_eq!(c.pages[0].widgets, vec![NowPlaying, Calendar, Shelf]);
    }

    #[test]
    fn some_widgets_repeat_with_their_own_settings() {
        use Widget::*;
        let tokyo = WidgetSettings { city: " Tokyo ".into(), ..Default::default() };
        let page = Page {
            name: String::new(),
            icon: String::new(),
            widgets: vec![Weather, Stats, Weather, Stats],
            sizes: vec![1, 1, 2, 1],
            settings: vec![WidgetSettings::default(), WidgetSettings::default(), tokyo],
            slots: 4,
        };
        let c = Config { pages: vec![page], ..Config::default() }.sanitized();
        let p = &c.pages[0];
        // The second Stats goes, and its size with it; the second Weather stays.
        assert_eq!(p.widgets, vec![Weather, Stats, Weather]);
        assert_eq!(p.sizes, vec![1, 1, 2]);
        assert_eq!(p.settings[2].city, "Tokyo");
        assert_eq!(p.settings.len(), 3);
    }

    #[test]
    fn apps_and_links_mix_and_old_lists_still_load() {
        let s: WidgetSettings = serde_json::from_str(
            r#"{"apps": ["/Applications/Safari.app", {"url": "https://github.com", "name": "  GitHub  "}, {"url": "file:///etc/passwd", "name": "x"}, "/Applications/Safari.app"]}"#,
        )
        .unwrap();
        let s = s.sanitized();
        assert_eq!(s.apps, vec![
            AppItem::App("/Applications/Safari.app".into()),
            AppItem::Link { url: "https://github.com".into(), name: "GitHub".into() },
        ]);
        assert!(is_web_link("http://example.com/a?b=c"));
        assert!(!is_web_link("shortcuts://run-shortcut?name=x"));
        assert!(!is_web_link("https://"));
        assert!(!is_web_link("https://exa mple.com"));
    }

    #[test]
    fn unknown_widgets_are_dropped_not_the_whole_config() {
        // Toggles was removed; a page with it still loads, without it.
        let c = Config::from_json(
            r#"{"language": "th", "pages": [{"widgets": ["now_playing"], "sizes": [2]},
                {"widgets": ["apps", "toggles", "claude_usage"], "sizes": [1, 1, 2], "settings": [{"apps": ["/A.app"]}, {}, {}]}]}"#,
        )
        .unwrap()
        .sanitized();
        assert_eq!(c.language, Language::Th);
        assert_eq!(c.pages[1].widgets, vec![Widget::Apps, Widget::ClaudeUsage]);
        assert_eq!(c.pages[1].sizes, vec![1, 2]);
        assert_eq!(c.pages[1].settings[0].apps, vec![AppItem::App("/A.app".into())]);
        // Only known styles are kept.
        let s: WidgetSettings = serde_json::from_str(r#"{"style": "dots"}"#).unwrap();
        assert_eq!(s.sanitized().style, "");
    }

    #[test]
    fn auto_pages_grow_to_fit() {
        use Widget::*;
        let page = |sizes: Vec<u8>| {
            let widgets = [NowPlaying, Calendar, Shelf, Apps][..sizes.len()].to_vec();
            Config { pages: vec![Page { name: String::new(), icon: String::new(), widgets, sizes, settings: vec![], slots: AUTO_SLOTS }], ..Config::default() }.sanitized().pages[0].clone()
        };
        assert_eq!(page(vec![2, 1]).width(), 3);
        assert_eq!(page(vec![1]).width(), 3);
        assert_eq!(page(vec![2, 2]).width(), 4);
        assert_eq!(page(vec![1, 1, 1, 1]).width(), 4);
        // Never wider than 4.
        assert_eq!(page(vec![3, 2]).sizes, vec![2, 2]);
        assert_eq!(Config::default().pages[0].slots, AUTO_SLOTS);
    }

    #[test]
    fn old_twelfths_become_slots() {
        use Widget::*;
        let old = |sizes: Vec<u8>, widgets: Vec<Widget>| {
            Config { version: 1, pages: vec![Page { name: String::new(), icon: String::new(), widgets, sizes, settings: vec![], slots: 3 }], ..Config::default() }.sanitized()
        };
        let c = old(vec![7, 5], vec![NowPlaying, Calendar]);
        assert_eq!(c.version, CONFIG_VERSION);
        assert_eq!(c.pages[0].sizes, vec![2, 1]);
        assert_eq!(old(vec![4, 4, 4], vec![NowPlaying, Shelf, Stats]).pages[0].sizes, vec![1, 1, 1]);
        // Half and half: the first keeps the bigger share.
        assert_eq!(old(vec![6, 6], vec![NowPlaying, Calendar]).pages[0].sizes, vec![2, 1]);
        assert_eq!(old(vec![12], vec![Stats]).pages[0].sizes, vec![3]);
        // Already in slots: kept.
        assert_eq!(Config::default().sanitized().pages[0].sizes, vec![2, 1]);
    }

    #[test]
    fn apps_are_deduplicated_and_capped() {
        let apps = (0..20).map(|i| format!("/Applications/{}.app", i % 15)).chain([String::new()]).collect();
        let c = Config { apps, ..Config::default() }.sanitized();
        assert_eq!(c.apps.len(), MAX_APPS);
        assert_eq!(c.apps[0], "/Applications/0.app");
        assert!(!c.apps.contains(&String::new()));
    }

}
