# Roadmap

Implementation steps of the features described in [specs.md](specs.md). Each step is delivered in its own pull request, which checks its box.

## Reference

Read only by the steps that need them:

- [Technical choices](docs/technical-choices.md): the libraries, the services and the main designs, with their reasons.
- [Code quality](docs/code-quality.md): the rules of the code (names, functions, types, ownership, modules, patterns, tests, refactoring), read at the start of each step that changes code.
- [Releases](docs/releases.md): how to publish a version, and what its archives hold.
- [Images](docs/images.md): the game images the application may show, and the rules of Grinding Gear Games.
- [poe2scout usage](docs/poe2scout-usage.md): the limits of the price database and the rules the application follows.
- [Trade site usage](docs/trade-site-usage.md): the risk accepted by the owner, the limits and the guardrails.
- [Game data](docs/game-data.md): the stat ids and the modifier tiers, their sources and how they fit together.
- [Code signing](docs/code-signing.md): the options compared, the rules and the form of the SignPath Foundation, and the risks accepted by the owner.
- [Backlog](backlog.md): what is noted and not being done; read when the next work is chosen (steps 20 and 22).
- [Lessons](docs/lessons.md): what working on the project taught, kept for the retrospectives (steps 19 and 23).
- [Roadmap archive](docs/roadmap-archive.md): the detail of the steps done.
- Last refactoring pass: 17e3d, ended at `c527799` (#226, 2026-11-13); the next one reads the code changed since (`refactoring-pass` skill, `~/.claude/skills/refactoring-pass/SKILL.md`).

## Models

Each step to come names the Claude model recommended for its session (owner, 2026-11-10), so that the owner switches with `/model` before starting it; a new step or sub-step gets its model when it is written here. A judgment of the difficulty, not a measure: Fable 5.2 where a quiet mistake costs most (the matching of the game data, the guardrails of the trade site, what installs code on a player's machine); Opus 5.5 for every other step (mock-up, interface, refactoring, release, documentation), never Sonnet 5.5 (owner, 2026-11-15). The subagents (`code-reviewer`, `security-auditor`, `dependency-reviewer`) name no model and run on the model of the session, but a code review, whose model follows what it reads, not the session (owner, 2026-11-12, after the review of 17e3d4b4 and 17e3d4b5, tests alone, took 18 minutes and 271k tokens on Fable 5.2): Opus 5.5 for a pull request of tests alone or of moves alone, also in a session on Fable 5.2, a miss there leaving a weaker guard or a move to look at again, not a bug; Fable 5.2 for critical code (the matching of the game data, the guardrails of the trade site, what installs code on a player's machine); the model of the session otherwise. Claude Code gives `code-reviewer` its model when it launches it, and says it with the cost of the review: one agent, rather than a copy of it per model or a switch of the session by the owner (owner's choice on 2026-11-12); the notes of a review name at their top the model that wrote them. What Opus 5.5 misses that Fable 5.2 would find isn't measured: the line of a step says which model reviewed it. If a step proves harder than its model (a review that keeps finding medium recommendations, a design that doesn't settle), say so and propose to switch.

## Path of Exile 2 1.0

Path of Exile 2 leaves early access with its version 1.0 on 2026-12-11. The modifiers, their tiers and ranges, the trade site data and maybe the format of the copied text can change. After this release (model: Fable 5.2, the game data generated again and their matching checked):

- copy real items again (English and French) and rerun the parser tests;
- check the stat ids, the pseudo stats and the filters of the trade site, and the categories of poe2scout;
- see whether a macOS client comes with 1.0 (none on 2026-11-01: `"mac": false` on Steam for the app 2694490, while Path of Exile 1 has one; the players of a Mac run the Windows client through CrossOver or Whisky). If one does, the price-check hotkey on macOS (left out of step 14a2 by the owner on 2026-11-01): `global-hotkey` (Carbon) and the copy sent with CGEvent through `objc2-core-graphics`, already a dependency of `arboard`, whose functions are safe (`CGEvent::new_keyboard_event`, `set_flags`, `post`, Ctrl read with `CGEventSource::flags_state`); the copy of the game is Ctrl+C there too (`Ctrl + C` on every system in Exiled Exchange 2, which presses Ctrl again on a Mac); the Accessibility permission, needed to send keys, asked at the first Ctrl+D only (`CGPreflightPostEventAccess`, `CGRequestPostEventAccess`);
- check the names of the properties of a waystone (`waystone_properties` in `src/item/labels.rs`; French `Efficacité des Monstres` from Exiled Exchange 2, not seen in a copy yet, but written so by the French trade site on 2026-10-31), the same names among the `properties` of `/fetch` on both trade sites (read for the tooltip of an offer, 13k5c2) and their ids among the `map_filters` of the trade site (`/data/filters`; `map_rare_monsters` is "Monster Rarity" and `map_magic_monsters` "Monster Effectiveness", checked by two searches on 2026-10-31): an unknown name is logged (`ParseWarning::UnknownWaystoneProperty`);
- check the words a Time-Lost jewel writes before its lines (`radius_skills` in `src/item/labels.rs`, English and French): reworded, a line shows them whole, without its tag of the passive skills;
- check the properties of a gem in `/fetch` (`Level` type 5, the quality type 6, `gemSockets`) and the types of its `requirements` (62 to 65; the strength, type 63, not seen yet), read for the tooltip of an offer (13k5d2);
- copy a real answer of `/fetch` with an enchantment and runes (an item with a rune socketed), and test that their lines are read with their kinds, `Enchant` and `Rune`: no test reads `enchantMods` nor `runeMods` (code review of R6, 2026-12-05), and `#[serde(default)]` would swallow a field renamed;
- check the tiers and ranges given by the advanced copy, and generate the game data again (stat ids and modifier tables; the checklist of the section "Generator" of [docs/game-data.md](docs/game-data.md)), then record again the tests on the tables of the game (the `game_tests.rs` files of `src/game_data/modifiers/`, the draw of `random_items.rs` among them; the `tests.rs` files, on tables written by hand, must pass as they are); then decide on the `divisor` of a line without a number, which no table holds (parser review of 17e3, recommendation 14);
- check the bases of the modifiers of the essences and of the alloys (`ESSENCES` and `ALLOYS` in `tools/game-data/src/modifiers/currencies.rs`) against Craft of Exile, poe2db and the trade site, and add the new ones;
- compare the crafts of the game (the crafted modifiers that aren't an alloy's, e.g. the `Motivating` of the owner's sceptre) with the lines of the alloys: crafts have no table, so a line marked crafted from the in-game trade that only an alloy holds is named "Alloy" (`Table::may_hold` in `src/game_data/modifiers/tables.rs`; no case known on 2026-10-31, second code review of 13k3d2); if a craft shares a line and a range with an alloy on a base, name no currency for that line.
- then a refactoring pass (model: Opus 5.5), with the `refactoring-pass` skill, on the code changed since the last pass (the end of the one before 1.0, below): the code that changed for 1.0, what the reports of the first players pointed at (owner, 2026-11-11), and the section Code of [backlog.md](backlog.md).

## Steps

- [x] **0. Mock-ups** (#4)
- [x] **1. Application window** (#5)
- [x] **2. Clipboard watching** (#7)
- [x] **3. Item parser** (#9)
- [x] **4. Interface language** (#10)
- [x] **5. Settings** (#11)
- [x] **6. Title bar** (#12, #13, #14)
- [x] **7. Price data** (#15, #16)
- [x] **8. French item names** (#17)
- [x] **9. Price display** (#18, #19)
- [x] **10. Item stats and filters** (#20, #23, #25, #26)
- [x] **11. Trade site client** (#28)
- [x] **12. Offers display** (#29, #30)
- [x] **13. Estimated prices** (fifty-four pull requests, #31 to #148)
- [x] **14. Overlay POC** (fifteen pull requests, #150 to #165)
- [x] **15. Update notice** (#166)
- [x] **16. Bug report** (#167, #168, #169)
- [x] **17. First release** (#170 to #233; v0.1.0 published on 2026-11-14)
- [x] **18. Donation method** (#234, #236)
- [x] **Urgent fix: the `<<set:…>>` tags in the names of the offers** (#241, v0.1.1): the tooltip of an offer showed the tags the trade site writes before the name of a rare item, taken for font sizes.
- [x] **Urgent fix: the grammar of the names of the offers** (#244, #245, v0.1.2; model: Opus 5.5): the `<<set:…>>` tags of #241 are the forms of the first word of a name (gender, number), which choose its next words, `<if:MS>{ courroucé}<elif:FS>{ courroucée}`, on the French trade site: the choices showed in the tooltip, after a space. Resolved in the name and in the whisper, checked on real answers of `/fetch` (French and English sites). One code review on Opus 5.5, 6 minutes and 49,000 tokens: one medium and four low, all applied. The security audit of the diff (Opus 5.5, 6 minutes, 64,000 tokens) found the reading quadratic on a tag left open (a megabyte in 21 s, from the trade site alone) and a tag closing far away hiding the text between, the price of a whisper: each tag given up at its first unexpected character, and the forms set kept once each (#245; one code review on Opus 5.5, 7 minutes and 61,000 tokens: one high, the forms set again and again still quadratic, and four low, applied but `split_at`, which `clippy.toml` forbids).
- [x] **19. First retrospective** (#237, #238, #240, #243, #247, #248; rust-desktop-template#1 to #9, rust-cli-template#29 to #34, ts-astro-static-website-template#18, #19)
- [ ] **20. More settings** (model: Opus 5.5): no player has asked for anything yet (no issue three days after v0.1.0, and most players are expected with Path of Exile 2 1.0), so in two parts (owner, 2026-11-17): first the settings that need no player report, then the polish of 22a to 22d below, then the pass of 1.0; then the entries of [backlog.md](backlog.md) (Features, Settings) the players ask for.
  - [x] **20a, 20b, the first part** (#249 to #252): closing with the game, the pseudo totals shown or hidden.
- [ ] **21. Automatic updates** (model: Fable 5.2): after the first release, if the application finds its players: the new version downloaded in the background and installed at the next launch, like Discord, with a signature checked before installing anything; Velopack (a real installer for Windows and macOS) or the `self_update` crate (the executable replaced), and Flathub for Linux, whose system updates it; to decide with the installers of the first release. The new version started once the old one has quit: the lock of 22m makes a launch while another runs quit with "already open".
- [ ] **22. Polish** (model: Opus 5.5): the last touches, picked with the owner from [backlog.md](backlog.md): its sections Polish, Edge cases and Waiting on others, and the features of step 22. 22a to 22d come before the pass of 1.0, right after 20b (owner, 2026-11-17: what needs no player report nor the data of 1.0, and surely brings value); each one mock-up first:
  - [x] **22a, the small texts of the item block** (#253)
  - [x] **22b, the uncertain prices** (#254)
  - [x] **22c, the error texts** (#255)
  - [x] **22d, why a line copied from the in-game trade has no tier** (#256)
  - 22e to 22h, the polish that needs neither a player report nor the data of 1.0 either, before a release v0.2.0 (owner, 2026-11-18); each one mock-up first, with a stop for the owner's approval of the mock-up before its code. 22e, the offers listed long ago faded, dropped by the owner on 2026-11-18 after its mock-up.
  - [x] **22f, the name of the orb under the pointer, and the class searched cut by "…"** (#257)
  - [x] **22g, the tier of a waystone searched between a minimum and a maximum** (#258)
  - [x] **22h, one other form of the roll bar** (#259)
  - [x] **22i, the unchecked checkboxes and the min–max fields in soft relief** (#262, #265)
  - 22j to 22m, the entries of [backlog.md](backlog.md) that depend on nothing (no real copy, no data of 1.0, no Windows tester), before the pass of 1.0 (owner, 2026-11-20):
  - [x] **22j, the runs of `main` no longer cancelled, and two checks of the security audit** (#266)
  - [x] **22k, the wait of a refusal of the trade site kept from one launch to the next** (#267)
  - [x] **22l, two modifiers of one type refused in the best reading of a copy from the in-game trade** (#268)
  - [x] **22m, a single Exile Market at once** (#269)
  - [x] **22n, the call to estimate before the search** (#271)
  - 22o and 22p, the last entries of [backlog.md](backlog.md) that depend on nothing, before a release v0.2.2 (owner, 2026-11-22):
  - [x] **22o, the dialog of the system in a module of its own, and the message of kdialog kept as written** (#272)
  - [x] **22p, the guardrails of the trade site kept from one launch to the next and shared by two Exile Market** (#273, #274)
  - 22q to 22s, before a release v0.3.0 and the pass of 1.0 (owner, 2026-11-25), in the order 22r, 22s, 22q (owner, 2026-11-28): the touch of #277, a bug whose cause the probe of its reporter measured, then the first request of a player that the fix of #277 doesn't cover (issue #280), then the three low of the security audit of v0.2.2; the closing by the hotkey over an empty cell (#279) went to [backlog.md](backlog.md), the single tap covering the need of its reporter (owner, 2026-11-26). v0.3.0 goes without a refactoring pass (owner, 2026-11-28): the second one stays after the pass of 1.0, as planned, on the code changed since `c527799`:
  - [x] **The Discord of the community** (outside the repository, set up by the owner on 2026-11-26 to 2026-11-28; its invite in the README, #283)
  - [x] **22r, a single tap outside the window over the game closes it on a Windows touchscreen** (#283)
  - [x] **22q, three cases of the files of the cache that 22p reads** (#288)
  - [x] **22t, the answers of the services cut to what was asked, and the whisper copied on one line** (#289)
  - [x] **22u, the limits of the trade site that couldn't be read, told in the bug report** (#295)
  - 22s, the status of the sellers searched ([issue #280](https://github.com/sylent-dev/rust-exile-market/issues/280)), in three sub-steps:
  - [x] **22s1, the measure, the mock-up and the specifications** (#284)
  - [x] **22s2, the setting Sellers and the status searched** (#285)
  - 22s3, the offers of instant buyout, in two sub-steps:
  - [x] **22s3a, the bolt of an offer of instant buyout** (#286)
  - [x] **22s3b, the band of both tooltips** (#287)
- [x] **Release v0.2.0** (#260, #261; v0.2.0 published on 2026-11-19)
- [x] **Release v0.2.1** (#270; v0.2.1 published on 2026-11-21)
- [x] **Release v0.2.2** (#275; v0.2.2 published on 2026-11-22)
- [x] **Release v0.3.0** (#290; v0.3.0 published on 2026-11-29)
- [ ] **21a, the Windows executable signed** (owner, 2026-11-29; a part of step 21 brought before it, the entry of [backlog.md](backlog.md), Features, moved to [Code signing](docs/code-signing.md)): so that Smart App Control lets the application run and Windows names a publisher, through the SignPath Foundation, free. Its form asks for a reputation that the project doesn't have yet, so the application waits for the post on Reddit after Path of Exile 2 1.0, and Certum stays the fallback (owner, 2026-11-29). Four sub-steps:
  - [x] **21a1, the plan** (#291)
  - [ ] **21a2, the code signing policy and the privacy policy on the site** (model: Opus 5.5; in `sylent-dev/exile-market.sylent.tools`, a session of its own): a page "Code signing policy" (the sentence of SignPath with its two links, the owner in the three roles, each release approved by hand, the build by GitHub Actions from the public repository), a page of the privacy policy (what the application sends to poe2scout, the trade site and GitHub, and the bug report sent by the player), and both linked from the home page and the download page. Before 1.0, since the form asks for them.
  - [ ] **21a3, the application** (model: Opus 5.5; outside the repository, the owner fills in the form): right after the post on Reddit, 2 to 4 days after 1.0. The reputation is filled in then, with the thread, the Discord and the downloads of 1.0. If SignPath refuses, Certum is weighed again with the owner.
  - [ ] **21a4, the signature in `release.yml`** (model: Fable 5.2, what installs code on a player's machine; once SignPath accepts): the product name and version set in the metadata of `exile-market.exe` and enforced by SignPath, its signing request with a timestamp, approved by hand, before the archive is made; one code review on Fable 5.2; the Release workflow run by hand; one test by hand on the owner's laptop (a fresh download, Smart App Control on, the publisher in the properties of the file); the alert explained again in the README and on the download page. Released in the next version.
- [ ] **The refactoring pass before 1.0** (owner, 2026-11-29, brought before 1.0 while SignPath is waited for; `refactoring-pass` skill, `~/.claude/skills/refactoring-pass/SKILL.md`), on the code changed since `c527799`: 61 commits, 98 code files, +8,300 −2,100 lines out of tests. The review (2026-11-29, at `218c97e`): three `code-reviewer` agents by area, guardrails on Fable 5.2 (20 minutes, 299,000 tokens), data and interface on Opus 5.5 (9 and 8 minutes, 193,000 and 267,000 tokens), then the whole code of the zone read again by three forks on Opus 5.5 (1.1 million tokens), notes in `outputs/2026-11-29-<area>-area-review.md` and `-full-read.md`: no bug; one high (three rules of `src/trade/limits.rs` no test would fail on), ten medium, about forty low. All of it, as finely split as needed, back to a state of high quality (owner, 2026-11-29). Each sub-step one pull request, the behavior unchanged after each commit, one `code-reviewer` in the branch mode told it is a refactoring, on the model of the rule above; what the plan leaves out is in [backlog.md](backlog.md), Code. Adds no hand-test guide: R3, R4 and R12 touch code for Windows, which `docs/tests/windows/overlay-window.md` and the guides of the trade site cover before a release.
  - [x] **R1, the rules of the limits pinned first** (#292)
  - [x] **R2, the tests of the guardrails in files of their own** (#293)
  - [x] **R3, the status of a refusal named** (#294)
  - [x] **R4, the words of the limits, and their warnings logged once** (#295)
  - [x] **Release v0.3.1** (#296; v0.3.1 published on 2026-11-30)
  - [x] **R5, the matching of the game data** (#302)
  - [x] **R6, `src/trade/offers.rs` split** (#303)
  - [x] **R7, the fixtures of the tests** (#304)
  - [x] **R8, the state of the threads and of the offers** (#305)
  - [x] **R9, the names of the data** (#306)
  - R10, the rules of the interface written twice, in two sub-steps sharing one pull request and one review, with a stop after the first for the owner's word (owner, 2026-12-06); `is_game_names` for Linux left out (owner, 2026-12-06): the two predicates of the game (`is_game_class`, `is_game_title`) are already written once, and only their wiring differs, on purpose (the hotkey passes the errors of a read on, reads the helper of the window over the game first and logs the class; the watch of the game takes an error for "not the game" and logs nothing), which a shared function would leave outside, generic over its error. Adds no hand test; no file passes 800 lines (`src/ui/item_block.rs`, 782, shrinks; `src/logging.rs`, 272, grows by about ten).
  - [x] **R10a, the stats of the item shown built once** (#307; model: Opus 5.5): commits: the archive of R9 and these lines; one `Stats` built in `src/app/item_view.rs`, read by `ItemView::show`, `search_filters` and `every_filter`, `ItemBlock` given that `&Stats` in place of `LineFacts`, `base_type` and `pseudo_totals` (the base of a waystone read from it), `Stats::show` borrowing it, so that the search reads after the drawing the value drawn, with a test of `ItemBlock` given a `Stats` whose pseudo totals are hidden, the entry of [backlog.md](backlog.md) removed, screenshots of the item block before and after. Differed from the plan: `Stats` gives its item too, so that `ItemBlock::new` takes the stats alone, with the filters and the translator, its field `item` a method reading them (code review); `ShownItem::stats` named `line_stats`, `every_filter` given the `LineStats` alone (code review: two notions named `stats` side by side); the test draws the item block in a frame of egui and compares its texts whole, read by `ui::fixtures::drawn_texts`, which the smoke test reads once a frame; the doc comment of `ItemBlock` written; the screenshots, a ring with its pseudo totals shown and hidden, a waystone in English and in French, a gem, the same to the pixel; `src/ui/item_block.rs` 772 lines.
  - [x] **R10b, the words of the log** (#307; model: Opus 5.5; `scripts/clippy-windows.sh`): commits: "of class", "is the game", "isn't the game" and "(Ctrl" in constants of `src/logging.rs`, written by the six sentences of the hotkey and read by `short_log`, with a test of a line built from them that comes out with "another window"; on Windows, `class_for_log` for the class written twice, and the target read out of `send_copy` (80 lines). Differed from the plan: the premise of the area review was false, a test (`the_log_writes_the_windows_as_the_bug_report_reads_them`) already reading the sources of the hotkey: it now checks that its sentences use the constants and write no class otherwise; two tests of `short_log`, a log of each system written with the constants and compared whole, the Windows test that compared parts removed (code review); the doc of `game_classes`, which named Windows alone (code review); `send_copy` 61 lines, the reading of the modifiers held left in it, since it reads in the order of the events (code review, owner, 2026-12-06); `target` reads the pointer after the preparation, the game measured before it, as before.
  - One code review for R10a and R10b on Opus 5.5, 9 minutes and 141,000 tokens: no change of behavior; one medium, the doc of `game_classes`; seven low: the tests of `short_log` by system, a backlog entry for the choice between "is the game" and "isn't the game" which no test pins (from before the branch), `ShownItem::line_stats`, the method `ItemBlock::item`, the texts of a frame read once by the smoke test, four touches of form, applied and folded into their commits; `held_now` out of `send_copy` left. No second review: names, docs and tests. Adds no hand test.
  - [ ] **R11, the loop of the application** (model: Opus 5.5): `ExileMarketApp::ui` (108 lines) split, the quote drawn during a download a pure `next_quote` with its test; `until_next_minute`, written three times; one helper for the eight clones of the context in `ExileMarketApp::new`.
  - [ ] **R12, the window over the game** (model: Opus 5.5; `scripts/clippy-windows.sh`): `OverlayWindow::show` (130 lines) split into `viewport_builder` and `place`, its `Keys` renamed; the boolean of `Grab::grab` and its log line written twice; `NOTED` cleared in `MouseHook::start`.
  - [ ] **R13, the moves of the interface** (model: Opus 5.5, moves alone): the min–max field and its tooltips out of `src/ui/item_stats/view.rs` (819 lines) into `view/range_field.rs`; `src/ui/game_colors.rs` (rarity, waystone tier, gem level, tier, seller status) and `src/ui/requirements.rs` out of `src/ui/item_block.rs`.
  - [ ] **R14, the helpers shared** (model: Opus 5.5): `widgets::painted`, the paint of a row where the layout places it, written five times; `floored_minimum` in `properties.rs`; `item_rows` reading `offer_price`; `Rates::exalted_per`, read by `value_in` and `Worth::unit_worth`.
  - [ ] **R15, the long functions of the interface** (model: Opus 5.5): `tags_line`; `OffersBlock::list`; `PriceCheckHotkey::start`; the line of the keyboard in the status bar no longer chosen by the order of the calls.
  - [ ] **R16, the types and the names of the interface** (model: Opus 5.5): a `Filtering` in place of `Stat::is_unsearchable` and `Stat::filter` set together; the boolean parameters `state_of`, `copied_again`, `follow_view`; the names (`targets`, `off`, `told`, `rounded`, two tests named alike, `single_instance::on`, `band::Kind`); `format_with` in `src/i18n.rs` and the missing doc comments of the area. The "10 seconds" and the "10 more offers" of the docs of `src/offers_state.rs`, written beside the constants that hold them (review of R4). Then the end of the pass recorded in Reference.
- [ ] **23. Second retrospective** (model: Opus 5.5): much later, after the polish and the players' reports (owner, 2026-11-17), the same sorting on the lessons written since the first one, with the players' reports as well (the automatic updates and the installers of step 21 above all, for the template).
- [ ] **24. Price fallback** (model: Fable 5.2): a plan B, after the polish, for when poe2scout can't be reached: the price of a currency or a unique from the trade site (its currency exchange, or the median of its cheapest offers), on a click only, with a search block of its own in the price block; the cached prices stay shown with their age until then. Within the [Trade site usage](docs/trade-site-usage.md) guardrails: never when an item is copied, never in the background, never a local copy of poe2scout (poe2scout reads the currency exchange API of Grinding Gear Games and the trade site from one server; every player doing it would be far more requests). Mock-up first.
- [ ] **25. Responsive layout and price history** (model: Opus 5.5): at the very end, after the price fallback (owner's choice on 2026-10-31): wireframes then mock-up of the medium and wide layouts with the visual style, then these layouts in the application, with the 7-day history chart in the wide layout.
