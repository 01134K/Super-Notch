// World Clock: the time in up to 4 cities, as a list or as clock faces.
// Each copy has its own cities (settings.zones; empty uses
// config.world_clocks). Needs no data: it reads the clock.

function zoneTime(zone) {
  const now = new Date();
  const parts = Object.fromEntries(new Intl.DateTimeFormat("en-US", { timeZone: zone, hour: "numeric", minute: "numeric", hourCycle: "h23", day: "numeric" })
    .formatToParts(now).map((p) => [p.type, p.value]));
  const hour = Number(parts.hour), minute = Number(parts.minute);
  // Hours ahead of (or behind) here.
  let diff = hour * 60 + minute - (now.getHours() * 60 + now.getMinutes());
  const dayDiff = Number(parts.day) - now.getDate();
  if (dayDiff > 0 || dayDiff < -1) diff += 24 * 60; else if (dayDiff < 0) diff -= 24 * 60;
  return { hour, minute, diff: Math.round(diff / 60) };
}
const zoneName = (zone) => zone.split("/").pop().replace(/_/g, " ");
const zoneOffset = (diff) => (diff === 0 ? t("sameTime") : t(diff > 0 ? "hoursAhead" : "hoursBehind", { n: Math.abs(diff) }));
const twoDigits = (n) => String(n).padStart(2, "0");

function clockFace(hour, minute) {
  const day = hour >= 6 && hour < 18;
  const hand = (deg, len, w) => `<line x1="38" y1="38" x2="${38 + len * Math.sin(deg * Math.PI / 180)}" y2="${38 - len * Math.cos(deg * Math.PI / 180)}" stroke="${day ? "#000" : "#fff"}" stroke-width="${w}" stroke-linecap="round"/>`;
  const ticks = Array.from({ length: 12 }, (_, i) => {
    const a = i * 30 * Math.PI / 180;
    return `<line x1="${38 + 30 * Math.sin(a)}" y1="${38 - 30 * Math.cos(a)}" x2="${38 + 34 * Math.sin(a)}" y2="${38 - 34 * Math.cos(a)}" stroke="${day ? "#8e8e93" : "#636366"}" stroke-width="1.6" stroke-linecap="round"/>`;
  }).join("");
  return `<svg viewBox="0 0 76 76"><circle cx="38" cy="38" r="37" fill="${day ? "#fff" : "#1c1c1e"}" stroke="${day ? "none" : "#3a3a3c"}"/>${ticks}
    ${hand((hour % 12) * 30 + minute * 0.5, 18, 3)}${hand(minute * 6, 27, 2)}<circle cx="38" cy="38" r="2.5" fill="var(--orange)"/></svg>`;
}

SuperNotch.widget({
  id: "world_clock",
  icon: "globe",
  className: "card world",
  repeatable: true,
  settings: [{ key: "zones", type: "timezones" }],

  render(el, ctx) {
    const zones = ctx.settings.zones?.length ? ctx.settings.zones : ctx.config.world_clocks ?? [];
    if (!zones.length) { el.innerHTML = `<div class="empty">${icon("globe", 22)}<div>${t("noClocks")}</div></div>`; return; }
    if (ctx.size === "s") {
      el.innerHTML = zones.slice(0, 3).map((z) => {
        const { hour, minute, diff } = zoneTime(z);
        return `<div class="zone"><div style="min-width:0"><div class="name">${esc(zoneName(z))}</div><div class="off">${zoneOffset(diff)}</div></div>
          <div class="time">${twoDigits(hour)}:${twoDigits(minute)}</div></div>`;
      }).join("");
    } else {
      el.innerHTML = `<div class="faces">${zones.slice(0, ctx.size === "m" ? 3 : 4).map((z) => {
        const { hour, minute, diff } = zoneTime(z);
        return `<div class="face">${clockFace(hour, minute)}<div class="name">${esc(zoneName(z))}</div><div class="off">${twoDigits(hour)}:${twoDigits(minute)} · ${zoneOffset(diff)}</div></div>`;
      }).join("")}</div>`;
    }
  },
});
