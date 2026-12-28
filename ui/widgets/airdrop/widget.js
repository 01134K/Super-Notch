// AirDrop: files dropped on it are sent with AirDrop straight away (the
// notch handles the drop).

SuperNotch.widget({
  id: "airdrop",
  icon: "airdrop",
  className: "card airdrop-zone",
  maxSlots: 2,

  render(el) {
    el.innerHTML = `<div class="disc">${icon("airdrop", 26)}</div><div class="title" style="color:var(--fg)">AirDrop</div><div>${t("airdropDrop")}</div>`;
  },
});
