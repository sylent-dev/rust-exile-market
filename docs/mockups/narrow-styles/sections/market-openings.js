// Section The opening of a category (26b2): twelve motions to choose from, from the soberest to the wildest, then three that
// tell something. Each gives, `t` milliseconds after the click, the height of the list under the title, the place of each
// row, and what is drawn over them (js/market-opening.js).
const MO_LIGHT = "242, 245, 249";
const MO_GOLD = "255, 207, 122";
const moDisc = (g, x, y, radius, color) => { g.fillStyle = color; g.beginPath(); g.arc(x, y, Math.max(0, radius), 0, 7); g.fill(); };
// A spark thrown from a point, `age` milliseconds ago, that falls and goes out.
const moSpark = (g, x, y, vx, vy, age, life, size, color, weight = 520) => {
  if (age < 0 || age > life) return;
  const s = age / 1000;
  moDisc(g, x + vx * s, y + vy * s + weight * s * s / 2, size * (1 - age / life) + .3, `rgba(${color}, ${1 - age / life})`);
};
const moRowY = (run, index) => run.top + (index + .5) * MO_ROW;
// The prices and the changes back to what they are.
const moRestore = row => row.change && moWrite(row, row.currency.value, `${row.currency.change > 0 ? "+" : row.currency.change < 0 ? "−" : ""}${Math.abs(row.currency.change)}%`, row.currency.change ? row.currency.change > 0 : undefined);

const MO_MOTIONS = {
  31: { heat: "Normal", title: "The curtain: the rows are uncovered in place", total: 180 },
  32: {
    heat: "Normal", title: "The cascade: one row after the other", total: 360,
    row: (t, i) => { const p = moOut((t - 22 * i) / 150); return { alpha: p, y: -8 * (1 - p) }; },
  },
  33: {
    heat: "Normal", title: "The meeting: the names from the left, the prices from the right", total: 320,
    row: (t, i) => { const p = moOut((t - 12 * i) / 210); return { alpha: p, left: -18 * (1 - p), right: 18 * (1 - p) }; },
  },

  34: {
    heat: "High", title: "The spring: the list stretches too far, then settles", total: 560,
    height: (t, { full }) => full * moSpring(t / 500),
    row: (t, i, { rows }) => ({ y: MO_ROW * i * (moSpring((t - 7 * i) / 480) - 1), over: rows.length - i }),
  },
  35: {
    heat: "High", title: "The deck: the rows are dealt from under the title", total: 560,
    row: (t, i, { rows }) => {
      const p = (t - 28 * (rows.length - 1 - i)) / 250;
      return { y: moMix(3 * Math.min(i, 3) - MO_ROW * i, 0, moBack(p, 1.1)), over: rows.length - i, shadow: p < 1 ? .55 : 0 };
    },
  },
  36: {
    heat: "High", title: "The scan: a line of light writes the rows, the prices count up", total: 720,
    height: (t, { full }) => full * moOut(t / 120),
    row: (t, i, { rows }) => {
      const age = t - 60 - 400 * (i + .5) / 10;
      const row = rows[i];
      const count = moOut(age / 240);
      if (row.change) {
        if (count >= 1) moRestore(row);
        else {
          const [, digits, unit] = String(row.currency.value).match(/^([\d.]+)(.*)$/);
          moWrite(row, (digits * count).toFixed((digits.split(".")[1] || "").length) + unit, `${Math.round(Math.abs(row.currency.change) * count)}%`);
        }
      }
      return { alpha: age > 0 ? 1 : 0, glow: age > 0 ? .4 * (1 - moOut(age / 300)) : 0 };
    },
    paint: (g, t, run) => {
      const p = (t - 60) / 400;
      const tall = run.rows.length * MO_ROW;
      if (p < 0 || p * MO_ROW * 10 > tall) return;
      const y = run.top + p * MO_ROW * 10;
      const trail = g.createLinearGradient(0, y - 46, 0, y);
      trail.addColorStop(0, `rgba(${MO_LIGHT}, 0)`);
      trail.addColorStop(1, `rgba(${MO_LIGHT}, .22)`);
      g.fillStyle = trail;
      g.fillRect(0, Math.max(run.top, y - 46), run.wide, y - Math.max(run.top, y - 46));
      g.fillStyle = `rgba(${MO_LIGHT}, .95)`;
      g.fillRect(0, y - 1, run.wide, 2);
    },
  },

  37: {
    heat: "Explosive", title: "The hammer: each row falls and strikes", total: 1000, spill: true,
    lands: i => 100 + 64 * i,
    height(t, { rows, full }) {
      const landed = rows.reduce((sum, row, i) => sum + MO_ROW * moOut((t - this.lands(i) + 30) / 60), 0);
      return landed + (full - rows.length * MO_ROW) * moOut((t - this.lands(rows.length)) / 120);
    },
    row(t, i) {
      const age = t - this.lands(i);
      const fall = moClamp(1 + age / 95);
      return age < 0 ? { alpha: moClamp(fall * 4), y: -70 * (1 - fall * fall), scale: moMix(1.12, 1, fall), over: 30, shadow: .7, glow: .12 }
        : { glow: .5 * (1 - moOut(age / 220)), over: 1 };
    },
    shake(t, { rows }) {
      return rows.reduce(([x, y], row, i) => {
        const age = t - this.lands(i);
        const force = age < 0 ? 0 : 5 * Math.exp(-age / 45);
        return [x + force * .5 * Math.sin(age / 9 + i * 2), y + force * Math.cos(age / 11)];
      }, [0, 0]);
    },
    paint(g, t, run) {
      g.globalCompositeOperation = "lighter";
      run.rows.forEach((row, i) => {
        const age = t - this.lands(i);
        if (age < 0 || age > 420) return;
        const y = run.top + (i + 1) * MO_ROW;
        g.fillStyle = `rgba(${MO_GOLD}, ${.9 * (1 - moOut(age / 160))})`;
        g.fillRect(0, y - 2, run.wide, 2);
        for (let n = 0; n < 22; n += 1) {
          const seed = i * 40 + n;
          const side = n % 2 ? 1 : -1;
          moSpark(g, side > 0 ? run.wide - 60 * moChance(seed) : 60 * moChance(seed), y, -side * (40 + 260 * moChance(seed + 7)), -40 - 190 * moChance(seed + 13), age, 220 + 200 * moChance(seed + 19), 2.2, n % 3 ? MO_GOLD : MO_LIGHT);
        }
      });
    },
  },
  38: {
    heat: "Explosive", title: "The loot: the currencies burst out of the title and drop into their rows", total: 980,
    lands: i => 330 + 40 * i,
    row(t, i) {
      const age = t - this.lands(i);
      const p = moOut(age / 200);
      return { alpha: age < 0 ? 0 : 1, icon: age < 0 ? 0 : 1, texts: p, left: age < 0 ? 0 : 0, right: 26 * (1 - p), glow: age < 0 ? 0 : .3 * (1 - moOut(age / 320)) };
    },
    paint(g, t, run) {
      const { x, y } = run.at;
      const flash = moOut(t / 260);
      g.globalCompositeOperation = "lighter";
      const burst = g.createRadialGradient(x, y, 0, x, y, 20 + 150 * flash);
      burst.addColorStop(0, `rgba(${MO_LIGHT}, ${.85 * (1 - flash)})`);
      burst.addColorStop(.35, `rgba(${MO_GOLD}, ${.5 * (1 - flash)})`);
      burst.addColorStop(1, `rgba(${MO_GOLD}, 0)`);
      g.fillStyle = burst;
      g.fillRect(0, 0, run.wide, run.card.clientHeight);
      for (let n = 0; n < 46; n += 1) {
        const angle = Math.PI * 2 * moChance(n);
        const speed = 80 + 420 * moChance(n + 50);
        moSpark(g, x, y, Math.cos(angle) * speed, Math.sin(angle) * speed - 60, t, 300 + 420 * moChance(n + 90), 2.4, n % 3 ? MO_GOLD : MO_LIGHT, 460);
      }
      run.rows.forEach((row, i) => {
        const at = p => {
          const high = Math.min(150, 40 + 90 * moChance(i + 5) + 20);
          return [moMix(x, 25, p) + 70 * (moChance(i + 70) - .5) * 4 * p * (1 - p), moMix(y, moRowY(run, i), p) - 4 * high * p * (1 - p)];
        };
        const p = 1 - (this.lands(i) - t) / 320;
        const age = t - this.lands(i);
        if (p > 0 && p < 1) {
          for (let k = 1; k < 9; k += 1) {
            const [tx, ty] = at(Math.max(0, p - .022 * k));
            moDisc(g, tx, ty, 4 * (1 - k / 9), `rgba(${MO_GOLD}, ${.35 * (1 - k / 9)})`);
          }
          const [ix, iy] = at(p);
          g.save();
          g.globalCompositeOperation = "source-over";
          g.translate(ix, iy);
          g.rotate((1 - p) * (i % 2 ? 7 : -7));
          const size = 22 * (1 + .7 * Math.sin(Math.PI * p));
          if (row.icon.complete && row.icon.naturalWidth) g.drawImage(row.icon, -size / 2, -size / 2, size, size * row.icon.naturalHeight / row.icon.naturalWidth);
          g.restore();
        } else if (age >= 0 && age < 340) {
          const ring = moOut(age / 340);
          g.strokeStyle = `rgba(${MO_GOLD}, ${.9 * (1 - ring)})`;
          g.lineWidth = 2.5 * (1 - ring) + .5;
          g.beginPath();
          g.arc(25, moRowY(run, i), 9 + 20 * ring, 0, 7);
          g.stroke();
          for (let n = 0; n < 8; n += 1) moSpark(g, 25, moRowY(run, i) + 8, 160 * (moChance(i * 9 + n) - .4), -60 - 110 * moChance(i * 9 + n + 4), age, 300, 1.8, MO_GOLD);
        }
      });
    },
  },
  39: {
    heat: "Explosive", title: "The shock wave: it leaves the pointer and throws the rows aside", total: 900,
    height: (t, { full }) => full * moOut(t / 120),
    // Since the wave passed at the height `y` of the card.
    since: (t, y, run) => t - Math.abs(y - run.at.y) / .8,
    row(t, i, run) {
      const age = this.since(t, run.at.y + 16 + (i + .5) * MO_ROW, run);
      if (age < 0) return { alpha: 0 };
      const force = Math.exp(-age / 95);
      return { alpha: moClamp(age / 50), x: 46 * force * Math.sin(age / 30) * (run.at.x > run.wide / 2 ? -1 : 1), glow: .6 * force };
    },
    also(t, run) {
      const top = run.card.getBoundingClientRect().top;
      run.list.querySelectorAll(".mk-category").forEach(title => {
        if (title === run.opening.title) return;
        const age = this.since(t, title.parentElement.getBoundingClientRect().top - top + 15, run);
        const force = age < 0 || age > 600 ? 0 : Math.exp(-age / 95);
        title.style.transform = force ? `translateX(${24 * force * Math.sin(age / 30)}px)` : "";
        title.style.setProperty("--mo-glow", .3 * force);
      });
    },
    shake: t => { const force = 6 * Math.exp(-t / 70); return [force * Math.sin(t / 11), force * Math.cos(t / 9)]; },
    paint(g, t, run) {
      const { x, y } = run.at;
      g.globalCompositeOperation = "lighter";
      const flash = moOut(t / 180);
      const core = g.createRadialGradient(x, y, 0, x, y, 90);
      core.addColorStop(0, `rgba(${MO_LIGHT}, ${1 - flash})`);
      core.addColorStop(1, `rgba(${MO_LIGHT}, 0)`);
      g.fillStyle = core;
      g.fillRect(0, 0, run.wide, run.card.clientHeight);
      for (const [late, wide, alpha] of [[0, 14, .3], [0, 3, .95], [70, 6, .22], [140, 3, .16]]) {
        const age = t - late;
        const fade = 1 - moClamp(age / 560);
        if (age <= 0 || !fade) continue;
        g.strokeStyle = `rgba(${MO_LIGHT}, ${alpha * fade})`;
        g.lineWidth = wide * (.4 + .6 * fade);
        g.beginPath();
        g.arc(x, y, age * .8, 0, 7);
        g.stroke();
      }
      for (let n = 0; n < 60; n += 1) {
        const angle = Math.PI * 2 * (n + moChance(n)) / 60;
        const speed = 220 + 560 * moChance(n + 30);
        const age = t - 10;
        const life = 260 + 380 * moChance(n + 60);
        if (age < 0 || age > life) continue;
        const far = speed * .3 * (1 - Math.exp(-age / 300));
        const back = Math.max(0, far - 26 * (1 - age / life));
        g.strokeStyle = `rgba(${n % 4 ? MO_LIGHT : MO_GOLD}, ${.9 * (1 - age / life)})`;
        g.lineWidth = 1.6;
        g.beginPath();
        g.moveTo(x + Math.cos(angle) * back, y + Math.sin(angle) * back);
        g.lineTo(x + Math.cos(angle) * far, y + Math.sin(angle) * far);
        g.stroke();
      }
    },
  },

  40: {
    heat: "To discover", title: "The pulse: the change of the week fills each row, then goes into its percent", total: 900,
    row: (t, i) => { const p = moOut((t - 14 * i) / 140); return { alpha: p }; },
    also: (t, { rows }) => rows.forEach((row, i) => {
      const age = t - 560 - 14 * i;
      if (row.change) row.change.style.transform = age > 0 && age < 200 ? `scale(${1 + .3 * Math.sin(Math.PI * age / 200)})` : "";
    }),
    paint: (g, t, run) => run.rows.forEach((row, i) => {
      const change = row.currency.change;
      if (!change) return;
      const grown = moOut((t - 60 - 14 * i) / 280);
      const gone = moClamp((t - 420 - 14 * i) / 220) ** 2;
      const far = run.wide * Math.min(1, Math.abs(change) / 100);
      const from = moMix(0, run.wide - 14, gone);
      const to = moMix(far * grown, run.wide - 14, gone);
      if (to <= from) return;
      const y = moRowY(run, i) - MO_ROW / 2;
      const color = change > 0 ? "95, 207, 128" : "230, 106, 92";
      g.fillStyle = `rgba(${color}, ${.2 * (1 - gone * .4)})`;
      g.fillRect(from, y, to - from, MO_ROW);
      g.fillStyle = `rgba(${color}, .9)`;
      g.fillRect(to - 2, y, 2, MO_ROW);
    }),
  },
  41: {
    heat: "To discover", title: "The week replayed: the prices run from seven days ago to now", total: 820,
    row: (t, i, { rows }) => {
      const row = rows[i];
      const { currency } = row;
      const day = Math.floor((t - 90) / 95);
      const days = currency.days;
      if (row.change && days) {
        const index = Math.max(0, day - (7 - days.length));
        if (index >= days.length - 1) moRestore(row);
        else {
          const change = Math.round(100 * (days[index] / days[0] - 1));
          moWrite(row, mkInOrb(currency, days[index]), `${change > 0 ? "+" : change < 0 ? "−" : ""}${Math.abs(change)}%`, change ? change > 0 : undefined);
        }
      }
      const last = t - 90 - 95 * 6;
      return { alpha: moOut((t - 10 * i) / 130), glow: last > 0 ? .14 * (1 - moOut(last / 160)) : 0 };
    },
    also: (t, { opening }) => {
      const day = Math.min(6, Math.max(0, Math.floor((t - 90) / 95)));
      opening.title.querySelector("em").textContent = mkDate({ back: 0, days: Array(7) }, day, "en");
    },
    paint: (g, t, run) => {
      const p = moClamp((t - 90) / 570);
      g.fillStyle = `rgba(${MO_LIGHT}, ${.85 * (1 - moClamp((t - 660) / 140))})`;
      g.fillRect(0, run.top - 2, run.wide * p, 2);
    },
  },
  42: {
    heat: "To discover", title: "The lift: the title goes up under the search, its rows follow", total: 460, glide: 320, toTop: true,
    height: (t, { full }) => full * moOut(t / 260),
    row: (t, i) => { const p = moOut((t - 16 * i) / 280); return { alpha: p, y: 60 * (1 - p) }; },
  },
};

SECTIONS.unshift(["The opening of a category (26b2): click the categories, twelve motions to choose from", Object.entries(MO_MOTIONS).map(([number, { heat, title, total }]) =>
  [`${number} · ${heat} · ${title} (${total / 1000} s)`, moCard(number)])]);
