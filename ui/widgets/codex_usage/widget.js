// Codex: how much of its rate limits is used and when they reset, as
// Codex itself writes them into its logs (see ai_usage.rs). They are as of
// Codex's last use; once a reset time has passed the limit is full again.
// ctx.data.ai.codex is null when Codex is not on this Mac.

/** "5 h window", "7 d window". */
function windowText(minutes) {
  if (minutes >= 1440 && minutes % 1440 === 0) return t("windowDays", { n: minutes / 1440 });
  return t("windowHours", { n: Math.round(minutes / 60) });
}

const codexColor = (used) => (used >= 90 ? "var(--red)" : used >= 70 ? "var(--orange)" : "#7aa7ff");

function limitView(limit, big, small) {
  // Once its reset has passed, the limit starts again from nothing.
  const reset = limit.resets_at <= Date.now() / 1000;
  const used = reset ? 0 : Math.min(100, limit.used_percent);
  const color = codexColor(used);
  const ring = `<div class="ring">${ringSvg(used, color, 6)}<span>${Math.round(used)}%</span></div>`;
  const label = t("usedOf", { window: windowText(limit.window_minutes) });
  // Alone, its words sit beside the ring; two side by side, under it.
  if (!big) {
    return `<div class="limit stacked">${ring}<div class="label">${label}</div>
      <div class="when">${reset ? t("resetNotUsed") : `<b>${t("resetsIn", { time: untilText(limit.resets_at) })}</b><br>${resetClock(limit.resets_at)}`}</div></div>`;
  }
  return `<div class="limit">${ring}
    <div class="figures"><div class="label">${label}</div>
      <div class="reset">${icon("timer", 12)}${reset ? t("resetNotUsed") : t("resetsIn", { time: untilText(limit.resets_at) }) + (small ? "" : ` · ${resetClock(limit.resets_at)}`)}</div></div></div>`;
}

SuperNotch.widget({
  id: "codex_usage",
  icon: "terminal",
  className: "card ai-usage codex",
  maxSlots: 2,
  settings: [STYLE_SETTING],
  uses: ["ai"],

  sample() {
    const now = Date.now() / 1000;
    return { ai: { codex: { primary: { used_percent: 38, window_minutes: 300, resets_at: now + 2 * 3600 + 5 * 60 },
      secondary: { used_percent: 61, window_minutes: 10080, resets_at: now + 3 * 86400 + 4 * 3600 }, plan: "plus", as_of: now - 600 } } };
  },

  render(el, ctx) {
    if (!ctx.data.ai) { el.innerHTML = `<div class="empty">${t("loading")}</div>`; return; }
    const c = ctx.data.ai.codex;
    if (!c) { el.innerHTML = `<div class="empty">${icon("terminal", 22)}<div>${t("noCodex")}</div></div>`; return; }
    const plan = c.plan && ({ prolite: "Pro Lite", plus: "Plus", pro: "Pro", team: "Team", business: "Business", enterprise: "Enterprise" }[c.plan] ?? c.plan);
    // When Codex wrote them goes in the header (on hover in one slot).
    const when = c.as_of ? t("asOf", { time: resetClock(c.as_of) }) : "";
    el.title = when;
    const head = `<div class="ai-head">${icon("terminal", 13)}<span>Codex</span>${when && ctx.size !== "s" ? `<span class="as-of">${when}</span>` : ""}${plan ? `<span class="plan">${esc(plan)}</span>` : ""}</div>`;
    if (!c.primary) { el.innerHTML = head + `<div class="empty">${t("codexNotUsed")}</div>`; return; }
    const limits = [c.primary, ctx.size !== "s" ? c.secondary : null].filter(Boolean);
    if (ctx.settings.style === "bars") {
      const now = Date.now() / 1000;
      const rows = limits.map((l) => {
        const reset = l.resets_at <= now, used = reset ? 0 : Math.min(100, l.used_percent);
        const when = reset ? t("resetNotUsed") : t("resetsIn", { time: untilText(l.resets_at) }) + (ctx.size === "s" ? "" : ` · ${resetClock(l.resets_at)}`);
        return usageRow(t("usedOf", { window: windowText(l.window_minutes) }), used, codexColor(used), when);
      });
      el.innerHTML = head + `<div class="usage-rows">${rows.join("")}</div>`;
      return;
    }
    el.innerHTML = head + `<div class="ai-body limits">${limits.map((l) => limitView(l, limits.length === 1, ctx.size === "s")).join("")}</div>`;
  },
});
