// Section The total of the item rarity (22ah, owner, 2026-12-27): a prefix and a suffix both give the rarity of the
// items found. Until then each line sent a filter of its own on one stat, from 14 and from 15 on the owner's ring,
// where a ring with one of the two passes both.
// Measured on 2026-12-27 (docs/trade-site-usage.md): the trade site compares a stat by the sum of its modifiers, the
// fractured and the desecrated ones too; the implicit, the runes and the enchantments have ids of their own, and
// nothing adds them up without an account.
// Chosen on 2026-12-27:
//   1. a total in the group Pseudo, checked (owner);
//   4. the same with a single modifier of rarity, as the mana (Claude Code's advice, left unanswered by the owner).
// Two lines of one stat, both checked, are searched as one filter (owner). Set aside: 2 and 3, in the card of the
// section.

const RT_TEXT = {
  en: { total: value => `${value}% total increased Rarity of Items found`, share: value => `90 % of ${value}`,
    help: "Resistances, life, mana, attributes and item rarity, added up." },
  fr: { total: value => `${value}% de Rareté des Objets cédés au total`, share: value => `90 % de ${value}`,
    help: "Résistances, vie, mana, attributs et rareté, additionnés." },
};
const rtTotal = (value, lang = "en") => ({ mod: RT_TEXT[lang].total(value), check: true, min: Math.round(value * .9), startNote: RT_TEXT[lang].share(value), cls: "app-ca-total-rarity" });

// The owner's ring (inputs/error.txt, 2026-12-27): 15% from a prefix, 17% from a suffix. Its total of resistance is
// the one of its implicit, so it starts unchecked.
const RT_RING_FR = { rarity: "rare", name: "Nœud apocalyptique", base: "Bague prismatique", cls: "Bagues", tags: ["niv. 82"],
  req: "Niveau requis 52", statsLabel: "Statistiques (6)", tradeLabel: "Voir sur l'échange", tradeTitle: "Ouvrir la recherche sur le site d'échange" };
const rtRingFr = [
  { group: "Objet", min: true },
  { mod: "Base : Bague prismatique", check: true }, rbCheckRow(true, { lang: "fr", rarity: "rare" }),
  { mod: "Niveau de l'objet : 82", check: false, min: 82 },
  { group: "Pseudo" },
  { mod: "+30% aux Résistances Élémentaires au total", check: false, min: 27, cls: "app-ca-reached" },
  rtTotal(32, "fr"),
  { group: "Implicite" },
  { mod: "+10% à toutes les Résistances Élémentaires", check: false, min: 9, range: "7–10", share: 1 },
  { group: "Préfixes", fill: "3 sur 3" },
  { mod: "31% d'Augmentation des Dégâts de Foudre", check: false, min: 28, tier: 2, range: "29–34", over: { share: .8 } },
  { mod: "15% d'Augmentation de la Rareté des Objets cédés", check: false, min: 14, tier: 2, range: "12–15", over: { share: .64 }, cls: "app-ca-by-rarity" },
  { mod: "+204 au Score de Précision", check: false, min: 184, tier: 3, range: "168–236", over: { share: .55 } },
  { group: "Suffixes", fill: "2 sur 3 · 1 libre" },
  { mod: "Vous gagnez 20 de Vie par Ennemi Tué", check: false, min: 18, tier: 3, range: "19–28", over: { share: .4 } },
  { mod: "17% d'Augmentation de la Rareté des Objets cédés", check: false, min: 15, tier: 1, range: "15–18", over: { share: .92 }, cls: "app-ca-by-rarity" },
];
// The same copied from the in-game trade, which writes the two modifiers on one line.
const rtRingTradeFr = rtRingFr.filter(row => !(/Rareté des Objets/.test(row.mod || "") && row.tier)).concat([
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
// The owner's rare crown (section The defences searched), a single modifier of rarity.
const rtCrown = dfWith(dfCrownStats, dfRows({ ar: 333, es: 93 }), "Pseudo")
  .flatMap(row => row.group === "Prefixes" ? [rtTotal(15), row] : [row]);

// The tab Search of the settings, the line under « Show the pseudo totals » naming the rarity.
const rtSettings = fr => sbWin({ fr, tab: 1 }).replace(PT_TEXT[fr ? "fr" : "en"].help, RT_TEXT[fr ? "fr" : "en"].help);

SECTIONS.unshift(["The total of the item rarity (22ah): chosen 1 and 4 (2026-12-27)", [
  [oaLabel("Ta bague : le total dans Pseudo, coché ; ses deux lignes décochées, déjà comptées"),
    caWin({ it: RT_RING_FR, rows: rtRingFr, lang: "fr" })],
  [oaLabel("Ta bague copiée de l'échange du jeu, qui écrit une seule ligne : le même total"),
    caWin({ it: RT_RING_FR, rows: rtRingTradeFr, lang: "fr" })],
  [oaLabel("A single modifier of rarity, your crown: a total all the same, as its mana"), caWin({ it: DF_CROWN, rows: rtCrown })],
  [oaLabel("The ring in English, the length of the name"), caWin({ it: RT_RING, rows: rtRing })],
  ["Le réglage : la rareté nommée sous « Afficher les totaux pseudo »", rtSettings(true)],
  ["The same in English", rtSettings(false)],
  ["The rules that come with it", ssCard("What the total counts, and when", [
    "<b>The modifiers alone</b>, prefixes and suffixes, fractured and desecrated too: the trade site adds them up. The implicit, the runes, the enchantments and a crafted modifier stay apart, each a line of its own, so that the item always passes its own filter.",
    "<b>Two lines of one stat, both checked</b>, are sent as one filter, the sum of their minimums: 14 and 15 make 29. It serves the pseudo totals hidden by the setting, and the five other stats a hybrid doubles (accuracy, stun threshold, mana regeneration, spell damage, spirit), without a line of their own.",
    "<b>« Uncheck all »</b> and « Reset » reach the total, as the others; hidden with them by the setting.",
  ])],
  ["Set aside", ssCard("What was drawn, and not kept", [
    "<b>2</b>, no line of its own, the two lines searched together once the player checks them: a rare starts with its lines unchecked, so its first search would leave the rarity out.",
    "<b>3</b>, a total only when two modifiers give the rarity: the ring copied from the in-game trade, one line of 32%, would start otherwise than its advanced copy.",
  ])],
  ["Measured on 2026-12-27", ssCard("What the total leaves of the offers", [
    "<b>Your ring</b>, by the two filters of before: over 10,000 offers; the ten cheapest have <b>one</b> of the two modifiers, 15 to 18%.",
    "<b>By the total, from 29</b>: over 10,000 too; the ten cheapest have <b>both</b>, 29 to 34%, at 1 or 2 ex.",
    "<b>Your crown</b>, by its totals and its defences: 2,897 offers, two of the ten cheapest with some rarity; <b>486</b> with its rarity too. The ten cheapest at 1 ex either way.",
  ])],
]]);
