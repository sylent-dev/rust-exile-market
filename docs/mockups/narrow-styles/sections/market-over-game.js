// Section The market over the game (26b3, v0.7.0; specs.md, The market over the game), drawn on
// docs/wireframes/market-overlay.excalidraw: Ctrl+D with no item under the cursor opens the search and Popular beside it.
// Its rows, what they unfold and its clicks are those of the Market tab (js/market.js, sections/market-tabs.js); here, its
// window, its keys and its scene. Real prices of 2026-12-28.
const MO_LEAGUE = "Conquerors of Wraeclast";
const MO_TEXT = {
  en: { keys: "Keys go here · Esc: back to the game", ages: "poe2scout 12m ago · GGG trade 2m ago", quote: "Polishing the Divine Orbs…", failed: "Prices unavailable, retrying…" },
  fr: { keys: "Les touches vont ici · Échap\u00a0: retour au jeu", ages: "poe2scout il y a 12m · échange GGG il y a 2m" },
};
const MO_ROW = 32;
const MO_VIEW = 10 * MO_ROW; // ten results, the others with the wheel
const MO_FRAME = 50 + 28; // the search and the status bar

const moFoot = (line, keys) => `<div class="foot a ov-foot"><span class="${keys ? "kb-note" : ""}">${line}</span><span class="ov-league">${MO_LEAGUE}</span></div>`;
// Before the first prices of a league, in place of the rows: the download, or its failure.
const moNoPrices = (state, lang) => state.prices === "downloading" ? downloading(MO_LEAGUE, 40, MO_TEXT[lang].quote) : `<div class="mk-nothing">${MO_TEXT[lang].failed}</div>`;
const moWin = state => {
  const lang = state.lang || "en";
  return `<div class="win mk-over ${state.refused ? "is-refused" : ""}">${mkSearchField(state, lang)}`
    + `<div class="mk-body app-scroller">${mkList(state, lang)}</div><span class="app-scroll-bar"></span>`
    + `${moFoot(state.refused ? MO_TEXT[lang].ages : MO_TEXT[lang].keys, !state.refused)}</div>`;
};

// The row that Enter opens, the only gray one with the row unfolded: the first result, then the one the arrows or the pointer
// go to.
const moLight = (slot, follow) => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const rows = [...slot.querySelectorAll(".mk-row")];
  rows.forEach((row, index) => row.classList.toggle("is-lit", index === state.lit));
  if (follow) rows[state.lit]?.scrollIntoView({ block: "nearest" });
};
// After each drawing: as high as ten rows and what one of them unfolds, at most down to the bottom of the game (`room`, in
// the scene), and the caret, which the page can give to one window only.
const moAfter = slot => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const body = slot.querySelector(".mk-body");
  const opened = body.querySelector(".mk-opened");
  const high = MO_VIEW + (opened ? opened.offsetHeight - MO_ROW : 0);
  body.style.maxHeight = `${Math.min(high, state.room ?? high)}px`;
  // What was just unfolded comes in view, its title first.
  if (opened) body.scrollTop = Math.min(opened.offsetTop - body.offsetTop, Math.max(body.scrollTop, opened.offsetTop - body.offsetTop + opened.offsetHeight - body.clientHeight));
  const input = slot.querySelector("[data-mk-input]");
  const typed = document.createElement("span");
  typed.style.whiteSpace = "pre";
  typed.textContent = state.typed;
  input.before(typed);
  input.style.setProperty("--caret", `${typed.offsetWidth}px`);
  typed.remove();
  moLight(slot);
};

const MO_START = { over: true, tab: 1, typed: "", row: null, lit: null };
Object.assign(MK_WINDOWS, {
  over: { ...MO_START },
  overTyped: { ...MO_START, typed: "ex", lit: 0 },
  overOpened: { ...MO_START, typed: "cha", lit: 0, row: "results/Chaos Orb" },
  overCategory: { ...MO_START, typed: "ritual", lit: 0 },
  overBoth: { ...MO_START, typed: "exp", lit: 0 },
  overNothing: { ...MO_START, typed: "anul" },
  overRefused: { ...MO_START, refused: true },
  overFr: { ...MO_START, lang: "fr", typed: "orbe", lit: 0 },
  overLoading: { ...MO_START, prices: "downloading" },
  overFailed: { ...MO_START, prices: "failed" },
  scene: { ...MO_START },
});
const MO_FIRST = Object.fromEntries(Object.entries(MK_WINDOWS).filter(([, state]) => state.over).map(([key, state]) => [key, { ...state }]));

// The scene: the game of 2560 × 1440 at half scale, where a click stands for Ctrl+D with no item under the cursor. The states
// of section Closing by moving away (20c), the first letter typed pinning the window as a click in it does.
const MO_SCREEN = { width: 2560, height: 1440, gap: 32 };
const mo = { state: "closed", press: null, pressed: null, grace: null };
const moFind = selector => document.querySelector(`.mo-screen ${selector}`);
const moScreen = `<div class="mo-screen"><div class="mv-stage">
    <div class="ov-scene"><i></i></div>
    <svg class="mo-zones" width="2560" height="1440" viewBox="0 0 2560 1440"></svg>
    <div class="mo-veil"></div>
    <div class="mo-window">${mkSlot("scene")}</div>
  </div></div>
  <div class="ov-pointer-note mv-note">Click anywhere in the game: it stands for <span class="ov-key">Ctrl</span>+<span class="ov-key">D</span> with no item under the cursor. Then type a name, <span class="ov-key">↓</span> <span class="ov-key">↑</span> <span class="ov-key">Enter</span> <span class="ov-key">Esc</span>, or move the cursor away before typing. Try near the bottom and near the right edge. <b class="mo-status">Closed.</b></div>`;
const moSay = text => { document.querySelector(".mo-status").textContent = text; };
const moBox = () => mvBox(moFind(".mo-window"));
// The circle around the press and the way from it to the window (sections/move-away.js, mvZone).
const moZone = () => {
  const box = moBox();
  const edge = box.x > mo.press.x ? box.x : box.x + box.w;
  const circle = Array.from({ length: 32 }, (_, index) => ({ x: mo.press.x + MV.radius * Math.cos(index * Math.PI / 16), y: mo.press.y + MV.radius * Math.sin(index * Math.PI / 16) }));
  return mvHull([...circle, { x: edge, y: box.y - MV.funnel }, { x: edge, y: box.y + box.h + MV.funnel }]);
};
const moSet = (state, text) => {
  clearTimeout(mo.grace);
  mo.grace = null;
  mo.state = state;
  moFind(".mo-window").classList.toggle("is-open", state !== "closed");
  moFind(".mo-veil").classList.toggle("is-on", state === "pinned");
  const { x, y } = mo.press;
  moFind(".mo-zones").innerHTML = state !== "opened" ? ""
    : `<polygon points="${moZone().map(point => `${point.x},${point.y}`).join(" ")}"/><path d="M${x - 16} ${y}h32M${x} ${y - 16}v32"/>`;
  moSay(text);
};
const moClose = why => {
  moSet("closed", `Closed: ${why}.`);
  moFind("[data-mk-input]").blur();
};
const moPin = why => { if (mo.state !== "pinned") moSet("pinned", `Pinned by ${why}: it stays until Esc or a click outside.`); };
// Beside the cursor, on its right, on its left near the right edge; its top level with it, or higher when ten results
// wouldn't fit under it. Chosen once: the search never moves while the player types.
const moOpen = press => {
  mo.press = press;
  const { width, height, gap } = MO_SCREEN;
  const top = Math.min(press.y, height - MO_FRAME - MO_VIEW);
  const right = press.x + gap;
  Object.assign(moFind(".mo-window").style, { top: `${top}px`, left: `${right + 420 <= width ? right : press.x - gap - 420}px` });
  MK_WINDOWS.scene = { ...MO_START, room: height - top - MO_FRAME };
  moFind(".mo-window").classList.add("is-open");
  mkRedraw(moFind("[data-mk-slot]"));
  moSet("opened", "Opened, ready to type: it closes once the cursor leaves the dashed zone.");
  moFind("[data-mk-input]").focus({ preventScroll: true });
};
const moPoint = event => {
  const box = moFind(".mv-stage").getBoundingClientRect();
  return { x: (event.clientX - box.left) * 2, y: (event.clientY - box.top) * 2 };
};

document.addEventListener("pointermove", event => {
  const row = event.target.closest?.(".mk-over .mk-row");
  if (row) {
    const slot = row.closest("[data-mk-slot]");
    MK_WINDOWS[slot.dataset.mkSlot].lit = [...slot.querySelectorAll(".mk-row")].indexOf(row);
    moLight(slot);
  }
  if (!["opened", "entered"].includes(mo.state)) return;
  const inside = event.target.closest?.(".mo-window");
  if (mo.state === "opened") {
    if (inside) moSet("entered", "Entered: it closes once the cursor leaves it, unless a letter is typed or a click pins it.");
    else if (!event.target.closest?.(".mo-screen") || !mvInHull(moZone(), moPoint(event))) moClose("the cursor moved away, the keys are back to the game");
  } else if (inside) {
    clearTimeout(mo.grace);
    mo.grace = null;
  } else mo.grace ??= setTimeout(() => moClose("the cursor left it, the keys are back to the game"), MV.grace);
});
// The press decides, before the list is drawn again under it; the click that follows opens, never the one that closed.
document.addEventListener("pointerdown", event => {
  if (!event.target.closest(".mo-screen")) return;
  mo.pressed = mo.state;
  if (event.target.closest(".mo-window")) moPin("a click in it");
  else if (mo.state === "pinned") moClose("a click on the veil, which the game doesn't get");
  else if (mo.state !== "closed") moClose("a click in the game, which gets it too");
});
document.addEventListener("click", event => {
  if (event.target.closest(".mo-screen") && mo.pressed === "closed") moOpen(moPoint(event));
  mo.pressed = null;
});
document.addEventListener("wheel", event => { if (event.target.closest?.(".mo-window")) moPin("a turn of the wheel in it"); }, { passive: true });
// A click in the list leaves the keyboard to the search.
document.addEventListener("mousedown", event => { if (event.target.closest(".mk-over") && !event.target.closest("input")) event.preventDefault(); });
// Refused at the opening by Windows, the keyboard comes at a click in the search.
document.addEventListener("focusin", event => {
  const slot = event.target.closest("[data-mk-slot]");
  if (!slot || !MK_WINDOWS[slot.dataset.mkSlot].refused) return;
  MK_WINDOWS[slot.dataset.mkSlot].refused = false;
  slot.querySelector(".mk-over").classList.remove("is-refused");
  slot.querySelector(".ov-foot").outerHTML = moFoot(MO_TEXT.en.keys, true);
});
document.addEventListener("input", event => { if (event.target.closest(".mo-window")) moPin("the first letter typed"); });
document.addEventListener("keydown", event => {
  const slot = event.target.closest?.(".mk-over")?.closest("[data-mk-slot]");
  if (!slot) return;
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const rows = slot.querySelectorAll(".mk-row");
  const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (event.key === "Escape") {
    if (slot.dataset.mkSlot === "scene") return moClose("Esc, the keys are back to the game");
    // At real size, it opens again as it was first drawn.
    Object.assign(state, { searched: false }, MO_FIRST[slot.dataset.mkSlot]);
    mkRedraw(slot);
  } else if (step && rows.length) {
    event.preventDefault();
    state.lit = Math.max(0, Math.min(rows.length - 1, state.lit === null ? 0 : state.lit + step));
    moLight(slot, true);
  } else if (event.key === "Enter") rows[state.lit]?.click();
});

// The caret is measured again once the font is there, and the scene closed when the sheet is drawn again.
window.addEventListener("load", () => document.fonts.ready.then(() => document.querySelectorAll("[data-mk-slot]").forEach(slot => MK_WINDOWS[slot.dataset.mkSlot].over && moAfter(slot))));
new MutationObserver(() => { mo.state = "closed"; }).observe(document.getElementById("sheet"), { childList: true });

// The line of the status bar, open: the name of the league leaves it 243 px (measured on 2026-12-29).
const moLines = lines => `<div class="mo-lines">${lines.map(([title, line]) => `<div><small>${title}</small><div class="win">${moFoot(line, true)}</div></div>`).join("")}</div>`;

SECTIONS.unshift(["The market over the game (26b3)", [
  ["Live · your screen, 2560 × 1440 at half scale", moScreen],
  ["1 · The status bar with the lines of a single screen: the name of the league cuts them", moLines([
    ["Opened", MV_LINE_MOVE], ["Pinned", PG_B], ["Ouverte", MV_LINE_MOVE_FR], ["Épinglée", PG_B_FR]])],
  ["2 · One shorter line, opened or pinned (advised, drawn in every window here)", moLines([
    ["Opened or pinned", MO_TEXT.en.keys], ["Ouverte ou épinglée", MO_TEXT.fr.keys]])],
  ["Live · the keyboard refused by Windows: a click in the search gives it", mkSlot("overRefused")],
  ["Live · at the opening: ready to type, no click", mkSlot("over")],
  ["Live · “ex” typed: ten results in view, in gray the one Enter opens", mkSlot("overTyped")],
  ["Live · “cha”, then Enter: the first result unfolded", mkSlot("overOpened")],
  ["Live · en français, « orbe » tapé", mkSlot("overFr")],
  ["Live · “ritual” typed: the one name that holds it, then the category Ritual", mkSlot("overCategory")],
  ["Live · “exp” typed: the names first, then the category Expedition", mkSlot("overBoth")],
  ["Live · nothing found", mkSlot("overNothing")],
  ["The first prices of a league still downloading", mkSlot("overLoading")],
  ["The first prices couldn't be downloaded", mkSlot("overFailed")],
]]);
