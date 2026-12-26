# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.6.0, the search

- [x] **22x, the defences of an armour piece searched** (owner, 2026-12-13; brought into v0.6.0 on 2026-12-24: it betters the estimate of every armour piece; split accepted on 2026-12-26; one pull request for its sub-steps, with a stop after each, and one code review on Fable 5.2 at the end; no hand test expected): for an armour piece or a shield, a group of filters of its defences under the group **Item**, as **Weapon** for a weapon: the armour, the evasion, the energy shield, the block of a shield and the Runic Ward of a runeforged base, each with its minimum alone filled, at the share of **Filters start at** rounded down as a DPS, the maximum left empty (owner, 2026-12-13: a maximum would leave out the offers better than the item). Today the defences are read and shown in the item block, never searched: an armour piece is compared by its lines alone, though two pieces reach one total by different lines (the base, the quality, the runes, a hybrid). Left out: the spirit, the defences in the tooltip of an offer, a maximum filled at first.
  - [x] **22x1, the measure** (Opus 5.6; without code): commits: (1) the archive of 22ag; (2) this plan; (3) the measure on the trade site, ten searches and six fetches at most (owner, 2026-12-26), and on the test items, in `docs/trade-site-usage.md` and `docs/game-data.md`: whether the trade site compares a defence at the maximum quality, as the tips of its filters say, a corrupted item too; the offers the defences leave; whether it compares the physical DPS so too (noted in `backlog.md` if it does). The measure (2026-12-26, ten searches and six fetches, no refusal): the armour, the evasion, the energy shield, the ward and the physical DPS are compared at 20 % of quality, or at the quality of the item when it is higher or when the item is corrupted. The totals of the Divine Crown of the test items find 6,000 offers, its two defences too 2,770, eight of the ten cheapest of today gone. Of the eleven rare armour pieces of the test items, eight start with a defence beyond what their base reaches, two have those of their base alone, and one has an unrevealed modifier, its filters unchecked; none gains an estimate, the ten others having one by their totals: the step betters the estimates rather than adding some.
  - [x] **22x2, the mock-up and `specs.md`** (Opus 5.6; without code): commits: (1) a section at the top of the mock-up, with the name of the group, the words that explain a number above the one of the item (333 of armour shown without quality, 400 at 20 %, a minimum of 359), on a defence and on the physical DPS of a weapon, and what starts checked, to decide; (2) `specs.md`, once the mock-up is approved. Settled on the mock-up (owner, 2026-12-26), each Claude Code's advice: the group named **Defences** (1), "at 20% quality" said once in its title (4), the armour, the evasion and the energy shield checked beyond what the base gives (6); the number is the lowest the one shown can stand for, 399 for 333 ([specs.md](specs.md#rare-and-magic-items)).
  - [x] **22x3, the group and its filters** (Fable 5.2; grows `src/trade/query.rs`, 461 lines, `src/filters.rs`, 322, `src/ui/item_stats/properties.rs`, 365, and `src/ui/item_stats/view.rs`, 636; the defences leave `src/item/mod.rs`, 511, for `src/item/defences.rs`, new): commit: the defences at the value the trade site compares, their ids, their group with the quality in its title and its tooltip, their texts in both languages (the tooltip of **Uncheck all** too), unchecked at first, with their tests. Done on 2026-12-26: the rule of the trade site is a module of its own, `src/trade/quality.rs` (`ComparedQuality`, new too), which 22x5 shares, tested on the 72 defences of the measure; a checked defence doesn't compare the item before 22x4.
  - [x] **22x4, what starts checked and the lines counted** (Fable 5.2, a matching of the game data; grows `src/trade/stat_filters.rs`, 667 lines, and `src/trade/stat_filters/base_reach.rs`, 142; about 180 lines with 22x3, tests aside, the sixty announced on 2026-12-13 leaving out what the base reaches): commits: (1) the five defences of the base values of the item block as one, `BaseValue::Defence`, so that their order lives in `Defences::listed` alone (found in 22x3; owner, 2026-12-26: first); (2) what the base reaches with its runes: a defence that compares the item checked at first, and the item then estimated; (3) the lines a checked defence counts unchecked, as those of a DPS, which step 5 of [hotkey-search.md](docs/tests/linux/hotkey-search.md) must say too; (4) what each test item starts with recorded by a test. Done on 2026-12-26: the base reaches `(shown / increased / quality − added)`, with its runes, at 20 % of quality (`base_defence`), an implicit counted as the base's; of the 20 test items with a defence, 16 start with one checked, the 4 others being the two pairs of boots without a line of defence and the two copies of the focus with an unrevealed modifier; with no tier checked, 10 of the 47 rares as copied now start with four stat filters or more (none before), two totals and two defences most often.
  - [x] **22x5, the physical DPS at the quality compared** (Fable 5.2; added on the owner's word on 2026-12-26, from the measure of 22x1; about 15 lines, tests aside; grows `src/ui/item_stats/properties.rs`): commit: the physical DPS of a weapon searched at 20 % of quality, as the trade site compares it, by the function of 22x3 and with the same words in the title of the group **Weapon**, and the entry of `backlog.md` (Edge cases) removed. Done on 2026-12-26: the function of 22x3 brings each bound of the physical damage to 20 %, and the DPS is worked out from them, as the ten weapons of the measure show the trade site does (0.57 to 3.2 under its number, never above); from the DPS shown, a product of rounded numbers, the number could pass the one of the trade site, and a weapon miss its own filter at 100 %. About 40 lines, tests aside: `Weapon::with_physical_damage` in `src/item/weapon.rs`, whose damage is now read as whole numbers, and `ComparedQuality::compared_dps`. A physical DPS a little above the 20 % of quality now compares the weapon, where its own number was weighed against its base at 20 %.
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
- **On `main` for v0.6.0**: 20e (#367), 22ae (#368), 22ag (#369).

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
