// The market (26b2): a currency as a row, unfolded in place, the categories and the search. Shared by the tabs of the
// main window (sections/market-tabs.js) and the window over the game (`over`, sections/market-over-game.js).
const MK_TEXT = {
  en: { tabs: ["Item History", "Market"], search: "Search a currency or a category", popular: "Popular", none: "No price yet",
    months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"], date: (day, month) => `${month} ${day}`, colon: ": ",
    worth: "Also worth", traded: "Exchanged", thin: count => `Low reliability: ${count || "none"} exchanged in an hour`, hourly: value => `${value}/h`,
    nothing: typed => `No currency found for “${typed}”`, unsearched: "Not searched", searching: "Searching…", unestimated: "No estimate", unidentified: "Unidentified", clear: "Clear", count: value => `${value} items`, stack: (size, price) => `Stack of ${size} · ${price} each`, wipe: "Clear history" },
  fr: { tabs: ["Historique", "Marché"], search: "Chercher une monnaie ou une catégorie", popular: "Populaire", none: "Pas encore de prix",
    months: ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."], date: (day, month) => `${day} ${month}`, colon: " : ",
    worth: "Vaut aussi", traded: "Échangés", thin: count => `Fiabilité faible : ${count || "aucun"} échangé${count > 1 ? "s" : ""} en une heure`, hourly: value => `${value}/h`,
    nothing: typed => `Aucune monnaie trouvée pour « ${typed} »`, unsearched: "Pas cherché", searching: "Recherche…", unestimated: "Pas d'estimation", unidentified: "Non identifié", clear: "Effacer", count: value => `${value} objets`, stack: (size, price) => `Pile de ${size} · ${price} l'unité`, wipe: "Vider l'historique" },
};
// Approved by the owner, 2026-12-29.
const MK_CATEGORIES_FR = { Currency: "Monnaie", Essences: "Essences", Delirium: "Délire", Breach: "Brèche", Abyss: "Abysse",
  "Atziri's Temple": "Temple d'Atziri", Fragments: "Fragments", Runes: "Runes", Ritual: "Rituel", "Soul Cores": "Noyaux d'âme", Idols: "Idoles",
  "Uncut Gems": "Gemmes brutes", Expedition: "Expédition", "Lineage Gems": "Gemmes de lignée", Conquerors: "Conquérants" };

// `days`, a price per day: the day under way has its average so far in the data, whose place the last price takes, so that
// no day has two bars. `of`, what finds the currency again (mkFind).
const mkCurrency = ([id, en, fr, value, orbKey, turned, change, units, days, others, worth]) =>
  ({ id, en, fr, of: en, volumes: MARKET_VOLUMES[en], value, orb: orbKey, turned, change, units, days: days && [...days.slice(0, -2), days.at(-1)], others, worth, back: 0 });
const MK_CATEGORIES = MARKET.map(({ name, count, rows }) => ({ name, count, rows: rows.map(mkCurrency) }));
const MK_ALL = MK_CATEGORIES.flatMap(category => category.rows);
// A currency by its name, or as it was some days ago when it was copied, "Mirror of Kalandra@1": the item history keeps the
// price, the days before it and the rest as they were at the copy (owner, 2026-12-29). The days missing from the samples
// at the start are made up.
const mkFind = key => {
  const [name, back] = key.split("@");
  const currency = MK_ALL.find(other => other.en === name);
  if (!Number(back)) return currency;
  const days = [...Array.from({ length: back }, (_, index) => currency.days[0] * (.97 - .02 * index)).reverse(), ...currency.days.slice(0, -back)];
  const share = days.at(-1) / currency.days.at(-1);
  const amount = written => parseFloat(written) * (written.endsWith("M") ? 1e6 : written.endsWith("K") ? 1e3 : 1);
  const volumes = currency.volumes && [...Array.from({ length: back }, (_, index) => currency.volumes[0] * (.97 - .02 * index)).reverse(), ...currency.volumes.slice(0, -back)];
  return { ...currency, of: key, back: Number(back), days, volumes, value: mkInOrb(currency, days.at(-1)), others: currency.others.map(([value, orbKey]) => [mkAmount(amount(value) * share), orbKey]) };
};
// Popular, not the favorites of the player: none for now, so no star either (owner, 2026-12-28).
const MK_POPULAR = ["Divine Orb", "Chaos Orb", "Exalted Orb"];

const mkOrb = key => orb(key === "c" ? "chaos" : key);
// An amount before its orb, as in the offers; turned around, "395 = 1" before it.
const mkPrice = (value, orbKey, turned) => `<span class="mk-price">${value}${turned ? " <i>= 1</i>" : ""}${mkOrb(orbKey)}</span>`;

// `key`, what a click on the row unfolds: one row at a time. No chevron, as in the item history: it is kept for the
// categories (owner, 2026-12-29).
// A price on fewer than 10 exchanges in the hour stands on too little: gray on its row, with
// its change and the last bar of its graph; once unfolded, its volume in the yellow of the warnings says why (26b2).
const mkThin = currency => currency?.units !== undefined && !/[KM]$/.test(currency.units) && Number(currency.units) < 10 ? "is-thin" : "";
// Why, in the tooltip of the row (mkTip), in the words of the price of an item.
const mkWhy = (currency, lang) => mkThin(currency) && ` data-mk-why="${MK_TEXT[lang].thin(Number(currency.units))}"`;
const mkRow = (currency, { key, open, even, lang }) => {
  const t = MK_TEXT[lang];
  const icon = currency.id ? `<img src="../../assets/exchange/${currency.id}.png" alt="">` : `<span class="mk-no-icon"></span>`;
  const sign = currency.change > 0 ? "+" : currency.change < 0 ? "−" : "";
  const price = currency.value === undefined ? `<span class="mk-price is-none">${t.none}</span>`
    : mkPrice(currency.value, currency.orb, currency.turned)
      + `<span class="mk-change ${currency.change > 0 ? "is-up" : currency.change < 0 ? "is-down" : ""}">${currency.days?.length > 1 ? `${sign}${Math.abs(currency.change)}%` : ""}</span>`;
  return `<div class="mk-row ${mkThin(currency)} ${even ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-row="${key}"${open ? "" : mkWhy(currency, lang)}>${icon}`
    + `<span class="mk-name">${currency[lang]}</span>${price}</div>`;
};

// An amount as the application writes it (src/format.rs): three digits at most, then K and M.
const mkAmount = value => {
  const [small, unit] = value >= 999500 ? [value / 1e6, "M"] : value >= 1000 ? [value / 1000, "K"] : [value, ""];
  return `${unit && small < 100 ? +small.toFixed(1) : +small.toPrecision(3)}${unit}`;
};

// What one orb is worth in Exalted Orbs, to price a stack in the orb it reads best in.
const MK_RATES = { div: 395, c: 19.36, ex: 1 };
const mkOrbAmount = (exalted, orbKey) => {
  const amount = exalted / MK_RATES[orbKey];
  return mkAmount(orbKey === "ex" && amount >= 10 ? Math.round(amount) : amount < 1 ? +amount.toFixed(2) : amount);
};
// A stack copied is worth the whole of it, as in the price block of today; under its name, the price of one, that of its graph
// and of its offers (26b4).
const mkStack = (currency, size, lang) => {
  const whole = size * parseFloat(currency.value) * MK_RATES[currency.orb];
  const best = whole >= 2 * MK_RATES.div ? "div" : whole >= MK_RATES.c ? "c" : "ex";
  return { value: mkOrbAmount(whole, best), orb: best, under: MK_TEXT[lang].stack(size, `${currency.value} ${currency.orb}`),
    others: ["div", "c", "ex"].filter(key => key !== best && whole / MK_RATES[key] >= .01).map(key => [mkOrbAmount(whole, key), key]) };
};

// The offers of a currency, made up around its price: the unit price, turned around as the row, the size of the stack, the age.
// Their rows open nothing and no link leads to the trade site: a currency is bought at the exchange of the game (26b4).
const mkOffers = (currency, lang) => {
  const fr = lang === "fr";
  const near = [.96, .98, 1, 1, 1.02, 1.03, 1.05, 1.05, 1.08, 1.1];
  const ages = ["4m", "11m", "2m", "38m", "1h", "7m", "2h", "3h", "25m", "5h"];
  const price = parseFloat(currency.value) * (/K$/.test(currency.value) ? 1000 : 1);
  return offers({ count: fr ? "10 sur 64" : "10 of 64", age: fr ? "cherché à l'instant" : "searched just now",
    columns: fr ? ["Par unité", "Pile", "Publiée"] : ["Per unit", "Stack", "Listed"],
    rows: near.map((share, index) => ({ v: currency.turned ? `${mkAmount(price / share)} <i>= 1</i>` : mkAmount(price * share), k: currency.orb === "c" ? "chaos" : currency.orb,
      stock: [12, 3, 40, 7, 1, 25, 9, 60, 2, 18][index], when: fr ? `il y a ${ages[index]}` : `${ages[index]} ago` })) }, lang);
};

// A price in the orb of the currency, turned around as its row; as in the application, Exalted Orbs have no decimals from 10.
const mkInOrb = (currency, day) => {
  const price = currency.turned ? 1 / day : day;
  return mkAmount(currency.orb === "ex" && price >= 10 ? Math.round(price) : price);
};
// The date of the day `index`: true whenever it is read, where "7 days ago" and "now" were wrong for an item copied before
// (owner, 2026-12-29). The samples end on 28 December.
const mkDate = (currency, index, lang) => {
  const date = new Date(Date.UTC(2026, 11, 28 - currency.back - (currency.days.length - 1 - index)));
  return MK_TEXT[lang].date(date.getUTCDate(), MK_TEXT[lang].months[date.getUTCMonth()]);
};
// The date and the price of a day, "Dec 22: 509 div"; the last day has its date alone, its price being on the row.
const mkDayPrice = (currency, index, lang) =>
  `${mkDate(currency, index, lang)}${MK_TEXT[lang].colon}${mkInOrb(currency, currency.days[index])}${currency.turned ? " = 1" : ""} ${currency.orb}`;

// The graph: a bar per day for 7 days, the older the fainter, the last one in the color of the change (owner, 2026-12-29).
// From 16 px for the lowest price to 92 for the highest; a price that moves by less than a tenth stays nearly flat, or 1 %
// would look as wild as 30 %. A day without a known price leaves its place empty. `still`, without the rise of the opening.
const MK_DAYS = 7;
const mkBars = (currency, still) => {
  const { days } = currency;
  const [low, high] = [Math.min(...days), Math.max(...days)];
  const span = Math.max(high - low, .1 * (high + low) / 2);
  const bars = days.map((price, index) => `<i data-mk-day="${index}"><b style="height: ${(54 + 76 * (price - (low + high) / 2) / span).toFixed(1)}px"></b></i>`);
  return `<div class="mk-bars ${mkThin(currency)} ${days.at(-1) < days[0] ? "is-down" : "is-up"} ${still ? "is-still" : ""}">${"<i></i>".repeat(MK_DAYS - days.length)}${bars.join("")}</div>`;
};
// The day under the pointer: its price takes the place of that of the first day, and what was exchanged that day the place of
// the last hour, without a tooltip nor a request (26b4).
document.addEventListener("pointerover", event => {
  const graph = event.target.closest?.(".mk-graph");
  document.querySelectorAll(".mk-graph").forEach(other => {
    const day = other === graph && event.target.closest("[data-mk-day]")?.dataset.mkDay;
    const currency = mkFind(other.dataset.mkOf);
    if (currency.days.length < 2) return;
    // The last day is under way: the row and the last hour tell it.
    const past = day && Number(day) < currency.days.length - 1;
    other.querySelector("[data-mk-past]").textContent = mkDayPrice(currency, past ? Number(day) : 0, other.dataset.mkLang);
    const units = other.closest(".mk-detail-body").querySelector("[data-mk-units]");
    const volume = past && currency.volumes?.at(Number(day) - (currency.days.length - 1));
    if (units) units.textContent = volume ? mkAmount(volume) : MK_TEXT[other.dataset.mkLang].hourly(currency.units);
    units?.classList.toggle("is-thin", !volume && Boolean(mkThin(currency)));
  });
});

// What a currency unfolds: the graph of its 7 days; at the right, its price in the other orbs and what is exchanged (owner,
// 2026-12-29); then the search of an item, or its offers once `searched`.
const mkDetail = (currency, { searched, lang, still }) => {
  const t = MK_TEXT[lang];
  const others = currency.others?.length
    ? `<div><span class="label">${t.worth}</span><span class="mk-worth">${currency.others.map(([value, key]) => mkPrice(value, key)).join("")}</span></div>` : "";
  const known = currency.value === undefined ? "" : `<div class="mk-detail-body">
      <div class="mk-graph" data-mk-of="${currency.of}" data-mk-lang="${lang}">${mkBars(currency, still)}
        <div class="mk-ends"><span data-mk-past>${currency.days.length > 1 ? mkDayPrice(currency, 0, lang) : ""}</span><span>${mkDate(currency, currency.days.length - 1, lang)}</span></div></div>
      <div class="mk-known">${others}<div><span class="label">${t.traded}</span><span class="mk-units ${mkThin(currency)}" data-mk-units>${t.hourly(currency.units)}</span></div></div>
    </div>`;
  const bottom = searched ? mkOffers(mkFind(currency.en), lang)
    : offers({ state: "idle" }, lang).replace('class="search-block"', 'class="search-block" data-mk-search');
  return `<div class="mk-detail">${known}${bottom}</div>`;
};

const mkNameOf = ({ name }, lang) => lang === "fr" ? MK_CATEGORIES_FR[name] : name;
// Currency, the most looked at, then from A to Z in the language of the player (owner, 2026-12-29).
const mkSorted = lang => {
  const [currency, ...others] = MK_CATEGORIES;
  return [currency, ...others.sort((one, other) => mkNameOf(one, lang).localeCompare(mkNameOf(other, lang), lang))];
};
const mkPlain = text => text.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/’/g, "'").toLowerCase();
// The names that start with the text, then those with a word that does, then the others, each from the most exchanged.
// After them, the currencies of each category one word of whose name starts with it, under the name of the category: no currency
// of Ritual, Abyss or Delirium has it in its own name (owner, 2026-12-29, rather than a mosaic of the categories over the game).
const mkResults = (typed, lang) => {
  const wanted = mkPlain(typed.trim());
  const rank = name => name.startsWith(wanted) ? 0 : name.split(/[^a-z0-9]+/).some(word => word.startsWith(wanted)) || name.includes(` ${wanted}`) ? 1 : 2;
  const named = MK_ALL.filter(currency => mkPlain(currency.en).includes(wanted) || mkPlain(currency.fr).includes(wanted))
    .sort((a, b) => rank(mkPlain(a[lang])) - rank(mkPlain(b[lang])) || (b.worth || 0) - (a.worth || 0));
  const starts = name => ` ${mkPlain(name)}`.includes(` ${wanted}`);
  const inside = mkSorted(lang).filter(({ name }) => starts(name) || starts(MK_CATEGORIES_FR[name]))
    .map(category => ({ label: mkNameOf(category, lang), rows: category.rows.filter(currency => !named.includes(currency)) }));
  return [{ rows: named }, ...inside].filter(({ rows }) => rows.length);
};

// The rows of a list, all of them: the double chevron is kept for the offers, where it asks the trade site for more (owner,
// 2026-12-29). `list`, its name in the keys of its rows.
// `before`, how many rows are over them.
const mkRows = (currencies, list, state, lang, before = 0) => currencies.map((currency, index) => {
  const key = `${list}/${currency.en}`;
  const open = state.row === key;
  // The backgrounds and what closes an open row are those of the item history.
  const row = mkRow(currency, { key, open, even: (before + index) % 2 === 0, lang });
  return open ? `<div class="mk-opened">${row}${mkDetail(currency, { searched: state.searched, lang, still: state.still })}<div class="mk-gap"></div></div>` : row;
}).join("");

// The title of a category: a band of the art of its mechanic comes out of the right side, its name on a plain ground (owner,
// 2026-12-29, among twelve looks). The bands are cut out of official illustrations of the game, © Grinding Gear Games
// (assets/NOTICE.md).
const mkArt = name => `<i class="mk-art" style="background-image: url(../../assets/categories/${name.toLowerCase().replace(/'/g, "").replace(/ /g, "-")}.jpg)"></i>`;
const mkHead = (category, { open, even, label }) => `<div class="mk-category ${category.name === "Popular" ? "is-popular" : even ? "is-even" : ""} ${open ? "is-open" : ""}" data-mk-category="${category.name}">${mkArt(category.name)}<span>${label}</span><em>${category.count}</em><span class="mk-chevron">${ICON.chevron(12)}</span></div>`;

// The list of the market: the results of a search, or Popular then the categories, one open at a time; over the game, the
// rows of Popular alone.
const mkList = (state, lang) => {
  const t = MK_TEXT[lang];
  if (state.prices) return moNoPrices(state, lang);
  if (state.typed.trim()) {
    const found = mkResults(state.typed, lang);
    if (!found.length) return `<div class="mk-nothing">${t.nothing(state.typed.trim())}</div>`;
    let before = 0;
    return found.map(({ label, rows }) => {
      before += rows.length;
      return (label ? `<div class="mk-from">${label}</div>` : "") + mkRows(rows, "results", state, lang, before - rows.length);
    }).join("");
  }
  if (state.over) return mkRows(MK_POPULAR.map(mkFind), "Popular", state, lang);
  const popular = { name: "Popular", count: MK_POPULAR.length, rows: MK_POPULAR.map(mkFind) };
  return [popular, ...mkSorted(lang)].map((category, index) => {
    const open = state.category === category.name;
    const head = mkHead(category, { open, even: index % 2 === 0, label: category === popular ? t.popular : mkNameOf(category, lang) });
    const rows = open ? `${mkRows(category.rows, category.name, state, lang)}<div class="mk-gap"></div>` : "";
    return `<div>${head}<div class="mk-fold">${rows}</div></div>`;
  }).join("") + `<div class="mk-room"></div>`;
};

const mkSearchField = (state, lang) => `<div class="mk-search"><label class="mk-field">${ICON.search(14)}<input data-mk-input value="${state.typed.replace(/"/g, "&quot;")}" placeholder="${MK_TEXT[lang].search}" spellcheck="false">
  <span class="mk-clear" data-mk-clear title="${MK_TEXT[lang].clear}" ${state.typed ? "" : "hidden"}>${svg(12, '<path d="M4 4l8 8M12 4l-8 8"/>')}</span></label></div>`;
