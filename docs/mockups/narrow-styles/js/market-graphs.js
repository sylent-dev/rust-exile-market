// The graph of a currency unfolded (26b2): a bar per day of its last 7 days, that of its price in color (owner, 2026-12-28), drawn on
// a canvas with what egui can draw too: rectangles, polygons, strokes, colors that fade from one point to the next,
// circles. Set aside: the curves, the steps, the blocks won or lost, the flask, the passive tree, the piles. The looks of
// the bars (`MK_BARS`) and what stands beside them (`MK_LAYOUTS`) are open, on sections/market-graphs.js.
const MK_LAYOUTS = { 13: "left", 14: "right", 15: "well", 16: "stacked", 17: "under", 18: "bare" };

const mkMix = (from, to, share) => from + (to - from) * share;
const mkHex = hex => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16));
const mkClamp = value => Math.max(0, Math.min(1, value));
const mkRgba = (hex, alpha = 1) => `rgba(${mkHex(hex).join(", ")}, ${mkClamp(alpha)})`;
// The color at `share` of a scale of colors evenly set.
const mkScale = (colors, share, alpha = 1) => {
  const at = Math.min(.9999, mkClamp(share)) * (colors.length - 1);
  const [from, to] = [mkHex(colors[Math.floor(at)]), mkHex(colors[Math.floor(at) + 1])];
  return `rgba(${from.map((value, index) => Math.round(mkMix(value, to[index], at % 1))).join(", ")}, ${mkClamp(alpha)})`;
};
// A number between 0 and 1, always the same for `seed`.
const mkChance = seed => { const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453; return value - Math.floor(value); };
const mkStroke = (g, color, width) => { Object.assign(g, { strokeStyle: color, lineWidth: width, lineJoin: "round", lineCap: "round" }); g.stroke(); };
const mkDisc = (g, x, y, radius, color) => { g.beginPath(); g.arc(x, y, radius, 0, 7); g.fillStyle = color; g.fill(); };
const mkBlock = (g, x, y, wide, tall, color) => { g.fillStyle = color; g.fillRect(x, y, wide, tall); };
const mkShape = (g, points, color) => { g.beginPath(); points.forEach(point => g.lineTo(...point)); g.closePath(); g.fillStyle = color; g.fill(); };
// Colors that fade from `top` to `bottom`: pairs of a place and a color.
const mkFade = (g, top, bottom, ...stops) => {
  const fade = g.createLinearGradient(0, top, 0, bottom);
  stops.forEach(([place, color]) => fade.addColorStop(place, color));
  return fade;
};

const MK_HEAT = ["#3a1010", "#8f2a18", "#d9541e", "#f59a35", "#ffd27a", "#fff4d6"];
const MK_SLATE = ["#1c2530", "#2a3440", "#44546a", "#7f93ad"];

// Each painter draws in `w` by `h`. `bars(top)`, the bars under that height, risen as they are `since` the opening: their
// left `x`, their top `y`, `wide`, `tall`, `share` of the height between the lowest and the highest price, `now` for the
// last one. `trend`, the green or the red of the change; `t`, the seconds spent moving.
const MK_BARS = {
  // 19. Flat, that of now in the color of the change.
  19: ({ g, bars, trend, color }) => bars(4).forEach(({ x, y, wide, tall, now }) => mkBlock(g, x, y, wide, tall, now ? trend : color.line)),
  // 20. The older, the fainter.
  20: ({ g, bars, trend }) => bars(4).forEach(({ x, y, wide, tall, now, index }) => mkBlock(g, x, y, wide, tall, now ? trend : mkScale(MK_SLATE, .1 + index * .11))),
  // 21. A cap tells the day won or lost against the day before.
  21: ({ g, bars, trend, color, days }) => bars(4).forEach(({ x, y, wide, tall, now, index }) => {
    mkBlock(g, x, y, wide, tall, now ? trend : color.line);
    if (index && !now) mkBlock(g, x, y, wide, Math.min(3, tall), days[index] >= days[index - 1] ? color.rise : color.fall);
  }),

  // 22. The price of now falls from the sky, once; then the flat bars.
  22: ({ g, w, h, bars, trend, color, since }) => {
    const hit = since - .78;
    const all = bars(4);
    const last = all.at(-1);
    const middle = last.x + last.wide / 2;
    all.slice(0, -1).forEach(({ x, y, wide, tall }) => {
      const late = hit - (middle - x) / 900;
      const jump = late > 0 ? Math.abs(Math.sin(late * 13)) * 13 * Math.exp(-late * 5) * (.35 + .65 * x / w) : 0;
      mkBlock(g, x, y - jump, wide, tall, color.line);
    });
    if (hit < 0) {
      const fall = mkClamp((since - .6) / .18);
      if (since > .6) {
        const y = mkMix(-last.full - 40, h - last.full, fall * fall);
        mkBlock(g, last.x, y - 60, last.wide, 60, mkFade(g, y - 60, y, [0, mkRgba(trend, 0)], [1, mkRgba(trend, .5)]));
        mkBlock(g, last.x, y, last.wide, last.full, trend);
      }
      return;
    }
    const flash = Math.exp(-hit * 5);
    g.save();
    g.beginPath(); g.rect(-10, -10, w + 20, h + 10); g.clip();
    g.globalCompositeOperation = "lighter";
    for (const [speed, width] of [[250, 10], [180, 4]]) {
      g.beginPath(); g.ellipse(middle, h, speed * hit ** .6, speed * .42 * hit ** .6, 0, Math.PI, 2 * Math.PI);
      mkStroke(g, mkRgba(trend, .5 * Math.exp(-hit * 4.5)), width * (1 - mkClamp(hit)));
    }
    g.restore();
    mkBlock(g, last.x, h - last.full, last.wide, last.full, trend);
    mkBlock(g, last.x, h - last.full, last.wide, last.full, `rgba(255, 255, 255, ${.9 * flash})`);
    for (let piece = 0; piece < 34; piece += 1) {
      const life = hit / (.7 + .7 * mkChance(piece));
      if (life >= 1) continue;
      const turn = Math.PI * (1.02 + .75 * mkChance(piece + 50));
      const speed = 70 + 190 * mkChance(piece + 90);
      const [x, y] = [middle + Math.cos(turn) * speed * hit, h - 6 + Math.sin(turn) * speed * hit + 260 * hit * hit];
      const size = 1.2 + 2.6 * mkChance(piece + 20) * (1 - life);
      if (y < h) mkBlock(g, x, y, size, size, piece % 3 ? mkRgba(trend, 1 - life) : `rgba(255, 255, 255, ${1 - life})`);
    }
  },
  // 23. Ingots: the higher the price, the hotter; sparks leave the one of now.
  23: ({ g, h, bars, t }) => {
    const all = bars(14);
    all.forEach(({ x, y, wide, tall, share, now, index }) => {
      const heat = (.3 + .6 * share) * (.94 + .06 * Math.sin(t * 5 + index * 2)) + (now ? .1 : 0);
      mkBlock(g, x, y, wide, tall, mkFade(g, y, h, [0, mkScale(MK_HEAT, heat)], [.3, mkScale(MK_HEAT, heat * .62)], [1, mkScale(MK_HEAT, .06)]));
      g.save(); g.globalCompositeOperation = "lighter";
      mkBlock(g, x - 3, y - 9, wide + 6, 9, mkFade(g, y - 9, y, [0, mkScale(MK_HEAT, heat, 0)], [1, mkScale(MK_HEAT, heat, .3)]));
      mkBlock(g, x, y, wide, 2, mkScale(MK_HEAT, heat + .3, .9));
      g.restore();
      for (let crack = 0; crack < 3; crack += 1) {
        const at = y + tall * (.35 + .2 * crack);
        if (at > h - 6) continue;
        g.beginPath(); g.moveTo(x + wide * mkChance(index * 9 + crack), at);
        g.lineTo(x + wide * mkChance(index * 5 + crack + 2), at + 6); g.lineTo(x + wide * mkChance(index * 3 + crack + 7), at + 11);
        mkStroke(g, mkScale(MK_HEAT, heat * .85, .45 + .25 * Math.sin(t * 3 + index + crack)), 1);
      }
    });
    const { x, y, wide } = all.at(-1);
    for (let spark = 0; spark < 20; spark += 1) {
      const life = (t * (.4 + .5 * mkChance(spark)) + mkChance(spark + 40)) % 1;
      mkDisc(g, x + wide * mkChance(spark + 60) + Math.sin(life * 7 + spark) * 6 - life * 12, y - life * (18 + 26 * mkChance(spark + 80)), 1.5 * (1 - life) + .3, mkScale(MK_HEAT, 1 - life * .6, 1 - life));
    }
  },
  // 24. An equalizer, which dances at the opening, then settles on the prices.
  24: ({ g, h, bars, trend, color, since, t }) => bars(10).forEach(({ x, wide, tall, now, index }) => {
    const dance = Math.exp(-since * 1.7) * .75;
    const level = tall * (1 + dance * Math.sin(t * 9 + index * 1.7)) ;
    const lines = Math.max(2, Math.round(level / 6));
    for (let line = 0; line < Math.floor(h / 6); line += 1) {
      const y = h - 4 - line * 6;
      const wave = .3 * Math.max(0, Math.sin(t * 5 - line * .5 - index * .4));
      if (line >= lines) mkBlock(g, x, y, wide, 4, mkRgba(color.line, .22));
      else mkBlock(g, x, y, wide, 4, now ? mkRgba(trend, .55 + .45 * line / lines + wave) : mkScale(MK_SLATE, .22 + .5 * line / lines + wave));
    }
    const peak = Math.max(lines, Math.round(h / 6 * Math.exp(-Math.max(0, since - .5) * 1.4)));
    mkBlock(g, x, h - 4 - Math.min(Math.floor(h / 6) - 1, peak) * 6 + 2, wide, 2, now ? color.accent : color.weak);
  }),
  // 25. Lightning runs from day to day and strikes the price of now.
  25: ({ g, h, bars, trend, t }) => {
    const all = bars(14);
    const step = Math.floor(t * 14);
    all.forEach(({ x, y, wide, tall, now }) => {
      mkBlock(g, x, y, wide, tall, mkFade(g, y, h, [0, now ? trend : "#35506e"], [1, now ? mkRgba(trend, .25) : "#141b24"]));
      mkBlock(g, x, y, wide, 1.5, now ? "#ffffff" : "#a9d4ff");
    });
    const tops = all.map(({ x, y, wide }) => [x + wide / 2, y - 1]);
    g.globalCompositeOperation = "lighter";
    for (let strand = 0; strand < 3; strand += 1) {
      const line = [tops[0]];
      tops.slice(1).forEach(([x1, y1], index) => {
        const [x0, y0] = tops[index];
        for (let part = 1; part < 6; part += 1) {
          const wild = (mkChance(step * 3.1 + index * 17 + part * 5 + strand * 71) - .5) * (strand ? 24 : 13);
          line.push([mkMix(x0, x1, part / 6), mkMix(y0, y1, part / 6) + wild - (strand ? 4 : 2)]);
        }
        line.push([x1, y1]);
      });
      const alive = strand ? (mkChance(step + strand * 9) > .35 ? .4 : .1) : 1;
      for (const [width, color, alpha] of strand ? [[1, "#8ac8ff", 1]] : [[9, "#4a90ff", .1], [4, "#6ab4ff", .3], [1.5, "#f0f8ff", 1]]) {
        g.beginPath(); line.forEach(point => g.lineTo(...point)); mkStroke(g, mkRgba(color, alpha * alive), width);
      }
    }
    const [x, y] = tops.at(-1);
    mkDisc(g, x, y, 11 + 3 * mkChance(step), mkRgba("#8ac8ff", .16)); mkDisc(g, x, y, 5, mkRgba("#ffffff", .5));
  },
  // 26. Crystals, a glint crossing them.
  26: ({ g, w, h, bars, rising, t }) => {
    const glint = t * 150 % (w + 220) - 60;
    bars(6).forEach(({ x, y, wide, tall, now, index }) => {
      const colors = !now ? ["#10171f", "#26354a", "#5d7ea6", "#c4ddf5"] : rising ? ["#0e2a1a", "#1f7a45", "#5fcf80", "#d8ffe4"] : ["#2e100f", "#8f2f28", "#e66a5c", "#ffe0da"];
      const [ridge, low] = [x + wide * (.34 + .2 * mkChance(index)), Math.min(tall * .5, 9 + 6 * mkChance(index + 4))];
      const [left, right] = [y + low, y + low * (1.3 + .5 * mkChance(index + 8))];
      mkShape(g, [[x, h], [x, left], [ridge, y], [ridge, h]], mkFade(g, y, h, [0, mkScale(colors, .92)], [.5, mkScale(colors, .52)], [1, mkScale(colors, .16)]));
      mkShape(g, [[ridge, h], [ridge, y], [x + wide, right], [x + wide, h]], mkFade(g, y, h, [0, mkScale(colors, .58)], [.6, mkScale(colors, .26)], [1, mkScale(colors, .04)]));
      mkShape(g, [[ridge, y], [ridge, y + low * 2.1], [x + wide, right]], mkScale(colors, .74, .7));
      g.save();
      g.beginPath(); [[x, h], [x, left], [ridge, y], [x + wide, right], [x + wide, h]].forEach(point => g.lineTo(...point)); g.closePath(); g.clip();
      mkShape(g, [[glint, h], [glint + 14, h], [glint + 54, 0], [glint + 40, 0]], "rgba(255, 255, 255, .28)");
      g.restore();
      g.beginPath(); g.moveTo(x, left); g.lineTo(ridge, y); g.lineTo(x + wide, right); mkStroke(g, mkScale(colors, 1, .75), 1);
    });
  },
  // 27. Northern lights over each day.
  27: ({ g, h, bars, rising, t }) => {
    const lights = rising ? ["#5fcf80", "#3fd6b0", "#4aa8f0", "#8a6cf0"] : ["#e66a5c", "#e6508a", "#b050d8", "#6a5cf0"];
    bars(36).forEach(({ x, y, wide, tall, now, index }) => {
      const hue = index / 8;
      mkBlock(g, x, y, wide, tall, mkFade(g, y, h, [0, mkScale(lights, hue * .8, now ? 1 : .6)], [1, mkScale(lights, hue * .8, .06)]));
      g.save(); g.globalCompositeOperation = "lighter";
      for (let ray = 0; ray < wide; ray += 2) {
        const wave = .5 + .5 * Math.sin((x + ray) * .06 + t * .9) * Math.sin((x + ray) * .023 - t * .5);
        const thin = .5 + .5 * Math.sin((x + ray) * .7 + Math.sin(t + index) * 2);
        const high = 14 + 40 * wave;
        mkBlock(g, x + ray, y - high, 2, high, mkFade(g, y - high, y, [0, mkScale(lights, hue + .3, 0)], [1, mkScale(lights, hue * .8, (.16 + .4 * thin) * (.4 + .6 * wave))]));
      }
      g.restore();
      mkBlock(g, x, y, wide, 1.5, now ? "#ffffff" : mkScale(lights, hue * .8));
    });
  },

  // 28. A belt of flasks, each filled up to its price.
  28: ({ g, h, bars, trend, color, t }) => bars(20).forEach(({ x, wide, tall, now, index }) => {
    const round = Math.min(wide / 2, 9);
    const level = h - 3 - (tall - 6);
    g.beginPath(); g.roundRect(x, 9, wide, h - 9, [4, 4, round, round]); g.fillStyle = "#0a0c0f"; g.fill();
    g.save(); g.clip();
    const liquid = now ? trend : "#4a6484";
    g.beginPath(); g.moveTo(x, h);
    for (let at = 0; at <= wide; at += 2) g.lineTo(x + at, level + 1.6 * Math.sin(at * .24 + t * 3 + index));
    g.lineTo(x + wide, h); g.closePath();
    g.fillStyle = mkFade(g, level, h, [0, mkRgba(liquid, .95)], [1, mkRgba(liquid, .3)]); g.fill();
    for (let bubble = 0; bubble < 3; bubble += 1) {
      const life = (t * (.2 + .2 * mkChance(bubble + index)) + mkChance(bubble * 7 + index)) % 1;
      mkDisc(g, x + wide * (.25 + .5 * mkChance(bubble + index * 3)), mkMix(h, level, life), 1.2, `rgba(255, 255, 255, ${.35 * (1 - life)})`);
    }
    mkBlock(g, x + 4, 14, 2, h - 26, "rgba(255, 255, 255, .13)");
    g.restore();
    g.beginPath(); g.roundRect(x + .5, 9.5, wide - 1, h - 10, [4, 4, round, round]); mkStroke(g, color.line, 1.5);
    mkBlock(g, x + wide * .22, 2, wide * .56, 6, now ? color.weak : color.faint);
  }),
  // 29. A town at night; the tower of now is lit.
  29: ({ g, w, h, bars, trend, t }) => {
    for (let star = 0; star < 26; star += 1) mkDisc(g, w * mkChance(star), h * .6 * mkChance(star + 60), .8, `rgba(255, 255, 255, ${.15 + .3 * Math.abs(Math.sin(t + star))})`);
    mkDisc(g, w * .16, 14, 9, "#dfe6ee"); mkDisc(g, w * .16 + 4, 11.5, 8, "#0f1216");
    bars(16).forEach(({ x, y, wide, tall, now, index }) => {
      mkBlock(g, x, y, wide, tall, now ? mkFade(g, y, h, [0, mkRgba(trend, .55)], [1, mkRgba(trend, .16)]) : mkFade(g, y, h, [0, "#263140"], [1, "#161d26"]));
      mkBlock(g, x + wide * .72, y, wide * .28, tall, "rgba(0, 0, 0, .22)");
      const columns = Math.max(2, Math.floor((wide - 4) / 6));
      const left = x + (wide - columns * 6 + 3) / 2;
      for (let line = 0; y + 6 + line * 7 < h - 4; line += 1) {
        for (let column = 0; column < columns; column += 1) {
          const seed = index * 131 + line * 17 + column * 7;
          const lit = mkChance(seed + Math.floor(t * .5 + mkChance(seed) * 9)) > (now ? .25 : .62);
          mkBlock(g, left + column * 6, y + 6 + line * 7, 3, 4, lit ? (now ? "#eafff0" : "#f3d48a") : "rgba(0, 0, 0, .3)");
        }
      }
      if (now && tall > 8) { mkBlock(g, x + wide / 2 - .5, y - 11, 1, 11, "#8692a3"); mkDisc(g, x + wide / 2, y - 12, 1.8 + .8 * Math.sin(t * 5), trend); }
    });
  },
  // 30. Jelly: it wobbles at the opening, and under the pointer.
  30: ({ g, h, bars, trend, t, kicks }) => bars(12).forEach(({ x, wide, tall, now, index }) => {
    if (tall < 10) return;
    const push = [[index, 1], [index - 1, .45], [index + 1, .45]].reduce((sum, [from, part]) => {
      const late = kicks[from] === undefined ? 9 : t - kicks[from];
      return sum + (late < 0 ? 0 : part * Math.sin(late * 17) * Math.exp(-late * 3.6));
    }, 0);
    const [high, fat] = [tall * (1 + .2 * push), wide * (1 - .16 * push)];
    const [left, top] = [x + (wide - fat) / 2, h - high];
    const jelly = now ? trend : "#5b7696";
    g.beginPath(); g.moveTo(x, h);
    g.bezierCurveTo(x, h - high * .3, left, h - high * .5, left, top + 9); g.quadraticCurveTo(left, top, left + 9, top);
    g.lineTo(left + fat - 9, top); g.quadraticCurveTo(left + fat, top, left + fat, top + 9);
    g.bezierCurveTo(left + fat, h - high * .5, x + wide, h - high * .3, x + wide, h); g.closePath();
    g.fillStyle = mkFade(g, top, h, [0, mkRgba(jelly, .92)], [1, mkRgba(jelly, .38)]); g.fill();
    g.beginPath(); g.moveTo(left + 6, top + 5); g.lineTo(left + fat * .45, top + 5); mkStroke(g, "rgba(255, 255, 255, .45)", 2.5);
  }),
};

const mkGraph = (currency, look, lang) => `<canvas class="mk-graph" data-mk-graph="${look}" data-mk-of="${currency.of}" data-mk-lang="${lang}"></canvas>`;
// A price in the orb of the currency, turned around as its row; as in the application, Exalted Orbs have no decimals from 10.
const mkInOrb = (currency, day) => {
  const price = currency.turned ? 1 / day : day;
  return mkAmount(currency.orb === "ex" && price >= 10 ? Math.round(price) : price);
};
// The date of the day `index`: true whenever it is read, where "7 days ago" and "now" were wrong for an item copied before
// (owner, 2026-12-29). The samples end on 28 December.
const mkDate = (currency, index, lang) => {
  const date = new Date(Date.UTC(2026, 11, 28 - currency.back - (currency.days.length - 1 - index)));
  return MK_TEXT[lang].date(date.getUTCDate(), MK_TEXT[lang].months[date.getUTCMonth()]);
};
// The date and the price of a day, "Dec 22: 509 div"; the last day has its date alone, its price being on the row.
const mkDayPrice = (currency, index, lang) =>
  `${mkDate(currency, index, lang)}${MK_TEXT[lang].colon}${mkInOrb(currency, currency.days[index])}${currency.turned ? " = 1" : ""} ${currency.orb}`;

// Room around the graph for what passes its edges, and the seconds a graph moves once opened: then it stays still, but
// under the pointer, so that the application doesn't draw again and again over the game.
const MK_BLEED = 10;
const MK_OPENING = 3;
const mkEase = value => 1 - (1 - mkClamp(value)) ** 3;
const mkPaint = (canvas, seconds, still, color) => {
  const { clientWidth, clientHeight } = canvas;
  const [w, h] = [clientWidth - 2 * MK_BLEED, clientHeight - 2 * MK_BLEED];
  if (w <= 0) return;
  if (canvas.mkSince === undefined) Object.assign(canvas, { mkSince: seconds, mkClock: 0, mkSeen: seconds, mkKicks: Array.from({ length: 8 }, (_, index) => .2 + index * .06) });
  const since = still ? 60 : seconds - canvas.mkSince;
  const moves = !still && (since < MK_OPENING || seconds - (canvas.mkOver ?? -9) < 1.2);
  if (moves) canvas.mkClock += Math.min(.1, seconds - canvas.mkSeen);
  canvas.mkSeen = seconds;
  const hover = canvas.mkHover ?? null;
  const gap = chosen.barGap;
  const key = [w, h, window.devicePixelRatio, gap, theme, hover].join();
  if (key === canvas.mkKey && !moves) return;
  const size = [clientWidth, clientHeight].map(side => Math.round(side * window.devicePixelRatio));
  if (canvas.width !== size[0] || canvas.height !== size[1]) [canvas.width, canvas.height] = size;
  canvas.mkKey = key;
  const g = canvas.getContext("2d");
  g.setTransform(window.devicePixelRatio, 0, 0, window.devicePixelRatio, 0, 0);
  g.clearRect(0, 0, clientWidth, clientHeight);
  g.translate(MK_BLEED, MK_BLEED);
  g.save();
  // A price that moves by less than a tenth in the week stays nearly flat: stretched from its lowest to its highest,
  // 1 % would look as wild as 30 %.
  const { days } = mkFind(canvas.dataset.mkOf);
  const [low, high] = [Math.min(...days), Math.max(...days)];
  const span = Math.max(high - low, .1 * (high + low) / 2);
  const wide = (w - gap * (days.length - 1)) / days.length;
  const bars = top => days.map((price, index) => {
    const share = .5 + (price - (low + high) / 2) / span;
    const full = mkMix(16, h - top, share);
    const tall = full * mkEase((since - index * .035) / .32);
    return { index, share, full, tall, wide, x: index * (wide + gap), y: h - tall, now: index === days.length - 1 };
  });
  const rising = days.at(-1) >= days[0];
  MK_BARS[canvas.dataset.mkGraph]({ g, w, h, t: still ? 4 : canvas.mkClock, since, days, bars, rising, color, trend: rising ? color.rise : color.fall, kicks: canvas.mkKicks });
  g.restore();
  if (hover !== null) mkBlock(g, hover * (wide + gap), 0, wide, h, mkRgba(color.accent, .09));
};

const mkStill = matchMedia("(prefers-reduced-motion: reduce)");
const mkFrame = time => {
  const style = getComputedStyle(document.documentElement);
  const color = Object.fromEntries(Object.entries({ rise: "--rise", fall: "--fall", text: "--text", weak: "--weak", faint: "--faint", accent: "--accent", line: "--control-line" })
    .map(([name, variable]) => [name, style.getPropertyValue(variable).trim()]));
  document.querySelectorAll(".mk-graph").forEach(canvas => {
    const { top, bottom } = canvas.getBoundingClientRect();
    if (bottom > 0 && top < innerHeight) mkPaint(canvas, time / 1000, mkStill.matches, color);
  });
  requestAnimationFrame(mkFrame);
};
requestAnimationFrame(mkFrame);

// The day under the pointer: its price takes the place of that of the first day, without a tooltip; that of the last one
// is on the row already.
const mkPoint = (canvas, index) => {
  if ((canvas.mkHover ?? null) === index) return;
  canvas.mkHover = index;
  if (index !== null && canvas.mkKicks) canvas.mkKicks[index] = canvas.mkClock;
  const currency = mkFind(canvas.dataset.mkOf);
  const day = index === currency.days.length - 1 ? 0 : index ?? 0;
  canvas.closest(".mk-graph-box").querySelector("[data-mk-past]").textContent = mkDayPrice(currency, day, canvas.dataset.mkLang);
};
document.addEventListener("pointermove", event => {
  const canvas = event.target.closest?.(".mk-graph");
  document.querySelectorAll(".mk-graph").forEach(other => other !== canvas && mkPoint(other, null));
  if (!canvas) return;
  canvas.mkOver = performance.now() / 1000;
  const count = mkFind(canvas.dataset.mkOf).days.length;
  const share = (event.offsetX - MK_BLEED) / (canvas.clientWidth - 2 * MK_BLEED);
  mkPoint(canvas, Math.max(0, Math.min(count - 1, Math.floor(share * count))));
});
document.addEventListener("click", event => {
  const canvas = event.target.closest?.(".mk-graph");
  if (canvas) canvas.mkSince = undefined;
});
