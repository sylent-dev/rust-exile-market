// Section Open affixes searched (22ae, a player, 2026-12-19): the offers that still have a prefix or a suffix to fill,
// for a player who crafts. The groups Prefixes and Suffixes count these places already ("2 of 3 · 1 open"); the trade
// site searches them, and counts them as the application does (measured on 2026-12-25, docs/trade-site-usage.md).
// Settled by the owner on 2026-12-25, for no height taken and words still readable:
// - the words "1 open" are a tag that lights, like the states of the item (Corrupted…): off at first, on an item that
//   can still be crafted only (neither corrupted, sanctified nor mirrored);
// - with two open places or more, "1 or more" comes beside "2 open" once a tag of the group is lit, one lit at a time;
//   a number or more, never that number alone: an offer with more room suits the player too;
// - in doubt, while a line of the item has no affix known ("up to 1 open"), the filter all the same, from 1;
// - a group without a modifier is drawn with its open places alone ("0 of 1 · 1 open").
// Set aside: a box in the title; a row of its own, the last of its group, with its range field (a line more per group);
// one tag whose words change at each click (nothing tells the next step); a tag per number always there; the places
// drawn as slots to click (a good idea, not understood at once, owner); the range field at the right of the title (it
// sits on the one of the first modifier, and needs the keyboard for a choice between three numbers at most).

const OA_TEXT = {
  en: {
    fill: (filled, max) => `${filled} of ${max}`,
    open: (n, doubt) => `${doubt ? "up to " : ""}${n} open`,
    least: n => `${n} or more`,
    word: { Prefixes: ["prefix", "prefixes"], Suffixes: ["suffix", "suffixes"] },
    tips: (min, [one, many]) => [`${min} open ${min === 1 ? one : many} or more`, `With an open ${one} or not`],
  },
  fr: {
    fill: (filled, max) => `${filled} sur ${max}`,
    open: (n, doubt) => `${doubt ? "jusqu'à " : ""}${n} libre${n > 1 ? "s" : ""}`,
    least: n => `${n} ou plus`,
    word: { Préfixes: ["préfixe", "préfixes"], Suffixes: ["suffixe", "suffixes"] },
    tips: (min, [one, many]) => [`${min} ${min === 1 ? one : many} libre${min === 1 ? "" : "s"} ou plus`, `Avec un ${one} libre ou non`],
  },
};

// `rows` with the title of each group that has `oa` (`filled` of `max`, `open` places, `doubt`: at most, `lit`: the
// player lit its tag) followed by the place of its tags, which `oaDraw` fills; `plain`, the words of today on an item
// that can't be crafted any more.
const oaRows = (rows, { lang = "en", plain = false } = {}) => rows.map(row => {
  if (!row.oa) return row;
  const { filled, max, open, doubt = false, lit = false } = row.oa;
  const t = OA_TEXT[lang];
  const data = { lang, group: row.group, filled, max, open, doubt, lit };
  return { group: row.group, min: row.min, fill: plain ? `<span class="oa-open">${t.fill(filled, max)} · ${t.open(open, doubt)}</span>`
    : `<span data-oa="${JSON.stringify(data).replace(/"/g, "&quot;")}"></span>` };
});

// The title of a group from its filter, a checkbox and a minimum it holds without showing them, so that the count of
// the filters, "Uncheck all" and "Reset" (22z) reach it as any other.
const oaDraw = group => {
  const fill = group.querySelector("[data-oa]");
  const { lang, group: title, filled, max, open, doubt } = JSON.parse(fill.dataset.oa);
  const t = OA_TEXT[lang];
  const on = group.querySelector(":scope > .check").classList.contains("on");
  const min = Number(group.querySelector(":scope > input").value);
  // In doubt, from one place: the application can't tell more.
  const from = doubt ? 1 : open;
  const tags = Array.from({ length: on ? from : 1 }, (_, index) => from - index).map(number => {
    const lit = on && min === number;
    const [searched, any] = t.tips(number, t.word[title]);
    // `data-oa-next`: the least number of open places searched after a click, 0 for none.
    return `<span class="tag oa-tag${lit ? " is-on" : ""}" data-oa-next="${lit ? 0 : number}">${number === from ? t.open(open, doubt) : t.least(number)}`
      + `<span class="app-tip">${on ? searched : any}</span></span>`;
  });
  fill.innerHTML = `${t.fill(filled, max)} · ${tags.join("")}`;
};
const oaSet = (group, min) => {
  const field = group.querySelector(":scope > input");
  caSet(group.querySelector(":scope > .check"), min > 0);
  field.value = min > 0 ? min : field.dataset.caStart;
};
const oaInit = w => {
  const groups = [...w.querySelectorAll("[data-oa]")].map(fill => [fill.closest(".stats-group"), JSON.parse(fill.dataset.oa)]);
  for (const [group, { open, doubt }] of groups) {
    // It compares nothing: any item of the base may have an open place (`app-ca-reached`).
    group.classList.add("oa-group", "app-ca-reached");
    group.insertAdjacentHTML("beforeend", `<span class="check"></span><input value="${doubt ? 1 : open}" tabindex="-1" aria-hidden="true">`);
  }
  caInit(w);
  for (const [group, { open, lit }] of groups) {
    if (lit) oaSet(group, open);
    oaDraw(group);
  }
  caSync(w);
};
document.addEventListener("click", event => {
  const w = event.target.closest("[data-oa-slot] .app-ca-win");
  if (!w) return;
  const next = event.target.closest("[data-oa-next]");
  if (next) {
    oaSet(next.closest(".stats-group"), Number(next.dataset.oaNext));
    caSync(w);
  }
  // After "Uncheck all" and "Reset" too, whose own script ran before this one.
  w.querySelectorAll(".oa-group").forEach(oaDraw);
});

// A rare amulet with two open prefixes and an open suffix, as the application starts it: its totals checked.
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
  { group: "Prefixes", oa: { filled: 1, max: 3, open: 2 } },
  { mod: "+89 to maximum Mana", check: false, min: 80, tier: 3, range: "80–89", over: { share: .7 } },
  { group: "Suffixes", oa: { filled: 2, max: 3, open: 1 } },
  { mod: "+25% to Lightning Resistance", check: false, min: 23, tier: 5, range: "21–25", over: { share: .5 } },
  { mod: "+35 to Intelligence", check: false, min: 32, tier: 3, range: "33–36", over: { share: .6 } },
];
const OA_AMULET = { ...AMULET_MANA, statsLabel: "Stats (4)" };
// The same without its prefix: three open places, the most a title has to hold.
const OA_BARE = { ...AMULET_MANA, statsLabel: "Stats (3)" };
const oaBareRows = oaAmuletRows.filter(row => row.mod !== "+89 to maximum Mana").map(row =>
  row.mod === "+159 total maximum Mana" ? { ...row, mod: "+70 total maximum Mana", min: 63 }
    : row.group === "Prefixes" ? { ...row, oa: { filled: 0, max: 3, open: 3 } } : row);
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
const oaTiaraRowsFr = ruled(tlTiaraStatsFr(...TL_CHOSEN_FR.slice(0, 2)), true)
  .map(row => row.group === "Préfixes" ? { group: "Préfixes", oa: { filled: 1, max: 3, open: 1, doubt: true } } : row);

// The amulet once its tag is lit, and the one that can't be crafted any more.
const oaLitRows = oaAmuletRows.map(row => row.group === "Prefixes" ? { ...row, oa: { ...row.oa, lit: true } } : row);
const OA_CORRUPTED = { ...OA_AMULET, tags: [state("Corrupted", "corrupted", false), ...OA_AMULET.tags] };

const OA_SLOTS = {
  amulet: () => caWin({ it: OA_AMULET, rows: oaRows(oaAmuletRows) }),
  lit: () => caWin({ it: OA_AMULET, rows: oaRows(oaLitRows) }),
  bare: () => caWin({ it: OA_BARE, rows: oaRows(oaBareRows) }),
  magic: () => caWin({ it: OA_MAGIC, rows: oaRows(oaMagicRows) }),
  tiaraFr: () => caWin({ it: TL_TIARA_FR, rows: oaRows(oaTiaraRowsFr, { lang: "fr" }), lang: "fr" }),
  corrupted: () => caWin({ it: OA_CORRUPTED, rows: oaRows(oaAmuletRows, { plain: true }) }),
};
const oaSlot = key => `<div data-oa-slot="${key}"></div>`;
// What the live windows of 22z write in a label, of no use here.
const oaLabel = text => `${text}<span class="app-ca-clicks" hidden></span><span class="app-ca-twice" hidden></span>`;
// The sheet is drawn again at each tab of the page: its windows start again.
new MutationObserver(() => document.querySelectorAll("[data-oa-slot]").forEach(slot => {
  slot.innerHTML = OA_SLOTS[slot.dataset.oaSlot]();
  oaInit(slot.querySelector(".app-ca-win"));
})).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Open affixes searched (22ae): « 1 open » as a tag in the title of its group", [
  [oaLabel("Chosen · a rare amulet as it starts, two open prefixes and an open suffix"), oaSlot("amulet")],
  [oaLabel("Chosen · the same once « 2 open » is lit: « 1 or more » comes beside it"), oaSlot("lit")],
  [oaLabel("Chosen · three open prefixes, the most a title has to hold; the group drawn without a modifier"), oaSlot("bare")],
  [oaLabel("Chosen · a magic ring with a suffix alone, its open prefix drawn"), oaSlot("magic")],
  [oaLabel("Chosen · en français, dans le doute (« jusqu'à 1 libre »)"), oaSlot("tiaraFr")],
  [oaLabel("Chosen · a corrupted item can't be crafted any more: the words of today, without tag"), oaSlot("corrupted")],
  ["The rules that come with it", ssCard("When the filter is there, and what it does", [
    "<b>Off at first</b>, on every item; « Uncheck all » and « Reset » reach it as any stat.",
    "<b>Lit</b>, it searches the offers with at least as many open places as the item; « 1 or more » widens it, one tag lit at a time. A click on the tag lit turns the filter off.",
    "<b>In doubt</b> (« up to 1 open »), it searches from one open place.",
    "<b>Only on an item that can still be crafted</b>: a corrupted, sanctified or mirrored item keeps the words of today (« 2 of 3 · 1 open »), without tag. A clean item is already searched among the clean offers alone.",
    "<b>Not on a waystone</b>, searched by its tier and its properties; nor on a unique, a normal item or an unidentified one, which have no prefixes nor suffixes to count.",
    "<b>It doesn't estimate an item by itself</b>: any item of the base may have an open place, so the price block still asks for a stat that sets the item apart.",
    "<b>Measured on 2026-12-25</b>, 13 searches of the trade site: it counts the open places as the application does, with a rune or an implicit that adds or takes one away, on a jewel, on a magic item and with an unrevealed modifier.",
  ])],
]]);
