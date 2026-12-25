// Section The links of the filters (22ae, owner, 2026-12-25): "Uncheck all" and "Reset" (22z) don't tell which one can
// be clicked. Why: one that acts is in weak text and one with nothing to do in faint text, two grays a contrast of 2
// apart; only the pointer tells them apart. The owner's idea: the look of the tabs of the settings (20e).
// Not taken as it is: a tab in white over its mark is where the player is, and the gray one is the one to click; these
// two are actions, often both to click at once, and a mark that slides from one to the other would read as a mode.
// To decide, with the tab at the top of the page:
//   1. a link that acts in the color of the text, the other faint; the white mark of the tabs under the word while the
//      pointer is on it, nothing under the one with nothing to do;
//   2. the same colors, the mark always there under a link that acts;
//   3. a link with nothing to do isn't drawn: what shows can be clicked, "Reset" coming once a filter changed.
// Claude Code's advice: 1. Each link keeps its place and says at once whether it acts; two words underlined side by
// side (2) weigh more than the filters; hidden (3), nobody knows "Reset" exists before changing a filter.
// What the links do, their words and their tooltips stay those of 22z. The windows are live.

const flWin = (lead, html) => `<div class="${lead ? "fl-lead" : ""}" data-fl="${lead}">${html}</div>`;
// A window in the lead of the tab, set each time the page draws its sheet again.
const flFollows = html => `<div class="fl-lead" data-fl-follows>${html}</div>`;
new MutationObserver(() => document.querySelectorAll("[data-fl-follows]").forEach(slot => { slot.dataset.fl = chosen.flLead; }))
  .observe(document.getElementById("sheet"), { childList: true });
const flUnique = () => caWin({ it: CA_UNIQUE, rows: caUniqueRows, fixed: HH_PRICE });

SECTIONS.unshift(["The links of the filters (22ae): « Uncheck all » and « Reset », 1 to 3, to choose", [
  [oaLabel("Today · the two grays: « Uncheck all » acts, « Reset » has nothing to do yet"), flWin("", flUnique())],
  [oaLabel("1 · White when it acts, faint otherwise; the mark of the tabs under the pointer (my advice)"), flWin("1", flUnique())],
  [oaLabel("2 · The same, the mark always there under a link that acts"), flWin("2", flUnique())],
  [oaLabel("3 · Not drawn with nothing to do: change a filter, « Reset » comes"), flWin("3", flUnique())],
  [oaLabel("Follows the tab · a rare the player changed: both act"), flFollows(caWin({ it: CA_AMULET, rows: caAmuletRows }))],
  [oaLabel("Follows the tab · a skill gem as it starts: « Reset » alone, with nothing to do"), flFollows(caWin({ it: CA_GEM, rows: caGemRows }))],
  [oaLabel("Suit l'onglet · en français"), flFollows(caWin({ it: CA_UNIQUE_FR, rows: caUniqueRowsFr, lang: "fr", fixed: SS_PRICE_FR }))],
]]);
