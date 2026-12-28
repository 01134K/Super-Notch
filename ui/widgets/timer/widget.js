// Timer: pick the minutes on a ruler, then it counts down (also beside the
// camera while the notch is closed). ctx.data.timer is what timer.rs sends.

// Minutes picked on the ruler; starts at the configured length.
let timerMinutes = null;
const RULER_PX = 8, RULER_MAX = 120;

/** The ruler: drag it (or scroll sideways) to pick the minutes. */
function setupRuler(el) {
  const ruler = el.querySelector(".ruler"), strip = el.querySelector(".ruler-strip");
  strip.style.setProperty("--px", RULER_PX + "px");
  strip.style.setProperty("--max", RULER_MAX);
  strip.innerHTML = Array.from({ length: RULER_MAX / 15 + 1 }, (_, i) => `<span style="left:${i * 15 * RULER_PX}px">${i * 15}</span>`).join("");
  // Fractional while dragging so the ruler follows the finger; snaps on release.
  let position = timerMinutes;
  const show = (snap) => {
    strip.classList.toggle("snap", snap);
    strip.style.transform = `translateX(${-position * RULER_PX}px)`;
    const minutes = Math.round(position);
    if (minutes !== timerMinutes || snap) {
      timerMinutes = minutes;
      el.querySelector(".pick").textContent = formatDuration(minutes * 60);
      // Nothing to count down from zero.
      el.querySelector("[data-start]").disabled = minutes === 0;
    }
  };
  const clamp = (v) => Math.max(0, Math.min(RULER_MAX, v));
  const settle = () => { position = Math.round(position); show(true); };
  show(false);
  ruler.addEventListener("pointerdown", (down) => {
    ruler.setPointerCapture(down.pointerId);
    const start = position, x0 = down.clientX;
    ruler.onpointermove = (e) => { position = clamp(start - (e.clientX - x0) / RULER_PX); show(false); };
    ruler.onpointerup = ruler.onpointercancel = () => { ruler.onpointermove = ruler.onpointerup = null; settle(); };
  });
  let wheelTimer;
  ruler.addEventListener("wheel", (e) => {
    e.preventDefault();
    position = clamp(position + (Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY) / RULER_PX);
    show(false);
    clearTimeout(wheelTimer);
    wheelTimer = setTimeout(settle, 120);
  }, { passive: false });
}

/** Shows the time left in timer widget `el` without drawing it again. */
function tickTimer(el, timer) {
  const clock = el.querySelector(".clock.left");
  if (!clock) return false;
  clock.textContent = formatDuration(timer.remaining_secs);
  const done = timer.total_secs ? 1 - timer.remaining_secs / timer.total_secs : 0;
  const bar = el.querySelector(".timer-track > div");
  if (bar) bar.style.width = done * 100 + "%";
  el.querySelector(".ring-fill")?.setAttribute("stroke-dashoffset", 100 - (1 - done) * 100);
  return true;
}

SuperNotch.widget({
  id: "timer",
  icon: "timer",
  className: "card timer",
  maxSlots: 2,
  uses: ["timer"],

  sample: (ctx) => ({ timer: ctx.size === "s" ? { state: "running", remaining_secs: 975, total_secs: 1500 } : { state: "idle", remaining_secs: 0, total_secs: 0 } }),

  render(el, ctx) {
    const timer = ctx.data.timer;
    const running = timer.state === "running";
    const buttons = `<div class="timer-buttons">
      <button class="round" data-act="${running ? "pause" : "resume"}" title="${t(running ? "pause" : "resume")}">${icon(running ? "pause" : "play", 13)}</button>
      <button class="round" data-act="add" title="${t("addMinute")}">+1</button>
      <button class="round" data-act="cancel" title="${t("cancel")}">${icon("close", 13)}</button></div>`;
    if (timer.state === "idle") {
      timerMinutes ??= ctx.config.timer_minutes ?? 25;
      el.innerHTML = `<div class="heading">${t("timer")}</div>
        <div class="timer-row"><div class="clock pick">${formatDuration(timerMinutes * 60)}</div>
          <button class="round go" data-start title="${t("start")}">${icon("play", 14)}</button></div>
        <div class="ruler"><div class="ruler-strip"></div><div class="ruler-needle"></div></div>`;
      setupRuler(el);
    } else if (ctx.size === "s") {
      // One slot: the time in a ring that empties as it counts down.
      el.innerHTML = `<div class="timer-ring"><div class="ring">${ringSvg(100, "var(--orange)")}<div class="clock left"></div></div>${buttons}</div>`;
    } else {
      el.innerHTML = `<div class="heading">${t("timer")}</div>
        <div class="timer-row"><div class="clock left"></div>${buttons}</div>
        <div class="timer-track"><div></div></div>`;
    }
    tickTimer(el, timer);
    el.querySelector("[data-start]")?.addEventListener("click", async () => {
      if (timerMinutes > 0) { ctx.data.timer = await invoke("timer_start", { minutes: timerMinutes }); ctx.redraw(); }
    });
    for (const b of el.querySelectorAll("[data-act]")) {
      b.addEventListener("click", async () => {
        const act = b.dataset.act;
        ctx.data.timer = await invoke("timer_" + act, act === "add" ? { minutes: 1 } : {});
        ctx.redraw();
      });
    }
  },
});
