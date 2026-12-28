// Clipboard: text copied lately; click one to copy it again.
// ctx.data.clips is the history from clipboard.rs.

SuperNotch.widget({
  id: "clipboard",
  icon: "clipboard",
  className: "card clipboard",
  uses: ["clips"],

  sample: () => ({
    clips: [t("mockClip1"), "https://github.com/super-notch", t("mockClip2"), "npm run build", t("mockClip3"), "#FFD21E", t("mockClip4"), "192.168.1.20", "Done!"]
      .map((preview) => ({ preview })),
  }),

  render(el, ctx) {
    const clips = ctx.data.clips;
    const head = `<div class="top"><div class="heading">${t("widget_clipboard")}</div>${clips.length ? `<button class="clear">${t("clear")}</button>` : ""}</div>`;
    el.innerHTML = head + (clips.length
      ? `<div class="clips">${clips.map((c, i) => `<button class="clip-item" data-i="${i}" title="${esc(c.preview)}"><span>${esc(c.preview)}</span></button>`).join("")}</div>`
      : `<div class="empty">${icon("clipboard", 22)}<div>${t("clipboardEmpty")}</div></div>`);
    el.querySelector(".clear")?.addEventListener("click", () => invoke("clipboard_clear"));
    for (const b of el.querySelectorAll(".clip-item")) {
      b.addEventListener("click", async () => {
        if (await invoke("clipboard_copy", { index: Number(b.dataset.i) })) {
          const first = el.querySelector(".clip-item");
          first?.classList.add("copied");
          if (first) first.innerHTML = `<span>${t("copied")}</span>`;
        }
      });
    }
  },
});
