// ---- Shape ---------------------------------------------------------------
function applyState(s) {
  const wasOpen = state?.open;
  state = s;
  const root = document.documentElement.style;
  root.setProperty("--notch-w", s.closed.width + "px");
  root.setProperty("--notch-h", s.notch.height + "px");
  root.setProperty("--closed-h", s.closed.height + "px");
  root.setProperty("--open-w", s.expanded.width + "px");
  root.setProperty("--open-h", s.expanded.height + "px");
  applyZoom();
  // The header leaves the camera's width free in the middle.
  document.querySelector("header").style.gridTemplateColumns = `1fr ${s.notch.width}px 1fr`;
  document.body.classList.toggle("open", s.open);
  document.body.classList.toggle("flat", s.closed.height === 0);
  document.body.classList.toggle("away", !!s.hidden);
  document.body.classList.toggle("bare", s.has_notch && !s.open && s.view.view === "idle");
  document.body.classList.toggle("closing", !!wasOpen && !s.open);
  if (s.open && !wasOpen) onOpen();
  renderWings();
  renderTabs();
}

/** Scales the open notch's content to the size chosen in Settings. */
function applyZoom() {
  document.documentElement.style.setProperty("--zoom", (config?.open_size ?? 100) / 100);
}

function onOpen() {
  tickSongs();
  if (hasWidget("calendar")) refreshCalendar();
}

// Called when the notch opens or closes or the page changes.
let shownKey = "";
function onShownChange() {
  const key = `${state?.open}|${state?.tab}`;
  if (key === shownKey) return;
  shownKey = key;
  refreshShown();
  syncMirror();
}
