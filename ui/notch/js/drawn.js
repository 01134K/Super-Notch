// ---- Drawn notch items -------------------------------------------------
const LOCALE = () => (LANG === "th" ? "th-TH" : "en-GB");
function idleItem(item) {
  switch (item) {
    case "clock":
      return `<span class="value">${new Date().toLocaleTimeString(LOCALE(), { hour: "2-digit", minute: "2-digit" })}</span>`;
    case "date":
      return `<span class="label">${new Date().toLocaleDateString(LOCALE(), { weekday: "short", day: "numeric", month: "short" })}</span>`;
    case "now_playing":
      return `${icon(playing?.playing ? "music" : "pause", 12)}<span class="label marquee"><span>${esc(playing?.title ?? "")}</span></span>`;
    case "battery":
      if (!battery) return "";
      return `<span class="value" style="${battery.charging ? "color:var(--green)" : ""}">${battery.percent}%</span>`
        + `<span style="color:${battery.charging ? "var(--green)" : battery.percent <= 20 ? "var(--red)" : "var(--fg)"}">${icon(batteryIcon(battery.percent, battery.charging), 22)}</span>`;
    case "cpu":
      return `<span class="muted-label">CPU</span><span class="value">${stats ? Math.round(stats.cpu * 100) + "%" : "–"}</span>`;
    case "memory":
      return `<span class="muted-label">RAM</span><span class="value">${stats?.memory_total ? Math.round((stats.memory_used / stats.memory_total) * 100) + "%" : "–"}</span>`;
  }
  return "";
}

/** Updates the values of the idle items without re-animating them. */
function refreshIdle() {
  for (const el of document.querySelectorAll("#wings .item")) {
    const html = idleItem(el.dataset.item);
    if (el.innerHTML !== html) {
      el.innerHTML = html;
      applyMarquees(el);
    }
  }
}
setInterval(refreshIdle, 1000);

function peekWings(p) {
  switch (p.kind) {
    case "volume":
      return { left: icon(volumeIcon(p.value, p.muted), 18), right: `<div class="level"><div style="width:${(p.muted ? 0 : p.value) * 100}%"></div></div>` };
    case "brightness":
      return { left: icon("sun", 18), right: `<div class="level"><div style="width:${p.value * 100}%"></div></div>` };
    case "power": {
      const color = p.charging ? "var(--green)" : "var(--fg)";
      return {
        left: `<span class="label" style="color:${color}">${t(p.charging ? "charging" : "onBattery")}</span>`,
        right: `<span class="value" style="color:${color}">${p.percent}%</span><span style="color:${color}">${icon(batteryIcon(p.percent, p.charging), 24)}</span>`,
      };
    }
    case "low_battery":
      return {
        left: `<span class="label" style="color:var(--red)">${t("lowBattery")}</span>`,
        right: `<span class="value" style="color:var(--red)">${p.percent}%</span><span style="color:var(--red)">${icon(batteryIcon(p.percent), 24)}</span>`,
      };
    case "device": {
      const name = { headphones: "headphones", keyboard: "keyboard", mouse: "mouse" }[p.device] ?? "bluetooth";
      const dim = p.connected ? "" : "opacity:.45";
      const status = p.connected
        ? (p.battery != null ? `<span class="value">${p.battery}%</span>${icon(batteryIcon(p.battery), 22)}` : `<span style="color:var(--green)">${icon("check", 16)}</span>`)
        : `<span class="label" style="color:var(--muted)">${t("disconnected")}</span>`;
      return { left: `<span style="${dim}">${icon(name, 17)}</span><span class="label" style="${dim}">${esc(p.name)}</span>`, right: status };
    }
    case "timer_done":
      return { left: `<span style="color:var(--orange)">${icon("timer", 17)}</span>`, right: `<span class="value" style="color:var(--orange)">${t("timerDone")}</span>` };
    case "shelf_added":
      return { left: `<span style="color:var(--yellow)">${icon("tray", 17)}</span>`, right: `<span class="value">+${p.count}</span>` };
  }
  return { left: "", right: "" };
}
