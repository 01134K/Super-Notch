// ---- Closed wings ------------------------------------------------------
let wingsKey = "";
function renderWings() {
  const v = state.view;
  const drawn = !state.has_notch;
  let left = "", right = "";
  const p = v.peek;
  if (v.view === "media" && playing) {
    const src = artworkSrc();
    left = src ? `<img class="art-mini ${playing.artwork ? "" : "app-icon"}" src="${src}">` : `<div class="art-mini" style="display:grid;place-items:center">${icon("music", 13)}</div>`;
    // Without a camera in the middle there is room for the title too.
    if (drawn) left += `<span class="label media-title marquee"><span>${esc(playing.title)}</span></span>`;
    right = `<div class="bars ${playing.playing ? "" : "paused"}"><span></span><span></span><span></span><span></span></div>`;
  } else if (v.view === "timer") {
    const paused = timer.state === "paused";
    left = `<span style="color:var(--orange)">${icon(paused ? "pause" : "timer", 16)}</span>`;
    right = `<span class="value" style="color:var(--orange)" id="wing-timer">${formatDuration(timer.remaining_secs)}</span>`;
  } else if (v.view === "peek") {
    ({ left, right } = peekWings(p));
  }
  const idle = drawn && v.view === "idle";
  // Re-render (and re-animate) only when what is shown changes, not the values.
  const key = v.view + (p ? p.kind + (p.name ?? "") + (p.connected ?? "") : "") + (playing?.artwork_id ?? "") + (artworkSrc() ? "1" : "")
    + (drawn ? "drawn" + (playing?.title ?? "") : "") + (idle ? state.items.join() + state.closed.height : "");
  const wings = $("wings");
  if (key !== wingsKey) {
    wingsKey = key;
    wings.innerHTML = idle
      ? (state.closed.height ? `<div class="idle">${state.items.map((i) => `<span class="item item-${i.replace("_", "-")}" data-item="${i}"></span>`).join("")}</div>` : "")
      : `<div class="wing left">${left}</div><div class="wing right">${right}</div>`;
    if (idle) refreshIdle();
    applyMarquees(wings);
  } else if (p && (p.kind === "volume" || p.kind === "brightness")) {
    // Follow the key presses without restarting the animation.
    wings.querySelector(".left").innerHTML = left;
    wings.querySelector(".level > div").style.width = p.value * 100 + "%";
  } else if (v.view === "media") {
    wings.querySelector(".bars")?.classList.toggle("paused", !playing?.playing);
  }
}
