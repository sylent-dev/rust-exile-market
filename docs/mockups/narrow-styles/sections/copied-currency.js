// Section A copied currency (26b4, 25a; roadmap.md): the pill « Show the market » asked for on 2026-12-20, weighed again since
// a currency copied unfolds its 7 days in the item history (26b2). Real prices and volumes of 2026-12-28.
// Open: 1 or 2, what the window over the game shows of a currency; 3 or 4, its volume; 5 or 6, the words of a price of low
// reliability, which count the units exchanged, not the trades.

const MC_WINDOWS = {
  block: { name: "Greater Exalted Orb", size: 7 },
  today: { name: "Greater Exalted Orb", size: 7, pill: true },
  spans: { name: "Greater Exalted Orb", size: 7, span: 24 },
  single: { name: "Hinekora's Lock" },
  thin: { name: "Lesser Essence of Ice" },
  fr: { name: "Greater Exalted Orb", size: 7, lang: "fr" },
};
const mcFoot = lang => moFoot(MO_TEXT[lang].ages, false);
// 1, the block of the market and of the item history, its title what was copied: nothing to press.
const mcHead = (currency, { size, lang }) => {
  const shown = size ? mkStack(currency, size, lang) : { ...currency, under: lang === "fr" ? "Monnaie" : "Currency" };
  const change = `${currency.change > 0 ? "+" : currency.change < 0 ? "−" : ""}${Math.abs(currency.change)}%`;
  return `<div class="mk-item mc-head is-open ${mkThin(currency)}"><span><b class="rarity-currency">${currency[lang]}</b><small>${shown.under}</small></span>`
    + `${mkPrice(shown.value, shown.orb, !size && currency.turned)}<span class="mk-change ${currency.change > 0 ? "is-up" : "is-down"}">${change}</span></div>`;
};
const mcBlock = state => {
  const lang = state.lang || "en";
  const currency = mkFind(state.name);
  const shown = state.size ? { ...currency, others: mkStack(currency, state.size, lang).others } : currency;
  const page = document.createElement("template");
  page.innerHTML = mkDetail(shown, { searched: state.searched, lang, still: state.still });
  // 4, the last hours to choose, one request to poe2scout at each currency shown.
  if (state.span) {
    const total = currency.volumes.slice(-state.span / 24).reduce((sum, day) => sum + day, 0);
    const units = page.content.querySelector("[data-mk-units]");
    units.removeAttribute("data-mk-units");
    units.textContent = mkAmount(total);
    units.insertAdjacentHTML("beforebegin", `<span class="mc-spans">${[24, 48, 72].map(span => `<span class="${span === state.span ? "on" : ""}" data-mc-span="${span}">${span}h</span>`).join("")}</span>`);
  }
  return `<div class="win mk-over">${mcHead(currency, { ...state, lang })}${page.innerHTML}${mcFoot(lang)}</div>`;
};
// 2, the blocks of today, and the pill under the price.
const mcToday = state => {
  const currency = mkFind(state.name);
  const one = parseFloat(currency.value) * MK_RATES[currency.orb];
  const all = value => ["div", "c", "ex"].map(key => mkOrbAmount(value, key));
  const body = document.createElement("template");
  body.innerHTML = mkDetail(currency, { lang: "en", still: state.still });
  return `<div class="win mk-over">${item({ rarity: "currency", name: currency.en, cls: "Stackable Currency", tags: [`Stack ${state.size}/20`], statsLabel: "Stats (1)" })}`
    + `${price({ values: all(one), stackValues: all(one * state.size), stackSize: state.size, rising: false, trend: `−${Math.abs(currency.change)}% over the last 7 days` })}`
    + `<div class="mc-more"><span class="pill" data-mc-pill>${state.open ? "Hide the market" : "Show the market"}</span></div>`
    + `${state.open ? body.content.querySelector(".mk-detail-body").outerHTML : ""}${offers(state.searched ? { ...MK_SEARCHED } : { state: "idle" })}${mcFoot("en")}</div>`;
};
const mcSlot = key => `<div data-mc-slot="${key}"></div>`;
const mcRedraw = slot => {
  const state = MC_WINDOWS[slot.dataset.mcSlot];
  slot.innerHTML = state.pill ? mcToday(state) : mcBlock(state);
};
new MutationObserver(() => document.querySelectorAll("[data-mc-slot]").forEach(mcRedraw)).observe(document.getElementById("sheet"), { childList: true });
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-mc-slot]");
  if (!slot) return;
  const state = MC_WINDOWS[slot.dataset.mcSlot];
  const [span, pill, search] = ["[data-mc-span]", "[data-mc-pill]", ".search-block"].map(name => event.target.closest(name));
  if (!span && !pill && !search) return;
  state.still = !pill;
  if (span) state.span = Number(span.dataset.mcSpan);
  if (pill) state.open = !state.open;
  if (search) state.searched = true;
  mcRedraw(slot);
});

// The tooltip of a row of low reliability, open.
const mcTip = (words, lang = "en") => `<div class="mk-card mc-tip">${mkRow(mkFind("Lesser Essence of Ice"), { key: "tip", even: true, lang })}<div class="app-tip"><span>${words}</span></div></div>`;

SECTIONS.unshift(["A copied currency (26b4)", [
  ["1 · Live · over the game, the block of the item history, always there (advised)", mcSlot("block")],
  ["2 · Live · over the game, the blocks of today and the pill", mcSlot("today")],
  ["3 · Live · the volume: that of the day under the cursor, else of the last hour (advised, in every window here)", mcSlot("single")],
  ["4 · Live · the volume over the last 24, 48 or 72 hours", mcSlot("spans")],
  ["5 · The words of a price of low reliability: what is counted (advised)", `<div class="mc-tips">${mcTip(MK_TEXT.en.thin(3))}${mcTip(MK_TEXT.en.thin(0))}${mcTip(MK_TEXT.fr.thin(3), "fr")}</div>`],
  ["6 · The words of today", `<div class="mc-tips">${mcTip("Low reliability: 3 trades")}${mcTip("Low reliability: no trade lately")}${mcTip("Fiabilité faible : 3 échanges", "fr")}</div>`],
  ["Live · a price of low reliability: gray, its volume in yellow; move over the days before", mcSlot("thin")],
  ["Live · une pile, en français", mcSlot("fr")],
]]);
