// Section The offers of a currency that don't come (owner, 2026-12-29): the currency exchange of the trade site answers
// 401, « Unauthorized », to a search without an account (docs/trade-site-usage.md). A currency has no filter to uncheck,
// so neither a refusal nor an empty search advises one. Searched from half its price, it may have offers under it: the
// sentence tells so (owner, 2026-12-30); a currency without a price is searched at any one.
// The windows of v0.6.2; in v0.7.0, the same lines show in the block of the offers of a currency unfolded too.
const CR_GEM = {
  en: { rarity: "currency", name: "Uncut Spirit Gem (Level 19)", cls: "Uncut Spirit Gems", statsLabel: "Stats (1)" },
  fr: { rarity: "currency", name: "Gemme d'esprit brute (Niveau 19)", cls: "Gemmes d'Esprit brutes", statsLabel: "Statistiques (1)" },
};
const CR_PRICE = { values: ["0.16", "2.4", "67.9"] };
const crItem = lang => lang === "fr" ? item(CR_GEM.fr).replace("Check on trade", "Voir sur l'échange") : item(CR_GEM.en);
const crWin = (offersBlock, lang = "en") => win(topBar(false, "Conquerors of Wraeclast"), crItem(lang), price(CR_PRICE, lang), offersBlock,
  foot(lang === "fr" ? "poe2scout il y a 28m · GGG trade il y a 1s" : undefined));
const CR_TEXT = {
  en: {
    refused: "The trade site refused this search.", again: `If it happens again, ${REPORT("report it")}.`,
    account: "The trade site asks for an account.", browser: "Exile Market searches without one. See the offers in your browser, with Check on trade.",
    none: "No offer online near its price.", noneAnyPrice: "No offer online for this item.",
  },
  fr: {
    refused: "Le site d'échange a refusé cette recherche.", again: `Si cela se répète, ${REPORT("signalez-le", true)}.`,
    account: "Le site d'échange demande un compte.", browser: "Exile Market cherche sans compte. Voyez les offres dans votre navigateur, avec «\u00a0Voir sur l'échange\u00a0».",
    none: "Aucune offre en ligne proche de son prix.", noneAnyPrice: "Aucune offre en ligne pour cet objet.",
  },
};
const crWithoutPrice = (line, offersBlock, footer, lang) => win(topBar(false, "Conquerors of Wraeclast"), crItem(lang), price({ lines: [line] }, lang), offersBlock, foot(footer));
const crNoPrice = lang => lang === "fr"
  ? crWithoutPrice("Aucun prix trouvé pour cet objet dans Conquerors of Wraeclast.", offers({ lines: [CR_TEXT.fr.noneAnyPrice] }, "fr"), "poe2scout il y a 28m · GGG trade il y a 1s", lang)
  : crWithoutPrice("No price found for this item in Conquerors of Wraeclast.", offers({ lines: [CR_TEXT.en.noneAnyPrice] }), undefined, lang);
const crNotYet = lang => lang === "fr"
  ? crWithoutPrice("Les prix de Conquerors of Wraeclast sont en cours de téléchargement…", "", "poe2scout : téléchargement des prix… · GGG trade : pas encore de recherche", lang)
  : crWithoutPrice("The prices of Conquerors of Wraeclast are downloading…", "", "poe2scout: downloading prices… · GGG trade: no search yet", lang);
const crRow = (line, hint, lang) => crWin(refusedRow(CR_TEXT[lang][line], "warn", hint && CR_TEXT[lang][hint], lang === "fr"), lang);

SECTIONS.unshift(["The offers of a currency that don't come, without the advice of a filter", [
  ["1 · The trade site asks for an account · the cause, and where the offers are", crRow("account", "browser", "en")],
  ["1 · The trade site asks for an account · en français", crRow("account", "browser", "fr")],
  ["2 · Any other refusal", crRow("refused", "again", "en")],
  ["2 · Any other refusal · en français", crRow("refused", "again", "fr")],
  ["3 · No offer found from half its price", crWin(offers({ lines: [CR_TEXT.en.none] }))],
  ["3 · No offer found from half its price · en français", crWin(offers({ lines: [CR_TEXT.fr.none] }, "fr"), "fr")],
  ["4 · No offer found of a currency without a price", crNoPrice("en")],
  ["4 · No offer found of a currency without a price · en français", crNoPrice("fr")],
  ["5 · Before its price is downloaded · no block of offers", crNotYet("en")],
  ["5 · Before its price is downloaded · en français", crNotYet("fr")],
]]);
