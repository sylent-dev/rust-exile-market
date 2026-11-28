// Section Offer tooltips (22s): every case of the bottom of the tooltip of an offer, with the two decisions still
// open as controls of the header, applied to every window of the section at once (owner, 2026-11-28; the owner
// confirmed then: Check on trade alone for an instant offer, both buttons for an offer in person):
// - Instant offer: "owner", the owner's design below, with the gold left or centered; "words", the bolt and "Instant buyout", the gold on a line under it (Buy b); or "gold", the bolt
//   and the gold on the same line, without the words, the bolt telling the kind as in the list, its name under the
//   pointer there.
// - Offer in person: "whisper", Copy whisper alone, as today; "both", Copy whisper on white and Check on trade beside
//   it, on a row of their own under the status (the recommendation: Check on trade narrowed to the seller, where the
//   player signed in sends Direct Whisper without pasting); "trade", the same with Check on trade on white.
// An offer in person of a seller offline never shows: the searches ask for the sellers online or away, the setting
// having no Any.

VARIANTS.foot = { label: "Instant offer (22s)", options: { owner: "Owner's design", words: "Bolt + Instant buyout, gold under",
  gold: "Bolt + gold, no words" }, fallback: "owner" };
VARIANTS.gold = { label: "Gold (owner's design)", options: { right: "Right", center: "Center" }, fallback: "center" };
VARIANTS.buttons = { label: "Offer in person (22s)", options: { whisper: "Copy whisper alone", both: "Both · Copy whisper white",
  trade: "Both · Check on trade white" }, fallback: "both" };
// The height of the bottom band, tuned by eye (owner, 2026-11-28: half the padding, so that the button isn't too
// big); no space between the kind and the gold (owner, 2026-11-28).
SLIDERS.ibPadding = { label: "Band padding", min: 0, max: 16, step: 1, unit: "px", variable: "--ib-padding", fallback: 6 };
// The size of the bolt and its place on the horizontal, from the center of the last word (owner, 2026-11-28).
SLIDERS.ibBoltSize = { label: "Bolt size", min: 24, max: 120, step: 2, unit: "px", variable: "--ib-bolt-size", fallback: 64 };
SLIDERS.ibBoltX = { label: "Bolt X", min: -80, max: 80, step: 1, unit: "px", variable: "--ib-bolt-x", fallback: 0 };
for (const key of ["ibPadding", "ibBoltSize", "ibBoltX"]) {
  const v = SLIDERS[key];
  const value = Number(params.get(key));
  chosen[key] = params.has(key) && value >= v.min && value <= v.max ? value : v.fallback;
}
for (const key of ["foot", "gold", "buttons"]) chosen[key] = params.get(key) in VARIANTS[key].options ? params.get(key) : VARIANTS[key].fallback;

// Each window is drawn once per option of its control; the page shows the one chosen.
const otVariants = (key, windows) => Object.entries(windows).map(([option, html]) => `<div class="ot-v" data-${key}-v="${option}">${html}</div>`).join("");
document.head.insertAdjacentHTML("beforeend", `<style>${["foot", "buttons"].flatMap(key => Object.keys(VARIANTS[key].options).map(option =>
  `[data-${key}="${option}"] .ot-v[data-${key}-v]:not([data-${key}-v="${option}"]) { display: none; }`)).join("\n")}</style>`);

const OT_TEXT = {
  en: { instant: "Instant buyout", gold: "15.1K gold", trade: "Check on trade", whisper: "Copy whisper", copied: "Copied",
    failed: "Not copied, try again", online: "Online", away: "Away" },
  fr: { instant: "Achat immédiat", gold: "15.1K or", trade: "Voir sur l'échange", whisper: "Copier le whisper", copied: "Copié",
    failed: "Non copié, réessayer", online: "En ligne", away: "Absent" },
};

// The owner's design (2026-11-28, docs/wireframes/offer-tooltip.excalidraw, then their words): the bottom of the
// tooltip a band of its own out to its edges; on the left, on a darker shade rather than a line above,
// "Instant buyout" and the gold very small under it in Manrope 500, on its right, or both centered in the darker
// shade (the control Gold), a
// large bolt at 10 % behind the text, centered on its last word, rising a little above the darker shade, an offset;
// on the right, Check on trade on white; the two halves of the same width, for symmetry (owner, 2026-11-28).
// The bottom of the tooltip of an offer of instant buyout, by option.
const otInstantFoot = (lang, option) => {
  const t = OT_TEXT[lang];
  const trade = `<span class="pill app-pill-main">${t.trade}</span>`;
  if (option === "owner") {
    // The bolt behind the last word ("buyout", "immédiat"), centered on it.
    const words = t.instant.split(" ");
    const last = words.pop();
    return `<div class="app-ib-foot"><div class="app-ib-kind"><span class="app-ib-stack"><span class="app-ib-name">${words.join(" ")} ` +
      `<span class="app-ib-last">${SS_BOLT(64)}<span>${last}</span></span></span>` +
      `<span class="app-ib-gold">${t.gold}</span></span></div><span class="app-ib-button">${t.trade}</span></div>`;
  }
  return option === "words"
    ? `<span class="status s-instant">${SS_BOLT(12)}${t.instant}</span>${trade}</div><div class="app-buy-rank">${t.gold}`
    : `<span class="status s-instant">${SS_BOLT(12)}<span class="app-gold-alone">${t.gold}</span></span>${trade}`;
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

// A window with the tooltip of the row `hover` pinned, in each option of `key`.
const otWin = (lang, key, foot, hover, extra = {}) => otVariants(key, Object.fromEntries(Object.keys(VARIANTS[key].options).map(option => {
  const tip = ssTip(foot(option), { ...(lang === "fr" ? SS_TIP_FR : {}), ...extra });
  return [option, ssWin(ssOffers({ lang, tooltip: tip, hover }), lang)];
})));

SECTIONS.unshift(["Offer tooltips (22s): every case, the two open choices in the header (Instant offer, Offer in person)", [
  ["Instant buyout", otWin("en", "foot", option => otInstantFoot("en", option), 4)],
  ["Instant buyout · en français", otWin("fr", "foot", option => otInstantFoot("fr", option), 4)],
  ["Instant buyout · far below the market price", otWin("en", "foot", option => otInstantFoot("en", option), 4, { suspicious: true })],
  ["In person · away", otWin("en", "buttons", option => otPersonFoot("en", option), 3)],
  ["In person · online, far below the market price", otWin("en", "buttons", option => otPersonFoot("en", option, { status: "online" }), 0, { suspicious: true, price: "6", currency: "ex", below: true })],
  ["In person · the whisper copied (2 seconds)", otWin("en", "buttons", option => otPersonFoot("en", option, { copy: "copied" }), 3)],
  ["In person · the whisper not copied (the clipboard busy)", otWin("en", "buttons", option => otPersonFoot("en", option, { copy: "failed" }), 3)],
  ["In person · en français", otWin("fr", "buttons", option => otPersonFoot("fr", option), 3)],
]]);
