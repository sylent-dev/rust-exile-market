// Section The offers of a currency among the items (26c5, owner, 2026-12-30): the trade site refuses the searches of its
// currency exchange without an account, and answers those of the same currency among the items. The offers are in one orb,
// that in which the price reads best, from half the price, the cheapest being baits. The trade site gives the size of the
// stack offered, not the stock of the seller. The rows open nothing, as before (26b4).
// The gems are those measured; the Divine Orbs too for the first five, the next ones made up.
// The column of the size is « Stack », « Pile » (owner, 2026-12-30): « Stock » would read as all that the seller has.
// The Exalted Orb has no search: none was offered from half to twice its price, a tiny part of a Divine Orb (measured on
// 2026-12-30). Its block of the offers isn't drawn, having nothing to do.
const CO_DIVINE = {
  en: { rarity: "currency", name: "Divine Orb", cls: "Stackable Currency", statsLabel: "Stats (1)" },
  fr: { rarity: "currency", name: "Orbe divin", cls: "Objets monétaires", statsLabel: "Statistiques (1)" },
};
const coWhen = (ago, lang) => lang === "fr" ? `il y a ${ago.replace("d", "j")}` : `${ago} ago`;
const coOffers = (columns, prices, total, lang) => offers({
  count: lang === "fr" ? `${prices.length} sur ${total} en ligne` : `${prices.length} of ${total} online`,
  age: lang === "fr" ? "recherche à l'instant" : "searched just now", columns,
  rows: prices.map(([price, ago, stock]) => ({ v: price, k: "chaos", name: CURRENCY_NAMES.chaos[lang === "fr" ? 1 : 0], stock, when: coWhen(ago, lang) })),
}, lang);
const CO_GEMS = [["2", "9h"], ["2", "2d"], ["2", "9h"], ["2", "1d"], ["2", "9h"], ["2", "9h"], ["2", "9h"], ["3", "1d"], ["3", "1d"], ["3", "3d"]];
const CO_DIVINES = [["15", "2h", 10], ["18", "5h", 1], ["20", "12h", 1], ["20", "5h", 10], ["21", "5h", 1], ["21", "1h", 4], ["22", "3h", 20], ["22", "8h", 2], ["23", "1d", 1], ["24", "6h", 10]];
const CO_EXALTED = {
  en: { rarity: "currency", name: "Exalted Orb", cls: "Stackable Currency", statsLabel: "Stats (1)" },
  fr: { rarity: "currency", name: "Orbe exalté", cls: "Objets monétaires", statsLabel: "Statistiques (1)" },
};
const coWin = (currency, values, block, lang, bar = foot(lang === "fr" ? "poe2scout il y a 28m · GGG trade il y a 1s" : undefined)) => win(topBar(false, "Conquerors of Wraeclast"),
  item(currency[lang]).replace("Check on trade", lang === "fr" ? "Voir sur l'échange" : "Check on trade"), price({ values }, lang), block, bar);
const coGem = (block, lang) => coWin(CR_GEM, ["0.17", "2.4", "67.9"], block, lang);
const coDivine = (block, lang) => coWin(CO_DIVINE, ["1", "13.8", "394"], block, lang);
const coExalted = lang => coWin(CO_EXALTED, ["<0.01", "0.03", "1"], "", lang, LW_FOOT[lang]());

SECTIONS.unshift(["The offers of a currency, found among the items (26c5)", [
  ["1 · A currency with stacks · in the orb its price reads best in, the size of the stack", coDivine(coOffers(["Per unit", "Stack", "Listed"], CO_DIVINES, 86, "en"), "en")],
  ["1 · A currency with stacks · en français", coDivine(coOffers(["Par unité", "Pile", "Publiée"], CO_DIVINES, 86, "fr"), "fr")],
  ["2 · A currency without stacks · its price and its age, no column more", coGem(coOffers(["Price", "Listed"], CO_GEMS, 267, "en"), "en")],
  ["2 · A currency without stacks · en français", coGem(coOffers(["Prix", "Publiée"], CO_GEMS, 267, "fr"), "fr")],
  ["3 · The Exalted Orb · its price alone, without offers", coExalted("en")],
  ["3 · The Exalted Orb · en français", coExalted("fr")],
]]);
