// Apps: buttons that open apps and web links. Each copy has its own list
// (settings.apps; empty uses config.apps): an app is its path, a link is
// { url, name }. ctx.data.apps holds each app's name and icon by path and
// ctx.data.linkIcons each link's icon by address; missing ones are asked
// for with ctx.need. Its preview in Settings shows the same list, so it
// has no sample data of its own.

const isLink = (item) => typeof item === "object" && item !== null;

/** A letter in a colored circle, for a link whose site has no icon. */
function letterIcon(name) {
  const hue = [...name].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 7);
  return `<span class="letter" style="background:hsl(${hue} 55% 45%)">${esc((name.trim()[0] ?? "?").toUpperCase())}</span>`;
}

SuperNotch.widget({
  id: "apps",
  icon: "apps",
  className: "apps",
  repeatable: true,
  settings: [{ key: "apps", type: "apps" }],
  uses: ["apps", "linkIcons"],

  render(el, ctx) {
    const items = ctx.settings.apps?.length ? ctx.settings.apps : ctx.config.apps ?? [];
    const paths = items.filter((i) => !isLink(i)), urls = items.filter(isLink).map((l) => l.url);
    const missingApps = paths.filter((p) => !(p in ctx.data.apps));
    const missingIcons = urls.filter((u) => !(u in ctx.data.linkIcons));
    if (missingApps.length) ctx.need("apps", missingApps);
    if (missingIcons.length) ctx.need("linkIcons", missingIcons);
    // Apps that are gone (uninstalled) are left out.
    const shown = items.filter((i) => isLink(i) || ctx.data.apps[i]);
    const button = (item, i) => {
      if (isLink(item)) {
        const src = ctx.data.linkIcons[item.url];
        return `<button class="app link" data-i="${i}" title="${esc(item.name)}\n${esc(item.url)}">${src ? `<img src="${src}">` : letterIcon(item.name)}<span>${esc(item.name)}</span></button>`;
      }
      const a = ctx.data.apps[item];
      return `<button class="app" data-i="${i}" title="${esc(a.name)}">${a.icon ? `<img src="${a.icon}">` : icon("apps", 36)}<span>${esc(a.name)}</span></button>`;
    };
    // A "+" at the end opens the settings, where the widget's list is chosen.
    const more = shown.length < 12 ? `<button class="app add-app">${icon("plus", 26)}<span>${t("addApps")}</span></button>` : "";
    el.innerHTML = shown.map(button).join("") + more;
    for (const b of el.querySelectorAll(".app[data-i]")) {
      const item = shown[b.dataset.i];
      b.addEventListener("click", () => (isLink(item) ? invoke("open_link", { url: item.url }) : invoke("open_app", { path: item })));
    }
    el.querySelector(".add-app")?.addEventListener("click", () => invoke("show_settings"));
  },
});
