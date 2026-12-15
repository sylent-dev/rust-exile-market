// Section Offers by rarity (22w, owner, 2026-12-13, while playing the league of 1.0): the offers of a normal, magic
// or rare item come mixed, the search asking for any item of the base that isn't unique, and the row of an offer
// doesn't tell its rarity, which only the color of the name in its tooltip does.
// Measured on 2026-12-15 (docs/trade-site-usage.md): of the 5,708 offers of a bow base, 162 are normal, 535 magic
// and 5,010 rare; its 10 cheapest are 8 rare and 2 magic, the first normal one the 24th. Of a ring base, the 10
// cheapest are 5 magic, 3 normal and 2 rare: no rarity is the cheapest everywhere. The counts and the order of the
// rarities below are those of the bow; the prices are sample values, none was read.
// Three leads, which may combine:
// A. a filter Rarity in the group Item, one search for the rarity chosen: A1, a checkbox as the base (the rarity
//    of the copied item, or any); A2, a choice among four (any, normal, magic, rare).
// B. the list in three parts, the cheapest offers of each rarity: three searches a click.
// C. the rarity of each offer told in its row, the search as today, no request more: C1, a bar on the left edge
//    of the row, in the color of the rarity; C2, a column of its own, the word in that color.
// To decide with them: the rarity searched at first, any as today or that of the copied item.

const RB_TEXT = {
  en: { names: { normal: "Normal", magic: "Magic", rare: "Rare" }, any: "Any", column: "Rarity", label: "Rarity:",
    searched: "Rarity searched: any", columns: ["Price", "ilvl", "Listed"], currency: "Exalted Orb",
    median: "Median of the 5 cheapest similar offers." },
  fr: { names: { normal: "Normal", magic: "Magique", rare: "Rare" }, any: "Toutes", column: "Rareté", label: "Rareté :",
    searched: "Rareté cherchée : toutes", columns: ["Prix", "Niv.", "Publiée"], currency: "Orbe exalté",
    median: "Médiane des 5 offres similaires les moins chères." },
};
// The copied item: the normal helmet of the item filters (13h), ilvl 81.
const RB_LEVEL = 81;
const RB_CROWN_FR = { ...CROWN, name: "Couronne divine supérieure", cls: "Casques", props: [["Armure", "174"], ["Bouclier d'énergie", "60"]],
  req: "Niveau requis 75 · 67 For · 67 Int", tags: ["Q 9%", "1 châsse", "niv. 81"], statsLabel: "Statistiques (0)", filters: "3 filtres",
  tradeLabel: "Voir sur l'échange", tradeTitle: "Ouvrir la recherche sur le site d'échange" };
const RB_CROWN_FILTERS_FR = [
  { group: "Objet", min: true },
  { mod: "Base : Couronne divine", check: true },
  { mod: "Niveau de l'objet : 81", check: true, min: 81 },
  { mod: "Châsses : 1", check: true, min: 1 },
  { mod: "Qualité : 9%", check: false, min: 9 },
];

// The offers of the base, each `[amount in Exalted Orbs, listed, rarity, item level]`; `away`, its seller away.
const rbRows = (list, lang = "en") => list.map(([v, when, rarity, level, away]) => ({
  v, k: "ex", name: RB_TEXT[lang].currency, when: lang === "fr" ? `il y a ${when.replace("d", "j")}` : `${when} ago`, rarity, level, away }));
// Any rarity, as today: the cheapest offers in the order the measure found for a bow, two magic then rare ones.
const RB_MIXED = [["1", "3h", "magic", 82], ["1", "1d", "magic", 79], ["1", "40min", "rare", 81], ["2", "5h", "rare", 84, true],
  ["2", "2d", "rare", 75], ["3", "2h", "rare", 81], ["5", "6h", "rare", 83]];
// The normal ones alone.
const RB_NORMAL = [["5", "1h", "normal", 81], ["6", "2d", "normal", 82], ["8", "30min", "normal", 84], ["8", "4h", "normal", 79, true],
  ["10", "1d", "normal", 82], ["12", "3h", "normal", 83], ["15", "5d", "normal", 81]];
// The three cheapest of each rarity (B).
const RB_PARTS = { normal: [RB_NORMAL.slice(0, 3), "162"], magic: [[RB_MIXED[0], RB_MIXED[1], ["2", "7h", "magic", 81]], "535"],
  rare: [RB_MIXED.slice(2, 5), "5010"] };
const RB_PRICE = { mixed: ["0.003", "0.03", "1"], normal: ["0.02", "0.2", "8"] };

// The offers block of `rows`, each with its level (22v); `form`, how a row tells its rarity: "none" as today, "bar"
// (C1) or "word" (C2).
const rbBlock = (rows, { form = "none", count, lang = "en" }) => {
  const text = RB_TEXT[lang];
  const level = r => ilColumnLevel(r.level, RB_LEVEL);
  const pair = (word, number) => `<span class="app-rb-pair">${word}${number}</span>`;
  const words = form === "word";
  const columns = words ? [text.columns[0], pair(`<span>${text.column}</span>`, `<span>${text.columns[1]}</span>`), text.columns[2]] : text.columns;
  const head = lang === "fr" ? { count: `10 sur ${count}`, age: "recherche il y a 2min" } : { count: `10 of ${count}` };
  const html = offers({ ...head, columns, rows: rows.map(r => ({ ...r, cls: `${r.cls || ""} app-rb-${r.rarity}`,
    stock: words ? pair(`<span class="app-rb-word">${text.names[r.rarity]}</span>`, level(r)) : level(r) })) }, lang);
  const cls = { none: "", bar: " app-rb-bars", word: " app-rb-words" }[form];
  return html.replace('class="offers three"', `class="offers three app-ilvl${cls}"`);
};
// B: the three parts under their titles, three offers each.
const rbPartsBlock = () => {
  const rows = Object.entries(RB_PARTS).flatMap(([rarity, [list, count]]) => rbRows(list).map((r, i) => ({ ...r, cls: i % 2 ? "is-alt" : "",
    before: i ? "" : `<div class="app-rb-part"><span class="rarity-${rarity}">${RB_TEXT.en.names[rarity]}</span><span>3 of ${count}</span></div>` })));
  return rbBlock(rows, { count: "5708" }).replace('class="offers three app-ilvl"', 'class="offers three app-ilvl app-rb-parts"').replace("10 of 5708", "9 of 5708");
};

// The filter of the rarity of the copied item, a row of the group Item after the base (A1): checked, its rarity
// alone; unchecked, any rarity, told in faint under it as the class searched of a base unchecked (13j3).
const rbCheckRow = (checked, lang = "en") => {
  const text = RB_TEXT[lang];
  const row = `${text.label} <span class="rarity-normal">${text.names.normal}</span>`;
  return { mod: checked ? row : `${row}<br><span class="app-sub">${text.searched}</span>`, check: checked };
};
// A2: the rarity searched chosen among four, the pills live under the pointer.
const rbChoiceRow = chosen => ({ cls: "app-rb-choice", plain: "Rarity", counted: chosen !== "any", mod: `Rarity<span class="app-rb-segmented">${
  [["any", RB_TEXT.en.any], ...Object.entries(RB_TEXT.en.names)].map(([key, name]) => `<span class="${key === chosen ? "on" : ""}">${name}</span>`).join("")}</span>` });
document.getElementById("sheet").addEventListener("click", event => {
  const pill = event.target.closest(".app-rb-segmented span");
  if (!pill) return;
  pill.parentElement.querySelectorAll("span").forEach(other => other.classList.toggle("on", other === pill));
});

// The window of the crown: `row`, the filter of the rarity in its group Item, unfolded then; `searched`, the offers
// found ("mixed" or "normal"); `form`, how their rows tell their rarity.
const rbWin = ({ row, searched = "mixed", form = "none", lang = "en", block }) => {
  const fr = lang === "fr";
  const filters = fr ? RB_CROWN_FILTERS_FR : CROWN_FILTERS;
  const crown = fr ? RB_CROWN_FR : CROWN;
  const counted = 3 + (row && (row.check || row.counted) ? 1 : 0);
  const shown = row ? { ...crown, filters: fr ? `${counted} filtres` : `${counted} filters`, stats: [...filters.slice(0, 2), row, ...filters.slice(2)] } : crown;
  const count = searched === "normal" ? "162" : "5708";
  const rows = rbRows(searched === "normal" ? RB_NORMAL : RB_MIXED, lang);
  return win(topBar(), item(shown, Boolean(row)),
    price({ estimate: true, values: RB_PRICE[searched], offers: fr ? `${count} similaires` : `${count} similar`, note: RB_TEXT[lang].median }, lang),
    block || rbBlock(rows, { form, count, lang }), foot(fr ? "poe2scout il y a 12min · GGG trade il y a 2min" : undefined));
};

SECTIONS.unshift(["Offers by rarity (22w): three leads to choose from, and the rarity searched at first", [
  ["Today · a normal helmet: its cheapest offers are magic and rare ones, as measured, and no row tells it", rbWin({})],
  ["Lead C1 · the rarity of each offer told by a bar on the left of its row, in its color; the search as today, no request more", rbWin({ form: "bar" })],
  ["Lead C2 · a column of its own, the word in the color of the rarity; the name of the currency has less room", rbWin({ form: "word" })],
  ["Lead C2 · en français, « Magique » the longest word", rbWin({ form: "word", lang: "fr" })],
  ["Lead A1 · a checkbox in the group Item, as the base: checked, the normal ones alone (sample prices, none measured)", rbWin({ row: rbCheckRow(true), searched: "normal" })],
  ["Lead A1 · unchecked: any rarity, as today, told in faint under it", rbWin({ row: rbCheckRow(false) })],
  ["Lead A2 · a choice among four, to search another rarity than that of the copied item too; click the pills", rbWin({ row: rbChoiceRow("normal"), searched: "normal" })],
  ["Lead B · the list in three parts: three searches a click, 10 items per 5 minutes where the limits allow 30", rbWin({ block: rbPartsBlock() })],
  ["Claude Code's advice · A1 with C1 · the filter unchecked, the bars tell what came", rbWin({ row: rbCheckRow(false), form: "bar" })],
  ["Claude Code's advice · A1 with C1 · checked at first for a normal item, whose offers are then all normal", rbWin({ row: rbCheckRow(true), searched: "normal", form: "bar" })],
  ["Claude Code's advice · A1 with C1 · en français", rbWin({ row: rbCheckRow(false, "fr"), form: "bar", lang: "fr" })],
]]);
