# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.5.0, the data of 1.0 and the window that closes by itself

Ready on `main`: the data and the currencies of Path of Exile 2 1.0 (1.0d, 1.0e), the window over the game closed when the pointer moves away (20c1 to 20c4), the veil and the keys while it is pinned, on Linux (20c5b, 20c5c). Left:

- [ ] **20c5a, the probe of the veil on Windows** (no pull request; with the owner since 2026-12-24, on their laptop): the archive and its sheet in `outputs/2026-12-24-veil-probe/`, a build of `explore/veil-windows`, never merged. Three executables: the hook of the mouse taking the click under a veil the clicks go through (Claude Code's lead: the game never loses the focus, and a failure only lets the click through, as before 20c); the same with the veil drawn another way; a veil that takes the click itself, the focus then given back to the game. Its log and what failed come back in `inputs/`, its result is written in [Technical choices](docs/technical-choices.md) (Veil over the game). If Windows refuses the veil, the owner is told before 20c5d: the fallback is a pin and a cross in the corner of the pinned window.
- [x] **20d, the lines of a rare checked from a tier up** (a player, 2026-12-19; started on 2026-12-24, while 20c5d waits for the probe 20c5a; in the v0.5.0, which isn't released before 20d2: owner, 2026-12-24): a setting under **Search**, off by default, that checks at first the modifiers of a rare item whose tier is among the best, so that the first search, the one the hotkey starts above all (**Search the offers on the hotkey**), already holds the lines that matter. The owner's choice of 2026-11-10 (`specs.md`, Rare and magic items: every modifier of a rare unchecked) stays the default. Its mock-up and `specs.md` are on `main` (20d1, #360); left:
  - [x] **20d2, the setting and the rule** (model: Fable 5.2: the tiers read, the lines in doubt, a hybrid; one code review on Fable 5.2): from the mock-up and `specs.md`. Commits: (1) the setting, saved beside `filter_start` (`checked_tiers`), its row under **Search** in English and French, the arrow of its pills of several tiers, and the summary of the bug report; (2) the rule, where a line of a prefix or of a suffix starts checked (`LineContext::affix_starts_checked` and `worst_tier`, `src/ui/item_stats/modifier_stats.rs`), a test per case of `specs.md`; (3) one hand test, added to the guide of the hotkey search (`docs/tests/linux/hotkey-search.md`, test 5: a rare copied with the hotkey, searched with its lines), and `specs.md` made precise where the code decided (what a screen reader says of a pill, a line one of whose two tiers is written without number). What differed from the plan: the label of a pill, sized at about 40 lines in `src/ui/widgets.rs`, took 77 there, which brought the file to 792 lines of code: written in a file of its own instead, `src/ui/widgets/pill_label.rs` (89 lines), `widgets.rs` staying at 714; and a commit more, two lines, the summary of the bug report brought back to the words of `specs.md` (`T1 to T2`). Grew `src/settings.rs` (to 713 lines), `src/ui/settings_panel.rs` (578), `src/tier_rolls.rs` (492), `src/ui/item_stats.rs` (452), `src/ui/item_stats/affixes.rs` (413), `src/ui/item_stats/modifier_stats.rs` (277) and `src/ui/icons.rs` (182), none past 800. The key joins `settings-v0.5.0.toml`, the file of a version not released yet. First code review (Fable 5.2, 20 minutes, about 348,000 tokens): three high findings, two medium and four low, the nine applied on the owner's word, in five commits: a tier 1 that no table holds no longer checked (a rare jewel started with a line checked, and the hotkey searched it); the tier written under a line read from one place by the rule and by the row, held together by a test over every rare of the test items; the guards of the unrevealed modifier and of the waystone pinned by tests that fail without them; what a screen reader says of a pill, a tested function; the hand test 5 now reads the search sent in the log. Second review (Fable 5.2, 16 minutes, about 272,000 tokens): one high finding, one medium and three low, the five applied in four commits: a case where the hybrid is the worse of a summed line, which no test held; the three states of a tier number read by an exhaustive `match`; the exception of the test over every rare as a named list; test 5 of the guide. Third review, limited to those four commits (15 minutes, about 193,000 tokens): no high finding, one medium and five low, the six applied in four commits: the hand test 5 could never fail on the offers found, so the log line of a search now ends with the number of stat filters sent (`Trade site: N offers found (stat filters: K)`), which the test compares; a case where the prefix is the worse of two affixes; `TierNumberState`. No fourth review, nor the mutations the third one lists (owner, 2026-12-24).
- [ ] **20c5d, the veil, Ctrl+D and Esc while pinned, on Windows** (model: Fable 5.2; after 20c5a; one pull request with 20c5e2): from the probe. To settle: Esc not taken while a field is edited (widen `EscapeGrab` of `src/hotkey/escape.rs` and `PriceCheckHotkey::follow_escape`, both for Linux alone today); the hook of the mouse kept until the release of the press it took; the wheel and the side buttons, which go through on Windows while the X11 veil takes them. There already, in the shared `Overlay`: Ctrl+D closes a pinned window at the press; a click in the game while pinned is written to the log as closing it, and still reaches the game. Commits: (1) the veil and the click taken; (2) Ctrl+D and Esc while pinned, and the comment of `EscapeKey::follow` (`src/hotkey/x11/escape.rs`: Esc given back within about 100 ms once the game is left, not 50); (3) the guide of its hand tests (about two), `specs.md` and [Technical choices](docs/technical-choices.md). One code review on the model of the session.
- [ ] **20c5e2, the Windows guides brought to the new closing** (model: Opus 5.6; with 20c5d, in a commit of its own): `docs/tests/windows/`, once 20c5d settles what a click outside a pinned window does there.
- [ ] **Release v0.5.0** (model: Opus 5.6): [Releases](docs/releases.md), the security audit first. No refactoring pass before it (owner, 2026-12-24), unsigned as the ones before. Not before 20d2 (owner, 2026-12-24); and before it, remind the owner of the probe 20c5a if its result isn't back in `inputs/` (their word that day).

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
- **On `main` for v0.5.0**: 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 (#360).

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
