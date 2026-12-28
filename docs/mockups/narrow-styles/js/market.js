// The market (26b2): a currency as a row, unfolded in place, the categories and the search. Shared by the tabs of the
// main window (sections/market-tabs.js) and, later, the window over the game (26b3).
const MK_TEXT = {
  en: { tabs: ["Item History", "Market"], search: "Search a currency", favorites: "Favorites", none: "No price yet",
    ago: value => `7 days ago: ${value}`, now: "now", hour: value => `${value} exchanged in the last hour`, offers: "Search offers",
    nothing: typed => `No currency found for “${typed}”`, star: "Star a currency to find it here.",
    add: "Add to favorites", remove: "Remove from favorites", unsearched: "Not searched", clear: "Clear", count: value => `${value} items`, wipe: "Clear history" },
  fr: { tabs: ["Historique", "Marché"], search: "Chercher une monnaie", favorites: "Favoris", none: "Pas encore de prix",
    ago: value => `Il y a 7 jours : ${value}`, now: "maintenant", hour: value => `${value} échangés en une heure`, offers: "Chercher les offres",
    nothing: typed => `Aucune monnaie trouvée pour « ${typed} »`, star: "Marque une monnaie d'une étoile pour la retrouver ici.",
    add: "Ajouter aux favoris", remove: "Retirer des favoris", unsearched: "Pas cherché", clear: "Effacer", count: value => `${value} objets`, wipe: "Vider l'historique" },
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
const MK_FAVORITES = ["Divine Orb", "Chaos Orb", "Exalted Orb"];

const MK_STAR = size => svg(size, '<path d="M8 1.9l1.9 3.9 4.2.6-3 3 .7 4.2L8 11.6l-3.8 2 .7-4.2-3-3 4.2-.6z"/>');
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

// The curve of the days known, from its lowest to its highest price; the dot is the price of now.
const mkCurve = days => {
  const [low, high] = [Math.min(...days), Math.max(...days)];
  const y = price => 6 + 70 * (1 - (price - low) / (high - low || 1));
  const points = days.map((price, index) => `${(100 * index / (days.length - 1)).toFixed(2)} ${y(price).toFixed(2)}`);
  return `<div class="mk-curve-box"><svg class="mk-curve" viewBox="0 0 100 84" preserveAspectRatio="none" aria-hidden="true">
    <path class="mk-base" d="M0 83.5H100"/><path d="M${points.join("L")}"/></svg><span class="mk-now" style="top: ${y(days.at(-1)).toFixed(1)}px"></span></div>`;
};

const mkStar = (currency, on, lang) =>
  `<div class="mk-star ${on ? "is-on" : ""}" data-mk-star="${currency.en}" title="${MK_TEXT[lang][on ? "remove" : "add"]}">${MK_STAR(17)}</div>`;

// The offers of a currency, made up around its price: the unit price, turned around as the row, the stock, the age.
const mkOffers = (currency, on, lang) => {
  const fr = lang === "fr";
  const near = [.96, .98, 1, 1, 1.02, 1.03, 1.05, 1.05, 1.08, 1.1];
  const ages = ["4m", "11m", "2m", "38m", "1h", "7m", "2h", "3h", "25m", "5h"];
  const price = parseFloat(currency.value) * (/K$/.test(currency.value) ? 1000 : 1);
  const written = value => value >= 1000 ? `${+(value / 1000).toFixed(1)}K` : `${+value.toPrecision(3)}`;
  const block = offers({ count: fr ? "10 sur 64" : "10 of 64", age: fr ? "cherché à l'instant" : "searched just now",
    columns: fr ? ["Par unité", "Stock", "Publiée"] : ["Per unit", "Stock", "Listed"],
    rows: near.map((share, index) => ({ v: currency.turned ? `${written(price / share)} <i>= 1</i>` : written(price * share), k: currency.orb === "c" ? "chaos" : currency.orb,
      stock: [12, 3, 40, 7, 1, 25, 9, 60, 2, 18][index], when: fr ? `il y a ${ages[index]}` : `${ages[index]} ago` })) }, lang);
  return block.replace('<div class="again', `${mkStar(currency, on, lang)}<div class="again`);
};

// What a currency unfolds: `searched`, its offers under it.
const mkDetail = (currency, { searched, lang }) => {
  const t = MK_TEXT[lang];
  const on = MK_FAVORITES.includes(currency.en);
  const units = { div: "div", c: "c", ex: "ex" };
  const priced = currency.value !== undefined;
  const oldest = priced && currency.days[0];
  const past = oldest && (currency.turned ? +(1 / oldest).toPrecision(3) : oldest);
  const known = priced ? `<div class="mk-detail-body">${mkCurve(currency.days)}
      <div class="mk-ends"><span>${t.ago(currency.turned ? `${past} = 1 ${units[currency.orb]}` : `${past >= 1000 ? `${+(past / 1000).toFixed(1)}K` : past} ${units[currency.orb]}`)}</span><span>${t.now}</span></div>
      <div class="mk-facts"><span>${t.hour(currency.units)}</span><span class="mk-others">${currency.others.map(([value, key]) => mkPrice(value, key)).join("")}</span></div>
    </div>` : "";
  const bottom = searched ? mkOffers(currency, on, lang)
    : `<div class="mk-actions"><div class="mk-action" data-mk-search>${ICON.search(14)}${t.offers}</div>${mkStar(currency, on, lang)}</div>`;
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
    return mkRow(currency, { key, open, even: index % 2 === 1, lang }) + (open ? mkDetail(currency, { searched: state.searched, lang }) : "");
  }).join("");
  return rows + (currencies.length > shown.length ? `<div class="more mk-more" data-mk-more>${ICON.downDouble(16)}</div>` : "");
};

// The list of the market: the results of a search, or Favorites then the categories, one open at a time.
const mkList = (state, lang) => {
  const t = MK_TEXT[lang];
  if (state.typed.trim()) {
    const found = mkResults(state.typed, lang);
    return found.length ? mkRows(found, "results", state, lang) : `<div class="mk-nothing">${t.nothing(state.typed.trim())}</div>`;
  }
  const favorites = { name: "Favorites", count: MK_FAVORITES.length, rows: MK_FAVORITES.map(mkFind) };
  return [favorites, ...MK_CATEGORIES].map(category => {
    const open = state.category === category.name;
    const label = category === favorites ? t.favorites : lang === "fr" ? MK_CATEGORIES_FR[category.name] : category.name;
    const head = `<div class="mk-category ${open ? "is-open" : ""}" data-mk-category="${category.name}"><span>${label}</span><em>${category.count}</em><span class="mk-chevron">${ICON.chevron(12)}</span></div>`;
    if (!open) return head;
    const rows = category.rows.length ? mkRows(category.rows, category.name, state, lang) : `<div class="mk-hint">${t.star}</div>`;
    return `<div>${head}${rows}<div class="mk-gap"></div></div>`;
  }).join("");
};

const mkSearchField = (state, lang) => `<div class="mk-search"><label class="mk-field">${ICON.search(14)}<input data-mk-input value="${state.typed.replace(/"/g, "&quot;")}" placeholder="${MK_TEXT[lang].search}" spellcheck="false">
  <span class="mk-clear" data-mk-clear title="${MK_TEXT[lang].clear}" ${state.typed ? "" : "hidden"}>${svg(12, '<path d="M4 4l8 8M12 4l-8 8"/>')}</span></label></div>`;
