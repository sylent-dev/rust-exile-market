// Section The wait at the launch (22ag): the application closed while the trade site asks to wait (its limits, 22p4, or
// the wait of a refusal, 22k) and launched again keeps that wait, but the search block looks ready until the first
// click, or the first press of the hotkey, which is held back. Now the block tells the wait from the first item copied,
// and a refusal still running leaves the searches of the hotkey to a click, as one of the session does (22aa, F1).
// Settled before: the lines of a limit (22aa, W1): the usual line under a short wait, the yellow one past a minute.
// The code had kept the usual line past a minute too, before the first search: brought to W1 by this step.
// Open: the line during the long wait of a refusal, whose block takes no click until its end. Claude Code's advice
// first:
// 1. The yellow line of any long wait, which says when to come back; then, from the last minute, the line of a
//    refusal (F1), which says what to do. The two lines exist already.
// 2. The line of a refusal from the launch to the end: "click to search" for 28 minutes, over a block that takes no
//    click.
// 3. The yellow line of a refusal without a limit (22c), which names the refusal; then F1 as in 1. It tells the player
//    more, but the same wait reads "Trade site limit" in the status bar and over a list of offers.

const LW_REFUSED = {
  en: wait => `Refused by the trade site: next search in ${wait}.`,
  fr: wait => `Refus du site d'échange\u00a0: prochaine recherche dans ${wait}.`,
};
const LW_LIMIT = {
  en: wait => `Trade site limit: next search in ${wait}.`,
  fr: wait => `Limite du site d'échange\u00a0: prochaine recherche dans ${wait}.`,
};
// The status bar of a long wait, then that of a launch without a search yet.
const LW_FOOT = {
  en: wait => foot(`poe2scout 12min ago · GGG trade: ${wait ? `next search in ${wait}` : "no search yet"}`),
  fr: wait => foot(`poe2scout il y a 12min · GGG trade\u00a0: ${wait ? `prochaine recherche dans ${wait}` : "pas encore de recherche"}`),
};

// The bow copied first after the launch, `line` in the title row of its offers, the countdown `wait` in the block;
// `long`, a wait told by the status bar too.
const lwWin = (line, wait, { lang = "en", long = true } = {}) => {
  const fr = lang === "fr";
  const head = asHead(line, wait, { fr, kind: long && !line.startsWith(asLang(fr).leftToClick) ? "warn" : "" });
  return win(topBar(), item(fr ? EC_BOW_FR : BOW_RARE), ecPrice(lang), head, LW_FOOT[lang](long ? wait : ""));
};

SECTIONS.unshift(["The wait at the launch (22ag): the application launched again while the trade site asks to wait", [
  ["Today · a refusal asks 28min more: the block looks ready, the wait only shows once clicked", win(topBar(), item(BOW_RARE), ecPrice("en"), offers({ state: "idle" }), LW_FOOT.en(""))],
  ["To decide · 1 (advice) · a refusal, 28min left: the line of any long wait, when to come back", lwWin(LW_LIMIT.en("28min"), "28min")],
  ["To decide · 1 (advice) · its last minute, then until a click is answered: what to do", lwWin(AS_TEXT.en.leftToClick, "52s", { long: false })],
  ["To decide · 2 · a refusal, 28min left: « click to search » from the launch, over a block that takes no click", lwWin(AS_TEXT.en.leftToClick, "28min")],
  ["To decide · 3 · a refusal, 28min left: the refusal named, then the last minute as in 1", lwWin(LW_REFUSED.en("28min"), "28min")],
  ["1 · en français", lwWin(LW_LIMIT.fr("28min"), "28min", { lang: "fr" })],
  ["2 · en français", lwWin(AS_TEXT.fr.leftToClick, "28min", { lang: "fr" })],
  ["3 · en français", lwWin(LW_REFUSED.fr("28min"), "28min", { lang: "fr" })],
  ["Settled in 22aa · a limit of the trade site, not a refusal, 4min left: the same yellow line", lwWin(LW_LIMIT.en("4min"), "4min")],
  ["Settled in 22aa · launched again 2s after a search: the usual line, the countdown", lwWin(AS_TEXT.en.hint, "8s", { long: false })],
  ["The rule", ssCard("What a launch keeps of a wait", [
    "The block tells the wait from the first item copied, by the hotkey or by Ctrl+C: nothing to click to learn it.",
    "After a limit, the hotkey searches the next item by itself once the wait is over, as today.",
    "After a refusal still running at the launch, a click alone searches, until the trade site answers one: before, one search of the hotkey could leave by itself at the end of that wait.",
    "The refusal kept may be that of the download of the item names, not of a search: the file doesn't tell which, so « The last search failed » may name the wrong one.",
    "Not told at once: a refusal met during the session by the download of the item names, or by another Exile Market.",
  ])],
]]);
