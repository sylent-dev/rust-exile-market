// Open (26b2): the gray behind what is known of a currency, the first being too dark for the owner (2026-12-29). The five
// backgrounds of the application (css/tokens.css), from the darkest, side by side; `--mk-panel` goes once decided.
const MK_GRAYS = [["--bg-tabs", "the band of the tabs, today"], ["--bg-a", "the graph itself, the status bar"], ["--bg-b", "the window, the band Offers"],
  ["--row-alt", "one row out of two"], ["--control", "the buttons and the tags"]];
const mkFillGrays = () => document.querySelectorAll("[data-mk-gray]").forEach(card => {
  const currency = mkFind("Hinekora's Lock");
  card.style.setProperty("--mk-panel", `var(${card.dataset.mkGray})`);
  card.innerHTML = mkItemRow(MK_ITEMS[1], { index: 0, even: true, open: true, lang: "en" }) + mkDetail(currency, { lang: "en" })
    + `<div class="mk-gap"></div>` + mkItemRow(MK_ITEMS[2], { index: 0, even: false, lang: "en" });
});
new MutationObserver(mkFillGrays).observe(document.getElementById("sheet"), { childList: true });

const mkGray = name => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
document.documentElement.dataset.theme = chosen.theme;
SECTIONS.unshift(["To choose: the gray beside the bars (26b2)", MK_GRAYS.map(([name, where], index) =>
  [`${index + 1} · ${mkGray(name)}: ${where}`, `<div class="mk-card mk-opened" data-mk-gray="${name}"></div>`])]);
