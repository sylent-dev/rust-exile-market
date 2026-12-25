# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.6.0, the search

- [x] **20e, the settings in tabs** (done, #367; Opus 5.6; owner, 2026-12-19; one pull request and one code review for both sub-steps, with a stop between them; adds no hand test): two tabs by topic, **General** (Language, Game, Hotkey) and **Search** (two groups: Offers, the search on the hotkey and the sellers; Filters, the pseudo totals, the modifiers of a rare checked and the values the filters start at), chosen by the owner on 2026-12-25 on `docs/wireframes/settings-tabs.excalidraw` (lead 2). Why: measured that day at the first size of the window, the settings take 938 px for 664 shown, their last two rows under the edge; each tab fits. The rule of the tabs: a setting goes to General only when it has no topic of its own, so the market of v0.7.0 takes its own tab. Rejected: Normal and Advanced (the owner's first idea), which hides the settings players asked for behind a word that says not to touch them, and parts the settings of the market. Left out: any new setting; the tab of the market.
  - [x] **20e1, the drawing, the mock-up and `specs.md`** (done on 2026-12-25, without code): commits: (1) the archive of the release v0.5.0; (2) the drawing and this plan; (3) a section at the top of the mock-up, with a control for each open decision (the look of the tabs, the title Settings kept or not, the tab shown when the settings open again); (4) `specs.md`, once the mock-up is approved. What differed: the mock-up took three commits, one per round with the owner (the four first looks, six variants of the two preferred, the shade of the band tuned with a slider).
  - [x] **20e2, the code** (done on 2026-12-25; grows `src/ui/settings_panel.rs`, 578 lines; `src/ui/widgets.rs` has 779, so the tabs go to a file of their own, `src/ui/widgets/tabs.rs`): commits: (1) the tabs drawn, with their tests; (2) the settings sorted in the two tabs, the groups of Search and the tab kept, with their texts in both languages, and the guides of `docs/tests/` that say where a setting is; (3) the heights of the rows brought to the mock-up, and the entry of [backlog.md](backlog.md) (Polish) removed. What differed: the first commit holds the slide of the mark alone, moved out of `src/ui/widgets.rs` to `src/ui/widgets/slide.rs` for any number of choices; the tabs came with the settings that use them. The rows were measured in the application and in the mock-up: the bottom of General was 12.6 px too low, that of Search 4 px; they are within 2 px, held by a test. The code review (Opus 5.6, 7 minutes, 249,000 tokens): no bug, 2 medium and 5 low recommendations, all applied in a commit of their own; it found that the list of the keys covers its button in the lowest window, as before the tabs, noted in [backlog.md](backlog.md) (Polish).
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
- **v0.5.0** (2026-12-25): 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 and 20d2 (#360, #361), 20c5d and 20c5e2 (#362), 20c5f (#365).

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
