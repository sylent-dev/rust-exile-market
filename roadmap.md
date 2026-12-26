# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.6.0, the search

- [x] **22ag, a wait kept from the last launch shown at once** (#369; Claude Code's advice, accepted on 2026-12-19; split accepted on 2026-12-26, 22ag3 and 22ag4 added by the owner the same day; one pull request for its sub-steps, with a stop between them; two passes of one code review on Fable 5.2, 20 then 14 minutes: no high finding, three medium in the first and none in the second, every recommendation applied, no mutation run (owner); adds no hand test, changes three guides, [limits-kept.md](docs/tests/linux/limits-kept.md), [hotkey-search.md](docs/tests/linux/hotkey-search.md) and [remembered-filters.md](docs/tests/linux/remembered-filters.md)): a wait kept from the last launch (the limits of the trade site, 22p4; the wait of a refusal, 22k) only shows at the first click on the search block, which looks ready until then, since the search thread tells when the next search may leave in its answers alone (`Answer::next_search`, `src/trade/search.rs`); worth more since 22aa2, the first press of the hotkey asking a search the thread holds back. Left out: a refusal met during the session by the download of the item names or by another Exile Market, told when it holds an order back (a cause of its own, about 25 lines in the client of the trade site): the risk accepted on 2026-12-17 stays for it ([Trade site usage](docs/trade-site-usage.md), Guardrails).
  - [x] **22ag1, the mock-up and `specs.md`** (Opus 5.6; without code): commits: (1) the archive of 22ae; (2) this plan; (3) a section at the top of the mock-up, the search block at the launch, with the line of a long wait of a refusal to decide; (4) `specs.md` and `docs/trade-site-usage.md`, once the mock-up is approved. Settled on the mock-up (owner, 2026-12-26): lead 1, the yellow line of any long wait, then "The last search failed: click to search." from the last minute ([specs.md](specs.md#the-first-search-started-by-the-hotkey)).
  - [x] **22ag2, the code** (Fable 5.2, a guardrail of the trade site; about 75 lines, tests aside; grows `src/trade/search.rs`, 362 lines, `src/offers_state.rs`, 448, and `src/ui/offers_block/head.rs`, 464): commits: (1) the thread tells at its start, before any order, when the next search may leave and a refusal whose wait still runs, after which the hotkey leaves the searches to a click; (2) the line of a long wait before the first search, which the mock-up has since 22aa ("a long limit of the trade site") and the code doesn't: it keeps "One search per click…" (found on 2026-12-26). With the fixes of its code review folded in, a third commit: step 1 of the guide [limits-kept.md](docs/tests/linux/limits-kept.md), which expected two lines of the log the step removes.
  - [x] **22ag3, the words of a limit and the tooltip of a cut line** (owner, 2026-12-26; about 15 lines, tests aside; grows `src/ui/offers_block/head.rs`, 478 lines): the yellow line says "Trade site limit reached: next search in …", "Limite du site atteinte : …" in French, which is cut at the smallest width: a line of the title row cut with "…" shows whole in a tooltip. Commits: (1) this plan, the mock-up and `specs.md`; (2) the words in the translations, the tests and the guide that quotes them, `hotkey-search.md`; (3) the tooltip of a cut line, with a test of the window. Left out: the line of the limits in the bug report, another message.
  - [x] **22ag4, the minutes written "28m" and the countdown as a number over its unit** (owner, 2026-12-26; about 50 lines, tests aside; grows `src/ui/offers_block/head.rs`; the ages and the waits moved out of `src/i18n.rs`, 915 lines with its messages and 891 since, to `src/i18n/durations.rs`, the rounding of a wait written once for the sentence and for the block): the waiting block wrote "28min" on one line. Settled on the mock-up (owner, 2026-12-26): the number in extra bold, 16 px, over MIN or SEC in regular capitals, 7.5 px, 2 px between them, the same in every language (the whole word set aside: less pretty, and a plural on a component that changes every second), both in the gray of the waiting block, which isn't clickable; and the minutes written "28m" in every text (the line of a limit, the status bar, the tooltip of the block, the ages). Commits: (1) the mock-up: the shared waiting block and "m" in every text, the sliders removed; (2) `specs.md`; (3) the translations and the tests; (4) the block in the application, looked at in the real window. With the second pass of the code review, three commits more: (5) each digit of the countdown in a cell as wide as the widest, as the mock-up draws them, so that the number stays in place from one second to the next (the "1" of the font is narrower), looked at in the real window; (6) the status bar and the tooltip of the block read by a test, the unit of the countdown in every language, one fixture for a refusal kept; (7) two sentences of the guides the screen never showed ("searched …s ago"), and the boxes. Left out: the hours and the days ("2h ago", "5d ago").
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
- **v0.5.0** (2026-12-25): 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 and 20d2 (#360, #361), 20c5d and 20c5e2 (#362), 20c5f (#365).
- **On `main` for v0.6.0**: 20e (#367), 22ae (#368).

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
