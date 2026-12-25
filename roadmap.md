# Roadmap

What comes next, in the order it is done, one version after the other, then what is done. The features are described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

- A step keeps the number it got when it was written, wherever it moves: the archive, the guides and the code name it. The order is the one of this page, not of the numbers.
- The steps of the version under way are detailed here. The later ones have one line here and their section in [Details of the steps to come](docs/roadmap-details.md), read when the step starts: its text then moves to its line here, with its commits, and to the [archive](docs/roadmap-archive.md) once merged.
- A new idea goes to [backlog.md](backlog.md). The v0.5.0 planned on 2026-12-19 had taken in the volume of the currencies, then the market, while the data of 1.0 were ready: split in three versions on 2026-12-24 (owner).

## v0.5.0, the data of 1.0 and the window that closes by itself

Ready on `main`: the data and the currencies of Path of Exile 2 1.0 (1.0d, 1.0e), the window over the game closed when the pointer moves away (20c1 to 20c4), the veil and the keys while it is pinned, on Linux (20c5b, 20c5c), the lines of a rare checked from a tier (20d); the veil probed on Windows (20c5a). Left:

- [x] **20c5d, the veil, Ctrl+D and Esc while pinned, on Windows** (model: Fable 5.2; one pull request with 20c5e2, a stop after each sub-step; critical code, no shortcut: owner, 2026-12-24, so its code review, on Fable 5.2, is run again until no high or medium finding is left): from the probe 20c5a, the way kept and the sources read in [Technical choices](docs/technical-choices.md) (Veil over the game on Windows): a window of the application made translucent by Windows, which the clicks go through, and the hook of the mouse taking the click. Split in three on 2026-12-24 (Claude Code), each tried on the Windows build of the pull request. Settled with it, Claude Code's advice, the owner's to change: the wheel and the side buttons of the mouse go to the game on Windows, as its keys do (the hook can't tell one side button from the other without `unsafe`, and they close nothing), where the X11 veil takes them; the veil hides at the press that closes the window, the hook alone waiting for the release, where the X11 veil stays until then. Left out, in `backlog.md`: the square corners of the windows on Windows 11, and the main window in front of the game under the veil. First code review (Fable 5.2, 2026-12-25, 33 minutes, about 121,000 tokens, at `cc2f34eb`): no defect read, one high finding, three medium, six low; applied on the owner's go, without the mutations it listed (owner), in three commits and the notes: what the hook notes and takes moved next to the rule of the clicks, with five tests (`Heard` in `src/overlay/veil_clicks.rs`: no test ran it, in a file compiled for Windows alone); every order carried out before a tick of the pointer, with its test (one a tick, the hook judged the clicks with the place of several ticks before); the place the veil of Windows stored, which nothing read; the frame that tells the thread where the window is, asked for; a test of the thread that waited for ever; an Esc held two seconds asked of the guide, its effect in the game unknown, to fix only if the owner's try fails. Not applied: `Veil::with` renamed (the constructor by a seam is named so in four modules of `src/overlay/`). To `backlog.md`: the log written on the thread of the hook, the tests run on Windows in the CI. Second review, short, of the four commits of the fixes only (owner; Fable 5.2, 10 minutes, about 181,000 tokens, at `660df10f`): nothing high or medium, the pull request can be opened; of its four low remarks, two taken (Esc held two seconds, past the longest delay before a key repeats; a name in a test), two left (the reset of what the hook heard when it is installed again, and the frame asked for when the window moves, which no test holds off Windows).
  - [x] **20c5d1, the veil shown** (no hand test of its own: the click still reaches the game, as today): commits: (1) the archive of 20d2 and of 20c5a, the result of the probe and this plan; (2) the rule, a veil shown only once it is translucent, given up until the next pin otherwise, tested on every system (`src/overlay/layered_veil.rs`, new); (3) the window: found by its title, made translucent and put under the window over the game through `winsafe` (`src/overlay/windows/veil.rs`, new), and drawn by the application (`src/app/overlay_window/veil_viewport.rs`, new), the stand-in of `src/overlay/unsupported.rs` left to macOS. What differed from the plan: the rule was declared for the tests alone in its commit and for Windows with its window, so that each commit passes on every system; the title of the window lives with the rule, which the builder of the window, tested on Linux too, reads; the window is placed over the game as soon as the window over the game opens, hidden, so that a screen of another scale is settled before the pin; the scale of a window became a function both windows share (`viewport_scale`). Grew `src/app/overlay_window.rs` (to 421 lines). To try on the Windows build of the branch, with 20c5d2: the first pin after the launch without a flash, the window of the price not darkened, a pin by a turn of the wheel.
  - [x] **20c5d2, the click taken** (grows `src/overlay/pointer.rs`, 213 lines, and `src/overlay/windows/mouse_hook.rs`, 182): commits: (1) the zone of the veil told to the thread of the pointer with what it watches (`Watched`), and the rule of the buttons the hook takes, a press on the veil and its release, tested on every system (`src/overlay/veil_clicks.rs`, new); (2) the thread kept ticking, the window closed, until the release of a press taken, tested on a fake source; (3) the hook takes them, the game made the foreground window again when the window held the focus (a field edited), and the line of the log of a click on the veil. What differed from the plan: the zone is a variant of what is watched (`Watched::PressesWithVeil`), so that a veil is only ever told with a pinned window; the rule of the hook was declared for the tests alone in its commit and for Windows with the hook, as in 20c5d1; the thread waits 30 seconds at most for a release, and a new hook forgets the release the last one waited for in vain, so that the game never holds a button; the game gets the foreground back from any window of this application that has it, a field edited or not (a focus that couldn't be given back after a click in the window). Grew `src/overlay/pointer.rs` (to 292 lines), `src/overlay/windows/mouse_hook.rs` (to 293), `src/overlay.rs` (553 to 594) and `src/overlay/game_focus.rs` (161 to 188). To try on the Windows build of the branch, the guide coming with 20c5d3: a click of each button on the veil closes the window and does nothing in the game, at its press nor at its release (on an item of the inventory, on the ground); the same while a field of the window is edited, the keys then going to the game; the lines of the log (a press and its release taken).
  - [x] **20c5d3, Esc while pinned, and the notes**: commits: (1) Esc grabbed on Windows as on Linux, never while a field is edited (`EscapeGrab` of `src/hotkey/escape.rs` and `PriceCheckHotkey::follow_escape` widened, `src/hotkey/windows/in_game.rs`), and the comment of `EscapeKey::follow` (`src/hotkey/x11/escape.rs`: Esc given back within about 100 ms once the game is left, not 50); (2) the guide of its hand tests (`docs/tests/windows/overlay-veil.md`: three, and a free one), `specs.md`, [Technical choices](docs/technical-choices.md) and the facts a dependency update must check (`docs/agents.md`). What differed from the plan: what the window asks at each frame is carried out at each change by a rule both systems share (`Asked` in `src/hotkey/escape.rs`, which the thread of Linux kept for itself before), so that a grab that fails on Windows isn't tried again at each frame; a third commit writes the veil shown and hidden to the log on Windows, as on Linux, for the guide (`src/overlay/layered_veil.rs`); Microsoft Learn doesn't list when a key can't be released, nor says that Esc with a modifier held is left alone: written as not tried in [Technical choices](docs/technical-choices.md). Grew `src/hotkey/escape.rs` (168 to 212 lines, its tests included) and `src/hotkey/windows/in_game.rs` (112 to 135). To try on the Windows build of the branch: `docs/tests/windows/overlay-veil.md`, three tests and a free one, which gathers what 20c5d1 and 20c5d2 left to try.
- [x] **20c5e2, the Windows guides brought to the new closing** (planned on Opus 5.6, done on Fable 5.2 in the session of 20c5d, on the owner's go; with 20c5d, in a commit of its own; documentation only): five of the fourteen guides of before 20c5d leaned on a window that stays until a click outside it, which reached the game (the window, its keyboard, the game left, the closing by moving away, the second screen): each now opens, pins and closes the window as the application does, and names the veil where it shows; the others hold. No test is lost, 24 in the main one, where a tap of a touchscreen on the veil and the veil on a screen of another scale are asked for. The main guide loses a note of step 14b3a (the keys typed in a field going to the game, fixed since 14b3b), and `specs.md` its sentence "the owner has no Windows", replaced by what the log of the probe shows of the hotkey. Adds no hand test: two questions to the guide of the second screen.
- [ ] **Release v0.5.0** (model: Opus 5.6): [Releases](docs/releases.md), the security audit first. No refactoring pass before it (owner, 2026-12-24), unsigned as the ones before. Not before 20d2 (owner, 2026-12-24).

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
- **On `main` for v0.5.0**: 20c1 to 20c4 (#352, #353), 1.0d and 1.0e (#354 to #357), 20c5b and 20c5c (#358), 20c5e1 (#359), 20d1 and 20d2 (#360, #361).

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
