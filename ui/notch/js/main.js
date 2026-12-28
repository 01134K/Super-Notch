// ---- Wiring ------------------------------------------------------------
function renderAll() {
  applyI18n();
  renderTabs();
  renderBattery();
  drawWidgets();
}

/** The widget a dropped file lands on, at window point (x, y). */
function dropTarget(x, y) {
  const el = document.elementFromPoint(x, y)?.closest("[data-widget]");
  if (el?.dataset.widget === "airdrop") return "airdrop";
  if (el?.dataset.widget === "shelf") return "shelf";
  // Anywhere else: the Shelf if there is one, else AirDrop.
  return hasWidget("shelf") ? "shelf" : hasWidget("airdrop") ? "airdrop" : null;
}

listen("notch-state", (e) => applyState(e.payload));
listen("now-playing", ({ payload }) => {
  const np = payload.now_playing;
  if (np && !payload.artwork_changed && playing) np.artwork = playing.artwork;
  const trackChanged = playing?.title !== np?.title || playing?.artwork_id !== np?.artwork_id || !!playing !== !!np;
  const controlsChanged = playing?.playing !== np?.playing;
  playing = np;
  playingAt = Date.now();
  artworkSrc();
  glowFromArtwork();
  if (trackChanged || controlsChanged) drawWidgets("playing");
  if (state) renderWings();
  refreshIdle();
});
listen("shelf", (e) => { shelf = e.payload; drawWidgets("shelf"); renderTabs(); });
listen("timer", (e) => setTimer(e.payload));
listen("battery", (e) => { battery = e.payload; renderBattery(); refreshIdle(); });
listen("weather", (e) => { DATA.weather = e.payload; drawWidgets("weather"); });
listen("ai-usage", (e) => { DATA.ai = e.payload; drawWidgets("ai"); });
listen("clipboard", (e) => { DATA.clips = e.payload; drawWidgets("clips"); });
listen("stats", (e) => { stats = e.payload; drawWidgets("stats"); refreshIdle(); });
listen("calendar-access", () => refreshCalendar());
listen("camera-access", () => syncMirror());
listen("drop-hover", ({ payload }) => {
  const target = payload ? dropTarget(...payload) : null;
  for (const el of document.querySelectorAll('[data-widget="shelf"] .drop')) el.classList.toggle("hover", target === "shelf");
  for (const el of document.querySelectorAll('[data-widget="airdrop"]')) el.classList.toggle("hover", target === "airdrop");
});
listen("files-dropped", ({ payload: [paths, [x, y]] }) => {
  const target = dropTarget(x, y);
  if (target === "airdrop") invoke("shelf_airdrop", { paths });
  else if (target === "shelf") invoke("shelf_add", { paths });
});
listen("config-changed", (e) => { config = e.payload; LANG = config.language; applyZoom(); renderAll(); applyMarquees(); });

invoke("weather_state").then((w) => { DATA.weather = w; drawWidgets("weather"); });
invoke("ai_usage_state").then((u) => { DATA.ai = u; drawWidgets("ai"); });
invoke("clipboard_list").then((c) => { DATA.clips = c; drawWidgets("clips"); });
Promise.all([
  invoke("get_config"), invoke("notch_state"), invoke("get_now_playing"), invoke("shelf_list"),
  invoke("timer_state"), invoke("get_battery"),
]).then(([c, s, np, sh, tm, bt]) => {
  config = c; LANG = c.language;
  playing = np?.title ? np : null; playingAt = Date.now();
  artworkSrc();
  glowFromArtwork();
  shelf = sh; timer = tm; battery = bt;
  renderAll();
  if (s) applyState(s);
});
