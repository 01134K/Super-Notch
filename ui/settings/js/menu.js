/** Menu items for widgets, noting the page a widget would move from. */
function widgetItems(widgets) {
  return widgets.map((w) => {
    const from = widgetRepeatable(w) ? -1 : pageOf(w);
    return {
      value: w, label: t("widget_" + w), icon: icon(widgetIcon(w), 16),
      note: from >= 0 ? t("movesFrom", { page: pageName(config.pages, from) }) : "",
    };
  });
}

/**
 * Opens a menu under `anchor`. `items` are { value, label, icon, note } or
 * "-" for a separator; `onPick(value)` runs for the chosen one. With
 * `search`, a field on top filters by label. Returns the menu element.
 */
let openedMenu = null;
function openMenu(anchor, items, onPick, { search = false } = {}) {
  closeMenu();
  const menu = document.createElement("div");
  menu.className = "menu";
  const render = (filter = "") => {
    const q = filter.trim().toLowerCase();
    const shown = items.filter((it) => it === "-" ? !q : it.label.toLowerCase().includes(q));
    const list = shown.map((it) => it === "-" ? `<div class="menu-sep"></div>` :
      `<button class="menu-item" data-value="${esc(it.value)}"><span class="menu-icon">${it.icon ?? ""}</span>
        <span class="menu-label">${esc(it.label)}</span>${it.note ? `<span class="menu-note">${esc(it.note)}</span>` : ""}</button>`).join("");
    menu.querySelector(".menu-list").innerHTML = list || `<div class="menu-empty">${t("noMatches")}</div>`;
    for (const b of menu.querySelectorAll(".menu-item")) {
      b.addEventListener("pointerenter", () => setActive(b));
      b.addEventListener("click", () => { closeMenu(); onPick(b.dataset.value); });
    }
    setActive(menu.querySelector(".menu-item"));
  };
  const setActive = (b) => {
    for (const x of menu.querySelectorAll(".menu-item.active")) x.classList.remove("active");
    b?.classList.add("active");
    b?.scrollIntoView({ block: "nearest" });
  };
  menu.innerHTML = (search ? `<input placeholder="${t("search")}" spellcheck="false">` : "") + `<div class="menu-list"></div>`;
  document.body.append(menu);
  render();

  // Below the button, or above it when there is no room.
  const r = anchor.getBoundingClientRect(), m = menu.getBoundingClientRect();
  menu.style.left = Math.max(8, Math.min(r.left, innerWidth - m.width - 8)) + "px";
  menu.style.top = (r.bottom + 4 + m.height > innerHeight - 8 ? Math.max(8, r.top - 4 - m.height) : r.bottom + 4) + "px";

  const field = menu.querySelector("input");
  field?.addEventListener("input", () => render(field.value));
  (field ?? menu).focus?.();
  menu.addEventListener("keydown", (e) => {
    const all = [...menu.querySelectorAll(".menu-item")], cur = all.indexOf(menu.querySelector(".menu-item.active"));
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      setActive(all[(cur + (e.key === "ArrowDown" ? 1 : -1) + all.length) % all.length]);
    } else if (e.key === "Enter") {
      menu.querySelector(".menu-item.active")?.click();
    }
  });
  openedMenu = menu;
  return menu;
}

/**
 * Opens a grid of icons under `anchor` for a page's tab: "Automatic"
 * (showing `auto`, the icon it would get) and PAGE_ICONS. `onPick` gets the
 * name chosen, or "" for automatic.
 */
function openIconPicker(anchor, current, auto, onPick) {
  closeMenu();
  const menu = document.createElement("div");
  menu.className = "menu icon-picker";
  const cell = (name, title) => `<button class="${name === current ? "on" : ""}" data-icon="${name}" title="${esc(title)}">${icon(name || auto, 18)}</button>`;
  menu.innerHTML = `<button class="menu-item ${current ? "" : "active"}" data-icon=""><span class="menu-icon">${icon(auto, 16)}</span>
      <span class="menu-label">${t("iconAuto")}</span></button><div class="menu-sep"></div>
    <div class="icon-grid">${PAGE_ICONS.map((n) => cell(n, n.replace("_", " "))).join("")}</div>`;
  document.body.append(menu);
  for (const b of menu.querySelectorAll("[data-icon]")) {
    b.addEventListener("click", () => { closeMenu(); onPick(b.dataset.icon); });
  }
  const r = anchor.getBoundingClientRect(), m = menu.getBoundingClientRect();
  menu.style.left = Math.max(8, Math.min(r.left, innerWidth - m.width - 8)) + "px";
  menu.style.top = (r.bottom + 4 + m.height > innerHeight - 8 ? Math.max(8, r.top - 4 - m.height) : r.bottom + 4) + "px";
  openedMenu = menu;
  return menu;
}

function closeMenu() {
  openedMenu?.remove();
  openedMenu = null;
}
// A click elsewhere, Escape or scrolling closes the menu.
document.addEventListener("pointerdown", (e) => {
  if (openedMenu && !openedMenu.contains(e.target) && !e.target.closest(".add-button")) closeMenu();
});
document.addEventListener("keydown", (e) => { if (e.key === "Escape") closeMenu(); });
document.querySelector("main").addEventListener("scroll", closeMenu);
