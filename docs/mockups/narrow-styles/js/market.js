// The market (26b2): a currency as a row, unfolded in place, the categories and the search. Shared by the tabs of the
// main window (sections/market-tabs.js) and, later, the window over the game (26b3).
const MK_TEXT = {
  en: { tabs: ["Item History", "Market"], search: "Search a currency", popular: "Popular", none: "No price yet",
    ago: value => `7 days ago: ${value}`, now: "now", hour: value => `${value} exchanged in the last hour`,
    nothing: typed => `No currency found for “${typed}”`, unsearched: "Not searched", clear: "Clear", count: value => `${value} items`, wipe: "Clear history" },
  fr: { tabs: ["Historique", "Marché"], search: "Chercher une monnaie", popular: "Populaire", none: "Pas encore de prix",
    ago: value => `Il y a 7 jours : ${value}`, now: "maintenant", hour: value => `${value} échangés en une heure`,
    nothing: typed => `Aucune monnaie trouvée pour « ${typed} »`, unsearched: "Pas cherché", clear: "Effacer", count: value => `${value} objets`, wipe: "Vider l'historique" },
};
// Provisional: the owner reads the names of the game later.
const MK_CATEGORIES_FR = { Currency: "Monnaie", Essences: "Essences", Delirium: "Délire", Breach: "Brèche", Abyss: "Abysse",
  "Atziri's Temple": "Temple d'Atziri", Fragments: "Fragments", Runes: "Runes", Ritual: "Rituel", "Soul Cores": "Noyaux d'âme", Idols: "Idoles",
  "Uncut Gems": "Gemmes brutes", Expedition: "Expédition", "Lineage Gems": "Gemmes de lignée", Conquerors: "Conquérants" };

const mkCurrency = ([id, en, fr, value, orbKey, turned, change, units, days, others, worth]) =>
  ({ id, en, fr, value, orb: orbKey, turned, change, units, days, others, worth });
const MK_CATEGORIES = MARKET.map(({ name, count, rows }) => ({ name, count, rows: rows.map(mkCurrency) }));
const MK_ALL = MK_CATEGORIES.flatMap(category => category.rows);
const mkFind = name => MK_ALL.find(currency => currency.en === name);
// Popular, not the favorites of the player: none for now, so no star either (owner, 2026-12-28).
const MK_POPULAR = ["Divine Orb", "Chaos Orb", "Exalted Orb"];

const mkOrb = key => orb(key === "c" ? "chaos" : key);
// An amount before its orb, as in the offers; turned around, "395 = 1" before it.
const mkPrice = (value, orbKey, turned) => `<span class="mk-price">${value}${turned ? " <i>= 1</i>" : ""}${mkOrb(orbKey)}</span>`;

// `key`, what a click on the row unfolds: one row at a time.
const mkRow = (currency, { key, open, even, lang }) => {
  const t = MK_TEXT[lang];
  const icon = currency.id ? `<img src="../../assets/exchange/${currency.id}.png" alt="">` : `<span class="mk-no-icon"></span>`;
  const sign = currency.change > 0 ? "+" : currency.change < 0 ? "−" : "";
  const price = currency.value === undefined ? `<span class="mk-price is-none">${t.none}</span>`
    : mkPrice(currency.value, currency.orb, currency.turned)
      + `<span class="mk-change ${currency.change > 0 ? "is-up" : currency.change < 0 ? "is-down" : ""}">${sign}${Math.abs(currency.change)}%</span>`;
  return `<div class="mk-row ${even ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-row="${key}" title="${currency[lang]}">${icon}`
    + `<span class="mk-name">${currency[lang]}</span>${price}<span class="mk-chevron">${ICON.chevron(12)}</span></div>`;
};

const mkAmount = value => value >= 1000 ? `${+(value / 1000).toFixed(1)}K` : `${+value.toPrecision(3)}`;

// A smooth line through every point, in cubic Bézier curves whose slopes never go past the days (monotone, Fritsch and
// Carlson): no peak nor hollow that the prices didn't have.
const mkSmooth = points => {
  const slopes = points.slice(1).map(([x, y], index) => (y - points[index][1]) / (x - points[index][0]));
  const tangents = points.map((_, index) => {
    const [before, after] = [slopes[index - 1], slopes[index]];
    if (before === undefined || after === undefined) return before ?? after;
    return before * after <= 0 ? 0 : 2 * before * after / (before + after);
  });
  const at = (x, y) => `${x.toFixed(2)} ${y.toFixed(2)}`;
  return `M${at(...points[0])}` + points.slice(1).map(([x, y], index) => {
    const [fromX, fromY] = points[index];
    const third = (x - fromX) / 3;
    return `C${at(fromX + third, fromY + third * tangents[index])} ${at(x - third, y - third * tangents[index + 1])} ${at(x, y)}`;
  }).join("");
};

// The curve of the days known, from the lowest to the highest price; the dot is the price of now. Its look is open
// (`look`, 26b2): "soft", white over a shade that fades; "trend", the same in the green or the red of the change;
// "marks", the highest and the lowest prices written on it.
let mkCurves = 0;
const mkCurve = (currency, look = "trend") => {
  const { days, turned } = currency;
  const [low, high] = [Math.min(...days), Math.max(...days)];
  const [top, bottom] = look === "marks" ? [22, 74] : [8, 74];
  const points = days.map((price, index) => [100 * index / (days.length - 1), top + (bottom - top) * (1 - (price - low) / (high - low || 1))]);
  const line = mkSmooth(points);
  const fade = `mk-fade-${mkCurves += 1}`;
  const kind = look !== "trend" || days.at(-1) === days[0] ? "" : days.at(-1) > days[0] ? "is-up" : "is-down";
  const mark = (price, side) => {
    const [x, y] = points[days.indexOf(price)];
    const shift = x < 8 ? 0 : x > 92 ? -100 : -50;
    return `<i class="mk-dot" style="left: ${x}%; top: ${y.toFixed(1)}px"></i>
      <span class="mk-mark" style="left: ${x}%; top: ${(y + (side === "high" ? -20 : 7)).toFixed(1)}px; transform: translateX(${shift}%)">${mkAmount(turned ? 1 / price : price)}</span>`;
  };
  return `<div class="mk-curve-box ${kind}"><svg class="mk-curve" viewBox="0 0 100 96" preserveAspectRatio="none" aria-hidden="true">
    <defs><linearGradient id="${fade}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="currentColor" stop-opacity=".26"/><stop offset="1" stop-color="currentColor" stop-opacity="0"/></linearGradient></defs>
    <path class="mk-shade" fill="url(#${fade})" d="${line}L100 96L0 96Z"/><path class="mk-line" d="${line}"/></svg>
    ${look === "marks" && high > low ? mark(high, "high") + mark(low, "low") : ""}<span class="mk-now" style="top: ${points.at(-1)[1].toFixed(1)}px"></span></div>`;
};

// The offers of a currency, made up around its price: the unit price, turned around as the row, the stock, the age.
const mkOffers = (currency, lang) => {
  const fr = lang === "fr";
  const near = [.96, .98, 1, 1, 1.02, 1.03, 1.05, 1.05, 1.08, 1.1];
  const ages = ["4m", "11m", "2m", "38m", "1h", "7m", "2h", "3h", "25m", "5h"];
  const price = parseFloat(currency.value) * (/K$/.test(currency.value) ? 1000 : 1);
  return offers({ count: fr ? "10 sur 64" : "10 of 64", age: fr ? "cherché à l'instant" : "searched just now",
    columns: fr ? ["Par unité", "Stock", "Publiée"] : ["Per unit", "Stock", "Listed"],
    rows: near.map((share, index) => ({ v: currency.turned ? `${mkAmount(price / share)} <i>= 1</i>` : mkAmount(price * share), k: currency.orb === "c" ? "chaos" : currency.orb,
      stock: [12, 3, 40, 7, 1, 25, 9, 60, 2, 18][index], when: fr ? `il y a ${ages[index]}` : `${ages[index]} ago` })) }, lang);
};

// What a currency unfolds: `searched`, its offers under it. The search is that of an item (owner, 2026-12-28).
const mkDetail = (currency, { searched, lang, look }) => {
  const t = MK_TEXT[lang];
  const units = { div: "div", c: "c", ex: "ex" };
  const priced = currency.value !== undefined;
  const oldest = priced && currency.days[0];
  const past = oldest && mkAmount(currency.turned ? 1 / oldest : oldest);
  const known = priced ? `<div class="mk-detail-body">${mkCurve(currency, look)}
      <div class="mk-ends"><span>${t.ago(currency.turned ? `${past} = 1 ${units[currency.orb]}` : `${past} ${units[currency.orb]}`)}</span><span>${t.now}</span></div>
      <div class="mk-facts"><span>${t.hour(currency.units)}</span><span class="mk-others">${currency.others.map(([value, key]) => mkPrice(value, key)).join("")}</span></div>
    </div>` : "";
  const bottom = searched ? mkOffers(currency, lang)
    : offers({ state: "idle" }, lang).replace('class="search-block"', 'class="search-block" data-mk-search');
  return `<div class="mk-detail">${known}${bottom}</div>`;
};

const mkPlain = text => text.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/’/g, "'").toLowerCase();
// The names that start with the text, then those with a word that does, then the others, each from the most exchanged.
const mkResults = (typed, lang) => {
  const wanted = mkPlain(typed.trim());
  const rank = name => name.startsWith(wanted) ? 0 : name.split(/[^a-z0-9]+/).some(word => word.startsWith(wanted)) || name.includes(` ${wanted}`) ? 1 : 2;
  return MK_ALL.filter(currency => mkPlain(currency.en).includes(wanted) || mkPlain(currency.fr).includes(wanted))
    .sort((a, b) => rank(mkPlain(a[lang])) - rank(mkPlain(b[lang])) || (b.worth || 0) - (a.worth || 0));
};

// The rows of a list, ten by ten; `list`, its name in the keys of its rows.
const mkRows = (currencies, list, state, lang) => {
  const shown = currencies.slice(0, state.shown || 10);
  const rows = shown.map((currency, index) => {
    const key = `${list}/${currency.en}`;
    const open = state.row === key;
    return mkRow(currency, { key, open, even: index % 2 === 1, lang }) + (open ? mkDetail(currency, { searched: state.searched, lang, look: state.look }) : "");
  }).join("");
  return rows + (currencies.length > shown.length ? `<div class="more mk-more" data-mk-more>${ICON.downDouble(16)}</div>` : "");
};

// The list of the market: the results of a search, or Popular then the categories, one open at a time.
const mkList = (state, lang) => {
  const t = MK_TEXT[lang];
  if (state.typed.trim()) {
    const found = mkResults(state.typed, lang);
    return found.length ? mkRows(found, "results", state, lang) : `<div class="mk-nothing">${t.nothing(state.typed.trim())}</div>`;
  }
  const popular = { name: "Popular", count: MK_POPULAR.length, rows: MK_POPULAR.map(mkFind) };
  return [popular, ...MK_CATEGORIES].map(category => {
    const open = state.category === category.name;
    const label = category === popular ? t.popular : lang === "fr" ? MK_CATEGORIES_FR[category.name] : category.name;
    const head = `<div class="mk-category ${open ? "is-open" : ""}" data-mk-category="${category.name}"><span>${label}</span><em>${category.count}</em><span class="mk-chevron">${ICON.chevron(12)}</span></div>`;
    if (!open) return head;
    const rows = mkRows(category.rows, category.name, state, lang);
    return `<div>${head}${rows}<div class="mk-gap"></div></div>`;
  }).join("");
};

const mkSearchField = (state, lang) => `<div class="mk-search"><label class="mk-field">${ICON.search(14)}<input data-mk-input value="${state.typed.replace(/"/g, "&quot;")}" placeholder="${MK_TEXT[lang].search}" spellcheck="false">
  <span class="mk-clear" data-mk-clear title="${MK_TEXT[lang].clear}" ${state.typed ? "" : "hidden"}>${svg(12, '<path d="M4 4l8 8M12 4l-8 8"/>')}</span></label></div>`;
