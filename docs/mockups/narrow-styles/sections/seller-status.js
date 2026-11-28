// Section Seller status (22s, issue #280): the searches ask the trade site for the sellers in person and online
// alone (`online`), and leave out every offer of instant buyout, bought at once from the trade site even while its
// seller is offline. Measured on 2026-11-28 in Forbidden Rites (docs/trade-site-usage.md): 13 Tabula Rasa in person
// online against 499 of instant buyout, 8 Headhunters against 3,789; the cheapest Headhunter in person was a bait
// at 1 div, the instant ones from 11 div. So the default changes for every player: the instant buyout and in person
// (`available`).
// An offer of instant buyout has no seller status (the trade site gives none), and its whisper is no use: it is
// bought on the trade site, signed in, which the application never is.
// Owner, 2026-11-28: S1 agreed (a setting of the sellers searched, three choices), under Search; D for the titles
// of the groups of the settings ("the most readable"); next to an offer of instant buyout, a button to the trade
// site rather than the whole list of Check on trade at the top, not a purchase: the player buys there. Open: the
// mark in the list (A, a bolt in place of the dot, its name under the pointer; B, no mark; C, the word "Instant"
// before the time) and the color of the bolt (white by default, the recommendation: gray read as disabled; yellow,
// the owner's idea, is also the color of a seller away and of a warning); the bottom of the tooltip (Buy a or b).
// Two controls of the header apply to every window at once: the color of the bolt, and the titles of the groups.
VARIANTS.bolt = { label: "Bolt (22s)", options: { gray: "Gray", white: "White", yellow: "Yellow", cyan: "Cyan" }, fallback: "cyan" };
VARIANTS.groups = { label: "Setting groups (22s)", options: { today: "Today", white: "A · White", line: "B · Line above",
  rule: "C · Line after", both: "D · White, line above" }, fallback: "both" };
for (const key of ["bolt", "groups"]) chosen[key] = params.get(key) in VARIANTS[key].options ? params.get(key) : VARIANTS[key].fallback;

const SS_BOLT = size => `<svg class="ico app-bolt" width="${size}" height="${size}" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M9.4 1 3 9.3h4.4L6.5 15 13 6.6H8.6z"/></svg>`;

const SS_TEXT = {
  en: { label: "Sellers", options: ["Instant buyout and in person", "Instant buyout", "In person"],
    help: "An offer of instant buyout is a real price, even with its seller offline.", instant: "Instant buyout",
    word: "Instant", search: "Search", offers: "Offers" },
  fr: { label: "Vendeurs", options: ["Achat immédiat et en personne", "Achat immédiat", "En personne"],
    help: "Une offre à achat immédiat est un vrai prix, même vendeur hors ligne.", instant: "Achat immédiat",
    word: "Immédiat", search: "Recherche", offers: "Offres" },
};

// The mark of an offer of instant buyout in the list, by lead; `tip` shows its name as under the pointer (A).
const ssMark = (lead, lang = "en", tip = false) => {
  const t = SS_TEXT[lang];
  if (lead === "b") return `<i class="online app-no-dot"></i>`;
  if (lead === "c") return `<span class="app-instant-word">${t.word} ·</span> `;
  return `<span class="app-bolt-mark ${tip ? "is-hovered" : ""}">${SS_BOLT(10)}<span class="app-tip">${t.instant}</span></span>`;
};

// The offers of a Headhunter for each choice of the setting, as measured: mostly instant buyout, a bait in person
// first. `seller` "both" (the default), "instant" or "person"; `lead` the mark; `tipRow` the row whose bolt is under
// the pointer.
const SS_WHEN = { en: ["2h ago", "3h ago", "3h ago", "40min ago", "1d ago", "1d ago"],
  fr: ["il y a 2h", "il y a 3h", "il y a 3h", "il y a 40min", "il y a 1j", "il y a 1j"] };
const ssRows = (seller, lead, lang, tipRow) => {
  const when = SS_WHEN[lang];
  const instant = (v, i) => ({ v, k: "div", when: when[i], mark: ssMark(lead, lang, i === tipRow) });
  if (seller === "person") return HH_OFFERS.rows;
  if (seller === "instant") return ["11", "11", "11", "12", "12", "12"].map((v, i) => instant(v, i));
  return [
    { v: "6", k: "ex", when: when[0], sus: true },
    instant("8", 1), instant("10", 2),
    { v: "11", k: "div", when: when[3], away: true },
    instant("11", 4), instant("12", 5),
  ];
};
const SS_COUNT = { both: { en: "10 of 3,797", fr: "10 sur 3 797" }, instant: { en: "10 of 3,789", fr: "10 sur 3 789" },
  person: { en: "10 of 13 online", fr: "10 sur 13 en ligne" } };
const ssOffers = ({ seller = "both", lead = "a", lang = "en", tooltip, hover = 4, tipRow } = {}) => ({
  count: SS_COUNT[seller][lang], columns: lang === "fr" ? ["Prix", "Publiée"] : ["Price", "Listed"],
  age: lang === "fr" ? "recherche il y a 2min" : undefined,
  rows: ssRows(seller, lead, lang, tipRow), hover: tooltip ? hover : undefined, tooltip });

// The bottom of the tooltip with the gold the buyer pays (`fee` of the trade site; the FAQ of Grinding Gear Games:
// "The buyer pays a Gold cost when buying an item from a Merchant's Tab"; its filter is "Gold Fee"), and maybe a
// pill that opens this offer's search on the trade site, narrowed to its seller (owner, 2026-11-28: Check on trade at the
// top opens the whole list; not a purchase, the player buys on the trade site). `pill` true or false.
const SS_GOLD = { en: "15,136 gold", fr: "15 136 or" };
const ssFootGold = (lang = "en", { pill = false } = {}) => {
  const t = SS_TEXT[lang];
  const buy = lang === "fr" ? "Voir sur l'échange" : "Check on trade";
  return `<span class="status s-instant">${SS_BOLT(12)}${t.instant}</span>` +
    (pill ? `<span class="pill app-pill-main">${buy}</span>` : "") +
    `</div><div class="app-buy-rank">${SS_GOLD[lang]}`;
};

// Both buttons in the tooltip of an offer in person (owner, 2026-11-28: can both show at once?): Copy whisper, to
// whisper from the game, and Check on trade narrowed to the seller, where the player signed in can send Direct
// Whisper without pasting. `main` the button on a white fill ("whisper" or "trade"); `own` both on a row of their
// own under the status.
const ssBoth = (lang = "en", { main = "whisper", own = false } = {}) => {
  const fr = lang === "fr";
  const whisper = `<span class="pill ${main === "whisper" ? "app-pill-main" : ""}">${fr ? "Copier le whisper" : "Copy whisper"}</span>`;
  const trade = `<span class="pill ${main === "trade" ? "app-pill-main" : ""}">${fr ? "Voir sur l'échange" : "Check on trade"}</span>`;
  const status = `<span class="status s-away"><i></i>${fr ? "Absent" : "Away"}</span>`;
  return own
    ? `${status}</div><div class="tt-foot app-both-row">${whisper}${trade}`
    : `${status}<span class="app-both">${whisper}${trade}</span>`;
};

// The steps after the click, outside Exile Market, drawn as plain cards: the browser, then the game.
const ssCard = (title, lines) => `<div class="win app-buy-card"><div class="app-buy-card-title">${title}</div>${lines.map(l => `<div class="app-buy-card-line">${l}</div>`).join("")}</div>`;
const SS_BROWSER = ssCard("2 · The browser, signed in on the trade site: the same filters, and Seller Account", [
  `<span class="app-buy-row is-chosen"><b>11 div</b> ⚡ 15,136 gold <span class="app-buy-btn">Travel to Hideout</span></span>`,
  "The offers of that seller alone, most often this one: the trade site can't open one offer by a link, but filters by seller (Seller Account, /data/filters).",
  "The player clicks the button of the offer: the game must run, signed in on the same account.",
]);
const SS_GAME = ssCard("3 · The game: the hideout of the seller", [
  "The character is taken to the hideout of the seller, who needn't be online.",
  "Ange, the merchant, opens the shop: the item at 11 div, and 15,136 gold.",
  "The first buyer gets it: someone faster may have bought it meanwhile.",
]);

const ssTip = (foot, extra = {}) => ({ ...CF_TIP, price: "11", foot, pinned: true, ...extra });
const SS_TIP_FR = { name: "Chasseur de têtes", meta: "Ceinture lourde · niv. 80 · Corrompu",
  implicit: [{ text: "28% d'augmentation du seuil d'étourdissement", value: 28, yours: 26 }, { text: "A 2 emplacements de charme", value: 2, yours: 2 }],
  mods: [{ text: "+53 à la Vie maximale", value: 53, yours: 55 }, { text: "+36 à la Force", value: 36, yours: 34 },
    { text: "+30 à la Dextérité", value: 30, yours: 22 }, { text: "Quand vous tuez un monstre rare, vous gagnez ses modificateurs pendant 60 secondes" }] };
const SS_HH_FR = { rarity: "unique", name: "Chasseur de têtes", base: "Ceinture lourde", cls: "Ceintures", tags: ["Corrompu", "niv. 80"],
  req: "Requiert niveau 50", statsLabel: "Statistiques (6)", filters: "5 filtres", tradeLabel: "Voir sur l'échange" };
const SS_PRICE_FR = { ...HH_PRICE, offers: "23 offres", trend: "+4% sur les 3 derniers jours" };
const SS_FOOT_FR = "poe2scout il y a 12min · GGG trade il y a 2min";

const ssWin = (offerBlock, lang = "en") => lang === "fr"
  ? win(topBar(), item(SS_HH_FR), price(SS_PRICE_FR, "fr"), offers(offerBlock, "fr"), foot(SS_FOOT_FR))
  : win(topBar(), item(HH), price(HH_PRICE), offers(offerBlock), foot());

// The currency exchange, unchanged: its offers are those of the sellers in person and online.
const ssExchange = () => win(topBar(), item({ rarity: "currency", name: "Orb of Annulment", cls: "Stackable Currency", tags: ["Stack 7/20"], statsLabel: "Stats (1)" }),
  price({ values: ["0.25", "2.49", "182"], stackValues: ["1.76", "17.4", "1.3K"], stackSize: 7, rising: false, trend: "−11% over the last 7 days" }),
  offers({ count: "8 of 48 online", columns: ["Per unit", "Stock", "Listed"], rows: [
    { v: "175", k: "ex", stock: "40", when: "12min" }, { v: "178", k: "ex", stock: "12", when: "3min" }, { v: "180", k: "ex", stock: "120", when: "45min" },
    { v: "182", k: "ex", stock: "33", when: "3h" }, { v: "185", k: "ex", stock: "60", when: "9min", away: true }] }), foot());

// The settings. `place` "radios" (S1), "list" (S1b, `open` its list open) or "group" (S3); `chosen` the index chosen.
const ssSettings = ({ fr = false, place = "radios", open = false, chosen = 0 } = {}) => {
  const t = SS_TEXT[fr ? "fr" : "en"];
  const radios = t.options.map((option, index) => `<div class="radio ${index === chosen ? "on" : ""}"><i></i>${option}</div>`).join("");
  let field;
  if (place === "list") {
    const rows = t.options.map((option, index) => `<div class="app-seller-option ${index === chosen ? "is-chosen" : ""}">${option}</div>`).join("");
    field = `<div class="field app-seller-field"><div class="app-seller-row"><span class="app-seller-label">${t.label}</span>
      <span class="app-seller-picker ${open ? "is-open" : ""}"><span class="app-seller-select">${t.options[chosen]}${ICON.chevron(12)}</span>
      <div class="app-seller-list">${rows}</div></span></div>${cgHelp(t.help)}</div>`;
  } else if (place === "group") {
    field = `<div class="field app-seller-field"><span class="label">${t.offers}</span><span class="app-seller-label">${t.label}</span><div class="app-seller-radios">${radios}</div>${cgHelp(t.help)}</div>`;
  } else {
    field = `<div class="field app-seller-field"><span class="app-seller-label">${t.label}</span><div class="app-seller-radios">${radios}</div>${cgHelp(t.help)}</div>`;
  }
  return ptSettingsD({ fr }).replace(`<div class="app-kofi-line">`, `${field}
    <div class="app-kofi-line">`);
};

SECTIONS.unshift(["Seller status (22s): the offers of instant buyout searched by default, their mark, the setting", [
  // The list.
  ["Today · the sellers in person and online alone: 8 Headhunters online, 3,789 of instant buyout left out", ssWin(HH_OFFERS)],
  ["Lead A · the new default, instant buyout and in person: a bolt for an offer of instant buyout, the dot for one in person", ssWin(ssOffers())],
  ["Lead A · the bolt under the pointer tells its name", ssWin(ssOffers({ tipRow: 1 }))],
  ["Lead A · en français", ssWin(ssOffers({ lang: "fr", tipRow: 1 }), "fr")],
  ["Lead B · no mark on an offer of instant buyout, the dot left to the offers in person", ssWin(ssOffers({ lead: "b" }))],
  ["Lead C · the word « Instant » before the time of an offer of instant buyout", ssWin(ssOffers({ lead: "c" }))],
  // The purchase: the trade site buys an offer of instant buyout only for a player signed in, which the
  // application never is (no POESESSID, docs/trade-site-usage.md): the best it can do is bring the player there.
  ["Buy a · the gold to bring, and no pill: Check on trade, at the top, opens the whole list", ssWin(ssOffers({ tooltip: ssTip(ssFootGold()) }))],
  ["Buy b · the gold, and Check on trade for this offer: the same search, narrowed to its seller", ssWin(ssOffers({ tooltip: ssTip(ssFootGold("en", { pill: true })) }))],
  ["Buy b · en français", ssWin(ssOffers({ lang: "fr", tooltip: ssTip(ssFootGold("fr", { pill: true }), { ...SS_TIP_FR }) }), "fr")],
  ["Buy, step 2 · the browser, after Check on trade of the tooltip; the name of the button of the trade site not checked", SS_BROWSER],
  ["Buy, step 3 · in the game", SS_GAME],
  ["Both · in person: Copy whisper on white, Check on trade beside it", ssWin(ssOffers({ tooltip: ssTip(ssBoth(), { status: "away" }), hover: 3 }))],
  ["Both · in person: Check on trade on white, Copy whisper beside it", ssWin(ssOffers({ tooltip: ssTip(ssBoth("en", { main: "trade" }), { status: "away" }), hover: 3 }))],
  ["Both · on a row of their own under the status", ssWin(ssOffers({ tooltip: ssTip(ssBoth("en", { own: true }), { status: "away" }), hover: 3 }))],
  ["Both · on a row of their own, en français", ssWin(ssOffers({ lang: "fr", tooltip: ssTip(ssBoth("fr", { own: true }), { ...SS_TIP_FR, status: "away" }), hover: 3 }), "fr")],
  ["Unchanged · an offer in person keeps its status and Copy whisper", ssWin(ssOffers({ tooltip: ssTip(undefined, { status: "away" }), hover: 3 }))],
  // What each choice of the setting shows.
  ["Setting on Instant buyout · only bolts, the count of the offers of instant buyout", ssWin(ssOffers({ seller: "instant" }))],
  ["Setting on In person · as today, the count says « online »", ssWin(ssOffers({ seller: "person" }))],
  ["No offer · the sentence without « online » (with In person chosen, it stays as today)", ssWin({ lines: ["No offer with these filters. Uncheck a stat or widen a range, then search again."] })],
  ["Unchanged · the currency exchange: sellers in person and online, whatever the setting", ssExchange()],
  // The place of the setting.
  ["Setting S1 · Sellers under Search, three radios, instant buyout and in person by default", ssSettings()],
  ["Setting S1 · en français", ssSettings({ fr: true })],
  ["Setting S1b · Sellers under Search, a list on one row", ssSettings({ place: "list" })],
  ["Setting S1b · its list open", ssSettings({ place: "list", open: true })],
  ["Setting S3 · a group of its own, Offers, after Search", ssSettings({ place: "group" })],
]]);
