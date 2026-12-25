// Section Open affixes searched (22ae, a player, 2026-12-19): the offers that still have a prefix or a suffix to fill,
// for a player who crafts. The groups Prefixes and Suffixes count these places already ("2 of 3 · 1 open"); the trade
// site searches them, and counts them as the application does (measured on 2026-12-25, docs/trade-site-usage.md).
// Unchecked at first, on an item that can still be crafted only (neither corrupted, sanctified nor mirrored).
// Settled by the owner on 2026-12-25:
//   2. the words "1 open" are a tag that lights, like the states of the item (Corrupted…): it reads well and takes no
//      height, against a box in the title (1) and a row of its own, the last of its group (3, or 4 with a title
//      without "1 open");
//   5. in doubt, while a line of the item has no affix known ("up to 1 open"), the filter all the same, from 1,
//      against none (6);
//   7. a group without a modifier drawn with its open places alone ("0 of 1 · 1 open"), against not drawn (8).
// To decide, with the tab at the top of the page: how the player asks for one open place on an item with two.
//   9. one tag, each click the next step: "2 open", then "1+ open", then off;
//   10. one tag per number, one lit at a time: "2 open", then "1+" beside it;
//   11. the places drawn as slots, the empty ones to click: the first asks for one, the second for two;
//   12. one tag, and once lit the range field of every filter at the right of the title, in the column "min – max";
//   13. as 10, but "1+" comes beside "2 open" only once a tag of the group is lit.
// Claude Code's advice: 13, nothing more on screen until the player asks, then clicks alone. The field of 12 sits on
// the one of the first modifier, and needs the keyboard for a choice between three numbers at most; the slots of 11
// read as a gauge, not as something to click.

const OA_TEXT = {
  en: {
    fill: (filled, max) => `${filled} of ${max}`,
    open: (n, doubt) => `${doubt ? "up to " : ""}${n} open`,
    least: n => `${n}+ open`,
    word: { Prefixes: ["prefix", "prefixes"], Suffixes: ["suffix", "suffixes"] },
    tips: (min, [one, many]) => [`${min} open ${min === 1 ? one : many} or more`, `With an open ${one} or not`],
  },
  fr: {
    fill: (filled, max) => `${filled} sur ${max}`,
    open: (n, doubt) => `${doubt ? "jusqu'à " : ""}${n} libre${n > 1 ? "s" : ""}`,
    least: n => `${n}+ libre${n > 1 ? "s" : ""}`,
    word: { Préfixes: ["préfixe", "préfixes"], Suffixes: ["suffixe", "suffixes"] },
    tips: (min, [one, many]) => [`${min} ${min === 1 ? one : many} libre${min === 1 ? "" : "s"} ou plus`, `Avec un ${one} libre ou non`],
  },
};

// `rows` with the title of each group that has `oa` (`filled` of `max`, `open` places, `doubt`: at most) followed by
// the place of its tags, which `oaDraw` fills in the lead `lead`.
const oaRows = (rows, { lead = chosen.oaCount, lang = "en" } = {}) => rows.map(row => {
  if (!row.oa) return row;
  const { filled, max, open, doubt = false } = row.oa;
  const data = { lead, lang, group: row.group, filled, max, open, doubt };
  return { group: row.group, min: row.min, fill: `<span class="oa-fill" data-oa="${JSON.stringify(data).replace(/"/g, "&quot;")}"></span>` };
});

// What a click on a tag does: the least number of open places searched from then on, 0 for none.
const oaTag = ({ label, on, next, tips, cls = "" }) =>
  `<span class="tag oa-tag${cls}${on ? " is-on" : ""}" data-oa-next="${next}">${label}<span class="app-tip">${tips[on ? 0 : 1]}</span></span>`;

// The title of a group from its filter: a checkbox and a range field the title holds, so that the count of the
// filters, "Uncheck all" and "Reset" (22z) reach it as any other; the checkbox hidden, the field shown by 12 alone.
const oaDraw = group => {
  const fill = group.querySelector("[data-oa]");
  const { lead, lang, group: title, filled, max, open, doubt } = JSON.parse(fill.dataset.oa);
  const t = OA_TEXT[lang];
  const on = group.querySelector(":scope > .check").classList.contains("on");
  const min = Number(group.querySelector(":scope > .app-range input").value) || 1;
  // In doubt, from one place: the application can't tell more.
  const from = doubt ? 1 : open;
  const words = t.open(open, doubt);
  const tips = number => t.tips(number, t.word[title]);
  const searched = number => on && min === number;
  const count = `${t.fill(filled, max)} · `;
  group.classList.toggle("oa-on", on && lead === "12");
  if (lead === "9") {
    const next = !on ? from : min > 1 ? min - 1 : 0;
    fill.innerHTML = count + oaTag({ label: on && min < from ? t.least(min) : words, on, next, tips: tips(on ? min : from) });
  } else if (lead === "10" || lead === "13") {
    const shown = lead === "10" || on ? from : 1;
    fill.innerHTML = count + Array.from({ length: shown }, (_, index) => from - index).map(number => oaTag({
      label: number === from ? words : `${number}+`, on: searched(number), next: searched(number) ? 0 : number,
      // Off, each says what it would search: two tags that say the same would tell nothing.
      tips: shown > 1 ? [tips(number)[0], tips(number)[0]] : tips(number),
    })).join("");
  } else if (lead === "11") {
    const slots = Array.from({ length: max }, (_, index) => {
      const number = index - filled + 1;
      if (number < 1 || number > open) return `<i class="oa-slot is-filled"></i>`;
      const lit = on && number <= min;
      return `<span class="oa-slot${lit ? " is-on" : ""}" data-oa-next="${searched(number) ? 0 : number}"><span class="app-tip">${tips(number)[0]}</span></span>`;
    }).join("");
    fill.innerHTML = `<span class="oa-slots">${slots}</span><span class="oa-open">${words}</span>`;
  } else {
    fill.innerHTML = count + oaTag({ label: words, on, next: on ? 0 : from, tips: tips(on ? min : from) });
  }
};
const oaInit = w => {
  for (const fill of w.querySelectorAll("[data-oa]")) {
    const group = fill.closest(".stats-group");
    const { open, doubt } = JSON.parse(fill.dataset.oa);
    // It compares nothing: any item of the base may have an open place (`app-ca-reached`).
    group.classList.add("oa-group", "app-ca-reached");
    group.insertAdjacentHTML("beforeend", `<span class="check"></span><span class="input app-range"><input value="${doubt ? 1 : open}" inputmode="decimal" aria-label="Minimum"><i>–</i><input value="" inputmode="decimal" aria-label="Maximum"></span>`);
    oaDraw(group);
  }
  caInit(w);
};
document.addEventListener("click", event => {
  const w = event.target.closest("[data-oa-slot] .app-ca-win");
  if (!w) return;
  const next = event.target.closest("[data-oa-next]");
  if (next) {
    const group = next.closest(".stats-group");
    const min = Number(next.dataset.oaNext);
    const field = group.querySelector(":scope > .app-range input");
    caSet(group.querySelector(":scope > .check"), min > 0);
    field.value = min > 0 ? min : field.dataset.caStart;
    caSync(w);
  }
  // After "Uncheck all" and "Reset" too, whose own script ran before this one.
  w.querySelectorAll(".oa-group").forEach(oaDraw);
});
document.addEventListener("input", event => {
  const group = event.target.closest(".oa-group");
  if (group) oaDraw(group);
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

const OA_SLOTS = {
  ...Object.fromEntries(["9", "10", "11", "12", "13"].map(lead => [`lead${lead}`, () => caWin({ it: OA_AMULET, rows: oaRows(oaAmuletRows, { lead }) })])),
  bare: () => caWin({ it: OA_BARE, rows: oaRows(oaBareRows) }),
  magic: () => caWin({ it: OA_MAGIC, rows: oaRows(oaMagicRows) }),
  tiaraFr: () => caWin({ it: TL_TIARA_FR, rows: oaRows(oaTiaraRowsFr, { lang: "fr" }), lang: "fr" }),
};
const oaSlot = key => `<div data-oa-slot="${key}"></div>`;
// What the live windows of 22z write in a label, of no use here.
const oaLabel = text => `${text}<span class="app-ca-clicks" hidden></span><span class="app-ca-twice" hidden></span>`;
// The sheet is drawn again at each tab of the page: the slots are filled again from the choice.
new MutationObserver(() => document.querySelectorAll("[data-oa-slot]").forEach(slot => {
  slot.innerHTML = OA_SLOTS[slot.dataset.oaSlot]();
  oaInit(slot.querySelector(".app-ca-win"));
})).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Open affixes searched (22ae): the tag in the title chosen; 9 to 13, to choose, for an item with two open places", [
  [oaLabel("9 · One tag, each click the next step: « 2 open », « 1+ open », off"), oaSlot("lead9")],
  [oaLabel("10 · One tag per number: « 2 open », « 1+ »"), oaSlot("lead10")],
  [oaLabel("11 · The places as slots: click the first empty one for one, the second for two"), oaSlot("lead11")],
  [oaLabel("12 · One tag; once lit, the range field at the right of the title"), oaSlot("lead12")],
  [oaLabel("13 · As 10, « 1+ » coming only once « 2 open » is lit (my advice)"), oaSlot("lead13")],
  [oaLabel("Follows the tab · three open prefixes, the most a title has to hold"), oaSlot("bare")],
  [oaLabel("Follows the tab · a magic ring with a suffix alone, its open prefix drawn"), oaSlot("magic")],
  [oaLabel("Suit l'onglet · en français, dans le doute (« jusqu'à 1 libre »)"), oaSlot("tiaraFr")],
  ["The rules that come with it, whatever the lead", ssCard("When the filter is there, and what it does", [
    "<b>Unchecked at first</b>, on every item; « Uncheck all » and « Reset » reach it as any stat.",
    "<b>Lit</b>, it searches the offers with at least as many open places as the item; 9 to 13 are the ways to ask for fewer.",
    "<b>In doubt</b> (« up to 1 open »), it searches from one open place.",
    "<b>Only on an item that can still be crafted</b>: a corrupted, sanctified or mirrored item keeps the words of today (« 2 of 3 · 1 open »), without filter. A clean item is already searched among the clean offers alone.",
    "<b>Not on a waystone</b>, searched by its tier and its properties; nor on a unique, a normal item or an unidentified one, which have no prefixes nor suffixes to count.",
    "<b>It doesn't estimate an item by itself</b>: any item of the base may have an open place, so the price block still asks for a stat that sets the item apart.",
    "<b>Measured on 2026-12-25</b>, 13 searches of the trade site: it counts the open places as the application does, with a rune or an implicit that adds or takes one away, on a jewel, on a magic item and with an unrevealed modifier.",
  ])],
]]);
