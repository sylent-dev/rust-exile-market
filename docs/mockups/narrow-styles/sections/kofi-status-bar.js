// Section Ko-fi in the status bar (22ac, owner, 2026-12-16): the row "Filters start at" of 22y3 pushed the line of the
// donation page below the window at its first size (420 × 720), so that a player sees it only by scrolling the
// settings. The link moves to the status bar of the settings, after the author, written like the link of a newer
// version (gray, white under the pointer, never underlined): the bar shows at every height, without a band of its
// own. The line "Exile Market is free. Support it on Ko-fi" leaves the bottom of the settings; the disclaimer stays
// there. Its place A was drawn and rejected for B in 18b (2026-11-14), when the settings still fitted the window.
// Leads: A, "Ko-fi" last in the line (Claude Code's advice: the shortest word, so the tightest line, a newer version
// out in the narrow window in French, keeps the author whole or nearly); B, "Support it on Ko-fi", the words of the
// line it replaces; C, "Ko-fi" pushed to the right end of the bar, the version and the author on the left.
// When the line is too long for the window, the author is cut with "…" and the links stay whole (both leads).

const KF_VERSION = "0.3.1";
const KF_NEWER = "0.4.0";
const KF_WORD = { a: { en: "Ko-fi", fr: "Ko-fi" }, b: { en: "Support it on Ko-fi", fr: "Le soutenir sur Ko-fi" } };

// The link to the donation page, `hover` white under the pointer.
const kfLink = (text, hover) =>
  `<a class="app-kf-link ${hover ? "is-hovered" : ""}" href="${KOFI_URL}" target="_blank" rel="noopener" title="${KOFI_URL}">${text}</a>`;

// The status bar of the settings: the version, a newer one as a link (`update`), the author cut first, then the link
// of `lead` ("a", "b" or "c", C pushed to the right end).
const kfBar = ({ lead = "a", fr = false, update = false, hover = false } = {}) => {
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
const kfSettings = ({ lead = "a", fr = false, update = false, hover = false, narrow = false, first = false, today = false } = {}) => {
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

SECTIONS.unshift(["Ko-fi in the status bar (22ac): three leads, A advised, to choose", [
  ["Today · at the first size of the window (420 × 720): the line of Ko-fi is under the fold, scroll the settings to see it (the bar of the application shows under the pointer)", kfSettings({ today: true, first: true })],
  ["Lead A (advised) · « Ko-fi » last in the status bar, at the first size: always in sight; the disclaimer stays at the bottom", kfSettings({ first: true })],
  ["Lead A · under the pointer: white, never underlined", kfSettings({ hover: true })],
  ["Lead A · the tightest line: a newer version out, the narrow window (360 px), en français", kfSettings({ fr: true, update: true, narrow: true })],
  ["Lead B · « Support it on Ko-fi », the words of the line it replaces", kfSettings({ lead: "b" })],
  ["Lead B · the tightest line: the author cut with « … », the links whole", kfSettings({ lead: "b", fr: true, update: true, narrow: true })],
  ["Lead C · « Ko-fi » at the right end of the bar, apart from the version and the author", kfSettings({ lead: "c" })],
  ["Lead C · the tightest line", kfSettings({ lead: "c", fr: true, update: true, narrow: true })],
]]);
