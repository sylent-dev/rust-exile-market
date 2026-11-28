// Section Offer tooltips (22s): every case of the bottom of the tooltip of an offer (owner, 2026-11-28: Check on trade
// alone for an instant offer, both buttons for an offer in person).
// - Instant offer, decided (the owner's design, docs/wireframes/offer-tooltip.excalidraw, tuned with them on
//   2026-11-28): the bottom of the tooltip a band out to its edges, in two halves of the same width; on the left, on
//   a darker shade, "Instant buyout" and the gold very small under it (Manrope 500, no space between), both
//   centered, a bolt of 46 px at 10 % behind the text, 28 px right of the center of its last word, rising a little
//   above the darker shade; on the right, Check on trade on white; 4 px above and below. Rejected: the bolt and
//   "Instant buyout" with the gold under it, beside a pill (Buy b); the bolt and the gold without the words.
// - Offer in person, decided (owner, 2026-11-28: "take my style", both buttons): the status on its line just under the
//   modifiers, its small dot before it as before; under it the band, Check on trade on the darker shade on the left,
//   centered in it, Copy whisper on white on the right; on the gray of the controls while the seller is away, so that
//   the tooltip tells the absence (owner, 2026-11-28). Rejected: the status in the band with Check on trade very small
//   under it; three cells, whose labels wrap at 300 px; the status as a large faint circle behind its word, as the bolt.
// - The bands of both tooltips of the same height, for coherence (owner, 2026-11-28).
// - Hover, decided (owner, 2026-11-28): the label of a button of the band grows by 4 % with a slight overshoot, and on
//   an instant offer the bolt lights up to 30 % while Check on trade is under the pointer; no shade. Rejected: the
//   shade alone; the shade with either.
// An offer in person of a seller offline never shows: the searches ask for the sellers online or away, the setting
// having no Any.

// The gray of Copy whisper while the seller is away, a control of the header to try live (owner, 2026-11-28): the
// grays of the interface and two between them.
const OT_GRAYS = { control: ["Control #1d242d", "#1d242d"], mid: ["Between #242c36", "#242c36"], line: ["Control line #2a3440", "#2a3440"],
  light: ["Lighter #323d4a", "#323d4a"], lighter: ["Lightest #3c4856", "#3c4856"] };
VARIANTS.awayGray = { label: "Away gray (22s)", options: Object.fromEntries(Object.entries(OT_GRAYS).map(([key, [label]]) => [key, label])), fallback: "control" };
chosen.awayGray = params.get("awayGray") in VARIANTS.awayGray.options ? params.get("awayGray") : VARIANTS.awayGray.fallback;
document.head.insertAdjacentHTML("beforeend", `<style>${Object.entries(OT_GRAYS).map(([key, [, color]]) =>
  `[data-away-gray="${key}"] .app-ib-button.is-quiet { background: ${color}; }`).join("\n")}</style>`);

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
    `<span class="app-ib-gold">${t.gold}</span></span></div><span class="app-ib-button"><span>${t.trade}</span></span></div>`;
};

// The bottom of the tooltip of an offer in person; `copy` "", "copied" or "failed".
const otPersonFoot = (lang, { status = "away", copy = "" } = {}) => {
  const t = OT_TEXT[lang];
  const whisperText = copy === "copied" ? `${t.copied}${ICON.check(12)}` : copy === "failed" ? t.failed : t.whisper;
  // A seller away (owner, 2026-11-28): no white, the whisper being less likely to be answered; Copy whisper on the gray
  // of the controls, the darker shade staying Check on trade's. A copy that failed keeps the fill of its button, its
  // words in red (a darker red on white).
  const whisper = `<span class="app-ib-button ${status === "away" ? "is-quiet" : ""} ${copy === "failed" ? "is-failed" : ""}"><span>${whisperText}</span></span>`;
  const dot = `<span class="app-ib-status s-${status}"><i></i>${t[status]}</span>`;
  return `<div class="app-ib-above">${dot}</div><div class="app-ib-foot"><span class="app-ib-cell is-dark"><span>${t.trade}</span></span>${whisper}</div>`;
};

// A window with the tooltip of the row `hover` pinned: an offer of instant buyout, or one in person.
const otInstantWin = (lang, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(otInstantFoot(lang), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);
const otWin = (lang, foot, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(foot, { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);

SECTIONS.unshift(["Offer tooltips (22s): every case, both decided, their buttons live under the pointer", [
  ["Chosen · Instant buyout", otInstantWin("en", 4)],
  ["Chosen · Instant buyout · en français", otInstantWin("fr", 4)],
  ["Chosen · Instant buyout · far below the market price", otInstantWin("en", 4, { suspicious: true })],
  ["Chosen · In person · away", otWin("en", otPersonFoot("en"), 3)],
  ["Chosen · In person · online, far below the market price", otWin("en", otPersonFoot("en", { status: "online" }), 0, { suspicious: true, price: "6", currency: "ex", below: true })],
  ["Chosen · In person · the whisper copied (2 seconds)", otWin("en", otPersonFoot("en", { copy: "copied" }), 3)],
  ["Chosen · In person · away: the whisper not copied (the clipboard busy)", otWin("en", otPersonFoot("en", { copy: "failed" }), 3)],
  ["Chosen · In person · online: the whisper not copied (the clipboard busy)", otWin("en", otPersonFoot("en", { status: "online", copy: "failed" }), 0, { price: "6", currency: "ex", below: true })],
  ["Chosen · In person · online: the whisper copied", otWin("en", otPersonFoot("en", { status: "online", copy: "copied" }), 0, { price: "6", currency: "ex", below: true })],
  ["Chosen · In person · en français", otWin("fr", otPersonFoot("fr"), 3)],
]]);
