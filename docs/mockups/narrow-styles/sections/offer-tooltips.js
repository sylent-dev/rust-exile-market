// Section Offer tooltips (22s): every case of the bottom of the tooltip of an offer (owner, 2026-11-28: Check on trade
// alone for an instant offer, both buttons for an offer in person).
// - Instant offer, decided (the owner's design, docs/wireframes/offer-tooltip.excalidraw, tuned with them on
//   2026-11-28): the bottom of the tooltip a band out to its edges, in two halves of the same width; on the left, on
//   a darker shade, "Instant buyout" and the gold very small under it (Manrope 500, no space between), both
//   centered, a bolt of 46 px at 10 % behind the text, 28 px right of the center of its last word, rising a little
//   above the darker shade; on the right, Check on trade on white; 4 px above and below. Rejected: the bolt and
//   "Instant buyout" with the gold under it, beside a pill (Buy b); the bolt and the gold without the words.
// - Offer in person, open (owner, 2026-11-28: "take my style", both buttons, and the hover effects): the band of the
//   instant offer, Copy whisper on white on the right; the status and Check on trade by layout (control Layout):
//   the status drawn as the bolt, a large circle of its color at 10 % behind its last word (owner, 2026-11-28);
//   A, the status on the darker shade with Check on trade very small under it, where the gold is; C, the status on
//   its line above the band, its left half Check on trade on the darker shade. Left out: B, three cells (the status,
//   Check on trade, Copy whisper), whose labels wrap on two lines at 300 px, in French above all.
// - Hover (control Hover), for every button of the band: "shade", the white a shade darker, a dark cell a shade
//   lighter (the pills: a shade lighter); "grow", the shade and the label growing by 4 % with a slight overshoot,
//   like the icon of the search block; "bolt", the shade, and the bolt of an instant offer, or the circle of the status, lighting up to 30 %.
// An offer in person of a seller offline never shows: the searches ask for the sellers online or away, the setting
// having no Any.

VARIANTS.layout = { label: "In person layout (22s)", options: { a: "A · Check on trade under the status",
  c: "C · Status above, two halves" }, fallback: "a" };
VARIANTS.hover = { label: "Hover (22s)", options: { shade: "Shade", grow: "Shade + grow", bolt: "Shade + bolt lights up" }, fallback: "shade" };
for (const key of ["layout", "hover"]) chosen[key] = params.get(key) in VARIANTS[key].options ? params.get(key) : VARIANTS[key].fallback;

// Each window is drawn once per option of its control; the page shows the one chosen.
const otVariants = (key, windows) => Object.entries(windows).map(([option, html]) => `<div class="ot-v" data-${key}-v="${option}">${html}</div>`).join("");
document.head.insertAdjacentHTML("beforeend", `<style>${["layout"].flatMap(key => Object.keys(VARIANTS[key].options).map(option =>
  `[data-${key}="${option}"] .ot-v[data-${key}-v]:not([data-${key}-v="${option}"]) { display: none; }`)).join("\n")}</style>`);

const OT_TEXT = {
  en: { instant: "Instant buyout", gold: "15.1K gold", trade: "Check on trade", whisper: "Copy whisper", copied: "Copied",
    failed: "Not copied, try again", online: "Online", away: "Away" },
  fr: { instant: "Achat immédiat", gold: "15.1K or", trade: "Voir sur l'échange", whisper: "Copier le whisper", copied: "Copié",
    failed: "Non copié, réessayer", online: "En ligne", away: "Absent" },
};

// The bottom of the tooltip of an offer of instant buyout: the bolt behind the last word ("buyout", "immédiat").
const otInstantFoot = (lang, { hovered = false } = {}) => {
  const t = OT_TEXT[lang];
  const words = t.instant.split(" ");
  const last = words.pop();
  return `<div class="app-ib-foot"><div class="app-ib-kind"><span class="app-ib-stack"><span class="app-ib-name">${words.join(" ")} ` +
    `<span class="app-ib-last">${SS_BOLT(46)}<span>${last}</span></span></span>` +
    `<span class="app-ib-gold">${t.gold}</span></span></div><span class="app-ib-button ${hovered ? "is-hovered" : ""}"><span>${t.trade}</span></span></div>`;
};

// The bottom of the tooltip of an offer in person, by layout; `copy` "", "copied" or "failed"; `hovered` "whisper" or
// "trade", the button under the pointer.
const otPersonFoot = (lang, layout, { status = "away", copy = "", hovered = "" } = {}) => {
  const t = OT_TEXT[lang];
  const whisperText = copy === "copied" ? `${t.copied}${ICON.check(12)}` : copy === "failed" ? t.failed : t.whisper;
  const whisper = `<span class="app-ib-button ${copy === "failed" ? "is-failed" : ""} ${hovered === "whisper" ? "is-hovered" : ""}"><span>${whisperText}</span></span>`;
  // The status as the bolt of an instant offer (owner, 2026-11-28): a large circle of its color at 10 % behind its last
  // word, in place of the small dot.
  const statusWords = t[status].split(" ");
  const statusLast = statusWords.pop();
  const dot = `<span class="app-ib-status s-${status}">${statusWords.length ? `${statusWords.join(" ")} ` : ""}` +
    `<span class="app-ib-last"><i class="app-ib-orb"></i><span>${statusLast}</span></span></span>`;
  const isTrade = hovered === "trade" ? "is-hovered" : "";
  if (layout === "a") {
    return `<div class="app-ib-foot"><div class="app-ib-kind"><span class="app-ib-stack">${dot}<span class="app-ib-link ${isTrade}">${t.trade}</span></span></div>${whisper}</div>`;
  }
  return `<div class="app-ib-above">${dot}</div><div class="app-ib-foot"><span class="app-ib-cell is-dark ${isTrade}"><span>${t.trade}</span></span>${whisper}</div>`;
};

// A window with the tooltip of the row `hover` pinned: an offer of instant buyout, or one in person in each option of
// the control.
const otInstantWin = (lang, hover, extra = {}) =>
  ssWin(ssOffers({ lang, tooltip: ssTip(otInstantFoot(lang), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra }), hover }), lang);
const otWin = (lang, foot, hover, extra = {}) => otVariants("layout", Object.fromEntries(Object.keys(VARIANTS.layout.options).map(layout => {
  const tip = ssTip(foot(layout), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra });
  return [layout, ssWin(ssOffers({ lang, tooltip: tip, hover }), lang)];
})));

SECTIONS.unshift(["Offer tooltips (22s): every case, the instant offer decided; the offer in person and the hover, choices of the header", [
  ["Chosen · Instant buyout", otInstantWin("en", 4)],
  ["Chosen · Instant buyout · en français", otInstantWin("fr", 4)],
  ["Chosen · Instant buyout · far below the market price", otInstantWin("en", 4, { suspicious: true })],
  ["Instant buyout · Check on trade under the pointer", ssWin(ssOffers({ tooltip: ssTip(otInstantFoot("en", { hovered: true })), hover: 4 }))],
  ["In person · away", otWin("en", layout => otPersonFoot("en", layout), 3)],
  ["In person · online, far below the market price", otWin("en", layout => otPersonFoot("en", layout, { status: "online" }), 0, { suspicious: true, price: "6", currency: "ex", below: true })],
  ["In person · Copy whisper under the pointer", otWin("en", layout => otPersonFoot("en", layout, { hovered: "whisper" }), 3)],
  ["In person · Check on trade under the pointer", otWin("en", layout => otPersonFoot("en", layout, { hovered: "trade" }), 3)],
  ["In person · the whisper copied (2 seconds)", otWin("en", layout => otPersonFoot("en", layout, { copy: "copied" }), 3)],
  ["In person · the whisper not copied (the clipboard busy)", otWin("en", layout => otPersonFoot("en", layout, { copy: "failed" }), 3)],
  ["In person · en français", otWin("fr", layout => otPersonFoot("fr", layout), 3)],
]]);
