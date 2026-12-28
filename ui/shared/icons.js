// Line icons in the spirit of SF Symbols, shared by the settings window and
// the notch. Each is the inner markup of a 24×24 SVG drawn in currentColor.
const STROKE = `fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"`;
const ICON_PATHS = {
  sun: `<circle cx="12" cy="12" r="4.2" fill="currentColor"/>
    <g stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
      <path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.55 1.55M17.15 17.15l1.55 1.55M5.3 18.7l1.55-1.55M17.15 6.85l1.55-1.55"/></g>`,
  speaker: `<path fill="currentColor" d="M3.5 9.2h3.3L11.5 5v14l-4.7-4.2H3.5z"/>`,
  wave1: `<path ${STROKE} d="M14.6 9.3a3.8 3.8 0 0 1 0 5.4"/>`,
  wave2: `<path ${STROKE} d="M17.2 6.8a7.3 7.3 0 0 1 0 10.4"/>`,
  wave3: `<path ${STROKE} d="M19.8 4.3a10.8 10.8 0 0 1 0 15.4"/>`,
  mute: `<path ${STROKE} d="M15 9.5l5 5M20 9.5l-5 5"/>`,
  previous: `<path fill="currentColor" d="M11.5 6.2v11.6L3.6 12zM20.5 6.2v11.6L12.6 12z"/>`,
  next: `<path fill="currentColor" d="M3.5 6.2v11.6l7.9-5.8zM12.5 6.2v11.6l7.9-5.8z"/>`,
  play: `<path fill="currentColor" d="M7 4.6v14.8c0 .8.9 1.3 1.6.8l11-7.4a1 1 0 0 0 0-1.6l-11-7.4c-.7-.5-1.6 0-1.6.8z"/>`,
  pause: `<rect x="5.5" y="4.5" width="4.4" height="15" rx="1.3" fill="currentColor"/><rect x="14.1" y="4.5" width="4.4" height="15" rx="1.3" fill="currentColor"/>`,
  music: `<path fill="currentColor" d="M8.2 6.1L19.6 3.4v2.9L8.2 9z"/>
    <path fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" d="M9.1 7.4v9.4M18.7 5v9.4"/>
    <ellipse cx="6.9" cy="17.2" rx="2.9" ry="2.3" transform="rotate(-18 6.9 17.2)" fill="currentColor"/>
    <ellipse cx="16.5" cy="14.8" rx="2.9" ry="2.3" transform="rotate(-18 16.5 14.8)" fill="currentColor"/>`,
  home: `<path ${STROKE} d="M4 10.5L12 4l8 6.5V19a1 1 0 0 1-1 1h-4.5v-5.5h-5V20H5a1 1 0 0 1-1-1z"/>`,
  tray: `<path ${STROKE} d="M3.5 13.5l2.6-7.2A1.5 1.5 0 0 1 7.5 5.3h9a1.5 1.5 0 0 1 1.4 1l2.6 7.2V18a1.5 1.5 0 0 1-1.5 1.5h-14A1.5 1.5 0 0 1 3.5 18z"/>
    <path ${STROKE} d="M3.6 13.5h4.6l1.3 2.2h5l1.3-2.2h4.6"/>`,
  tools: `<rect x="4" y="4" width="7" height="7" rx="2" ${STROKE}/><rect x="13" y="4" width="7" height="7" rx="2" ${STROKE}/>
    <rect x="4" y="13" width="7" height="7" rx="2" ${STROKE}/><rect x="13" y="13" width="7" height="7" rx="2" ${STROKE}/>`,
  apps: `<g fill="currentColor"><rect x="3.5" y="3.5" width="4.6" height="4.6" rx="1.4"/><rect x="9.7" y="3.5" width="4.6" height="4.6" rx="1.4"/><rect x="15.9" y="3.5" width="4.6" height="4.6" rx="1.4"/>
    <rect x="3.5" y="9.7" width="4.6" height="4.6" rx="1.4"/><rect x="9.7" y="9.7" width="4.6" height="4.6" rx="1.4"/><rect x="15.9" y="9.7" width="4.6" height="4.6" rx="1.4"/>
    <rect x="3.5" y="15.9" width="4.6" height="4.6" rx="1.4"/><rect x="9.7" y="15.9" width="4.6" height="4.6" rx="1.4"/><rect x="15.9" y="15.9" width="4.6" height="4.6" rx="1.4"/></g>`,
  timer: `<circle cx="12" cy="13" r="7.2" ${STROKE}/><path ${STROKE} d="M12 9v4.2l2.7 1.8M9.5 2.8h5"/>`,
  gear: `<path fill="currentColor" fill-rule="evenodd" stroke="currentColor" stroke-width="0.8" stroke-linejoin="round" d="M10.29 4.29 L10.57 1.80 L13.43 1.80 L13.71 4.29 A7.9 7.9 0 0 1 16.24 5.34 L18.20 3.77 L20.23 5.80 L18.66 7.76 A7.9 7.9 0 0 1 19.71 10.29 L22.20 10.57 L22.20 13.43 L19.71 13.71 A7.9 7.9 0 0 1 18.66 16.24 L20.23 18.20 L18.20 20.23 L16.24 18.66 A7.9 7.9 0 0 1 13.71 19.71 L13.43 22.20 L10.57 22.20 L10.29 19.71 A7.9 7.9 0 0 1 7.76 18.66 L5.80 20.23 L3.77 18.20 L5.34 16.24 A7.9 7.9 0 0 1 4.29 13.71 L1.80 13.43 L1.80 10.57 L4.29 10.29 A7.9 7.9 0 0 1 5.34 7.76 L3.77 5.80 L5.80 3.77 L7.76 5.34 A7.9 7.9 0 0 1 10.29 4.29Z M15.7 12 a3.7 3.7 0 1 0 -7.4 0 a3.7 3.7 0 1 0 7.4 0Z"/>`,
  bolt: `<path fill="currentColor" d="M13.2 2.5L5.5 13.4h5.3l-1.1 8.1 7.8-11h-5.4z"/>`,
  headphones: `<path ${STROKE} d="M4.5 15v-2.5a7.5 7.5 0 0 1 15 0V15"/>
    <rect x="3.5" y="13.5" width="4.5" height="7" rx="2" fill="currentColor"/><rect x="16" y="13.5" width="4.5" height="7" rx="2" fill="currentColor"/>`,
  keyboard: `<rect x="2.5" y="6" width="19" height="12" rx="2.5" ${STROKE}/>
    <path ${STROKE} d="M6 9.5h.01M9.3 9.5h.01M12.6 9.5h.01M15.9 9.5h.01M18 9.5h.01M6.5 14.5h11"/>`,
  mouse: `<rect x="6.5" y="3" width="11" height="18" rx="5.5" ${STROKE}/><path ${STROKE} d="M12 6.5v3.5"/>`,
  bluetooth: `<path ${STROKE} d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9"/>`,
  calendar: `<rect x="3.5" y="5" width="17" height="15.5" rx="3" ${STROKE}/><path ${STROKE} d="M3.5 10h17M8 3v4M16 3v4"/>`,
  cpu: `<rect x="6" y="6" width="12" height="12" rx="2.5" ${STROKE}/><rect x="9.5" y="9.5" width="5" height="5" rx="1" fill="currentColor"/>
    <path ${STROKE} d="M9.5 3v3M14.5 3v3M9.5 18v3M14.5 18v3M3 9.5h3M3 14.5h3M18 9.5h3M18 14.5h3"/>`,
  gpu: `<rect x="2.5" y="6" width="19" height="11" rx="2" ${STROKE}/><circle cx="15.5" cy="11.5" r="2.75" ${STROKE}/><path ${STROKE} d="M6 9.5h4M6 13.5h4M5 17v2.5M9 17v2.5"/>`,
  memory: `<rect x="2.5" y="7" width="19" height="10" rx="2" ${STROKE}/><path ${STROKE} d="M6.5 10.5v3M10 10.5v3M13.5 10.5v3M17 10.5v3M5 17v2.5M19 17v2.5"/>`,
  network: `<path ${STROKE} d="M8 4v15M4.5 15.5L8 19l3.5-3.5M16 20V5M12.5 8.5L16 5l3.5 3.5"/>`,
  airdrop: `<circle cx="12" cy="12" r="2" fill="currentColor"/>
    <path ${STROKE} d="M8.2 15.8a5.4 5.4 0 1 1 7.6 0M5.4 18.6a9.4 9.4 0 1 1 13.2 0"/>`,
  moon: `<path fill="currentColor" d="M20 14.6A8.3 8.3 0 0 1 9.4 4a8.3 8.3 0 1 0 10.6 10.6z"/>`,
  cloud: `<path fill="currentColor" d="M7 19h10.5a4.2 4.2 0 0 0 .6-8.36A6 6 0 0 0 6.6 9.1 5 5 0 0 0 7 19z"/>`,
  cloud_sun: `<g stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><path d="M8.5 2.8v1.6M3 8.3h1.6M4.6 4.4l1.1 1.1M12.4 4.4l-1.1 1.1"/></g>
    <circle cx="8.5" cy="8.3" r="2.9" fill="currentColor"/>
    <path fill="currentColor" d="M9 20.5h9a3.6 3.6 0 0 0 .5-7.17A5.1 5.1 0 0 0 8.7 12a4.3 4.3 0 0 0 .3 8.5z"/>`,
  rain: `<path fill="currentColor" d="M7 15h10.5a4.2 4.2 0 0 0 .6-8.36A6 6 0 0 0 6.6 5.1 5 5 0 0 0 7 15z"/>
    <path ${STROKE} d="M8.5 17.5l-1 2.5M12.5 17.5l-1 2.5M16.5 17.5l-1 2.5"/>`,
  snow: `<path fill="currentColor" d="M7 14.5h10.5a4.2 4.2 0 0 0 .6-8.36A6 6 0 0 0 6.6 4.6 5 5 0 0 0 7 14.5z"/>
    <g fill="currentColor"><circle cx="8" cy="18" r="1.2"/><circle cx="12" cy="20" r="1.2"/><circle cx="16" cy="18" r="1.2"/></g>`,
  storm: `<path fill="currentColor" d="M7 14.5h10.5a4.2 4.2 0 0 0 .6-8.36A6 6 0 0 0 6.6 4.6 5 5 0 0 0 7 14.5z"/>
    <path fill="currentColor" d="M12.8 13.5l-3.3 4.8h2.6l-1.3 4.2 4.4-6h-2.7l1.4-3z"/>`,
  fog: `<path ${STROKE} d="M4 9h16M6 13h12M4 17h16"/>`,
  clipboard: `<rect x="5" y="4.5" width="14" height="17" rx="2.5" ${STROKE}/><rect x="8.5" y="2.8" width="7" height="3.6" rx="1.2" fill="currentColor"/><path ${STROKE} d="M8.5 11h7M8.5 15h5"/>`,
  mirror: `<rect x="4.5" y="2.5" width="15" height="19" rx="7.5" ${STROKE}/><circle cx="12" cy="10" r="2.6" ${STROKE}/><path ${STROKE} d="M7.6 18.2c.9-2.2 2.5-3.3 4.4-3.3s3.5 1.1 4.4 3.3M15.8 5.6l1.2 1.2"/>`,
  devices: `<rect x="2.5" y="5" width="13" height="9.5" rx="1.6" ${STROKE}/><path ${STROKE} d="M1.5 17.5h15"/><rect x="17.5" y="8" width="5" height="11" rx="1.4" ${STROKE}/>`,
  laptop: `<rect x="4" y="5" width="16" height="10.5" rx="1.6" ${STROKE}/><path ${STROKE} d="M2 18.5h20"/>`,
  globe: `<circle cx="12" cy="12" r="9" ${STROKE}/><path ${STROKE} d="M3 12h18M12 3c2.6 2.5 3.8 5.5 3.8 9s-1.2 6.5-3.8 9c-2.6-2.5-3.8-5.5-3.8-9S9.4 5.5 12 3z"/>`,
  sparkle: `<path fill="currentColor" d="M12 2.5l1.9 5.3a2 2 0 0 0 1.3 1.3l5.3 1.9-5.3 1.9a2 2 0 0 0-1.3 1.3L12 19.5l-1.9-5.3a2 2 0 0 0-1.3-1.3L3.5 11l5.3-1.9a2 2 0 0 0 1.3-1.3z"/><path fill="currentColor" d="M19 15.5l.7 1.8 1.8.7-1.8.7-.7 1.8-.7-1.8-1.8-.7 1.8-.7z"/>`,
  terminal: `<rect x="2.5" y="4" width="19" height="16" rx="3" ${STROKE}/><path ${STROKE} d="M7 9.5l3 2.5-3 2.5M12.5 15h4.5"/>`,
  trash: `<path ${STROKE} d="M4.5 6.5h15M9.5 6.5V4.5h5v2M6.5 6.5l1 13h9l1-13M10 10.5v5.5M14 10.5v5.5"/>`,
  close: `<path ${STROKE} d="M7 7l10 10M17 7L7 17"/>`,
  plus: `<path ${STROKE} d="M12 5v14M5 12h14"/>`,
  check: `<path ${STROKE} d="M5 12.5l4.5 4.5L19 7.5"/>`,
  stop: `<rect x="6" y="6" width="12" height="12" rx="2.5" fill="currentColor"/>`,
  lock: `<rect x="5" y="10.5" width="14" height="10" rx="2.5" fill="currentColor"/><path ${STROKE} d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>`,
  none: `<path stroke="currentColor" stroke-width="1.9" stroke-linecap="round" d="M7 12h10"/>`,
  // More for page tabs (see PAGE_ICONS).
  star: `<path ${STROKE} d="M12 3.6l2.5 5.2 5.7.8-4.1 4 1 5.6L12 16.5l-5.1 2.7 1-5.6-4.1-4 5.7-.8z"/>`,
  heart: `<path ${STROKE} d="M12 19.5s-7.5-4.6-7.5-10A4.2 4.2 0 0 1 12 7a4.2 4.2 0 0 1 7.5 2.5c0 5.4-7.5 10-7.5 10z"/>`,
  briefcase: `<rect x="3.5" y="7.5" width="17" height="12" rx="2.2" ${STROKE}/><path ${STROKE} d="M9 7.5V6a1.5 1.5 0 0 1 1.5-1.5h3A1.5 1.5 0 0 1 15 6v1.5M3.5 12.5h17"/>`,
  code: `<path ${STROKE} d="M8.5 7.5L4 12l4.5 4.5M15.5 7.5L20 12l-4.5 4.5M13.5 5l-3 14"/>`,
  book: `<path ${STROKE} d="M12 6.5c-1.8-1.3-4.5-1.8-7.5-1.5v13c3-.3 5.7.2 7.5 1.5 1.8-1.3 4.5-1.8 7.5-1.5V5c-3-.3-5.7.2-7.5 1.5zM12 6.5v13"/>`,
  gamepad: `<path ${STROKE} d="M7.5 7.5h9a4.5 4.5 0 0 1 4.4 5.4l-.7 3.5a2.3 2.3 0 0 1-4 1l-1.7-1.9h-5l-1.7 1.9a2.3 2.3 0 0 1-4-1l-.7-3.5A4.5 4.5 0 0 1 7.5 7.5z"/>
    <path ${STROKE} d="M8 10.3v3M6.5 11.8h3"/><circle cx="15.5" cy="11" r="1.1" fill="currentColor"/><circle cx="17.4" cy="12.9" r="1.1" fill="currentColor"/>`,
  folder: `<path ${STROKE} d="M3.5 7.2c0-.9.8-1.7 1.7-1.7h4l2 2h7.6c.9 0 1.7.8 1.7 1.7v8.6c0 .9-.8 1.7-1.7 1.7H5.2c-.9 0-1.7-.8-1.7-1.7z"/>`,
  flag: `<path ${STROKE} d="M5.5 20.5v-16M5.5 4.5h11l-2 4 2 4h-11"/>`,
  chat: `<path ${STROKE} d="M6.5 4.5h11a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H11l-4.5 3.5v-3.5a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z"/>`,
};

function volumeIcon(v, muted = false) {
  if (muted || v <= 0.001) return ICON_PATHS.speaker + ICON_PATHS.mute;
  let s = ICON_PATHS.speaker + ICON_PATHS.wave1;
  if (v >= 0.34) s += ICON_PATHS.wave2;
  if (v >= 0.67) s += ICON_PATHS.wave3;
  return s;
}

/** A battery outline filled to `percent`, with a bolt while charging. */
function batteryIcon(percent, charging = false) {
  const w = Math.max(1.2, (Math.min(100, Math.max(0, percent)) / 100) * 13.4);
  const outline = `<rect x="2" y="7" width="17.4" height="10" rx="3" fill="none" stroke="currentColor" stroke-opacity=".5" stroke-width="1.5"/>
    <rect x="21" y="10.2" width="1.6" height="3.6" rx=".8" fill="currentColor" fill-opacity=".5"/>`;
  const fill = `<rect x="4" y="9" width="${w}" height="6" rx="1.5" fill="currentColor"/>`;
  if (!charging) return outline + fill;
  // The bolt sits on the level with a thin gap cut around it, like the system's.
  const bolt = "M12.2 5.2L7.6 12.6h3.3l-1 6.2 4.9-7.6h-3.3z";
  return `${outline}<mask id="bolt-gap" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24">
    <rect width="24" height="24" fill="#fff"/><path d="${bolt}" stroke="#000" stroke-width="1.6" stroke-linejoin="round"/></mask>
    <g mask="url(#bolt-gap)">${fill}</g><path d="${bolt}" fill="currentColor"/>`;
}

/** SVG markup for an icon name (or raw inner markup). */
function icon(name, size = 18, extra = "") {
  const inner = ICON_PATHS[name] ?? name;
  return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" ${extra} aria-hidden="true">${inner}</svg>`;
}

/** Icon for a WMO weather code, by day or night. */
function weatherIcon(code, day = true) {
  if (code <= 1) return day ? "sun" : "moon";
  if (code <= 2) return day ? "cloud_sun" : "cloud";
  if (code <= 3) return "cloud";
  if (code <= 48) return "fog";
  if (code <= 67 || (code >= 80 && code <= 82)) return "rain";
  if (code <= 77 || code === 85 || code === 86) return "snow";
  return "storm";
}

/** Icons a page's tab can have, as offered in Settings. */
const PAGE_ICONS = ["home", "star", "heart", "briefcase", "code", "terminal", "book",
  "music", "headphones", "gamepad", "folder", "tray", "apps", "calendar",
  "timer", "cpu", "globe", "sparkle", "cloud_sun", "moon", "bolt",
  "flag", "chat", "lock", "tools", "laptop", "clipboard", "mirror"];

/** Icon of a page: the one chosen, else Home, its only widget, or a group. */
function pageIcon(pages, i) {
  const page = pages[i];
  if (page.icon && ICON_PATHS[page.icon]) return page.icon;
  if (i === 0) return "home";
  return page.widgets.length === 1 ? widgetIcon(page.widgets[0]) : "tools";
}
