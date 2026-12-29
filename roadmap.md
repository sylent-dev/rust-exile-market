# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits. Once merged, a step keeps its title and its pull request, which tells the rest; at the release, its line goes to the [archive](docs/roadmap-archive.md).
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.7.0, the market

- [x] **D2, lighter documents: `specs.md`** (#384 to #386).
  - [x] **D2a, Stat filters** (#384).
  - [x] **D2b, Offers block and Price block** (#385).
  - [x] **D2c, Item block and Item detection** (#385).
  - [x] **D2d, Window over the game, Window layout and Error handling** (#386).
  - [x] **D2e, the rest** (#386).
- [x] **26a, the structure, the probe and what poe2scout gives** (#387).
  - [x] **26a1, what poe2scout gives and the structure** (#387).
  - [x] **26a2, the probe of the keyboard taken at the opening** (#387).
- [x] **26b, the wireframes, the mock-up and `specs.md`** (#388, #389).
  - [x] **26b1, the wireframes of the window over the game** (#388).
  - [x] **26b2, the mock-up of the tabs Item History and Market** (#388).
  - [x] **26b3, the mock-up of the window over the game** (#389).
  - [x] **26b4, a copied currency** (#389).
- [x] **22ai, the keys given back at once on Linux** (Fable 5.2; after 26b, not at once, few players using the application yet: owner, 2026-12-28; split accepted by the owner on 2026-12-29: one pull request, no new hand-test guide; the tests "Échap pendant l'épinglage" of `docs/tests/linux/overlay-veil.md` and "Une fenêtre X11 où Ctrl+D se voit" of `docs/tests/linux/hotkey-game-only.md`, the second untried, run before the release): after a pinned window over the game closes, Esc stays taken from the game until another X11 window is the active one, since v0.5.0. `global-hotkey` (0.9.0 and 0.11.0, tried on 2026-12-28) leaves the release in its buffer until its next request; Ctrl+D goes through the same code once the game is left. Commits: (1) the release sent at once by one order that names the key twice, the second release sending the first (one look of `global-hotkey`, where two orders wait for two: tried on 2026-12-29), written once for both keys, with a test that asks an X server; (2) that test run by the CI on the virtual X server of its image (Xvfb, in the list of the image `ubuntu-26.04` read on 2026-12-29). After the code review (Fable 5.2, 21 minutes, 211,810 tokens): (3) the hotkeys of the system behind one type under X11 (`src/hotkey/x11/system_hotkeys.rs`), so that the compiler refuses another release; (4) the tests of an X server found by the name of their module and counted; (5) a grab refused halfway released at once, the same cause (owner, 2026-12-29: in this pull request); (6) the texts: a test of `docs/tests/linux/hotkey-game-only.md` sees the key given back to an X11 window, and the keyboard edited while a key is grabbed goes to `backlog.md`. After the second code review (Fable 5.2, 16 minutes, 210,982 tokens): (7) a key asked for twice refused before anything is released, one holder for a key being held by the type; (8) the names and the texts. After the third (Fable 5.2, 6 minutes, about 53,000 tokens), kept to these commits: (9) two tests of the keys the type holds, a key refused grabbed once it is free and a refusal repeated, each seen failing by a mutation in a worktree apart (owner's go, 2026-12-29); (10) the texts.
- [ ] **Release v0.6.2** (Fable 5.2): 22ai alone, its security audit limited to the changes since v0.6.1.
- [ ] **26c, the search of the currencies** (Opus 5.6)
- [ ] **26d, the tabs Item History and Market of the main window** (Opus 5.6)
- [ ] **26e, the market over the game** (Fable 5.2)
- [ ] **The refactoring pass before v0.7.0**, then **Release v0.7.0** (Opus 5.6)
- [ ] **The post on Reddit** (the owner; one big shot, with the window that closes by itself and the market: owner, 2026-12-19 and 2026-12-24)
- [ ] **21a3, the form of SignPath** (Opus 5.6; the owner fills it in, right after the post, its reputation resting on it), then, while its answer is awaited, **23, the second retrospective** (Opus 5.6)
- [ ] **21a4, the signature in `release.yml`** (Fable 5.2; once SignPath accepts), released alone as v0.7.1

## v0.8.0, the minimum set on the bar

- [ ] **27, the minimum of a stat set on its bar** (owner, 2026-12-26; Opus 5.6, the probe of the drag over the game on Fable 5.2): one handle on the bar of a line, dragged and snapped to its tiers, a click on the bar jumping the same way; either checks the filter and fills its field.
- [ ] **The rest of v0.8.0**, picked with the owner once v0.7.0 is out, from [backlog.md](backlog.md) and the players' reports (steps 20 and 22 below), the place of the automatic updates (step 21) with it; then the refactoring pass and the release.

## Without a version

- [ ] **1.0b2, the copies of the stash and of the in-game trade** (Fable 5.2): when the owner copies them; holds nothing back.
- [ ] **20 and 22, what the players ask for and the last touches** (Opus 5.6): picked with the owner from [backlog.md](backlog.md) once a version is out.
- [ ] **21. Automatic updates** (Fable 5.2), **24. Price fallback** (Fable 5.2), then **25. Responsive layout and price history** (Opus 5.6).

## Done

The detail of each step is in the [archive](docs/roadmap-archive.md) (`grep -n '<step>' docs/roadmap-archive.md`).

- **v0.1.0** (2026-11-14): steps 0 to 17 (#4 to #233).
- **v0.1.1, v0.1.2**: two urgent fixes of the names of the offers (#241, #244, #245); 18, the donation method (#234, #236); 19, the first retrospective (#237 to #248).
- **v0.2.0** (2026-11-19): 20a, 20b, 22a to 22d and 22f to 22h (#249 to #261).
- **v0.2.1** (2026-11-21): 22i to 22m (#262 to #270).
- **v0.2.2** (2026-11-22): 22n to 22p (#271 to #275).
- **v0.3.0** (2026-11-29): the Discord, 22q to 22t (#283 to #290).
- **v0.3.1** (2026-11-30): 21a1, 22u, R1 to R4 (#291 to #296).
- **v0.4.0** (2026-12-19): the refactoring passes before 1.0 (R5 to R16, #302 to #313) and before v0.4.0 (P1 to P7, #340 to #347), 21a2, 22v, 22w, 22y to 22ad, 1.0a, 1.0b1 and 1.0c (#314 to #349).
- **v0.5.0** (2026-12-25): 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 and 20d2 (#360, #361), 20c5d and 20c5e2 (#362), 20c5f (#365).
- **v0.6.0** (2026-12-27): 20e (#367), 22ae (#368), 22ag (#369), 22x (#370), the refactoring pass before v0.6.0 (Q1 to Q8, #371 to #377 and #379), D1 (#378).
- **v0.6.1** (2026-12-27): 22ah (#382).

## Models

Each step names the Claude model recommended for its session (owner, 2026-11-10), so that the owner switches with `/model` before it; a new step gets its model when it is written here. Fable 5.2 where a quiet mistake costs most (the critical code: the matching of the game data, the guardrails of the trade site, what installs code on a player's machine; the threads and the keys of the game too), Opus 5.6 for every other step, never Sonnet 5.5 (owner, 2026-11-15).

The subagents run on the model of the session, but a code review, whose model follows what it reads (owner, 2026-11-12): Opus 5.6 for tests alone or moves alone, Fable 5.2 for critical code, the model of the session otherwise. Claude Code gives `code-reviewer` its model when it launches it and says it with the cost of the review, and the notes name the model that wrote them. If a step proves harder than its model (a review that keeps finding medium recommendations, a design that doesn't settle), say so and propose to switch.

## Reference

Read only by the steps that need them:

- The end of the last refactoring pass: `7c22f0ad` (#379, 2026-12-27); the next one starts there.
- [Technical choices](docs/technical-choices.md): the libraries, the services and the main designs, with their reasons.
- [Code quality](docs/code-quality.md): the rules of the code, read at the start of each step that changes code.
- [Releases](docs/releases.md): how to publish a version, and what its archives hold.
- [Game data](docs/game-data.md): the stat ids and the modifier tiers, their sources and how they fit together.
- [Trade site usage](docs/trade-site-usage.md) and [poe2scout usage](docs/poe2scout-usage.md): their limits, the guardrails and the risks accepted by the owner.
- [Code signing](docs/code-signing.md): the options, the rules and the form of the SignPath Foundation.
- [Images](docs/images.md): the game images the application may show, and the rules of Grinding Gear Games.
- [Backlog](backlog.md): what is noted and not being done, read when the next work is chosen.
- [Lessons](docs/lessons.md): what working on the project taught, kept for the retrospectives.
