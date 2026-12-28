// Batteries: the Mac and connected Bluetooth devices; rows in one slot,
// rings when wider. ctx.data.devices is what devices.rs sends.

const DEVICE_ICONS = { mac: "laptop", headphones: "headphones", keyboard: "keyboard", mouse: "mouse", trackpad: "mouse", gamepad: "bluetooth", other: "bluetooth" };

SuperNotch.widget({
  id: "devices",
  icon: "devices",
  className: "card devices",
  maxSlots: 2,
  uses: ["devices"],

  sample: () => ({
    devices: [{ kind: "mac", name: "", battery: 82, charging: true }, { kind: "headphones", name: "AirPods Pro", battery: 64 },
      { kind: "mouse", name: "Magic Mouse", battery: 18 }, { kind: "keyboard", name: "Magic Keyboard", battery: 91 }],
  }),

  render(el, ctx) {
    const devices = ctx.data.devices;
    if (!devices.length) { el.innerHTML = `<div class="empty">${icon("devices", 22)}<div>${t("noDevices")}</div></div>`; return; }
    const name = (d) => esc(d.kind === "mac" ? t("thisMac") : d.name);
    const low = (d) => !d.charging && d.battery <= 20;
    if (ctx.size === "s") {
      el.innerHTML = devices.slice(0, 3).map((d) => `<div class="dev-row">${icon(DEVICE_ICONS[d.kind], 16)}<span class="name">${name(d)}</span>
        <span class="pct">${d.battery == null ? t("connected") : `${d.charging ? icon("bolt", 11) : ""}${d.battery}%`}</span>
        ${d.battery == null ? "" : `<div class="meter"><div class="${low(d) ? "low" : ""}" style="width:${d.battery}%"></div></div>`}</div>`).join("");
    } else {
      el.innerHTML = `<div class="rings">${devices.slice(0, 4).map((d) => `<div class="dev-ring"><div class="ring">
        ${ringSvg(d.battery, low(d) ? "var(--red)" : "var(--green)", 6)}<span>${icon(DEVICE_ICONS[d.kind], 20)}</span></div>
        <div>${d.battery == null ? t("connected") : d.battery + "%"}</div><div class="name">${name(d)}</div></div>`).join("")}</div>`;
    }
  },
});
