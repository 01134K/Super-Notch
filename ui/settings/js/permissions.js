// ---- Permissions -------------------------------------------------------
async function refreshPermissions() {
  const p = await invoke("permissions_status");
  $("ax-dot").classList.toggle("ok", p.accessibility);
  $("ax-status").textContent = t(p.accessibility ? "granted" : "notGranted");
  $("ax-request").hidden = p.accessibility;
  const cal = p.calendar === "granted";
  $("cal-dot").classList.toggle("ok", cal);
  $("cal-status").textContent = t(cal ? "granted" : "notGranted");
  // Once denied, only System Settings can change it.
  $("cal-request").hidden = p.calendar !== "not_determined";
  const cam = p.camera === "granted";
  $("cam-dot").classList.toggle("ok", cam);
  $("cam-status").textContent = t(cam ? "granted" : "notGranted");
  $("cam-request").hidden = p.camera !== "not_determined";
  $("cam-settings").hidden = p.camera !== "denied";
}
$("ax-request").addEventListener("click", () => invoke("request_accessibility"));
$("cal-request").addEventListener("click", () => invoke("calendar_request"));
$("cam-request").addEventListener("click", () => invoke("camera_request"));
$("cam-settings").addEventListener("click", () => invoke("camera_settings"));
listen("calendar-access", refreshPermissions);
listen("camera-access", refreshPermissions);
setInterval(refreshPermissions, 2000);
