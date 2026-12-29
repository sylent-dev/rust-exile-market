// Section A copied currency (26b4, 25a; owner, 2026-12-29): over the game, the block of the item history, always there. Set aside:
// the pill « Show the market » under the blocks of today (376 px high, 262 here); the volume of the last 24, 48 or 72 hours, a
// request at each currency shown; the market itself, whose search would take the keys at each currency copied.
// Real prices and volumes of 2026-12-28.
const MC_WINDOWS = {
  block: { name: "Greater Exalted Orb", size: 7 },
  searched: { name: "Greater Exalted Orb", size: 7, searched: true },
  single: { name: "Hinekora's Lock" },
  thin: { name: "Lesser Essence of Ice" },
  fr: { name: "Greater Exalted Orb", size: 7, lang: "fr", searched: true },
};
const mcFoot = lang => moFoot(MO_TEXT[lang].ages, false);
// The title is that of the item history, the change of the price in place of the age; it opens nothing.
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
  return `<div class="win mk-over">${mcHead(currency, { ...state, lang })}${mkDetail(shown, { searched: state.searched, lang, still: state.still })}${mcFoot(lang)}</div>`;
};
const mcSlot = key => `<div data-mc-slot="${key}"></div>`;
const mcRedraw = slot => {
  const state = MC_WINDOWS[slot.dataset.mcSlot];
  slot.innerHTML = mcBlock(state);
};
new MutationObserver(() => document.querySelectorAll("[data-mc-slot]").forEach(mcRedraw)).observe(document.getElementById("sheet"), { childList: true });
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-mc-slot]");
  if (!slot || !event.target.closest(".search-block")) return;
  Object.assign(MC_WINDOWS[slot.dataset.mcSlot], { searched: true, still: true });
  mcRedraw(slot);
});

// The tooltip of a row of low reliability, open.
const mcTip = (words, lang = "en") => `<div class="mk-card mc-tip">${mkRow(mkFind("Lesser Essence of Ice"), { key: "tip", even: true, lang })}<div class="app-tip"><span>${words}</span></div></div>`;

SECTIONS.unshift(["A copied currency (26b4)", [
  ["Live · over the game, a stack: the whole of it, the price of one under its name", mcSlot("block")],
  ["Live · its offers searched: a look before the exchange of the game, without Check on trade", mcSlot("searched")],
  ["Live · en français, les offres cherchées", mcSlot("fr")],
  ["Live · one currency; under the cursor, a day gives its price and its volume", mcSlot("single")],
  ["Live · a price of low reliability: gray, its volume in yellow", mcSlot("thin")],
  ["The words of a price of low reliability, in the tooltip of a row", `<div class="mc-tips">${mcTip(MK_TEXT.en.thin(3))}${mcTip(MK_TEXT.en.thin(0))}${mcTip(MK_TEXT.fr.thin(3), "fr")}</div>`],
]]);
