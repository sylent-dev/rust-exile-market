// Section The key of the market (26b3, v0.7.0; owner, 2026-12-23): the hotkey of the price check opens the market when no
// item is under the cursor; a setting for the player who wants a key of its own for it, or no market over the game.
// Its list is that of the hotkey (14c3b2), its first row the key of the price check, which it follows. Live windows: the
// settings of 20e, General having 213 px left at the first size of the window (measured on 2026-12-29).
const MH_TEXT = {
  en: { title: "Market in the game", same: "Same key", change: "Change the key",
    shared: "With no item under the cursor, shows the prices of the currencies.", own: "Shows the prices of the currencies, wherever the cursor is.",
    taken: key => `<b>${key}</b> is taken by another application.<br>Choose another key.` },
  fr: { title: "Voir le marché en jeu", same: "Même touche", change: "Changer la touche",
    shared: "Sans objet sous le curseur, affiche les prix des monnaies.", own: "Affiche les prix des monnaies, où que soit le curseur.",
    taken: key => `<b>${key}</b> est déjà pris par une autre application.<br>Choisissez une autre touche.` },
};
const MH_KEYS = HL_LIST.map(keys => keys.join("+"));
// `price` and `market`, the key of each, `market` null while it follows the price check.
const MH_START = { price: "Ctrl+D", market: null, on: true };
const MH_WINDOWS = {
  shared: { ...MH_START },
  list: { ...MH_START, open: true },
  own: { ...MH_START, market: "Ctrl+G" },
  taken: { ...MH_START, market: "Ctrl+G", taken: true },
  fr: { ...MH_START, fr: true, open: true },
  tab: { ...MH_START, tab: true },
};

// The button of a key and its list: `rows`, each key with the word at its right.
const mhPicker = (which, chosen, rows, { t, on = true, open }) => {
  const row = ([key, word]) => `<div class="app-hotkey-option ${key === chosen ? "is-chosen" : ""}" data-mh-key="${which}/${key}">
    <span class="app-hotkey-check">${key === chosen ? ICON.check(11) : ""}</span><span class="app-hotkey-name app-hotkey-label">${key}</span>${word ? `<span class="app-hotkey-default">${word}</span>` : ""}</div>`;
  return `<span class="app-hotkey-picker ${open ? "is-open" : ""}"><span class="app-hotkey-select is-button is-e is-split ${on ? "" : "is-off"}" title="${t.change}"><span class="app-hotkey-label">${chosen}</span>`
    + `<span class="app-hotkey-arrow">${ICON.chevron(11)}</span></span><div class="app-hotkey-list">${rows.map(row).join("")}</div></span>`;
};
const mhWin = state => {
  const { fr = false, price, market, on, open, taken, tab } = state;
  const t = MH_TEXT[fr ? "fr" : "en"];
  const page = document.createElement("template");
  page.innerHTML = sbWin({ fr, tabs: tab ? 3 : 2, tab: tab ? 2 : 0 });
  const others = MH_KEYS.filter(key => key !== price);
  const key = mhPicker("market", market ?? price, [[price, t.same], ...others.map(other => [other])], { t, on, open });
  const row = `<div class="field app-check-field" data-mh-row>${cgRow(on, t.title, taken ? t.taken(market) : market ? t.own : t.shared, { key, wide: true })}</div>`;
  if (tab) page.content.querySelector(".sb-body > .field").outerHTML = row;
  else {
    const picker = page.content.querySelector(".app-hotkey-picker");
    picker.closest(".field").insertAdjacentHTML("afterend", row);
    picker.outerHTML = mhPicker("price", price, MH_KEYS.map((other, index) => [other, index === 0 && (fr ? "Par défaut" : "Default")]), { t });
  }
  if (taken) page.content.querySelector("[data-mh-row] .app-hotkey-note").classList.add("warn");
  return page.innerHTML;
};
const mhSlot = key => `<div data-mh-slot="${key}"></div>`;
const mhRedraw = slot => {
  slot.innerHTML = mhWin(MH_WINDOWS[slot.dataset.mhSlot]);
  sbPlaceMark(slot);
};
const mhRedrawAll = () => document.querySelectorAll("[data-mh-slot]").forEach(mhRedraw);
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-mh-slot]").forEach(sbPlaceMark)));
new MutationObserver(mhRedrawAll).observe(document.getElementById("sheet"), { childList: true });
// The lists open and close as in section Hotkey list; here, the keys chosen, and the checkbox of the market.
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-mh-slot]");
  if (!slot) return;
  const state = MH_WINDOWS[slot.dataset.mhSlot];
  const option = event.target.closest("[data-mh-key]");
  if (option) {
    const [which, key] = option.dataset.mhKey.split("/");
    if (which === "price") state.price = key;
    else state.market = key;
    // The key of the price check: the market follows it again.
    if (state.market === state.price) state.market = null;
  } else if (event.target.closest("[data-mh-row]") && !event.target.closest(".app-hotkey-picker")) state.on = !state.on;
  else return;
  Object.assign(state, { open: false, taken: false });
  mhRedraw(slot);
});

SECTIONS.unshift(["The key of the market (26b3)", [
  ["3 · Live · under Price check, on, the same key (advised). Change either key, or uncheck it", mhSlot("shared")],
  ["4 · Live · the same row in a tab Market of its own", mhSlot("tab")],
  ["3 · Its list: the key of the price check first, which it follows", mhSlot("list")],
  ["3 · Live · a key of its own: Ctrl+D opens nothing on an empty cell any more", mhSlot("own")],
  ["3 · Its own key taken by another application", mhSlot("taken")],
  ["3 · en français, la liste ouverte", mhSlot("fr")],
]]);
