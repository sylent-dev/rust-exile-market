// Section Filter start values (22y, owner, 2026-12-14): a setting of the group Search that chooses the values the
// filters of an item start with, from 70 % to 100 % of those of the item in steps of 5 %, 100 % being the values of
// the item themselves and 90 % the rule before it. Nothing in the window said where a minimum a little under the item
// came from (a friend of the owner didn't understand why the minimum was under the item he had copied).
// Measured on 2026-12-16 (docs/trade-site-usage.md): the owner's Breach ring found 4 offers at 90 % and 3 at 100 %,
// a rare helmet searched by three totals 4 and 1, a bow by its physical DPS 551 and 361 with the same cheapest
// offers, a magic mace 2 at both. On the 51 rare and magic test items, no total and no DPS stops comparing the item
// from 90 % down to 70 % (the first at 50 %): a low margin costs no estimate, only weaker items among the cheapest.
// The estimates below are computed from the measured prices with the rates of poe2scout cached on 2026-12-15
// (1 c = 7.6 ex, 1 div = 215 ex), by the rules of the estimate: the offer at 1 c is under a quarter of the median of
// the first offers, so suspicious, at both values.
// Chosen (owner, 2026-12-16): F2, seven pills under "Filters start at", each with its "%" (the sign as a pill of
// its own read as an eighth choice, and in the label it was one more word to read), one click a value, rather
// than F1, a slider (the owner's first word, 2026-12-14) or a gauge of seven small rectangles; the other two points,
// left unanswered, follow Claude Code's advice: D1, 90 % at first, as before (a rare searched by its totals already
// finds few offers at 90 %, and 100 % leaves one or two, every estimate of low reliability; D2, 100 %, was the
// owner's first wish), the tooltip of a field telling where its number comes from; and the uniques left out, their
// filters starting at their values as before (their rolls set their price closely, and their offers are many).

const FS_TEXT = {
  en: { label: "Filters start at", value: p => `${p} % of the item`, note: (p, v) => `${p} % of ${v}`, exact: "The value of the item",
    below: "A share of the item's values: similar items, not only identical ones. Lower finds more offers, weaker ones first.",
    same: "The values of the item: every offer is at least as good on each filter, but fewer are found." },
  fr: { label: "Les filtres partent de", value: p => `${p} % de l'objet`, note: (p, v) => `${p} % de ${v}`, exact: "La valeur de l'objet",
    below: "Une part des valeurs de l'objet : des objets proches, pas seulement identiques. Plus bas, plus d'offres, moins bonnes en tête.",
    same: "Les valeurs de l'objet : chaque offre le vaut au moins sur chaque filtre, mais on en trouve moins." },
};
const FS_STEPS = [70, 75, 80, 85, 90, 95, 100];
const fsLang = fr => FS_TEXT[fr ? "fr" : "en"];
const fsHelp = (p, fr) => (p === 100 ? fsLang(fr).same : fsLang(fr).below);
// The minimum a filter starts with at `p` %, rounded as the copied number, never above the value of the item.
const fsMinimum = (value, p) => Math.min(value, Math.round(value * p / 100));

// The settings of 22s with the row of the setting after Sellers, in the group Search: F2, seven pills (chosen);
// F1, a slider and its value (rejected).
const fsSettings = ({ p = 90, fr = false, form = "pills" } = {}) => {
  const t = fsLang(fr);
  const pills = form === "pills";
  const control = pills
    ? `<div class="app-fs-pills" data-lang="${fr ? "fr" : "en"}">${FS_STEPS.map(step => `<span class="${step === p ? "on" : ""}" data-step="${step}">${step}&nbsp;%</span>`).join("")}</div>`
    : `<div class="app-fs-row"><input type="range" class="app-fs-slider" min="70" max="100" step="5" value="${p}" aria-label="${t.label}" data-lang="${fr ? "fr" : "en"}"><span class="app-fs-value">${t.value(p)}</span></div>`;
  const field = `<div class="field app-fs-field"><span class="app-seller-label">${t.label}</span>${control}<span class="app-hotkey-note app-fs-help">${fsHelp(p, fr)}</span></div>`;
  return ssSettings({ fr }).replace(`<div class="app-kofi-line">`, `${field}
    <div class="app-kofi-line">`);
};

// The rows of the Breach ring at `p` %: each filter of a total or of a modifier starts at `p` % of the value of the
// item (the first number of its line), its tooltip saying it; `hover`, the index of the row whose tooltip is open.
const FS_MARGIN_GROUPS = /^(Pseudo|Prefixes|Suffixes)$/;
const fsRingRows = (p, { hover, fr = false } = {}) => {
  let group = "";
  return ruled(ruleBreachRows, true).map((row, index) => {
    if (row.group) group = row.group;
    if (row.min === undefined || !FS_MARGIN_GROUPS.test(group)) return row;
    const value = Number(row.mod.match(/\d+/)[0]);
    const note = p === 100 ? fsLang(fr).exact : fsLang(fr).note(p, value);
    return { ...row, min: fsMinimum(value, p), start: value, startNote: note, hover: index === hover };
  });
};
// The row of the total of mana, whose tooltip shows.
const FS_MANA_ROW = ruleBreachRows.findIndex(row => row.mod === "+76 total maximum Mana");

// The window of the ring at `p` %: its filters unfolded, then its price before the search, or `found`, the estimate
// and the offers the measure found.
const fsRingWin = (p, { hover, found } = {}) => {
  const stats = fsRingRows(p, { hover });
  const count = stats.filter(row => row.check).length;
  const shown = item({ ...RULE_BREACH, filters: `${count} filters`, stats }, true);
  if (!found) return win(topBar(), shown, ecPrice("en"), offers({ state: "idle" }), foot());
  return win(topBar(), shown,
    lowLine(price({ estimate: true, values: found.values, offers: `${found.similar} similar`, note: found.note }), found.low),
    offers({ count: found.count, columns: ["Price", "Listed"], rows: found.rows, ready: true }), foot());
};
// What the searches of the ring found (2026-12-16), in the order of the trade site; the listed times are samples.
const FS_FOUND = {
  90: { values: ["1", "28", "215"], similar: 4, count: "4 of 4", low: "Low reliability: 3 similar offers",
    note: "Median of the 3 similar offers, 0.5 to 5 div.",
    rows: [{ v: "1", k: "chaos", when: "2h ago", sus: true }, { v: "15", k: "chaos", when: "1d ago" },
      { v: "1", k: "div", when: "5h ago" }, { v: "5", k: "div", when: "3d ago", away: true }] },
  100: { values: ["2.8", "78", "594"], similar: 3, count: "3 of 3", low: "Low reliability: 2 similar offers",
    note: "Median of the 2 similar offers, 0.5 to 5 div.",
    rows: [{ v: "1", k: "chaos", when: "2h ago", sus: true }, { v: "15", k: "chaos", when: "1d ago" },
      { v: "5", k: "div", when: "3d ago", away: true }] },
};

// A pill or the slider moves at once the help, and every minimum of the windows drawn with `start`.
const fsApply = (field, p, fr) => {
  const value = field.querySelector(".app-fs-value");
  if (value) value.textContent = fsLang(fr).value(p);
  field.querySelector(".app-fs-help").textContent = fsHelp(p, fr);
  document.querySelectorAll("#sheet input[data-start]").forEach(input => {
    const start = Number(input.dataset.start);
    input.value = fsMinimum(start, p);
    const note = input.closest(".app-range").querySelector(".app-fs-note");
    if (note) note.textContent = p === 100 ? FS_TEXT.en.exact : FS_TEXT.en.note(p, start);
  });
};
document.getElementById("sheet").addEventListener("input", event => {
  const slider = event.target.closest(".app-fs-slider");
  if (slider) fsApply(slider.closest(".app-fs-field"), Number(slider.value), slider.dataset.lang === "fr");
});
document.getElementById("sheet").addEventListener("click", event => {
  const pill = event.target.closest(".app-fs-pills span");
  if (!pill) return;
  const pills = pill.parentElement;
  pills.querySelectorAll("span").forEach(other => other.classList.toggle("on", other === pill));
  fsApply(pills.closest(".app-fs-field"), Number(pill.dataset.step), pills.dataset.lang === "fr");
});

SECTIONS.unshift(["Filter start values (22y): F2 with D1 chosen, seven pills, 90 % at first, the tooltip of a field", [
  ["Chosen · F2 · seven pills, 90 % at first; click a pill: the minimums of the ring below follow, and the help line says what the value costs", fsSettings()],
  ["Chosen · the owner's Breach ring at the value of the pills; the tooltip of a field says where its number comes from", fsRingWin(90, { hover: FS_MANA_ROW })],
  ["Chosen · F2 at 100 %: the help line says what the exact values cost", fsSettings({ p: 100 })],
  ["Chosen · F2 · en français", fsSettings({ fr: true })],
  ["Chosen · D1 · 90 % at first, as before · measured: 4 offers, the estimate on 3, about 1 div", fsRingWin(90, { found: FS_FOUND[90] })],
  ["Rejected · D2 · 100 % at first · measured: 3 offers, the estimate on 2, about 2.8 div", fsRingWin(100, { found: FS_FOUND[100], hover: FS_MANA_ROW })],
  ["Rejected · F1 · a slider, its value written after it", fsSettings({ form: "slider" })],
  ["Measured too · three other test items, at 90 % and at 100 %", ssCard("The other searches of 2026-12-16", [
    "A rare helmet, by three totals: 4 offers at 90 %, 1 at 100 %.",
    "A rare bow, by its physical DPS: 551 offers at 90 %, 361 at 100 %, the 10 cheapest at 1 or 2 ex at both.",
    "A magic mace, by its elemental DPS and a total: the same 2 offers at both.",
    "On the 51 rare and magic test items, no total nor DPS stops comparing the item from 90 % down to 70 %: no estimate lost in the range of the setting.",
  ])],
]]);
