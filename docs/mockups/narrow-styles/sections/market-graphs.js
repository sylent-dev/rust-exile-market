// A currency unfolded: a bar per day, the graph the owner chose among twelve (2026-12-28). Open: where what is known of the
// currency stands (13 to 18), and the look of the bars (19 to 30), numbered after the twelve graphs. Each layout shows the
// bars chosen at the top of the page, each look the layout chosen there. Painters: js/market-graphs.js.
const MK_SAMPLES = { hinekora: "Hinekora's Lock", mirror: "Mirror of Kalandra", greater: "Greater Exalted Orb", flat: "Greater Chaos Orb" };
const MK_CARDS = {
  13: ["Layout: at the left, on a darker panel", "Your idea. Read first, then the graph."],
  14: ["Layout: at the right, on a darker panel", "The graph first; the panel ends the block, over the search."],
  15: ["Layout: at the left, the graph on the darker ground", "The other way round: the graph is what is set apart."],
  16: ["Layout: at the left, a block for each", "Two shades: what it is worth, what was exchanged."],
  17: ["Layout: in a darker band under the graph", "The bars take the whole width; the block is taller."],
  18: ["Layout: at the left, without titles", "The sign = says it is the same price in another orb."],
  19: ["Bars: flat, the one you chose", "They rise at the opening. Click any graph to see it open again."],
  20: ["Bars: the older, the fainter", "The eye goes to now by itself."],
  21: ["Bars: a cap for each day won or lost", "Green over the day before, red under it."],
  22: ["Explosive: the impact", "Now falls from the sky, once, then all is flat and still. Click it!"],
  23: ["Explosive: ingots", "The higher the price, the hotter the metal."],
  24: ["Explosive: the equalizer", "It dances, then settles on the prices."],
  25: ["Explosive: lightning", "It runs from day to day and strikes now."],
  26: ["Explosive: crystals", "A glint crosses them."],
  27: ["Explosive: northern lights", "Green and blue when it rises, red and purple when it falls."],
  28: ["For fun: a belt of flasks", "Each filled up to its price."],
  29: ["For fun: a town at night", "The tower of now is lit."],
  30: ["For fun: jelly", "Move the pointer across the bars."],
};
const mkFillCards = () => document.querySelectorAll("[data-mk-card]").forEach(card => {
  const number = card.dataset.mkCard;
  const currency = mkFind(MK_SAMPLES[chosen.sample]);
  const looks = MK_LAYOUTS[number] ? { layout: number } : { look: number };
  card.innerHTML = mkItemRow({ rarity: "currency", name: currency.en, base: "Currency", age: "6m", currency: currency.en }, { index: 0, even: true, open: true, lang: "en" })
    + mkDetail(currency, { lang: "en", alone: true, ...looks }) + `<p>${MK_CARDS[number][1]}</p>`;
});
new MutationObserver(mkFillCards).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["A currency unfolded (26b2): what stands beside the bars, and their look",
  Object.entries(MK_CARDS).map(([number, [title]]) => [`${number} · ${title}`, `<div class="mk-card" data-mk-card="${number}"></div>`])]);
