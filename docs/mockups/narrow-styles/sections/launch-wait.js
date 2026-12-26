// Section The wait at the launch (22ag): the application closed while the trade site asks to wait (its limits, 22p4, or
// the wait of a refusal, 22k) and launched again keeps that wait, but the search block looks ready until the first
// click, or the first press of the hotkey, which is held back. Now the block tells the wait from the first item copied,
// and a refusal still running leaves the searches of the hotkey to a click, as one of the session does (22aa, F1).
// Settled before: the lines of a limit (22aa, W1): the usual line under a short wait, the yellow one past a minute.
// The code had kept the usual line past a minute too, before the first search: brought to W1 by this step.
// The line during the long wait of a refusal, whose block takes no click until its end. Chosen (owner, 2026-12-26): 1.
// 1. The yellow line of any long wait, which says when to come back; then, from the last minute, the line of a
//    refusal (F1), which says what to do. The two lines exist already.
// 2. The line of a refusal from the launch to the end: "click to search" for 28 minutes, over a block that takes no
//    click.
// 3. The yellow line of a refusal without a limit (22c), which names the refusal; then F1 as in 1. It tells the player
//    more, but the same wait reads "Trade site limit reached" over a list of offers.
// The words of the line of a limit (owner, 2026-12-26; written and measured with the minutes as "28min", before
// they became "28m", 10 px shorter: sections/countdown-block.js): "Trade site limit reached: next search in
// 28min.", a sentence that says why the player waits, where "Trade site limit: next search in 28min." was a label.
// One text wherever the line shows, the wait of a refusal kept included: for the player a refusal asks the same
// thing, to wait.
// Its French words: the line has 348 px at the default width of the window (420 px) and 288 px at the smallest
// (360 px), and the application cuts with "…" what doesn't fit (measured in this page on 2026-12-26: the English line
// 244 px; the French line before, "Limite du site d'échange : …", 316 px, cut at 360 px already). Chosen (owner,
// 2026-12-26): A, and a line cut shows whole in a tooltip, as the other texts cut.
// A. "Limite du site atteinte" (304 px): whole at 420 px, cut at 360 px as the line before; "le site" for the trade
//    site.
// B. "Limite atteinte" (265 px): whole at both widths; it no longer says whose limit it is. Rejected.
// C. "Limite du site d'échange atteinte" (362 px), word for word: cut at the default width already. Rejected.

const LW_REFUSED = {
  en: wait => `Refused by the trade site: next search in ${wait}.`,
  fr: wait => `Refus du site d'échange\u00a0: prochaine recherche dans ${wait}.`,
};
const LW_LIMIT = {
  en: wait => `Trade site limit reached: next search in ${wait}.`,
  fr: wait => `Limite du site atteinte\u00a0: prochaine recherche dans ${wait}.`,
};
// The status bar of a long wait, then that of a launch without a search yet.
const LW_FOOT = {
  en: wait => foot(`poe2scout 12m ago · GGG trade: ${wait ? `next search in ${wait}` : "no search yet"}`),
  fr: wait => foot(`poe2scout il y a 12m · GGG trade\u00a0: ${wait ? `prochaine recherche dans ${wait}` : "pas encore de recherche"}`),
};

// The bow copied first after the launch, `line` in the title row of its offers, the countdown `wait` in the block;
// `long`, a wait told by the status bar too; `narrow`, the window at its smallest width, 360 px.
const lwWin = (line, wait, { lang = "en", long = true, narrow = false } = {}) => {
  const fr = lang === "fr";
  const head = asHead(line, wait, { fr, kind: long && !line.startsWith(asLang(fr).leftToClick) ? "warn" : "" });
  const shown = win(topBar(), item(fr ? EC_BOW_FR : BOW_RARE), ecPrice(lang), head, LW_FOOT[lang](long ? wait : ""));
  return narrow ? shown.replace(`class="win"`, `class="win" style="width: 360px"`) : shown;
};
// A window at its smallest width: its line on one row, as the application draws it, cut with "…" when too long and
// then whole in a tooltip.
const lwNarrowWin = (line, lang) => lwWin(line, "28m", { lang, narrow: true })
  .replace(`<span class="title-stack">`, `<span class="title-stack" style="min-width: 0">`)
  .replace(`<span class="age `, `<span style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis" ` +
    `onmouseenter="this.title = this.scrollWidth > this.clientWidth ? this.textContent : ''" class="age `);

SECTIONS.unshift(["The wait at the launch (22ag): the application launched again while the trade site asks to wait", [
  ["Chosen · the words « limite atteinte » · the French line at the smallest width, 360 px: cut, whole in its tooltip", lwNarrowWin(LW_LIMIT.fr("28m"), "fr")],
  ["Chosen · the words « limit reached » · the English line at the smallest width, 360 px: whole, no tooltip", lwNarrowWin(LW_LIMIT.en("28m"), "en")],
  ["Before · a refusal asks 28m more: the block looks ready, the wait only shows once clicked", win(topBar(), item(BOW_RARE), ecPrice("en"), offers({ state: "idle" }), LW_FOOT.en(""))],
  ["Chosen · 1 · a refusal, 28m left: the line of any long wait, when to come back", lwWin(LW_LIMIT.en("28m"), "28m")],
  ["Chosen · 1 · its last minute, then until a click is answered: what to do", lwWin(AS_TEXT.en.leftToClick, "52s", { long: false })],
  ["Rejected · 2 · a refusal, 28m left: « click to search » from the launch, over a block that takes no click", lwWin(AS_TEXT.en.leftToClick, "28m")],
  ["Rejected · 3 · a refusal, 28m left: the refusal named, then the last minute as in 1", lwWin(LW_REFUSED.en("28m"), "28m")],
  ["Chosen · 1 · en français", lwWin(LW_LIMIT.fr("28m"), "28m", { lang: "fr" })],
  ["Rejected · 2 · en français", lwWin(AS_TEXT.fr.leftToClick, "28m", { lang: "fr" })],
  ["Rejected · 3 · en français", lwWin(LW_REFUSED.fr("28m"), "28m", { lang: "fr" })],
  ["Settled in 22aa · a limit of the trade site, not a refusal, 4m left: the same yellow line", lwWin(LW_LIMIT.en("4m"), "4m")],
  ["Settled in 22aa · launched again 2s after a search: the usual line, the countdown", lwWin(AS_TEXT.en.hint, "8s", { long: false })],
  ["The rule", ssCard("What a launch keeps of a wait", [
    "The block tells the wait from the first item copied, by the hotkey or by Ctrl+C: nothing to click to learn it.",
    "After a limit, the hotkey searches the next item by itself once the wait is over, as today.",
    "After a refusal still running at the launch, a click alone searches, until the trade site answers one: before, one search of the hotkey could leave by itself at the end of that wait.",
    "The refusal kept may be that of the download of the item names, not of a search: the file doesn't tell which, so « The last search failed » may name the wrong one.",
    "Not told at once: a refusal met during the session by the download of the item names, or by another Exile Market.",
  ])],
]]);
