// ---- Pages ---------------------------------------------------------------
// Each page is a <section> of widgets; every placed widget gets its own
// element, drawn by its definition in ui/widgets/<id>/widget.js.

const hasWidget = (w) => !!config?.pages.some((p) => p.widgets.includes(w));

/** The context a placed widget is drawn with (see ui/widgets/api.js). */
function widgetContext(el) {
  const page = config.pages[el.dataset.page], n = Number(el.dataset.slots);
  return {
    size: widgetSize(n), slots: n, settings: page?.settings?.[el.dataset.k] ?? {}, config, data: DATA, preview: false,
    redraw: () => drawWidget(el),
    need: needData,
  };
}

function drawWidget(el) {
  const def = WIDGETS[el.dataset.widget];
  if (!def || !config) return;
  def.render(el, widgetContext(el));
  applyMarquees(el);
}

/** Draws again every placed widget that shows `key` of DATA (or all). */
function drawWidgets(key) {
  for (const el of document.querySelectorAll("#pages [data-widget]")) {
    if (!key || WIDGETS[el.dataset.widget]?.uses.includes(key)) drawWidget(el);
  }
}

/** Builds the tabs and pages from the config; only when the pages change. */
let layoutKey = "";
function layoutPages() {
  const key = JSON.stringify(config.pages) + LANG;
  if (key === layoutKey) return;
  layoutKey = key;
  $("pages").replaceChildren(...config.pages.map((page, i) => {
    const section = document.createElement("section");
    section.dataset.page = i;
    // Auto pages (slots 0) are 3 wide, or 4 when their widgets need it.
    const used = page.sizes.reduce((a, b) => a + b, 0);
    section.style.setProperty("--slots", page.slots || Math.max(3, Math.min(4, used)));
    if (!page.widgets.length) section.innerHTML = `<div class="empty">${icon("tools", 24)}<div>${t("emptyPage")}</div></div>`;
    page.widgets.forEach((w, k) => {
      const def = WIDGETS[w];
      if (!def) return;
      const el = document.createElement("div");
      // Its size in slots, as set in the settings, picks its layout.
      const n = page.sizes[k] ?? 1;
      el.className = def.className;
      Object.assign(el.dataset, { widget: w, page: i, k, slots: n, size: widgetSize(n) });
      el.style.setProperty("--n", n);
      section.append(el);
    });
    return section;
  }));
  drawWidgets();
  $("tabs").replaceChildren(...config.pages.map((_, i) => {
    const b = document.createElement("button");
    b.className = "tab";
    b.dataset.page = i;
    b.addEventListener("click", () => showTab(i));
    return b;
  }));
}

function renderTabs() {
  if (!state || !config) return;
  layoutPages();
  const current = state.tab < config.pages.length ? state.tab : 0;
  for (const b of $("tabs").children) {
    const i = Number(b.dataset.page), page = config.pages[i];
    const name = pageName(config.pages, i);
    const badge = page.widgets.includes("shelf") && shelf.length ? `<span class="badge">${shelf.length}</span>` : "";
    b.classList.toggle("on", i === current);
    b.innerHTML = `${icon(pageIcon(config.pages, i), 14)}<span>${esc(name)}</span>${badge}`;
    b.title = name;
  }
  for (const section of $("pages").children) section.hidden = Number(section.dataset.page) !== current;
  onShownChange();
}

/** Shows page `i`; swiped to (`from` 1: the next, -1: the previous), it slides in. */
function showTab(i, from = 0) {
  invoke("notch_set_tab", { tab: i });
  state.tab = i;
  renderTabs();
  const section = $("pages").querySelector(`section[data-page="${i}"]`);
  if (!section || !from) return;
  section.classList.remove("slide-next", "slide-prev");
  void section.offsetWidth; // start the animation again
  section.classList.add(from > 0 ? "slide-next" : "slide-prev");
}

// ---- Two fingers sideways on the trackpad: the next or previous page.
// One page per swipe. After it, the swipe's momentum is ignored: its events
// only ever slow down, so events speeding up again from there (or after a
// pause) are the next swipe. What scrolls sideways itself (a full Shelf, the
// timer's ruler) keeps the swipe.
const SWIPE_PAGE = 40;
let swipeX = 0, swiped = false, swipeEnd;
// After a page change: whether the swipe is still speeding up, its top
// speed, the lowest speed since, and the last one.
let rising = false, peak = 0, low = 0, last = 0;
function scrollsSideways(el, dx) {
  for (; el && el !== document.body; el = el.parentElement) {
    if (el.scrollWidth <= el.clientWidth + 1 || !/auto|scroll/.test(getComputedStyle(el).overflowX)) continue;
    if (dx > 0 ? el.scrollLeft + el.clientWidth < el.scrollWidth - 1 : el.scrollLeft > 0) return true;
  }
  return false;
}
document.addEventListener("wheel", (e) => {
  if (!state?.open || !config || e.defaultPrevented) return;
  clearTimeout(swipeEnd);
  swipeEnd = setTimeout(() => { swipeX = 0; swiped = false; }, 120);
  const speed = Math.abs(e.deltaX);
  if (swiped) {
    if (rising && speed >= last) peak = Math.max(peak, speed);
    else if (rising) { rising = false; low = speed; }
    else low = Math.min(low, speed);
    last = speed;
    if (rising || low > peak * 0.5 || speed < Math.max(low * 2, 6)) return;
    swiped = false; // speeding up again out of the momentum: a new swipe
    swipeX = 0;
  }
  last = speed;
  if (speed <= Math.abs(e.deltaY) || scrollsSideways(e.target, e.deltaX)) return;
  swipeX += e.deltaX;
  if (Math.abs(swipeX) < SWIPE_PAGE) return;
  swiped = true;
  rising = true;
  peak = speed;
  // Fingers to the left (natural scrolling) bring the page on the right.
  const next = state.tab + Math.sign(swipeX);
  if (next >= 0 && next < config.pages.length) showTab(next, Math.sign(swipeX));
}, { passive: true });

$("settings").innerHTML = icon("gear", 16);
$("settings").title = "";
$("settings").addEventListener("click", () => invoke("show_settings"));
