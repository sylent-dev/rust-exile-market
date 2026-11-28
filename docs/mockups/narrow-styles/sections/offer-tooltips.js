// Section Offer tooltips (22s): every case of the bottom of the tooltip of an offer (owner, 2026-11-28: Check on trade
// alone for an instant offer, both buttons for an offer in person).
// - Instant offer, decided (the owner's design, docs/wireframes/offer-tooltip.excalidraw, tuned with them on
//   2026-11-28): the bottom of the tooltip a band out to its edges, in two halves of the same width; on the left, on
//   a darker shade, "Instant buyout" and the gold very small under it (Manrope 500, no space between), both
//   centered, a bolt of 46 px at 10 % behind the text, 28 px right of the center of its last word, rising a little
//   above the darker shade; on the right, Check on trade on white; 4 px above and below. Rejected: the bolt and
//   "Instant buyout" with the gold under it, beside a pill (Buy b); the bolt and the gold without the words.
// - Offer in person, open: "whisper", Copy whisper alone, as today; "both", Copy whisper on white and Check on trade
//   beside it, on a row of their own under the status (the recommendation: Check on trade narrowed to the seller,
//   where the player signed in sends Direct Whisper without pasting); "trade", the same with Check on trade on white.
// An offer in person of a seller offline never shows: the searches ask for the sellers online or away, the setting
// having no Any.

VARIANTS.buttons = { label: "Offer in person (22s)", options: { whisper: "Copy whisper alone", both: "Both · Copy whisper white",
  trade: "Both · Check on trade white" }, fallback: "both" };
for (const key of ["buttons"]) chosen[key] = params.get(key) in VARIANTS[key].options ? params.get(key) : VARIANTS[key].fallback;

// Each window is drawn once per option of its control; the page shows the one chosen.
const otVariants = (key, windows) => Object.entries(windows).map(([option, html]) => `<div class="ot-v" data-${key}-v="${option}">${html}</div>`).join("");
document.head.insertAdjacentHTML("beforeend", `<style>${["buttons"].flatMap(key => Object.keys(VARIANTS[key].options).map(option =>
  `[data-${key}="${option}"] .ot-v[data-${key}-v]:not([data-${key}-v="${option}"]) { display: none; }`)).join("\n")}</style>`);

const OT_TEXT = {
  en: { instant: "Instant buyout", gold: "15.1K gold", trade: "Check on trade", whisper: "Copy whisper", copied: "Copied",
    failed: "Not copied, try again", online: "Online", away: "Away" },
  fr: { instant: "Achat immédiat", gold: "15.1K or", trade: "Voir sur l'échange", whisper: "Copier le whisper", copied: "Copié",
    failed: "Non copié, réessayer", online: "En ligne", away: "Absent" },
};

// The bottom of the tooltip of an offer of instant buyout: the bolt behind the last word ("buyout", "immédiat").
const otInstantFoot = lang => {
  const t = OT_TEXT[lang];
  const words = t.instant.split(" ");
  const last = words.pop();
  return `<div class="app-ib-foot"><div class="app-ib-kind"><span class="app-ib-stack"><span class="app-ib-name">${words.join(" ")} ` +
    `<span class="app-ib-last">${SS_BOLT(46)}<span>${last}</span></span></span>` +
    `<span class="app-ib-gold">${t.gold}</span></span></div><span class="app-ib-button">${t.trade}</span></div>`;
};

// The bottom of the tooltip of an offer in person, by option; `copy` "", "copied" or "failed".
const otPersonFoot = (lang, option, { status = "away", copy = "" } = {}) => {
  const t = OT_TEXT[lang];
  const main = option === "trade" ? "trade" : "whisper";
  const whisperText = copy === "copied" ? `${t.copied}${ICON.check(11)}` : copy === "failed" ? t.failed : t.whisper;
  const whisperClass = copy === "copied" ? "done" : copy === "failed" ? "is-copy-failed" : "";
  const whisper = `<span class="pill ${whisperClass} ${main === "whisper" && option !== "whisper" && copy !== "failed" ? "app-pill-main" : ""}">${whisperText}</span>`;
  const trade = `<span class="pill ${main === "trade" ? "app-pill-main" : ""}">${t.trade}</span>`;
  const dot = `<span class="status s-${status}"><i></i>${t[status]}</span>`;
  return option === "whisper" ? `${dot}${whisper}` : `${dot}</div><div class="tt-foot app-both-row">${whisper}${trade}`;
};

// A window with the tooltip of the row `hover` pinned: an offer of instant buyout, or one in person in each option of
// the control.
const otInstantWin = (lang, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(otInstantFoot(lang), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);
const otWin = (lang, key, foot, hover, extra = {}) => otVariants(key, Object.fromEntries(Object.keys(VARIANTS[key].options).map(option => {
  const tip = ssTip(foot(option), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra });
  return [option, ssWin(ssOffers({ lang, tooltip: tip, hover }), lang)];
})));

SECTIONS.unshift(["Offer tooltips (22s): every case, the instant offer decided, the offer in person a choice of the header", [
  ["Chosen · Instant buyout", otInstantWin("en", 4)],
  ["Chosen · Instant buyout · en français", otInstantWin("fr", 4)],
  ["Chosen · Instant buyout · far below the market price", otInstantWin("en", 4, { suspicious: true })],
  ["In person · away", otWin("en", "buttons", option => otPersonFoot("en", option), 3)],
  ["In person · online, far below the market price", otWin("en", "buttons", option => otPersonFoot("en", option, { status: "online" }), 0, { suspicious: true, price: "6", currency: "ex", below: true })],
  ["In person · the whisper copied (2 seconds)", otWin("en", "buttons", option => otPersonFoot("en", option, { copy: "copied" }), 3)],
  ["In person · the whisper not copied (the clipboard busy)", otWin("en", "buttons", option => otPersonFoot("en", option, { copy: "failed" }), 3)],
  ["In person · en français", otWin("fr", "buttons", option => otPersonFoot("fr", option), 3)],
]]);
