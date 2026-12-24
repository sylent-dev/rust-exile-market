// Section Rare lines checked from a tier (20d, a player, 2026-12-19): a setting of the group Search, off at first,
// that checks at first the modifiers of a rare item or jewel whose tier is among the best, so that the first search,
// the one the hotkey starts above all (22aa), already holds the lines that matter. The owner's choice of 2026-11-10
// (17e3f: every modifier of a rare unchecked, the tiers 1 or 2 checked turned down as the rule) stays the default:
// a tier measures a roll within the game, not what the market pays for; a player who asks for it chooses it.
// Open, four decisions, numbered across them; Claude Code's advice first:
// The form of the setting:
//   1. one row of pills under its title, as « Filters start at », « None » first: one click a value;
//   2. a checkbox, then the pills of the tiers under it: the tier is kept while it is off, for one control more.
// The tiers offered:
//   3. T1, T1–T2, T1–T3;
//   4. up to T1–T5;
//   5. T1 and T1–T2 alone.
// A line that a total or a DPS checked at first already counts:
//   6. stays unchecked, the rule of a magic item today (specs.md, Rare and magic items);
//   7. checked too: the search then filters twice on it.
// A modifier of one tier only on its base, written without tier (every modifier of a jewel, of a lord of the Abyss,
// of the Breach):
//   8. never checked: nothing tells whether it is good;
//   9. checked as a tier 1, the best it can be: every line of a jewel then starts checked.
// Measured on 2026-12-24 with a throwaway prototype of the rule (6 and 8), on the 30 rare items and jewels of the
// test items, each item once (161 lines of prefixes and suffixes, 127 with a tier written): the card of the section.
// The windows are live: the pills of the setting and the numbers of the decisions change them at once, and the
// address keeps the choices.

const TC_TEXT = {
  en: {
    label: "Check the modifiers of a rare item", none: "None",
    off: "Every modifier of a rare item starts unchecked: you check what matters to you.",
    on: tiers => `The modifiers of ${tiers} of a rare item start checked. Each line checked finds fewer offers.`,
    tiers: n => (n === 1 ? "tier 1" : n === 2 ? "tiers 1 and 2" : `tiers 1 to ${n}`),
    box: "Check the best modifiers of a rare item",
    boxHelp: "Its modifiers of the tiers chosen start checked. Each line checked finds fewer offers.",
  },
  fr: {
    label: "Cocher les modificateurs d'un objet rare", none: "Aucun",
    off: "Tous les modificateurs d'un objet rare partent décochés\u00a0: vous cochez ceux qui comptent pour vous.",
    on: tiers => `Les modificateurs de ${tiers} d'un objet rare partent cochés. Chaque ligne cochée trouve moins d'offres.`,
    tiers: n => (n === 1 ? "palier 1" : n === 2 ? "paliers 1 et 2" : `paliers 1 à ${n}`),
    box: "Cocher les meilleurs modificateurs d'un objet rare",
    boxHelp: "Ses modificateurs des paliers choisis partent cochés. Chaque ligne cochée trouve moins d'offres.",
  },
};

// The decisions of the page and the value of the setting, kept in the address with the choices of the header.
const TC_DECISIONS = [
  ["tcForm", "The form of the setting", [["1", "one row of pills, « None » first"], ["2", "a checkbox, then the pills"]]],
  ["tcTiers", "The tiers offered", [["3", "T1 to T3"], ["4", "T1 to T5"], ["5", "T1 and T2"]]],
  ["tcCounted", "A line a checked total or DPS already counts", [["6", "stays unchecked"], ["7", "checked too"]]],
  ["tcSingle", "A modifier of one tier only (a jewel, a lord of the Abyss, the Breach)", [["8", "never checked"], ["9", "checked as a tier 1"]]],
];
// The worst tier each lead of the tiers offered reaches.
const TC_WORST = { 3: 3, 4: 5, 5: 2 };
for (const [key, , options] of TC_DECISIONS) {
  const values = options.map(([value]) => value);
  chosen[key] = values.includes(params.get(key)) ? params.get(key) : values[0];
}
// The worst tier checked at first, 0 for none; `tcLast`, the one a checkbox turned off keeps (2).
const tcWorst = () => TC_WORST[chosen.tcTiers];
chosen.tcFrom = String(Math.min(Math.max(Math.trunc(Number(params.get("tcFrom"))) || 0, 0), tcWorst()));
const tcFrom = () => Number(chosen.tcFrom);
let tcLast = tcFrom() || 1;

// The decisions, of the page and not of the application: a number chooses a lead.
const tcBoard = () => `<div class="tc-board">${TC_DECISIONS.map(([key, title, options]) =>
  `<div class="tc-decision"><span>${title}</span>${options.map(([value, text]) =>
    `<button type="button" data-tc="${key}" data-value="${value}" aria-pressed="${chosen[key] === value}"><b>${value}</b> ${text}</button>`).join("")}</div>`).join("")}
  <p>Claude Code's advice: <b>1</b>, as « Filters start at » right under it; <b>3</b>, since past T3 a third of the test items start with four
  stat filters or more; <b>6</b>, the rule of a magic item today; <b>8</b>, a tier written being the only sign that a roll is good.</p></div>`;

// The row of the setting: 1, its title, the pills, « None » first, and a line that follows the pill; 2, a checkbox
// row, the pills of the tiers under its title, faint while it is off.
const tcField = fr => {
  const lang = fr ? "fr" : "en";
  const t = TC_TEXT[lang];
  const from = tcFrom();
  const pill = (tier, on) => `<span class="${tier === on ? "on" : ""}" data-from="${tier}">${tier === 0 ? t.none : tier === 1 ? "T1" : `T1–T${tier}`}</span>`;
  const tiers = Array.from({ length: tcWorst() }, (_, index) => index + 1);
  if (chosen.tcForm === "2") {
    return `<div class="field app-check-field tc-field tc-check">${cgRow(from > 0, t.box, t.boxHelp)}
      <div class="tc-pills ${from > 0 ? "" : "is-off"}">${tiers.map(tier => pill(tier, from || Math.min(tcLast, tcWorst()))).join("")}</div></div>`;
  }
  return `<div class="field tc-field"><span class="app-seller-label">${t.label}</span>
    <div class="tc-pills">${[0, ...tiers].map(tier => pill(tier, from)).join("")}</div>
    <span class="app-hotkey-note">${from === 0 ? t.off : t.on(t.tiers(from))}</span></div>`;
};
// The settings of 20c at their full height, to read the row: under Search, after the sellers, before « Filters
// start at », the two settings that shape the filters an item starts with.
const tcSettings = fr => {
  const lang = fr ? "fr" : "en";
  const label = `<span class="label">${PT_TEXT[lang].label}</span>`;
  const afterHotkey = `${MV_HOTKEY_HELP[lang]}</span></div></div>`;
  return kfSettings({ fr })
    .replace(label, `${label}${cgRow(true, asLang(fr).labels.a, asLang(fr).help)}`)
    .replace(afterHotkey, `${afterHotkey}
    <div class="field app-check-field">${cgRow(true, MV_NAME[lang], MV_HELP[lang])}</div>`)
    .replace(`<div class="field app-fs-field">`, `${tcField(fr)}
    <div class="field app-fs-field">`);
};

// `rows`, the filters of a rare as they start today, with the lines the setting checks: a line of a prefix or of a
// suffix whose tier is among those chosen; one a total or a DPS checked at first counts (`app-ca-by-<key>`, 22z)
// by 6 or 7; one of a modifier of one tier only (`single`) by 8 or 9; never a line without tier (in doubt, in
// Explicit). Two neighbouring tiers count as the worst of them.
const TC_AFFIXES = /^(Prefixes|Suffixes)$/;
const tcKeys = (row, word) => [...(row.cls || "").matchAll(new RegExp(`app-ca-${word}-(\\w+)`, "g"))].map(match => match[1]);
const tcRows = rows => {
  const from = tcFrom();
  const totals = new Set(rows.filter(row => row.check).flatMap(row => tcKeys(row, "total")));
  let group = "";
  return rows.map(row => {
    if (row.group) group = row.group;
    if (from === 0 || row.check === undefined || !TC_AFFIXES.test(group)) return row;
    const tier = row.single ? (chosen.tcSingle === "9" ? 1 : null) : Array.isArray(row.tier) ? row.tier[1] : row.tier ?? null;
    const counted = tcKeys(row, "by").some(key => totals.has(key));
    if (tier === null || tier > from || (counted && chosen.tcCounted === "6")) return row;
    return { ...row, check: true, cls: `${row.cls || ""} tc-by-tier`.trim() };
  });
};

// The owner's ring, twice corrupted (17e3f), as the application starts it today: its total of resistance is the one
// of its implicit, so unchecked; three of its lines are tiers 1.
const tcRingRows = caMark(caWithRarity(ruled(ruleRingRows, true), "rare"), {
  "+30% total Elemental Resistance": { check: false, cls: "app-ca-total-res app-ca-reached" },
  "+42 total to Dexterity": { min: 38, cls: "app-ca-total-dex" }, "+28 to Dexterity": "app-ca-by-dex",
  "+125 to Evasion Rating": { min: 113 },
});
// The owner's Breach ring (22z): the life of its minions is a modifier of the Breach, written without tier.
const tcBreachRows = caMark(caRingRows, { "Minions have 21% increased maximum Life": { tier: undefined, single: true } });
// The owner's amulet (17e3f), as it starts: its two totals checked, which count its three resistances.
const tcAmuletRows = caMark(caWithRarity(ruled(ruleAmuletRows, true), "rare"), {
  "+52% total Elemental Resistance": "app-ca-total-res", "+22% total Chaos Resistance": "app-ca-total-chaos",
  "+33% to Lightning Resistance": "app-ca-by-res", "+19% to Cold Resistance": "app-ca-by-res", "+22% to Chaos Resistance": "app-ca-by-chaos",
});
const tcJewelRows = caWithRarity(ruled(ruleJewelRows, true), "rare");
// The tiara of 22d, copied from the in-game trade, with its totals: its energy shield and its life are in doubt
// (two pure modifiers or their hybrid), so without tier.
const tcTiaraStats = tlTiaraStats(TL_CHOSEN);
const tcTiaraAt = tcTiaraStats.findIndex(row => row.group === "Prefixes");
const tcTiaraRows = caMark(caWithRarity(ruled([...tcTiaraStats.slice(0, tcTiaraAt), { group: "Pseudo" },
  { mod: "+83% total Elemental Resistance", check: true, min: 75 }, { mod: "+30 total maximum Life", check: true, min: 27 },
  ...tcTiaraStats.slice(tcTiaraAt)], true), "rare"), {
  "+83% total Elemental Resistance": "app-ca-total-res", "+43% to Fire Resistance": "app-ca-by-res", "+40% to Cold Resistance": "app-ca-by-res",
  "+30 total maximum Life": "app-ca-total-life", "+30 to maximum Life": "app-ca-by-life",
});

// What each slot of the section draws, from the choices of the moment.
const TC_SLOTS = {
  board: tcBoard,
  settings: () => tcSettings(false),
  settingsFr: () => tcSettings(true),
  ring: () => caWin({ it: RULE_RING, rows: tcRows(tcRingRows) }),
  breach: () => caWin({ it: RULE_BREACH, rows: tcRows(tcBreachRows) }),
  bow: () => caWin({ it: CA_BOW, rows: tcRows(caBowRows) }),
  amulet: () => caWin({ it: CA_AMULET, rows: tcRows(tcAmuletRows) }),
  jewel: () => caWin({ it: JEWEL, rows: tcRows(tcJewelRows) }),
  tiara: () => caWin({ it: TL_TIARA, rows: tcRows(tcTiaraRows) }),
};
const tcSlot = key => `<div data-tc-slot="${key}"></div>`;
// The label of an item: what to look at, then, of the page, the lines the setting checks and the stat filters
// checked in all (totals, DPS and lines), and the lines filtered twice (22z).
const tcLabel = text => `${text}<span class="tc-count"></span><span class="app-ca-clicks" hidden></span><span class="app-ca-twice"></span>`;
const tcPlural = (count, word) => `${count === 0 ? "no" : count} ${word}${count > 1 ? "s" : ""}`;
function tcRedraw() {
  document.querySelectorAll("[data-tc-slot]").forEach(slot => {
    slot.innerHTML = TC_SLOTS[slot.dataset.tcSlot]();
    const w = slot.querySelector(".app-ca-win");
    if (!w) return;
    caInit(w);
    const lines = w.querySelectorAll(".stats .tc-by-tier").length;
    const stats = caFilters(w).filter(filter => caIsOn(filter) && caReached(filter)).length;
    slot.closest(".slot").querySelector(".tc-count").textContent =
      `The setting checks ${tcPlural(lines, "line")} · ${tcPlural(stats, "stat filter")} checked at first in all.`;
  });
}
const tcChoose = (key, value) => {
  chosen[key] = value;
  chosen.tcFrom = String(Math.min(tcFrom(), tcWorst()));
  if (tcFrom() > 0) tcLast = tcFrom();
  saveAddress();
  tcRedraw();
};
document.addEventListener("click", event => {
  const decision = event.target.closest(".tc-board button");
  const pill = event.target.closest(".tc-pills span");
  const box = event.target.closest(".tc-check .app-check-row");
  if (decision) tcChoose(decision.dataset.tc, decision.dataset.value);
  else if (pill && !pill.closest(".is-off")) tcChoose("tcFrom", pill.dataset.from);
  else if (box) tcChoose("tcFrom", String(tcFrom() > 0 ? 0 : tcLast));
});
// The sheet is drawn again at each tab of the page: the slots are filled again from the choices.
new MutationObserver(tcRedraw).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Rare lines checked from a tier (20d): open, four decisions, 1 to 9; Claude Code's advice: 1, 3, 6 and 8", [
  ["The four decisions: click a number, the windows on the right follow; the address keeps the choices", tcSlot("board")],
  ["The setting, under Search, before « Filters start at »; « None » at first, the rule of today. Click a pill: the items on the right follow", tcSlot("settings")],
  [tcLabel("Your ring: three of its lines are tiers 1."), tcSlot("ring")],
  [tcLabel("Your Breach ring: its life per kill is a tier 2; its chaos resistance, a tier 3, is counted by a checked total (6 or 7); the life of its minions has one tier only (8 or 9)."), tcSlot("breach")],
  [tcLabel("A bow: a tier 1; its physical damage and its attack speed, tiers 2, are counted by its checked DPS (6 or 7)."), tcSlot("bow")],
  [tcLabel("Your amulet: two tiers 2 and a tier 3; its resistances, tiers 2, 3 and 6, are counted by its totals (6 or 7)."), tcSlot("amulet")],
  [tcLabel("A jewel: each of its modifiers has one tier only (8 or 9)."), tcSlot("jewel")],
  [tcLabel("From the in-game trade: two lines in doubt, in Explicit, have no tier, so the setting never checks them."), tcSlot("tiara")],
  ["Le réglage, en français", tcSlot("settingsFr")],
  ["The rule, by Claude Code's advice where nothing is decided yet", ssCard("What the setting checks, and what it never does", [
    "<b>Off at first</b> (« None »): every modifier of a rare starts unchecked, the owner's choice of 2026-11-10, which stays the rule for whoever leaves the setting.",
    "<b>On</b>, a line of a prefix or of a suffix of a rare item or jewel starts checked when the tier of its modifier is among those chosen; each line of a hybrid by the tier of its modifier. Its number starts at the share of « Filters start at », as every filter.",
    "<b>Never checked by it</b>: a line without a tier known (in doubt, no tier found, a sanctified item from the in-game trade), an implicit, a rune, an enchantment, a line the trade site can't search; an item with an unrevealed modifier, whose stats all start unchecked. A magic item, a unique and a waystone keep their rules.",
    "<b>A line with two tiers</b> (a prefix or a suffix, two neighbouring tiers, the parts of a line that adds up two modifiers) is checked when the worst of them is among those chosen.",
    "<b>It applies at once</b>, to the item shown too, as « Filters start at »: a filter the player changed is kept, and « Reset » brings back the checks of the setting.",
    "<b>The first search</b>: a line checked compares the item, so the hotkey searches at once a rare none of whose totals nor DPS compares it, which waits for a click today.",
    "<b>Not proposed</b>: a cap on the lines checked (two at most, turned down on 2026-11-10); a number that starts at the lowest roll of its tier rather than at the share: on the three tiers 1 of the ring, 30.5, 15 and 60 against 30, 14 and 60 at 90 %, a second rule for the same offers.",
  ])],
  ["Measured on the test items on 2026-12-24, by 6 and 8, with a prototype thrown away", ssCard("What each tier checks on 30 rare items and jewels", [
    "The copies of the owner and of players, each item once: 161 lines of prefixes and suffixes, 127 with a tier written. A stat filter: a total, a DPS or a line, checked at first.",
    "<b>None</b> (today): no line; no item starts with four stat filters or more.",
    "<b>T1</b>: a line checked on 11 items of 30 (18 lines); 3 items start with four stat filters or more.",
    "<b>T1–T2</b>: 15 items (26 lines); 7 with four or more.",
    "<b>T1–T3</b>: 21 items (41 lines); 11 with four or more.",
    "<b>T1–T4</b>: 23 items (53 lines); 13 with four or more. <b>T1–T5</b>: 25 items (59 lines); 15, half of them.",
    "Why four: past four modifiers checked at 90 %, a rare found few offers or none (17e3f, 2026-11-10).",
    "Not measured: the offers each choice leaves on the trade site (a few searches, on the owner's go); the items players copy most, these being mostly good items kept for their cases.",
  ])],
]]);
