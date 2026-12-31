# Backlog

What is noted and not being done, read when the next work is chosen (steps 20 and 22 of [roadmap.md](roadmap.md)), not at every session. An item that is picked leaves this file for the roadmap.

One entry, 40 words at most: what a player or the code loses, the lead, what it waits for, its date. The long text of the entries of before 2026-12-27 (measures, leads, names in the code) is in Git: `git show 38bf9730:backlog.md`, to read before starting one.

## Polish

- **The list of the hotkey keys covers its own button** in the lowest window (2026-12-25, medium): a second click picks keys instead of closing the list. Open it above when there is no room under; about 15 lines, mock-up first.
- **Corners rounded on Windows 11, square on Linux** (owner, 2026-12-24): which one do they want? Square ones take the `dwm` feature of `winsafe`; a rounded veil would leave the corners of the game undarkened.
- **The field of a DPS can be one under the DPS beside it** (2026-12-18): 57.6 shows 58, with 57 in its field. Round both down, or give the tooltip its decimal; mock-up first.
- **A percent written two ways in English** (2026-12-26): "90 %" for the share of a filter, "20%" everywhere else. The owner's choice; three messages.
- **The keyboard focus doesn't show** on an unchecked box or radio (2026-11-20), the chevron of more offers, the block that starts the search and the buttons of an offer's tooltip (2026-12-27). For the players who use Tab; mock-up first.
- **Motion when the system asks for reduced motion** (2026-12-28): the icons and pills still move, only the mock-up stops. egui 0.38 doesn't tell it: read it on each system, then animate in no time.
- **A more discreet bug icon** once the issues are fewer (owner, 2026-11-04): fainter, or moved to the settings.
- **"Copy the log" as "Copy the report"** in the bug report, ready to paste into the Discord, open since v0.3.0.

## Edge cases

### The window over the game

- **A crash on Windows, likely when the computer wakes** (2026-12-24, one log of v0.2.2): eframe panics on a lost graphics context, still in 0.38.1. Reproduce it on Windows (sleep, then Win+Ctrl+Shift+B), then open an issue upstream.
- **Events without their instant** (2026-12-26): a click that pins and a hotkey read in the same frame are taken in the wrong order, and the grace of 300 ms may last 500. An `Instant` in both events; about 40 lines.
- **The window that grows under a still cursor still closes** (2026-12-20) when the offers arrive during the grace. Play the last place of the pointer again when the window changes size.
- **The veil over the main window** on a single screen, or over any other window on Windows (2026-12-24, never tried): it may darken it and take its first click.
- **A frozen interface keeps Esc and the hotkey** on Windows, and the veil on X11, until it is killed (2026-12-25). No safe way is known to release a key from another thread.
- **A keyboard layout changed while a key is grabbed** leaves its old keycode taken on Linux, its hotkey still firing, until the application quits (tried 2026-12-29). Waits for `global-hotkey` ([#246](https://github.com/tauri-apps/global-hotkey/issues/246)); else our own grabs.
- **The hotkey said listened to with nothing grabbed** on Linux, when `global-hotkey` can't reach the X server at its start: its thread ends, `register` answers `Ok` (tried 2026-12-29). Waits for it ([#247](https://github.com/tauri-apps/global-hotkey/issues/247)); else ask the X server after a grab.
- **The mouse hook of Windows, dropped without an error** when it answers too slowly (2026-11-29): the window no longer closes on a click. Time it, and write its log from another thread.
- **The title of a frozen window may block its reader** on Windows (2026-11-19): the window over the game would stay open after Alt+Tab. A small probe settles it.
- **Two quick presses search the older item** (2026-12-16), and the one wanted waits 10 seconds. The search should follow the check the overlay makes; about 15 lines.
- **The copy sent without checking that the game is in front** (security, 2026-11-10): Ctrl+D right after an Alt+Tab may send Ctrl+C to a terminal. Send nothing when it isn't the game.
- **Desktops other than KDE, never tried** (2026-11-10): GNOME, gamescope, Alt+Tab under Wayland, and the veil without a compositor, maybe opaque black. Waits for a player's report.

### The copies and their tiers

- **English lines of a French copy keep "— Unscalable Value"** (owner's log, 2026-12-19): their stat isn't found. Leave out the markers of both languages; three lines and a test, critical code.
- **The French notables written in English** in the data (`Attribue Parangon`, step 13k2e2): the line finds no stat. Take their names from the French trade site.
- **The stat of a line picked by the category of the item**, as Exiled Exchange 2 does since 1.0 (2026-12-21): fewer ids searched, the right keystone. Large, critical; first measure how many lines would change.
- **The rarity of an armour piece searched with the stat of a waystone too** (2026-12-24): the right offers, but a heavier search. Leave that id out of the other items.
- **Some twenty lines of 1.0 on the wrong better side** (2026-12-23): damage taken, times where less is better. Measure the candidate words first.
- **A fixed value beside one that rolls** (2026-12-23) reads `T3 8–12` from one copy, `T3 8–12 · 5` from the other. The owner's choice, the fixed value written in both being the advice; about 20 lines.
- **The ranges of the implicits aren't in the game data** (2026-11-11): a total that adds one up never compares an item of the in-game trade. Needs a source for the generator.
- **An empty field of a total the base takes from** (2026-12-19) counts as comparing the item. No such base is known; a search on the trade site settles it.

The next ones are about the copies of the in-game trade, which name no modifier:

- **A value two tiers hold** takes the worst, shown as sure (2026-11-11; 683 of 234,411 lines of the draw). Show both ("T4/T5") or none: the owner's choice, mock-up first.
- **Two modifiers of one affix that hold a line with other ranges** (2026-11-11): the first of the file is shown as sure, for two lords, or a lord or an alloy against an ordinary modifier. Measure on the draw first.
- **The hybrids of an alloy in doubt at every level** (2026-12-24), now that a crafted line may pass the level of the item. About 50 lines, once the draw has crafted lines.
- **An essence that is also an ordinary tier** (`+2 to Level of all Spell Skills` of a wand, step 13k3d1) shows the ordinary one. The ordinary, none or both: the owner's choice, after a real copy.
- **Two modifiers of one group**, which the game never puts on one item, may be added up (2026-12-23). No wrong tier found; measure the pairs first.
- **A hybrid whose lines are apart** is never read as one modifier (2026-11-11): no tier, or the other reading shown as sure. No real copy seen.
- **A fractured line and another of its stat** both stay without tier (2026-11-21), though only the pure modifier fits the first. Measure on the draw first.
- **A tier among several for a sanctified item** ("T5–T6"), which shows none (owner, 2026-11-11). Check the rule of the game first, then the mock-up.
- **The field of a line of unknown affix has no bounds** (step 13k2e3c2), though the tables of both affixes are known. Mock-up first.

### The trade site and the prices

- **A currency a patch adds is out of the Market tab** (2026-12-29) until `tools/exchange-icons` runs and a version ships, even priced by poe2scout. List it under its English name, without icon nor category; about 20 lines, the search first.
- **A wrong price of poe2scout shows without a warning** (2026-12-30): 47 currencies exchanged by 10 units or more stood at twice their usual price. First measure which are errors, a true rise looking the same; then the mock-up.
- **No price between two leagues** (2026-12-10): for two or three days around 1.0, poe2scout marked none current. Show the permanent leagues (five lines), read the leagues of the trade site, or leave it: the owner's choice, before the next league.
- **The sleep of the computer and the limits** (2026-11-22, medium): the requests sent before it are counted as more recent. First check on Linux that `Instant` stops; critical code.
- **The line a refused search names isn't told to the player** (2026-12-14). Mock-up first.
- **The tooltip of an offer tells its corruption alone** (owner, 2026-12-28): a sanctified or mirrored unique looks like any other. Read both states in the answer of the trade site and write them beside "Corrupted"; mock-up first.
- **What the site answers to an id or an option it doesn't list** (2026-12-14): two searches, on the owner's go.
- **A list of stats cut short** would leave most lines unsearchable for a day (2026-12-14, never seen). Believe a list only when it holds most of the ids.
- **The eleven pseudo ids (totals, unrevealed modifiers, open places) are never checked** against the list of the site (2026-12-15): one renumbered has the whole search refused.
- **A crafted modifier in the sum of a stat** isn't measured (2026-12-27): if the site adds it up, a maximum typed on the ordinary line of the same stat rules the item out. One search (owner's go), then 15 lines.

### Security, low

- **Outside texts written to the log as they are** (2026-11-29): a line break may close the code block of the bug report. Pass them through `logging::plain`: the offers, the names, the JSON errors, poe2scout.
- **The summary of a bug report has no bound** (2026-11-30): a very long league name could pass the limit of the address. Cut it, with a test of the worst case.
- **Files opened without the check of a plain file** (2026-11-29): the lock of the single instance, the log read by the bug report, `window.ron`.
- **`tools/exchange-icons` trusts the address of an image** (2026-11-29): refuse one without a leading `/`, HTTPS only.
- **A forged number of hundreds of digits is read as it is** (2026-12-27): a total may go without its minimum and still count as comparing the item. Bound the numbers where they are read (`StatLine::parse`, `game_data/lines.rs`), critical code.
- **Very long texts, never timed** (2026-11-29): 100 MB in the clipboard, a seller's name of several MiB. Measure before any fix.

## Waiting on others

### A copy from the game (step 1.0b2)

Each one replaces a guess of the parser or of a test:

- an armour piece with a defence above 1,000: `1,234` may be read as 1;
- a priced item in French, for the label of its note;
- Kalandra's Touch in English;
- an item of defence quality in French, for the name of its catalyst;
- a ring or an amulet under a catalyst whose implicit is beyond its range;
- a forgemarked item, new in 1.0;
- a modifier only an essence adds (`of the Essence`), copied both ways;
- from the in-game trade: a desecrated modifier not revealed yet; a corrupted item with an enhancement; a value above the level of the item; a line that adds up two modifiers, one desecrated (a maul) or crafted (`+3 to Level of all Spell Skills` of a wand).

### The next run of the generator

- **The `Runeforged Array Buckler`**, unknown to Exiled Exchange 2 (2026-12-23): no category, no tier.
- **A suffix of Ulaman on the shields**, which RePoE doesn't translate (2026-12-23): its two lines find no tier. No text borrowed from another stat (owner).
- **The uniques poe2scout still writes as before 1.0** (2026-12-23): 19 of about 1,900 lines get no roll. Count again.
- **A French line two English stats write** may take the place of another (2026-11-12). No modifier had both then; check on the data of 1.0.
- **Two affixes of one text that are two stats** (2026-12-27): added up, they would rule their item out. A script found none in the data of 1.0; the generator should stop on a new one: 60 to 80 lines.
- **An essence or an alloy whose tags are all at 0** is left out in silence (2026-12-26): stop the generator; about 5 lines, critical code.

### A player, a machine or a version

- **A real refusal of the trade site** (2026-11-20): copy its headers from a log into the tests of the limits, written by hand today.
- **A second screen of another scale on Windows** (2026-11-02): [its guide](docs/tests/windows/second-screen.md), then a fix if the window jumps.
- **The category of the tower shields**, never sent to the trade site (2026-12-23): search one without its base.
- **`global-hotkey` leaves a released or half-refused key taken under X11** (2026-12-29): its requests stay unsent. Its pull request [#197](https://github.com/tauri-apps/global-hotkey/pull/197) fixes both, tried and told there; once released, the double release of `system_hotkeys.rs` may go.
- **Archives that prove their origin** (security, 2026-11-10): immutable releases, `attest-build-provenance`, and the owner's approval before the publication.
- **The certificates of the system** rather than built-in ones (2026-11-10): with step 21.
- **The three exceptions of `zbus` in `deny.toml`** (2026-12-29): crates merged into `zbus` 6, without a flaw, on Linux for the screen readers. Remove them once eframe brings `zbus` 6 ([AccessKit #881](https://github.com/AccessKit/accesskit/issues/881)).

## Code

- **The rules of the filters live in the interface** (2026-12-26): about 3,000 lines of `src/ui/item_stats` to move, a step of its own.
- **Rules tested on the real stats of the game** (2026-12-17, medium): a change of the data can fail them, in fourteen test files. Give the search its stats; critical code, on a hot path.
- **A base unknown to the game data isn't in the log** (2026-12-13): useful after each patch; a few lines.
- **The worst copy timed by a kept test** (2026-11-14): 534 ms by hand on 2026-12-25, asked again by every audit.
- **`global-hotkey` 0.10** (2026-11-24): by hand, two files, then the guides of the hotkey. Not before a need.
- **Linux and Windows told in 49 `cfg`** (2026-11-17): one, set by `build.rs`.
- **Eight threads that send, then wake the application** (2026-11-13): one `Listener` in `src/worker.rs`.
- **The refusal shared by the two threads of the trade site has no test** (2026-11-29): one function that starts both, tested with fakes.
- **One enum for the answers of a search and of more offers** (2026-12-05): pairs that can't happen are handled by hand. One commit.
- **`splits`, four nested loops** (2026-11-12): critical code, two reviews; when `split_lines.rs` next changes.
- **The marker before every copy under Linux** (2026-12-31): Exiled Exchange 2 writes its own whatever the clipboard holds, for a bug of Proton 10 and later (awakened-poe-trade, issue 1846); ours only over an item. Read the issue first.
- **A frame of the main window minimized may come 100 ms late** (2026-12-31): eframe 0.38.1 spaces the frames of a window that doesn't show (`INVISIBLE_WINDOW_REPAINT_INTERVAL` in its source); the window over the game would open that much later. Measure it.
- **The test of a panic of the clipboard thread takes 5 seconds** (2026-12-31): the thread is held in its last wake-up while `Worker::receive` waits for it. Hold it otherwise.
- **Files near the size where one is split**: `item_stats/model.rs` (765 lines), `settings.rs` (713), `ui/widgets.rs` (691), `stat_filters.rs` (687). Before they grow.

With the next change of their files, small findings of the reviews:

- **The guardrails** (2026-11-29): the versioned cache files put together four times, the cache folder read two ways, the cut at `FETCH_SIZE` made twice.
- **The data** (2026-12-26): a meaningless state of `Doubts::other_room`, a rounding written twice in `stat_filters.rs`, `Item::defences()` read again at each call, `Fit::of` taking a pair, the tests of `quality.rs` and `weapon.rs` to move.
- **The interface** (2026-12-26): icons placed two ways, small text blocks repeated, choice pills by index, `Magic | Rare` written four times, the notes as one `Row::Note`, one fixture for the stats of the tests.
- **The desktop** (2026-12-26): `Activation::back_to_game` as a return value, the nine macOS attributes of `src/hotkey.rs`, the three booleans of `KeyboardOwner`, the two fields of the update bubble as one state.

## Process

- **The tests run on Windows in the CI** (2026-12-25): only Clippy does. One run of the whole suite tells how many fail there and the minutes it costs.
- **An accepted advisory that gets a fix is told by nothing** (2026-12-29): the Advisories workflow stays green, Dependabot is silent on an indirect crate. Lead: `cargo audit` in that workflow, which names the fixed versions.
- **The macOS builds wait for a runner** (2026-12-29): GitHub gave none for 15 minutes a try, seven tries and 1 h 50 for v0.6.2. Lead to measure: one macOS job for both targets, or another runner label.
- **A red run of `main` hidden by the documentation commit after it** (2026-11-20): decided at step 23.

## Features

- **The player's regular expressions for the stash search** (owner, 2026-12-31): streamers share some that find the tablets worth selling. Four or five, set in the main window, shown with the market over the game (a tab, or above its search).
- **The modifiers of a waystone checked at first** (owner, 2026-12-31): asked with the tablets (step 28), which come first. Its six modifiers may leave no offer: its properties alone, maybe. After step 28.
- **The 7 days of a unique, with its offers of each day** (owner, 2026-12-29): fewer offers and a rising price hint that it sells, its sales being unknown. Already downloaded; unfolded like a currency, mock-up first, after v0.7.0.
- **Favorite currencies in the market** (owner, 2026-12-28): Popular holds three orbs, the same for everyone. A star would add the player's own, saved in the settings; once players ask, mock-up first.
- **A stash tab of waystones or tablets sorted by what they bring** (owner's friend, 2026-12-28, after v0.7.0): each copy joins a list, sorted by property or affix, no request. Prices later, by group, on a click; a guardrail.
- **A shorter wait between two searches** (owner, 2026-12-26, after v0.7.0): 10 seconds fixed, where the site allows 5 searches in 10 seconds. First read how Exiled Exchange 2 paces its own; a guardrail, critical code.
- **The offers sorted by a column** (a player, 2026-12-19): the currency, the date. Sorting those shown costs no request, a new search does. Two sub-steps, mock-up first.
- **↓, ↑ and Enter in the Market tab of the main window** (2026-12-31): the search of the market over the game has them (26e4), the tab none. The same rows; mock-up first.
- **The filters without a bar set with the mouse** (2026-12-26): the totals, the DPS and the defences. Their number dragged sideways, maybe; after step 27.
- **An exact number of open affixes, or none** (2026-12-25): when a player asks.
- **The hotkey on an empty cell closes the window** ([issue #279](https://github.com/sylent-dev/rust-exile-market/issues/279), 2026-11-25): maybe settled by the closing by moving away; ask the reporter, v0.5.0 being out.
- **The price of a skill gem with nothing to copy** (owner, 2026-12-23): first see whether the game copies a skill at the Verisium stone.
- **The Assassin Coins** (owner, 2026-12-21, left out): a new kind of item, with no category on the trade site. Needs a real copy.
- **The macOS client of the game** (owner, 2026-12-13, on standby): the hotkey, the window over the game and Close with the game are to build. Needs a Mac.
- **Any key for the hotkey** ("Other…", owner, 2026-11-04): if players ask; its mock-up exists (sections 14c3b and 14c3b2).
- **The ideas of PoE Overlay II** (owner, 2026-11-12): a session that compares its features with ours. Never its code, nor its name in the interface.
