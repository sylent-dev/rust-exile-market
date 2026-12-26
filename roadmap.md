# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.6.0, the search

- [ ] **The refactoring pass before v0.6.0** (`refactoring-pass` skill; plan accepted by the owner on 2026-12-26; Opus 5.6 for the interface and the desktop, Fable 5.2 for the data and the reviews of critical code): on the code changed since `300d89ce` (#347), the end of the last pass: 105 code files, +7,973 −1,901 lines out of tests. The review (2026-12-26, at `e7fe0716`): three `code-reviewer` agents by area, the data on Fable 5.2 (26 minutes, 185,000 tokens), the desktop and the interface on Opus 5.6; 2 high, 25 medium and 17 low, the high ones a rule written twice in critical code, nothing wrong today. Eight sub-steps, a closed list, one pull request each, its code review short and targeted (owner, 2026-12-26): one question per commit, on the files of the commit alone. No behavior changes but by the fix of Q7. No hand test added: three guides of Linux are run again before the release, after Q6 and Q7 ([overlay-veil.md](docs/tests/linux/overlay-veil.md), [overlay-keyboard.md](docs/tests/linux/overlay-keyboard.md), [hotkey-game-only.md](docs/tests/linux/hotkey-game-only.md)); Q7 also changes code of Windows alone, which no test runs. Left out, in [backlog.md](backlog.md): eleven low findings, the rules of the filters moved out of `src/ui`, "90 %" beside "20%" in English, `splits`.
  - [x] **Q1, what the base of an item reaches** (Fable 5.2, high: it feeds a guardrail, an item none of whose filters compares it never being searched by itself; touches `src/item/defences.rs`, `src/item/weapon.rs` and `src/trade/stat_filters/base_reach.rs`, with a new `src/item/base_reach.rs`): commits: (1) the archive of 22x, this split and the entries left out in `backlog.md`; (2) two rules of `src/trade/stat_filters` pinned by its own tests, where the tests of the interface alone held them: a minimum the base reaches exactly compares nothing, and an implicit is counted as the base's; a mutation run on each (owner, 2026-12-26); (3) the quality any item of the base may have, written three times, as one function, `Weapon::base_dps` taking its quality as a whole number, like `base_defence`; (4) what the base reaches of a number its quality raises, one function for the physical damage of a weapon and for a defence, with the case of lines that add more than the item shows. Done on 2026-12-26 (#371): both mutations caught, each by its new test alone; `quality_of_the_base` and `reached_by_the_base` live in `src/item/base_reach.rs`, `DefenceLines` renamed `PropertyLines`; the elemental damage of the base, which the shared function leaves out, got the case no test went through. Code review on Fable 5.2, short and targeted (7 minutes, 100,000 tokens): no high or medium finding, three low, applied.
  - [ ] **Q2, the generator of the game data** (Fable 5.2, high; the generator run again after each of its commits, at the commits of `NOTICE.md`, its files and its report compared byte for byte): commits: (1) the reasons that leave a modifier out of the tables, written in `table` and in `check_lines`, as one enum both read; (2) `LineTranslator::lines`, 59 lines around a `match` on two nested `Option`, split by a type of three cases; (3) `kind` renamed `modifier_type`, the word of the application (`backlog.md`); (4) `Stat::id` private to `src/game_data`, `Stat::game_ids` being the rule since 1.0.
  - [ ] **Q3, the filters of an item** (Opus 5.6): commits: (1) the filter of a DPS and the one of a defence, one rule written twice in `src/ui/item_stats/properties.rs`, its part of the trade site moved to `src/trade/quality.rs`; (2) the `Stat` of a filter built by one function, where seven places build it by hand; (3) `Range::is_one_value` in place of `max > min`, written five times; (4) the word of a tier as an enum, where `tier_word` finds the affix back from the id of a text.
  - [ ] **Q4, the texts and the small rules of the interface** (Opus 5.6): commits: (1) a test that calls every message with its arguments in both languages, 17 being called by none today; (2) a test of the choice of the log in the bug report; (3) the tier written "T2" by one function, where six files write it; (4) "lit under the pointer or by the keyboard" as one function, written twelve times.
  - [ ] **Q5, the comments, then the moves of the interface** (Opus 5.6): commits: (1) the comments and the texts that no longer follow the code, of the interface and of the desktop; (2) `StatChecks` moved from the price block to `src/trade`; (3) `src/i18n.rs`, 913 lines, split by block of the interface; (4) `src/ui/item_block.rs`, 794 lines, split into its tags, its filter row and its base values.
  - [ ] **Q6, the desktop: tests, then moves** (Opus 5.6): commits: (1) a test of the rule that tells our windows apart under X11; (2) what an event of the hotkeys asks, as a pure function with its test; (3) the modules of Linux of `src/overlay/` moved to `src/overlay/x11/`; (4) the reading of the keyboard layout moved out of `src/hotkey/x11/copy.rs`.
  - [ ] **Q7, the desktop: one rule, one place** (Opus 5.6): commits: (1) on Windows, the focus given back to the game by one taker, where it depends on the order of two calls, and one signature for `Veil::follow`; (2) the darkness of the veil and the waits of X11, each written twice, as one constant; (3) the six operations the `Keyboard` of X11 writes twice; (4) a fix, the one change of behavior of the pass: a window reopened unpinned by a second press of the hotkey asks again where the pointer is, where it stays open until the next move of a pointer already gone.
  - [ ] **Q8, the loop of the application** (Opus 5.6): commits: (1) `OverlayWindow::show`, 89 lines, and the half of `ExileMarketApp::logic` that follows the game, their parts named; (2) the view and its bug report as one state, where two fields cross; (3) the nine fakes of the tests of the pointer as one.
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
- **On `main` for v0.6.0**: 20e (#367), 22ae (#368), 22ag (#369), 22x (#370).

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
