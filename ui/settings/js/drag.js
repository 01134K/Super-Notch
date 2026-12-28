// ---- Dragging ----------------------------------------------------------
// With pointer events rather than HTML drag and drop, which the window's
// own handling of dropped files can swallow.

/**
 * Lifts `el` once the pointer moves a few points: a copy follows the
 * pointer while `el` stays in the page as the drop placeholder.
 * `move(e)` places it; `end()` runs after a real drag (not a click).
 */
function startDrag(down, el, move, end) {
  const r = el.getBoundingClientRect();
  const dx = down.clientX - r.left, dy = down.clientY - r.top;
  let ghost = null;
  const onMove = (e) => {
    if (!ghost) {
      if (Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < 4) return;
      closeMenu();
      ghost = el.cloneNode(true);
      ghost.classList.add("ghost");
      ghost.style.width = r.width + "px";
      document.body.append(ghost);
      el.classList.add("placeholder");
      document.body.classList.add("dragging");
    }
    ghost.style.transform = `translate(${e.clientX - dx}px, ${e.clientY - dy}px)`;
    move(e);
  };
  const onUp = () => {
    window.removeEventListener("pointermove", onMove);
    window.removeEventListener("pointerup", onUp);
    if (!ghost) return;
    ghost.remove();
    el.classList.remove("placeholder");
    document.body.classList.remove("dragging");
    for (const x of document.querySelectorAll(".drop-target, .full")) x.classList.remove("drop-target", "full");
    end();
  };
  window.addEventListener("pointermove", onMove);
  window.addEventListener("pointerup", onUp);
}

/**
 * Moves `el` within `container` to where the pointer is among the other
 * `selector` items, which wrap like text: before the first item the
 * pointer is above, or level with and left of the middle of. Otherwise
 * at the end (before `last`, e.g. the "Add" button, if given).
 */
function placeAmong(el, container, selector, e, last = null) {
  const others = [...container.querySelectorAll(selector)].filter((x) => x !== el);
  const before = others.find((x) => {
    const r = x.getBoundingClientRect();
    return e.clientY < r.top || (e.clientY <= r.bottom && e.clientX < r.left + r.width / 2);
  });
  const anchor = before ?? (last?.parentElement === container ? last : null);
  if (el.nextSibling !== anchor || el.parentElement !== container) container.insertBefore(el, anchor);
}

function setupPageDrags() {
  const editor = $("pages-editor");
  // Widgets: reorder within a page, or move to another with a free slot
  // (shrinking to fit if it has to).
  for (const tile of editor.querySelectorAll(".tile")) {
    const size = Number(tile.dataset.n);
    tile.addEventListener("pointerdown", (down) => {
      if (down.button !== 0 || down.target.closest("button")) return;
      // Where it came from, to go back to when held over a full page.
      const home = tile.parentElement, homeNext = tile.nextSibling;
      const goHome = () => {
        if (tile.parentElement !== home || tile.nextSibling !== homeNext) home.insertBefore(tile, homeNext);
        tile.style.setProperty("--n", size);
        tile.dataset.n = size;
      };
      startDrag(down, tile, (e) => {
        for (const x of editor.querySelectorAll(".drop-target, .full")) x.classList.remove("drop-target", "full");
        const target = document.elementFromPoint(e.clientX, e.clientY)?.closest(".page")?.querySelector(".slots");
        if (!target) return;
        const others = [...target.querySelectorAll(".tile")].filter((x) => x !== tile);
        const slots = pageCapacity(config.pages[target.closest(".page").dataset.i]);
        const free = slots - others.reduce((a, x) => a + Number(x.dataset.n), 0);
        if (free < 1) {
          target.classList.add("full");
          goHome();
          return;
        }
        target.classList.add("drop-target");
        const n = Math.min(size, free);
        tile.style.setProperty("--n", n);
        tile.dataset.n = n;
        const columns = Math.max(Number(target.style.getPropertyValue("--slots")) || 3, Math.min(slots, others.reduce((a, x) => a + Number(x.dataset.n), 0) + n));
        target.style.setProperty("--slots", columns);
        placeAmong(tile, target, ".tile", e, target.querySelector(".free"));
      }, () => {
        // Each tile still names the page and place it was drawn from.
        const before = config.pages.map((p) => ({ ...p, settings: [...p.settings] }));
        for (const el of editor.querySelectorAll(".page")) {
          const page = config.pages[el.dataset.i], tiles = [...el.querySelectorAll(".tile")];
          page.widgets = tiles.map((x) => x.dataset.w);
          page.sizes = tiles.map((x) => Number(x.dataset.n));
          page.settings = tiles.map((x) => before[x.dataset.page].settings[x.dataset.k] ?? { city: "", zones: [], apps: [] });
        }
        editing = null;
        previewPage = Number(tile.closest(".page").dataset.i);
        savePages();
      });
    });
  }
  // Pages: drag by the grip; Home stays first.
  for (const grip of editor.querySelectorAll(".grip:not(.locked)")) {
    const page = grip.closest(".page");
    grip.addEventListener("pointerdown", (down) => {
      if (down.button !== 0) return;
      startDrag(down, page, (e) => {
        const others = [...editor.querySelectorAll(".page")].filter((x) => x !== page);
        const before = others.slice(1).find((x) => { const r = x.getBoundingClientRect(); return e.clientY < r.top + r.height / 2; });
        if (page.nextSibling !== (before ?? null)) editor.insertBefore(page, before ?? null);
      }, () => {
        const order = [...editor.querySelectorAll(".page")].map((el) => Number(el.dataset.i));
        const old = config.pages;
        config.pages = order.map((i) => old[i]);
        previewPage = order.indexOf(Number(page.dataset.i));
        savePages();
      });
    });
  }
}

// "Add page": an empty group, or a page that starts with one widget (and
// is named after it).
$("add-page").addEventListener("click", (e) => {
  const items = [{ value: "group", label: t("emptyGroup"), icon: icon("tools", 16) }, "-", ...widgetItems(WIDGET_ORDER)];
  openMenu(e.currentTarget, items, (w) => {
    if (!widgetRepeatable(w)) removeWidget(w);
    const one = w !== "group";
    config.pages.push({ name: "", widgets: one ? [w] : [], sizes: one ? [widgetDefaultSlots(w)] : [], settings: one ? [{ city: "", zones: [], apps: [] }] : [], slots: 0 });
    previewPage = config.pages.length - 1;
    savePages();
  });
});

/** Takes widget `k` off `page`, with its size and settings. */
function removeAt(page, k) {
  page.widgets.splice(k, 1);
  page.sizes.splice(k, 1);
  page.settings.splice(k, 1);
}

/** Takes `w` off whichever page it is on. */
function removeWidget(w) {
  for (const p of config.pages) {
    const k = p.widgets.indexOf(w);
    if (k >= 0) removeAt(p, k);
  }
}

/**
 * Fits every page to the page width, as `fit_sizes` in
 * crates/core/src/config.rs does: no more widgets than slots, each within
 * the sizes it has layouts for, the largest shrinking until all fit.
 */
function fitPages() {
  for (const p of config.pages) {
    const slots = pageCapacity(p);
    p.widgets = p.widgets.slice(0, slots);
    p.settings = p.widgets.map((_, k) => p.settings?.[k] ?? { city: "", zones: [], apps: [] });
    p.sizes = p.widgets.map((w, k) => Math.max(1, Math.min(widgetMaxSlots(w, slots), p.sizes[k] ?? widgetDefaultSlots(w))));
    while (p.sizes.reduce((a, b) => a + b, 0) > slots) {
      const largest = p.sizes.lastIndexOf(Math.max(...p.sizes));
      if (p.sizes[largest] <= 1) break;
      p.sizes[largest]--;
    }
  }
}

function savePages() {
  fitPages();
  renderPages();
  save();
}
