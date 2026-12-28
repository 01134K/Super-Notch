function renderPages() {
  const pages = config.pages;
  // Drawing the pages again must not move the window's scroll position.
  const scroller = document.querySelector("main"), top = scroller.scrollTop;
  $("pages-editor").innerHTML = pages.map((page, i) => {
    const slots = pageCapacity(page);
    const used = usedSlots(page);
    // A widget can grow into the free slots, up to the sizes it has layouts for.
    const tiles = page.widgets.map((w, k) => {
      const n = page.sizes[k], room = slots - used + n;
      const sizes = Array.from({ length: widgetMaxSlots(w, slots) }, (_, j) => j + 1).map((m) =>
        `<button data-size="${m}" class="${m === n ? "on" : ""}" ${m > room ? "disabled" : ""} title="${t("slotsCount", { n: m })}">${m}</button>`).join("");
      const own = widgetSettingFields(w, n).length
        ? `<button class="tile-gear ${editing === `${i}:${k}` ? "on" : ""}" data-edit="${k}" title="${t("widgetSettings")}">${icon("gear", 12)}</button>` : "";
      return `<div class="tile" data-w="${w}" data-page="${i}" data-k="${k}" data-n="${n}" style="--n:${n}" title="${t("widget_" + w)}">
        <div class="wm-frame" data-w="${widgetWidth(n)}" style="aspect-ratio:${widgetWidth(n)} / ${WIDGET_HEIGHT}"><div class="wm-host" data-n="${n}"></div>
          <button class="remove" data-remove="${k}" title="${t("remove")}">${icon("close", 10)}</button></div>
        <div class="tile-bar"><div class="tile-name">${icon(widgetIcon(w), 13)}<span>${t("widget_" + w)}</span></div>
          <div class="sizes">${sizes}</div>${own}</div></div>`;
    }).join("");
    // Auto: room up to 3, then one more slot to grow into.
    const columns = page.slots ? page.slots : used < 3 ? 3 : 4;
    const free = Array.from({ length: columns - used }, () =>
      `<button class="free" data-add title="${t("addWidget")}">${icon("plus", 14)}</button>`).join("");
    const placeholder = esc(pageName(pages.map((p, j) => (j === i ? { ...p, name: "" } : p)), i));
    return `<div class="group page" data-i="${i}">
      <div class="page-head">
        <span class="grip ${i === 0 ? "locked" : ""}" title="${t("dragToReorder")}">${icon('<path fill="currentColor" d="M9 5.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zm0 6.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zm0 6.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zM18 5.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zm0 6.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0zm0 6.5a1.5 1.5 0 1 1-3 0 1.5 1.5 0 0 1 3 0z"/>', 14)}</span>
        <button class="page-icon" data-icon title="${t("pageIcon")}">${icon(pageIcon(pages, i), 16)}</button>
        <input value="${esc(page.name)}" placeholder="${placeholder}" maxlength="24" data-name spellcheck="false">
        <div class="seg" title="${t("pageSlots")}">${[0, 3, 4].map((n) => `<button data-slots="${n}" class="${n === (page.slots ?? 0) ? "on" : ""}">${t("slots_" + (n || "auto"))}</button>`).join("")}</div>
        <button class="icon-btn" data-move="-1" ${i <= 1 ? "disabled" : ""} title="${t("moveLeft")}">${icon('<path ' + STROKE + ' d="M14.5 6l-6 6 6 6"/>', 14)}</button>
        <button class="icon-btn" data-move="1" ${i === 0 || i === pages.length - 1 ? "disabled" : ""} title="${t("moveRight")}">${icon('<path ' + STROKE + ' d="M9.5 6l6 6-6 6"/>', 14)}</button>
        <button class="icon-btn" data-delete ${i === 0 ? "disabled" : ""} title="${t("deletePage")}">${icon("trash", 14)}</button>
      </div>
      <div class="slots" style="--slots:${columns}">${tiles}${free}</div>
      ${editing?.startsWith(i + ":") && widgetSettingFields(page.widgets[editing.split(":")[1]], page.sizes[editing.split(":")[1]]).length ? `<div class="widget-settings" data-settings></div>` : ""}
    </div>`;
  }).join("");

  for (const el of document.querySelectorAll(".page")) {
    const i = Number(el.dataset.i), page = pages[i];
    el.addEventListener("pointerenter", () => { if (previewPage !== i) { previewPage = i; renderPreview(); } });
    el.querySelector("[data-name]").addEventListener("change", (e) => { page.name = e.target.value; savePages(); });
    el.querySelector("[data-icon]").addEventListener("click", (e) => {
      const auto = pageIcon(pages.map((p, j) => (j === i ? { ...p, icon: "" } : p)), i);
      openIconPicker(e.currentTarget, page.icon ?? "", auto, (name) => { page.icon = name; previewPage = i; savePages(); });
    });
    // Widgets on other pages are offered too; picking one moves it here,
    // unless it is one that can be placed again.
    for (const b of el.querySelectorAll("[data-add]")) {
      b.addEventListener("click", (e) => {
        openMenu(e.currentTarget, widgetItems(WIDGET_ORDER.filter((w) => widgetRepeatable(w) || !page.widgets.includes(w))), (w) => {
          if (!widgetRepeatable(w)) removeWidget(w);
          const free = pageCapacity(page) - usedSlots(page);
          page.widgets.push(w);
          page.sizes.push(Math.min(widgetDefaultSlots(w), free));
          page.settings.push({ city: "", zones: [], apps: [] });
          previewPage = i;
          savePages();
        });
      });
    }
    for (const b of el.querySelectorAll("[data-remove]")) {
      b.addEventListener("click", () => { removeAt(page, Number(b.dataset.remove)); editing = null; savePages(); });
    }
    for (const b of el.querySelectorAll("[data-edit]")) {
      b.addEventListener("click", () => {
        const key = `${i}:${b.dataset.edit}`;
        editing = editing === key ? null : key;
        renderPages();
      });
    }
    for (const b of el.querySelectorAll("[data-slots]")) {
      b.addEventListener("click", () => { page.slots = Number(b.dataset.slots); previewPage = i; savePages(); });
    }
    for (const tile of el.querySelectorAll(".tile")) {
      for (const b of tile.querySelectorAll("[data-size]")) {
        b.addEventListener("click", () => {
          page.sizes[Number(tile.dataset.k)] = Number(b.dataset.size);
          previewPage = i;
          savePages();
        });
      }
    }
    el.querySelector("[data-delete]").addEventListener("click", () => { pages.splice(i, 1); previewPage = Math.max(0, i - 1); savePages(); });
    for (const b of el.querySelectorAll("[data-move]")) {
      b.addEventListener("click", () => {
        const j = i + Number(b.dataset.move);
        [pages[i], pages[j]] = [pages[j], pages[i]];
        previewPage = j;
        savePages();
      });
    }
  }

  // Each tile shows the widget itself, drawn with sample data.
  for (const tile of document.querySelectorAll(".tile")) {
    const page = pages[tile.dataset.page], k = Number(tile.dataset.k);
    previewWidget(tile.querySelector(".wm-host"), tile.dataset.w, page.sizes[k], settingsOf(page, k), config, previewOptions);
  }
  setupPageDrags();
  fitScaled();
  const panel = document.querySelector("[data-settings]");
  if (panel) renderWidgetSettings(panel);
  $("add-page").innerHTML = `${icon("plus", 12)}${t("addPage")}`;
  $("add-page").disabled = pages.length >= 6;
  renderPreview();
  // Last, once everything has its height (earlier, the page is briefly
  // shorter and the position would be cut back).
  scroller.scrollTop = top;
}
