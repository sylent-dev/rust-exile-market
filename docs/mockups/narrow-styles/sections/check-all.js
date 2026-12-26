// Section Check or uncheck all (22z, owner, 2026-12-14): one click to check every filter of an item, and one to
// uncheck them. What "every" covers wasn't decided (owner, 2026-12-17: "I don't know exactly; put yourself in the
// place of a player who needs it"), so the windows below are live, one per situation of a player.
// What a player does, played on the filters as they start today (specs.md, Stat filters):
// - a unique starts with every line checked at its own roll: few offers pass all of them, and the player wants what
//   it sells for on the one or two lines that matter. They uncheck four boxes, then search;
// - a rare starts with its totals and its DPS checked, its modifiers unchecked: the player who wants it searched by
//   one modifier unchecks each total first;
// - a rare whose twin is looked for: every modifier checked, six clicks, for a search that most often finds nothing,
//   and that filters twice the lines a checked total or DPS already counts;
// - after trying, nothing brings the filters back to how they started: an item copied again comes back as it was left;
// - a magic item has one prefix and one suffix: nothing to gain there, whatever the lead.
// So the pair that serves a player isn't "all" and "none" but "none" and "back to the start": on a unique and a magic
// item the start is everything checked, on a rare it is its totals and DPS, the start that the rule of 17e3f chose.
// Chosen (owner, 2026-12-17): 1, 4 and 7, Claude Code's advice.
// The whole item, two links at the right end of the row of the stats pill, with the stats unfolded (pills since 22ae,
// section The links of the filters):
//   1. chosen: "Uncheck all" and "Reset" (the filters as the item started, its numbers and its state tags too);
//   2. rejected: "Check all" and "Uncheck all", the owner's first words: every modifier of a rare checked finds
//      almost no offer and filters twice the lines a checked total or DPS counts, and nothing gives the start back;
//   3. rejected: no link.
// Each group:
//   4. chosen: nothing in its title;
//   5. rejected: a box of three states in the title of each group of two filters or more: one box more to read per
//      group, which gains nothing on a group of one line nor gives the start back.
// What "all" reaches:
//   6. rejected: the modifiers alone: the totals of a rare, checked at first, would stay;
//   7. chosen: the stats, the modifiers and the totals and DPS too; what the item is stays, not what it rolled: the
//      group Item (the base, the rarity, the item level, the sockets);
//   8. rejected: every filter, the base and the rarity too: the search then spans every item of its class.
// Two cases 7 settles, which the choice didn't show (Claude Code's reading, added after it): the tier of a waystone
// stays, being its base for the search, where its properties go; and the filters of a skill gem (its level, its
// quality, its sockets) stay, so that "Uncheck all" has nothing to reach there and isn't drawn, as on a normal item
// without a line; "Reset" is alone.
// Clicks to reach what each situation wants, counted on the windows (before; 1 + 4 + 7; 2 + 4 + 7; 3 + 5): the
// unique on its life 4, 2, 2, 3; the ring on one modifier 4, 2, 2, 2; the bow, every modifier 6, 6, 1, 2; the amulet
// back to its start, its number typed again counted as one, 6, 1, 4, 4; the magic ring on its life 2, 2, 2, 2.

const CA_TEXT = {
  en: {
    all: "Check all", none: "Uncheck all", reset: "Reset",
    count: n => `${n} filter${n === 1 ? "" : "s"}`,
    tips: {
      none: "Unchecks every stat: modifiers, totals, DPS and defences. The base and the rarity stay.",
      tier: "Unchecks every stat: properties and modifiers. The tier and the rarity stay.",
      all: "Checks every stat: modifiers, totals, DPS and defences.",
      reset: "Back to the filters this item started with, its numbers too.",
    },
  },
  fr: {
    all: "Tout cocher", none: "Tout décocher", reset: "Rétablir",
    count: n => `${n} filtre${n > 1 ? "s" : ""}`,
    tips: {
      none: "Décoche toutes les stats : modificateurs, totaux, DPS et défenses. La base et la rareté restent.",
      tier: "Décoche toutes les stats : propriétés et modificateurs. Le palier et la rareté restent.",
      all: "Coche toutes les stats : modificateurs, totaux, DPS et défenses.",
      reset: "Revient aux filtres de départ de cet objet, ses nombres aussi.",
    },
  },
};

// Whether "all" reaches a filter: not those of what the item is, its group Item, the group of a gem and the tier of
// a waystone (`app-ca-kept`).
const caReached = filter => !/^(Item|Objet|Gem|Gemme)$/.test(filter.group.dataset.caTitle) && !filter.row.classList.contains("app-ca-kept");
// The groups whose filters never compare the item (specs.md, Filters that compare the item).
const CA_GIVEN_BY_BASE = /^(Implicit|Implicite|Enchant|Runes)$/;
const CA_DASH = `<svg class="ico" width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" aria-hidden="true"><path d="M3.5 8h9"/></svg>`;

// `rows` with what `marks` says of some of them, by their text: a class, or fields that replace theirs.
// The classes: `app-ca-total-<key>` on a total or a DPS and `app-ca-by-<key>` on the lines it counts;
// `app-ca-reached` on a total the base reaches, which compares nothing; `app-ca-was-on`, `app-ca-was-off` and
// `app-ca-was-min-<number>` on a filter the player already changed, for how it started.
const caMark = (rows, marks) => rows.map(row => {
  const mark = marks[row.mod];
  return !mark ? row : typeof mark === "string" ? { ...row, cls: mark } : { ...row, ...mark };
});
// The filter of the rarity (22w), after the base.
const caWithRarity = (rows, rarity) => [...rows.slice(0, 2), rbCheckRow(true, { rarity }), ...rows.slice(2)];

// The window of `it` with its filters `rows` unfolded and live: the links of the whole item at the right end of
// the row of the pill, then its price block (`fixed`, the price of a unique; else the dashes of an item to
// estimate, whose line follows the boxes) and the search block. `links`: those drawn, the chosen ones or the pair
// rejected; `boxes`: a box in the title of each group, rejected.
const CA_HTML = [];
const caWin = ({ it, rows, lang = "en", fixed, links: keys = ["reset", "none"], boxes = false, narrow = false }) => {
  const fr = lang === "fr";
  const t = CA_TEXT[lang];
  const links = `<span class="app-ca-actions">${keys.map(key =>
    `<span class="pill app-ca-action" data-ca="${key}">${t[key]}</span>`).join("")}</span>`;
  const shown = item({ ...it, filters: t.count(0), stats: rows }, true)
    .replace(`</div><div class="stats">`, `${links}</div><div class="stats">`)
    .replace(/<div class="stats-group"><span>([^<]+)/g, (_, title) =>
      `<div class="stats-group" data-ca-title="${title.trim()}"><span class="app-ca-title">${boxes ? `<span class="check app-ca-box"></span>` : ""}${title}`);
  const block = fixed ? price(fixed, lang) : ecPrice(lang).replace(`class="line muted"`, `class="line muted app-ca-line"`);
  const html = win(topBar(), shown, block, offers({ state: "idle" }, lang), foot(fr ? SS_FOOT_FR : undefined))
    .replace(`class="win"`, `class="win app-ca-win${boxes ? " app-ca-boxes" : ""}${narrow ? " app-ca-narrow" : ""}" data-lang="${lang}" data-ca-index="${CA_HTML.length}"`);
  CA_HTML.push(html);
  return html;
};
// The label of a window: the situation, what it took before the step, the clicks of the owner on it, and what a
// checked total or DPS counts twice.
const caLabel = (situation, before) => `${situation}<span class="app-ca-score">Before: ${before} · your clicks here: `
  + `<b class="app-ca-clicks">0</b><button type="button" class="app-ca-again">start over</button></span><span class="app-ca-twice"></span>`;

// A unique: every line with a range checked at its own roll.
const CA_UNIQUE = { ...HH, tags: [state("Corrupted", "corrupted", false), "ilvl 80"] };
const caUniqueRows = HH_STATS.filter(row => !row.note);
const CA_UNIQUE_FR = { ...SS_HH_FR, tags: [state("Corrompu", "corrupted", false, { fr: true }), "niv. 80"] };
const caUniqueRowsFr = [
  { group: "Implicite", min: true },
  { mod: "26% d'augmentation du seuil d'étourdissement", check: true, min: 26, range: "20–30", share: .6 },
  { mod: "A 2 emplacements de charme", check: true, min: 2, range: "1–3", share: .5 },
  { group: "Unique" },
  { mod: "+55 à la Vie maximale", check: true, min: 55, range: "40–60", share: .75 },
  { mod: "+34 à la Force", check: true, min: 34, range: "20–40", share: .7 },
  { mod: "+22 à la Dextérité", check: true, min: 22, range: "20–40", share: .1 },
  { mod: "Quand vous tuez un monstre rare, vous gagnez ses modificateurs pendant 60 secondes" },
];
// The owner's Breach ring: three totals checked, its modifiers unchecked; each total counts one of its lines.
const caRingRows = caMark(caWithRarity(ruled(ruleBreachRows, true), "rare"), {
  "+18% total Chaos Resistance": "app-ca-total-chaos", "+18% to Chaos Resistance": "app-ca-by-chaos",
  "+76 total maximum Mana": "app-ca-total-mana", "+76 to maximum Mana": "app-ca-by-mana",
  "+20 total to Dexterity": "app-ca-total-dex", "+20 to Dexterity": "app-ca-by-dex",
});
// A rare bow: its physical DPS checked, which counts its lines of physical damage and of attack speed.
const CA_BOW = { ...BOW, statsLabel: "Stats (6)" };
const caBowRows = caMark(caWithRarity(ruled(BOW_FILTERS, true), "rare"), {
  "Physical DPS: 245": "app-ca-total-pdps", "Elemental DPS: 44": "app-ca-total-edps",
  "152% increased Physical Damage": "app-ca-by-pdps",
  "Adds 21 to 38 Physical Damage": { min: 27, cls: "app-ca-by-pdps" },
  "Adds 3 to 71 Lightning Damage": { min: 33, cls: "app-ca-by-edps" },
  "14% increased Attack Speed": "app-ca-by-pdps app-ca-by-edps",
});
// The owner's amulet as a player left it after trying: both totals unchecked, three modifiers checked, a minimum
// lowered from 32 to 30.
const CA_AMULET = { ...AMULET_DESECRATED, tags: [state("Corrupted", "corrupted", false), "Q 40%", "ilvl 79"] };
const caAmuletRows = caMark(caWithRarity(ruled(ruleAmuletRows, true), "rare"), {
  "+52% total Elemental Resistance": { check: false, cls: "app-ca-was-on app-ca-total-res" },
  "+22% total Chaos Resistance": { check: false, cls: "app-ca-was-on app-ca-total-chaos" },
  "+33% to Lightning Resistance": "app-ca-by-res", "+19% to Cold Resistance": "app-ca-by-res", "+22% to Chaos Resistance": "app-ca-by-chaos",
  "36% increased maximum Energy Shield": { check: true, min: 30, cls: "app-ca-was-off app-ca-was-min-32" },
  "+75 to maximum Energy Shield": { check: true, cls: "app-ca-was-off" },
  "+2 to Level of all Minion Skills": { check: true, cls: "app-ca-was-off" },
});
// A magic ring: its total of resistance is reached by its implicit, so it starts unchecked and compares nothing.
const caMagicRows = caMark(caWithRarity(magicRingRows, "magic"), {
  "+30% total Elemental Resistance": "app-ca-total-res app-ca-reached", "+6% to Cold Resistance": "app-ca-by-res",
  "+30 total maximum Life": "app-ca-total-life", "+30 to maximum Life": "app-ca-by-life",
});

// The owner's waystone: its tier is its base for the search, and stays.
const CA_WAYSTONE = { ...WAYSTONE_PROPS, tags: ["ilvl 80"] };
const caWaystoneRows = wtrStatsB(12, 12).flatMap((row, index) => index === 0 ? [row, rbCheckRow(true, { rarity: "rare" })]
  : [row.mod?.startsWith("Tier") ? { ...row, cls: `${row.cls} app-ca-kept` } : row]);
// A skill gem: what it is, its level, its quality and its sockets, and nothing it rolled.
const CA_GEM = gem(COMET);
const caGemRows = gemStats(gemRows("level", COMET));

// The filters of a window, each with the title of its group; a line without checkbox isn't one.
const caFilters = w => {
  const filters = [];
  let group = null;
  for (const row of w.querySelectorAll(".stats > *")) {
    if (row.classList.contains("stats-group")) group = row;
    const check = row.querySelector(":scope > .check");
    if (check && group) filters.push({ row, check, group, inputs: [...row.querySelectorAll("input")] });
  }
  return filters;
};
const caIsOn = filter => filter.check.classList.contains("on");
const caSet = (check, on) => {
  check.classList.toggle("on", on);
  check.innerHTML = on ? ICON.check(11) : "";
};
const caKeys = (row, word) => [...row.className.matchAll(new RegExp(`app-ca-${word}-(\\w+)`, "g"))].map(match => match[1]);

// How each filter started, kept on it once: as drawn, or as its row says when the player already changed it.
const caInit = w => {
  if (w.dataset.caReady) return;
  w.dataset.caReady = "1";
  w.dataset.caClicks = "0";
  for (const { row, check, inputs } of caFilters(w)) {
    const was = row.classList.contains("app-ca-was-on") ? true : row.classList.contains("app-ca-was-off") ? false : check.classList.contains("on");
    check.dataset.caStart = was ? "1" : "0";
    inputs.forEach((input, index) => { input.dataset.caStart = index === 0 ? row.className.match(/app-ca-was-min-(\S+)/)?.[1] ?? input.value : input.value; });
  }
  caSync(w);
};

// After each change: the box of each group, the links that have something to do, the count of the filters, the
// line of the price block of an item to estimate, and the notes of the label.
function caSync(w) {
  const t = CA_TEXT[w.dataset.lang];
  const filters = caFilters(w);
  if (w.classList.contains("app-ca-boxes")) for (const group of w.querySelectorAll(".stats-group")) {
    const own = filters.filter(filter => filter.group === group);
    const on = own.filter(caIsOn).length;
    const box = group.querySelector(".app-ca-box");
    const boxed = own.length >= 2;
    group.classList.toggle("app-ca-nobox", !boxed);
    box.classList.toggle("app-ca-none", !boxed);
    box.classList.toggle("on", on === own.length);
    box.classList.toggle("is-some", on > 0 && on < own.length);
    box.innerHTML = on === own.length ? ICON.check(11) : on > 0 ? CA_DASH : "";
  }
  const reached = filters.filter(caReached);
  const tags = [...w.querySelectorAll(".app-state-tag.is-on")];
  const changed = tags.length > 0 || filters.some(filter => caIsOn(filter) !== (filter.check.dataset.caStart === "1")
    || filter.inputs.some(input => input.value !== input.dataset.caStart));
  const idle = { all: reached.every(caIsOn), none: !reached.some(caIsOn), reset: !changed };
  for (const link of w.querySelectorAll(".app-ca-action")) {
    const key = link.dataset.ca;
    link.classList.toggle("is-off", idle[key]);
    link.hidden = key !== "reset" && reached.length === 0;
    link.title = t.tips[key === "none" && w.querySelector(".app-ca-kept") ? "tier" : key];
  }
  // No count when nothing is checked, as the application.
  const active = filters.filter(caIsOn).length + tags.length;
  const count = w.querySelector(".stats-toggle .filters");
  count.textContent = active > 0 ? t.count(active) : "";
  // Left out when the row has no room for it beside both buttons (French, the narrowest window): the boxes tell it.
  count.classList.remove("app-ca-no-room");
  const row = count.parentElement;
  count.classList.toggle("app-ca-no-room", row.scrollWidth > row.clientWidth);
  const line = w.querySelector(".app-ca-line");
  if (line) {
    const compares = filters.some(filter => caIsOn(filter) && !/^(Item|Objet)$/.test(filter.group.dataset.caTitle)
      && !filter.row.classList.contains("app-ca-kept") && !CA_GIVEN_BY_BASE.test(filter.group.dataset.caTitle) && !filter.row.classList.contains("app-ca-reached"));
    line.textContent = EC_TEXT[w.dataset.lang][compares ? "call" : "check"];
  }
  const slot = w.closest(".slot");
  const totals = new Set(filters.filter(caIsOn).flatMap(filter => caKeys(filter.row, "total")));
  const twice = filters.filter(filter => caIsOn(filter) && caKeys(filter.row, "by").some(key => totals.has(key))).length;
  slot.querySelector(".app-ca-clicks").textContent = w.dataset.caClicks;
  slot.querySelector(".app-ca-twice").textContent = twice === 0 ? ""
    : `${twice} line${twice === 1 ? "" : "s"} filtered twice: a checked total or DPS already counts ${twice === 1 ? "it" : "them"}.`;
}

// A link of the whole item, over the filters it reaches; "Reset" over every filter, their numbers and the tags.
const caApply = (w, key) => {
  const filters = caFilters(w);
  if (key === "reset") {
    for (const { check, inputs } of filters) {
      caSet(check, check.dataset.caStart === "1");
      inputs.forEach(input => { input.value = input.dataset.caStart; });
    }
    w.querySelectorAll(".app-state-tag.is-on").forEach(tag => {
      tag.classList.remove("is-on");
      tag.querySelector(".app-tip").textContent = tag.dataset.tipOff;
    });
    return;
  }
  filters.filter(caReached).forEach(filter => caSet(filter.check, key === "all"));
};

// When a button of the whole item was last clicked: the second click of a double click does nothing (22ae), the other
// button being under the pointer by then, which would undo the first (300 ms, the delay of egui).
let caLastLink = -Infinity;
document.addEventListener("click", event => {
  const again = event.target.closest(".app-ca-again");
  if (again) {
    const old = again.closest(".slot").querySelector(".app-ca-win");
    old.outerHTML = CA_HTML[Number(old.dataset.caIndex)];
    caInit(again.closest(".slot").querySelector(".app-ca-win"));
    return;
  }
  const w = event.target.closest(".app-ca-win");
  if (!w) return;
  const link = event.target.closest(".app-ca-action");
  const box = event.target.closest(".app-ca-box");
  // A click on the text of a filter, or on the lines under it, checks it too (22ad, a player, 2026-12-19), as the
  // title of a checkbox of the settings does; its range field stays its own.
  const text = event.target.closest(".stats .mod2 > .text, .stats .mod2 > .roll2");
  const check = event.target.closest(".stats .mod2 > .check") || text?.parentElement.querySelector(":scope > .check");
  if (link) {
    const isDouble = event.timeStamp - caLastLink < 300;
    caLastLink = event.timeStamp;
    if (isDouble) return;
    caApply(w, link.dataset.ca);
  } else if (box) {
    const own = caFilters(w).filter(filter => filter.group === box.closest(".stats-group"));
    const all = own.every(caIsOn);
    own.forEach(filter => caSet(filter.check, !all));
  } else if (check) {
    caSet(check, !check.classList.contains("on"));
  } else if (!event.target.closest(".app-state-tag")) {
    return;
  }
  if (link || box || check) w.dataset.caClicks = String(Number(w.dataset.caClicks) + 1);
  caSync(w);
});
document.addEventListener("input", event => {
  const w = event.target.closest(".app-ca-win");
  if (w) caSync(w);
});
// The sheet is drawn again at each tab of the page: its windows start again.
new MutationObserver(() => document.querySelectorAll(".app-ca-win").forEach(caInit))
  .observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Check or uncheck all (22z): 1, 4 and 7 chosen, « Uncheck all » and « Reset » beside the stats pill", [
  [caLabel("Chosen · a unique, every line checked at its own roll: what it sells for on its life alone.", "4 clicks"),
    caWin({ it: CA_UNIQUE, rows: caUniqueRows, fixed: HH_PRICE })],
  [caLabel("Chosen · the owner's Breach ring, its three totals checked: searched by the life of its minions alone.", "4 clicks"),
    caWin({ it: RULE_BREACH, rows: caRingRows })],
  [caLabel("Chosen · the owner's amulet after trying things (totals unchecked, three lines checked, a minimum lowered): back to how it started.", "5 clicks and a number, from memory"),
    caWin({ it: CA_AMULET, rows: caAmuletRows })],
  [caLabel("Chosen · a magic ring, one prefix and one suffix: estimated on its life alone.", "2 clicks"),
    caWin({ it: MAGIC_RING, rows: caMagicRows })],
  [caLabel("Chosen · a waystone: its tier stays, as the base of another item; its properties go.", "2 clicks"),
    caWin({ it: CA_WAYSTONE, rows: caWaystoneRows })],
  [caLabel("Chosen · a skill gem: nothing it rolled, so « Reset » alone.", "as many clicks as changes"),
    caWin({ it: CA_GEM, rows: caGemRows })],
  [caLabel("Chosen · en français, the longest labels of the row.", "4 clicks"),
    caWin({ it: CA_UNIQUE_FR, rows: caUniqueRowsFr, lang: "fr", fixed: SS_PRICE_FR })],
  [caLabel("Not chosen · 2 · « Check all » and « Uncheck all », on a rare bow: every modifier in one click, for a search that finds almost nothing.", "6 clicks"),
    caWin({ it: CA_BOW, rows: caBowRows, links: ["all", "none"] })],
  [caLabel("Not chosen · 5 · a box in the title of each group, no link.", "4 clicks"),
    caWin({ it: RULE_BREACH, rows: caRingRows, links: [], boxes: true })],
]]);
