// Open (26b2): how a category of the market opens. The engine, a card with the list of the market where a click opens a
// category; the motions are in sections/market-openings.js. Each frame is a function of the time alone, as egui draws it:
// what moves, stretches, fades, is cut or is drawn over the list, never a blur nor a text that turns.
const moClamp = p => Math.min(1, Math.max(0, p));
const moMix = (from, to, p) => from + (to - from) * p;
const moOut = p => 1 - (1 - moClamp(p)) ** 3;
// Past the end by a little, then back.
const moBack = (p, much = 1.4) => 1 + (much + 1) * (moClamp(p) - 1) ** 3 + much * (moClamp(p) - 1) ** 2;
const moSpring = p => p <= 0 ? 0 : p >= 1 ? 1 : 1 - Math.exp(-7 * p) * Math.cos(9 * p);
// The same number from 0 to 1 each time for the same seed.
const moChance = seed => { const wave = Math.sin(seed * 127.1 + 311.7) * 43758.5453; return wave - Math.floor(wave); };

const MO_ROW = 32;
const MO_SPEED = { full: 1, half: .5, slow: .2 };
// The category left folds in the same way for all: what goes away is never waited for.
const MO_CLOSE = 150;
const moUnroll = (t, { full }) => full * moOut(t / 180);

const moBlocks = () => [{ name: "Popular", count: MK_POPULAR.length, rows: MK_POPULAR.map(mkFind) }, ...MK_CATEGORIES];
const moRows = category => category.rows.slice(0, 10).map((currency, index) => mkRow(currency, { key: "", even: index % 2 === 0, lang: "en" })).join("")
  + `<div class="mo-tail">${category.rows.length > 10 ? `<div class="more mk-more">${ICON.downDouble(16)}</div>` : ""}<div class="mk-gap"></div></div>`;
const moCard = number => `<div class="mk-card mo-card" data-mo="${number}"></div>`;
const moFill = card => {
  card.innerHTML = `<div class="mo-list mk-body app-scroller">${moBlocks().map((category, index) => `<div class="mo-block">
      <div class="mk-category ${index ? "" : "is-open"}" data-mo-title="${index}"><span>${category.name}</span><em>${category.count}</em><span class="mk-chevron">${ICON.chevron(12)}</span></div>
      <div class="mo-fold">${index ? "" : moRows(category)}</div></div>`).join("")}<div class="mo-end"></div></div><span class="app-scroll-bar"></span><canvas class="mo-air"></canvas>`;
  card.run = null;
};

const moPlace = (row, { x = 0, y = 0, scale = 1, alpha = 1, left = 0, right = 0, texts = 1, icon = 1, glow = 0, over = 0, shadow = 0 }) => {
  row.el.style.transform = `translate(${x}px, ${y}px) scale(${scale})`;
  row.el.style.opacity = alpha;
  row.el.style.zIndex = over;
  row.el.style.boxShadow = shadow ? `0 6px 14px rgba(0, 0, 0, ${shadow})` : "";
  row.el.style.setProperty("--mo-glow", glow);
  row.icon.style.opacity = icon;
  row.icon.style.transform = row.name.style.transform = `translateX(${left}px)`;
  row.name.style.opacity = texts;
  for (const side of [row.price, row.change]) if (side) { side.style.transform = `translateX(${right}px)`; side.style.opacity = texts; }
};
const moWrite = (row, price, change, up) => {
  if (!row.change) return;
  row.price.firstChild.data = price + (row.currency.turned ? " " : "");
  row.change.textContent = change;
  row.change.className = `mk-change ${up === undefined ? "" : up ? "is-up" : "is-down"}`;
};

// One frame, `t` milliseconds after the click.
const moTick = (run, t) => {
  const { card, list, motion, anchor, opening, closing } = run;
  if (closing) closing.fold.style.height = `${run.from * (1 - moOut(t / MO_CLOSE))}px`;
  if (opening) {
    opening.fold.style.height = `${Math.max(0, motion.height ? motion.height(t, run) : moUnroll(t, run))}px`;
    run.rows.forEach((row, index) => moPlace(row, motion.row?.(t, index, run) || {}));
    run.tail.style.opacity = moClamp((t - motion.total + 160) / 160);
    motion.also?.(t, run);
    const [x, y] = motion.shake?.(t, run) || [0, 0];
    list.style.transform = x || y ? `translate(${x}px, ${y}px)` : "";
  }
  // The title clicked stays under the pointer while the category over it folds, and goes up just enough for its rows to be
  // in view.
  list.scrollTop = anchor.block.offsetTop - moMix(run.y0, run.y1, moOut(t / (motion.glide || 220)));
  const g = run.air;
  g.clearRect(0, 0, card.clientWidth, card.clientHeight);
  if (opening && motion.paint) {
    run.top = opening.fold.getBoundingClientRect().top - card.getBoundingClientRect().top;
    g.save();
    motion.paint(g, t, run);
    g.restore();
  }
};
const moEnd = run => {
  const { card, list, opening, closing } = run;
  moTick(run, 1e6);
  run.air.clearRect(0, 0, card.clientWidth, card.clientHeight);
  if (closing) { closing.fold.innerHTML = ""; closing.fold.style.height = ""; }
  if (opening) {
    const scrolled = list.scrollTop;
    opening.fold.innerHTML = moRows(opening.category);
    Object.assign(opening.fold.style, { height: "", overflow: "" });
    opening.title.querySelector("em").textContent = opening.category.count;
    list.querySelectorAll(".mk-category").forEach(title => title.removeAttribute("style"));
    list.style.transform = "";
    list.scrollTop = scrolled;
  }
  card.run = null;
};

// `at`, the point clicked in the card.
const moStart = (card, index, at) => {
  if (card.run) moEnd(card.run);
  const list = card.querySelector(".mo-list");
  const motion = MO_MOTIONS[card.dataset.mo];
  const part = title => {
    const block = title.closest(".mo-block");
    return { title, block, fold: block.querySelector(".mo-fold"), category: moBlocks()[title.dataset.moTitle] };
  };
  const clicked = part(list.querySelector(`[data-mo-title="${index}"]`));
  const open = list.querySelector(".mk-category.is-open");
  const closing = open && part(open);
  const opening = clicked.title === open ? null : clicked;
  const run = { card, list, motion, opening, closing, anchor: clicked, at, from: closing?.fold.offsetHeight, y0: clicked.block.offsetTop - list.scrollTop };
  const canvas = card.querySelector(".mo-air");
  const scale = window.devicePixelRatio || 1;
  Object.assign(canvas, { width: card.clientWidth * scale, height: card.clientHeight * scale });
  run.air = canvas.getContext("2d");
  run.air.scale(scale, scale);
  run.wide = card.clientWidth;
  open?.classList.remove("is-open");
  const end = list.querySelector(".mo-end");
  if (opening) {
    opening.title.classList.add("is-open");
    opening.fold.innerHTML = moRows(opening.category);
    if (motion.spill) opening.fold.style.overflow = "visible";
    run.full = opening.fold.scrollHeight;
    run.tail = opening.fold.querySelector(".mo-tail");
    run.rows = [...opening.fold.querySelectorAll(".mk-row")].map((el, row) => ({
      el, currency: opening.category.rows[row], icon: el.children[0], name: el.children[1], price: el.querySelector(".mk-price"), change: el.querySelector(".mk-change"),
    }));
    const view = list.clientHeight;
    const block = opening.title.offsetHeight + run.full;
    run.y1 = motion.toTop ? 0 : Math.min(run.y0, Math.max(0, view - block));
    // The last categories can go up to the top too.
    const under = 30 * (moBlocks().length - 1 - index);
    end.style.height = motion.toTop ? `${Math.max(0, view - block - under)}px` : "";
    card.back = card.back ?? list.scrollTop;
  } else {
    // Folded again, the list comes back to where it was.
    run.y1 = motion.toTop ? clicked.block.offsetTop - (card.back || 0) : Math.max(0, run.y0);
    card.back = null;
  }
  card.run = run;
  return run;
};
const moPlay = run => {
  const total = Math.max(run.opening ? run.motion.total : 0, run.motion.glide || 220);
  let before = performance.now();
  let t = 0;
  const frame = now => {
    if (run.card.run !== run) return;
    t += (now - before) * MO_SPEED[chosen.tempo];
    before = now;
    if (t >= total) return moEnd(run);
    moTick(run, t);
    requestAnimationFrame(frame);
  };
  moTick(run, 0);
  requestAnimationFrame(frame);
};
document.addEventListener("click", event => {
  const title = event.target.closest("[data-mo-title]");
  if (!title) return;
  const card = title.closest(".mo-card");
  const box = card.getBoundingClientRect();
  moPlay(moStart(card, Number(title.dataset.moTitle), { x: event.clientX - box.left, y: event.clientY - box.top }));
});
new MutationObserver(() => document.querySelectorAll(".mo-card").forEach(moFill)).observe(document.getElementById("sheet"), { childList: true });
