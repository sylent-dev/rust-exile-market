// Section Settings in tabs (20e, owner, 2026-12-19 and 2026-12-25): the settings in two tabs by topic, General and
// Search. Why: measured in the application at the first size of the window (420 × 720), the settings take 938 px for
// 664 shown, so that their last two rows, the modifiers of a rare checked and « Filters start at », are under the
// edge. Each tab fits. The structure was chosen on docs/wireframes/settings-tabs.excalidraw (lead 2); a setting goes
// to General only when it has no topic of its own, so the market of v0.7.0 will take its own tab.
// Search is parted in two groups: Offers (the search on the hotkey, the sellers) and Filters (the pseudo totals, the
// modifiers of a rare checked, the values the filters start at).
// Chosen by the owner on 2026-12-25: 10, the names on a dark band under the title bar, a white mark on its edge under
// the one shown; 6, no title « Settings », which the gear lit in the title bar says already; 7, the settings open
// again on the tab left, on General at a new launch. Taken as advised, the owner not having answered: 16, the mark
// slides to the tab clicked.
// Open, with its slider in the header: the shade of the band, which ran into the title bar in the same color (owner).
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

// A window of the settings: the `tab` shown, `tabs` how many of them, its size (`low`, the lowest and narrowest window;
// `short`, cut under its first rows to compare the shades), the `shade` of its band when it isn't the one of the
// slider, the settings closed (`open` false: what the window shows then).
const sbWin = ({ fr = false, tab = 0, tabs = 2, low = false, short = false, shade = null, open = true }) => {
  const t = SB_TEXT[fr ? "fr" : "en"];
  const names = t.tabs.slice(0, tabs).map((name, index) => `<span class="${index === tab ? "on" : ""}" data-sb-tab="${index}">${name}</span>`).join("");
  const head = `<div class="band b settings sb-head"><div class="sb-tabs">${names}<i class="sb-mark"></i></div></div>`;
  const source = document.createElement("template");
  source.innerHTML = tcSettings(fr);
  const statusBar = source.content.querySelector(".foot").outerHTML;
  const shown = open
    ? `${head}<div class="band b settings sb-body app-scroller">${sbPanels(fr)[tab]}</div>${statusBar}<span class="app-scroll-bar"></span>`
    : `${empty}${foot()}`;
  const own = shade === null ? "" : ` style="--sb-shade: ${shade}%"`;
  return `<div class="win sb-win ${low ? "is-low" : ""} ${short ? "is-short" : ""}"${own}>${topBar(open)}${shown}</div>`;
};

// The state of each live window, kept while the page draws it again: its tab, and the settings open or not.
const SB_WINDOWS = {
  main: {}, fr: { fr: true, tab: 1 }, low: { fr: true, low: true, tab: 1 }, market: { fr: true, low: true, tabs: 3, tab: 1 },
};
// The shades compared side by side, on Search: how much darker than the title bar, in percent.
const SB_SHADES = [0, 30, 65, 100];
for (const shade of SB_SHADES) SB_WINDOWS[`shade${shade}`] = { shade, tab: 1, short: true };
const sbSlot = key => `<div data-sb-slot="${key}"></div>`;
const sbRedraw = () => document.querySelectorAll("[data-sb-slot]").forEach(slot => {
  slot.innerHTML = sbWin(SB_WINDOWS[slot.dataset.sbSlot]);
  sbPlaceMark(slot);
});
// The mark under the tab shown: as wide as it, at its place.
const sbPlaceMark = slot => {
  const [on, mark] = [".sb-tabs .on", ".sb-mark"].map(name => slot.querySelector(name));
  if (!on) return;
  mark.style.left = `${on.offsetLeft}px`;
  mark.style.width = `${on.offsetWidth}px`;
};
// The names are measured again once the font of the application is there.
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-sb-slot]").forEach(sbPlaceMark)));
// The mark slides from where it was to the tab clicked, as the white pill of the log of the bug report.
const sbSlideMark = (slot, from) => {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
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

// The color of the band at each shade, written beside the slider's windows.
const SB_TITLE_BAR = [0x0f, 0x12, 0x16];
const sbHex = shade => `#${SB_TITLE_BAR.map(part => Math.round(part * (1 - shade / 100)).toString(16).padStart(2, "0")).join("")}`;
const sbTellShade = () => document.querySelectorAll(".sb-hex").forEach(place => { place.textContent = `${chosen.sbShade} % · ${sbHex(chosen.sbShade)}`; });
// On the document, so after the header has kept the value of its slider.
document.addEventListener("input", sbTellShade);
new MutationObserver(sbTellShade).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["Settings in tabs (20e): to decide, the shade of the band of the tabs", [
  [`Live · the band follows the slider of the header: <b class="sb-hex"></b> (title bar #0f1216, settings #151a20)`, sbSlot("main")],
  ["Live · en français, sur Recherche", sbSlot("fr")],
  ["Live · the lowest and narrowest window (360 × 420): the tabs stay, the settings scroll under them", sbSlot("low")],
  ["Live · the same with the tab of the market (v0.7.0), to see that three hold", sbSlot("market")],
  ["Decided and set aside (owner, 2026-12-25)", ssCard("The tabs of the settings", [
    "<b>10</b>, the names on a dark band under the title bar, a white mark on its edge under the one shown.",
    "<b>6</b>, no title « Settings »: the gear lit in the title bar says it. Set aside: 5, the title kept.",
    "<b>7</b>, opened again on the tab left; a new launch starts on General. Set aside: 8, always on General.",
    "<b>16</b>, the mark slides to the tab clicked in 0.22 s, the motion of the white pill of the log (Claude Code's advice). Set aside: 15, placed at once.",
    "Set aside: <b>1</b>, pills, which read as one more setting; <b>2</b>, two halves, the one shown in the color of the settings (the owner's second); <b>3</b>, the names in the place and the font of the title; <b>4</b>, an underline over a line across the window; <b>9</b>, the underline alone; <b>11</b>, 10 in two halves; <b>12</b>, 2 with a mark on top, which touches the block of the league with three tabs; <b>13</b>, 2 with tabs as wide as their names; <b>14</b>, the tab shown lighter.",
  ])],
]], ["Settings in tabs, four shades of the band side by side (20e)", SB_SHADES.map(shade => [
  `${shade} % · ${sbHex(shade)}${{ 0: " · the color of the title bar, what you saw", 65: " · the step between the title bar and the settings", 100: " · black" }[shade] || ""}`, sbSlot(`shade${shade}`)])]);
