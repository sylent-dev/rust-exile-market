// The graph of a currency unfolded (26b2): the prices of its last 7 days, then that of now, drawn on a canvas with what
// egui can draw too: strokes, polygons, colors that fade from one point to the next, circles, images. One painter per
// look, 0 being the one the owner liked first, 1 to 12 the twelve they asked for (sections/market-graphs.js).

// The units exchanged each day, from the oldest: real ones (poe2scout, 2026-12-28), the last day being under way. The
// other currencies have made up ones, from their last hour.
const MK_VOLUMES = {
  "Hinekora's Lock": [2241, 2530, 2958, 3068, 3686, 4388, 1147],
  "Mirror of Kalandra": [713, 691, 798, 978, 1218, 1213, 343],
  "Greater Exalted Orb": [1663097, 1720242, 1788533, 2059170, 2232272, 2467995, 698069],
  "Greater Chaos Orb": [1343636, 1363279, 1497002, 1534071, 1796579, 1904008, 530474],
};
const mkVolumes = currency => MK_VOLUMES[currency.en] || currency.days.slice(0, -1).map((_, index, all) => index === all.length - 1 ? .3 : .6 + .4 * Math.abs(Math.sin(index * 1.7 + currency.en.length)));

const mkMix = (from, to, share) => from + (to - from) * share;
const mkHex = hex => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16));
const mkRgba = (hex, alpha = 1) => `rgba(${mkHex(hex).join(", ")}, ${Math.max(0, Math.min(1, alpha))})`;
// The color at `share` of a scale of colors evenly set.
const mkScale = (colors, share, alpha = 1) => {
  const at = Math.max(0, Math.min(.9999, share)) * (colors.length - 1);
  const [from, to] = [mkHex(colors[Math.floor(at)]), mkHex(colors[Math.floor(at) + 1])];
  return `rgba(${from.map((value, index) => Math.round(mkMix(value, to[index], at % 1))).join(", ")}, ${Math.max(0, Math.min(1, alpha))})`;
};

// The curve through `points`, in cubic Bézier curves. `smooth`, from 0 to 1: 0, straight lines; .5, smooth without ever
// going past the price of a day (monotone, Fritsch and Carlson); 1, rounder, a little past them (Catmull and Rom).
const mkBezier = (points, smooth) => {
  const slopes = points.slice(1).map(([x, y], index) => (y - points[index][1]) / (x - points[index][0]));
  const tangent = (index, chord) => {
    const [before, after] = [slopes[index - 1] ?? slopes[index], slopes[index] ?? slopes[index - 1]];
    const monotone = before * after <= 0 ? 0 : 2 * before * after / (before + after);
    return mkMix(mkMix(chord, monotone, Math.min(1, smooth * 2)), (before + after) / 2, Math.max(0, smooth * 2 - 1));
  };
  const parts = slopes.map((chord, index) => {
    const [[x0, y0], [x1, y1]] = [points[index], points[index + 1]];
    const third = (x1 - x0) / 3;
    return [x0, y0, y0 + third * tangent(index, chord), y1 - third * tangent(index + 1, chord), x1, y1];
  });
  return {
    points,
    trace: (g, start = true) => {
      if (start) g.moveTo(...points[0]);
      for (const [x0, , c0, c1, x1, y1] of parts) g.bezierCurveTo(x0 + (x1 - x0) / 3, c0, x1 - (x1 - x0) / 3, c1, x1, y1);
    },
    // The height of the curve at `x`: its handles are at the thirds, so that x advances evenly.
    y: x => {
      const [x0, y0, c0, c1, x1, y1] = parts.find(part => x <= part[4]) || parts.at(-1);
      const t = Math.max(0, Math.min(1, (x - x0) / (x1 - x0)));
      return (1 - t) ** 3 * y0 + 3 * (1 - t) ** 2 * t * c0 + 3 * (1 - t) * t ** 2 * c1 + t ** 3 * y1;
    },
  };
};

const mkStroke = (g, color, width) => { Object.assign(g, { strokeStyle: color, lineWidth: width, lineJoin: "round", lineCap: "round" }); g.stroke(); };
const mkDisc = (g, x, y, radius, color) => { g.beginPath(); g.arc(x, y, radius, 0, 7); g.fillStyle = color; g.fill(); };
const mkFade = (g, top, bottom, color, from, to = 0) => {
  const fade = g.createLinearGradient(0, top, 0, bottom);
  fade.addColorStop(0, mkRgba(color, from));
  fade.addColorStop(1, mkRgba(color, to));
  return fade;
};
const mkNow = (g, [x, y], color) => { mkDisc(g, x, y, 7, mkRgba(color, .22)); mkDisc(g, x, y, 3.5, color); };
const mkArea = (g, curve, w, bottom) => { g.beginPath(); curve.trace(g); g.lineTo(w, bottom); g.lineTo(0, bottom); g.closePath(); };
// A number between 0 and 1, always the same for `seed`.
const mkChance = seed => { const value = Math.sin(seed * 127.1 + 11.7) * 43758.5453; return value - Math.floor(value); };

const MK_HEAT = ["#4a1512", "#8f2a18", "#d9541e", "#f59a35", "#ffd27a", "#fff4d6"];
const MK_IMAGES = {};
const mkImage = id => {
  if (!MK_IMAGES[id]) {
    const image = new Image();
    image.src = `../../assets/${ORB[id] ? `currencies/${ORB[id]}` : ["divine", "chaos", "exalted"].includes(id) ? `currencies/${id}-orb` : `exchange/${id}`}.png`;
    MK_IMAGES[id] = image;
  }
  return MK_IMAGES[id];
};

// Each painter draws in `w` by `h`: `curve(top, bottom)`, the curve between two heights; `trend`, the green or the red of
// the change; `t`, the seconds, for those that move (`moves`). `mark`, what shows the day under the pointer.
const MK_GRAPHS = [
  { mark: "dot", paint: ({ g, w, h, curve, trend }) => {
    const line = curve(8, h - 20);
    mkArea(g, line, w, h);
    g.fillStyle = mkFade(g, 0, h, trend, .26);
    g.fill();
    g.beginPath(); line.trace(g); mkStroke(g, trend, 2);
    mkNow(g, line.points.at(-1), trend);
  } },

  // 1. A thin line, and the price of 7 days ago as a dotted line.
  { mark: "dot", paint: ({ g, w, h, curve, trend, color }) => {
    const line = curve(8, h - 8);
    g.beginPath(); g.setLineDash([1, 5]); g.moveTo(0, line.points[0][1]); g.lineTo(w, line.points[0][1]); mkStroke(g, color.faint, 1.5); g.setLineDash([]);
    g.beginPath(); line.trace(g); mkStroke(g, trend, 2);
    mkDisc(g, ...line.points[0], 2.5, color.weak);
    mkNow(g, line.points.at(-1), trend);
  } },
  // 2. A flat bar per day, that of now in the color of the change.
  { mark: "none", bars: true, paint: ({ g, w, h, curve, trend, color, hover }) => {
    const { points } = curve(4, h - 16);
    const wide = (w - 5 * (points.length - 1)) / points.length;
    points.forEach(([, y], index) => {
      g.fillStyle = index === points.length - 1 ? trend : index === hover ? color.weak : color.line;
      g.fillRect(index * (wide + 5), y, wide, h - y);
    });
  } },
  // 3. A step per day.
  { mark: "none", bars: true, paint: ({ g, w, h, curve, trend, hover }) => {
    const { points } = curve(6, h - 14);
    const wide = w / points.length;
    const steps = () => points.forEach(([, y], index) => { g.lineTo(index * wide, y); g.lineTo((index + 1) * wide, y); });
    g.beginPath(); steps(); g.lineTo(w, h); g.lineTo(0, h); g.closePath();
    g.fillStyle = mkRgba(trend, .1); g.fill();
    if (hover !== null) { g.fillStyle = mkRgba(trend, .16); g.fillRect(hover * wide, points[hover][1], wide, h - points[hover][1]); }
    g.fillStyle = mkRgba(trend, .22); g.fillRect(w - wide, points.at(-1)[1], wide, h - points.at(-1)[1]);
    g.beginPath(); steps(); mkStroke(g, trend, 2);
  } },

  // 4. Green over the price of 7 days ago, red under it.
  { mark: "dot", paint: ({ g, w, h, curve, trend, color }) => {
    const line = curve(8, h - 8);
    const start = line.points[0][1];
    for (const [side, from, to] of [[color.rise, -10, start], [color.fall, start, h + 10]]) {
      g.save();
      g.beginPath(); g.rect(-10, from, w + 20, to - from); g.clip();
      g.beginPath(); line.trace(g); g.lineTo(w, start); g.closePath();
      g.fillStyle = side === color.rise ? mkFade(g, 0, start, side, .42, .06) : mkFade(g, start, h, side, .06, .42);
      g.fill();
      g.beginPath(); line.trace(g); mkStroke(g, side, 2);
      g.restore();
    }
    g.beginPath(); g.moveTo(0, start); g.lineTo(w, start); mkStroke(g, color.faint, 1);
    mkNow(g, line.points.at(-1), trend);
  } },
  // 5. What each day gained or lost, a block from the price of the day before to its own.
  { mark: "none", steps: true, paint: ({ g, w, h, curve, color, hover }) => {
    const { points } = curve(6, h - 6);
    const wide = (w - 5 * (points.length - 2)) / (points.length - 1);
    points.slice(1).forEach(([, y], index) => {
      const before = points[index][1];
      const x = index * (wide + 5);
      const side = y <= before ? color.rise : color.fall;
      g.fillStyle = mkRgba(side, index === points.length - 2 || hover === index + 1 ? 1 : .62);
      g.fillRect(x, Math.min(y, before), wide, Math.max(2, Math.abs(y - before)));
      if (index < points.length - 2) { g.fillStyle = color.faint; g.fillRect(x + wide, y - .5, 5, 1); }
    });
  } },
  // 6. The price over the units exchanged each day; the day under way, not over, is hollow.
  { mark: "dot", paint: ({ g, w, h, curve, trend, color, volumes }) => {
    const line = curve(6, h - 40);
    const most = Math.max(...volumes);
    const wide = w / (volumes.length) - 4;
    volumes.forEach((volume, index) => {
      const tall = Math.max(2, 30 * volume / most);
      const x = index * (wide + 4) + 2;
      if (index === volumes.length - 1) { g.strokeStyle = color.faint; g.lineWidth = 1; g.strokeRect(x + .5, h - tall + .5, wide - 1, tall - 1); }
      else { g.fillStyle = color.line; g.fillRect(x, h - tall, wide, tall); }
    });
    g.beginPath(); line.trace(g); mkStroke(g, trend, 2);
    mkNow(g, line.points.at(-1), trend);
  } },

  // 7. Hot metal: the higher the price, the hotter the line; sparks leave the price of now.
  { mark: "dot", moves: true, paint: ({ g, w, h, curve, t }) => {
    const [top, bottom] = [14, h - 16];
    const line = curve(top, bottom);
    const heat = y => .12 + .88 * (bottom - y) / (bottom - top);
    for (let x = 0; x < w; x += 2) {
      const y = line.y(x + 1);
      const flicker = .8 + .2 * Math.sin(x * .13 + t * 5) * Math.sin(x * .05 - t * 3.1);
      const shade = g.createLinearGradient(0, y, 0, h);
      shade.addColorStop(0, mkScale(MK_HEAT, heat(y) * .8, .38 * flicker));
      shade.addColorStop(1, mkScale(MK_HEAT, 0, 0));
      g.fillStyle = shade;
      g.fillRect(x, y, 2, h - y);
    }
    g.globalCompositeOperation = "lighter";
    for (const [width, alpha] of [[11, .07], [6, .16], [2.4, 1]]) {
      for (let x = 0; x < w; x += 2) {
        g.beginPath(); g.moveTo(x, line.y(x)); g.lineTo(Math.min(w, x + 2), line.y(Math.min(w, x + 2)));
        mkStroke(g, mkScale(MK_HEAT, heat(line.y(x)), alpha), width);
      }
    }
    const [endX, endY] = line.points.at(-1);
    for (let spark = 0; spark < 22; spark += 1) {
      const life = (t * (.35 + .4 * mkChance(spark)) + mkChance(spark + 40)) % 1;
      const from = spark < 13 ? endX : w * mkChance(spark + 7);
      const y = (spark < 13 ? endY : line.y(from)) - life * (22 + 34 * mkChance(spark + 80));
      const x = from + Math.sin(life * 6 + spark) * 7 - life * 16 * mkChance(spark + 21);
      mkDisc(g, x, y, 1.5 * (1 - life) + .3, mkScale(MK_HEAT, 1 - life * .7, (1 - life) * .95));
    }
    mkDisc(g, endX, endY, 8 + Math.sin(t * 4), mkScale(MK_HEAT, heat(endY), .22));
    mkDisc(g, endX, endY, 3.6, mkScale(MK_HEAT, Math.min(1, heat(endY) + .25)));
  } },
  // 8. Northern lights hung on the curve.
  { mark: "dot", moves: true, paint: ({ g, w, h, curve, rising, trend, t }) => {
    const line = curve(40, h - 8);
    const lights = rising ? ["#5fcf80", "#3fd6b0", "#4aa8f0", "#8a6cf0"] : ["#e66a5c", "#e6508a", "#b050d8", "#6a5cf0"];
    g.globalCompositeOperation = "lighter";
    for (const [layer, speed] of [[0, .5], [1, -.33]]) {
      for (let x = 0; x < w; x += 2) {
        const wave = .5 + .5 * Math.sin(x * .045 + t * speed + layer * 2) * Math.sin(x * .017 - t * speed * .7 + layer);
        const ray = .55 + .45 * Math.sin(x * .55 + Math.sin(x * .09 + t) * 3 + layer * 5);
        const y = line.y(x + 1);
        const tall = 18 + 46 * wave;
        const light = g.createLinearGradient(0, y, 0, y - tall);
        const hue = (x / w + .25 * Math.sin(t * .3 + layer)) * .8;
        light.addColorStop(0, mkScale(lights, hue, .36 * wave * ray + .05));
        light.addColorStop(.4, mkScale(lights, hue + .2, .2 * wave * ray));
        light.addColorStop(1, mkScale(lights, hue + .4, 0));
        g.fillStyle = light;
        g.fillRect(x, y - tall, 2, tall);
      }
    }
    g.globalCompositeOperation = "source-over";
    g.beginPath(); line.trace(g); mkStroke(g, mkRgba(trend, .25), 6);
    g.beginPath(); line.trace(g); mkStroke(g, "#eafff4", 1.8);
    mkNow(g, line.points.at(-1), "#f2f5f9");
  } },
  // 9. A board of small lights, crossed by a wave.
  { mark: "none", moves: true, paint: ({ g, w, h, curve, trend, color, t }) => {
    const line = curve(8, h - 14);
    const pitch = 6;
    const columns = Math.floor(w / pitch);
    const left = (w - (columns - 1) * pitch) / 2;
    const sweep = t * 80 % (w + 160) - 40;
    for (let column = 0; column < columns; column += 1) {
      const x = left + column * pitch;
      const level = line.y(x);
      for (let y = h - 3; y > 0; y -= pitch) {
        const deep = y - level;
        if (deep < -pitch / 2) { mkDisc(g, x, y, 1.1, mkRgba(color.line, .55)); continue; }
        const wave = Math.exp(-(((x - sweep) / 16) ** 2));
        const edge = deep < pitch / 2;
        const last = column === columns - 1 ? .35 + .25 * Math.sin(t * 4) : 0;
        mkDisc(g, x, y, edge ? 2.3 : 1.5 + .7 * wave, edge ? (column === columns - 1 ? color.accent : trend) : mkRgba(trend, Math.max(.12, .62 - deep / 90) + .5 * wave + last));
      }
    }
  } },

  // 10. The flask of the game: full at the highest price of the week, empty at the lowest.
  { mark: "none", moves: true, still: true, paint: ({ g, h, days, trend, color, t, written, text }) => {
    const [low, high, now] = [Math.min(...days), Math.max(...days), days.at(-1)];
    const share = high > low ? (now - low) / (high - low) : .5;
    const radius = h / 2 - 2;
    const [x, y] = [radius + 2, h / 2];
    const level = y + radius - 2 * radius * (.06 + .86 * share);
    mkDisc(g, x, y, radius, "#0a0c0f");
    g.save();
    g.beginPath(); g.arc(x, y, radius - 2, 0, 7); g.clip();
    for (const [swell, speed, alpha] of [[3.2, -1.3, .4], [2.4, 1.9, 1]]) {
      g.beginPath(); g.moveTo(x - radius, h);
      for (let at = -radius; at <= radius; at += 2) g.lineTo(x + at, level + swell * Math.sin(at * .1 + t * speed));
      g.lineTo(x + radius, h); g.closePath();
      g.fillStyle = mkFade(g, level, y + radius, trend, .95 * alpha, .28 * alpha); g.fill();
    }
    for (let bubble = 0; bubble < 7; bubble += 1) {
      const life = (t * (.12 + .16 * mkChance(bubble)) + mkChance(bubble + 9)) % 1;
      const at = y + radius - life * (y + radius - level);
      mkDisc(g, x + (mkChance(bubble + 30) - .5) * radius * 1.2 + 2 * Math.sin(t * 2 + bubble), at, 1 + 1.4 * mkChance(bubble + 3), `rgba(255, 255, 255, ${.28 * (1 - life)})`);
    }
    g.restore();
    g.beginPath(); g.arc(x, y, radius - 1, 0, 7); mkStroke(g, color.line, 2.5);
    g.beginPath(); g.arc(x, y, radius - 8, 3.5, 4.4); mkStroke(g, "rgba(255, 255, 255, .22)", 3);
    const beside = 2 * radius + 18;
    for (const [price, label, at] of [[high, text.highest, 12], [low, text.lowest, h - 14]]) {
      g.fillStyle = color.text; g.font = '600 13px "JetBrains Mono"'; g.textBaseline = "middle"; g.fillText(written(price), beside, at);
      g.fillStyle = color.faint; g.font = '400 11.5px Manrope'; g.fillText(label, beside, at + (price === high ? 15 : -15));
    }
  } },
  // 11. The passive tree: a node per day, the keystone being the price of now.
  { mark: "none", moves: true, paint: ({ g, w, h, curve, trend, color, t, hover }) => {
    const { points } = curve(16, h - 18);
    const gold = "#e6cf96";
    points.forEach(([x, y], index) => {
      for (let branch = 0; branch < 2; branch += 1) {
        const seed = index * 7 + branch * 3;
        const turn = (branch ? 1 : -1) * (.7 + mkChance(seed) * 1.5);
        const far = 15 + 12 * mkChance(seed + 5);
        const [nextX, nextY] = [x + Math.cos(turn) * far, y + Math.sin(turn) * far];
        if (nextX > w - 6 || nextY < 2 || nextY > h - 2) continue;
        g.beginPath(); g.moveTo(x, y); g.lineTo(nextX, nextY); mkStroke(g, color.line, 1.4);
        mkDisc(g, nextX, nextY, 3.2, color.line); mkDisc(g, nextX, nextY, 1.8, "#0f1216");
      }
    });
    const bend = index => (index % 2 ? 1 : -1) * 7;
    const link = index => { const [[x0, y0], [x1, y1]] = [points[index], points[index + 1]]; return [x0, y0, (x0 + x1) / 2, (y0 + y1) / 2 + bend(index), x1, y1]; };
    for (const [width, alpha] of [[6, .14], [2, .85]]) {
      for (let index = 0; index < points.length - 1; index += 1) {
        const [x0, y0, cx, cy, x1, y1] = link(index);
        g.beginPath(); g.moveTo(x0, y0); g.quadraticCurveTo(cx, cy, x1, y1); mkStroke(g, mkRgba(gold, alpha), width);
      }
    }
    const run = t * 1.6 % (points.length + 1);
    if (run < points.length - 1) {
      const [x0, y0, cx, cy, x1, y1] = link(Math.floor(run));
      const at = run % 1;
      const place = (from, by, to) => (1 - at) ** 2 * from + 2 * (1 - at) * at * by + at ** 2 * to;
      mkDisc(g, place(x0, cx, x1), place(y0, cy, y1), 6, mkRgba("#ffffff", .2));
      mkDisc(g, place(x0, cx, x1), place(y0, cy, y1), 2.6, "#ffffff");
    }
    points.slice(0, -1).forEach(([x, y], index) => {
      const lit = Math.max(0, 1 - Math.abs(run - index) * 1.6);
      mkDisc(g, x, y, 5.5 + 1.5 * lit + (hover === index ? 1.5 : 0), gold); mkDisc(g, x, y, 3.6, "#0f1216"); mkDisc(g, x, y, 1.9 + lit, mkRgba(gold, .55 + .45 * lit));
    });
    const [x, y] = points.at(-1);
    const beat = Math.max(0, 1 - Math.abs(run - points.length + 1));
    mkDisc(g, x, y, 13 + 3 * beat, mkRgba(trend, .16 + .2 * beat)); mkDisc(g, x, y, 9.5, gold); mkDisc(g, x, y, 7.4, "#0f1216"); mkDisc(g, x, y, 5, trend);
  } },
  // 12. A pile of the currency itself per day; it falls in place when it opens, and again at a click.
  { mark: "none", moves: true, bars: true, paint: ({ g, w, h, curve, currency, since, hover }) => {
    const [top, bottom] = [6, h - 20];
    const { points } = curve(top, bottom);
    const image = mkImage(currency.id);
    if (!image.complete || !image.naturalWidth) return;
    const size = Math.min(22, w / points.length - 3);
    const wide = w / points.length;
    points.forEach(([, y], index) => {
      const count = 1 + Math.round(8 * (bottom - y) / (bottom - top));
      for (let orb = 0; orb < count; orb += 1) {
        const time = Math.max(0, since - index * .07 - orb * .06);
        if (!time) continue;
        const rest = h - size - orb * 8.4;
        const fall = Math.min(1, time / .38);
        const bounce = fall < 1 ? 0 : Math.abs(Math.sin((time - .38) * 14)) * 5 * Math.exp(-(time - .38) * 7);
        g.globalAlpha = index === points.length - 1 || index === hover ? 1 : .5;
        g.drawImage(image, index * wide + (wide - size) / 2 + (mkChance(index * 11 + orb) - .5) * 3, mkMix(-size - 20, rest, fall * fall) - bounce, size, size);
      }
    });
    g.globalAlpha = 1;
  } },
];

const mkGraph = (currency, look, lang) => `<canvas class="mk-graph" data-mk-graph="${look}" data-mk-of="${currency.en}" data-mk-lang="${lang}"></canvas>`;
// The price of the day `index` in its orb, as "7 days ago: 509 div".
const mkPast = (currency, index, lang) => {
  const written = mkAmount(currency.turned ? 1 / currency.days[index] : currency.days[index]);
  return MK_TEXT[lang].ago(currency.days.length - 1 - index, `${written}${currency.turned ? " = 1" : ""} ${currency.orb}`);
};

// Room around the graph for the dots and the lights that pass its edges.
const MK_BLEED = 10;
const mkPaint = (canvas, seconds, color) => {
  const look = MK_GRAPHS[canvas.dataset.mkGraph];
  const currency = mkFind(canvas.dataset.mkOf);
  const lang = canvas.dataset.mkLang;
  const [w, h] = [canvas.clientWidth - 2 * MK_BLEED, canvas.clientHeight - 2 * MK_BLEED];
  const ratio = window.devicePixelRatio;
  const hover = canvas.mkHover ?? null;
  const image = look === MK_GRAPHS[12] && mkImage(currency.id).complete;
  const key = [w, ratio, chosen.smooth, theme, hover, image].join();
  canvas.mkSince ??= seconds;
  if (w <= 0 || key === canvas.mkKey && !look.moves) return;
  if (canvas.mkSize !== w * ratio) Object.assign(canvas, { width: canvas.clientWidth * ratio, height: canvas.clientHeight * ratio, mkSize: w * ratio });
  canvas.mkKey = key;
  const g = canvas.getContext("2d");
  g.setTransform(ratio, 0, 0, ratio, 0, 0);
  g.clearRect(0, 0, canvas.clientWidth, canvas.clientHeight);
  g.translate(MK_BLEED, MK_BLEED);
  g.save();
  // A price that moves by less than a tenth in the week stays nearly flat: stretched from its lowest to its highest,
  // 1 % would look as wild as 30 %.
  const { days } = currency;
  const [low, high] = [Math.min(...days), Math.max(...days)];
  const span = Math.max(high - low, .1 * (high + low) / 2);
  const share = price => .5 + (price - (low + high) / 2) / span;
  const curve = (top, bottom) => mkBezier(days.map((price, index) => [w * index / (days.length - 1), bottom - (bottom - top) * share(price)]), chosen.smooth / 100);
  const rising = days.at(-1) >= days[0];
  look.paint({ g, w, h, t: seconds, since: seconds - canvas.mkSince, days, currency, curve, rising, hover, color, trend: rising ? color.rise : color.fall,
    volumes: mkVolumes(currency), written: price => mkAmount(currency.turned ? 1 / price : price), text: MK_TEXT[lang] });
  g.restore();
  if (hover !== null && look.mark === "dot") {
    const x = w * hover / (days.length - 1);
    g.fillStyle = mkRgba(color.accent, .18); g.fillRect(x - .5, 0, 1, h);
  }
};

const mkStill = matchMedia("(prefers-reduced-motion: reduce)");
const mkFrame = time => {
  const style = getComputedStyle(document.documentElement);
  const color = Object.fromEntries(Object.entries({ rise: "--rise", fall: "--fall", text: "--text", weak: "--weak", faint: "--faint", accent: "--accent", line: "--control-line" })
    .map(([name, variable]) => [name, style.getPropertyValue(variable).trim()]));
  document.querySelectorAll(".mk-graph").forEach(canvas => {
    const { top, bottom } = canvas.getBoundingClientRect();
    if (bottom > 0 && top < innerHeight) mkPaint(canvas, mkStill.matches ? 4 : time / 1000, color);
  });
  requestAnimationFrame(mkFrame);
};
requestAnimationFrame(mkFrame);

// The day under the pointer: its price takes the place of that of 7 days ago, without a tooltip.
const mkPoint = (canvas, index) => {
  if (canvas.mkHover === index) return;
  canvas.mkHover = index;
  canvas.closest(".mk-graph-box").querySelector("[data-mk-past]").textContent = mkPast(mkFind(canvas.dataset.mkOf), index ?? 0, canvas.dataset.mkLang);
};
document.addEventListener("pointermove", event => {
  const canvas = event.target.closest?.(".mk-graph");
  document.querySelectorAll(".mk-graph").forEach(other => other !== canvas && other.mkHover != null && mkPoint(other, null));
  const look = canvas && MK_GRAPHS[canvas.dataset.mkGraph];
  if (!canvas || look.still) return;
  const last = mkFind(canvas.dataset.mkOf).days.length - 1;
  const share = (event.offsetX - MK_BLEED) / (canvas.clientWidth - 2 * MK_BLEED);
  const index = look.bars ? Math.floor(share * (last + 1)) : look.steps ? Math.floor(share * last) + 1 : Math.round(share * last);
  mkPoint(canvas, Math.max(0, Math.min(last, index)));
});
document.addEventListener("click", event => {
  const canvas = event.target.closest?.(".mk-graph");
  if (canvas) canvas.mkSince = undefined;
});
