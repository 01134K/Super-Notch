// Claude Code: the limits `/usage` shows (the current session, the current
// week, per model where the plan has one) with when each resets, as Claude
// Code keeps them (see ai_usage.rs). Wider, also today's and the week's
// tokens. ctx.data.ai.claude is null when Claude Code is not on this Mac.

/** Bars for each hour of today, up to now. */
function hourBars(hours) {
  const now = new Date().getHours(), max = Math.max(1, ...hours);
  return `<div class="hour-bars">${hours.map((v, h) =>
    `<i class="${h > now ? "later" : ""}" style="height:${Math.max(2, (v / max) * 100)}%" title="${h}:00 · ${shortCount(v)}"></i>`).join("")}</div>`;
}

/** "Current session", "Current week (all models)", "Current week (Opus)". */
function limitName(kind) {
  if (kind === "session") return t("limitSession");
  if (kind === "weekly_all") return t("limitWeekAll");
  if (kind.startsWith("weekly_")) return t("limitWeekModel", { model: kind.slice(7).replace(/^./, (c) => c.toUpperCase()) });
  return kind;
}

const usedColor = (p) => (p >= 90 ? "var(--red)" : p >= 70 ? "var(--orange)" : "#d97757");

SuperNotch.widget({
  id: "claude_usage",
  icon: "sparkle",
  className: "card ai-usage claude",
  // One slot is always bars, so the choice is for two and more.
  settings: [{ ...STYLE_SETTING, minSlots: 2 }],
  uses: ["ai"],

  sample() {
    const now = Date.now() / 1000, hour = new Date().getHours();
    const hours = Array.from({ length: 24 }, (_, h) => (h <= hour ? Math.round(4e6 + 6e6 * Math.abs(Math.sin(h * 0.9))) : 0));
    return { ai: { claude: {
      limits: [{ kind: "session", percent: 47, resets_at: now + 72 * 60 }, { kind: "weekly_all", percent: 30, resets_at: now + 21 * 3600 }],
      limits_as_of: now - 60, block: null, today: hours.reduce((a, b) => a + b, 0), week: 312_000_000, hours,
    } } };
  },

  render(el, ctx) {
    if (!ctx.data.ai) { el.innerHTML = `<div class="empty">${t("loading")}</div>`; return; }
    const c = ctx.data.ai.claude;
    if (!c) { el.innerHTML = `<div class="empty">${icon("sparkle", 22)}<div>${t("noClaudeCode")}</div></div>`; return; }
    const head = `<div class="ai-head">${icon("sparkle", 13)}<span>Claude Code</span></div>`;
    const totals = `<div class="totals"><div><b>${shortCount(c.today)}</b><span>${t("tokensToday")}</span></div><div><b>${shortCount(c.week)}</b><span>${t("last7Days")}</span></div></div>`;

    // No limits kept (an older Claude Code): the 5-hour block estimated from the logs.
    if (!c.limits.length) {
      const b = c.block;
      const main = b
        ? `<div class="figures"><div class="big">${shortCount(b.tokens)}</div><div class="label">${t("tokensThisBlock")}</div><div class="reset">${icon("timer", 12)}${t("resetsIn", { time: untilText(b.resets) })}</div></div>`
        : `<div class="figures"><div class="big idle">—</div><div class="label">${t("noUseThisBlock")}</div></div>`;
      el.innerHTML = head + `<div class="ai-body"><div class="now">${main}</div>${ctx.size !== "s" ? `<div class="side">${totals}${hourBars(c.hours)}</div>` : ""}</div>`;
      return;
    }

    const now = Date.now() / 1000;
    // A limit whose reset has passed starts again from nothing.
    const limits = c.limits.map((l) => (l.resets_at && l.resets_at <= now ? { ...l, percent: 0, reset: true } : l));
    // "Resets in 1 h 12 min" over the clock time it resets at.
    const resetText = (l) => (l.reset ? t("resetNotUsed") : l.resets_at ? `<b>${t("resetsIn", { time: untilText(l.resets_at) })}</b><br>${resetClock(l.resets_at)}` : "");
    let body;
    // One slot is always bars; wider, rings unless bars were chosen.
    if (ctx.size === "s" || ctx.settings.style === "bars") {
      const shown = limits.slice(0, ctx.size === "s" ? 2 : 3);
      const when = (l) => (l.reset ? t("resetNotUsed") : !l.resets_at ? "" : ctx.size === "s" ? t("resetsIn", { time: untilText(l.resets_at) }) : `${t("resetsIn", { time: untilText(l.resets_at) })} · ${resetClock(l.resets_at)}`);
      const rows = `<div class="usage-rows">${shown.map((l) => usageRow(limitName(l.kind), l.percent, usedColor(l.percent), when(l), shown.length > 2)).join("")}</div>`;
      body = ctx.size === "l" ? `<div class="ai-body">${rows}<div class="side">${totals}${hourBars(c.hours)}</div></div>` : rows;
    } else {
      const shown = limits.slice(0, ctx.size === "m" ? 2 : 3);
      const rings = shown.map((l) => `<div class="limit" title="${limitName(l.kind)}">
        <div class="ring">${ringSvg(l.percent, usedColor(l.percent), 6)}<span>${Math.round(l.percent)}%</span></div>
        <div class="name">${limitName(l.kind)}</div><div class="when">${resetText(l)}</div></div>`).join("");
      // The token totals beside them when there is room (two limits or fewer).
      const side = ctx.size === "l" && shown.length <= 2 ? `<div class="side">${totals}${hourBars(c.hours)}</div>` : "";
      body = `<div class="ai-body"><div class="rings">${rings}</div>${side}</div>`;
    }
    // Claude Code refreshes these while it runs; say so in the header when they are old.
    const stale = c.limits_as_of && now - c.limits_as_of > 15 * 60;
    const asOf = stale ? `<span class="as-of" title="${t("claudeAsOf", { time: resetClock(c.limits_as_of) })}">${t("asOf", { time: resetClock(c.limits_as_of) })}</span>` : "";
    el.innerHTML = head.replace("</div>", `${asOf}</div>`) + body;
  },
});
