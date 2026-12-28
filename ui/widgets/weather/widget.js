// Weather: now, the next hours and the next days. Each copy has its own
// place (settings.city with its coordinates, picked in Settings).
// ctx.data.weather holds the forecasts by place, as weather.rs sends them.

function weatherText(code) {
  const key = code <= 1 ? "clear" : code <= 2 ? "partly" : code <= 3 ? "cloudy" : code <= 48 ? "fog" : code <= 57 ? "drizzle"
    : code <= 67 ? "rain" : code <= 77 ? "snow" : code <= 82 ? "showers" : code <= 86 ? "snow" : "storm";
  return t("wmo_" + key);
}

/** Which forecast a Weather widget shows; the same key as `wanted` in weather.rs. */
function weatherKey(settings, config) {
  if (settings.latitude != null && settings.longitude != null) return `${settings.latitude.toFixed(3)},${settings.longitude.toFixed(3)}`;
  return settings.city || config.weather_city || "";
}

SuperNotch.widget({
  id: "weather",
  icon: "cloud_sun",
  className: "card weather",
  repeatable: true,
  settings: [{ key: "place", type: "place" }],
  uses: ["weather"],

  sample(ctx) {
    const city = ctx.settings.city || ctx.config.weather_city || (Intl.DateTimeFormat().resolvedOptions().timeZone ?? "").split("/").pop().replace(/_/g, " ") || t("mockCity");
    const hour = new Date().getHours();
    const forecast = {
      city, temp: 31, code: 2, is_day: true,
      hourly: Array.from({ length: 7 }, (_, i) => ({ hour: (hour + i) % 24, temp: 31 - i * 0.6, code: [2, 1, 2, 3, 61, 61, 2][i], is_day: i < 4 })),
      daily: Array.from({ length: 5 }, (_, i) => {
        const d = new Date(); d.setDate(d.getDate() + i);
        return { date: d.toISOString().slice(0, 10), min: 25 - i * 0.3, max: 33 - i * 0.5, code: [2, 61, 95, 3, 0][i], rain: 0 };
      }),
    };
    return { weather: { [weatherKey(ctx.settings, ctx.config)]: { state: "ready", forecast } } };
  },

  render(el, ctx) {
    const weather = ctx.data.weather?.[weatherKey(ctx.settings, ctx.config)];
    el.classList.remove("night", "wet");
    if (!weather) { el.innerHTML = `<div class="note">${t("loading")}</div>`; return; }
    if (weather.state === "not_found") { el.innerHTML = `<div class="note">${t("cityNotFound", { city: esc(weather.city) })}</div>`; return; }
    if (weather.state === "offline") { el.innerHTML = `<div class="note">${t("weatherOffline")}</div>`; return; }
    const f = weather.forecast, deg = (v) => Math.round(v) + "°";
    el.classList.toggle("night", !f.is_day);
    el.classList.toggle("wet", f.code >= 51);
    const today = f.daily[0];
    const now = `<div class="now"><div class="city">${esc(f.city)}</div><div class="temp">${deg(f.temp)}</div>
      <div><div class="cond">${icon(weatherIcon(f.code, f.is_day), 15)}${weatherText(f.code)}</div>
      ${today ? `<div class="hl">${t("highLow", { high: deg(today.max), low: deg(today.min) })}</div>` : ""}</div></div>`;
    const hours = `<div class="hours">${f.hourly.slice(1, 7).map((h) =>
      `<div class="hour"><span>${String(h.hour).padStart(2, "0")}</span>${icon(weatherIcon(h.code, h.is_day), 18)}<span>${deg(h.temp)}</span></div>`).join("")}</div>`;
    const days = `<div class="days">${f.daily.slice(0, 5).map((d, i) => {
      const name = i === 0 ? t("today") : new Date(d.date + "T12:00").toLocaleDateString(LANG === "th" ? "th-TH" : "en-GB", { weekday: "short" });
      return `<div class="daily"><span>${name}</span>${icon(weatherIcon(d.code), 15)}<span class="range">${deg(d.min)} – ${deg(d.max)}</span></div>`;
    }).join("")}</div>`;
    el.innerHTML = now + (ctx.size !== "s" ? hours : "") + (ctx.size === "l" ? days : "");
  },
});
