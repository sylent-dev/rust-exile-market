// Section A currency unfolded (26b2; js/market.js, mkDetail): the cases of its graph, each as in the item history. Real
// prices of 2026-12-28.
const MK_CASES = [
  ["Up and down", "Hinekora's Lock"],
  ["Rising", "Mirror of Kalandra"],
  ["Falling", "Greater Exalted Orb"],
  ["Nearly flat: a change under a tenth", "Greater Chaos Orb"],
  ["A price turned around", "Exalted Orb"],
  ["A day without a known price, then a price that collapses", "Idol of Eramir"],
];
const mkFillCases = () => document.querySelectorAll("[data-mk-case]").forEach(card => {
  const currency = mkFind(MK_CASES[card.dataset.mkCase][1]);
  card.innerHTML = mkItemRow({ rarity: "currency", name: currency.en, base: "Currency", age: "6m", currency: currency.en }, { index: 0, even: true, open: true, lang: "en" })
    + mkDetail(currency, { lang: "en" });
});
new MutationObserver(mkFillCases).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["A currency unfolded (26b2)", MK_CASES.map(([title], index) => [title, `<div class="mk-card" data-mk-case="${index}"></div>`])]);
