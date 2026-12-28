// The graph of a currency unfolded: twelve looks, from the soberest to the wildest (owner, 2026-12-28), each in the block
// as it is unfolded, the graph at the left and what is known at the right. Painters: js/market-graphs.js.
const MK_SAMPLES = { hinekora: "Hinekora's Lock", mirror: "Mirror of Kalandra", greater: "Greater Exalted Orb", flat: "Greater Chaos Orb" };
const MK_LOOKS = [
  ["0 · The one you liked", "To compare. Area in the color of the change."],
  ["1 · Normal: a line and its start", "The dotted line is the price of 7 days ago: over or under it at a glance."],
  ["2 · Normal: a bar per day", "Flat, like the rest of the interface. The bars start at the lowest price, not at zero."],
  ["3 · Normal: steps", "One price per day is all we know: a step says so, a curve guesses the rest."],
  ["4 · High: over or under the start", "Green while it was worth more than 7 days ago, red while less."],
  ["5 · High: won or lost each day", "A block per day, from the price of the day before to its own."],
  ["6 · High: the price and the volume", "The bars are the units exchanged each day, real ones; hollow, the day not over."],
  ["7 · Explosive: hot metal", "The higher the price, the hotter the line. Moves."],
  ["8 · Explosive: northern lights", "Green and blue when it rises, red and purple when it falls. Moves."],
  ["9 · Explosive: a board of lights", "A wave crosses the week. Moves."],
  ["10 · For fun: the flask", "Full at the highest price of the week, empty at the lowest. Moves."],
  ["11 · For fun: the passive tree", "A node per day, the keystone is now. Moves."],
  ["12 · For fun: piles of the currency", "A pile per day. Click the graph to let them fall again."],
];
const mkGraphCard = look => `<div class="mk-card" data-mk-card="${look}"></div>`;
const mkFillCards = () => document.querySelectorAll("[data-mk-card]").forEach(card => {
  const look = Number(card.dataset.mkCard);
  const currency = mkFind(MK_SAMPLES[chosen.sample]);
  card.innerHTML = mkItemRow({ rarity: "currency", name: currency.en, base: "Currency", age: "6m", currency: currency.en }, { index: 0, even: true, open: true, lang: "en" })
    + mkDetail(currency, { lang: "en", look, alone: true }) + `<p>${MK_LOOKS[look][1]}</p>`;
});
new MutationObserver(mkFillCards).observe(document.getElementById("sheet"), { childList: true });

SECTIONS.unshift(["The graph of a currency (26b2): twelve looks", MK_LOOKS.map(([title], look) => [title, mkGraphCard(look)])]);
