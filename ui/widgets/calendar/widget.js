// Calendar: the day in big numbers, then the next events today and
// tomorrow in each calendar's color. ctx.data.calendar is what
// `calendar_events` returns.

function calendarDay(unix) {
  const d = new Date(unix * 1000), now = new Date();
  const tomorrow = new Date(now); tomorrow.setDate(now.getDate() + 1);
  if (d.toDateString() === now.toDateString() || d < now) return t("today");
  if (d.toDateString() === tomorrow.toDateString()) return t("tomorrow");
  return d.toLocaleDateString(LANG === "th" ? "th-TH" : "en-GB", { weekday: "short", day: "numeric", month: "short" });
}

SuperNotch.widget({
  id: "calendar",
  icon: "calendar",
  className: "card calendar",
  uses: ["calendar"],

  sample() {
    const at = (h, m) => { const d = new Date(); d.setHours(h, m, 0, 0); return d.getTime() / 1000; };
    const events = [[t("mockEvent1"), "#ff9d00", 10], [t("mockEvent2"), "#32d74b", 12.5], [t("mockEvent3"), "#0a84ff", 16], [t("mockEvent4"), "#bf5af2", 18]];
    return { calendar: { access: "granted", events: events.map(([title, color, h]) => ({ title, color, start: at(h, (h % 1) * 60), end: at(h + 1, (h % 1) * 60), all_day: false })) } };
  },

  render(el, ctx) {
    const calendar = ctx.data.calendar;
    let body;
    if (!calendar || calendar.access === "not_determined") {
      body = `<div class="empty">${icon("calendar", 24)}<button class="pill-button allow">${t("showCalendar")}</button></div>`;
    } else if (calendar.access === "denied") {
      body = `<div class="empty">${icon("calendar", 24)}<div>${t("calendarDenied")}</div></div>`;
    } else if (!calendar.events.length) {
      body = `<div class="empty">${icon("check", 22)}<div>${t("noEvents")}</div></div>`;
    } else {
      let lastDay = t("today");
      body = `<div class="events">` + calendar.events.map((e) => {
        const day = calendarDay(e.start);
        const header = day !== lastDay ? `<div class="heading" style="margin-top:2px">${day}</div>` : "";
        lastDay = day;
        const time = e.all_day ? t("allDay") : `${formatTime(e.start)} – ${formatTime(e.end)}`;
        return `${header}<div class="event"><div class="bar" style="background:${esc(e.color)}"></div>
          <div class="body"><div class="title" style="font-size:12px">${esc(e.title)}</div><div class="time">${time}</div></div></div>`;
      }).join("") + `</div>`;
    }
    const now = new Date(), locale = LANG === "th" ? "th-TH" : "en-GB";
    el.innerHTML = `<div class="cal-head"><div class="cal-day">${now.getDate()}</div><div>
      <div class="cal-wd">${now.toLocaleDateString(locale, { weekday: "short" })}</div>
      <div class="cal-month">${now.toLocaleDateString(locale, { month: "long" })}</div></div></div>${body}`;
    el.querySelector(".allow")?.addEventListener("click", () => invoke("calendar_request"));
    el.onclick = (e) => { if (calendar?.access === "granted" && !e.target.closest("button")) invoke("calendar_open"); };
  },
});
