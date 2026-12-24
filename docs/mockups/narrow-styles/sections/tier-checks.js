// Section Rare lines checked from a tier (20d, a player, 2026-12-19): a setting of the group Search, off at first,
// that checks at first the modifiers of a rare item whose tier is among the best, so that the first search, the one
// the hotkey starts above all (22aa), already holds the lines that matter. The owner's choice of 2026-11-10 (17e3f:
// every modifier of a rare unchecked, the tiers 1 or 2 checked turned down as the rule) stays the default: a tier
// measures a roll within the game, not what the market pays for; a player who asks for it chooses it.
// Chosen by the owner on 2026-12-24, each one Claude Code's advice:
//   1. one row of pills under its title, as « Filters start at », « None » first: one click a value;
//   3. the tiers offered: T1, T1 and T2, T1 to T3;
//   6. a line that a total or a DPS checked at first already counts stays unchecked, the rule of a magic item
//      (specs.md, Rare and magic items);
//   8. a modifier of one tier only on its base, written without tier (every modifier of a jewel, of the Breach, of
//      a lord of the Abyss), is never checked: nothing tells whether it is good.
// The line under the pills says one thing on one line (owner, 2026-12-24): what the choice does, not what it costs.
// Set aside: 2, 4, 5, 7 and 9, in the card of the section.
// Open, one choice: how a pill of several tiers is written (owner, 2026-12-24: « T1–T3 » may read as T1 and T3,
// without T2):
//   10. a dash, as the ranges of the rolls (« 15–18 ») and the tiers of a field's tooltip (« T13–T1 »);
//   11. a small arrow drawn between the two, the owner's idea;
//   12. the arrow of the font, « → », which the Manrope of the application holds: the same idea, as text.
// Measured on 2026-12-24: what each tier checks on the 30 rare items and jewels of the test items (a throwaway
// prototype of the rule), and the offers four searches found on the trade site (docs/trade-site-usage.md): the
// card of the section.
// The windows are live: the pills of the setting change them at once, and the address keeps the choices.

const TC_TEXT = {
  en: {
    label: "Check the modifiers of a rare item", none: "None",
    off: "Every modifier of a rare item starts unchecked.",
    on: tiers => `The modifiers of ${tiers} of a rare item start checked.`,
    tiers: n => (n === 1 ? "tier 1" : n === 2 ? "tiers 1 and 2" : `tiers 1 to ${n}`),
  },
  fr: {
    label: "Cocher les modificateurs d'un objet rare", none: "Aucun",
    off: "Tous les modificateurs d'un objet rare partent décochés.",
    on: tiers => `Les modificateurs de ${tiers} d'un objet rare partent cochés.`,
    tiers: n => (n === 1 ? "palier 1" : n === 2 ? "paliers 1 et 2" : `paliers 1 à ${n}`),
  },
};

// The worst tier the setting offers (3).
const TC_WORST = 3;
// The choice left of the page, kept in the address with the choices of the header: what joins the two tiers of a
// pill. The arrow of 11 is drawn as the icons, in the color of the text of its pill.
const TC_SPANS = {
  10: ["a dash, T1–T3", "–"],
  11: ["an arrow drawn", `<svg class="tc-arrow" width="11" height="9" viewBox="0 0 11 9" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1 4.5h9M6.8 1.3 10 4.5 6.8 7.7"/></svg>`],
  12: ["the arrow of the font, T1 → T3", " → "],
};
chosen.tcSpan = params.get("tcSpan") in TC_SPANS ? params.get("tcSpan") : "10";
// The worst tier checked at first, 0 for none.
chosen.tcFrom = String(Math.min(Math.max(Math.trunc(Number(params.get("tcFrom"))) || 0, 0), TC_WORST));
const tcFrom = () => Number(chosen.tcFrom);

// The choice left, of the page and not of the application: a number chooses a lead.
const tcBoard = () => `<div class="tc-board"><div class="tc-decision"><span>A pill of several tiers</span>${Object.entries(TC_SPANS).map(([value, [text]]) =>
  `<button type="button" data-tc="tcSpan" data-value="${value}" aria-pressed="${chosen.tcSpan === value}"><b>${value}</b> ${text}</button>`).join("")}</div>
  <p>Claude Code's advice: <b>12</b>. An arrow says « from T1 to T3 » where a dash may read as « T1 and T3 »; the one of the font is text,
  as every other pill of the settings, so the application draws it as it is here, where <b>11</b> takes a pill of its own kind
  (about 40 lines: a row of pills draws one text per pill today).</p></div>`;

// The row of the setting: its title, the pills, « None » first, and a line that follows the pill.
const tcField = fr => {
  const t = TC_TEXT[fr ? "fr" : "en"];
  const from = tcFrom();
  const pill = tier => `<span class="${tier === from ? "on" : ""}" data-from="${tier}">${tier === 0 ? t.none : tier === 1 ? "T1" : `T1${TC_SPANS[chosen.tcSpan][1]}T${tier}`}</span>`;
  return `<div class="field tc-field"><span class="app-seller-label">${t.label}</span>
    <div class="tc-pills">${Array.from({ length: TC_WORST + 1 }, (_, tier) => pill(tier)).join("")}</div>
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
// suffix whose tier is among those chosen. Never one a total or a DPS checked at first counts (`app-ca-by-<key>`,
// 22z), one of a modifier of one tier only (`single`), nor a line without tier (in doubt, in Explicit). Two
// neighbouring tiers count as the worst of them.
const TC_AFFIXES = /^(Prefixes|Suffixes)$/;
const tcKeys = (row, word) => [...(row.cls || "").matchAll(new RegExp(`app-ca-${word}-(\\w+)`, "g"))].map(match => match[1]);
const tcRows = rows => {
  const from = tcFrom();
  const totals = new Set(rows.filter(row => row.check).flatMap(row => tcKeys(row, "total")));
  let group = "";
  return rows.map(row => {
    if (row.group) group = row.group;
    if (from === 0 || row.check === undefined || row.single || !TC_AFFIXES.test(group)) return row;
    const tier = Array.isArray(row.tier) ? row.tier[1] : row.tier ?? null;
    const counted = tcKeys(row, "by").some(key => totals.has(key));
    return tier === null || tier > from || counted ? row : { ...row, check: true, cls: `${row.cls || ""} tc-by-tier`.trim() };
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
// checked in all (totals, DPS and lines), and the lines a click filters twice (22z).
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
  saveAddress();
  tcRedraw();
};
document.addEventListener("click", event => {
  const lead = event.target.closest(".tc-board button");
  const pill = event.target.closest(".tc-pills span");
  if (lead) tcChoose(lead.dataset.tc, lead.dataset.value);
  else if (pill) tcChoose("tcFrom", pill.dataset.from);
});
// The sheet is drawn again at each tab of the page: the slots are filled again from the choices.
new MutationObserver(tcRedraw).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Rare lines checked from a tier (20d): chosen 1, 3, 6 and 8 (owner, 2026-12-24); one choice left, a pill of several tiers, 10 to 12", [
  ["The choice left: click a number, the pills of both settings follow; the address keeps it", tcSlot("board")],
  ["The setting, under Search, before « Filters start at »; « None » at first, the rule of today. Click a pill: the items on the right follow", tcSlot("settings")],
  [tcLabel("Your ring: three of its lines are tiers 1."), tcSlot("ring")],
  [tcLabel("Your Breach ring: its life per kill is a tier 2; its chaos resistance, a tier 3, is counted by a checked total, so left unchecked; the life of its minions has one tier only, never checked."), tcSlot("breach")],
  [tcLabel("A bow: a tier 1; its physical damage and its attack speed, tiers 2, are counted by its checked DPS, so left unchecked."), tcSlot("bow")],
  [tcLabel("Your amulet: two tiers 2 and a tier 3; its resistances, tiers 2, 3 and 6, are counted by its totals, so left unchecked."), tcSlot("amulet")],
  [tcLabel("A jewel: each of its modifiers has one tier only, so the setting checks none."), tcSlot("jewel")],
  [tcLabel("From the in-game trade: two lines in doubt, in Explicit, have no tier, so the setting never checks them."), tcSlot("tiara")],
  ["Le réglage, en français", tcSlot("settingsFr")],
  ["The rule (owner, 2026-12-24)", ssCard("What the setting checks, and what it never does", [
    "<b>Off at first</b> (« None »): every modifier of a rare starts unchecked, the owner's choice of 2026-11-10, which stays the rule for whoever leaves the setting.",
    "<b>On</b> (T1; T1 and T2; T1 to T3), a line of a prefix or of a suffix of a rare item starts checked when the tier written under it is among those chosen; each line of a hybrid by the tier of its modifier. Its number starts at the share of « Filters start at », as every filter.",
    "<b>A line a total or a DPS checked at first already counts</b> stays unchecked, as on a magic item; when that total or DPS starts unchecked (the base reaches it), nothing counts the line, and its tier decides.",
    "<b>A modifier of one tier only</b> on its base is never checked, its tier having no number: every modifier of a jewel, of the Breach, of a lord of the Abyss.",
    "<b>Never checked either</b>: a line without a tier known (in doubt, no tier found, a sanctified item from the in-game trade), an implicit, a rune, an enchantment, a line the trade site can't search; an item with an unrevealed modifier, whose stats all start unchecked. A magic item, a unique and a waystone keep their rules.",
    "<b>A line with two tiers</b> (a prefix or a suffix, two neighbouring tiers, the parts of a line that adds up two modifiers) is checked when the worst of them is among those chosen.",
    "<b>It applies at once</b>, to the item shown too, as « Filters start at »: a filter the player changed is kept, and « Reset » brings back the checks of the setting.",
    "<b>The first search</b>: a line checked compares the item, so the hotkey searches at once a rare none of whose totals nor DPS compares it, which waits for a click today.",
  ])],
  ["Set aside", ssCard("What was drawn or weighed, and not kept", [
    "<b>2</b>, a checkbox, then the pills of the tiers under it: the tier kept while it is off, for one control more.",
    "<b>4</b>, the tiers up to T5: half of the test items then start with four stat filters or more. <b>5</b>, T1 and T2 alone.",
    "<b>7</b>, a line a checked total or DPS counts checked too: the search then filters twice on it.",
    "<b>9</b>, a modifier of one tier only checked as a tier 1, the best it can be: every line of a jewel then starts checked.",
    "<b>A second sentence under the pills</b> (« Each line checked finds fewer offers. », « you check what matters to you »): one line says the thing (owner, 2026-12-24). « T1 to T3 » in words in a pill (owner).",
    "<b>A cap on the lines checked</b> (two at most, turned down on 2026-11-10); a number that starts at the lowest roll of its tier rather than at the share: on the three tiers 1 of the ring, 30.5, 15 and 60 against 30, 14 and 60 at 90 %, a second rule for the same offers.",
  ])],
  ["Measured on 2026-12-24: the test items, with a prototype thrown away; then four searches of the trade site", ssCard("What each tier checks, and the offers it leaves", [
    "<b>On 30 rare items and jewels</b>, the copies of the owner and of players, each item once: 161 lines of prefixes and suffixes, 127 with a tier written. A stat filter: a total, a DPS or a line, checked at first.",
    "<b>None</b> (today): no line; no item starts with four stat filters or more.",
    "<b>T1</b>: a line checked on 11 items of 30 (18 lines); 3 items start with four stat filters or more.",
    "<b>T1 and T2</b>: 15 items (26 lines); 7 with four or more.",
    "<b>T1 to T3</b>: 21 items (41 lines); 11 with four or more.",
    "Set aside, <b>T1 to T4</b>: 23 items (53 lines); 13 with four or more. <b>T1 to T5</b>: 25 items (59 lines); 15, half of them.",
    "Why four: past four modifiers checked at 90 %, a rare found few offers or none (17e3f, 2026-11-10).",
    "<b>On the trade site</b>, four searches as the application sends them (Conquerors of Wraeclast, instant buyout and in person; no price read). A rare Divine Crown searched by its two totals, as today: <b>5,192</b> offers; with its tier 1 too, the rarity of items found: <b>1,106</b>; with its tier 3 too, its armour and energy shield: <b>352</b>. Your Breach ring, its three totals and its tier 2, the life per kill: <b>1</b> offer, where the three totals alone found 4 on 2026-12-16.",
    "Not measured: the prices; a line with two tiers, which the prototype didn't read (a copy from the in-game trade); the items players copy most, these being mostly good items kept for their cases.",
  ])],
]]);
