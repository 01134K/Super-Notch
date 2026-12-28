// ---- Apps for the Apps widget --------------------------------------------
let installed = [];
const installedIcons = {};
let iconsLoaded = false;
const itemKey = (item) => (typeof item === "string" ? item : item.url);

/**
 * Chips for the Apps widget's list (apps and web links) read by `get` and
 * stored by `set`, with "Add app" and "Add link". Drag chips to reorder.
 */
function renderAppList(container, get, set) {
  const list = get();
  const paths = list.filter((i) => typeof i === "string"), links = list.filter((i) => typeof i !== "string");
  // Names and icons come from what the previews already fetched, so the
  // list draws at once (no empty moment that makes the page jump); anything
  // missing is fetched and the list drawn again.
  const missingApps = paths.filter((p) => !(p in previewData.apps)), missingIcons = links.map((l) => l.url).filter((u) => !(u in previewData.linkIcons));
  if (missingApps.length) previewNeed("apps", missingApps, () => container.isConnected && renderAppList(container, get, set));
  if (missingIcons.length) previewNeed("linkIcons", missingIcons, () => container.isConnected && renderAppList(container, get, set));
  const apps = previewData.apps, linkIcons = previewData.linkIcons;
  const chip = (item) => {
    const key = itemKey(item);
    if (typeof item !== "string") {
      return `<span class="widget-chip" data-app="${esc(key)}" title="${esc(item.url)}">${linkIcons[key] ? `<img src="${linkIcons[key]}">` : icon("globe", 14)}${esc(item.name)}<button data-remove="${esc(key)}" title="${t("remove")}">${icon("close", 10)}</button></span>`;
    }
    const a = apps[key];
    // Still loading: its name from the path for now.
    const name = a?.name ?? key.split("/").pop().replace(/\.app$/, "");
    return a === null ? "" : `<span class="widget-chip" data-app="${esc(key)}">${a?.icon ? `<img src="${a.icon}">` : ""}${esc(name)}<button data-remove="${esc(key)}" title="${t("remove")}">${icon("close", 10)}</button></span>`;
  };
  const room = list.length < 12;
  container.innerHTML = list.map(chip).join("")
    + (room ? `<button class="add-button" data-add-app>${icon("plus", 12)}${t("addApp")}</button><button class="add-button" data-add-link>${icon("globe", 12)}${t("addLink")}</button>` : "");
  const save_ = (next) => { set(next); renderPages(); save(); };
  for (const b of container.querySelectorAll("[data-remove]")) b.addEventListener("click", () => save_(list.filter((i) => itemKey(i) !== b.dataset.remove)));
  // Drag to change the order in the notch.
  for (const el of container.querySelectorAll("[data-app]")) {
    el.addEventListener("pointerdown", (down) => {
      if (down.button !== 0 || down.target.closest("button")) return;
      startDrag(down, el, (e) => placeAmong(el, container, "[data-app]", e, container.querySelector("[data-add-app]")), () => {
        const byKey = Object.fromEntries(list.map((i) => [itemKey(i), i]));
        save_([...container.querySelectorAll("[data-app]")].map((c) => byKey[c.dataset.app]));
      });
    });
  }
  container.querySelector("[data-add-app]")?.addEventListener("click", async (e) => {
    const button = e.currentTarget;
    const items = installed.filter((a) => !list.includes(a.path)).map((a) => ({
      value: a.path, label: a.name, icon: installedIcons[a.path] ? `<img src="${installedIcons[a.path]}">` : icon("apps", 14),
    }));
    const menu = openMenu(button, items, (path) => save_([...list, path]), { search: true });
    // Icons for every installed app take a moment; fill them in as they come.
    if (!iconsLoaded) {
      iconsLoaded = true;
      for (const a of await invoke("app_entries", { paths: installed.map((x) => x.path) })) installedIcons[a.path] = a.icon;
    }
    for (const el of menu.querySelectorAll(".menu-item")) {
      const src = installedIcons[el.dataset.value];
      if (src) el.querySelector(".menu-icon").innerHTML = `<img src="${src}">`;
    }
  });
  container.querySelector("[data-add-link]")?.addEventListener("click", () => openLinkForm(container, list, save_));
}

/**
 * The form for a web link: the page has to load before it is added, so a
 * link in the notch always works. Its name comes from the site and can be
 * changed.
 */
function openLinkForm(container, list, save_) {
  container.parentElement.querySelector(".link-form")?.remove();
  const form = document.createElement("div");
  form.className = "link-form";
  form.innerHTML = `
    <input type="text" data-url placeholder="${t("linkUrl")}" spellcheck="false" autocapitalize="off">
    <input type="text" data-name placeholder="${t("linkName")}" maxlength="40" spellcheck="false">
    <button class="button" data-check>${t("addLink")}</button>
    <div class="link-status"></div>`;
  container.after(form);
  const url = form.querySelector("[data-url]"), name = form.querySelector("[data-name]");
  const status = form.querySelector(".link-status"), button = form.querySelector("[data-check]");
  url.focus();
  const check = async () => {
    const typed = url.value.trim();
    if (!typed) { url.focus(); return; }
    button.disabled = true;
    status.className = "link-status muted";
    status.textContent = t("checkingLink");
    try {
      const info = await invoke("link_info", { url: typed });
      if (list.some((i) => itemKey(i) === info.url)) {
        status.className = "link-status error-text";
        status.textContent = t("linkExists");
        button.disabled = false;
        return;
      }
      save_([...list, { url: info.url, name: name.value.trim() || info.name }]);
    } catch (e) {
      status.className = "link-status error-text";
      status.textContent = t(e === "not_web" ? "linkNotWeb" : "linkUnreachable");
      button.disabled = false;
    }
  };
  button.addEventListener("click", check);
  for (const field of [url, name]) field.addEventListener("keydown", (e) => { if (e.key === "Enter") check(); if (e.key === "Escape") form.remove(); });
}

$("reset").addEventListener("click", async () => {
  try {
    config = await invoke("reset_config");
    render();
    toast(t("restored"));
  } catch (e) {
    toast(`${t("saveFailed")}: ${e}`, true);
  }
});

// Changes made elsewhere, e.g. the Enabled item in the menu bar.
listen("config-changed", (e) => {
  if (JSON.stringify(e.payload) !== JSON.stringify(config)) { config = e.payload; render(); }
});

Promise.all([invoke("get_config"), invoke("list_apps")]).then(([c, a]) => {
  config = c;
  installed = a;
  render();

});
