// Section Open affixes searched (22ae, a player, 2026-12-19): the offers that still have a prefix or a suffix to fill,
// for a player who crafts. The groups Prefixes and Suffixes count these places already ("2 of 3 · 1 open"); the trade
// site searches them, and counts them as the application does (measured on 2026-12-25, docs/trade-site-usage.md).
// Unchecked at first, on an item that can still be crafted only (neither corrupted, sanctified nor mirrored).
// To decide, each with its tabs at the top of the page:
//   Where the filter goes:
//   1. a box in the title of the group, before the words "1 open";
//   2. the words "1 open" as a tag that lights, like the states of the item (Corrupted…);
//   3. a row of its own, the last of its group, where the open place is, with the range field of every filter; the
//      title as today;
//   4. the same row, the title then without "1 open", which the row says.
//   In doubt, while a line of the item has no affix known ("up to 1 open"):
//   5. the filter all the same, its words saying "up to", from 1;
//   6. no filter, the words of today.
//   A group without a modifier, which the application doesn't draw today:
//   7. drawn with its open places alone: "0 of 1 · 1 open";
//   8. not drawn, as today: these open places show nowhere, and can't be searched.
// Claude Code's advice: 4, 5 and 7. A box in a title (1) reads as the one that checks its whole group, set aside in
// 22z; a title has no room for a range field (1 and 2), so "2 open" can't be widened to one; the row costs a line per
// group with an open place.

const OA_TEXT = {
  en: {
    fill: (filled, max) => `${filled} of ${max}`,
    open: (n, doubt) => `${doubt ? "up to " : ""}${n} open`,
    row: { Prefixes: "Open prefixes: ", Suffixes: "Open suffixes: " },
    value: (n, doubt) => `${doubt ? "up to " : ""}${n}`,
    word: { Prefixes: ["prefix", "prefixes"], Suffixes: ["suffix", "suffixes"] },
    tips: (from, [one, many]) => [`${from} open ${from === 1 ? one : many} or more`, `With an open ${one} or not`],
  },
  fr: {
    fill: (filled, max) => `${filled} sur ${max}`,
    open: (n, doubt) => `${doubt ? "jusqu'à " : ""}${n} libre${n > 1 ? "s" : ""}`,
    row: { Préfixes: "Préfixes libres : ", Suffixes: "Suffixes libres : " },
    value: (n, doubt) => `${doubt ? "jusqu'à " : ""}${n}`,
    word: { Préfixes: ["préfixe", "préfixes"], Suffixes: ["suffixe", "suffixes"] },
    tips: (from, [one, many]) => [`${from} ${from === 1 ? one : many} libre${from === 1 ? "" : "s"} ou plus`, `Avec un ${one} libre ou non`],
  },
};

// `rows` with the filter of the open places of each group that has `oa` (`filled` of `max`, `open` places, `doubt`: at
// most), where the lead `place` puts it; the choices of the tabs otherwise.
const oaRows = (rows, { place = chosen.oaPlace, lang = "en" } = {}) => {
  const t = OA_TEXT[lang];
  const shown = [];
  // The row of the group under way, drawn after its last modifier.
  let last = null;
  const close = () => {
    if (last) shown.push(last);
    last = null;
  };
  for (const row of rows) {
    if (row.group || row.note) close();
    if (!row.oa) {
      shown.push(row);
      continue;
    }
    const { filled, max, open, doubt = false } = row.oa;
    if (filled === 0 && chosen.oaEmpty === "8") continue;
    const count = t.fill(filled, max);
    const words = t.open(open, doubt);
    // In doubt, from one place: the application can't tell more.
    const from = doubt ? 1 : open;
    const title = fill => shown.push({ group: row.group, fill: `<span class="oa-open">${fill}</span>`, min: row.min });
    if (doubt && chosen.oaDoubt === "6") {
      title(`${count} · ${words}`);
    } else if (place === "1" || place === "2") {
      const label = place === "1" ? `<span class="check">${ICON.check(11)}</span>${words}` : words;
      title(`${count} · ${stateTag({ label, state: `open${place === "1" ? " oa-boxed" : ""}`, on: false, tips: t.tips(from, t.word[row.group]) })}`);
    } else {
      title(place === "3" ? `${count} · ${words}` : count);
      // It compares nothing: any item of the base may have an open place (`app-ca-reached`).
      last = { mod: `${t.row[row.group]}${t.value(open, doubt)}`, check: false, min: from, cls: "oa-row app-ca-reached" };
    }
  }
  close();
  return shown;
};

// A rare amulet with an open prefix and an open suffix, as the application starts it: its totals checked.
const oaAmuletRows = [
  { group: "Item", min: true },
  { mod: "Base: Solar Amulet", check: true }, rbCheckRow(true, { rarity: "rare" }),
  { mod: "Item level: 81", check: false, min: 81 },
  { mod: "Mana quality: 40%", check: false, min: 40 },
  { group: "Pseudo" },
  { mod: "+25% total Elemental Resistance", check: true, min: 23 },
  { mod: "+159 total maximum Mana", check: true, min: 143 },
  { mod: "+35 total to Intelligence", check: true, min: 32 },
  { group: "Implicit" },
  { mod: "+12 to Spirit", check: false, min: 11, range: "10–15", share: .4 },
  { group: "Prefixes", oa: { filled: 2, max: 3, open: 1 } },
  { mod: "+89 to maximum Mana", check: false, min: 80, tier: 3, range: "80–89", over: { share: .7 } },
  { mod: "+35 to Intelligence", check: false, min: 32, tier: 3, range: "33–36", over: { share: .6 } },
  { group: "Suffixes", oa: { filled: 2, max: 3, open: 1 } },
  { mod: "+25% to Lightning Resistance", check: false, min: 23, tier: 5, range: "21–25", over: { share: .5 } },
  { mod: "18% increased Mana Regeneration Rate", check: false, min: 16, tier: 6, range: "15–19", over: { share: .4 } },
];
const OA_AMULET = { ...AMULET_MANA, statsLabel: "Stats (5)" };
// A magic ring with a suffix alone, its prefix still to add: the group Prefixes, without a modifier.
const OA_MAGIC = { ...MAGIC_RING, name: "Prismatic Ring of the Seal", statsLabel: "Stats (2)" };
const oaMagicRows = [
  { group: "Item", min: true },
  { mod: "Base: Prismatic Ring", check: true }, rbCheckRow(true, { rarity: "magic" }),
  { mod: "Item level: 80", check: false, min: 80 },
  { group: "Pseudo" },
  { mod: "+30% total Elemental Resistance", check: false, min: 27, cls: "app-ca-reached" },
  { group: "Implicit" },
  { mod: "+8% to all Elemental Resistances", check: false, min: 7, range: "7–10", share: .33 },
  { group: "Prefixes", oa: { filled: 0, max: 1, open: 1 } },
  { group: "Suffixes", fill: "1 of 1" },
  { mod: "+6% to Cold Resistance", check: true, min: 5, tier: 8, range: "6–10", over: { share: .03 } },
];
// The tiara of 22d, from the in-game trade: two lines without affix known take one prefix at least.
const oaDoubt = (rows, group) => rows.map(row => row.group === group ? { group, oa: { filled: 1, max: 3, open: 1, doubt: true } } : row);
const oaTiaraRows = oaDoubt(tcTiaraRows, "Prefixes");
const oaTiaraRowsFr = oaDoubt(ruled(tlTiaraStatsFr(...TL_CHOSEN_FR.slice(0, 2)), true), "Préfixes");

const OA_SLOTS = {
  ...Object.fromEntries(["1", "2", "3", "4"].map(place => [`lead${place}`, () => caWin({ it: OA_AMULET, rows: oaRows(oaAmuletRows, { place }) })])),
  magic: () => caWin({ it: OA_MAGIC, rows: oaRows(oaMagicRows) }),
  tiara: () => caWin({ it: TL_TIARA, rows: oaRows(oaTiaraRows) }),
  tiaraFr: () => caWin({ it: TL_TIARA_FR, rows: oaRows(oaTiaraRowsFr, { lang: "fr" }), lang: "fr" }),
};
const oaSlot = key => `<div data-oa-slot="${key}"></div>`;
// What the live windows of 22z write in a label, of no use here.
const oaLabel = text => `${text}<span class="app-ca-clicks" hidden></span><span class="app-ca-twice" hidden></span>`;
// The sheet is drawn again at each tab of the page: the slots are filled again from the choices.
new MutationObserver(() => document.querySelectorAll("[data-oa-slot]").forEach(slot => {
  slot.innerHTML = OA_SLOTS[slot.dataset.oaSlot]();
  caInit(slot.querySelector(".app-ca-win"));
})).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Open affixes searched (22ae): 1 to 8, to choose", [
  [oaLabel("1 · A box in the title of the group, before « 1 open »"), oaSlot("lead1")],
  [oaLabel("2 · The words « 1 open » as a tag that lights, like the states of the item"), oaSlot("lead2")],
  [oaLabel("3 · A row of its own, the last of its group, with its range field; the title as today"), oaSlot("lead3")],
  [oaLabel("4 · The same row, the title without « 1 open » (my advice)"), oaSlot("lead4")],
  [oaLabel("Follows the tabs · a magic ring with a suffix alone. 7: its group Prefixes drawn with its open place (my advice); 8: not drawn, as today"), oaSlot("magic")],
  [oaLabel("Follows the tabs · in doubt, two lines in Explicit. 5: the filter all the same, from 1 (my advice); 6: no filter"), oaSlot("tiara")],
  [oaLabel("Suit les onglets · la même en français"), oaSlot("tiaraFr")],
  ["The rules that come with it, whatever the lead", ssCard("When the filter is there, and what it does", [
    "<b>Unchecked at first</b>, on every item; « Uncheck all » and « Reset » reach it as any stat (1 and 2: « Reset » alone, as the tags of the states).",
    "<b>Checked</b>, it searches the offers with at least as many open places as the item. With a row (3 and 4), the field widens it: « 1 – » on an item with two.",
    "<b>Only on an item that can still be crafted</b>: a corrupted, sanctified or mirrored item keeps the words of today (« 2 of 3 · 1 open »), without filter. A clean item is already searched among the clean offers alone.",
    "<b>Not on a waystone</b>, searched by its tier and its properties; nor on a unique, a normal item or an unidentified one, which have no prefixes nor suffixes to count.",
    "<b>It doesn't estimate an item by itself</b>: any item of the base may have an open place, so the price block still asks for a stat that sets the item apart.",
    "<b>Measured on 2026-12-25</b>, 13 searches of the trade site: it counts the open places as the application does, with a rune or an implicit that adds or takes one away, on a jewel, on a magic item and with an unrevealed modifier.",
  ])],
]]);
