// System Stats: CPU, GPU, memory and network. One slot shows bars; wider,
// graphs of the last minute. ctx.data.stats is what stats.rs sends.

// Colors checked for color-blind readers against the black notch.
const SERIES = { level: "#FFD21E", in: "#3F8AE0", out: "#D87200" };
const HISTORY = 40;

// An area under one series (or just lines, for several), newest at the
// right edge; `max` is the top of the scale.
function chartSvg(series, max) {
  const x = (i, n) => ((HISTORY - n + i) / (HISTORY - 1)) * 100;
  const y = (v) => 100 - Math.min(v / max, 1) * 100;
  const parts = series.map(({ values, color }) => {
    if (values.length < 2) return "";
    const pts = values.map((v, i) => `${x(i, values.length).toFixed(2)},${y(v).toFixed(2)}`);
    const area = series.length === 1 ? `<path d="M${pts[0].split(",")[0]},100L${pts.join("L")}L100,100Z" fill="${color}" fill-opacity="0.18"/>` : "";
    return `${area}<path class="line" d="M${pts.join("L")}" stroke="${color}"/>`;
  });
  return `<svg viewBox="0 0 100 100" preserveAspectRatio="none">${parts.join("")}</svg>`;
}

function chart(id, label, value, series, max, wide = false) {
  return `<div class="chart${wide ? " wide" : ""}" data-chart="${id}">
    <div class="head"><span>${label}</span><span class="num">${value}</span></div>
    <div class="plot">${chartSvg(series, max)}</div></div>`;
}

function statsGraphs(el, ctx) {
  const s = ctx.data.stats, h = s?.history, hover = el._hover;
  const len = h ? h.cpu.length : 0;
  // Pointing at a graph reads out that moment instead of now.
  const at = hover && len ? Math.max(0, Math.min(len - 1, hover.index - (HISTORY - len))) : len - 1;
  const pick = (list) => list?.[at - (len - list.length)];
  const pct = (v) => (v == null ? "–" : Math.round(v * 100) + "%");
  const ago = hover && len && at < len - 1 ? ` · −${Math.round((len - 1 - at) * 1.5)}s` : "";
  const netMax = h ? Math.max(1024, ...h.net_in, ...h.net_out) * 1.1 : 1;
  const level = (values) => [{ values: values ?? [], color: SERIES.level }];
  const hasGpu = s?.gpu != null;
  const row = ctx.size === "l";
  const charts = [
    chart("cpu", t("cpu"), (s ? pct(pick(h.cpu)) : "–") + ago, level(h?.cpu), 1),
    hasGpu ? chart("gpu", t("gpu"), pct(pick(h.gpu)) + ago, level(h.gpu), 1) : "",
    chart("memory", t("memory"), (s ? pct(pick(h.memory)) : "–") + ago, level(h?.memory), 1),
    chart("network", t("network"),
      s ? `<span class="net"><span class="key" style="background:${SERIES.in}"></span>↓ ${formatBytes(pick(h.net_in) ?? 0)}/s</span> <span class="net"><span class="key" style="background:${SERIES.out}"></span>↑ ${formatBytes(pick(h.net_out) ?? 0)}/s</span>` : "–",
      [{ values: h?.net_in ?? [], color: SERIES.in }, { values: h?.net_out ?? [], color: SERIES.out }], netMax, !hasGpu && !row),
  ];
  el.innerHTML = `<div class="charts${hasGpu ? " has-gpu" : ""}${row ? " row" : ""}">${charts.join("")}</div>`;
  if (hover) {
    const plot = el.querySelector(`[data-chart="${hover.chart}"] .plot`);
    plot?.insertAdjacentHTML("beforeend", `<div class="cursor" style="left:${(hover.index / (HISTORY - 1)) * 100}%"></div>`);
  }
  el.onpointermove = (e) => {
    const plot = e.target.closest(".plot");
    const before = el._hover;
    if (!plot) el._hover = null;
    else {
      const r = plot.getBoundingClientRect();
      const index = Math.max(0, Math.min(HISTORY - 1, Math.round(((e.clientX - r.left) / r.width) * (HISTORY - 1))));
      el._hover = { chart: plot.parentElement.dataset.chart, index };
    }
    if (JSON.stringify(before) !== JSON.stringify(el._hover)) statsGraphs(el, ctx);
  };
  el.onpointerleave = () => { el._hover = null; statsGraphs(el, ctx); };
}

SuperNotch.widget({
  id: "stats",
  icon: "cpu",
  className: "card stats",
  uses: ["stats"],

  sample() {
    const wave = (seed, lo, hi) => Array.from({ length: HISTORY }, (_, i) => lo + (hi - lo) * (0.5 + 0.5 * Math.sin(i * 0.5 + seed) * Math.cos(i * 0.23 + seed * 2)));
    const history = { cpu: wave(1, 0.1, 0.35), gpu: wave(2, 0.05, 0.5), memory: wave(3, 0.82, 0.86), net_in: wave(4, 2e3, 9e4), net_out: wave(5, 1e3, 1.5e4) };
    const last = (k) => history[k][HISTORY - 1];
    return { stats: { cpu: last("cpu"), gpu: last("gpu"), memory_used: 14.4e9, memory_total: 17.2e9, net_in: last("net_in"), net_out: last("net_out"), history } };
  },

  render(el, ctx) {
    el.classList.toggle("graphs", ctx.size !== "s");
    if (ctx.size !== "s") return statsGraphs(el, ctx);
    el.onpointermove = el.onpointerleave = null;
    const s = ctx.data.stats;
    const cpu = s ? Math.round(s.cpu * 100) : 0;
    const mem = s && s.memory_total ? s.memory_used / s.memory_total : 0;
    const bar = (ic, label, value, text) => `<div class="stat">${icon(ic, 17)}<div><div>${label}</div><div class="meter"><div style="width:${value}%"></div></div></div><span class="num">${text}</span></div>`;
    el.innerHTML = bar("cpu", t("cpu"), cpu, s ? cpu + "%" : "–")
      + (s?.gpu != null ? bar("gpu", t("gpu"), Math.round(s.gpu * 100), Math.round(s.gpu * 100) + "%") : "")
      + bar("memory", t("memory"), mem * 100, s ? Math.round(mem * 100) + "%" : "–")
      + `<div class="stat">${icon("network", 17)}<div>${t("network")}</div><span class="num">${s ? `<span class="net">↓ ${formatBytes(s.net_in)}<span class="unit">/s</span></span><span class="net">↑ ${formatBytes(s.net_out)}<span class="unit">/s</span></span>` : "–"}</span></div>`;
  },
});
