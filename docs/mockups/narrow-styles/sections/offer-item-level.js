// Section Item level of the offers (22v, owner, 2026-12-09): the level of the item of each offer, which the trade
// site gives (`ilvl` of /fetch, read already and written by the tooltip of an offer: "Gemini Bow · ilvl 82"), shown
// in its row, so that a base or a rare is compared without opening each tooltip.
// Two questions:
// 1. Its place in the row of 420 px: A, a column of its own between the price and the time, as the stock of the
//    currency exchange; B, after the name of the currency, after a faint dot, as "· not counted"; C, the column of A,
//    each level in the color of the text at the level of the copied item or above, faint below.
// 2. The offers that show it: every item with a level, a unique too; or the normal, magic and rare items alone
//    (jewels among them), where the level tells what a craft can still give; a unique, a waystone (its tier
//    counts) and a gem (its own level) keep their row as today.
// Owner, 2026-12-09: lead C chosen (white at the level of the copied item or above, faint below: an offer of a lower
// level is less comparable, and often why it is cheaper), with the normal, magic and rare items alone, and the words
// of the tag of the item, "ilvl" and "Niv.".
// The bow of 22b (a rare, ilvl 81, two offers paid in a currency the estimate doesn't count), its levels as the
// trade site gives them for a rare bow: from 70 to 82.

const IL_LEVELS = [82, 74, 81, 79, 76, 82, 70];
const IL_TEXT = {
  en: { column: "ilvl", tag: level => `ilvl ${level}`, columns: ["Price", "Listed"] },
  fr: { column: "Niv.", tag: level => `niv. ${level}`, columns: ["Prix", "Publiée"] },
};

// The level of `level` in its column: for C, faint under `copied`, the level of the copied item.
const ilColumnLevel = (level, copied) =>
  copied === undefined ? `${level}` : `<span class="${level < copied ? "app-ilvl-low" : "app-ilvl-high"}">${level}</span>`;

// The level after the name of the currency (B), and after "· not counted" on an offer the estimate doesn't count.
const ilAfterName = (r, level, lang) => {
  const tag = `<span class="app-kind-dot">·</span><span class="app-ilvl-tag">${IL_TEXT[lang].tag(level)}`;
  return r.kindTag ? { ...r, kindTag: `${r.kindTag}</span>${tag}` } : { ...r, name: `${r.name}</span>${tag}` };
};

// The offers block of the bow with the level of `lead` ("today", "A", "B" or "C").
const ilBlock = (rows, lead, lang, base) => {
  const text = IL_TEXT[lang];
  const fr = lang === "fr";
  const head = fr ? { count: "10 sur 18 en ligne", age: "recherche il y a 2min" } : { count: "10 of 18 online" };
  if (lead === "today") return offers({ ...head, columns: text.columns, rows }, lang);
  if (lead === "B") {
    return offers({ ...head, columns: text.columns, rows: rows.map((r, i) => ilAfterName(r, IL_LEVELS[i], lang)) }, lang);
  }
  const copied = lead === "C" ? base : undefined;
  const html = offers({ ...head, columns: [text.columns[0], text.column, text.columns[1]],
    rows: rows.map((r, i) => ({ ...r, stock: ilColumnLevel(IL_LEVELS[i], copied) })) }, lang);
  return html.replace('class="offers three"', 'class="offers three app-ilvl"');
};

// The bow of 22b, its offers paid in a currency the estimate doesn't count told by "· not counted" (chosen then).
const ilBow = (lead, lang = "en") => {
  const fr = lang === "fr";
  const rows = upTagged(fr ? UP_NOT_COUNTED_FR : UP_NOT_COUNTED, "B", { fr });
  const p = fr ? { estimate: true, values: ["2.4", "24", "1.7K"], offers: "18 similaires", note: "Médiane des 5 offres similaires les moins chères." }
    : { estimate: true, values: ["2.4", "24", "1.7K"], offers: "18 similar", note: UP_TEXT.en.median5 };
  return win(topBar(), item(fr ? { ...BOW_RARE, cls: "Arcs", tags: ["niv. 81", "Q 20%", "2 châsses"] } : BOW_RARE),
    price(p, lang), ilBlock(rows, lead, lang, 81), foot(fr ? "poe2scout il y a 12min · GGG trade il y a 2min" : undefined));
};

// A unique: the Headhunter of the section Seller status, its offers in person, with their levels or not.
const IL_HH_LEVELS = [80, 82, 75, 81, 80, 78];
const ilHeadhunter = withLevel => {
  const rows = HH_OFFERS.rows.map((r, i) => ({ ...r, stock: `${IL_HH_LEVELS[i]}` }));
  const block = withLevel
    ? offers({ ...HH_OFFERS, columns: ["Price", "ilvl", "Listed"], rows }).replace('class="offers three"', 'class="offers three app-ilvl"')
    : offers(HH_OFFERS);
  return win(topBar(), item(HH), price(HH_PRICE), block, foot());
};

// The exceptional staff of the estimated prices, searched from its level 82 (the filter Item level, checked): every
// level of its offers 82 or above.
const ilStaff = () => {
  const rows = [
    { v: "350", k: "ex", when: "2h ago", name: "Exalted Orb", level: 82 },
    { v: "0.5", k: "div", when: "1d ago", name: "Divine Orb", level: 84 },
    { v: "0.6", k: "div", when: "30min ago", name: "Divine Orb", level: 82 },
    { v: "0.7", k: "div", when: "4h ago", away: true, name: "Divine Orb", level: 86 },
    { v: "1", k: "div", when: "3d ago", name: "Divine Orb", level: 83 }].map(r => ({ ...r, stock: ilColumnLevel(r.level, 82) }));
  const block = offers({ count: "10 of 11 online", columns: ["Price", "ilvl", "Listed"], rows })
    .replace('class="offers three"', 'class="offers three app-ilvl"');
  return win(topBar(), item(STAFF),
    price({ estimate: true, values: ["0.6", "6", "435"], offers: "11 similar", note: "Median of the 5 cheapest similar offers." }),
    block, foot());
};

SECTIONS.unshift(["Item level of the offers (22v): lead C chosen, a column of the levels, faint under the level of the copied item, for the normal, magic and rare items", [
  ["Today · a rare bow, ilvl 81: the level of an offer only in its tooltip", ilBow("today")],
  ["Chosen · Lead C · a column of its own, each level white at the level of the copied item (81) or above, faint below", ilBow("C")],
  ["Chosen · Lead C · en français", ilBow("C", "fr")],
  ["Chosen · Lead C · an exceptional base searched from its level 82: every offer at 82 or above, all white", ilStaff()],
  ["Chosen · Normal, magic and rare items alone · a unique keeps its row as today (a waystone and a gem too)", ilHeadhunter(false)],
  ["Rejected · Lead A · the column, every level in weak text, as the stock of the currency exchange", ilBow("A")],
  ["Rejected · Lead B · after the name of the currency, after a faint dot, as « · not counted »", ilBow("B")],
  ["Rejected · Lead B · en français, the longest names: the name of the currency cut first", ilBow("B", "fr")],
  ["Rejected · Every item with a level · a unique shows it too", ilHeadhunter(true)],
]]);
