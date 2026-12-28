function renderPreview() {
  const pages = config.pages;
  previewPage = Math.min(previewPage, pages.length - 1);
  $("mini-tabs").innerHTML = pages.map((_, i) =>
    `<button class="mini-tab ${i === previewPage ? "on" : ""}" data-i="${i}">${icon(pageIcon(pages, i), 14)}<span>${esc(pageName(pages, i))}</span></button>`).join("");
  $("mini-status").innerHTML = icon(batteryIcon(80), 24) + icon("gear", 16);
  const page = pages[previewPage];
  // As wide as that page makes the notch; the width animates.
  $("mini").style.width = openWidth(pageWidth(page)) + "px";
  if (page.widgets.length) {
    $("mini-body").replaceChildren(...page.widgets.map((w, k) => {
      const host = document.createElement("div");
      host.className = "mini-widget";
      previewWidget(host, w, page.sizes[k] ?? 1, settingsOf(page, k), config, previewOptions);
      return host;
    }));
  } else {
    $("mini-body").innerHTML = `<div class="mini-empty">${t("emptyPage")}</div>`;
  }
  for (const b of $("mini-tabs").children) b.addEventListener("click", () => { previewPage = Number(b.dataset.i); renderPages(); });
  for (const el of document.querySelectorAll(".page")) el.classList.toggle("previewing", Number(el.dataset.i) === previewPage);
  fitScaled();
}

/** Scales each real-size drawing to the room it has. */
function fitScaled() {
  const screen = $("screen"), mini = $("mini");
  // The widest notch (4 slots) fills most of the screen.
  mini.style.setProperty("--k", (screen.clientWidth * 0.94) / openWidth(4));
  for (const frame of document.querySelectorAll(".wm-frame")) {
    const k = frame.clientWidth / Number(frame.dataset.w);
    frame.style.setProperty("--k", k);
  }
}
new ResizeObserver(fitScaled).observe(document.body);
