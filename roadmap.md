# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits. Once merged, a step keeps its title and its pull request, which tells the rest; at the release, its line goes to the [archive](docs/roadmap-archive.md).
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.6.1, the total of the item rarity

- [x] **22ah, the total of a stat two modifiers give** (#382; Opus 5.6, its code reviews on Fable 5.2; owner, 2026-12-27: done properly once v0.6.0 is out, before the market; split accepted that day; one pull request; no hand test). A ring of the owner's has 15% of item rarity from a prefix and 17% from a suffix: each line sends a filter of its own on one stat, where the trade site writes one line per stat, its modifiers added up, so that a ring with a single 15% should pass both. A field stops at the best roll of its modifier, 19 and 18: the player can't correct it. The rarity alone (owner, 2026-12-27): the only stat of the equipment a pure prefix and a pure suffix give; two lines of another stat, both checked, are sent as one filter, their sum (owner, 2026-12-27).
  - [x] **22ah1, the measure** (without code): ten searches and six fetches (owner's go, three times on 2026-12-27): whether the trade site filters on the sum, whether it takes a weighted sum of several stats without an account, the rarity having seven ids and no pseudo total, and what the ring finds with two filters, then with the total. Commits: (1) this plan; (2) the measure in `docs/trade-site-usage.md`.
  - [x] **22ah2, the mock-up and `specs.md`** (without code): the line of the total in the group **Pseudo**, the text of the setting of the pseudo totals, which doesn't name the rarity. Commits: (1) a section at the top of the mock-up, then a stop for the owner's approval; (2) `specs.md`.
  - [x] **22ah3, the code** (grows `src/trade/pseudo.rs`, 287 lines, whose tests move to a file of their own; the sum in `src/trade/stat_filters/summed_lines.rs`, new). Commits: (1) the two low findings of the code review of v0.6.0: a test of the affixes allowed by two lines added up and by an infinite number added then taken away, and in `specs.md`, the bound of ten without the comparison with the items of the game; (2) two lines of one stat as one filter; (3) the rule of the total, its texts, the ring a test item; (4) the findings of the three code reviews: a line left unchecked widens the limits of its stat, only the prefixes and suffixes of a magic or rare item that is neither a waystone nor a tablet are added up, and the tests of the sum and of the total.
- [ ] **Release v0.6.1** (Opus 5.6)

## v0.7.0, the market

- [ ] **D2, lighter documents: `specs.md`** (Opus 5.6): section by section, the rules of today without their history; the titles named by the code stay. Heaviest first: Stat filters, Offers block, Item block, Window over the game.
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
- **v0.6.0** (2026-12-27): 20e (#367), 22ae (#368), 22ag (#369), 22x (#370), the refactoring pass before v0.6.0 (Q1 to Q8, #371 to #377 and #379), D1 (#378).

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
