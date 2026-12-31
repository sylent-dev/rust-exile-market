// The opening of a category of the market, chosen by the owner among twelve on 2026-12-29: a lift. Its title goes up under
// the search, wherever it was, so that the eye always finds the prices at the same place, and its rows rise after it. Folded
// again, the title goes back to where it was clicked.
const MK_LIFT = {
  total: 460, // ms
  glide: 320, // the title
  unroll: 260, // the space of the rows
  row: 280, // a row, 60 px up while it appears
  late: 16, // between two rows at most: the last one in view arrives within the total
  fold: 150, // the category left: what goes away is never waited for
};
const mkOut = p => 1 - (1 - Math.min(1, Math.max(0, p))) ** 3;
const mkTop = node => node.getBoundingClientRect().top;

// Under the last category, the room it needs to go up to the top too.
const mkRoom = body => {
  const room = body?.querySelector(".mk-room");
  const open = body?.querySelector(".mk-category.is-open")?.parentElement;
  if (!room) return;
  room.style.height = open ? `${Math.max(0, body.clientHeight - (mkTop(room) - mkTop(open)))}px` : "";
};
// Drawn again (the other tab and back, a search cleared), the category open is at the top at once.
const mkRaise = body => {
  mkRoom(body);
  const open = body?.querySelector(".mk-category.is-open")?.parentElement;
  if (open) body.scrollTop += mkTop(open) - mkTop(body);
};

// One frame, `t` ms after the click. Only what the window shows moves, a category being up to eight windows high.
const mkLiftFrame = ({ body, opening, closing, block, from, to, room, bottom }, t) => {
  if (closing) {
    closing.fold.style.height = `${closing.tall * (1 - mkOut(t / MK_LIFT.fold))}px`;
    closing.chevron.style.transform = `rotate(${90 * (1 - mkOut(t / MK_LIFT.fold))}deg)`;
  }
  if (opening) {
    opening.fold.style.height = `${opening.tall * mkOut(t / MK_LIFT.unroll)}px`;
    opening.chevron.style.transform = `rotate(${90 * mkOut(t / MK_LIFT.fold)}deg)`;
    opening.rows.forEach((row, index) => {
      const risen = mkOut((t - opening.late * index) / MK_LIFT.row);
      Object.assign(row.style, { opacity: risen, transform: `translateY(${60 * (1 - risen)}px)` });
    });
  } else room.style.height = `${bottom * (1 - mkOut(t / MK_LIFT.glide))}px`;
  body.scrollTop += mkTop(block) - mkTop(body) - (from + (to - from) * mkOut(t / MK_LIFT.glide));
};
const mkLiftEnd = slot => {
  const run = slot.lift;
  if (!run) return;
  mkLiftFrame(run, MK_LIFT.total);
  slot.lift = null;
  if (run.closing) run.closing.fold.innerHTML = "";
  run.body.querySelectorAll(".mk-fold, .mk-fold > *, .mk-chevron").forEach(node => node.removeAttribute("style"));
};

// Opens the category `name` in the list of the window, or folds it if it is the one open.
const mkLift = (slot, name) => {
  mkLiftEnd(slot);
  const state = MK_WINDOWS[slot.dataset.mkSlot];
  const body = slot.querySelector(".mk-body");
  const part = key => {
    const title = body.querySelector(`[data-mk-category="${CSS.escape(key)}"]`);
    return { block: title.parentElement, fold: title.nextElementSibling, chevron: title.querySelector(".mk-chevron") };
  };
  const left = state.category;
  // Its title stays at the top while its rows scroll under it.
  const from = Math.max(left === name ? 0 : -Infinity, mkTop(part(name).block) - mkTop(body));
  const view = body.clientHeight;
  // The rows already scrolled out under its title, which the fold leaves out.
  const hidden = left && Math.max(0, part(left).block.firstElementChild.getBoundingClientRect().bottom - mkTop(part(left).fold));
  const folded = left && { html: part(left).fold.innerHTML, tall: Math.min(view, part(left).fold.offsetHeight - hidden) };
  const bottom = body.querySelector(".mk-room").offsetHeight;
  const scrolled = body.scrollTop;

  const opens = left !== name;
  Object.assign(state, { category: opens ? name : null, row: null, searched: false });
  body.innerHTML = mkList(state, state.lang || "en");
  mkRoom(body);
  const run = { body, block: part(name).block, from, to: opens ? 0 : Math.max(0, state.clicked ?? from), room: body.querySelector(".mk-room"), bottom };
  if (opens) {
    state.clicked = from;
    const { fold, chevron } = part(name);
    const rows = [...fold.querySelectorAll(".mk-row")].slice(0, Math.ceil(view / 32));
    run.opening = { fold, chevron, rows, tall: Math.min(view, fold.offsetHeight), late: Math.min(MK_LIFT.late, (MK_LIFT.total - MK_LIFT.row) / rows.length) };
  }
  if (left) {
    run.closing = { ...part(left), tall: folded.tall };
    run.closing.fold.innerHTML = folded.html;
    // A clipped box doesn't scroll.
    Object.assign(run.closing.fold.style, { height: `${folded.tall}px`, overflow: "hidden" });
    run.closing.fold.scrollTop = hidden;
  }
  for (const moved of [run.opening, run.closing]) if (moved) moved.chevron.style.transition = "none";
  slot.lift = run;
  mkLiftFrame(run, 0);
  body.scrollTop = scrolled;
  mkLiftFrame(run, 0);
  return run;
};
const mkLiftPlay = slot => {
  const run = slot.lift;
  const start = performance.now();
  const frame = now => {
    if (slot.lift !== run) return;
    if (now - start >= MK_LIFT.total) return mkLiftEnd(slot);
    mkLiftFrame(run, Math.max(0, now - start));
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
};
