// Shelf: files dragged up to the notch wait here until dragged out again.
// ctx.data.shelf is the list from shelf.rs. Dropping files is handled by
// the notch (it finds the widget under the pointer).

SuperNotch.widget({
  id: "shelf",
  icon: "tray",
  className: "shelf",
  defaultSlots: 2,
  uses: ["shelf"],

  sample: () => ({
    shelf: ["Report.pdf", "Photo.jpg", "Notes.txt", "Slides.key", "Song.mp3"].map((name, i) =>
      ({ name, path: "/" + name, icon: sampleImage(["#ffffff", "#ffd21e", "#64d2ff", "#ff9d00", "#bf5af2"][i]) })),
  }),

  render(el, ctx) {
    const shelf = ctx.data.shelf;
    const files = shelf.length
      ? shelf.map((f, i) => `
        <div class="file" data-i="${i}" title="${esc(f.name)}">
          ${f.icon ? `<img src="${f.icon}">` : icon("tray", 40)}
          <div class="name">${esc(f.name)}</div>
          <button class="x" data-remove="${i}">${icon("close", 11)}</button>
        </div>`).join("")
      : `<div class="empty">${icon("tray", 28)}<div class="title" style="color:var(--fg)">${t("dropHere")}</div><div>${t("dropHint")}</div></div>`;
    el.innerHTML = `<div class="drop ${shelf.length ? "filled" : ""}">${files}</div>
      <div class="shelf-actions" ${shelf.length ? "" : "hidden"}>
        <button class="action" data-act="airdrop">${icon("airdrop", 18)}<span>${t("airdrop")}</span></button>
        <button class="action" data-act="clear">${icon("trash", 18)}<span>${t("clear")}</span></button>
      </div>`;
    el.querySelector('[data-act="airdrop"]').addEventListener("click", () => invoke("shelf_airdrop", { paths: shelf.map((f) => f.path) }));
    el.querySelector('[data-act="clear"]').addEventListener("click", () => invoke("shelf_clear"));
    for (const item of el.querySelectorAll(".file")) {
      const f = shelf[item.dataset.i];
      item.addEventListener("dblclick", () => invoke("shelf_open", { path: f.path }));
      item.addEventListener("contextmenu", (e) => { e.preventDefault(); invoke("shelf_reveal", { path: f.path }); });
      item.addEventListener("mousedown", (down) => {
        if (down.button !== 0 || down.target.closest(".x")) return;
        // Start a native drag once the pointer moves a little.
        const move = (ev) => {
          if (Math.hypot(ev.clientX - down.clientX, ev.clientY - down.clientY) < 4) return;
          cleanup();
          invoke("shelf_drag", { paths: [f.path] }).catch(() => {});
        };
        const cleanup = () => { window.removeEventListener("mousemove", move); window.removeEventListener("mouseup", cleanup); };
        window.addEventListener("mousemove", move);
        window.addEventListener("mouseup", cleanup);
      });
    }
    for (const b of el.querySelectorAll("[data-remove]")) {
      b.addEventListener("click", () => invoke("shelf_remove", { path: shelf[b.dataset.remove].path }));
    }
  },
});
