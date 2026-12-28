// ---- Live data ---------------------------------------------------------------
// Keeps DATA up to date for the widgets: what only the notch can do, such as
// asking the app, running the camera or ticking the clocks.

/** Fetches what a widget asked for with ctx.need(kind, arg). */
const asked = new Set();
async function needData(kind, arg) {
  const missing = arg.filter((p) => !asked.has(kind + p));
  if (!missing.length) return;
  missing.forEach((p) => asked.add(kind + p));
  if (kind === "apps") {
    for (const a of await invoke("app_entries", { paths: missing })) DATA.apps[a.path] = a;
    // Apps that are gone (uninstalled) stay out.
    for (const p of missing) DATA.apps[p] ??= null;
  } else if (kind === "linkIcons") {
    // Icons kept when the links were added; nothing goes online here.
    const icons = await invoke("link_icons", { urls: missing });
    missing.forEach((u, i) => { DATA.linkIcons[u] = icons[i]; });
  } else {
    return;
  }
  drawWidgets(kind);
}

// ---- Now playing: app icons, the artwork's color, the seek bars
const appIcons = {};
/** The artwork, or for players that send none (e.g. Firefox) the app's icon. */
function artworkSrc() {
  if (!playing) return null;
  if (playing.artwork) return playing.artwork;
  const bundle = playing.bundle;
  if (!bundle) return null;
  if (!(bundle in appIcons)) {
    appIcons[bundle] = null;
    invoke("media_app_icon", { bundle }).then((src) => {
      appIcons[bundle] = src;
      if (src && playing?.bundle === bundle && !playing.artwork) {
        playing.appIcon = src;
        drawWidgets("playing");
        if (state) renderWings();
      }
    });
  }
  return (playing.appIcon = appIcons[bundle]);
}

/** Moves the seek bars on, while they can be seen. */
function tickSongs() {
  if (!state?.open) return;
  for (const el of document.querySelectorAll('#pages [data-widget="now_playing"]')) tickSong(el, DATA);
}
setInterval(tickSongs, 500);

// Tint the level meter and the artwork's glow with the artwork's color.
let glowFor = null;
function glowFromArtwork() {
  if (!playing?.artwork || glowFor === playing.artwork_id) return;
  glowFor = playing.artwork_id;
  const img = new Image();
  img.onload = () => {
    const c = document.createElement("canvas");
    c.width = c.height = 12;
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0, 12, 12);
    const d = g.getImageData(0, 0, 12, 12).data;
    let best = [255, 210, 30], bestScore = -1;
    for (let i = 0; i < d.length; i += 4) {
      const [r, gr, b] = [d[i], d[i + 1], d[i + 2]];
      const max = Math.max(r, gr, b), min = Math.min(r, gr, b);
      const score = (max - min) * (max / 255);   // saturated and bright
      if (score > bestScore) { bestScore = score; best = [r, gr, b]; }
    }
    // Grey artwork: keep the brand yellow.
    const color = bestScore < 40 ? "rgb(255,210,30)" : `rgb(${best.join(",")})`;
    document.documentElement.style.setProperty("--bars", color);
    document.documentElement.style.setProperty("--art-glow", color.replace("rgb", "rgba").replace(")", ",.35)"));
  };
  img.src = playing.artwork;
}

// ---- Timer
function setTimer(s) {
  const stateChanged = s.state !== timer.state;
  timer = s;
  for (const el of document.querySelectorAll('#pages [data-widget="timer"]')) {
    if (stateChanged || !tickTimer(el, s)) drawWidget(el);
  }
  const wing = $("wing-timer");
  if (wing) wing.textContent = formatDuration(s.remaining_secs);
}

// ---- Calendar
async function refreshCalendar() {
  calendar = await invoke("calendar_events");
  drawWidgets("calendar");
}

// ---- Mirror: the camera runs only while its page is on show in the open notch
let cameraStarting = false;
async function syncMirror() {
  const want = !!state?.open && currentPageHas("mirror");
  if (want && !DATA.camera && !cameraStarting) {
    cameraStarting = true;
    // The widget asks for the permission with a button; until it is
    // granted, the camera is not tried.
    DATA.cameraAccess = await invoke("camera_access");
    if (DATA.cameraAccess !== "granted") {
      cameraStarting = false;
      drawWidgets("camera");
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ video: { width: 640, height: 480 }, audio: false });
      if (!state?.open || !currentPageHas("mirror")) stream.getTracks().forEach((tr) => tr.stop());
      else { DATA.camera = stream; DATA.cameraFailed = false; }
    } catch {
      DATA.cameraFailed = true;
    }
    cameraStarting = false;
    drawWidgets("camera");
  } else if (!want && DATA.camera) {
    DATA.camera.getTracks().forEach((tr) => tr.stop());
    DATA.camera = null;
    drawWidgets("camera");
  }
}

// ---- Batteries, clocks and countdowns: only while their page is on show
/** Whether the page on show has widget `w`. */
function currentPageHas(w) {
  return !!config?.pages[state?.tab ?? 0]?.widgets.includes(w);
}

async function refreshShown() {
  if (!state?.open) return;
  if (currentPageHas("devices")) { DATA.devices = await invoke("devices_list"); drawWidgets("devices"); }
  // Clocks and countdowns move on by themselves.
  for (const w of ["world_clock", "claude_usage", "codex_usage"]) {
    if (currentPageHas(w)) for (const el of document.querySelectorAll(`#pages [data-widget="${w}"]`)) drawWidget(el);
  }
}
setInterval(refreshShown, 5000);
