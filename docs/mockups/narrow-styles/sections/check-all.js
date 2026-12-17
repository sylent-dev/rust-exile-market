// Section Check or uncheck all (22z, owner, 2026-12-14): one click to check every filter of an item, and one to
// uncheck them. What "every" covers wasn't decided (owner, 2026-12-17: "I don't know exactly; put yourself in the
// place of a player who needs it"), so the windows below are live, one per situation of a player, and each open
// point has its tabs at the top of the page.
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
// Open, numbered once across the three groups of tabs, Claude Code's advice first in each:
// The whole item, two links at the right end of the row of the stats pill:
//   1. "Uncheck all" and "Reset" (the filters as the item started, its numbers and its state tags too);
//   2. "Check all" and "Uncheck all", the owner's first words;
//   3. no link.
// Each group:
//   4. nothing in its title;
//   5. a box of three states in the title of each group of two filters or more (all, none, some), which checks or
//      unchecks its group: its place tells what it reaches; it gains nothing on a group of one line.
// What "all" reaches, for the links of the whole item:
//   6. the modifiers alone (enchantment, runes, implicit, prefixes, suffixes, the lines of a unique);
//   7. the stats: the modifiers, and the totals and DPS too; the group Item stays (the base, the rarity, the item
//      level, the sockets): what the item is, not what it rolled;
//   8. every filter, the base and the rarity too: the search then spans every item of its class.

const CA_TEXT = {
  en: {
    all: "Check all", none: "Uncheck all", reset: "Reset",
    count: n => `${n} filter${n === 1 ? "" : "s"}`,
    tips: {
      none: { mods: "Unchecks every modifier. The totals, the DPS, the base and the rarity stay.",
        stats: "Unchecks every stat: modifiers, totals and DPS. The base and the rarity stay.",
        every: "Unchecks every filter, the base and the rarity too." },
      all: { mods: "Checks every modifier.", stats: "Checks every stat: modifiers, totals and DPS.",
        every: "Checks every filter." },
      reset: "Back to the filters this item started with, its numbers too.",
    },
  },
  fr: {
    all: "Tout cocher", none: "Tout décocher", reset: "Rétablir",
    count: n => `${n} filtre${n > 1 ? "s" : ""}`,
    tips: {
      none: { mods: "Décoche tous les modificateurs. Les totaux, les DPS, la base et la rareté restent.",
        stats: "Décoche toutes les statistiques : modificateurs, totaux et DPS. La base et la rareté restent.",
        every: "Décoche tous les filtres, la base et la rareté aussi." },
      all: { mods: "Coche tous les modificateurs.", stats: "Coche toutes les statistiques : modificateurs, totaux et DPS.",
        every: "Coche tous les filtres." },
      reset: "Revient aux filtres de départ de cet objet, ses nombres aussi.",
    },
  },
};

// The tabs of the open points; the address keeps them, as the style and the league.
Object.assign(VARIANTS, {
  caWhole: { label: "22z · whole item", options: { reset: "1 · Uncheck all + Reset", pair: "2 · Check all + Uncheck all", off: "3 · no link" }, fallback: "reset" },
  caGroups: { label: "22z · each group", options: { off: "4 · nothing", on: "5 · a box in its title" }, fallback: "off" },
  caScope: { label: "22z · \"all\" reaches", options: { mods: "6 · the modifiers", stats: "7 · the stats, totals and DPS too", every: "8 · every filter, base and rarity too" }, fallback: "stats" },
});
for (const key of ["caWhole", "caGroups", "caScope"]) {
  chosen[key] = params.get(key) in VARIANTS[key].options ? params.get(key) : VARIANTS[key].fallback;
}

// What a group holds, by its title: the filters of what the item is, its totals and DPS, or its modifiers.
const caKind = title => /^(Item|Objet)$/.test(title) ? "item" : /^(Pseudo|Weapon|Arme)$/.test(title) ? "totals" : "mods";
const CA_REACH = { mods: ["mods"], stats: ["mods", "totals"], every: ["mods", "totals", "item"] };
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
// the row of the pill, a box in the title of each group, then its price block (`fixed`, the price of a unique;
// else the dashes of an item to estimate, whose line follows the boxes) and the search block.
const CA_HTML = [];
const caWin = ({ it, rows, lang = "en", fixed }) => {
  const fr = lang === "fr";
  const t = CA_TEXT[lang];
  const links = `<span class="app-ca-actions">${["all", "none", "reset"].map(key =>
    `<span class="app-ca-action" data-ca="${key}">${t[key]}</span>`).join("")}</span>`;
  const shown = item({ ...it, filters: t.count(0), stats: rows }, true)
    .replace(`</div><div class="stats">`, `${links}</div><div class="stats">`)
    .replace(/<div class="stats-group"><span>([^<]+)/g, (_, title) =>
      `<div class="stats-group" data-ca-title="${title.trim()}" data-ca-kind="${caKind(title.trim())}"><span class="app-ca-title"><span class="check app-ca-box"></span>${title}`);
  const block = fixed ? price(fixed, lang) : ecPrice(lang).replace(`class="line muted"`, `class="line muted app-ca-line"`);
  const html = win(topBar(), shown, block, offers({ state: "idle" }, lang), foot(fr ? SS_FOOT_FR : undefined))
    .replace(`class="win"`, `class="win app-ca-win" data-lang="${lang}" data-ca-index="${CA_HTML.length}"`);
  CA_HTML.push(html);
  return html;
};
// The label of a window: the situation, what it takes today, the clicks of the owner on it, and what a checked
// total or DPS counts twice.
const caLabel = (situation, today) => `${situation}<span class="app-ca-score">Today: ${today} · your clicks here: `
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
  const scope = document.documentElement.dataset.caScope;
  const filters = caFilters(w);
  for (const group of w.querySelectorAll(".stats-group")) {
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
  const reached = filters.filter(filter => CA_REACH[scope].includes(filter.group.dataset.caKind));
  const tags = [...w.querySelectorAll(".app-state-tag.is-on")];
  const changed = tags.length > 0 || filters.some(filter => caIsOn(filter) !== (filter.check.dataset.caStart === "1")
    || filter.inputs.some(input => input.value !== input.dataset.caStart));
  const idle = { all: reached.every(caIsOn), none: !reached.some(caIsOn), reset: !changed };
  for (const link of w.querySelectorAll(".app-ca-action")) {
    const key = link.dataset.ca;
    link.classList.toggle("is-off", idle[key]);
    link.title = key === "reset" ? t.tips.reset : t.tips[key][scope];
  }
  w.querySelector(".stats-toggle .filters").textContent = t.count(filters.filter(caIsOn).length + tags.length);
  const line = w.querySelector(".app-ca-line");
  if (line) {
    const compares = filters.some(filter => caIsOn(filter) && filter.group.dataset.caKind !== "item"
      && !CA_GIVEN_BY_BASE.test(filter.group.dataset.caTitle) && !filter.row.classList.contains("app-ca-reached"));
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
  const reach = CA_REACH[document.documentElement.dataset.caScope];
  filters.filter(filter => reach.includes(filter.group.dataset.caKind)).forEach(filter => caSet(filter.check, key === "all"));
};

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
  const check = event.target.closest(".stats .mod2 > .check");
  if (link) {
    if (link.classList.contains("is-off")) return;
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
// The sheet is drawn again at each tab: its windows start again.
new MutationObserver(() => document.querySelectorAll(".app-ca-win").forEach(caInit))
  .observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Check or uncheck all (22z): open · play each situation, then try the tabs 1 to 8 at the top of the page", [
  [caLabel("A unique, every line checked at its own roll: you want what it sells for on its life alone.", "4 clicks"),
    caWin({ it: CA_UNIQUE, rows: caUniqueRows, fixed: HH_PRICE })],
  [caLabel("Your Breach ring: its three totals don't matter to you, the life of its minions does. Search it by that line alone.", "4 clicks"),
    caWin({ it: RULE_BREACH, rows: caRingRows })],
  [caLabel("A rare bow: is there another like it on the market? Check everything it rolled.", "6 clicks"),
    caWin({ it: CA_BOW, rows: caBowRows })],
  [caLabel("Your amulet after you tried things (totals unchecked, three lines checked, a minimum lowered): back to how it started.", "no way but by hand, from memory"),
    caWin({ it: CA_AMULET, rows: caAmuletRows })],
  [caLabel("A magic ring, one prefix and one suffix: estimate it on its life alone.", "2 clicks"),
    caWin({ it: MAGIC_RING, rows: caMagicRows })],
  [caLabel("En français, the longest labels of the row: the unique of the first window.", "4 clicks"),
    caWin({ it: CA_UNIQUE_FR, rows: caUniqueRowsFr, lang: "fr", fixed: SS_PRICE_FR })],
]]);
