// Section The launch with a history kept (26d7c; owner, 2026-12-31): every item folded, and the invitation to copy at the very
// top, over the list, a row whose keys are where the items have their price, right where the next one will open. No close
// button: the first copy takes it away, one that can't be read too, whose sentences take its place. Set aside: the invitation of
// the empty window whole, twice as high, which left two items and a half of the list in the lowest window; one line under the
// tabs, out of the list, which moved it all at the first copy. The note on the windowed fullscreen stays in the empty window: who
// has a history has already copied.
const KH_TEXT = {
  en: { copy: "Copy an item in the game", price: "The price shows up here.",
    taken: ["Ctrl+D is taken by another application.", "Choose another key in the settings."] },
  fr: { copy: "Copiez un objet en jeu", price: "Son prix s'affichera ici.",
    taken: ["Ctrl+D est déjà pris par une autre application.", "Choisissez une autre touche dans les réglages."] },
};
// Ctrl + C when the key of the application is taken: never a key that does nothing. A click on the keys stands for the copy.
const khInvitation = (lang, taken) => `<div class="kh-row"><span><b>${KH_TEXT[lang].copy}</b><small>${KH_TEXT[lang].price}</small></span>
  <span class="kh-keys" data-kh-copy title="In the mock-up: stands for the copy in the game">${hkKeys(["Ctrl", taken ? "C" : "D"])}</span></div>`;

// The items of the day before, and the one the first copy adds, unfolded.
const KH_KEPT = MK_ITEMS.slice(1).map((entry, index) => ({ ...entry, age: index < 14 ? "1d" : "2d", ...entry.currency && { back: index < 14 ? 1 : 2 } }));
const KH_COPIED = { ...MK_ITEMS[0], worth: null, age: "<1m", price: undefined, offers: undefined };

const khWindow = ({ taken = false, lang = "en", ...more } = {}) => {
  const state = { ...MK_START, tab: 0, item: null, lang, ...more, invited: true };
  if (taken) Object.assign(state, { warnings: KH_TEXT[lang].taken, invitation: hkEmptyC });
  state.items = () => state.invited ? [{ message: khInvitation(lang, taken) }, ...KH_KEPT] : [KH_COPIED, ...KH_KEPT];
  return state;
};
Object.assign(MK_WINDOWS, {
  khLaunch: khWindow(),
  khTaken: khWindow({ taken: true }),
  khFirst: { ...MK_START, tab: 0, before: true, warnings: KH_TEXT.en.taken, invitation: hkEmptyC },
  khLow: khWindow({ taken: true, lang: "fr", low: true }),
});
document.addEventListener("click", event => {
  const slot = event.target.closest("[data-kh-copy]")?.closest("[data-mk-slot]");
  if (!slot) return;
  Object.assign(MK_WINDOWS[slot.dataset.mkSlot], { invited: false, item: 0 });
  mkRedraw(slot);
});

SECTIONS.splice(2, 0, ["The launch with a history kept (26d7c)", [
  ["Live · every item folded, the invitation at the head of the list. A click on the keys stands for the first copy", mkSlot("khLaunch")],
  ["Live · the key taken: the band until the key is free, changed or turned off; Ctrl + C invited", mkSlot("khTaken")],
  ["The key taken, before the first item: not repeated under the invitation", mkSlot("khFirst")],
  ["Live · en français, the lowest and narrowest window (360 × 420), the key taken", mkSlot("khLow")],
]]);
