// Section The total of the item rarity (22ah, owner, 2026-12-27): a prefix and a suffix both give the rarity of the
// items found. Until then each line sent a filter of its own on one stat, from 14 and from 15 on the owner's ring,
// where a ring with one of the two passes both.
// Measured on 2026-12-27 (docs/trade-site-usage.md): the trade site compares a stat by the sum of its modifiers, a
// fractured one too; the implicit, the runes and the enchantments have ids of their own, and nothing adds them up
// without an account.
// To choose, the leads side by side:
//   where the sum is: 1, a total in the group Pseudo, checked (Claude Code's advice); 2, no new line, the two lines
//   searched together once the player checks them;
//   with a single modifier of rarity: 3, no total, the line alone as today; 4, a total all the same, as the mana
//   (Claude Code's advice).

const RT_TEXT = {
  en: { total: value => `${value}% total increased Rarity of Items found`, share: value => `90 % of ${value}`,
    help: "Resistances, life, mana, attributes and item rarity, added up." },
  fr: { total: value => `${value}% de Rareté des Objets cédés au total`, share: value => `90 % de ${value}`, together: "Cherchée avec l'autre ligne : 29 au total",
    help: "Résistances, vie, mana, attributs et rareté, additionnés." },
};
const rtTotal = (value, lang = "en") => ({ mod: RT_TEXT[lang].total(value), check: true, min: Math.round(value * .9), startNote: RT_TEXT[lang].share(value), cls: "app-ca-total-rarity" });

// The owner's ring (inputs/error.txt, 2026-12-27): 15% from a prefix, 17% from a suffix. Its total of resistance is
// the one of its implicit, so it starts unchecked.
const RT_RING_FR = { rarity: "rare", name: "Nœud apocalyptique", base: "Bague prismatique", cls: "Bagues", tags: ["niv. 82"],
  req: "Niveau requis 52", statsLabel: "Statistiques (6)", tradeLabel: "Voir sur l'échange", tradeTitle: "Ouvrir la recherche sur le site d'échange" };
const rtRingFr = ({ total = false, lines = false } = {}) => [
  { group: "Objet", min: true },
  { mod: "Base : Bague prismatique", check: true }, rbCheckRow(true, { lang: "fr", rarity: "rare" }),
  { mod: "Niveau de l'objet : 82", check: false, min: 82 },
  { group: "Pseudo" },
  { mod: "+30% aux Résistances Élémentaires au total", check: false, min: 27, cls: "app-ca-reached" },
  ...(total ? [rtTotal(32, "fr")] : []),
  { group: "Implicite" },
  { mod: "+10% à toutes les Résistances Élémentaires", check: false, min: 9, range: "7–10", share: 1 },
  { group: "Préfixes", fill: "3 sur 3" },
  { mod: "31% d'Augmentation des Dégâts de Foudre", check: false, min: 28, tier: 2, range: "29–34", over: { share: .8 } },
  { mod: "15% d'Augmentation de la Rareté des Objets cédés", check: lines, min: 14, tier: 2, range: "12–15", over: { share: .64 }, cls: "app-ca-by-rarity",
    ...(lines ? { startNote: RT_TEXT.fr.together, bounds: "8 à 19", hover: true } : {}) },
  { mod: "+204 au Score de Précision", check: false, min: 184, tier: 3, range: "168–236", over: { share: .55 } },
  { group: "Suffixes", fill: "2 sur 3 · 1 libre" },
  { mod: "Vous gagnez 20 de Vie par Ennemi Tué", check: false, min: 18, tier: 3, range: "19–28", over: { share: .4 } },
  { mod: "17% d'Augmentation de la Rareté des Objets cédés", check: lines, min: 15, tier: 1, range: "15–18", over: { share: .92 }, cls: "app-ca-by-rarity" },
];
// The same copied from the in-game trade, which writes the two modifiers on one line.
const rtRingTradeFr = rtRingFr({ total: true }).flatMap(row => /Rareté des Objets/.test(row.mod || "") && row.tier
  ? [] : [row.group === "Préfixes" ? { ...row, fill: "3 sur 3" } : row]).concat([
  { group: "Explicite" },
  { mod: "32% d'Augmentation de la Rareté des Objets cédés", check: false, min: 29, cls: "app-ca-by-rarity",
    affixes: [[2, "12–15", { label: "Préfixe" }], [1, "15–18", { label: "Suffixe" }]] },
  { note: "Les paliers sont trouvés d'après les valeurs." },
]);
// The ring in English, for the length of the name.
const RT_RING = { rarity: "rare", name: "Doom Knot", base: "Prismatic Ring", cls: "Rings", tags: ["ilvl 82"], req: "Requires Level 52", statsLabel: "Stats (6)" };
const rtRing = [
  { group: "Item", min: true },
  { mod: "Base: Prismatic Ring", check: true }, rbCheckRow(true, { rarity: "rare" }),
  { mod: "Item level: 82", check: false, min: 82 },
  { group: "Pseudo" },
  { mod: "+30% total Elemental Resistance", check: false, min: 27, cls: "app-ca-reached" }, rtTotal(32),
  { group: "Implicit" },
  { mod: "+10% to all Elemental Resistances", check: false, min: 9, range: "7–10", share: 1 },
  { group: "Prefixes", fill: "3 of 3" },
  { mod: "31% increased Lightning Damage", check: false, min: 28, tier: 2, range: "29–34", over: { share: .8 } },
  { mod: "15% increased Rarity of Items found", check: false, min: 14, tier: 2, range: "12–15", over: { share: .64 }, cls: "app-ca-by-rarity" },
  { mod: "+204 to Accuracy Rating", check: false, min: 184, tier: 3, range: "168–236", over: { share: .55 } },
  { group: "Suffixes", fill: "2 of 3 · 1 open" },
  { mod: "Gain 20 Life per enemy killed", check: false, min: 18, tier: 3, range: "19–28", over: { share: .4 } },
  { mod: "17% increased Rarity of Items found", check: false, min: 15, tier: 1, range: "15–18", over: { share: .92 }, cls: "app-ca-by-rarity" },
];
// The owner's rare crown (section The defences searched), a single modifier of rarity: 3 as it is, 4 with its total.
const rtCrown = total => dfWith(dfCrownStats, dfRows({ ar: 333, es: 93 }), "Pseudo")
  .flatMap(row => total && row.group === "Prefixes" ? [rtTotal(15), row] : [row]);

// The tab Search of the settings, the line under « Show the pseudo totals » naming the rarity.
const rtSettings = fr => sbWin({ fr, tab: 1 }).replace(PT_TEXT[fr ? "fr" : "en"].help, RT_TEXT[fr ? "fr" : "en"].help);

SECTIONS.unshift(["The total of the item rarity (22ah): to choose, 1 or 2, then 3 or 4", [
  [oaLabel("<b>1 · Advised</b> · Ta bague : le total dans Pseudo, coché ; ses deux lignes décochées, déjà comptées"),
    caWin({ it: RT_RING_FR, rows: rtRingFr({ total: true }), lang: "fr" })],
  [oaLabel("<b>2</b> · Ta bague sans ligne nouvelle : décochées au départ, comme aujourd'hui ; cochées toutes les deux, elles sont cherchées ensemble, l'infobulle du champ le dit"),
    caWin({ it: RT_RING_FR, rows: rtRingFr({ lines: true }), lang: "fr" })],
  [oaLabel("<b>3</b> · A single modifier of rarity, your crown: no total, its line unchecked, as today"),
    caWin({ it: DF_CROWN, rows: rtCrown(false) })],
  [oaLabel("<b>4 · Advised</b> · The same crown: a total all the same, checked, as its mana"),
    caWin({ it: DF_CROWN, rows: rtCrown(true) })],
  [oaLabel("With 4 · Ta bague copiée de l'échange du jeu, qui écrit une seule ligne : le total part coché, comme sur la copie avancée. Avec 3, rien ne partirait coché"),
    caWin({ it: RT_RING_FR, rows: rtRingTradeFr, lang: "fr" })],
  [oaLabel("With 1 · The ring in English, the length of the name"), caWin({ it: RT_RING, rows: rtRing })],
  ["With 1 · Le réglage : la rareté nommée sous « Afficher les totaux pseudo »", rtSettings(true)],
  ["With 1 · The same in English", rtSettings(false)],
  ["Whatever you choose", ssCard("The rules that come with it", [
    "<b>Two lines of one stat, both checked</b>, are sent as one filter, the sum of their minimums: 14 and 15 make 29. It serves the pseudo totals hidden by the setting, and the five other stats a hybrid doubles (accuracy, stun threshold, mana regeneration, spell damage, spirit), without a line of their own.",
    "<b>The implicit, the runes and the enchantments stay apart</b>: the trade site has no total of them all. A Gold Ring is searched by its prefix and its suffix, its implicit a line of its own, so that the item always passes its own filter.",
    "<b>The fractured modifier counts</b>, the trade site adding it up too.",
    "<b>« Uncheck all »</b> and « Reset » reach the total, as the others; hidden with them by the setting.",
  ])],
  ["Measured on 2026-12-27 and 2026-12-24", ssCard("What the total leaves of the offers", [
    "<b>Your ring</b>, by its two filters of today: over 10,000 offers; the ten cheapest have <b>one</b> of the two modifiers, 15 to 18%.",
    "<b>By the total, from 29</b>: over 10,000 too; the ten cheapest have <b>both</b>, 29 to 34%, at 1 or 2 ex.",
    "<b>What 4 costs</b>: your crown, by its totals of resistance and of mana, finds 5,192 offers; with its rarity from 14 too, 1,106.",
  ])],
]]);
