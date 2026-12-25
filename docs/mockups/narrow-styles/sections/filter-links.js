// Section The buttons of the filters (22ae, owner, 2026-12-25): "Uncheck all" and "Reset" (22z) didn't tell which one can
// be clicked: one that acts was in weak text and one with nothing to do in faint text, two grays a contrast of 2 apart.
// Settled by the owner on 2026-12-25:
// - two pills, of the height of "Hide stats" on the same row and of "Check on trade": what does something is a pill, a
//   filter to light is a small tag ("1 open", "Corrupted");
// - one with nothing to do isn't drawn (the owner's idea, for less noise): what shows can be clicked. "Reset" comes when
//   a filter changed, which is when it is of use;
// - what shows is always at the right edge: "Uncheck all", "Reset" on its left when both act; "Reset" takes its place
//   once everything is unchecked, so that what undoes a click comes under the pointer;
// - neither hears the second click of a double click, which would undo the first;
// - the count of the filters isn't drawn when the row has no room for it, in French in a window under 390 px or so.
// Set aside: the look of the tabs of the settings (the owner's first idea), whose white over a mark says where the player
// is, and the underline, which the owner finds ugly; the words alone, white or faint; tags of the size of "1 open" (19 px
// beside the 22 px of "Hide stats", a gap too small to look meant); an icon before the word, or alone; one pill in two
// halves; a cross in the count, which promises to take the base away too; each button keeping its place, "Reset" alone
// then floating before the edge.
// What the buttons do, their words and their tooltips stay those of 22z. The windows are live.

// The French unique with a line the player unchecked, so that both buttons act.
const flRowsFr = caMark(caUniqueRowsFr, { "+22 à la Dextérité": { check: false, cls: "app-ca-was-on" } });

SECTIONS.unshift(["The buttons of the filters (22ae): « Uncheck all » and « Reset »", [
  [oaLabel("Chosen · a unique as it starts: « Uncheck all » alone. Click it: « Reset » takes its place"), caWin({ it: CA_UNIQUE, rows: caUniqueRows, fixed: HH_PRICE })],
  [oaLabel("Chosen · a rare the player changed: both act"), caWin({ it: CA_AMULET, rows: caAmuletRows })],
  [oaLabel("Chosen · a skill gem as it starts: nothing to do. Uncheck a filter: « Reset » comes"), caWin({ it: CA_GEM, rows: caGemRows })],
  [oaLabel("Chosen · en français, à la largeur de départ"), caWin({ it: CA_UNIQUE_FR, rows: flRowsFr, lang: "fr", fixed: SS_PRICE_FR })],
  [oaLabel("Chosen · en français, la fenêtre la plus étroite : le nombre de filtres laisse la place aux deux boutons"), caWin({ it: CA_UNIQUE_FR, rows: flRowsFr, lang: "fr", fixed: SS_PRICE_FR, narrow: true })],
]]);
