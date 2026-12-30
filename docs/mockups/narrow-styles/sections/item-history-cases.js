// Section The special rows of Item History (26d4; owner, 2026-12-30): what the live list of 26b2 didn't draw. Set aside: an
// item that can't be read as a row among the others, which a change of the game would fill the list with; the hint of a first
// search over an estimate of another day, which hides its age; for an unidentified unique, the range of its prices, which says
// nothing, or the names it can have, cut and one click away; a dash for an item without a price, which doesn't say why.
// Real prices of Conquerors of Wraeclast, 2026-12-28. Of its 421 bases, 364 have a single unique: an unidentified one then has
// its price, as today. The others hide anything: a Heavy Belt is worth 1 ex or 290 div.
// Copied less than a minute ago, an item is "<1m" old, in every language: "just now" is wider than the column of the ages.
const HC_TEXT = {
  en: { unread: "This item couldn't be read.", again: "Copy it again, or copy another item.", possible: count => `${count} possible`,
    searched: age => `Searched ${age} ago. Search again to see its offers.`, identify: "Identify the item to search its offers." },
  fr: { unread: "Cet objet n'a pas pu être lu.", again: "Copiez-le de nouveau, ou copiez un autre objet.", possible: count => `${count} possibles`,
    searched: age => `Cherché il y a ${age}. Relancez pour voir ses offres.`, identify: "Identifiez l'objet pour chercher ses offres." },
};
const hcNone = words => `<span class="mk-price is-none">${words}</span>`;

// The sentences of today, over the list until the next copy: neither kept nor counted.
const hcUnread = lang => {
  const t = HC_TEXT[lang];
  return { message: `<div class="hc-unread"><p>${t.unread}</p><p>${t.again}</p></div>` };
};

// How many uniques an unidentified one can be.
const hcOneOf = (name, count, age, lang, more) =>
  ({ rarity: "unique", name, age, ...more, base: MK_TEXT[lang].unidentified, right: hcNone(HC_TEXT[lang].possible(count)) });
const hcBelt = lang => hcOneOf(lang === "fr" ? "Ceinture lourde" : "Heavy Belt", 3, "<1m", lang, {
  it: { rarity: "unique", tags: ["Unidentified", "ilvl 80"], req: "Requires Level 50", statsLabel: "Stats (1)" },
  price: { candidates: [["Headhunter", "290", "div"], ["Waistgate", "1", "ex"], ["Zerphi's Genesis", "1", "ex"]] },
  offers: { lines: [HC_TEXT[lang].identify] },
});
const hcAmulet = lang => hcOneOf(lang === "fr" ? "Amulette stellaire" : "Stellar Amulet", 6, "3m", lang, {
  it: { rarity: "unique", tags: ["Unidentified", "ilvl 74"], req: "Requires Level 60", statsLabel: "Stats (1)" },
  price: { candidates: [["Astramentis", "1.8", "div"], ["Hinekora's Will", "55", "ex"], ["Strugglescream", "15", "ex"], ["Fellflight", "5", "ex"], ["Hinekora's Sight", "4", "ex"], ["Fixation of Yix", "1", "ex"]] },
  offers: { lines: [HC_TEXT[lang].identify] },
});

// Why an item has no price. "Not searched" is that of 26b2, and "No price yet" that of a currency of the market.
const hcWhy = (none, lang) => ({ right: hcNone(MK_TEXT[lang][none]) });
const hcRows = lang => {
  const fr = lang === "fr";
  const plain = { rarity: "rare", tags: ["ilvl 69"], statsLabel: "Stats (1)" };
  return [
    hcBelt(lang), hcAmulet(lang),
    ...fr ? [] : [{ rarity: "unique", name: "Grand Regalia", base: MK_TEXT.en.unidentified, worth: ["4.1", "div"], age: "4m",
      it: { ...plain, rarity: "unique", tags: ["Unidentified", "ilvl 79"] }, price: { values: ["4.1", "55.5", "1.5K"], offers: "31 offers", trend: "+6% over the last 7 days" } }],
    mkRare(fr ? "Baguette volatile" : "Volatile Wand", MK_TEXT[lang].unidentified, null, "6m", { it: { ...plain, tags: ["Unidentified", "ilvl 69"] } }),
    mkRare("Rage Barb", fr ? "Arc des Gémeaux" : "Gemini Bow", null, "7m", { it: BOW_RARE, stats: BOW_FILTERS, offers: { state: "loading" }, none: "searching" }),
    { rarity: "magic", name: fr ? "Anneau de saphir scintillant du lynx" : "Glimmering Sapphire Ring of the Lynx", base: fr ? "Bagues" : "Rings", age: "9m", it: MAGIC, ...hcWhy("unestimated", lang),
      offers: { lines: [fr ? "Aucune offre avec ces filtres." : "No offer with these filters."] } },
    { rarity: "unique", name: fr ? "Le Derviche dansant" : "The Dancing Dervish", base: fr ? "Cimeterre" : "Scimitar", age: "12m", ...hcWhy("none", lang),
      it: { rarity: "unique", tags: ["ilvl 71"], req: "Requires Level 52", statsLabel: "Stats (6)" }, price: { lines: ["No price found for this item in Conquerors of Wraeclast."] } },
    { rarity: "currency", name: "Sanguar Resin", base: fr ? "Expédition" : "Expedition", age: "15m", ...hcWhy("none", lang),
      it: { rarity: "currency", tags: ["Stack 3/10"], statsLabel: "Stats (1)" }, price: { lines: ["No price found for this item in Conquerors of Wraeclast."] } },
    // Its level, which its block loses with its title.
    { rarity: "gem", name: fr ? "Mur de flammes" : "Flame Wall", base: fr ? "Gemmes de compétence · Niveau 19" : "Skill Gems · Level 19", age: "16m", it: { rarity: "gem", tags: ["Q 20%"], req: "Requires Level 78 · 171 Int", statsLabel: "Stats (6)" } },
    mkRare(fr ? "Pierre de téléportation (palier 15)" : "Waystone (Tier 15)", fr ? "Pierres de téléportation" : "Waystones", null, "18m", { it: { rarity: "rare", tags: ["ilvl 80"], statsLabel: "Stats (5)" } }),
    ...fr ? [mkRare("Storm Spiral", "Anneau de saphir", ["12", "ex"], "50m"), mkRare("Grim Whorl", "Anneau prismatique", ["38", "ex"], "1j")]
      .map(entry => ({ ...entry, it: { ...plain, tags: ["ilvl 77"] } })) : MK_ITEMS.slice(8),
  ];
};

// The stats unfolded (26d4b): Reset and Uncheck all come before Check on trade; where the four pills are wider than the window, as
// in French, they take the row under it, both together, so that a click on a filter, which shows Reset, never moves the stats. The
// number of active filters is written only where it has room, as today.
const hcFilters = lang => {
  const [first, ...others] = MK_ITEMS;
  const french = mkRare("Hymne du crâne", "Focus sacré", null, "<1m", { it: { ...FOCUS_KURGAL_FR, statsLabel: "Statistiques (6)", tags: ["niv. 79"], filters: "6 filtres", tradeLabel: "Voir sur l'échange" }, stats: kurgalFrAfter,
    buttons: ["Rétablir", "Tout décocher"], areButtonsUnder: true });
  return lang === "fr" ? [french, ...hcRows(lang)] : [{ ...first, age: "<1m", it: { ...first.it, filters: "" }, buttons: ["Reset", "Uncheck all"] }, ...others];
};

// An item copied and searched yesterday, the application launched again since.
const hcYesterday = lang => {
  const [first, ...others] = MK_ITEMS;
  return [{ ...first, age: "1d", offers: { state: "idle", hint: HC_TEXT[lang].searched("1d") } }, ...others.slice(8), ...others.slice(8, 14)];
};

Object.assign(MK_WINDOWS, {
  hcUnread: { ...MK_START, tab: 0, item: null, items: lang => [hcUnread(lang), ...MK_ITEMS] },
  hcYesterday: { ...MK_START, tab: 0, items: hcYesterday },
  hcRows: { ...MK_START, tab: 0, item: null, items: hcRows },
  hcOpen: { ...MK_START, tab: 0, items: hcRows },
  hcFrench: { ...MK_START, tab: 0, item: null, lang: "fr", items: lang => [hcUnread(lang), ...hcRows(lang)] },
  hcFilters: { ...MK_START, tab: 0, stats: true, items: hcFilters },
  hcFiltersFrench: { ...MK_START, tab: 0, stats: true, lang: "fr", items: hcFilters },
  hcLow: { ...MK_START, tab: 0, item: null, low: true, items: hcRows },
});
SECTIONS.splice(1, 0, ["The special rows of Item History (26d4)", [
  ["Live · to look at · the stats unfolded: the buttons of the filters before Check on trade", mkSlot("hcFilters")],
  ["Live · to look at · the same in French, without room for the four: under it", mkSlot("hcFiltersFrench")],
  ["Live · an item that can't be read, just copied", mkSlot("hcUnread")],
  ["Live · searched yesterday, the application launched again", mkSlot("hcYesterday")],
  ["Live · the rows: unidentified items, then items without a price; to look at, the level of a skill gem", mkSlot("hcRows")],
  ["Live · an unidentified unique open, as its blocks show it today", mkSlot("hcOpen")],
  ["Live · en français", mkSlot("hcFrench")],
  ["Live · the lowest and narrowest window (360 × 420)", mkSlot("hcLow")],
]]);
