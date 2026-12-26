// Section The countdown of the wait: the waiting block wrote its countdown on one line, "28min". Decided by the owner
// (2026-12-26): the number in bold and, under it as a subtitle, its unit in small capitals, MIN or SEC, the same in
// every language; both in the weak color of the block, which isn't clickable; and the minutes written "28m" wherever
// a text tells a time (the line of a limit, the status bar, the tooltip of the block, the ages). Every window of the
// page draws it so (`waitBlock`, js/offers.js; css/offers.css).
// Its sizes, tuned by the owner with sliders: the number 16 px in extra bold, the unit 7.5 px in regular (a thinner
// one, 300, set aside: the application embeds Manrope in 400, 600 and 800), 2 px between them.
// Set aside: the whole word under the number (MINUTES, SECONDS, SECONDES in French): less pretty to the owner, and a
// plural to settle on a component that changes every second ("1 MINUTE").
// With "28m" each line is 10 px shorter than the measures of the section below: the French line of a limit, 294 px,
// is still cut at the smallest width (288 px), and keeps its tooltip.

// The windows as before: the countdown on one line, and the minutes written "min" in the texts.
const cdBefore = shown => shown
  .replace(/<span class="app-countdown-number">(\d+)<\/span><span class="app-countdown-unit">(min|sec)<\/span>/,
    (block, count, unit) => `${count}${unit === "min" ? "min" : "s"}`)
  .replace(/(\d+)m\b(?![^<]*>)/g, "$1min");
// The offers of the Headhunter, 8 seconds before the next search.
const cdOffersWin = () => win(topBar(), item(HH), price(HH_PRICE), offers(HH_OFFERS), foot());

SECTIONS.unshift(["The countdown of the wait: the number in bold over MIN or SEC, and the minutes written « 28m »", [
  ["Chosen · 28 minutes: the number over MIN; the texts say « 28m »", lwWin(LW_LIMIT.en("28m"), "28m")],
  ["Chosen · the last minute, in seconds", lwWin(AS_TEXT.en.leftToClick, "52s", { long: false })],
  ["Chosen · en français: the same MIN and SEC",
    lwWin(LW_LIMIT.fr("28m"), "28m", { lang: "fr" }) + lwWin(AS_TEXT.fr.leftToClick, "52s", { lang: "fr", long: false })],
  ["Chosen · a wait of three digits, and of one minute",
    lwWin(LW_LIMIT.en("120m"), "120m") + lwWin(AS_TEXT.en.leftToClick, "1m", { long: false })],
  ["Chosen · after a search; the ages say « 2m ago »", cdOffersWin()],
  ["Before · « 28min » on one line, in the block and in the texts", cdBefore(lwWin(LW_LIMIT.en("28m"), "28m"))],
  ["Before · after a search: « 8s » beside the count of the offers", cdBefore(cdOffersWin())],
]]);
