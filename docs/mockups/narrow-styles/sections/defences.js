// Section The defences searched (22x, owner, 2026-12-13): the armour, the evasion, the energy shield, the block of a
// shield and the Runic Ward of a runeforged base, a group of filters under Item, as Weapon for a weapon. Until then
// an armour piece was compared by its lines alone, a bare base among the offers of a rolled one.
// Measured on 2026-12-26 (docs/trade-site-usage.md): the trade site compares the first three, the ward and the
// physical DPS of a weapon at 20 % of quality, or at the quality of the item when it is higher or when the item is
// corrupted; the block has no quality. So the number searched can be above the one the item shows: 333 of armour
// without quality is compared at 399, searched from 359.
// Chosen by the owner on 2026-12-26, each Claude Code's advice:
//   1. the group is named Defences, one of them being the armour;
//   4. the quality compared is said once, in the title of the group, its tooltip telling why; nothing when the number
//      is the one of the item (20 % of quality or more, corrupted), nor for a group of the block alone;
//   6. the armour, the evasion and the energy shield start checked when they go beyond what the base gives by itself,
//      as a DPS; the block and the ward start unchecked.
// The physical DPS of a weapon follows 4 too (22x5). Set aside: 2, 3, 5, 7 and 8, in the card of the section.

const DF_TEXT = {
  en: { group: "Defences", weapon: "Weapon", at: "at 20% quality",
    names: { ar: "Armour: ", ev: "Evasion: ", es: "Energy Shield: ", block: "Block: ", ward: "Runic Ward: ", pdps: "Physical DPS: ", edps: "Elemental DPS: " },
    share: value => `90 % of ${value}`,
    tip: "The trade site compares every offer at 20% quality, or at its own when higher." },
  fr: { group: "Défenses", weapon: "Arme", at: "à 20% de qualité",
    names: { ar: "Armure : ", ev: "Évasion : ", es: "Bouclier d'énergie : ", block: "Blocage : ", ward: "Sauvegarde runique : ", pdps: "DPS physique : ", edps: "DPS élémentaire : " },
    share: value => `90 % de ${value}`,
    tip: "Le site d'échange compare chaque offre à 20% de qualité, ou à la sienne si elle est plus haute." },
};
// The values the quality raises.
const DF_RAISED = ["ar", "ev", "es", "ward", "pdps"];
// The defences that may start checked.
const DF_COMPARED = ["ar", "ev", "es"];

// The value the trade site compares, from the number the item shows: the lowest that number can stand for, rounded
// down, so that the item always passes its own filter.
const dfCompared = (shown, quality) => Math.floor((shown - .5) * 120 / (100 + quality));

// The group of the `values` of an item: `quality`, its own; `fixed`, an item the trade site compares at its own
// (corrupted); `base`, those its base reaches by itself; `hover`, the tooltip of the title open.
const dfRows = (values, { lang = "en", quality = 0, fixed = false, base = [], hover = false } = {}) => {
  const t = DF_TEXT[lang];
  const weapon = "pdps" in values;
  const raised = quality < 20 && !fixed && Object.keys(values).some(key => DF_RAISED.includes(key));
  const starts = key => weapon ? key === "pdps" : DF_COMPARED.includes(key) && !base.includes(key);
  const words = `<span class="df-quality${hover ? " is-hovered" : ""}">${t.at}<span class="app-tip">${t.tip}</span></span>`;
  return [
    { group: weapon ? t.weapon : t.group, ...(raised ? { fill: words } : {}) },
    ...Object.entries(values).map(([key, shown]) => {
      const value = raised && DF_RAISED.includes(key) ? dfCompared(shown, quality) : shown;
      return { mod: `${t.names[key]}${value}${key === "block" ? "%" : ""}`, check: starts(key), min: Math.floor(value * .9),
        startNote: t.share(value) };
    }),
  ];
};
// `rows` with the group of the defences before the group `before`.
const dfWith = (rows, group, before) => rows.flatMap(row => row.group === before ? [...group, row] : [row]);

// The owner's rare crown (en-owner-rare-helmet-amanamu.txt), without quality.
const DF_CROWN = { rarity: "rare", name: "Gloom Guardian", base: "Divine Crown", cls: "Helmets", tags: ["ilvl 80"],
  props: [["Armour", "333"], ["Energy Shield", "93"]], req: "Requires Level 75 · 59 Str · 59 Int", statsLabel: "Stats (5)" };
const dfCrownStats = [
  { group: "Item", min: true },
  { mod: "Base: Divine Crown", check: true }, rbCheckRow(true, { rarity: "rare" }),
  { mod: "Item level: 80", check: false, min: 80 },
  { group: "Pseudo" },
  { mod: "+28% total Elemental Resistance", check: true, min: 25 },
  { mod: "+94 total maximum Mana", check: true, min: 85 },
  { group: "Prefixes", fill: "2 of 3 · 1 open" },
  { mod: "+94 to maximum Mana", check: false, min: 85, tier: 3, range: "90–104", over: { share: .7 } },
  { mod: "69% increased Armour and Energy Shield", check: false, min: 62, tier: 3, range: "68–79", over: { share: .6 } },
  { group: "Suffixes", fill: "3 of 3" },
  { mod: "+28% to Cold Resistance", check: false, min: 25, tier: 4, range: "26–30", over: { share: .6 } },
  { mod: "15% increased Rarity of Items found", check: false, min: 14, tier: 1, range: "15–18", over: { share: .8 } },
  { mod: "35% increased Presence Area of Effect", check: false, min: 32, single: true, range: "25–35", share: 1, origin: "desecrated" },
];
// The same corrupted (made up): nothing can raise its quality any more, so its own numbers.
const DF_CORRUPTED = { ...DF_CROWN, tags: [state("Corrupted", "corrupted", false), "ilvl 80"] };
// The same on a runeforged base (en-owner-rare-helmet-runeforged.txt), whose ward is the one of its base.
const DF_RUNEFORGED = { ...DF_CROWN, name: "Carrion Glance", base: "Runeforged Divine Crown", props: [["Armour", "314"], ["Energy Shield", "88"], ["Runic Ward", "56"]] };
const dfRuneforgedStats = dfCrownStats.map(row => row.mod === "Base: Divine Crown" ? { ...row, mod: "Base: Runeforged Divine Crown" } : row);
// A magic crown (made up): its lines start checked but those a filter checked counts.
const DF_MAGIC = { ...DF_CROWN, rarity: "magic", name: "Inculcated Divine Crown of Archaeology", base: undefined, statsLabel: "Stats (2)" };
const dfMagicStats = [
  { group: "Item", min: true },
  { mod: "Base: Divine Crown", check: true }, rbCheckRow(true, { rarity: "magic" }),
  { mod: "Item level: 80", check: false, min: 80 },
  { group: "Prefixes", fill: "1 of 1" },
  { mod: "69% increased Armour and Energy Shield", check: false, min: 62, tier: 3, range: "68–79", over: { share: .6 } },
  { group: "Suffixes", fill: "1 of 1" },
  { mod: "15% increased Rarity of Items found", check: true, min: 14, tier: 1, range: "15–18", over: { share: .8 } },
];
// A tiara at 20 % (en-owner-trade-rare-helmet-fractured.txt): its own number is the one compared.
const DF_TIARA = { rarity: "rare", name: "Chimeric Visage", base: "Ancestral Tiara", cls: "Helmets", tags: ["Q 20%", "2 sockets", "ilvl 82"],
  props: [["Energy Shield", "511"]], req: "Requires Level 80 · 115 Int", statsLabel: "Stats (2)" };
const dfTiaraStats = [
  { group: "Item", min: true },
  { mod: "Base: Ancestral Tiara", check: true }, rbCheckRow(true, { rarity: "rare" }),
  { mod: "Item level: 82", check: false, min: 82 }, { mod: "Sockets: 2", check: true, min: 2 },
  { group: "Pseudo" },
  { mod: "+105% total Elemental Resistance", check: true, min: 95 },
  { mod: "+34 total maximum Mana", check: true, min: 31 },
];
// A French body armour of two defences (fr-rare-body-armour-two-hybrids.txt), its lines left out.
const DF_HYBRID_FR = { rarity: "rare", name: "Tenue démoniaque", base: "Armure de lâche", cls: "Armures", tags: ["niv. 67"],
  props: [["Armure", "479"], ["Évasion", "434"]], req: "Niveau requis 65 · 67 For · 67 Dex", statsLabel: "Statistiques (6)",
  tradeLabel: "Voir sur l'échange", tradeTitle: "Ouvrir la recherche sur le site d'échange" };
const dfHybridStatsFr = [
  { group: "Objet", min: true },
  { mod: "Base : Armure de lâche", check: true }, rbCheckRow(true, { lang: "fr", rarity: "rare" }),
  { mod: "Niveau de l'objet : 67", check: false, min: 67 },
  { group: "Pseudo" },
  { mod: "+31% aux Résistances Élémentaires au total", check: true, min: 27 },
  { mod: "+210 de Vie maximale au total", check: true, min: 189 },
  { mod: "+26 de Force au total", check: true, min: 23 },
];
// A French shield, normal (fr-normal-exceptional-shield.txt): priced by its base, so by its defences, as the DPS of a
// normal weapon.
const DF_SHIELD_FR = { rarity: "normal", name: "Exceptionnelle Targe de mammouth", cls: "Boucliers", tags: ["2 châsses", "niv. 82"],
  props: [["Armure", "112"], ["Évasion", "102"], ["Blocage", "25%"]], req: "Niveau requis 65 · 50 For · 50 Dex", statsLabel: "Statistiques (0)",
  tradeLabel: "Voir sur l'échange", tradeTitle: "Ouvrir la recherche sur le site d'échange" };
const dfShieldStatsFr = [
  { group: "Objet", min: true },
  { mod: "Base : Targe de mammouth", check: true }, rbCheckRow(true, { lang: "fr", rarity: "normal" }),
  { mod: "Niveau de l'objet : 82", check: true, min: 82 }, { mod: "Châsses : 2", check: true, min: 2 },
];
// The bow of the samples without quality (made up): 245 of physical DPS is compared at 293. The application works
// it out from each bound of the damage brought to 20 %, the samples showing none: a point or two under (22x5).
const DF_BOW = { ...CA_BOW, tags: ["ilvl 81", "2 sockets"] };
const dfBowStats = values => caBowRows.flatMap(row => row.group === "Weapon" ? values : /DPS: /.test(row.mod || "") ? [] : [row]);

const DF_SLOTS = {
  crown: () => caWin({ it: DF_CROWN, rows: dfWith(dfCrownStats, dfRows({ ar: 333, es: 93 }), "Pseudo") }),
  tip: () => caWin({ it: DF_CROWN, rows: dfWith(dfCrownStats, dfRows({ ar: 333, es: 93 }, { hover: true }), "Pseudo") }),
  hybrid: () => caWin({ it: DF_HYBRID_FR, rows: dfWith(dfHybridStatsFr, dfRows({ ar: 479, ev: 434 }, { lang: "fr" }), "Pseudo"), lang: "fr" }),
  bow: () => caWin({ it: DF_BOW, rows: dfBowStats(dfRows({ pdps: 245, edps: 44 })) }),
  tiara: () => caWin({ it: DF_TIARA, rows: dfWith(dfTiaraStats, dfRows({ es: 511 }, { quality: 20 }), "Pseudo") }),
  corrupted: () => caWin({ it: DF_CORRUPTED, rows: dfWith(dfCrownStats, dfRows({ ar: 333, es: 93 }, { fixed: true }), "Pseudo") }),
  runeforged: () => caWin({ it: DF_RUNEFORGED, rows: dfWith(dfRuneforgedStats, dfRows({ ar: 314, es: 88, ward: 56 }, { base: ["ward"] }), "Pseudo") }),
  shield: () => caWin({ it: DF_SHIELD_FR, rows: [...dfShieldStatsFr, ...dfRows({ ar: 112, ev: 102, block: 25 }, { lang: "fr" })], lang: "fr" }),
  magic: () => caWin({ it: DF_MAGIC, rows: dfWith(dfMagicStats, dfRows({ ar: 333, es: 93 }), "Prefixes") }),
};
const dfSlot = key => `<div data-df-slot="${key}"></div>`;
// The sheet is drawn again at each tab of the page: its windows start again.
new MutationObserver(() => document.querySelectorAll("[data-df-slot]").forEach(slot => {
  slot.innerHTML = DF_SLOTS[slot.dataset.dfSlot]();
  caInit(slot.querySelector(".app-ca-win"));
})).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["The defences searched (22x): chosen 1, 4 and 6 (owner, 2026-12-26)", [
  [oaLabel("Your rare crown, without quality: it shows 333 and 93, the trade site compares 399 and 111"), dfSlot("crown")],
  [oaLabel("The same, the pointer on the quality of the title"), dfSlot("tip")],
  [oaLabel("En français, deux défenses"), dfSlot("hybrid")],
  [oaLabel("A bow without quality: its physical DPS follows the same rule (22x5), its elemental DPS has no quality"), dfSlot("bow")],
  [oaLabel("Already at 20%: the number of the item, nothing to explain"), dfSlot("tiara")],
  [oaLabel("Corrupted, without quality: the trade site compares its own number, nothing to explain"), dfSlot("corrupted")],
  [oaLabel("A runeforged crown: its ward is the one of any crown of its base, so unchecked"), dfSlot("runeforged")],
  [oaLabel("Un bouclier normal : le blocage, sans qualité, décoché"), dfSlot("shield")],
  [oaLabel("A magic crown: the line its defences count starts unchecked, the other one checked"), dfSlot("magic")],
  ["The rules that come with it", ssCard("What the filters hold, and when", [
    "<b>The number</b> is the one the trade site compares: at 20 % of quality, or the one of the item when its quality is higher or when it is corrupted. Its minimum is the share of « Filters start at », rounded down.",
    "<b>Checked at first</b>: the armour, the evasion and the energy shield beyond what any item of the base has, its runes counted; on a normal item too, priced by its base. The block and the ward never.",
    "<b>The lines a checked defence counts</b> (added or increased armour, evasion, energy shield) start unchecked, as those of a DPS.",
    "<b>It compares the item</b>: a rare none of whose totals sets it apart is estimated by its defences, and the hotkey searches it at once.",
    "<b>« Uncheck all »</b> unchecks them, and « Reset » brings them back, as a DPS.",
    "<b>An item with an unrevealed modifier</b>: unchecked, as its other stats. <b>A unique</b>: no such group, searched by its name and its rolls.",
  ])],
  ["Set aside", ssCard("What was drawn, and not kept", [
    "<b>2</b>, the group named Armour, as Weapon: a group and one of its lines with one name, and a focus with energy shield alone isn't an armour.",
    "<b>3</b>, « At 20% quality » under each line: one line more per defence. <b>5</b>, in the tooltip of the field alone, the line keeping the number of the item: 359 in the field of « Armour: 333 » looks like a mistake.",
    "<b>7</b>, the highest defence alone checked: two defences of one item roll together most often. <b>8</b>, none checked: the bare bases stay in the estimate.",
  ])],
  ["Measured on 2026-12-26", ssCard("What the defences leave of the offers", [
    "<b>Your crown</b>: 6,000 offers by its totals, as today; <b>2,770</b> with its two defences. Two of the ten cheapest of today have them; two others are bare bases.",
    "<b>The tiara</b>: 40 offers, <b>35</b> with its energy shield; six of the ten cheapest have it.",
    "<b>The eleven rare armour pieces of the test items</b>, as chosen: eight start with a defence checked, two have the defences of their base alone, one has an unrevealed modifier, whose filters all start unchecked.",
  ])],
]]);
