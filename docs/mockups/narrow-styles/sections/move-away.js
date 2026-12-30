// Section Closing by moving away (20c): the window over the game closes by itself when the pointer moves away,
// and a click in it pins it under a veil that takes the click that closes it (a player and the owner, 2026-12-19;
// redesigned with the owner on 2026-12-20). Why: the click outside that closes it today reaches the game too (an
// item picked up, the character moved). A setting, on by default; off, the closing of today.
// Two states: opened by Ctrl+D, it closes a short while after the pointer left one zone, around where Ctrl+D was
// pressed, around the window and on the way between them (the safe triangle of the menus), unless it comes back
// meanwhile; pinned by a click or a turn of the wheel in it, it stays until a click outside, on a translucent black veil over the game, a window of the
// application that takes the click whole (its press and its release) and closes both. The veil was probed in the
// owner's game on 2026-12-20 (docs/technical-choices.md, Veil over the game). Rejected on 2026-11-07 as the only rule
// (the 40 px of Exiled Exchange 2, hard to understand): the veil now shows the pinned state.
// The screen and the items of section Window over the game (14b1), at half scale; a click on an item, or D with the
// pointer over it, stands for Ctrl+D.

// Decided with the owner on 2026-12-20: the name 2, Ctrl+D while pinned 6, Esc on two screens 8, the line of a
// single screen 10, the veil shown at once (11), at 20 % of black.
// The zone and the delay are open again since 2026-12-30 (owner: the window is lost without wanting it, above all just
// past its edge): three sliders of the header, in cells of the inventory and in seconds, for both windows over the
// game (sections/market-over-game.js). Until then: a cell and a half around the item, closed at once; nothing around
// the window, closed after 0.25 s. In the pixels of a game 1440 high here, scaled to the height of the game.
const MV = {
  get radius() { return chosen.awayItem * OV.cell; },
  get margin() { return chosen.awayWindow * OV.cell; },
  get delay() { return chosen.awayDelay * 1000; },
};

// The row of the setting, under Hotkey, after Price check in the game, checked: the default. Not under Game, where
// it would follow Close with the game, which quits the application: it is read as the window of the price there.
const MV_NAME = { en: "Close when the cursor moves away", fr: "Fermer quand le curseur s'éloigne" };
const MV_HELP = {
  en: "The window over the game closes once the cursor moves away; a click in it keeps it until a click outside.",
  fr: "La fenêtre par-dessus le jeu se ferme dès que le curseur s'éloigne\u00a0; un clic dedans la garde jusqu'à un clic ailleurs.",
};
const MV_HOTKEY_HELP = { en: HK_HELP, fr: "Copie l'objet sous le curseur et affiche son prix par-dessus le jeu." };
// The settings of 22aa at their first size, the row of 20c under the row of the hotkey.
const mvSettings = fr => {
  const lang = fr ? "fr" : "en";
  const after = `${MV_HOTKEY_HELP[lang]}</span></div></div>`;
  return asSettings({ fr }).replace(after, `${after}
    <div class="field app-check-field">${cgRow(true, MV_NAME[lang], MV_HELP[lang])}</div>`);
};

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

const MV_RULE = ssCard("The rule, the setting on (its default), decided with the owner on 2026-12-20", [
  "<b>Opened</b> by Ctrl+D (its zone and its delay proposed on 2026-12-30, the sliders 13 to 15 to choose): it stays while the pointer is in the dashed zone, around the item (13), around the window (14) and on the way between them, whether the pointer went in the window or not. Out of the zone, it closes after a delay (15), which the pointer coming back cancels.",
  "<b>Pinned</b> by a click or a turn of the wheel in it (a filter, a search, a field, the stats shown): it stays. The veil, 20 % of black shown at once, covers the game; a click on it is taken whole, its press and its release, closes the window and the veil, and never reaches the game.",
  "<b>Ctrl+D while pinned</b> (6): the window and the veil close, then the item under the pointer is copied, one press as everywhere else; 5 (they close, a second Ctrl+D copies) if the probe of 20c5 shows that the game doesn't see the pointer again once the veil is gone.",
  "<b>Esc while pinned, on two screens</b> (8), where the game keeps the keyboard: it closes the window and the veil, taken from the game only while the window is pinned, as Ctrl+D is. On a single screen, Esc closes the window in each state, as today.",
  `<b>The line of the status bar on a single screen</b> (10): « ${PG_B} » (« ${PG_B_FR} »), in each state since 2026-12-29 (owner, 26b3).`,
  "In each state, the game left closes it, and Ctrl+D on another item opens it there. A window that grows or shrinks under the pointer was clicked, so pinned: it never closes for it. The setting off: the closing of today, a click outside, which reaches the game.",
  "The scene is at half scale: the hand travels half as far as in the game, where the values are tried last.",
  "Set aside: the names « Close the window over the game by moving away » (1) and « Window over the game like a tooltip » (3); Ctrl+D doing nothing while pinned (4); Esc left to the game (7); the line of today the whole time (9); the veil faded in (12), a window of its own drawn a few times; the veil at 50 %, the one of the probe.",
]);

SECTIONS.unshift(["Closing by moving away (20c): its zone and its delay to choose, the sliders 13 to 15 of the header; click an item or press D over it for Ctrl+D, then move the pointer", [
  ["Your screen, 2560 × 1440 at half scale: stash on the left, inventory on the right", mvScreen],
  ["The rule", MV_RULE],
  ["The setting in Settings, under Hotkey, checked by default", mvSettings(false)],
  ["Le réglage, en français", mvSettings(true)],
]]);

// The behaviour. The points are those of the screen of the game (2560 × 1440), twice those of the page.
const mv = { state: "closed", key: null, press: null, pointer: null, unfolded: false, leaving: null, isAwaited: false, screens: "two", zones: "on", status: "Closed." };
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
// The zone that keeps a window over the game open at `box`, Ctrl+D pressed at `press`: the hull of the circle around
// the press and of the window with its margin.
function mvZone(press, box) {
  const { radius, margin } = MV;
  const circle = Array.from({ length: 32 }, (_, i) => ({
    x: press.x + radius * Math.cos(i * Math.PI / 16), y: press.y + radius * Math.sin(i * Math.PI / 16) }));
  const corners = [box.x - margin, box.x + box.w + margin].flatMap(x =>
    [box.y - margin, box.y + box.h + margin].map(y => ({ x, y })));
  return mvHull([...circle, ...corners]);
}
const mvZoneSvg = (press, box) => `<polygon points="${mvZone(press, box).map(q => `${q.x},${q.y}`).join(" ")}"/>`
  + `<path d="M${press.x - 16} ${press.y}h32M${press.x} ${press.y - 16}v32"/>`;
function mvDrawZones() {
  const zones = mvFind(".mv-zones");
  if (!zones) return;
  if (mv.zones !== "on" || mv.state !== "opened") {
    zones.innerHTML = "";
    return;
  }
  const { x, y } = mv.press;
  zones.innerHTML = mvZoneSvg(mv.press, mvWindowBox()) + `<circle cx="${x}" cy="${y}" r="${MV.radius}"/>`;
}

// The window over the game, its status bar on a single screen saying where the keys go (9 or 10).
function mvWindowHtml() {
  const html = OV_ITEMS[mv.key].window(mv.unfolded);
  if (mv.screens !== "one") return html;
  return html.replace(/<div class="foot a ov-foot"><span>[^<]*<\/span>/, `<div class="foot a ov-foot"><span class="kb-note">${PG_B}</span>`);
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
function mvStay() {
  clearTimeout(mv.leaving);
  mv.leaving = null;
}
function mvClose(why) {
  mvStay();
  Object.assign(mv, { state: "closed", key: null, press: null, unfolded: false });
  mv.status = `Closed: ${why}.`;
  mvRedraw();
}
function mvOpen(key, press, why = "Ctrl+D") {
  mvStay();
  Object.assign(mv, { state: "opened", key, press, unfolded: false, isAwaited: false });
  mv.status = `Opened by ${why} on ${OV_ITEMS[key].label}: it stays while the pointer is in the dashed zone.`;
  mvRedraw();
}
function mvPin(why) {
  mvStay();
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
  if (mv.state !== "opened") return;
  if (q && mvInHull(mvZone(mv.press, mvWindowBox()), q)) {
    mv.isAwaited = false;
    if (mv.leaving) {
      mvStay();
      mvStatus("Back in the zone before the end of the delay: it stays.");
    }
  } else if (!mv.leaving && !mv.isAwaited) {
    mvStatus(`Out of the zone: it closes in ${chosen.awayDelay} s, unless the pointer comes back.`);
    mv.leaving = setTimeout(() => mvClose("the pointer left the zone"), MV.delay);
  }
}
document.addEventListener("mousemove", event => {
  const screen = event.target.closest?.(".mv-screen");
  if (screen) mvMove(mvPoint(event, screen));
  else if (mv.pointer) mvMove(null);
});

// A slider of the zone shows what it changes: a window opened if none is, which waits for the pointer to come in its zone.
// Heard on the document, after the header kept the new value (js/render.js).
document.addEventListener("input", event => {
  if (!event.target.dataset.slider?.startsWith("away")) return;
  if (mv.state === "closed") {
    const item = document.querySelector('.mv-screen [data-mv-item="ring"]') ?? document.querySelector(".mv-screen [data-mv-item]");
    const box = mvBox(item);
    mvOpen(item.dataset.mvItem, { x: box.x + box.w / 2, y: box.y + box.h / 2 }, "a slider");
    mv.isAwaited = true;
  }
  mvDrawZones();
});

// Ctrl+D (D with the pointer over the screen), and Esc as in the game.
function mvHotkey() {
  const q = mv.pointer;
  const element = q && mvItemAt(q);
  if (mv.state === "pinned") {
    if (element) mvOpen(element.dataset.mvItem, q, "Ctrl+D while pinned, the veil gone first, then the copy,");
    else mvClose("Ctrl+D while pinned, over no item");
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
  } else if (mv.state === "pinned") {
    mvClose("Esc, taken from the game while the window is pinned");
  } else {
    mvStatus("Esc went to the game, which keeps the keyboard on two screens (its panels close); the window stays until the pointer moves away.");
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
  // A tab of the header (the style, the league) draws the sheet again (its own listener runs first, and takes the
  // tab out of the page): the scene is drawn again from its state.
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
// The first drawing of the sheet comes after this file (render.js): the controls are set once it is there.
addEventListener("load", mvRedraw);
