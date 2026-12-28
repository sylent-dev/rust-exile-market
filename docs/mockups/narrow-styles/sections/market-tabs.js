// Section The tabs Item History and Market (26b2, v0.7.0; specs.md, Item History and Market): the main window at its
// first size, 420 × 720, live. The rows of the market and what they unfold are in js/market.js; the prices are real
// (js/market-data.js), the items copied and the offers made up. The order and the names of the categories wait for the
// owner, who reads them in the game.

// The items copied, the last one first: an item with its blocks, or a currency of the market (`currency`), at its price
// of the moment; the age is that of the copy. The application remembers 50 of them, ten shown at first, from one launch to
// the next (owner, 2026-12-28); 24 here. No sign "≈" before an estimate (owner): every price of a trade is one.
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
  { rarity: "magic", name: "Glimmering Sapphire Ring of the Lynx", base: "Magic ring", worth: ["6", "ex"], age: "35m", it: MAGIC, price: { ...MK_ESTIMATE, values: ["0", "0.3", "6"], note: "Median of the 5 cheapest similar offers, 5 to 8 ex." }, offers: MK_SEARCHED },
  mkRare("Waystone (Tier 15)", "Rare waystone", null, "41m", { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (5)" } }),
  mkRare("Storm Spiral", "Sapphire Ring", ["12", "ex"], "50m", { it: RING, stats: RING_FILTERS, price: { ...MK_ESTIMATE, values: ["0", "0.6", "12"], note: "Median of the 5 cheapest similar offers, 10 to 15 ex." }, offers: MK_SEARCHED }),
  { rarity: "currency", name: "Perfect Exalted Orb", base: "Stack of 2", age: "1h", currency: "Perfect Exalted Orb" },
  ...[["Grim Whorl", "Prismatic Ring", ["38", "ex"], "1h"], ["Doom Grip", "Stocky Mitts", null, "1h"], ["Essence of Horror", "Essence of Horror", null, "2h"],
    ["Kraken Shell", "Vaal Cuirass", ["1.8", "div"], "2h"], ["Orb of Annulment", "Orb of Annulment", null, "2h"], ["Onslaught Song", "Attuned Wand", null, "3h"],
    ["Beast Trail", "Laced Boots", ["9", "ex"], "3h"], ["Chaos Orb", "Chaos Orb", null, "3h"], ["Viper Coil", "Stellar Amulet", ["6.5", "div"], "1d"],
    ["Mirror of Kalandra", "Mirror of Kalandra", null, "1d"], ["Dusk Pelt", "Hexer's Robe", null, "1d"], ["Gale Bite", "Gemini Bow", ["55", "ex"], "1d"],
    ["Perfect Essence of Battle", "Perfect Essence of Battle", null, "2d"], ["Brood Ember", "Ruby", ["14", "ex"], "2d"]]
    .map(([name, base, worth, age]) => name === base ? { rarity: "currency", name, base: "Currency", age, currency: name }
      : mkRare(name, base, worth, age, { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (6)" } })),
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
  const worth = currency ? mkPrice(currency.value, currency.orb, currency.turned)
    : !entry.worth ? `<span class="mk-price is-none">${MK_TEXT[lang].unsearched}</span>`
      : mkPrice(...entry.worth);
  // Open, an item has its price in its block, right under: never written twice.
  return `<div class="mk-item ${index % 2 ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-item="${index}"><span><b class="rarity-${entry.rarity}">${entry.name}</b><small>${entry.base}</small></span>`
    + `${open && !currency ? "<span></span>" : worth}<span class="mk-age">${entry.age}</span><span class="mk-chevron">${ICON.chevron(12)}</span></div>`;
};
// Where the history is cleared, in three leads (`state.clear`): "end", under the last row; "settings"; "tabs", an icon at
// the end of the band of the tabs. The same after each: the invitation of the first launch, and a bubble to undo it.
const MK_TRASH = size => svg(size, '<path d="M2.5 4.3h11"/><path d="M6.2 4.3V2.6h3.6v1.7"/><path d="M4 4.3l.6 9h6.8l.6-9"/><path d="M6.7 6.9v3.9M9.3 6.9v3.9"/>');
const mkCleared = `<div class="app-notice mk-cleared"><span class="app-notice-text">${MK_ITEMS.length} items cleared.</span><span class="pill" data-mk-undo>Undo</span></div>`;
const mkHistory = (state, lang) => MK_ITEMS.slice(0, state.shown || 10).map((entry, index) => {
  const open = state.item === index;
  const row = mkItemRow(entry, { index, open, lang });
  if (!open) return row;
  const inside = entry.currency ? mkDetail(mkFind(entry.currency), { searched: state.searched, lang })
    : mkItemBlock(entry, state.stats) + price(entry.price || RARE_ESTIMATE_BEFORE) + offers(entry.offers || { state: "idle" });
  return `<div class="mk-opened">${row}${inside}<div class="mk-gap"></div></div>`;
}).join("") + ((state.shown || 10) < MK_ITEMS.length ? `<div class="more mk-more" data-mk-more>${ICON.downDouble(16)}</div>` : "")
  + (state.clear === "end" ? `<div class="mk-end"><span class="pill" data-mk-clear-all>Clear the history</span></div>` : "");

const mkWin = state => {
  const lang = state.lang || "en";
  const tabs = MK_TEXT[lang].tabs.map((name, index) => `<span class="${index === state.tab ? "on" : ""}" data-mk-tab="${index}">${name}</span>`).join("");
  const market = state.tab === 1;
  const trash = !market && state.clear === "tabs" && !state.cleared ? `<div class="mk-trash" data-mk-clear-all title="Clear the history">${MK_TRASH(15)}</div>` : "";
  const body = !market && state.cleared ? `${ovEmptyNote}${mkCleared}`
    : !market && state.before ? ovEmptyNote
    : `${market ? mkSearchField(state, lang) : ""}<div class="mk-body app-scroller">${market ? mkList(state, lang) : mkHistory(state, lang)}</div><span class="app-scroll-bar"></span>`;
  return `<div class="win mk-win ${state.low ? "is-low" : ""}">${rpTopBar({ fr: lang === "fr" }).replaceAll("Forbidden Rites", "Conquerors of Wraeclast")}`
    + `<div class="sb-tabs">${tabs}<i class="sb-mark"></i>${trash}</div>${body}${foot(lang === "fr" ? "poe2scout il y a 12m · échange GGG il y a 2m" : undefined)}</div>`;
};

// The state of each live window: its tab, the category, the row or the item unfolded, one at a time, and the text typed.
const MK_START = { tab: 1, typed: "", category: "Favorites", row: null, item: 0 };
const MK_WINDOWS = {
  market: { ...MK_START },
  unfolded: { ...MK_START, category: "Essences", row: "Essences/Perfect Essence of Battle" },
  history: { ...MK_START, tab: 0 },
  clearEnd: { ...MK_START, tab: 0, item: null, clear: "end" },
  clearTabs: { ...MK_START, tab: 0, item: null, clear: "tabs" },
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
    Object.assign(state, { tab: Number(tab.dataset.mkTab), shown: 10 });
    mkRedraw(slot);
    sbSlideMark(slot, { left, width });
  } else if (hit("clear-all") || hit("undo")) {
    Object.assign(state, { cleared: Boolean(hit("clear-all")), shown: 10 });
    mkRedraw(slot);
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

// Lead B, the settings: a group of its own in General, with what it holds.
const mkSettings = () => sbWin({}).replace('<div class="disclaimer">', `<div class="field"><span class="label">Item history</span>
  <div class="mk-setting"><span>${MK_ITEMS.length} of 50 items</span><span class="pill">Clear the history</span></div></div><div class="disclaimer">`);
const MK_SETTINGS = `<div data-mk-settings></div>`;
const mkFillSettings = () => document.querySelectorAll("[data-mk-settings]").forEach(slot => { slot.innerHTML = mkSettings(); sbPlaceMark(slot); });
new MutationObserver(mkFillSettings).observe(document.getElementById("sheet"), { childList: true });
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-mk-settings]").forEach(sbPlaceMark)));

SECTIONS.unshift(["The tabs Item History and Market (26b2): a first base", [
  ["To choose · Clear, lead A: under the last row (advised). Click it, then Undo", mkSlot("clearEnd")],
  ["To choose · Clear, lead B: in the settings, General", MK_SETTINGS],
  ["To choose · Clear, lead C: an icon at the end of the tabs. Click it, then Undo", mkSlot("clearTabs")],
  ["Live · Market, at the opening. Search, open a category, unfold a currency, star it, search its offers", mkSlot("market")],
  ["Live · Market, a currency unfolded", mkSlot("unfolded")],
  ["Live · Item History, an item just copied. Unfold the others, a currency too", mkSlot("history")],
  ["Live · en français, les Runes ouvertes (les noms les plus longs)", mkSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420)", mkSlot("low")],
  ["Item History before the first item, as today", mkSlot("before")],
]]);
