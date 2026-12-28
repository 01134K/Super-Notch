// ---- One widget's own settings ------------------------------------------------
/**
 * Draws the ⚙ panel of the widget being edited from its settings fields
 * (`settings` in its ui/widgets/<id>/widget.js). Each field type has a
 * renderer below that only saves values it has checked.
 */
function renderWidgetSettings(panel) {
  const [i, k] = editing.split(":").map(Number);
  const page = config.pages[i], w = page.widgets[k], own = settingsOf(page, k);
  panel.innerHTML = `<div class="ws-title">${icon(widgetIcon(w), 13)}${t("widget_" + w)} · ${t("widgetSettings")}</div>`;
  for (const field of widgetSettingFields(w, page.sizes[k])) {
    const box = document.createElement("div");
    box.className = "ws-field";
    panel.append(box);
    SETTING_FIELDS[field.type]?.(box, own, field);
  }
}

const SETTING_FIELDS = {
  place: (box, own) => renderPlacePicker(box, own),
  timezones(box, own) {
    box.innerHTML = `<div class="row" style="align-items:flex-start"><span style="padding-top:3px">${t("worldClocks")}</span><div class="app-list" style="justify-content:flex-end;max-width:72%"></div></div>`;
    renderZones(box.querySelector(".app-list"), () => (own.zones.length ? own.zones : config.world_clocks), (list) => { own.zones = list; });
  },
  // One of a few choices, as a segmented control: options are [value, label key].
  select(box, own, field) {
    const value = own[field.key] ?? "";
    box.innerHTML = `<div class="row"><span>${t(field.label)}</span><div class="seg">${field.options.map(([v, label]) =>
      `<button data-v="${v}" class="${v === value ? "on" : ""}">${t(label)}</button>`).join("")}</div></div>`;
    for (const b of box.querySelectorAll("[data-v]")) {
      b.addEventListener("click", () => { own[field.key] = b.dataset.v; renderPages(); save(); });
    }
  },
  apps(box, own) {
    box.innerHTML = `<div class="app-list"></div>`;
    renderAppList(box.querySelector(".app-list"), () => (own.apps.length ? own.apps : config.apps), (list) => { own.apps = list; });
  },
};

/**
 * Weather's place: search as you type, then pick one of the places found,
 * so what is saved is always a place the forecast can be fetched for.
 */
function renderPlacePicker(box, own) {
  const zone = cityOf(Intl.DateTimeFormat().resolvedOptions().timeZone ?? "");
  const current = own.latitude != null ? own.city : own.city || config.weather_city || "";
  box.innerHTML = `
    <div class="row"><span>${t("weatherCity")}</span>
      <span class="place-now">${current ? `${icon("check", 12)}${esc(current)}` : esc(t("weatherCityAuto", { city: zone }))}</span></div>
    <div class="place-search">
      <input type="text" data-query maxlength="60" spellcheck="false" placeholder="${t("searchPlace")}">
      ${current ? `<button class="button" data-auto>${t("useTimeZone")}</button>` : ""}
    </div>
    <div class="place-results" data-results></div>`;
  const field = box.querySelector("[data-query]"), results = box.querySelector("[data-results]");
  let timer, asked = "";
  const pick = (place) => {
    Object.assign(own, place ? { city: place.name, latitude: place.latitude, longitude: place.longitude } : { city: "", latitude: null, longitude: null });
    renderPages();
    save();
  };
  field.addEventListener("input", () => {
    clearTimeout(timer);
    const query = field.value.trim();
    if (query.length < 2) { results.innerHTML = ""; return; }
    results.innerHTML = `<div class="muted">${t("searching")}</div>`;
    timer = setTimeout(async () => {
      asked = query;
      let places;
      try { places = await invoke("weather_search", { query }); } catch { places = null; }
      if (asked !== query || !results.isConnected) return;
      if (places === null) { results.innerHTML = `<div class="error-text">${t("weatherOffline")}</div>`; return; }
      if (!places.length) { results.innerHTML = `<div class="error-text">${t("placeNotFound", { city: esc(query) })}</div>`; return; }
      results.innerHTML = places.map((p, i) => `<button class="place" data-i="${i}"><b>${esc(p.name)}</b><span>${esc(p.region)}</span></button>`).join("");
      for (const b of results.querySelectorAll("[data-i]")) b.addEventListener("click", () => pick(places[Number(b.dataset.i)]));
    }, 350);
  });
  field.addEventListener("keydown", (e) => { if (e.key === "Enter") results.querySelector(".place")?.click(); });
  box.querySelector("[data-auto]")?.addEventListener("click", () => pick(null));
  field.focus();
}

// ---- World clock cities ----------------------------------------------------
const cityOf = (zone) => zone.split("/").pop().replace(/_/g, " ");
/** Chips for a list of time zones read by `get` and stored by `set`. */
function renderZones(el, get, set) {
  const zones = get();
  el.innerHTML = zones.map((z, i) =>
    `<span class="widget-chip" title="${esc(z)}">${esc(cityOf(z))}<button data-i="${i}" title="${t("remove")}">${icon("close", 10)}</button></span>`).join("")
    + (zones.length < 4 ? `<button class="add-button" data-add-zone>${icon("plus", 12)}${t("addClock")}</button>` : "");
  for (const b of el.querySelectorAll("[data-i]")) {
    b.addEventListener("click", () => { set(zones.filter((_, i) => i !== Number(b.dataset.i))); renderPages(); save(); });
  }
  el.querySelector("[data-add-zone]")?.addEventListener("click", (e) => {
    const all = (Intl.supportedValuesOf?.("timeZone") ?? []).filter((z) => z.includes("/") && !zones.includes(z));
    openMenu(e.currentTarget, all.map((z) => ({ value: z, label: cityOf(z), note: z.split("/")[0] })),
      (z) => { set([...zones, z]); renderPages(); save(); }, { search: true });
  });
}
