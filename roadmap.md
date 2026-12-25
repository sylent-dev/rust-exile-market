# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.5.0, the data of 1.0 and the window that closes by itself

Ready on `main`: the data and the currencies of Path of Exile 2 1.0 (1.0d, 1.0e), the window over the game closed when the pointer moves away (20c1 to 20c4), the veil and the keys while it is pinned, on Linux (20c5b, 20c5c) and on Windows (20c5d, tried by the owner on 2026-12-25), the lines of a rare checked from a tier (20d). Left:

- [x] **20c5f, one click on the veil taken per answer of the interface, on Windows** (model: Fable 5.2, critical code: the hook of the mouse and its thread, so its code review, on Fable 5.2, is run again until no high or medium finding is left; a pull request of its own, before the release: owner, 2026-12-25): the medium finding of the security audit before v0.5.0 (`outputs/2026-12-25-security-audit-v0.5.0.md`). The hook took every click on the veil until the interface told it to stop: an interface frozen while the window is pinned would have left the whole window of the game, the whole screen in fullscreen, without a left, middle or right click, for every program, until the application was killed from the keyboard. The step 20c5d rested on a failure that only lets the click through, and this was the one case where it didn't. The rule, Claude Code's advice, the owner's to change, in place of the deadline of two seconds the audit proposed (no clock, and one click lost where a deadline loses two seconds of them): the hook stops taking the presses at the one it took, until the application says again where the veil is; and the application answers each press it is told with what it watches then, changed or not. An interface that no longer answers costs the player one click, two at most, the next ones going to the game and to the other programs; one that answers changes nothing, but for a second press on the veil before the answer (a few dozen milliseconds, up to about 150 ms with the main window minimized; read, not measured), which reaches the game, as the second click of a double-click already does. Grows `src/overlay/pointer.rs` (295 lines) and `src/overlay/veil_clicks.rs` (183 lines, its tests apart) by about ten lines each. Commits: (1) the archive of 20c5d and of 20c5e2, the line of the release and this plan; (2) each press told answered by the application (`PointerWatch::watch`), tested on a fake source; (3) the press taken, the last until the answer (`VeilClicks::pressed`), tested on every system; (4) `specs.md`, [Technical choices](docs/technical-choices.md), `backlog.md` and a lesson. Leaves out, in `backlog.md`: Esc, still taken from the system while the interface is frozen (Alt+F4 and Ctrl+Shift+Esc stay); the veil of X11, a window of the interface, left shown by a frozen interface as any frozen window. Adds no hand test: the owner tries test 1 of `docs/tests/windows/overlay-veil.md` again on the Windows build of the branch (a click on the veil still closes the window and does nothing in the game). First code review (Fable 5.2, 2026-12-25, 17 minutes, about 248,000 tokens, at `22d8c52a`): no defect read, and the rule without a clock kept against the deadline of the audit; one high finding, a test only (the test of the veil that follows the window no longer pinned that the veil told replaces the one before, since a press taken forgets it), one medium (the reason written for the answer was the objection of the audit, taken as it was: a failure the code wouldn't produce, the answer kept for a guarantee that holds in `PointerWatch` alone) and five low (the delay before the answer and the bound of two clicks as the code gives them, an exhaustive `match`, names and comments, the price-check hotkey a frozen interface keeps too), the seven applied on the owner's go, in three commits. A mouse whose switch bounces clicks in the game through the veil, its second press coming before the answer: a known limit, in `specs.md` and in `backlog.md` (owner, 2026-12-25). Second review, of the three commits of these fixes (Fable 5.2, 14 minutes, about 185,000 tokens, at `3e57f0e2`): one high finding left, a test again, the sibling of the first: no test told the veil while it was known and a release owed, the line that told it gone in two tests doing nothing since a press taken forgets the veil, which the first review and Claude Code had both read as holding; three low (a bound of the backlog without a source, two comments) and two remarks on the notes; applied on the owner's go, in three commits, without the series of mutations Claude Code proposed on the file of the rule (owner). Third review, of these three commits and of every test of the file of the rule against each state (Fable 5.2, 21 minutes, about 211,000 tokens, at `48931e2c`): no defect, three high findings, tests again (a press taken read as the last only once its button was released; the test added for the second review, which read that the veil before was gone and not that the one told was known; the middle button and the right one never told apart, older than this step) and three low, sentences; applied on the owner's go, on Opus 5.6 (owner), in two commits. Fourth review, bounded to these tests (Opus 5.6, tests alone, 3 minutes, about 131,000 tokens, at `c1c34bfd`): no high or medium finding, every wrong version the reviews named failing a test, traced by hand; two low, sentences, and one more wrong version met on the way (a press taken while a release is owed that would not forget the veil), closed by one assertion, on the owner's go, without a fifth review. Tried by the owner on 2026-12-25 on Windows, on the build of the branch at `c1c34bfd` (the application is the same since): all went well, no detail given. What differed from the plan: `src/overlay/pointer.rs` grew by 27 lines (to 322) and `src/overlay/veil_clicks.rs` by 13 (to 196, its tests apart), comments for the most part, where about ten each were planned; the tests of the thread that drive it one call at a time share their set-up (`Driven`).
- [ ] **Release v0.5.0** (model: Opus 5.6 by the rule of the releases, run in a session on Fable 5.2; no refactoring pass before it and not before 20d2: owner, 2026-12-24; after 20c5f: owner, 2026-12-25; unsigned, as the ones before): the data and the currencies of Path of Exile 2 1.0 (1.0d, 1.0e), the window over the game closed when the pointer moves away and pinned by a click or a turn of the wheel in it (20c1 to 20c4), the veil over the game while it is pinned, with Ctrl+D and Esc then, on Linux and on Windows (20c5), the modifiers of a rare checked from a tier (20d), and egui 0.38.1 (#351), following [Releases](docs/releases.md). The security audit of the whole repository at `6b286fd2` (Fable 5.2, the model of the session, 19 minutes 30, about 180,000 tokens; notes in `outputs/2026-12-25-security-audit-v0.5.0.md`): no critical nor high finding; one medium, fixed by 20c5f before the tag (owner, 2026-12-25); the cost of an item copied at worst, a high finding past a second, timed that day by a test thrown away, with the data of 1.0 and the 9,190 English stats of the trade site loaded: 534 ms. One pull request, no code review (the version and its notes alone). Commits: (1) the archive of 20c5f; (2) the notes of the version for GitHub and its patch notes in both languages, approved by the owner on 2026-12-25, and the line of `README.md` on how the window closes; (3) the version 0.5.0; (4) what the audit leaves in `backlog.md`. Three hand tests before the tag, no more (owner, 2026-12-25), on a single screen: test 5 of `docs/tests/linux/overlay-moving-away.md`, test 4 of `docs/tests/linux/overlay-veil.md` and test 5 of `docs/tests/linux/hotkey-search.md`. Released without a fix of the crash at the wake of the computer on Windows (`backlog.md`, Edge cases; owner, 2026-12-25). Then the Release workflow run by hand on `main`, and the tag on the owner's word.

## v0.6.0, the search

- [ ] **20e, the settings in tabs** (Opus 5.6)
- [ ] **22ae, a filter of the open affixes** (a player; mock-up on Opus 5.6, code on Fable 5.2)
- [ ] **22ag, a wait kept from the last launch shown at once** (Fable 5.2)
- [ ] **22x, the defences of an armour piece searched** (measure and mock-up on Opus 5.6, code on Fable 5.2)
- [ ] **The refactoring pass before v0.6.0** (`refactoring-pass` skill; Opus 5.6 for the interface and the desktop, Fable 5.2 for the data and the reviews of critical code): on the code changed since `300d89ce` (#347), the end of the last pass; its plan proposed at its start, a closed list.
- [ ] **Release v0.6.0** (Opus 5.6)

## v0.7.0, the market

- [ ] **26a, the structure, the probe and what poe2scout gives** (with 25a1; drawing on Opus 5.6, probe on Fable 5.2)
- [ ] **26b, the wireframes, the mock-up and `specs.md`** (Opus 5.6; the market and the pill of 25a in one mock-up)
- [ ] **26c, the favorites and the search** (Opus 5.6)
- [ ] **26d, the Market tab of the main window** (Opus 5.6)
- [ ] **25a2, the market of a copied currency** (Opus 5.6)
- [ ] **26e, the market over the game** (Fable 5.2)
- [ ] **The refactoring pass before v0.7.0**, then **Release v0.7.0** (Opus 5.6)
- [ ] **The post on Reddit** (the owner; one big shot, with the window that closes by itself and the market: owner, 2026-12-19 and 2026-12-24)
- [ ] **21a3, the form of SignPath** (Opus 5.6; the owner fills it in, right after the post, its reputation resting on it), then, while its answer is awaited, **23, the second retrospective** (Opus 5.6)
- [ ] **21a4, the signature in `release.yml`** (Fable 5.2; once SignPath accepts), released alone as v0.7.1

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
- **On `main` for v0.5.0**: 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 and 20d2 (#360, #361), 20c5d and 20c5e2 (#362).

## Models

Each step names the Claude model recommended for its session (owner, 2026-11-10), so that the owner switches with `/model` before it; a new step gets its model when it is written here. Fable 5.2 where a quiet mistake costs most (the critical code: the matching of the game data, the guardrails of the trade site, what installs code on a player's machine; the threads and the keys of the game too), Opus 5.6 for every other step, never Sonnet 5.5 (owner, 2026-11-15).

The subagents run on the model of the session, but a code review, whose model follows what it reads (owner, 2026-11-12): Opus 5.6 for tests alone or moves alone, Fable 5.2 for critical code, the model of the session otherwise. Claude Code gives `code-reviewer` its model when it launches it and says it with the cost of the review, and the notes name the model that wrote them. If a step proves harder than its model (a review that keeps finding medium recommendations, a design that doesn't settle), say so and propose to switch.

## Reference

Read only by the steps that need them:

- [Technical choices](docs/technical-choices.md): the libraries, the services and the main designs, with their reasons.
- [Code quality](docs/code-quality.md): the rules of the code, read at the start of each step that changes code.
- [Releases](docs/releases.md): how to publish a version, and what its archives hold.
- [Game data](docs/game-data.md): the stat ids and the modifier tiers, their sources and how they fit together.
- [Trade site usage](docs/trade-site-usage.md) and [poe2scout usage](docs/poe2scout-usage.md): their limits, the guardrails and the risks accepted by the owner.
- [Code signing](docs/code-signing.md): the options, the rules and the form of the SignPath Foundation.
- [Images](docs/images.md): the game images the application may show, and the rules of Grinding Gear Games.
- [Backlog](backlog.md): what is noted and not being done, read when the next work is chosen.
- [Lessons](docs/lessons.md): what working on the project taught, kept for the retrospectives.
