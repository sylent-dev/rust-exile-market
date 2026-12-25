// Section Settings in tabs (20e, owner, 2026-12-19 and 2026-12-25): the settings in two tabs by topic, General and
// Search. Why: measured in the application at the first size of the window (420 × 720), the settings take 938 px for
// 664 shown, so that their last two rows, the modifiers of a rare checked and « Filters start at », are under the
// edge. Each tab fits. The structure was chosen on docs/wireframes/settings-tabs.excalidraw (lead 2); a setting goes
// to General only when it has no topic of its own, so the market of v0.7.0 will take its own tab.
// Search is parted in two groups: Offers (the search on the hotkey, the sellers) and Filters (the pseudo totals, the
// modifiers of a rare checked, the values the filters start at).
// Open, each with its control in the header: the look of the tabs (1 to 4), the title « Settings » above them (5, 6),
// the tab shown when the settings open again (7, 8).
// The windows are live: a click on a tab shows it, the gear closes the settings and opens them again. The tabs stay
// in place while a window too low scrolls.

const SB_TEXT = {
  en: { title: "Settings", tabs: ["General", "Search", "Market"], offers: "Offers", filters: "Filters", market: "Drawn with v0.7.0." },
  fr: { title: "Réglages", tabs: ["Général", "Recherche", "Marché"], offers: "Offres", filters: "Filtres", market: "Dessiné avec la v0.7.0." },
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

// A window of the settings: `look` of its tabs, the title kept or not, the `tab` shown, `tabs` how many of them, its
// size (`low`, the lowest and narrowest window), the settings closed (`open` false: what the window shows then).
const sbWin = ({ fr = false, look = "1", title = true, tab = 0, tabs = 2, low = false, open = true }) => {
  const t = SB_TEXT[fr ? "fr" : "en"];
  const names = t.tabs.slice(0, tabs).map((name, index) => `<span class="${index === tab ? "on" : ""}" data-sb-tab="${index}">${name}</span>`).join("");
  // The names of 3 are the title; the band of 2 is glued to the title bar, the title under it.
  const heading = title && look !== "3" ? `<h3>${t.title}</h3>` : "";
  const bar = `<div class="sb-tabs">${names}</div>`;
  const head = `<div class="band b settings sb-head">${look === "2" ? bar + heading : heading + bar}</div>`;
  const source = document.createElement("template");
  source.innerHTML = tcSettings(fr);
  const statusBar = source.content.querySelector(".foot").outerHTML;
  const shown = open
    ? `${head}<div class="band b settings sb-body app-scroller">${sbPanels(fr)[tab]}</div>${statusBar}<span class="app-scroll-bar"></span>`
    : `${empty}${foot()}`;
  return `<div class="win sb-win is-look-${look} ${heading ? "has-title" : ""} ${low ? "is-low" : ""}">${topBar(open)}${shown}</div>`;
};

// The state of each live window, kept while the page draws it again: its tab, and the settings open or not.
const SB_WINDOWS = {
  main: {}, fr: { fr: true, tab: 1 }, low: { fr: true, low: true, tab: 1 }, market: { fr: true, low: true, tabs: 3, tab: 1 },
  look1: { look: "1", tab: 1 }, look2: { look: "2", tab: 1 }, look3: { look: "3", tab: 1 }, look4: { look: "4", tab: 1 },
};
const sbSlot = key => `<div data-sb-slot="${key}"></div>`;
const sbRedraw = () => document.querySelectorAll("[data-sb-slot]").forEach(slot => {
  slot.innerHTML = sbWin({ look: chosen.sbLook, title: chosen.sbTitle === "5", ...SB_WINDOWS[slot.dataset.sbSlot] });
});
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-sb-slot]");
  // A pill of the settings is drawn again by its own section: the tiers of a rare checked (20d).
  if (event.target.closest(".tc-pills span")) return sbRedraw();
  if (!slot) return;
  const state = SB_WINDOWS[slot.dataset.sbSlot];
  const tab = event.target.closest("[data-sb-tab]");
  if (tab) {
    state.tab = Number(tab.dataset.sbTab);
  } else if (event.target.closest('.app-icon-button[title="Settings"]')) {
    state.open = state.open === false;
    // Opened again: the tab left (7), or always the first one (8).
    if (state.open && chosen.sbReopen === "8") state.tab = 0;
  } else {
    return;
  }
  sbRedraw();
});
// The sheet is drawn again at each choice of the header: the slots are filled again.
new MutationObserver(sbRedraw).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Settings in tabs (20e): to decide, the look of the tabs, the title, the tab shown again", [
  ["Live · the first size of the window (420 × 720). Click the tabs, then the gear twice: the settings close, then open again", sbSlot("main")],
  ["Live · en français, sur Recherche", sbSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420): the tabs stay, the settings scroll under them", sbSlot("low")],
  ["Live · the same with the tab of the market (v0.7.0), to see that three hold", sbSlot("market")],
  ["To decide, in the header of the page", ssCard("What each choice changes", [
    "<b>1 · Pills</b>: the control of the log of the bug report, no new drawing. But a white pill is a value chosen in these settings (« Filters start at » 90 %): the tabs then read as one more setting.",
    "<b>2 · Band</b>: two halves glued under the title bar, the one shown in the color of the settings.",
    "<b>3 · Names as titles</b> (Claude Code's advice): the names of the tabs take the place and the font of the title « Settings ». Nothing is added to the window, no line, no block; the choices 5 and 6 don't change it.",
    "<b>4 · Underline</b>: the names in the size of the text over a line, a white mark under the one shown.",
    "<b>5 · 6 · The title « Settings »</b>, kept or not: the gear lit in the title bar says it already (advice: 6).",
    "<b>7 · 8 · Opened again</b>: on the tab left, or always on General. Tuning the filters goes back and forth between an item and the settings, so the tab left (advice: 7); a new launch starts on General.",
  ])],
]], ["Settings in tabs, side by side (20e): the four looks, on Search", [
  ["1 · Pills", sbSlot("look1")],
  ["2 · Band", sbSlot("look2")],
  ["3 · Names as titles", sbSlot("look3")],
  ["4 · Underline", sbSlot("look4")],
]]);
