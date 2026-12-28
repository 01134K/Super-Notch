// Mirror: the camera, flipped like a mirror. The notch turns the camera on
// only while the Mirror's page is on show (ctx.data.camera is the stream).

SuperNotch.widget({
  id: "mirror",
  icon: "mirror",
  className: "mirror",
  defaultSlots: 2,
  uses: ["camera"],

  sample: () => ({ camera: null, sampleFace: true }),

  render(el, ctx) {
    const { camera } = ctx.data;
    if (ctx.data.sampleFace) {
      el.innerHTML = `<div class="glass">${icon("mirror", 34)}<span>${t("widget_mirror")}</span></div>`;
    } else if (camera) {
      // Keep the playing video if it is already there.
      if (el.querySelector("video")?.srcObject === camera) return;
      const video = document.createElement("video");
      Object.assign(video, { autoplay: true, muted: true, playsInline: true, srcObject: camera });
      el.replaceChildren(video);
    } else if (ctx.data.cameraAccess === "not_determined") {
      el.innerHTML = `<div class="empty">${icon("mirror", 26)}<div>${t("mirrorAsk")}</div><button class="pill-button" data-ask>${t("allowCamera")}</button></div>`;
      el.querySelector("[data-ask]").addEventListener("click", () => invoke("camera_request"));
    } else if (ctx.data.cameraAccess === "denied" || ctx.data.cameraFailed) {
      el.innerHTML = `<div class="empty">${icon("mirror", 26)}<div>${t("cameraDenied")}</div><button class="pill-button" data-settings>${t("openSettings")}</button></div>`;
      el.querySelector("[data-settings]").addEventListener("click", () => invoke("camera_settings"));
    } else {
      el.innerHTML = `<div class="empty">${icon("mirror", 26)}<div>${t("mirrorHint")}</div></div>`;
    }
  },
});
