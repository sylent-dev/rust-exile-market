// Section Offer tooltips (22s): every case of the bottom of the tooltip of an offer (owner, 2026-11-28: Check on trade
// alone for an instant offer, both buttons for an offer in person).
// - Instant offer, decided (the owner's design, docs/wireframes/offer-tooltip.excalidraw, tuned with them on
//   2026-11-28): the bottom of the tooltip a band out to its edges, in two halves of the same width; on the left, on
//   a darker shade, "Instant buyout" and the gold very small under it (Manrope 500, no space between), both
//   centered, a bolt of 46 px at 10 % behind the text, 28 px right of the center of its last word, rising a little
//   above the darker shade; on the right, Check on trade on white; 4 px above and below. Rejected: the bolt and
//   "Instant buyout" with the gold under it, beside a pill (Buy b); the bolt and the gold without the words.
// - Offer in person, decided (owner, 2026-11-28: "take my style", both buttons): the status on its line just under the
//   modifiers, a large circle of its color at 10 % behind its last word as the bolt of an instant offer; under it the
//   band, Check on trade on the darker shade on the left, centered in it, Copy whisper on white on the right.
//   Rejected: the status in the band with Check on trade very small under it (A); three cells, the status, Check on
//   trade and Copy whisper, whose labels wrap on two lines at 300 px.
// - Hover, open, three windows of each tooltip to try under the pointer (owner, 2026-11-28: rather than a control),
//   for every button of the band: "shade", the white a shade darker, a dark cell a shade
//   lighter (the pills: a shade lighter); "grow", the shade and the label growing by 4 % with a slight overshoot,
//   like the icon of the search block; "bolt", the shade, and the bolt of an instant offer, or the circle of the status, lighting up to 30 %.
// An offer in person of a seller offline never shows: the searches ask for the sellers online or away, the setting
// having no Any.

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
  const whisper = `<span class="app-ib-button ${copy === "failed" ? "is-failed" : ""}"><span>${whisperText}</span></span>`;
  // The status as the bolt of an instant offer (owner, 2026-11-28): a large circle of its color at 10 % behind its last
  // word, in place of the small dot.
  const statusWords = t[status].split(" ");
  const statusLast = statusWords.pop();
  const dot = `<span class="app-ib-status s-${status}">${statusWords.length ? `${statusWords.join(" ")} ` : ""}` +
    `<span class="app-ib-last"><i class="app-ib-orb"></i><span>${statusLast}</span></span></span>`;
  return `<div class="app-ib-above">${dot}</div><div class="app-ib-foot"><span class="app-ib-cell is-dark"><span>${t.trade}</span></span>${whisper}</div>`;
};

// A window with the tooltip of the row `hover` pinned: an offer of instant buyout, or one in person.
const otInstantWin = (lang, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(otInstantFoot(lang), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);
const otWin = (lang, foot, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(foot, { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);

SECTIONS.unshift(["Offer tooltips (22s): every case, the instant offer and the offer in person decided", [
  ["Chosen · Instant buyout", otInstantWin("en", 4)],
  ["Chosen · Instant buyout · en français", otInstantWin("fr", 4)],
  ["Chosen · Instant buyout · far below the market price", otInstantWin("en", 4, { suspicious: true })],
  ["Chosen · In person · away", otWin("en", otPersonFoot("en"), 3)],
  ["Chosen · In person · online, far below the market price", otWin("en", otPersonFoot("en", { status: "online" }), 0, { suspicious: true, price: "6", currency: "ex", below: true })],
  ["Chosen · In person · the whisper copied (2 seconds)", otWin("en", otPersonFoot("en", { copy: "copied" }), 3)],
  ["Chosen · In person · the whisper not copied (the clipboard busy)", otWin("en", otPersonFoot("en", { copy: "failed" }), 3)],
  ["Chosen · In person · en français", otWin("fr", otPersonFoot("fr"), 3)],
]]);

// The hover, to try under the pointer: each window keeps its tooltip open, its buttons live.
const otHover = (kind, html) => `<div class="hv-${kind}">${html}</div>`;
const OT_HOVERS = [["shade", "Shade: the white a shade darker, the darker shade a shade lighter"],
  ["grow", "Shade + grow: the label grows by 4 % with a slight overshoot"],
  ["bolt", "Shade + the bolt or the circle lights up to 30 %"]];
SECTIONS.unshift(["Offer tooltips, hover (22s): put the pointer on the buttons of the tooltips", [
  ...OT_HOVERS.map(([kind, text]) => [`Instant buyout · ${text}`, otHover(kind, otInstantWin("en", 4))]),
  ...OT_HOVERS.map(([kind, text]) => [`In person · ${text}`, otHover(kind, otWin("en", otPersonFoot("en"), 3))]),
]]);
