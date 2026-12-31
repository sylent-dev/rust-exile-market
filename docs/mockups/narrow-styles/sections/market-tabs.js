// Section The tabs Item History and Market (26b2, v0.7.0; specs.md, Item History and Market): the main window at its
// first size, 420 × 720, live. The rows of the market and what they unfold are in js/market.js; the prices are real
// (js/market-data.js), the items copied and the offers made up. The order and the names of the categories wait for the
// owner, who reads them in the game.

// The items copied, the last one first: an item with its blocks, or a currency of the market (`currency`). A line tells what
// it was worth when it was copied, `back` days ago, a currency as a rare: the last known price is in the Market tab (owner,
// 2026-12-29). The age is that of the copy. The application remembers 50 of them, all in the list, from one launch to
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
  { rarity: "currency", name: "Greater Exalted Orb", size: 7, age: "22m", currency: "Greater Exalted Orb" },
  { rarity: "magic", name: "Glimmering Sapphire Ring of the Lynx", base: "Rings", worth: ["6", "ex"], age: "35m", it: MAGIC, price: { ...MK_ESTIMATE, values: ["0", "0.3", "6"], note: "Median of the 5 cheapest similar offers, 5 to 8 ex." }, offers: MK_SEARCHED },
  mkRare("Waystone (Tier 15)", "Waystones", null, "41m", { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (5)" } }),
  mkRare("Storm Spiral", "Sapphire Ring", ["12", "ex"], "50m", { it: RING, stats: RING_FILTERS, price: { ...MK_ESTIMATE, values: ["0", "0.6", "12"], note: "Median of the 5 cheapest similar offers, 10 to 15 ex." }, offers: MK_SEARCHED }),
  { rarity: "currency", name: "Mirror of Kalandra", base: "Currency", age: "1d", back: 1, currency: "Mirror of Kalandra" },
  ...[["Grim Whorl", "Prismatic Ring", ["38", "ex"], "1d"], ["Doom Grip", "Stocky Mitts", null, "1d"], ["Essence of Horror", "Essence of Horror", null, "1d"],
    ["Kraken Shell", "Vaal Cuirass", ["1.8", "div"], "1d"], ["Orb of Annulment", "Orb of Annulment", null, "1d"], ["Onslaught Song", "Attuned Wand", null, "1d"],
    ["Beast Trail", "Laced Boots", ["9", "ex"], "1d"], ["Chaos Orb", "Chaos Orb", null, "1d"], ["Viper Coil", "Stellar Amulet", ["6.5", "div"], "1d"],
    ["Perfect Exalted Orb", "Perfect Exalted Orb", null, "1d"], ["Dusk Pelt", "Hexer's Robe", null, "1d"], ["Gale Bite", "Gemini Bow", ["55", "ex"], "1d"],
    ["Perfect Essence of Battle", "Perfect Essence of Battle", null, "2d"], ["Brood Ember", "Ruby", ["14", "ex"], "2d"]]
    .map(([name, base, worth, age]) => name === base ? { rarity: "currency", name, base: "Currency", age, back: parseInt(age), currency: name }
      : mkRare(name, base, worth, age, { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (6)" } })),
];

// The item as the window shows it today, without its name and its base, which its row holds: "Check on trade" goes
// beside "Show 6 stats". `entry.buttons`, those of the filters (22ae): before it, or under it when the row has no room (26d4).
const mkItemBlock = (entry, stats) => {
  const page = document.createElement("template");
  page.innerHTML = item({ ...entry.it, name: "", stats: entry.stats }, stats && Boolean(entry.stats));
  const trade = page.content.querySelector(".trade");
  page.content.querySelectorAll(".name-row, .base").forEach(node => node.remove());
  const row = page.content.querySelector(".stats-toggle");
  row.querySelector(".pill").dataset.mkStats = "";
  row.append(trade);
  if (stats && entry.buttons) {
    const buttons = `<div class="mk-buttons">${entry.buttons.map(label => `<span class="pill">${label}</span>`).join("")}</div>`;
    entry.areButtonsUnder ? row.insertAdjacentHTML("afterend", buttons) : trade.insertAdjacentHTML("beforebegin", buttons);
  }
  return page.innerHTML;
};
// The currency of a line, as it was at the copy.
const mkCopied = entry => mkFind(entry.back ? `${entry.currency}@${entry.back}` : entry.currency);
// `entry.none`, why it has no price, in the words of MK_TEXT; `entry.right`, what else takes the place of the price (26d4).
const mkItemRow = (entry, { index, even, open, lang }) => {
  const currency = entry.currency && mkCopied(entry);
  const stack = entry.size && mkStack(currency, entry.size, lang);
  const worth = stack ? mkPrice(stack.value, stack.orb) : currency ? mkPrice(currency.value, currency.orb, currency.turned)
    : entry.right !== undefined ? entry.right
    : !entry.worth ? `<span class="mk-price is-none">${MK_TEXT[lang][entry.none || "unsearched"]}</span>`
      : mkPrice(...entry.worth);
  // Open, an item has its price in its block, right under: never written twice. No chevron: the row ends with its age, and
  // the pointer over it tells that it opens (owner, 2026-12-28).
  return `<div class="mk-item ${mkThin(currency)} ${even ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-item="${index}"${open ? "" : mkWhy(currency, lang)}><span><b class="rarity-${entry.rarity}">${entry.name}</b><small>${stack ? stack.under : entry.base}</small></span>`
    + `${open && !currency ? "<span></span>" : worth}<span class="mk-age">${entry.age}</span></div>`;
};
// Clear history (owner, 2026-12-28): in a band over the list, always in view, where the market has its search; gray, red
// under the pointer, without a tooltip. No question asked: the invitation of the first launch comes back, with a bubble
// to undo it. Set aside: under the last row and in the settings, where the player would have to look for it; an icon or
// a word at the end of the tabs, which reads as a tab or as clearing both; the status bar; a button to hold until it fills.
const mkCleared = count => `<div class="app-notice mk-cleared"><span class="app-notice-text">${count} items cleared.</span><span class="pill" data-mk-undo>Undo</span></div>`;
// `state.items`, the items of a window that has its own (26d4); `entry.message`, what isn't an item, in place of its row.
const mkItemsOf = (state, lang) => state.items ? state.items(lang) : MK_ITEMS;
const mkHistory = (state, lang) => mkItemsOf(state, lang).map((entry, index, items) => {
  if (entry.message) return entry.message;
  const open = state.item === index;
  // The backgrounds always alternate (owner, 2026-12-28), from the first row, lighter than the band over it; opening an
  // item moves none of them.
  const row = mkItemRow(entry, { index, open, lang, even: (index - (items[0].message ? 1 : 0)) % 2 === 0 });
  if (!open) return row;
  const copied = entry.currency && mkCopied(entry);
  const inside = copied ? mkDetail(entry.size ? { ...copied, others: mkStack(copied, entry.size, lang).others } : copied, { searched: state.searched, lang, still: state.still })
    : entry.inside || mkItemBlock(entry, state.stats) + (entry.price ? price(entry.price, lang) : ecPrice(lang)) + offers(entry.offers || { state: "idle" }, lang);
  return `<div class="mk-opened">${row}${inside}<div class="mk-gap"></div></div>`;
}).join("");

const mkWin = state => {
  if (state.over) return moWin(state);
  const lang = state.lang || "en";
  const tabs = MK_TEXT[lang].tabs.map((name, index) => `<span class="${index === state.tab ? "on" : ""}" data-mk-tab="${index}">${name}</span>`).join("");
  const market = state.tab === 1;
  const count = mkItemsOf(state, lang).filter(entry => !entry.message).length;
  const band = `<div class="mk-count"><span>${MK_TEXT[lang].count(count)}</span><span class="mk-wipe" data-mk-clear-all>${MK_TEXT[lang].wipe}</span></div>`;
  const status = foot(lang === "fr" ? "poe2scout il y a 12m · échange GGG il y a 2m" : undefined);
  // `state.warnings`, the sentences of the band under the title bar; `state.invitation`, the empty window that goes with them
  // (26d7c).
  const invitation = state.invitation || ovEmptyNote;
  const body = !market && state.cleared ? `${invitation}${mkCleared(count)}`
    : !market && state.before ? invitation
    : `${market ? mkSearchField(state, lang) : band}<div class="mk-body app-scroller">${market ? mkList(state, lang) : mkHistory(state, lang)}</div><span class="app-scroll-bar"></span>`;
  return `<div class="win mk-win ${state.low ? "is-low" : ""}">${rpTopBar({ fr: lang === "fr" }).replaceAll("Forbidden Rites", "Conquerors of Wraeclast")}`
    + `${state.warnings ? banner(...state.warnings) : ""}<div class="sb-tabs">${tabs}<i class="sb-mark"></i></div>${body}`
    + `${status}</div>`;
};

// The state of each live window: its tab, the category, the row or the item unfolded, one at a time, and the text typed.
const MK_START = { tab: 1, typed: "", category: "Popular", row: null, item: 0 };
const MK_WINDOWS = {
  market: { ...MK_START },
  thin: { ...MK_START, category: "Essences", row: "Essences/Lesser Essence of Seeking", scrolled: 2180 },
  unfolded: { ...MK_START, category: "Essences", row: "Essences/Perfect Essence of Battle" },
  currency: { ...MK_START, tab: 0, item: 1 },
  yesterday: { ...MK_START, tab: 0, item: 9, scrolled: 230 },
  history: { ...MK_START, tab: 0 },
  folded: { ...MK_START, tab: 0, item: null },
  fr: { ...MK_START, lang: "fr", category: "Runes" },
  low: { ...MK_START, low: true, category: "Currency" },
  before: { ...MK_START, tab: 0, before: true },
};
const mkSlot = key => `<div data-mk-slot="${key}"></div>`;
const mkRedraw = slot => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  slot.lift = null;
  slot.innerHTML = mkWin(state);
  mkRaise(slot.querySelector(".mk-body"));
  sbPlaceMark(slot);
  // Opened further down: its line at the bottom of those over it.
  if (state.scrolled) slot.querySelector(".mk-body")?.scrollTo(0, state.scrolled);
  if (state.over) moAfter(slot);
};
const mkRedrawAll = () => document.querySelectorAll("[data-mk-slot]").forEach(mkRedraw);
// Only the list is drawn again, so that the search keeps its caret; `selector`, what was clicked, stays where it was
// under the pointer when something above it folds.
const mkRefresh = (slot, selector) => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  mkLiftEnd(slot);
  const body = slot.querySelector(".mk-body");
  const at = () => selector && body.querySelector(selector)?.getBoundingClientRect().top;
  const before = at();
  const scrolled = body.scrollTop;
  body.innerHTML = state.tab === 1 ? mkList(state, state.lang || "en") : mkHistory(state, state.lang || "en");
  mkRoom(body);
  body.scrollTop = scrolled;
  const after = at();
  if (state.over) moAfter(slot);
  else if (before !== undefined && after !== undefined) body.scrollTop += after - before;
};
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-mk-slot]").forEach(sbPlaceMark)));

document.addEventListener("click", event => {
  const slot = event.target.closest("[data-mk-slot]");
  if (!slot) return;
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const hit = name => event.target.closest(`[data-mk-${name}]`);
  // The bars rise when their currency opens, not at what is clicked next.
  state.still = !(hit("row") || hit("item"));
  const tab = hit("tab");
  if (tab) {
    const { left, width } = slot.querySelector(".sb-mark").style;
    state.tab = Number(tab.dataset.mkTab);
    mkRedraw(slot);
    sbSlideMark(slot, { left, width });
  } else if (hit("clear-all") || hit("undo")) {
    state.cleared = Boolean(hit("clear-all"));
    mkRedraw(slot);
  } else if (hit("search")) {
    state.searched = true;
    mkRefresh(slot);
  } else if (hit("stats")) {
    state.stats = !state.stats;
    mkRefresh(slot);
  } else if (hit("clear")) {
    Object.assign(state, { typed: "", row: null, lit: null });
    mkRedraw(slot);
    slot.querySelector("[data-mk-input]").focus();
  } else if (hit("category")) {
    mkLift(slot, hit("category").dataset.mkCategory);
    mkLiftPlay(slot);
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
// The tooltip of a row (owner, 2026-12-29): why its price is gray, unless it is open, where the volume in yellow says it, and
// its whole name when the window cuts it, as in the list of the leagues; nothing otherwise. Under the row, or over it at the
// bottom of the window, where the pointer stopped for half a second.
let mkTipWait;
const mkTipClose = () => {
  clearTimeout(mkTipWait);
  document.querySelectorAll(".mk-tip").forEach(tip => tip.remove());
};
const mkTip = (row, x) => {
  const name = row.querySelector(".mk-name, b");
  const lines = [name.scrollWidth > name.clientWidth && name.textContent, row.dataset.mkWhy].filter(Boolean);
  const win = row.closest(".mk-win, .mk-over");
  if (!lines.length || !win) return;
  win.insertAdjacentHTML("beforeend", `<div class="app-tip mk-tip">${lines.map(line => `<span>${line}</span>`).join("")}</div>`);
  const tip = win.lastElementChild;
  const [frame, line, foot] = [win, row, win.querySelector(".mk-body")].map(node => node.getBoundingClientRect());
  // The scene of the window over the game is at half scale.
  const scale = frame.width / win.offsetWidth;
  const [top, bottom, end] = [line.top, line.bottom, foot.bottom].map(edge => (edge - frame.top) / scale);
  tip.style.left = `${Math.max(8, Math.min((x - frame.left) / scale - 12, win.offsetWidth - tip.offsetWidth - 8))}px`;
  tip.style.top = `${bottom + 4 + tip.offsetHeight > end ? top - tip.offsetHeight - 4 : bottom + 4}px`;
};
let mkTipRow;
document.addEventListener("pointermove", event => {
  const row = event.target.closest?.(":is([data-mk-row], [data-mk-item])");
  if (row === mkTipRow && (!row || document.querySelector(".mk-tip"))) return;
  mkTipClose();
  mkTipRow = row;
  if (row) mkTipWait = setTimeout(() => row.isConnected && mkTip(row, event.clientX), 500);
});
for (const kind of ["pointerdown", "wheel"]) document.addEventListener(kind, mkTipClose, { passive: true });

document.addEventListener("input", event => {
  const slot = event.target.closest("[data-mk-slot]");
  if (!slot || event.target.dataset.mkInput === undefined) return;
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  Object.assign(state, { typed: event.target.value, row: null, searched: false, lit: event.target.value.trim() ? 0 : null });
  slot.querySelector("[data-mk-clear]").hidden = !state.typed;
  mkRefresh(slot);
  slot.querySelector(".mk-body").scrollTop = 0;
});
// The sheet is drawn again at each choice of the header: the slots are filled again.
new MutationObserver(mkRedrawAll).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["The tabs Item History and Market (26b2)", [
  ["Live · Item History, a currency unfolded", mkSlot("currency")],
  ["Live · Item History, a currency copied yesterday: its price and its days of then", mkSlot("yesterday")],
  ["Live · Item History, an item just copied. Unfold the others, a currency too", mkSlot("history")],
  ["Live · Item History, everything folded", mkSlot("folded")],
  ["Live · Market, at the opening. Search, open a category, unfold a currency, search its offers", mkSlot("market")],
  ["Live · Market, a currency unfolded", mkSlot("unfolded")],
  ["Live · Market, prices of low reliability: gray on the row, why in its tooltip, their volume in yellow once unfolded", mkSlot("thin")],
  ["Live · en français, les Runes ouvertes (les noms les plus longs)", mkSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420)", mkSlot("low")],
  ["Item History before the first item, as today", mkSlot("before")],
]]);
