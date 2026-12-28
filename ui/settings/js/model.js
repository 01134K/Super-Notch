// ---- Pages and their preview -------------------------------------------
/** Widgets in the order the "Add widget" menu lists them. */
const WIDGET_ORDER = ["now_playing", "calendar", "weather", "shelf", "airdrop", "apps", "clipboard", "timer", "stats", "devices", "world_clock", "mirror", "claude_usage", "codex_usage"];
/** How wide a page is now (`slots` 0 is Auto: 3, or 4 when its widgets need it), and the most its widgets may take. */
const usedSlots = (p) => p.sizes.reduce((a, b) => a + b, 0);
const pageWidth = (p) => (p.slots ? p.slots : Math.max(3, Math.min(4, usedSlots(p))));
const pageCapacity = (p) => (p.slots ? p.slots : 4);
const settingsOf = (page, k) => (page.settings[k] ??= { city: "", zones: [], apps: [] });
// The tile whose settings are open, as "page:k".
let editing = null;
let previewPage = 0;

/** Real data previews ask for (see previewWidget): app names and icons, link icons. */
const previewData = { apps: {}, linkIcons: {} };
// What is being fetched, so previews asking for the same thing share it.
const previewFetching = {};
async function previewNeed(kind, arg, redraw) {
  const fetchers = {
    apps: async (paths) => {
      for (const a of await invoke("app_entries", { paths })) previewData.apps[a.path] = a;
      for (const p of paths) previewData.apps[p] ??= null;
    },
    linkIcons: async (urls) => {
      const icons = await invoke("link_icons", { urls });
      urls.forEach((u, i) => { previewData.linkIcons[u] = icons[i]; });
    },
  };
  if (!fetchers[kind]) return;
  const fresh = arg.filter((x) => !previewFetching[kind + x]);
  if (fresh.length) {
    const fetching = fetchers[kind](fresh);
    for (const x of fresh) previewFetching[kind + x] = fetching;
  }
  await Promise.all(arg.map((x) => previewFetching[kind + x]));
  if (arg.every((x) => x in previewData[kind])) redraw();
}
const previewOptions = { data: previewData, need: previewNeed };
const esc = (v) => String(v ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const pageOf = (w) => config.pages.findIndex((p) => p.widgets.includes(w));
