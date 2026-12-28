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
    b.addEventListener("click", () => {
      invoke("notch_set_tab", { tab: i });
      state.tab = i;
      renderTabs();
    });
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

$("settings").innerHTML = icon("gear", 16);
$("settings").title = "";
$("settings").addEventListener("click", () => invoke("show_settings"));
