// Section Auto-search (22aa, owner, 2026-12-14, the request of a player): the price-check hotkey starts the first
// search of the item it copies, when the trade site allows one, so that the estimate of a rare comes without a click.
// Decided by the owner on 2026-12-14: on at first, with a setting that turns it off; the items to estimate only (rare,
// magic and normal items, jewels, skill gems), a currency and a unique having their price of poe2scout at once;
// before the release v0.4.0. Claude Code's advice, left as it is by the owner's answers: by the hotkey only, never by
// Ctrl+C (the main window, a text copied elsewhere); the first search of an item only, an item remembered showing its
// last offers; through the gate of every search, so that the limits and the 10 seconds after a search hold as for a
// click; the search leaving with the values the filters start with (22y).
// Open, one group of windows each, Claude Code's advice first:
// 1. The setting: A, "Search the offers on the hotkey" (it names what starts the search, so that a Ctrl+C that
//    doesn't search reads as expected); B, "Auto-search offers" (the owner's example); C, "Estimate at once" (the
//    gain). First under Search, being the one that changes what each copy does.
// 2. The line of the price block while the search the hotkey started runs: P1, none, the dashes alone, the spinner
//    of the offers block telling the search (for a click too); P2, "Search the offers below to estimate its price."
//    as for a click today, which asks the player for what is already under way.
// 3. A wait that holds the search back (the 10 seconds after a search, a limit of the trade site): W1, as a click
//    today, the countdown in the block, then the white block, the player clicking; W2, the search started at the end
//    of the wait if the item is still shown, which spends a search every 10 seconds while the loot is sorted.
// 4. An item to estimate none of whose filters compares it (a rare jewel, a rare with the pseudo totals hidden): N1,
//    not searched by itself, the line asking for a stat as today; N2, its base searched, offers that tell no price of
//    its own (no estimate). By N1, the hotkey searches exactly where the search block would beat (22n).
// 5. The line before the first search, "One search per click, within the limits of the trade site.": H1, kept
//    wherever the block waits for a click (still true there); H2, "The hotkey searches at once, then one search per
//    click." while the setting is on.
// Chosen (owner, 2026-12-16): every advice, A, P1, W1, N1 and H1.
// 6. After a failure or a refusal (first code review of 22aa2, owner's go on 2026-12-16): once a search failed or was
//    refused by the trade site (429, 403), the hotkey searches nothing by itself, whatever the item it copies, until
//    the trade site answers a search again, which takes a click. Decided; what the next item says, since its block looks ready
//    and the player expects the hotkey to search: F1, one line in place of "One search per click…", in its faint
//    color, that says why and what to do; F2, the same line in the color of the limits of the trade site; F3, nothing
//    new, the line and the beat of today. Chosen (owner, 2026-12-16): F1. Its first text, "The last search failed:
//    the hotkey waits for a click.", read oddly to the owner: a hotkey waits for nothing. Its text: T1, what happened
//    and what to do, without the hotkey; T2, the search on the hotkey named as its setting names it, and said paused.
//    Chosen (owner, 2026-12-16): T1.

const AS_TEXT = {
  en: {
    labels: { a: "Search the offers on the hotkey", b: "Auto-search offers", c: "Estimate at once" },
    help: "With the hotkey, an item to estimate is searched at once, within the limits of the trade site.",
    hint: "One search per click, within the limits of the trade site.",
    hintOn: "The hotkey searches at once, then one search per click.",
    held: wait => `Search started by the hotkey in ${wait}.`,
    leftToClick: "The last search failed: click to search.",
    leftToClickPaused: "Search on the hotkey paused after a failure: click to search.",
  },
  fr: {
    labels: { a: "Chercher les offres au raccourci", b: "Recherche automatique des offres", c: "Estimer tout de suite" },
    help: "Au raccourci, un objet à estimer est cherché tout de suite, dans les limites du site d'échange.",
    hint: "Une recherche par clic, dans les limites du site d'échange.",
    hintOn: "Le raccourci cherche tout de suite, puis une recherche par clic.",
    held: wait => `Recherche lancée par le raccourci dans ${wait}.`,
    leftToClick: "La dernière recherche a échoué\u00a0: cliquez pour chercher.",
    leftToClickPaused: "Recherche au raccourci en pause après un échec\u00a0: cliquez.",
  },
};
const asLang = fr => AS_TEXT[fr ? "fr" : "en"];

// The settings of 22ac at their first size, the row of the setting first under Search, checked (`on`).
const asSettings = ({ lead = "a", fr = false, on = true } = {}) => {
  const t = asLang(fr);
  const label = `<span class="label">${PT_TEXT[fr ? "fr" : "en"].label}</span>`;
  return kfSettings({ fr, first: true }).replace(label, `${label}${cgRow(on, t.labels[lead], t.help)}`);
};

// The title row of the offers before their search, `line` under the label, the countdown `wait` in the block.
const asHead = (line, wait, { fr = false, kind = "" } = {}) =>
  `<div class="band b"><div class="head flat-head idle-head"><span class="title-stack"><span class="label">${fr ? "Offres" : "Offers"}</span>` +
  `<span class="age ${kind}">${line}</span></span><div class="again waiting" title="${fr ? "Prochaine recherche dans" : "Next search in"} ${wait}">${wait}</div></div></div>`;
// The price block before the estimate, without its line (P1).
const asDashes = lang => ecPrice(lang).replace(/<div class="line muted">[\s\S]*?<\/div>/, "");

// The bow copied by the hotkey: its price block `block`, its offers `offersHtml`.
const asWin = (block, offersHtml, sample = BOW_RARE) => win(topBar(), item(sample), block, offersHtml, foot());
// The bow copied by the hotkey while the searches are left to a click (6): its search block beats (a click on the
// window plays it again), `line` under the label of the offers in the color `kind`.
const asLeftToClick = (line, { fr = false, kind = "" } = {}) => {
  const lang = fr ? "fr" : "en";
  return ecWin(fr ? EC_BOW_FR : BOW_RARE, lang, ecPrice(lang), "ring")
    .replace(`class="age ">${asLang(fr).hint}`, `class="age ${kind}">${line}`);
};
// What the base of the bow alone finds (N2): any bow of its base, cheapest first; the listed times are samples.
const AS_BASE_ROWS = [{ v: "1", k: "ex", when: "3h ago" }, { v: "1", k: "ex", when: "1d ago" }, { v: "2", k: "ex", when: "5h ago" },
  { v: "3", k: "ex", when: "2d ago", away: true }, { v: "5", k: "ex", when: "6h ago" }];

SECTIONS.unshift(["Auto-search (22aa): A, P1, W1, N1, H1, then F1 and T1 chosen, the hotkey starts the first search of an item to estimate", [
  // 6. After a failure or a refusal: what the next item says. The last decided, so first.
  ["Chosen · F1, T1 · the next item by the hotkey after a failed search: nothing leaves, the block beats, one faint line", asLeftToClick(AS_TEXT.en.leftToClick)],
  ["Chosen · F1, T1 · en français", asLeftToClick(AS_TEXT.fr.leftToClick, { fr: true })],
  ["Chosen · F1, T1 · while the wait of a refusal lasts: the same line, the countdown", asWin(ecPrice("en"), asHead(AS_TEXT.en.leftToClick, "52s"))],
  ["Unchanged · a search fails, or the trade site refuses it: the message of its item", asWin(ecPrice("en"), offers({ state: "unreachable" }))],
  ["Rejected · T2 · the search on the hotkey, named as in the settings, said paused", asLeftToClick(AS_TEXT.en.leftToClickPaused)],
  ["Rejected · F2 · the line in the color of the limits of the trade site", asLeftToClick(AS_TEXT.en.leftToClick, { kind: "warn" })],
  ["Rejected · F3 · nothing new: the line of today, the beat alone says to click", asLeftToClick(AS_TEXT.en.hint)],
  ["The rule, decided", ssCard("After a failure or a refusal, the hotkey leaves the searches to a click", [
    "Once a search failed (no answer, an error of the trade site) or was refused (429, 403), the hotkey searches nothing by itself, whatever the item it copies: it would send requests nobody clicked to a trade site that may be turning the application down.",
    "A click the trade site answers ends it, even with no offer: the hotkey searches again from the next item.",
    "A wait where nothing was sent (the 10 seconds, a limit known) changes nothing: W1, as chosen.",
    "The line (F1, T1) takes the place of « One search per click… » wherever that line shows, while the hotkey would search (turned on, its setting on) and is held back; otherwise the line of today.",
  ])],
  // 1. The setting.
  ["Chosen · A · the setting first under Search, on at first: it names what starts the search", asSettings()],
  ["Chosen · A · en français", asSettings({ fr: true })],
  ["Rejected · B · « Auto-search offers », the owner's example", asSettings({ lead: "b" })],
  ["Rejected · C · « Estimate at once », the gain", asSettings({ lead: "c" })],
  // 2. The search under way.
  ["Chosen · P1 · the hotkey on a rare: the search leaves at once, no beat; the dashes alone in the price block", asWin(asDashes("en"), offers({ state: "loading" }))],
  ["Rejected · P2 · the line of a click kept while the search runs: it asks for what is under way", asWin(ecPrice("en"), offers({ state: "loading" }))],
  ["Chosen · then the estimate, without a click (the owner's Breach ring, measured in 22y)", fsRingWin(90, { found: FS_FOUND[90] })],
  // 3. A wait that holds the search back.
  ["Chosen · W1 · copied 2 s after a search: as a click today, the countdown, then the white block, a click to search", asWin(ecPrice("en"), asHead(AS_TEXT.en.hint, "8s"))],
  ["Rejected · W2 · the search starts by itself at the end of the wait, if the item is still shown", asWin(asDashes("en"), asHead(AS_TEXT.en.held("8s"), "8s"))],
  ["Chosen · W1 · a long limit of the trade site: as today, never searched by itself at its end", asWin(ecPrice("en"), offers({ state: "wait" }))],
  // 4. No filter compares the item.
  ["Chosen · N1 · nothing compares the bow: not searched, the line asks for a stat, as today", asWin(ecPrice("en", { line: "check" }), offers({ state: "idle" }))],
  ["Rejected · N2 · its base searched: any bow of its base, no estimate", asWin(ecPrice("en", { line: "check" }),
    offers({ count: "10 of 2,431", columns: ["Price", "Listed"], rows: AS_BASE_ROWS, age: "searched just now" }))],
  // 5. The line before the first search.
  ["Chosen · H1 · Ctrl+C in the main window: as today, the line, the block beating twice (click to play it again)", ecWin(BOW_RARE, "en", ecPrice("en"), "ring")],
  ["Rejected · H2 · the line while the setting is on", ecWin(BOW_RARE, "en", ecPrice("en"), "ring").replace(AS_TEXT.en.hint, AS_TEXT.en.hintOn)],
  ["Unchanged and the cost", ssCard("What the hotkey doesn't search, and what it costs", [
    "Never searched by itself: a currency and a unique (their price of poe2scout shows at once), an item copied by Ctrl+C, an item remembered with its offers (its last offers show), the setting off.",
    "Each search goes through the gate of a click: nothing leaves while a wait is left or an answer awaited, so never more than the limits allow a click (30 searches per 5 minutes).",
    "Sorting the loot with the hotkey spends the budget on items nobody would have searched: the search the player wants may then wait.",
    "Exiled Exchange 2 searches at its hotkey a unique, a charm, a relic, an unidentified or veiled item and an item whose category has no id on the trade site; a rare of an ordinary category waits for its button.",
  ])],
]]);
