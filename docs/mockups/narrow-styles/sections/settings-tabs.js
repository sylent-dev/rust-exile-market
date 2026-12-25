// Section Settings in tabs (20e, owner, 2026-12-19 and 2026-12-25): the settings in two tabs by topic, General and
// Search. Why: measured in the application at the first size of the window (420 × 720), the settings take 938 px for
// 664 shown, so that their last two rows, the modifiers of a rare checked and « Filters start at », are under the
// edge. Each tab fits. The structure was chosen on docs/wireframes/settings-tabs.excalidraw (lead 2); a setting goes
// to General only when it has no topic of its own, so the market of v0.7.0 will take its own tab.
// Search is parted in two groups: Offers (the search on the hotkey, the sellers) and Filters (the pseudo totals, the
// modifiers of a rare checked, the values the filters start at).
// Chosen by the owner on 2026-12-25: 6, no title « Settings », which the gear lit in the title bar says already; 7,
// the settings open again on the tab left, on General at a new launch. The owner's first two looks are 4, the
// underline, then 2, the band; 9 to 14 explore from them.
// Open, each with its control in the header: the look of the tabs, and the mark of the tab shown, placed at once or
// slid to the tab clicked (15, 16).
// The windows are live: a click on a tab shows it, the gear closes the settings and opens them again. The tabs stay
// in place while a window too low scrolls.

const SB_TEXT = {
  en: { tabs: ["General", "Search", "Market"], offers: "Offers", filters: "Filters", market: "Drawn with v0.7.0." },
  fr: { tabs: ["Général", "Recherche", "Marché"], offers: "Offres", filters: "Filtres", market: "Dessiné avec la v0.7.0." },
};

// The fields of the settings of today (20d), sorted in the two tabs: General keeps its three groups as they are;
// Search takes its own in two groups.
const sbPanels = fr => {
  const t = SB_TEXT[fr ? "fr" : "en"];
  const page = document.createElement("template");
  page.innerHTML = tcSettings(fr);
  const fields = [...page.content.querySelectorAll(".settings > .field")];
  const at = fields.findIndex(field => field.querySelector(":scope > .label")?.textContent === PT_TEXT[fr ? "fr" : "en"].label);
  const [first, sellers, tiers, start] = fields.slice(at);
  const [onHotkey, pseudo] = first.querySelectorAll(":scope > .app-check-row");
  const group = (label, row) => `<div class="field"><span class="label">${label}</span>${row.outerHTML}</div>`;
  const disclaimer = page.content.querySelector(".disclaimer").outerHTML;
  const html = list => list.map(field => field.outerHTML).join("");
  return [
    html(fields.slice(0, at)) + disclaimer,
    group(t.offers, onHotkey) + html([sellers]) + group(t.filters, pseudo) + html([tiers, start]) + disclaimer,
    `<div class="field"><span class="app-hotkey-note">${t.market}</span></div>`,
  ];
};

// A window of the settings: the `look` of its tabs, the `tab` shown, `tabs` how many of them, its size (`low`, the
// lowest and narrowest window; `short`, cut under its first rows to compare the looks), the settings closed (`open`
// false: what the window shows then).
const sbWin = ({ fr = false, look, tab = 0, tabs = 2, low = false, short = false, open = true }) => {
  const t = SB_TEXT[fr ? "fr" : "en"];
  const names = t.tabs.slice(0, tabs).map((name, index) => `<span class="${index === tab ? "on" : ""}" data-sb-tab="${index}">${name}</span>`).join("");
  const head = `<div class="band b settings sb-head"><div class="sb-tabs">${names}<i class="sb-mark"></i></div></div>`;
  const source = document.createElement("template");
  source.innerHTML = tcSettings(fr);
  const statusBar = source.content.querySelector(".foot").outerHTML;
  const shown = open
    ? `${head}<div class="band b settings sb-body app-scroller">${sbPanels(fr)[tab]}</div>${statusBar}<span class="app-scroll-bar"></span>`
    : `${empty}${foot()}`;
  return `<div class="win sb-win is-look-${look} ${low ? "is-low" : ""} ${short ? "is-short" : ""}">${topBar(open)}${shown}</div>`;
};

// The state of each live window, kept while the page draws it again: its tab, and the settings open or not.
const SB_WINDOWS = {
  main: {}, fr: { fr: true, tab: 1 }, low: { fr: true, low: true, tab: 1 }, market: { fr: true, low: true, tabs: 3, tab: 1 },
};
// The looks compared side by side, on Search.
const SB_UNDERLINES = ["4", "9", "10", "11"];
const SB_BANDS = ["2", "12", "13", "14"];
for (const look of [...SB_UNDERLINES, ...SB_BANDS]) SB_WINDOWS[`look${look}`] = { look, tab: 1, short: true };
const sbSlot = key => `<div data-sb-slot="${key}"></div>`;
const sbRedraw = () => document.querySelectorAll("[data-sb-slot]").forEach(slot => {
  slot.innerHTML = sbWin({ look: chosen.sbLook, ...SB_WINDOWS[slot.dataset.sbSlot] });
  sbPlaceMark(slot);
});
// The mark of a look that has one, under or over the tab shown: as wide as it, at its place.
const sbPlaceMark = slot => {
  const [on, mark] = [".sb-tabs .on", ".sb-mark"].map(name => slot.querySelector(name));
  if (!on) return null;
  mark.style.left = `${on.offsetLeft}px`;
  mark.style.width = `${on.offsetWidth}px`;
  return mark;
};
// The names are measured again once the font of the application is there.
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-sb-slot]").forEach(sbPlaceMark)));
// The mark slides from where it was to the tab clicked (16), as the white pill of the log of the bug report.
const sbSlideMark = (slot, from) => {
  if (chosen.sbMark !== "16" || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const { left, width } = slot.querySelector(".sb-mark").style;
  slot.querySelector(".sb-mark").animate([from, { left, width }], { duration: 220, easing: "cubic-bezier(.22, 1, .36, 1)" });
};
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-sb-slot]");
  // A pill of the settings is drawn again by its own section: the tiers of a rare checked (20d).
  if (event.target.closest(".tc-pills span")) return sbRedraw();
  if (!slot) return;
  const state = SB_WINDOWS[slot.dataset.sbSlot];
  const tab = event.target.closest("[data-sb-tab]");
  if (tab) {
    const { left, width } = slot.querySelector(".sb-mark").style;
    state.tab = Number(tab.dataset.sbTab);
    sbRedraw();
    sbSlideMark(slot, { left, width });
  } else if (event.target.closest('.app-icon-button[title="Settings"]')) {
    state.open = state.open === false;
    sbRedraw();
  }
});
// The sheet is drawn again at each choice of the header: the slots are filled again.
new MutationObserver(sbRedraw).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Settings in tabs (20e): to decide, the look of the tabs and their mark", [
  ["Live · the first size of the window (420 × 720). Click the tabs; the gear closes the settings, then opens them again on the tab left", sbSlot("main")],
  ["Live · en français, sur Recherche", sbSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420): the tabs stay, the settings scroll under them", sbSlot("low")],
  ["Live · the same with the tab of the market (v0.7.0), to see that three hold", sbSlot("market")],
  ["To decide, in the header of the page", ssCard("What each look changes", [
    "<b>4 · Underline</b> (the owner's first): the names over a line, a white mark under the one shown.",
    "<b>9 · Mark alone</b>: 4 without its line across the window.",
    "<b>10 · Mark on the dark</b> (Claude Code's advice): the names go on the dark of the title bar; the edge between the two bands takes the place of the line, and the mark stands on it.",
    "<b>11 · Halves, mark</b>: 10 in two halves, the mark as wide as its half: the band and the underline in one.",
    "<b>2 · Band</b> (the owner's second): two halves on the dark of the title bar, the one shown in the color of the settings.",
    "<b>12 · Band, mark on top</b>: 2 with the white mark, on the top edge of the tab shown.",
    "<b>13 · Band, narrow tabs</b>: 2 with tabs as wide as their names, from the left, like the block of the league.",
    "<b>14 · Band, lighter</b>: no dark; the tab shown keeps the lighter background of a hover.",
    "<b>15 · 16 · The mark</b> (4, 9, 10, 11 and 12): placed at once, or slid to the tab clicked in 0.22 s, the motion of the white pill of the log (advice: 16).",
  ])],
  ["Decided and set aside (owner, 2026-12-25)", ssCard("What is no longer to choose", [
    "<b>6</b>, no title « Settings »: the gear lit in the title bar says it. Set aside: 5, the title kept.",
    "<b>7</b>, opened again on the tab left; a new launch starts on General. Set aside: 8, always on General.",
    "Set aside: <b>1</b>, the pills, which read as one more setting (« Filters start at » has the same); <b>3</b>, the names of the tabs in the place and the font of the title (Claude Code's first advice).",
  ])],
]], ["Settings in tabs, from the underline (20e): 4 and three variants, on Search", [
  ["4 · Underline, your first", sbSlot("look4")],
  ["9 · The mark alone, no line", sbSlot("look9")],
  ["10 · The mark on the dark of the title bar", sbSlot("look10")],
  ["11 · Two halves, the mark as wide as its half", sbSlot("look11")],
]], ["Settings in tabs, from the band (20e): 2 and three variants, on Search", [
  ["2 · Band, your second", sbSlot("look2")],
  ["12 · The band, a mark on top", sbSlot("look12")],
  ["13 · The band, tabs as wide as their names", sbSlot("look13")],
  ["14 · No dark, the tab shown lighter", sbSlot("look14")],
]]);
