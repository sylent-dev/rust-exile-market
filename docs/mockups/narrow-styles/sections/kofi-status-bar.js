// Section Ko-fi in the status bar (22ac, owner, 2026-12-16): the row "Filters start at" of 22y3 pushed the line of the
// donation page below the window at its first size (420 × 720), so that a player sees it only by scrolling the
// settings. The link moves to the status bar of the settings, after the author, written like the link of a newer
// version (gray, white under the pointer, never underlined): the bar shows at every height, without a band of its
// own. The line "Exile Market is free. Support it on Ko-fi" leaves the bottom of the settings; the disclaimer stays
// there. Its place A was drawn and rejected for B in 18b (2026-11-14), when the settings still fitted the window.
// Leads: A, "Ko-fi" last in the line (Claude Code's first advice: the shortest word); B, "Support on Ko-fi" (the
// words of the line it replaces, without its "it", which read after "Exile Market is free."); C, "Ko-fi" pushed to
// the right end of the bar, the version and the author on the left.
// Chosen (owner, 2026-12-16): B, "Support on Ko-fi", "Soutenir sur Ko-fi" in French. Measured in the font of the
// application (Manrope 11.5): 270 px in English and 276 in French without a newer version, which fit every width;
// with a newer version, 352 and 367 px, which fit the first width (392 px inside its bands) and cut the author with
// "…" only in the narrowest window (332 px), the links staying whole. The line "Exile Market is free. Support it on
// Ko-fi" leaves the bottom of the settings, the disclaimer staying there.

const KF_VERSION = "0.3.1";
const KF_NEWER = "0.4.0";
const KF_WORD = { a: { en: "Ko-fi", fr: "Ko-fi" }, b: { en: "Support on Ko-fi", fr: "Soutenir sur Ko-fi" } };

// The link to the donation page, `hover` white under the pointer.
const kfLink = (text, hover) =>
  `<a class="app-kf-link ${hover ? "is-hovered" : ""}" href="${KOFI_URL}" target="_blank" rel="noopener" title="${KOFI_URL}">${text}</a>`;

// The status bar of the settings: the version, a newer one as a link (`update`), the author cut first, then the link
// of `lead` ("a", "b" or "c", C pushed to the right end).
const kfBar = ({ lead = "b", fr = false, update = false, hover = false } = {}) => {
  const word = KF_WORD[lead === "b" ? "b" : "a"][fr ? "fr" : "en"];
  const newer = update
    ? `<a href="https://github.com/sylent-dev/rust-exile-market/releases/latest" target="_blank" rel="noopener">${KF_NEWER} ${fr ? "disponible" : "available"}</a><span>&nbsp;·&nbsp;</span>`
    : "";
  const author = `<span class="app-kf-author">${fr ? "Créé par" : "Made by"} Sylent</span>`;
  const link = lead === "c"
    ? `<span class="app-kf-push"></span>${kfLink(word, hover)}`
    : `<span>&nbsp;·&nbsp;</span>${kfLink(word, hover)}`;
  return `<span class="app-author app-kf-bar"><span>Exile Market ${KF_VERSION}&nbsp;·&nbsp;</span>${newer}${author}${link}</span>`;
};

// The settings of 22y3 (every row, the setting "Filters start at" among them), the line of the donation page taken
// away (`today` keeps it, with the status bar of before); `narrow` the narrowest window (360 px); `first` at the
// first size of the window, 720 px high, the settings scrolling between the title bar and the status bar.
const kfSettings = ({ lead = "b", fr = false, update = false, hover = false, narrow = false, first = false, today = false } = {}) => {
  let html = fsSettings({ fr });
  if (!today) html = html.replace(/<div class="app-kofi-line">[\s\S]*?<\/a><\/div>\s*/, "");
  const bar = today
    ? `<span class="app-author app-kf-bar"><span>Exile Market ${KF_VERSION}&nbsp;·&nbsp;</span><span class="app-kf-author">${fr ? "Créé par" : "Made by"} Sylent</span></span>`
    : kfBar({ lead, fr, update, hover });
  html = html.replace(/<span class="app-author">[\s\S]*?<\/span>/, bar);
  const classes = [narrow ? "is-kf-narrow" : "", first ? "is-kf-first" : ""].join(" ");
  html = html.replace(`<div class="win">`, `<div class="win ${classes}">`);
  // At the first size, the settings scroll under the bar of the application.
  return first
    ? html.replace(`<div class="band b settings">`, `<div class="band b settings app-scroller">`).replace(/<\/div>\s*$/, `<span class="app-scroll-bar"></span></div>`)
    : html;
};

SECTIONS.unshift(["Ko-fi in the status bar (22ac): B chosen, « Support on Ko-fi » after the author", [
  ["Chosen · B · « Support on Ko-fi » last in the status bar, at the first size of the window (420 × 720): always in sight; the disclaimer stays at the bottom", kfSettings({ first: true })],
  ["Chosen · under the pointer: white, never underlined", kfSettings({ hover: true })],
  ["Chosen · with a newer version told: it still fits the first width", kfSettings({ update: true })],
  ["Chosen · en français, avec une nouvelle version", kfSettings({ fr: true, update: true })],
  ["Chosen · the tightest line: a newer version, the narrowest window (360 px), en français: the author cut with « … », the links whole", kfSettings({ fr: true, update: true, narrow: true })],
  ["Before · at the first size: the line of Ko-fi under the fold, seen only by scrolling the settings (the bar of the application shows under the pointer)", kfSettings({ today: true, first: true })],
  ["Rejected · A · « Ko-fi » alone", kfSettings({ lead: "a", first: true })],
  ["Rejected · A · the tightest line", kfSettings({ lead: "a", fr: true, update: true, narrow: true })],
  ["Rejected · C · « Ko-fi » at the right end of the bar", kfSettings({ lead: "c" })],
  ["Rejected · C · the tightest line", kfSettings({ lead: "c", fr: true, update: true, narrow: true })],
]]);
