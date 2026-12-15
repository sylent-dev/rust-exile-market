// Section Offers by rarity (22w, owner, 2026-12-13, while playing the league of 1.0): the offers of a normal, magic
// or rare item came mixed, the search asking for any item of the base that isn't unique, and the row of an offer
// didn't tell its rarity, which only the color of the name in its tooltip did.
// Measured on 2026-12-15 (docs/trade-site-usage.md): of the 5,708 offers of a bow base, 162 are normal, 535 magic
// and 5,010 rare; its 10 cheapest are 8 rare and 2 magic, the first normal one the 24th. Of a ring base, the 10
// cheapest are 5 magic, 3 normal and 2 rare: no rarity is the cheapest everywhere. The counts and the order of the
// rarities below are those of the bow; the prices are sample values, none was read.
// Chosen (owner, 2026-12-15), A1 with C1:
// A1. a filter of the rarity in the group Item, a checkbox after the base: "Rarity: Normal", the name in the
//     color of the rarity. Checked at first on every normal, magic or rare item: the offers of its rarity alone.
//     Unchecked: any rarity that isn't unique, as before, with no line under the box, which says it.
// C1. the rarity of each offer told by a bar on the left edge of its row, in the color of the rarity; the search
//     sends no request more.
// Rejected: A2, a choice among four (any, normal, magic, rare); B, the list in three parts, the cheapest offers
// of each rarity, three searches a click; C2, a column of its own with the word in the color of the rarity; the
// line "Rarity searched: any" under the unchecked box; the box checked at first on a normal item only (Claude
// Code's advice).

const RB_TEXT = {
  en: { names: { normal: "Normal", magic: "Magic", rare: "Rare" }, any: "Any", column: "Rarity", label: "Rarity:",
    searched: "Rarity searched: any", columns: ["Price", "ilvl", "Listed"], currency: "Exalted Orb",
    median: "Median of the 5 cheapest similar offers." },
  fr: { names: { normal: "Normal", magic: "Magique", rare: "Rare" }, any: "Toutes", column: "Rareté", label: "Rareté :",
    searched: "Rareté cherchée : toutes", columns: ["Prix", "Niv.", "Publiée"], currency: "Orbe exalté",
    median: "Médiane des 5 offres similaires les moins chères." },
};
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
// The rare ones alone, of the rare jacket with its filters.
const RB_RARE = [["1", "2h", "rare", 46], ["1", "1d", "rare", 45], ["2", "30min", "rare", 52], ["2", "4h", "rare", 44, true],
  ["3", "1d", "rare", 47], ["3", "3h", "rare", 45], ["5", "6h", "rare", 49]];
// What a search found: its offers, their count and the estimate (sample values).
const RB_FOUND = {
  mixed: { rows: RB_MIXED, count: "5708", price: ["0.003", "0.03", "1"] },
  normal: { rows: RB_NORMAL, count: "162", price: ["0.02", "0.2", "8"] },
  rare: { rows: RB_RARE, count: "37", price: ["0.006", "0.06", "2"] },
};
// The copied items, of the item filters (13h): a normal helmet, ilvl 81, and a rare jacket, ilvl 45; `counted`,
// their filters checked before that of the rarity.
const RB_ITEMS = {
  crown: { en: [CROWN, CROWN_FILTERS], fr: [RB_CROWN_FR, RB_CROWN_FILTERS_FR], rarity: "normal", level: 81, counted: 3 },
  jacket: { en: [JACKET, jacketFilters()], rarity: "rare", level: 45, counted: 4 },
};

// The offers block of `rows`, each with its level (22v) next to the `level` of the copied item; `form`, how a row
// tells its rarity: "none" as before, "bar" (C1) or "word" (C2).
const rbBlock = (rows, { form = "none", count, lang = "en", level: copied = RB_ITEMS.crown.level }) => {
  const text = RB_TEXT[lang];
  const level = r => ilColumnLevel(r.level, copied);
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
// alone; unchecked, any rarity. `note`, the line rejected under the unchecked box, in faint as the class searched
// of a base unchecked (13j3).
const rbCheckRow = (checked, { lang = "en", rarity = "normal", note = false } = {}) => {
  const text = RB_TEXT[lang];
  const row = `${text.label} <span class="rarity-${rarity}">${text.names[rarity]}</span>`;
  return { mod: note ? `${row}<br><span class="app-sub">${text.searched}</span>` : row, check: checked };
};
// A2: the rarity searched chosen among four, the pills live under the pointer.
const rbChoiceRow = chosen => ({ cls: "app-rb-choice", plain: "Rarity", counted: chosen !== "any", mod: `Rarity<span class="app-rb-segmented">${
  [["any", RB_TEXT.en.any], ...Object.entries(RB_TEXT.en.names)].map(([key, name]) => `<span class="${key === chosen ? "on" : ""}">${name}</span>`).join("")}</span>` });
document.getElementById("sheet").addEventListener("click", event => {
  const pill = event.target.closest(".app-rb-segmented span");
  if (!pill) return;
  pill.parentElement.querySelectorAll("span").forEach(other => other.classList.toggle("on", other === pill));
});

// The window of the item `copied`: `row`, the filter of the rarity in its group Item, unfolded then; `searched`,
// the offers found ("mixed", "normal" or "rare"); `form`, how their rows tell their rarity.
const rbWin = ({ copied = "crown", row, searched = "mixed", form = "none", lang = "en", block }) => {
  const fr = lang === "fr";
  const { level, counted: before } = RB_ITEMS[copied];
  const [shownItem, filters] = RB_ITEMS[copied][lang];
  const counted = before + (row && (row.check || row.counted) ? 1 : 0);
  const shown = row ? { ...shownItem, filters: fr ? `${counted} filtres` : `${counted} filters`, stats: [...filters.slice(0, 2), row, ...filters.slice(2)] } : shownItem;
  const found = RB_FOUND[searched];
  return win(topBar(), item(shown, Boolean(row)),
    price({ estimate: true, values: found.price, offers: fr ? `${found.count} similaires` : `${found.count} similar`, note: RB_TEXT[lang].median }, lang),
    block || rbBlock(rbRows(found.rows, lang), { form, count: found.count, lang, level }), foot(fr ? "poe2scout il y a 12min · GGG trade il y a 2min" : undefined));
};

SECTIONS.unshift(["Offers by rarity (22w): A1 with C1 chosen, the rarity of the item checked at first, a bar on each row", [
  ["Chosen · A1 with C1 · a normal helmet: its rarity checked at first, its offers all normal (sample prices, none measured)", rbWin({ row: rbCheckRow(true), searched: "normal", form: "bar" })],
  ["Chosen · unchecked: any rarity, as before; the bars tell what came, no line under the box", rbWin({ row: rbCheckRow(false), form: "bar" })],
  ["Chosen · a rare item: its rarity checked at first too, its offers all rare", rbWin({ copied: "jacket", row: rbCheckRow(true, { rarity: "rare" }), searched: "rare", form: "bar" })],
  ["Chosen · en français", rbWin({ row: rbCheckRow(true, { lang: "fr" }), searched: "normal", form: "bar", lang: "fr" })],
  ["Before · a normal helmet: its cheapest offers were magic and rare ones, as measured, and no row told it", rbWin({})],
  ["Rejected · a line under the unchecked box, \"Rarity searched: any\": the box says it", rbWin({ row: rbCheckRow(false, { note: true }), form: "bar" })],
  ["Rejected · C2 · a column of its own, the word in the color of the rarity; the name of the currency has less room", rbWin({ form: "word" })],
  ["Rejected · C2 · en français, « Magique » the longest word", rbWin({ form: "word", lang: "fr" })],
  ["Rejected · A2 · a choice among four, to search another rarity than that of the copied item too; click the pills", rbWin({ row: rbChoiceRow("normal"), searched: "normal" })],
  ["Rejected · B · the list in three parts: three searches a click, 10 items per 5 minutes where the limits allow 30", rbWin({ block: rbPartsBlock() })],
]]);
