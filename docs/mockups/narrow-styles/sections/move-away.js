// Section Closing by moving away (20c): the window over the game closes by itself when the pointer moves away,
// and a click in it pins it under a veil that takes the click that closes it (a player and the owner, 2026-12-19;
// redesigned with the owner on 2026-12-20). Why: the click outside that closes it today reaches the game too (an
// item picked up, the character moved). A setting, on by default; off, the closing of today.
// Three states: opened by Ctrl+D, it closes once the pointer leaves the zone around where Ctrl+D was pressed and
// the funnel from there to the edge of the window (the safe triangle of the menus), as a tooltip does; entered, it
// closes once the pointer leaves it, after a short grace that its coming back cancels; pinned by a click or a turn of
// the wheel in it, it stays until a click outside, on a translucent black veil over the game, a window of the
// application that takes the click whole (its press and its release) and closes both. The veil was probed in the
// owner's game on 2026-12-20 (docs/technical-choices.md, Veil over the game). Rejected on 2026-11-07 as the only rule
// (the 40 px of Exiled Exchange 2, hard to understand): the veil now shows the pinned state.
// The screen and the items of section Window over the game (14b1), at half scale; a click on an item, or D with the
// pointer over it, stands for Ctrl+D.

// The open decisions, each a group of tabs of the header, numbered once across the series; the default of each is
// Claude Code's advice. The address keeps them, as the sliders.
const MV_VARIANTS = {
  mvName: { label: "20c · Name", options: { 1: "1 · By moving away", 2: "2 · Pointer moves away", 3: "3 · Like a tooltip" }, fallback: "2" },
  mvCtrlD: { label: "20c · Ctrl+D pinned", options: { 4: "4 · Nothing", 5: "5 · Closes", 6: "6 · Closes, then copies" }, fallback: "6" },
  mvEsc: { label: "20c · Esc, two screens", options: { 7: "7 · To the game", 8: "8 · Closes" }, fallback: "8" },
  mvLine: { label: "20c · Line, one screen", options: { 9: "9 · Unchanged", 10: "10 · Follows the state" }, fallback: "10" },
  mvVeilIn: { label: "20c · Veil shows", options: { 11: "11 · At once", 12: "12 · Fades in" }, fallback: "11" },
};
// The values tuned by eye, in the pixels of a game 1440 high (then scaled to the height of the game).
const MV_SLIDERS = {
  mvRadius: { label: "20c · Radius", min: 35, max: 280, step: 5, unit: "px", variable: "--mv-radius", fallback: 105 },
  mvFunnel: { label: "20c · Funnel", min: 0, max: 280, step: 5, unit: "px", variable: "--mv-funnel", fallback: 70 },
  mvGrace: { label: "20c · Grace", min: 0, max: 800, step: 50, unit: "ms", variable: "--mv-grace", fallback: 250 },
  mvVeil: { label: "20c · Veil", min: 20, max: 85, step: 5, unit: "%", variable: "--mv-veil", scale: 100, fallback: 50 },
};
// Read from the address as base.js does for its own, which it read before this file was loaded.
for (const [key, v] of Object.entries(MV_VARIANTS)) {
  VARIANTS[key] = v;
  chosen[key] = params.get(key) in v.options ? params.get(key) : v.fallback;
}
for (const [key, v] of Object.entries(MV_SLIDERS)) {
  SLIDERS[key] = v;
  const value = Number(params.get(key));
  chosen[key] = params.has(key) && value >= v.min && value <= v.max ? value : v.fallback;
}

// The row of the setting, in Game, under Close with the game, checked: the default.
const MV_NAMES = {
  1: { en: "Close the window over the game by moving away", fr: "Fermer la fenêtre sur le jeu en s'éloignant" },
  2: { en: "Close when the pointer moves away", fr: "Fermer quand le pointeur s'éloigne" },
  3: { en: "Window over the game like a tooltip", fr: "Fenêtre sur le jeu comme une infobulle" },
};
const MV_HELP = {
  en: "The window over the game closes once the pointer moves away; a click in it keeps it until a click outside.",
  fr: "La fenêtre sur le jeu se ferme dès que le pointeur s'éloigne\u00a0; un clic dedans la garde jusqu'à un clic à côté.",
};
// The settings of 22aa at their first size, the row of 20c under Close with the game, with the name chosen in the tabs.
const mvSettings = fr => {
  const lang = fr ? "fr" : "en";
  const html = asSettings({ fr });
  const after = `${CG_TEXT[lang].help}</span></div></div>`;
  return html.replace(after, `${after}
    <div class="field app-check-field">${cgRow(true, MV_NAMES[chosen.mvName][lang], MV_HELP[lang])}</div>`);
};
// Drawn again at each drawing of the sheet, so that the windows follow the tabs.
const mvLive = draw => ({ toString: draw });

// The line of the status bar on a single screen, where the keys go to the window: 9 keeps the one of today; 10
// says "move away" until the window is pinned.
const MV_LINE_MOVE = "Keys go here · Esc or move away: back to the game";
const MV_LINE_MOVE_FR = "Les touches vont ici · Échap ou s'éloigner\u00a0: retour au jeu";

const mvItems = panel => Object.entries(OV_ITEMS).filter(([, it]) => it.panel === panel).map(([key, it]) => {
  const [x0, y0] = OV[panel];
  return `<div class="ov-item is-${it.rarity}" data-mv-item="${key}" style="left:${x0 + it.at[0] * OV.cell}px; top:${y0 + it.at[1] * OV.cell}px; width:${it.size[0] * OV.cell}px; height:${it.size[1] * OV.cell}px">${it.label}</div>`;
}).join("");
const mvControl = (key, label, options) => `<span class="group"><span>${label}</span>${options.map(([value, text]) =>
  `<button type="button" data-mv-control="${key}" data-value="${value}">${text}</button>`).join("")}</span>`;
const mvScreen = `<div class="mv-screen"><div class="mv-stage">
    <div class="ov-scene"><i></i></div>
    <div class="ov-panel ov-stash"><h4>Stash</h4></div>${ovGrid("stash", 12)}${mvItems("stash")}
    <div class="ov-panel ov-inventory"><h4>Inventory</h4><div class="ov-equipment"></div></div>${ovGrid("inventory", 5)}${mvItems("inventory")}
    <svg class="mv-zones" width="2560" height="1440" viewBox="0 0 2560 1440"></svg>
    <div class="mv-veil"></div>
    <div class="mv-window"></div>
  </div></div>
  <div class="mv-controls">${mvControl("screens", "Screens", [["two", "Two"], ["one", "One"]])}${mvControl("zones", "Zones", [["on", "Shown"], ["off", "Hidden"]])}</div>
  <div class="ov-pointer-note mv-note">Click an item, or press <span class="ov-key">D</span> with the pointer over it: it stands for <span class="ov-key">Ctrl</span>+<span class="ov-key">D</span>. Then move the pointer: away, toward the window, into it and out; click in it to pin it; <span class="ov-key">Esc</span> as in the game. <b class="mv-status">Closed.</b></div>`;

const MV_RULE = ssCard("The rule, the setting on (its default)", [
  "<b>Opened</b> by Ctrl+D: it closes once the pointer leaves the dashed zone, the radius around where Ctrl+D was pressed and the funnel from there to the edge of the window, as a tooltip does. The pointer that goes to the window stays in it.",
  "<b>Entered</b>: it closes once the pointer leaves it, after the grace, which the pointer coming back cancels.",
  "<b>Pinned</b> by a click or a turn of the wheel in it (a filter, a search, a field, the stats shown): it stays. The veil covers the game; a click on it is taken whole, its press and its release, closes the window and the veil, and never reaches the game.",
  "In each state, the game left closes it, and Ctrl+D on another item opens it there (pinned: 4 to 6). A window that grows or shrinks under the pointer was clicked, so pinned: it never closes for it.",
  "The setting off: the closing of today, a click outside, which reaches the game.",
]);
const MV_DECISIONS = ssCard("The open decisions: the tabs and the sliders of the header, the default of each the advice of Claude Code", [
  "<b>1 to 3</b>, the name of the setting, in the two windows on the right; in Game, under Close with the game. Advice 2: short, the window over the game named in its line.",
  "<b>4 to 6</b>, Ctrl+D while pinned, the game not seeing the pointer under the veil. 4: nothing, a click outside first; 5: it closes, a second Ctrl+D copies; 6: it closes, the veil gone first, then the item under the pointer is copied. Advice 6, one press as everywhere else, to check in the probe of 20c5 (whether the game sees the pointer again once the veil is gone), else 5.",
  "<b>7 and 8</b>, Esc on two screens while pinned, the game keeping the keyboard. 7: Esc goes to the game, which closes its panels; the window and the veil stay. 8: Esc closes them, taken from the game only while the window is pinned, as Ctrl+D is. Advice 8: the key of a window with a veil.",
  `<b>9 and 10</b>, the line of the status bar on a single screen (Screens: One, under the screen). 9: « Esc or click outside » the whole time; 10: « Esc or move away » until it is pinned, then « Esc or click outside » (in French « ${MV_LINE_MOVE_FR} », then « ${PG_B_FR} »). Advice 10: it says what closes it now.`,
  "<b>11 and 12</b>, the veil shown at once or faded in (120 ms). Advice 11: the veil is a window of its own, which a fade asks to draw a few times.",
  "<b>Sliders</b>: the radius (105 px at 1440, a cell and a half), the funnel (how far it opens past the top and the bottom of the window, 70 px), the grace (250 ms), the darkness of the veil (50 %, the one of the probe). Tuned by eye, then scaled to the height of the game.",
]);

SECTIONS.unshift(["Closing by moving away (20c): move the pointer; click an item or press D over it for Ctrl+D; decisions 1 to 12 in the tabs", [
  ["Your screen, 2560 × 1440 at half scale: stash on the left, inventory on the right", mvScreen],
  ["The rule", MV_RULE],
  ["The decisions", MV_DECISIONS],
  ["The setting in Settings, in Game, checked by default: the name of the tabs (1 to 3)", mvLive(() => mvSettings(false))],
  ["Le réglage, en français", mvLive(() => mvSettings(true))],
]]);

// The behaviour. The points are those of the screen of the game (2560 × 1440), twice those of the page.
const mv = { state: "closed", key: null, press: null, pointer: null, unfolded: false, grace: null, screens: "two", zones: "on", status: "Closed." };
const mvFind = selector => document.querySelector(`.mv-screen ${selector}`);
const mvPoint = (event, screen) => {
  const box = screen.getBoundingClientRect();
  return { x: (event.clientX - box.left) * 2, y: (event.clientY - box.top) * 2 };
};
const mvBox = element => ({ x: element.offsetLeft, y: element.offsetTop, w: element.offsetWidth, h: element.offsetHeight });
const mvInside = (box, q) => box && q.x >= box.x && q.x < box.x + box.w && q.y >= box.y && q.y < box.y + box.h;
const mvWindowBox = () => {
  const element = mvFind(".mv-window.is-open");
  return element ? mvBox(element) : null;
};
function mvStatus(text) {
  mv.status = text;
  const status = document.querySelector(".mv-status");
  if (status) status.textContent = text;
}

// The convex hull of `points` (Andrew's monotone chain), and whether `q` is inside it.
function mvHull(points) {
  const sorted = [...points].sort((a, b) => a.x - b.x || a.y - b.y);
  const cross = (o, a, b) => (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
  const half = list => list.reduce((hull, q) => {
    while (hull.length >= 2 && cross(hull.at(-2), hull.at(-1), q) <= 0) hull.pop();
    hull.push(q);
    return hull;
  }, []);
  const lower = half(sorted);
  const upper = half([...sorted].reverse());
  return lower.slice(0, -1).concat(upper.slice(0, -1));
}
function mvInHull(hull, q) {
  const sides = hull.map((a, i) => {
    const b = hull[(i + 1) % hull.length];
    return Math.sign((b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x));
  });
  return sides.every(side => side >= 0) || sides.every(side => side <= 0);
}
// The zone that keeps the window open while the pointer goes to it: the hull of the circle of the radius around the
// press and of the near edge of the window, opened by the funnel past its top and its bottom.
function mvZone() {
  const box = mvWindowBox();
  const p = mv.press;
  const radius = chosen.mvRadius;
  const edge = box.x + box.w / 2 < p.x ? box.x + box.w : box.x;
  const circle = Array.from({ length: 32 }, (_, i) => ({
    x: p.x + radius * Math.cos(i * Math.PI / 16), y: p.y + radius * Math.sin(i * Math.PI / 16) }));
  return mvHull([...circle, { x: edge, y: box.y - chosen.mvFunnel }, { x: edge, y: box.y + box.h + chosen.mvFunnel }]);
}
function mvDrawZones() {
  const zones = mvFind(".mv-zones");
  if (!zones) return;
  if (mv.zones !== "on" || mv.state !== "opened") {
    zones.innerHTML = "";
    return;
  }
  const p = mv.press;
  zones.innerHTML = `<polygon points="${mvZone().map(q => `${q.x},${q.y}`).join(" ")}"/>`
    + `<circle cx="${p.x}" cy="${p.y}" r="${chosen.mvRadius}"/>`
    + `<path d="M${p.x - 16} ${p.y}h32M${p.x} ${p.y - 16}v32"/>`;
}

// The window over the game, its status bar on a single screen saying where the keys go (9 or 10).
function mvWindowHtml() {
  const html = OV_ITEMS[mv.key].window(mv.unfolded);
  if (mv.screens !== "one") return html;
  const note = chosen.mvLine === "10" && mv.state !== "pinned" ? MV_LINE_MOVE : PG_B;
  return html.replace(/<div class="foot a ov-foot"><span>[^<]*<\/span>/, `<div class="foot a ov-foot"><span class="kb-note">${note}</span>`);
}
// Draws the scene from the state: after each change, and after the sheet is drawn again (a tab of the header).
function mvRedraw() {
  const element = mvFind(".mv-window");
  if (!element) return;
  if (mv.state === "closed") {
    element.className = "mv-window";
    element.innerHTML = "";
  } else {
    element.innerHTML = mvWindowHtml();
    element.className = "mv-window is-open";
    const right = mv.press.x > 1280;
    element.style.left = `${right ? 2560 - OV.panel - OV.width : OV.panel}px`;
    // Level with the press, moved up as much as the screen needs (14b1).
    element.style.top = `${Math.max(0, Math.min(mv.press.y, 1440 - element.offsetHeight))}px`;
  }
  mvFind(".mv-veil").classList.toggle("is-on", mv.state === "pinned");
  document.querySelectorAll(".mv-controls button").forEach(button =>
    button.setAttribute("aria-pressed", String(mv[button.dataset.mvControl] === button.dataset.value)));
  mvDrawZones();
  mvStatus(mv.status);
}
function mvStopGrace() {
  clearTimeout(mv.grace);
  mv.grace = null;
}
function mvClose(why) {
  mvStopGrace();
  Object.assign(mv, { state: "closed", key: null, press: null, unfolded: false });
  mv.status = `Closed: ${why}.`;
  mvRedraw();
}
function mvOpen(key, press, why = "Ctrl+D") {
  mvStopGrace();
  Object.assign(mv, { state: "opened", key, press, unfolded: false });
  mv.status = `Opened by ${why} on ${OV_ITEMS[key].label}: it closes once the pointer leaves the dashed zone.`;
  mvRedraw();
}
function mvPin(why) {
  mvStopGrace();
  if (mv.state !== "pinned") {
    mv.state = "pinned";
    mv.status = `Pinned by ${why}: it stays until a click outside, on the veil.`;
  }
  mvRedraw();
}
const mvItemAt = q => [...document.querySelectorAll(".mv-screen [data-mv-item]")].find(element => mvInside(mvBox(element), q));

// The pointer moves over the screen, or leaves it (the other screen, the page): far from everything.
function mvMove(q) {
  mv.pointer = q;
  if (mv.state === "opened") {
    if (q && mvInside(mvWindowBox(), q)) {
      mv.state = "entered";
      mvStatus("Entered: it closes once the pointer leaves it, after the grace.");
      mvDrawZones();
    } else if (!q || !mvInHull(mvZone(), q)) {
      mvClose("the pointer moved away, out of the dashed zone");
    }
  } else if (mv.state === "entered") {
    if (q && mvInside(mvWindowBox(), q)) {
      if (mv.grace) {
        mvStopGrace();
        mvStatus("Back in the window before the end of the grace: it stays.");
      }
    } else if (!mv.grace) {
      mvStatus(`Left the window: it closes in ${chosen.mvGrace} ms, unless the pointer comes back.`);
      mv.grace = setTimeout(() => {
        mv.grace = null;
        mvClose("the pointer left it");
      }, chosen.mvGrace);
    }
  }
}
document.addEventListener("mousemove", event => {
  const screen = event.target.closest?.(".mv-screen");
  if (screen) mvMove(mvPoint(event, screen));
  else if (mv.pointer) mvMove(null);
});

// Ctrl+D (D with the pointer over the screen), and Esc as in the game.
function mvHotkey() {
  const q = mv.pointer;
  const element = q && mvItemAt(q);
  if (mv.state === "pinned") {
    if (chosen.mvCtrlD === "4") {
      mvStatus("Ctrl+D does nothing while it is pinned (4): the game doesn't see the pointer under the veil; a click outside first.");
    } else if (chosen.mvCtrlD === "6" && element) {
      mvOpen(element.dataset.mvItem, q, "Ctrl+D while pinned (6), the veil gone first, then the copy,");
    } else {
      mvClose(chosen.mvCtrlD === "5" ? "Ctrl+D while pinned (5); a second Ctrl+D copies" : "Ctrl+D while pinned, over no item");
    }
  } else if (element) {
    mvOpen(element.dataset.mvItem, q);
  } else {
    mvStatus("Ctrl+D over no item: nothing copied, the window stays as it was.");
  }
}
function mvEscape() {
  if (mv.state === "closed") return;
  if (mv.screens === "one") {
    mvClose("Esc (a single screen, where the window is the active one); the game is the active window again");
  } else if (mv.state === "pinned" && chosen.mvEsc === "8") {
    mvClose("Esc (8), taken from the game while the window is pinned");
  } else {
    mvStatus(`Esc went to the game, which keeps the keyboard on two screens (its panels close); the window stays${mv.state === "pinned" ? ", and the veil too (7)" : ""}.`);
  }
}
document.addEventListener("keydown", event => {
  if (!mv.pointer || event.target.closest?.("input, textarea")) return;
  if (event.key === "d" || event.key === "D") mvHotkey();
  else if (event.key === "Escape") mvEscape();
});

document.addEventListener("wheel", event => {
  if (event.target.closest?.(".mv-window")) mvPin("a turn of the wheel in it");
}, { passive: true });
document.addEventListener("click", event => {
  // A tab draws the sheet again (its own listener runs first, and takes the tab out of the page): the scene is
  // drawn again from its state.
  if (event.target.dataset?.variant) {
    mvRedraw();
    return;
  }
  const control = event.target.closest(".mv-controls button");
  if (control) {
    mv[control.dataset.mvControl] = control.dataset.value;
    mvRedraw();
    return;
  }
  const screen = event.target.closest(".mv-screen");
  if (!screen) return;
  if (event.target.closest(".mv-window")) {
    if (event.target.closest(".stats-toggle .pill")) mv.unfolded = !mv.unfolded;
    mvPin("a click in it");
    return;
  }
  if (event.target.closest(".mv-veil")) {
    mvClose("a click on the veil, taken whole, its press and its release; the game got nothing");
    return;
  }
  const element = event.target.closest("[data-mv-item]");
  if (element) mvOpen(element.dataset.mvItem, mvPoint(event, screen));
  else if (mv.state !== "closed") mvClose("a click in the game, which reaches it too");
});
// A slider of the header: the zone drawn again at once.
document.addEventListener("input", event => {
  if (event.target.dataset?.slider?.startsWith("mv")) mvDrawZones();
});
// The first drawing of the sheet comes after this file (render.js): the controls are set once it is there.
addEventListener("load", mvRedraw);
