// ---- Settings ----------------------------------------------------------
const formats = {
  "hover-delay": (v) => t("ms", { n: v }),
  "fake-width": (v) => v + " pt",
  "timer-minutes": (v) => t("minutes", { n: v }),
};
function setSlider(id, value) {
  $(id).value = value;
  $(id).nextElementSibling.textContent = formats[id](value);
}

const switches = {
  enabled: "enabled",
  login: "launch_at_login",
  haptics: "haptics",
  "full-screen": "full_screen",
  "now-playing": "now_playing",
  "media-wings": "media_wings",
  "artwork-lookup": "artwork_lookup",
  "replace-hud": "replace_hud",
  "battery-alerts": "battery_alerts",
  "bluetooth-alerts": "bluetooth_alerts",
  "open-on-drag": "open_on_drag",
  fahrenheit: "fahrenheit",
};

function render() {
  const c = config;
  LANG = c.language;
  applyI18n();
  for (const [id, key] of Object.entries(switches)) $(id).checked = c[key];
  $("media-wings").disabled = !c.now_playing;
  $("artwork-lookup").disabled = !c.now_playing;
  $("title-scroll").disabled = !c.now_playing;
  $("title-scroll").value = c.title_scroll;
  $("open-on-drag").disabled = !c.pages.some((p) => p.widgets.includes("shelf"));
  $("language").value = c.language;
  $("display").value = c.display;
  $("drawn-visibility").value = c.drawn_visibility;
  for (const b of $("open-trigger").children) b.classList.toggle("on", b.dataset.value === c.open_trigger);
  $("delay-row").hidden = c.open_trigger !== "hover";
  for (const b of $("open-size").children) b.classList.toggle("on", Number(b.dataset.value) === c.open_size);
  setSlider("hover-delay", c.hover_delay_ms);
  setSlider("fake-width", c.fake_notch_width);
  // Up to three items; the rest are disabled once three are chosen.
  for (const b of $("drawn-items").children) {
    const on = c.drawn_items.includes(b.dataset.value);
    b.classList.toggle("on", on);
    b.disabled = !on && c.drawn_items.length >= 3;
  }
  setSlider("timer-minutes", c.timer_minutes);
  renderPages();
  refreshPermissions();
}

let toastTimer;
function toast(text, error = false) {
  const el = $("toast");
  el.textContent = text;
  el.classList.toggle("error", error);
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), error ? 4000 : 1100);
}

let saveTimer = null, saving = Promise.resolve();
function save(delay = 0) {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => { saveTimer = null; saving = saveNow(); }, delay);
}
async function saveNow() {
  try {
    config = await invoke("save_config", { config });
    render();
    toast(t("saved"));
  } catch (e) {
    toast(`${t("saveFailed")}: ${e}`, true);
  }
}

// The window was closed: save what is still waiting (a field being typed
// in saves when it loses focus), then let it go (see main.rs).
listen("settings-closing", async () => {
  document.activeElement?.blur?.();
  if (saveTimer !== null) {
    clearTimeout(saveTimer);
    saveTimer = null;
    saving = saveNow();
  }
  await saving;
  invoke("close_settings");
});

for (const [id, key] of Object.entries(switches)) {
  $(id).addEventListener("change", (e) => { config[key] = e.target.checked; save(); });
}
$("language").addEventListener("change", (e) => { config.language = e.target.value; render(); save(); });
$("display").addEventListener("change", (e) => { config.display = e.target.value; save(); });
$("title-scroll").addEventListener("change", (e) => { config.title_scroll = e.target.value; save(); });
$("drawn-visibility").addEventListener("change", (e) => { config.drawn_visibility = e.target.value; save(); });
for (const b of $("open-size").children) {
  b.addEventListener("click", () => { config.open_size = Number(b.dataset.value); save(); });
}
for (const b of $("open-trigger").children) {
  b.addEventListener("click", () => { config.open_trigger = b.dataset.value; save(); });
}
for (const b of $("drawn-items").children) {
  b.addEventListener("click", () => {
    const v = b.dataset.value;
    config.drawn_items = config.drawn_items.includes(v) ? config.drawn_items.filter((i) => i !== v) : [...config.drawn_items, v];
    save();
  });
}
const sliders = {
  "hover-delay": (v) => (config.hover_delay_ms = v),
  "fake-width": (v) => (config.fake_notch_width = v),
  "timer-minutes": (v) => (config.timer_minutes = v),
};
for (const [id, apply] of Object.entries(sliders)) {
  $(id).addEventListener("input", (e) => {
    const v = Number(e.target.value);
    apply(v);
    e.target.nextElementSibling.textContent = formats[id](v);
    save(300);
  });
}
