// Section The tabs Item History and Market (26b2, v0.7.0; specs.md, Item History and Market): the main window at its
// first size, 420 × 720, live. The rows of the market and what they unfold are in js/market.js; the prices are real
// (js/market-data.js), the items copied and the offers made up. The order and the names of the categories wait for the
// owner, who reads them in the game.

// The last ten items copied: an item with its blocks, or a currency of the market (`currency`).
const MK_ESTIMATE = { estimate: true, values: ["4.2", "86", "1.5K"], offers: "18 similar", note: "Median of the 5 cheapest similar offers, 3.8 to 4.5 div." };
const MK_SEARCHED = { count: "10 of 18", age: "searched 2m ago", columns: ["Price", "Listed"], rows: ["3.8", "4", "4", "4.2", "4.5", "4.5", "5", "5", "5.5", "6"]
  .map((v, index) => ({ v, k: "div", when: `${[2, 5, 1, 9, 3, 7, 4, 2, 11, 6][index]}h ago`, away: index === 3 })) };
const mkRare = (name, base, worth, age, facts = {}) => ({ rarity: "rare", name, base, worth, age, ...facts });
const MK_ITEMS = [
  mkRare("Armageddon Loop", "Ruby Ring", ["4.2", "div"], "2m", { it: { ...RING, base: "Ruby Ring" }, stats: RING_FILTERS, price: MK_ESTIMATE, offers: MK_SEARCHED }),
  { rarity: "currency", name: "Hinekora's Lock", base: "Currency", age: "6m", currency: "Hinekora's Lock" },
  mkRare("Dread Suit", "Expert Hexer's Robe", null, "9m", { it: { rarity: "rare", tags: ["ilvl 79"], props: [["Energy Shield", "312"]], req: "Requires Level 65 · 157 Int", statsLabel: "Stats (6)" } }),
  { rarity: "unique", name: "Headhunter", base: "Heavy Belt", worth: ["12.4", "div"], age: "14m", it: HH, stats: HH_STATS, price: HH_PRICE, offers: HH_OFFERS },
  mkRare("Rage Barb", "Gemini Bow", ["1.1", "div"], "21m", { it: BOW_RARE, stats: BOW_FILTERS, price: { ...MK_ESTIMATE, values: ["1.1", "22", "430"], note: "Median of the 5 cheapest similar offers, 0.9 to 1.2 div." }, offers: MK_SEARCHED }),
  { rarity: "currency", name: "Greater Exalted Orb", base: "Stack of 7", age: "22m", currency: "Greater Exalted Orb" },
  { rarity: "magic", name: "Glimmering Sapphire Ring of the Lynx", base: "Magic ring", worth: ["6", "ex"], estimated: true, age: "35m", it: MAGIC, price: { ...MK_ESTIMATE, values: ["0", "0.3", "6"], note: "Median of the 5 cheapest similar offers, 5 to 8 ex." }, offers: MK_SEARCHED },
  mkRare("Waystone (Tier 15)", "Rare waystone", null, "41m", { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (5)" } }),
  mkRare("Storm Spiral", "Sapphire Ring", ["12", "ex"], "50m", { it: RING, stats: RING_FILTERS, price: { ...MK_ESTIMATE, values: ["0", "0.6", "12"], note: "Median of the 5 cheapest similar offers, 10 to 15 ex." }, offers: MK_SEARCHED }),
  { rarity: "currency", name: "Perfect Exalted Orb", base: "Stack of 2", age: "1h", currency: "Perfect Exalted Orb" },
];

// The item as the window shows it today, without its name and its base, which its row holds: "Check on trade" goes
// beside "Show 6 stats".
const mkItemBlock = (entry, stats) => {
  const page = document.createElement("template");
  page.innerHTML = item({ ...entry.it, name: "", stats: entry.stats }, stats && Boolean(entry.stats));
  const trade = page.content.querySelector(".trade");
  page.content.querySelectorAll(".name-row, .base").forEach(node => node.remove());
  const row = page.content.querySelector(".stats-toggle");
  row.querySelector(".pill").dataset.mkStats = "";
  row.append(trade);
  return page.innerHTML;
};
const mkItemRow = (entry, { index, open, lang }) => {
  const currency = entry.currency && mkFind(entry.currency);
  const estimate = entry.rarity === "rare" || entry.estimated;
  const worth = currency ? mkPrice(currency.value, currency.orb, currency.turned)
    : !entry.worth ? `<span class="mk-price is-none">${MK_TEXT[lang].unsearched}</span>`
      : `<span class="mk-price">${estimate ? "<i>≈</i>" : ""}${entry.worth[0]}${mkOrb(entry.worth[1])}</span>`;
  // Open, an item has its price in its block, right under: never written twice.
  return `<div class="mk-item ${index % 2 ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-item="${index}"><span><b class="rarity-${entry.rarity}">${entry.name}</b><small>${entry.base}</small></span>`
    + `${open && !currency ? "<span></span>" : worth}<span class="mk-age">${entry.age}</span><span class="mk-chevron">${ICON.chevron(12)}</span></div>`;
};
const mkHistory = (state, lang) => MK_ITEMS.map((entry, index) => {
  const open = state.item === index;
  const row = mkItemRow(entry, { index, open, lang });
  if (!open) return row;
  const inside = entry.currency ? mkDetail(mkFind(entry.currency), { searched: state.searched, lang })
    : mkItemBlock(entry, state.stats) + price(entry.price || RARE_ESTIMATE_BEFORE) + offers(entry.offers || { state: "idle" });
  return `<div class="mk-opened">${row}${inside}<div class="mk-gap"></div></div>`;
}).join("");

const mkWin = state => {
  const lang = state.lang || "en";
  const tabs = MK_TEXT[lang].tabs.map((name, index) => `<span class="${index === state.tab ? "on" : ""}" data-mk-tab="${index}">${name}</span>`).join("");
  const market = state.tab === 1;
  const body = !market && state.before ? ovEmptyNote
    : `${market ? mkSearchField(state, lang) : ""}<div class="mk-body app-scroller">${market ? mkList(state, lang) : mkHistory(state, lang)}</div><span class="app-scroll-bar"></span>`;
  return `<div class="win mk-win ${state.low ? "is-low" : ""}">${rpTopBar({ fr: lang === "fr" }).replaceAll("Forbidden Rites", "Conquerors of Wraeclast")}`
    + `<div class="sb-tabs">${tabs}<i class="sb-mark"></i></div>${body}${foot(lang === "fr" ? "poe2scout il y a 12m · échange GGG il y a 2m" : undefined)}</div>`;
};

// The state of each live window: its tab, the category, the row or the item unfolded, one at a time, and the text typed.
const MK_START = { tab: 1, typed: "", category: "Favorites", row: null, item: 0 };
const MK_WINDOWS = {
  market: { ...MK_START },
  unfolded: { ...MK_START, category: "Essences", row: "Essences/Perfect Essence of Battle" },
  history: { ...MK_START, tab: 0 },
  fr: { ...MK_START, lang: "fr", category: "Runes" },
  low: { ...MK_START, low: true, category: "Currency" },
  before: { ...MK_START, tab: 0, before: true },
};
const mkSlot = key => `<div data-mk-slot="${key}"></div>`;
const mkRedraw = slot => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  slot.innerHTML = mkWin(state);
  sbPlaceMark(slot);
};
const mkRedrawAll = () => document.querySelectorAll("[data-mk-slot]").forEach(mkRedraw);
// Only the list is drawn again, so that the search keeps its caret; `selector`, what was clicked, stays where it was
// under the pointer when something above it folds.
const mkRefresh = (slot, selector) => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const body = slot.querySelector(".mk-body");
  const at = () => selector && body.querySelector(selector)?.getBoundingClientRect().top;
  const before = at();
  const scrolled = body.scrollTop;
  body.innerHTML = state.tab === 1 ? mkList(state, state.lang || "en") : mkHistory(state, state.lang || "en");
  body.scrollTop = scrolled;
  const after = at();
  if (before !== undefined && after !== undefined) body.scrollTop += after - before;
};
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-mk-slot]").forEach(sbPlaceMark)));

document.addEventListener("click", event => {
  const slot = event.target.closest("[data-mk-slot]");
  if (!slot) return;
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const hit = name => event.target.closest(`[data-mk-${name}]`);
  const tab = hit("tab");
  if (tab) {
    const { left, width } = slot.querySelector(".sb-mark").style;
    state.tab = Number(tab.dataset.mkTab);
    mkRedraw(slot);
    sbSlideMark(slot, { left, width });
  } else if (hit("star")) {
    const name = hit("star").dataset.mkStar;
    const at = MK_FAVORITES.indexOf(name);
    if (at < 0) MK_FAVORITES.push(name);
    else MK_FAVORITES.splice(at, 1);
    document.querySelectorAll("[data-mk-slot]").forEach(other => other.querySelector(".mk-body") && mkRefresh(other));
  } else if (hit("search")) {
    state.searched = true;
    mkRefresh(slot);
  } else if (hit("stats")) {
    state.stats = !state.stats;
    mkRefresh(slot);
  } else if (hit("more")) {
    state.shown = (state.shown || 10) + 10;
    mkRefresh(slot);
  } else if (hit("clear")) {
    Object.assign(state, { typed: "", row: null, shown: 10 });
    mkRedraw(slot);
    slot.querySelector("[data-mk-input]").focus();
  } else if (hit("category")) {
    const name = hit("category").dataset.mkCategory;
    Object.assign(state, { category: state.category === name ? null : name, row: null, shown: 10, searched: false });
    mkRefresh(slot, `[data-mk-category="${CSS.escape(name)}"]`);
  } else if (hit("row")) {
    const key = hit("row").dataset.mkRow;
    Object.assign(state, { row: state.row === key ? null : key, searched: false });
    mkRefresh(slot, `[data-mk-row="${CSS.escape(key)}"]`);
  } else if (hit("item")) {
    const index = Number(hit("item").dataset.mkItem);
    Object.assign(state, { item: state.item === index ? null : index, searched: false, stats: false });
    mkRefresh(slot, `[data-mk-item="${index}"]`);
  }
});
document.addEventListener("input", event => {
  const slot = event.target.closest("[data-mk-slot]");
  if (!slot || event.target.dataset.mkInput === undefined) return;
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  Object.assign(state, { typed: event.target.value, row: null, shown: 10, searched: false });
  slot.querySelector("[data-mk-clear]").hidden = !state.typed;
  mkRefresh(slot);
  slot.querySelector(".mk-body").scrollTop = 0;
});
// The sheet is drawn again at each choice of the header: the slots are filled again.
new MutationObserver(mkRedrawAll).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["The tabs Item History and Market (26b2): a first base", [
  ["Live · Market, at the opening. Search, open a category, unfold a currency, star it, search its offers", mkSlot("market")],
  ["Live · Market, a currency unfolded", mkSlot("unfolded")],
  ["Live · Item History, an item just copied. Unfold the others, a currency too", mkSlot("history")],
  ["Live · en français, les Runes ouvertes (les noms les plus longs)", mkSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420)", mkSlot("low")],
  ["Item History before the first item, as today", mkSlot("before")],
]]);
