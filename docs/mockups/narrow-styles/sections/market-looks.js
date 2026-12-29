// Section The look of the categories (26b2): twelve leads to tell the categories of the market from their currencies, and from
// one another. Each is the live window of the market with its own titles, or its own list (css/market-looks.css).
//
// The bands are cut out of official illustrations of the game, © Grinding Gear Games, for this trial alone: they stay in
// outputs/, out of the repository (docs/images.md). Without them, the titles show on their plain ground.
const mkSlug = name => name.toLowerCase().replace(/'/g, "").replace(/ /g, "-");
const mkArt = (name, more = "") => `<i class="mk-art ${more}" style="background-image: url(../../outputs/2026-12-29-league-art/${mkSlug(name)}.jpg)"></i>`;
// The currency whose icon stands for its category, by its place among the most exchanged.
const MK_EMBLEM = { Currency: 2, Delirium: 1, Breach: 3, Abyss: 7, "Atziri's Temple": 1, Fragments: 6, Ritual: 8 };
// A new league has neither icon nor price yet: its first letter.
const mkEmblem = category => {
  const { id } = category.rows[MK_EMBLEM[category.name] || 0];
  return id ? `<img src="../../assets/exchange/${id}.png" alt="">` : `<b class="mk-letter">${category.name[0]}</b>`;
};
const MK_TINT = {
  Popular: "#e6dcc0", Currency: "#d9b26a", Essences: "#7db4ff", Delirium: "#b4c0cc", Breach: "#a56bff", Abyss: "#4fd98a", "Atziri's Temple": "#ff5140",
  Fragments: "#86c9a4", Runes: "#3fa9f5", Ritual: "#e0344e", "Soul Cores": "#e8a13a", Idols: "#8fbf52", "Uncut Gems": "#59d0de", Expedition: "#5f92e0",
  "Lineage Gems": "#ff7d3b", Conquerors: "#d08a4c",
};
// What each title holds, around the parts all have.
const mkTitle = (category, open, inside) => `<div class="mk-category ${open ? "is-open" : ""}" data-mk-category="${category.name}" style="--tint: ${MK_TINT[category.name]}">${inside}<span class="mk-chevron">${ICON.chevron(12)}</span></div>`;

// The week of a category: for each day, the middle of the prices of its currencies against their first day.
const mkMiddle = values => values.sort((a, b) => a - b)[values.length >> 1];
const mkWeek = category => {
  const whole = category.rows.filter(row => row.days?.length === MK_DAYS);
  return whole.length && Array.from({ length: MK_DAYS }, (_, day) => mkMiddle(whole.map(row => row.days[day] / row.days[0])));
};

// The categories as tiles that fill a rectangle, each of the size of its `weight`: cut again and again in two halves as equal
// as they can be, across the longer side.
const mkTiles = (parts, x, y, wide, tall) => {
  if (parts.length === 1) return [{ ...parts[0], x, y, wide, tall }];
  const total = parts.reduce((sum, part) => sum + part.weight, 0);
  let [cut, first] = [0, 0];
  while (cut < parts.length - 1 && (!cut || first + parts[cut].weight / 2 < total / 2)) first += parts[cut++].weight;
  const share = first / total;
  const [one, two] = [parts.slice(0, cut), parts.slice(cut)];
  return wide > tall * 1.3
    ? [...mkTiles(one, x, y, wide * share, tall), ...mkTiles(two, x + wide * share, y, wide * (1 - share), tall)]
    : [...mkTiles(one, x, y, wide, tall * share), ...mkTiles(two, x, y + tall * share, wide, tall * (1 - share))];
};
// Leads 53 and 54: all the categories stay in view, over the rows of the one chosen.
const mkChosen = (categories, state, lang) => {
  const category = categories.find(({ name }) => name === state.category) || categories[0];
  return `<div class="mk-now"><span>${category.name}</span><em>${category.count}</em></div>`
    + `<div class="mk-risen">${mkRows(category.rows, category.name, state, lang)}</div>${mkMore(category.rows, state)}<div class="mk-gap"></div>`;
};
const mkLookSwap = (slot, name) => {
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  if (state.category === name) return;
  Object.assign(state, { category: name, row: null, shown: 10, searched: false });
  mkRefresh(slot);
  slot.querySelector(".mk-body").scrollTop = 0;
  slot.querySelector(".mk-risen").classList.add("is-rising");
};

const MK_LOOKS = {
  43: { heat: "Normal", title: "The emblem: an icon in line with those of the currencies", head: (category, { open, label }) => mkTitle(category, open, `${mkEmblem(category)}<span>${label}</span><em>${category.count}</em>`) },
  44: { heat: "Normal", title: "The blocks: each title is a flat block, in small capitals", head: mkHead },
  45: { heat: "Normal", title: "Two columns: every category at a glance", head: (category, { open, label }) => mkTitle(category, open, `${mkEmblem(category)}<span>${label}</span><em>${category.count}</em>`) },

  46: { heat: "High", title: "The gray watermark: the art of each mechanic, barely there", head: (category, { open, label }) => mkTitle(category, open, `${mkArt(category.name)}<span>${label}</span><em>${category.count}</em>`) },
  47: { heat: "High", title: "The color watermark: the art comes out of the right side", head: (category, { open, label }) => mkTitle(category, open, `${mkArt(category.name)}<span>${label}</span><em>${category.count}</em>`) },
  48: { heat: "High", title: "The colors: each mechanic has its own", head: (category, { open, label }) => mkTitle(category, open, `${mkEmblem(category)}<span>${label}</span><em>${category.count}</em>`) },

  49: { heat: "Explosive", title: "The posters: tall, in color, the others go dark under the pointer", head: (category, { open, label }) => mkTitle(category, open, `${mkArt(category.name)}<span>${label}</span><em>${category.count}</em>`) },
  50: { heat: "Explosive", title: "The awakening: the pointer spreads the color and lights the embers", head: (category, { open, label }) => mkTitle(category, open, `${mkArt(category.name)}${mkArt(category.name, "is-color")}<canvas class="mk-embers"></canvas><span>${label}</span><em>${category.count}</em>`) },
  51: { heat: "Explosive", title: "The blades: slanted cuts, the one under the pointer opens wider", head: (category, { open, label }) => mkTitle(category, open, `${mkArt(category.name)}<span>${label}</span><em>${category.count}</em>`) },

  52: {
    heat: "To discover", title: "The pulse: the seven days of each category, before it is opened",
    head(category, { open, label }) {
      const days = mkWeek(category);
      if (!days) return mkTitle(category, open, `<span>${label}</span><i></i><i></i>`);
      const [low, high] = [Math.min(...days), Math.max(...days)];
      const change = Math.round(100 * (days.at(-1) - 1));
      const bars = days.map(day => `<b style="height: ${(3 + 13 * (day - low) / Math.max(high - low, .08)).toFixed(1)}px"></b>`).join("");
      return mkTitle(category, open, `<span>${label}</span><i class="mk-week ${change < 0 ? "is-down" : "is-up"}">${bars}</i><span class="mk-change ${change < 0 ? "is-down" : change ? "is-up" : ""}">${change > 0 ? "+" : change < 0 ? "−" : ""}${Math.abs(change)}%</span>`);
    },
  },
  53: {
    heat: "To discover", title: "The map: the more a category is exchanged, the larger its tile",
    list(categories, state, lang) {
      const worth = category => category.rows.reduce((sum, row) => sum + (row.worth || 0), 0);
      // The root brings the sizes closer, or Currency would fill the map; without a price, the size of the smallest.
      const parts = categories.filter(({ name }) => name !== "Popular").map(category => ({ category, weight: worth(category) ** .22 })).sort((a, b) => b.weight - a.weight);
      const least = parts.findLast(({ weight }) => weight).weight;
      for (const part of parts) part.weight ||= least;
      const tiles = mkTiles([{ category: categories[0], weight: parts[1].weight }, ...parts], 0, 0, 100, 48);
      return `<div class="mk-map">${tiles.map(({ category, x, y, wide, tall }) => `<div class="mk-tile ${category.name === state.category ? "is-on" : ""}" data-mk-category="${category.name}" title="${category.name}"
        style="left: ${x}%; top: ${y / .48}%; width: ${wide}%; height: ${tall / .48}%">${mkArt(category.name)}<span>${category.name}</span></div>`).join("")}</div>${mkChosen(categories, state, lang)}`;
    },
  },
  54: {
    heat: "To discover", title: "The shelf: sixteen icons always in view, one click from any category",
    list: (categories, state, lang) => `<div class="mk-shelf">${categories.map(category => `<div class="mk-tile ${category.name === state.category ? "is-on" : ""}" data-mk-category="${category.name}">${mkEmblem(category)}</div>`).join("")}</div>${mkChosen(categories, state, lang)}`,
  },
};
for (const [number, look] of Object.entries(MK_LOOKS)) {
  look.name = `look-${number}`;
  MK_WINDOWS[look.name] = { ...MK_START, look };
}

// The pointer over a title: where it is, for the art to follow it, and its embers (50); the name of an icon (54).
document.addEventListener("pointermove", event => {
  const title = event.target.closest?.(".look-49 .mk-category, .look-50 .mk-category");
  if (!title) return;
  const box = title.getBoundingClientRect();
  title.style.setProperty("--x", `${event.clientX - box.left}px`);
  title.style.setProperty("--y", `${event.clientY - box.top}px`);
  title.style.setProperty("--slide", (event.clientX - box.left) / box.width - .5);
  if (title.closest(".look-50") && !title.burning) mkBurn(title);
});
document.addEventListener("pointerover", event => {
  const body = event.target.closest?.(".look-54 .mk-body");
  if (!body?.querySelector(".mk-now")) return;
  const over = event.target.closest(".mk-tile")?.dataset.mkCategory;
  const state = MK_WINDOWS["look-54"];
  body.querySelector(".mk-now").classList.toggle("is-other", Boolean(over) && over !== state.category);
  body.querySelector(".mk-now span").textContent = over || state.category;
});
// The embers rise from the bottom of the title while the pointer is over it; the last ones burn out after it has left.
const mkBurn = title => {
  title.burning = true;
  const canvas = title.querySelector(".mk-embers");
  const scale = window.devicePixelRatio || 1;
  const [wide, tall] = [title.clientWidth, title.clientHeight];
  Object.assign(canvas, { width: wide * scale, height: tall * scale });
  const g = canvas.getContext("2d");
  g.scale(scale, scale);
  const tint = getComputedStyle(title).getPropertyValue("--tint");
  const embers = [];
  let before = performance.now();
  const frame = now => {
    const passed = Math.min(50, now - before) / 1000;
    before = now;
    const over = title.isConnected && title.matches(":hover");
    if (over && embers.length < 46) embers.push({ x: Math.random() * wide, y: tall + 2, up: 18 + 46 * Math.random(), sway: 6 * Math.random(), size: .7 + 1.5 * Math.random(), age: 0, life: .7 + Math.random() });
    g.clearRect(0, 0, wide, tall);
    g.globalCompositeOperation = "lighter";
    g.fillStyle = tint;
    for (const ember of embers) {
      ember.age += passed;
      ember.y -= ember.up * passed;
      g.globalAlpha = Math.max(0, 1 - ember.age / ember.life);
      g.beginPath();
      g.arc(ember.x + Math.sin(ember.age * 5 + ember.sway) * 4, ember.y, ember.size, 0, 7);
      g.fill();
    }
    g.globalAlpha = 1;
    embers.splice(0, embers.length, ...embers.filter(ember => ember.age < ember.life));
    if (over || embers.length) return requestAnimationFrame(frame);
    title.burning = false;
  };
  requestAnimationFrame(frame);
};

SECTIONS.unshift(["The look of the categories (26b2): twelve leads, open them and pass the pointer over them", Object.entries(MK_LOOKS).map(([number, { heat, title, name }]) =>
  [`${number} · ${heat} · ${title}`, `<div class="mk-look" data-mk-slot="${name}"></div>`])]);
