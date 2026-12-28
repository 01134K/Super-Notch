// The widget API: every widget registers itself here with
// `SuperNotch.widget({...})`. The notch draws the widgets on its pages with
// live data; the settings window draws the same widgets with sample data as
// previews. See docs/WIDGETS.md to add one.
//
// A widget is:
//   id            "weather"; the name in the config's pages
//   icon          icon name (ui/shared/icons.js)
//   className     classes of its element, e.g. "card weather"
//   maxSlots      most slots it has a layout for (default: the page's width)
//   defaultSlots  its size when first put on a page (default 1)
//   repeatable    can be placed more than once, each with its own settings
//   settings      fields of its ⚙ panel: [{ key, type, minSlots? }] (see
//                 widget-settings.js); a field with minSlots only shows from
//                 that size up, and no ⚙ shows when no field does
//   uses          live data it shows (keys of ctx.data); it is drawn again
//                 when one changes
//   sample(ctx)   data for the preview in Settings, shaped like ctx.data
//   render(el, ctx)  draws the widget into `el`
//
// `ctx` has:
//   size      "s", "m" or "l": 1, 2, or 3 and more slots
//   slots     its width in slots
//   settings  its own settings (a WidgetSettings in crates/core/src/config.rs)
//   config    the app's settings
//   data      live data in the notch, sample data in a preview
//   preview   true in Settings (the widget cannot be clicked there)
//   redraw()  draws it again (after it changed ctx.data itself)
//   need(kind, arg)  asks the notch for data it does not have yet

const WIDGETS = {};
const SuperNotch = {
  widget(def) {
    WIDGETS[def.id] = { maxSlots: null, defaultSlots: 1, repeatable: false, settings: [], uses: [], sample: () => ({}), ...def };
  },
};

const widgetSize = (n) => (n === 1 ? "s" : n === 2 ? "m" : "l");
const widgetMaxSlots = (w, pageSlots) => Math.min(pageSlots, WIDGETS[w]?.maxSlots ?? pageSlots);
const widgetDefaultSlots = (w) => WIDGETS[w]?.defaultSlots ?? 1;
const widgetIcon = (w) => WIDGETS[w]?.icon ?? "tools";
const widgetRepeatable = (w) => !!WIDGETS[w]?.repeatable;
/** The ⚙ fields widget `w` has at `n` slots. */
const widgetSettingFields = (w, n) => (WIDGETS[w]?.settings ?? []).filter((f) => n >= (f.minSlots ?? 1));

// A slot is 193 points wide and the row 148 high in the open notch (a
// 3-slot page is 640 wide); the notch grows by a slot and a gap per slot.
const SLOT_STEP = (640 - 36 + 12) / 3;
const WIDGET_HEIGHT = 148;
const widgetWidth = (n) => Math.round(n * SLOT_STEP - 12);
const openWidth = (slots) => Math.round(640 + (slots - 3) * SLOT_STEP);

/** A ring that is `percent` full, for batteries and the timer. */
function ringSvg(percent, color, stroke = 5) {
  const arc = percent == null ? "" : `<circle class="ring-fill" cx="37" cy="37" r="33" fill="none" stroke="${color}" stroke-width="${stroke}" stroke-linecap="round" pathLength="100" stroke-dasharray="100" stroke-dashoffset="${100 - percent}"/>`;
  return `<svg viewBox="0 0 74 74"><circle cx="37" cy="37" r="33" fill="none" stroke="rgba(255,255,255,.14)" stroke-width="${stroke}"/>${arc}</svg>`;
}

// Counts and times the Claude Code and Codex widgets share.
/** 164234822 → "164M". */
function shortCount(n) {
  if (n >= 1e9) return (n / 1e9).toFixed(n >= 1e10 ? 0 : 1) + "B";
  if (n >= 1e6) return (n / 1e6).toFixed(n >= 1e7 ? 0 : 1) + "M";
  if (n >= 1e3) return (n / 1e3).toFixed(n >= 1e4 ? 0 : 1) + "K";
  return String(n);
}

/** Time from now to unix time `at`: "1 h 12 min", "3 d 4 h". */
function untilText(at) {
  const secs = Math.max(0, at - Date.now() / 1000);
  const d = Math.floor(secs / 86400), h = Math.floor((secs % 86400) / 3600), m = Math.ceil((secs % 3600) / 60);
  if (d > 0) return t("daysHours", { d, h });
  if (h > 0) return t("hoursMinutes", { h, m: m === 60 ? 59 : m });
  return t("minutesOnly", { m: Math.max(1, m) });
}

/** A time near now: "18:20" today, "Mon 13:00" this week, "24 Sep 17:08" further off. */
function resetClock(at) {
  const d = new Date(at * 1000), locale = LANG === "th" ? "th-TH" : "en-GB";
  const time = d.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" });
  if (d.toDateString() === new Date().toDateString()) return time;
  // Within the week, its day's name; further off (an old "as of"), the date.
  const near = Math.abs(at - Date.now() / 1000) < 6 * 86400;
  return `${d.toLocaleDateString(locale, near ? { weekday: "short" } : { day: "numeric", month: "short" })} ${time}`;
}

/**
 * A labelled bar: name and percent above it, when it resets under it, or
 * (`compact`, for three or more) beside the name.
 */
function usageRow(name, percent, color, reset, compact = false) {
  const label = compact && reset ? `${name} <em>· ${reset}</em>` : name;
  return `<div class="limit-row"><div class="line"><span>${label}</span><b>${Math.round(percent)}%</b></div>
    <div class="bar"><i style="width:${percent}%;background:${color}"></i></div>${compact ? "" : `<div class="reset">${reset}</div>`}</div>`;
}

/** The ⚙ choice of rings or bars that the usage widgets share. */
const STYLE_SETTING = { key: "style", type: "select", label: "styleLabel", options: [["", "styleRings"], ["bars", "styleBars"]] };

/** A square picture in two colors, for sample artwork and app icons. */
function sampleImage(from, to = from) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><defs><linearGradient id="g" x2="1" y2="1"><stop offset="0" stop-color="${from}"/><stop offset="1" stop-color="${to}"/></linearGradient></defs><rect width="10" height="10" rx="${from === to ? 2.2 : 0}" fill="url(#g)"/></svg>`;
  return "data:image/svg+xml," + encodeURIComponent(svg);
}

/**
 * Draws widget `w` at `n` slots into `host` with sample data, as Settings
 * shows it. The widget gets its own shadow root, so its styles stay apart
 * from the window's. `data` is real data the window has (e.g. the icons of
 * the apps chosen); `need(kind, arg, redraw)` fetches what is missing and
 * calls `redraw` once it has it.
 */
function previewWidget(host, w, n, settings = {}, config = {}, { data = {}, need = () => {} } = {}) {
  const def = WIDGETS[w];
  if (!def) return;
  const root = host.shadowRoot ?? host.attachShadow({ mode: "open" });
  root.innerHTML = `<link rel="stylesheet" href="../widgets/theme.css"><link rel="stylesheet" href="../widgets/${w}/widget.css">
    <div class="${def.className}" data-widget="${w}" data-size="${widgetSize(n)}" style="width:${widgetWidth(n)}px;height:${WIDGET_HEIGHT}px"></div>`;
  const el = root.lastElementChild;
  const redraw = () => previewWidget(host, w, n, settings, config, { data, need });
  const ctx = { size: widgetSize(n), slots: n, settings, config, preview: true, redraw, need: (kind, arg) => need(kind, arg, redraw) };
  ctx.data = { ...data, ...def.sample(ctx) };
  def.render(el, ctx);
}
