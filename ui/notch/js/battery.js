// ---- Battery -----------------------------------------------------------
function renderBattery() {
  const el = $("battery");
  el.hidden = !battery;
  if (!battery) return;
  el.className = "battery" + (battery.charging ? " charging" : battery.percent <= 20 && !battery.plugged ? " low" : "");
  el.innerHTML = `<span>${battery.percent}%</span>${icon(batteryIcon(battery.percent, battery.charging), 24)}`;
}
