// Now Playing: artwork, title, artist, a seek bar and the controls.
// ctx.data.playing is the song (see media.rs), with `appIcon` when the
// player sends no artwork; ctx.data.playingAt is when it was received.

/** Where the song is now, counting on from when it was received. */
function songPosition(data) {
  const p = data.playing;
  if (!p) return 0;
  const extra = p.playing ? ((Date.now() - data.playingAt) / 1000) * (p.rate || 1) : 0;
  return Math.min(p.duration || Infinity, p.elapsed + extra);
}

// While the seek bar is dragged: where to (in seconds).
let scrubbing = null;

/** Moves the seek bar of Now Playing widget `el` to where the song is. */
function tickSong(el, data) {
  const p = data.playing, fill = el.querySelector(".fill");
  if (!p || !fill) return;
  const pos = scrubbing ?? songPosition(data);
  fill.style.width = p.duration ? (pos / p.duration) * 100 + "%" : "0";
  el.querySelector(".elapsed").textContent = formatDuration(pos);
}

SuperNotch.widget({
  id: "now_playing",
  icon: "music",
  className: "media",
  defaultSlots: 2,
  uses: ["playing"],

  sample: () => ({
    playing: { title: t("mockSong"), artist: t("mockArtist"), album: "", duration: 209, elapsed: 74, playing: true, artwork: sampleImage("#ffd21e", "#ff6a3d") },
    playingAt: Date.now(),
  }),

  render(el, ctx) {
    const p = ctx.data.playing;
    if (!ctx.config.now_playing || !p) {
      el.innerHTML = `<div class="art placeholder">${icon("music", 34)}</div>
        <div class="media-body"><div class="title">${t("nothingPlaying")}</div><div class="sub">${t("nothingPlayingHint")}</div></div>`;
      return;
    }
    const art = p.artwork
      ? `<img class="art" src="${p.artwork}">`
      : `<div class="art placeholder">${p.appIcon ? `<img src="${p.appIcon}" class="app-icon-big">` : icon("music", 34)}</div>`;
    const sub = [p.artist, p.album].filter(Boolean).join(" — ");
    el.innerHTML = `${art}
      <div class="media-body">
        <div class="title marquee"><span>${esc(p.title)}</span></div>
        <div class="sub marquee"><span>${esc(sub)}</span></div>
        <div class="progress" ${p.duration > 0 ? "" : "hidden"}>
          <span class="elapsed"></span><div class="track"><div class="fill"></div></div><span>${formatDuration(p.duration)}</span>
        </div>
        <div class="controls">
          <button class="control" data-cmd="previous">${icon("previous", 20)}</button>
          <button class="control big" data-cmd="toggle">${icon(p.playing ? "pause" : "play", 26)}</button>
          <button class="control" data-cmd="next">${icon("next", 20)}</button>
        </div>
      </div>`;
    tickSong(el, ctx.data);
    for (const b of el.querySelectorAll("[data-cmd]")) {
      b.addEventListener("click", () => {
        invoke("media_command", { command: b.dataset.cmd });
        if (b.dataset.cmd === "toggle") {
          // Answer at once; the helper confirms a moment later.
          p.elapsed = songPosition(ctx.data);
          ctx.data.playingAt = Date.now();
          p.playing = !p.playing;
          ctx.redraw();
        }
      });
    }
    el.querySelector(".art").addEventListener("click", () => invoke("media_open_app"));
    const track = el.querySelector(".track");
    track.addEventListener("pointerdown", (e) => {
      track.setPointerCapture(e.pointerId);
      const seek = (ev) => {
        const r = track.getBoundingClientRect();
        return Math.max(0, Math.min(1, (ev.clientX - r.left) / r.width)) * p.duration;
      };
      scrubbing = seek(e);
      tickSong(el, ctx.data);
      track.onpointermove = (ev) => { scrubbing = seek(ev); tickSong(el, ctx.data); };
      track.onpointerup = (ev) => {
        const pos = seek(ev);
        invoke("media_seek", { position: pos });
        p.elapsed = pos;
        ctx.data.playingAt = Date.now();
        scrubbing = null;
        track.onpointermove = track.onpointerup = null;
      };
    });
  },
});
