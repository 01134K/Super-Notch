const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

let config = null;
let state = null;         // notch-state payload
let playing = null;       // now playing, artwork kept across updates
let playingAt = 0;        // when `playing.elapsed` was received
let shelf = [];
let timer = { state: "idle", remaining_secs: 0, total_secs: 0 };
let battery = null;
let calendar = null;
let stats = null;

/**
 * What the widgets show (their `ctx.data`). The first few are also used by
 * the rest of the notch (the wings, the drawn notch), so they stay in the
 * variables above.
 */
const DATA = {
  get playing() { return playing; }, set playing(v) { playing = v; },
  get playingAt() { return playingAt; }, set playingAt(v) { playingAt = v; },
  get shelf() { return shelf; }, set shelf(v) { shelf = v; },
  get timer() { return timer; }, set timer(v) { timer = v; },
  get calendar() { return calendar; }, set calendar(v) { calendar = v; },
  get stats() { return stats; }, set stats(v) { stats = v; },
  weather: null,    // forecasts by place
  clips: [],        // clipboard history
  devices: [],
  apps: {},         // app names and icons by path
  linkIcons: {},    // web link icons by address
  ai: null,         // Claude Code and Codex usage (ai_usage.rs)
  camera: null,     // the Mirror's camera stream while it runs
  cameraAccess: null, // "granted", "denied" or "not_determined"
  cameraFailed: false,
};
