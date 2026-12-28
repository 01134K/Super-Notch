// ---- Scrolling titles ----------------------------------------------------
/**
 * Makes every `.marquee` in `root` whose text does not fit scroll back and
 * forth, at an even reading speed. Measured again whenever its box
 * changes size (e.g. a widget's share of the page).
 */
const marqueeSizes = new ResizeObserver((entries) => { for (const e of entries) fitMarquee(e.target); });
function applyMarquees(root = document) {
  for (const el of root.querySelectorAll(".marquee")) {
    marqueeSizes.observe(el);
    fitMarquee(el);
  }
}
function fitMarquee(el) {
  el.classList.remove("scrolling", "loop", "bounce");
  const text = el.firstElementChild;
  const over = el.scrollWidth - el.clientWidth;
  const mode = config?.title_scroll ?? "loop";
  if (mode === "still" || over <= 2 || !el.clientWidth || !text) return;
  // About 30 points a second, plus the pauses.
  if (mode === "loop") {
    // The text and a copy after it (::after, 48 points on); one full
    // turn brings the copy to where the text started.
    const turn = el.scrollWidth + 48;
    text.dataset.copy = text.textContent;
    el.style.setProperty("--shift", `${-turn}px`);
    el.style.setProperty("--duration", `${Math.max(5, turn / 30 / 0.78)}s`);
  } else {
    el.style.setProperty("--shift", `${-(over + 16)}px`);
    el.style.setProperty("--duration", `${Math.max(4, over / 30 / 0.64)}s`);
  }
  el.classList.add("scrolling", mode);
}
