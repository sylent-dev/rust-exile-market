// Section The links of the filters (22ae, owner, 2026-12-25): "Uncheck all" and "Reset" (22z) don't tell which one can
// be clicked. Why: one that acts is in weak text and one with nothing to do in faint text, two grays a contrast of 2
// apart; only the pointer tells them apart. The owner's idea: the look of the tabs of the settings (20e).
// Set aside:
//   1. the mark of the tabs under the word while the pointer is on it, and 2. always there: the owner doesn't like the
//      underline;
//   3. an action with nothing to do not drawn, with the mark of 1; the owner came back to hiding it (10).
// To choose, side by side; each one that acts in the color of the text, the other faint:
//   4. the words alone, which grow a little under the pointer, as the buttons of the tooltip of an offer (22s);
//   5. a tag, as "1 open" in the title of a group: a background says it can be clicked, none that it can't;
//   6. an icon before the word, which plays the action under the pointer;
//   7. the icons alone, their names in their tooltips;
//   8. one pill in two halves;
//   9. a cross in the count, "5 filters ×", and the arrow back beside it;
//   10. the tags of 5, one with nothing to do not drawn (the owner's idea, for less noise): only what can be clicked
//      shows, "Reset" coming when a filter changed, which is when it is of use; each keeps its place;
//   11. as 10, what shows always at the edge (the owner: in 10, "Reset" alone isn't aligned with anything): "Reset"
//      takes the place of "Uncheck all" once everything is unchecked, and back; neither hears the second click of a
//      double click, which would undo the first.
// Claude Code's advice: 11. After "Uncheck all", its place holds what undoes it. The rule then holds in the whole
// block: "Hide stats", the state tags and "1 open" have a background and are clicked, "5 filters" has none and isn't.
// In 9, the cross promises to take every filter away, where the base and the rarity stay; in 7, nothing says what the
// icons do before the tooltip.
// What the actions do, their words and their tooltips stay those of 22z. The windows are live, their item block alone.

const FL_ICON = {
  none: size => svg(size, '<rect x="2.5" y="2.5" width="11" height="11" rx="2.5"/><path class="fl-check" d="M5.4 8.2l1.9 1.9 3.4-3.8"/>'),
  // An arrow back.
  reset: size => svg(size, '<path d="M2.5 8a5.5 5.5 0 1 0 1.6-3.9"/><path d="M2.4 2.6v3.3h3.3"/>'),
  cross: size => svg(size, '<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>'),
};
// The window `html` with its two actions drawn in the lead `lead`.
const flWin = (lead, html) => {
  const inside = {
    6: (key, word) => `${FL_ICON[key](12)}${word}`,
    7: key => FL_ICON[key](15),
    9: key => (key === "none" ? FL_ICON.cross(11) : FL_ICON.reset(13)),
  }[lead] ?? ((_, word) => word);
  return `<div class="fl-lead" data-fl="${lead}">${html.replace(/(<span class="app-ca-action" data-ca="(\w+)">)([^<]+)/g, (_, open, key, word) => open + inside(key, word))}</div>`;
};
const flUnique = () => caWin({ it: CA_UNIQUE, rows: caUniqueRows, fixed: HH_PRICE });

// 11: neither action hears the second click of a double click, the other one being under the pointer by then (300 ms,
// the delay of egui).
let flClicked = -Infinity;
document.addEventListener("click", event => {
  if (!event.target.closest('[data-fl="11"] .app-ca-action')) return;
  if (event.timeStamp - flClicked < 300) event.stopPropagation();
  flClicked = event.timeStamp;
}, true);

SECTIONS.unshift(["The links of the filters (22ae): « Uncheck all » and « Reset », 4 to 11, to choose", [
  [oaLabel("Today · two grays: « Uncheck all » acts, « Reset » has nothing to do yet"), flWin("today", flUnique())],
  [oaLabel("5 · A tag, as « 1 open »: a background when it can be clicked, none when it can't"), flWin("5", flUnique())],
  [oaLabel("10 · As 5, what can't be clicked not drawn: change a filter, « Reset » comes; each keeps its place"), flWin("10", flUnique())],
  [oaLabel("11 · As 10, what shows always at the edge: « Reset » takes the place of « Uncheck all » (my advice)"), flWin("11", flUnique())],
  [oaLabel("4 · The words alone, white or faint; they grow a little under the pointer"), flWin("4", flUnique())],
  [oaLabel("6 · An icon before the word, which plays the action under the pointer"), flWin("6", flUnique())],
  [oaLabel("7 · The icons alone, their names in their tooltips"), flWin("7", flUnique())],
  [oaLabel("8 · One pill in two halves"), flWin("8", flUnique())],
  [oaLabel("9 · A cross in the count, and the arrow back beside it"), flWin("9", flUnique())],
]]);
