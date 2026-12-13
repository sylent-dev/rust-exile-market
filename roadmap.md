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
- Last refactoring pass: the pass before 1.0 (R1 to R16), ended at `1fc7af4` (#313, 2026-12-09); the next one reads the code changed since that commit (`refactoring-pass` skill, `~/.claude/skills/refactoring-pass/SKILL.md`). The pass before, 17e3d, ended at `c527799` (#226, 2026-11-13).

## Models

Each step to come names the Claude model recommended for its session (owner, 2026-11-10), so that the owner switches with `/model` before starting it; a new step or sub-step gets its model when it is written here. A judgment of the difficulty, not a measure: Fable 5.2 where a quiet mistake costs most (the matching of the game data, the guardrails of the trade site, what installs code on a player's machine); Opus 5.5 for every other step (mock-up, interface, refactoring, release, documentation), never Sonnet 5.5 (owner, 2026-11-15). The subagents (`code-reviewer`, `security-auditor`, `dependency-reviewer`) name no model and run on the model of the session, but a code review, whose model follows what it reads, not the session (owner, 2026-11-12, after the review of 17e3d4b4 and 17e3d4b5, tests alone, took 18 minutes and 271k tokens on Fable 5.2): Opus 5.5 for a pull request of tests alone or of moves alone, also in a session on Fable 5.2, a miss there leaving a weaker guard or a move to look at again, not a bug; Fable 5.2 for critical code (the matching of the game data, the guardrails of the trade site, what installs code on a player's machine); the model of the session otherwise. Claude Code gives `code-reviewer` its model when it launches it, and says it with the cost of the review: one agent, rather than a copy of it per model or a switch of the session by the owner (owner's choice on 2026-11-12); the notes of a review name at their top the model that wrote them. What Opus 5.5 misses that Fable 5.2 would find isn't measured: the line of a step says which model reviewed it. If a step proves harder than its model (a review that keeps finding medium recommendations, a design that doesn't settle), say so and propose to switch.

## Path of Exile 2 1.0

Path of Exile 2 leaves early access with its version 1.0 on 2026-12-11. The modifiers, their tiers and ranges, the trade site data and maybe the format of the copied text can change. The pass is split by what each part waits for (owner, 2026-12-10): the game alone, then the trade site and poe2scout serving the league of 1.0, then the data of Exiled Exchange 2 and of the RePoE fork, which follow a patch by hours or days. Each sub-step is one pull request, its fixes one commit per cause; a sub-step that finds more than its commits splits again (1.0b2…). Whether the release v0.4.0 waits for 1.0d and 1.0e is decided with the owner after 1.0b1, on its measure: without them, it brings the refactoring pass and the fixes of 1.0b and 1.0c, and the data of 1.0 follow in a version of their own.

- [x] **1.0a, the plan** (#315)
- [x] **1.0b1, the copies of the league of 1.0** (#322)
- [ ] **1.0b2, the copies of the stash and of the in-game trade** (model: Fable 5.2; when the owner copies them, which blocks neither 1.0c nor 1.0d): what the league hadn't given yet on 2026-12-13, copied into `inputs/`, English and French: a waystone, a tablet, a Time-Lost jewel, a gem, a currency, a flask, one item from the in-game trade, and the copies [backlog.md](backlog.md) waits for (Waiting on others) when met. Covers:
  - check the names of the properties of a waystone (`waystone_properties` in `src/item/labels.rs`; French `Efficacité des Monstres` from Exiled Exchange 2, not seen in a copy yet, but written so by the French trade site on 2026-10-31): an unknown name is logged (`ParseWarning::UnknownWaystoneProperty`);
  - check the words a Time-Lost jewel writes before its lines (`radius_skills` in `src/item/labels.rs`, English and French): reworded, a line shows them whole, without its tag of the passive skills;
  - the format of a copy from the in-game trade, without headers.

  Commits: the copies kept as test items with their tests; one fix per cause found, two at most. One code review, on Fable 5.2 when the parser changes. Adds no hand test; about 10 minutes of copies in the game for the owner.
- [ ] **1.0c, the trade site and poe2scout after 1.0** (model: Fable 5.2, the guardrails of the trade site; once both serve the league of 1.0): what the application reads from them compared with what it expects, the requests sent with the User-Agent of the application, spaced within the limits of [Trade site usage](docs/trade-site-usage.md). Covers:
  - check the stat ids, the pseudo stats and the filters of the trade site, and the categories of poe2scout;
  - the names of the properties of a waystone among the `properties` of `/fetch` on both trade sites (read for the tooltip of an offer, 13k5c2) and their ids among the `map_filters` of the trade site (`/data/filters`; `map_rare_monsters` is "Monster Rarity" and `map_magic_monsters` "Monster Effectiveness", checked by two searches on 2026-10-31);
  - check the properties of a gem in `/fetch` (`Level` type 5, the quality type 6, `gemSockets`) and the types of its `requirements` (62 to 65; the strength, type 63, not seen yet), read for the tooltip of an offer (13k5d2);
  - copy a real answer of `/fetch` with an enchantment and runes (an item with a rune socketed), and test that their lines are read with their kinds, `Enchant` and `Rune`: no test reads `enchantMods` nor `runeMods` (code review of R6, 2026-12-05), and `#[serde(default)]` would swallow a field renamed.

  Commits: the real answers of `/fetch` kept as test data, with the tests of `enchantMods`, `runeMods` and of the properties of a gem and of a waystone; one fix per cause found, two at most; the checks written in [Game data](docs/game-data.md) and [Trade site usage](docs/trade-site-usage.md). One code review on Fable 5.2 when code changes. Leaves out the generated data (1.0d). Adds no hand test.
- [ ] **1.0d, the game data generated again** (model: Fable 5.2; once Exiled Exchange 2 and the RePoE fork have a commit for 1.0, `NOTICE.md` naming the version of the game RePoE exported): the checklist of the section "Generator" of [Game data](docs/game-data.md). Covers:
  - check the tiers and ranges given by the advanced copy (the copies of 1.0b1), and generate the game data again (stat ids and modifier tables), then record again the tests on the tables of the game (the `game_tests.rs` files of `src/game_data/modifiers/`, the draw of `random_items.rs` among them; the `tests.rs` files, on tables written by hand, must pass as they are).
  - what 1.0b1 found (2026-12-13): the two tests that record how far the data of before 1.0 are behind, to record again (`the_tables_of_before_1_0_are_behind_the_copies_of_1_0`, every tier then found, and `UNKNOWN_LINES` in `src/game_data/lines/tests.rs`, emptied of its lines of 1.0); the traps, a class new with 1.0 that has no category (`Category` in `src/game_data/bases.rs`, with its id on the trade site); the lines the French client writes in English (`50% increased Broken Stance Magnitude`), to see in the French data of Exiled Exchange 2 before deciding whether a line unknown in French is tried in English; the delay of a trap (`Le délai de Réarmement des Pièges est de 4 secondes`), which the trade site doesn't know either.

  Commits: each case the generator stops on, decided with the owner, in the generator and in [Game data](docs/game-data.md); the data generated again, with `NOTICE.md` and `report.md`; the `game_tests.rs` files and the counts of the draw recorded again; the tiers of the copies of 1.0b checked against the new tables. More than one case to decide makes the cases 1.0d1 and the data 1.0d2. One code review on Fable 5.2. Leaves out the currencies and the crafts (1.0e). Adds no hand test.
- [ ] **1.0e, the currencies and the crafts** (model: Fable 5.2; after 1.0d, on the diff of `report.md`). Covers:
  - check the bases of the modifiers of the essences and of the alloys (`ESSENCES` and `ALLOYS` in `tools/game-data/src/modifiers/currencies.rs`) against Craft of Exile, poe2db and the trade site, and add the new ones;
  - compare the crafts of the game (the crafted modifiers that aren't an alloy's, e.g. the `Motivating` of the owner's sceptre) with the lines of the alloys: crafts have no table, so a line marked crafted from the in-game trade that only an alloy holds is named "Alloy" (`Table::may_hold` in `src/game_data/modifiers/tables.rs`; no case known on 2026-10-31, second code review of 13k3d2); if a craft shares a line and a range with an alloy on a base, name no currency for that line;
  - decide on the `divisor` of a line without a number, which no table holds (parser review of 17e3, recommendation 14).

  Commits: the new essences and alloys, their bases checked; the crafts compared with the alloys, a fix only for a craft sharing a line and a range with an alloy; the decision on the `divisor`, written in [Game data](docs/game-data.md). One code review on Fable 5.2. Adds no hand test.

Then a refactoring pass (model: Opus 5.5), with the `refactoring-pass` skill, on the code changed since the last pass (Reference): the code that changed for 1.0, what the reports of the first players pointed at (owner, 2026-11-11), and the section Code of [backlog.md](backlog.md). It comes after the release v0.4.0, whose players' reports it reads (2026-12-10).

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
  - [x] **22v, the item level in the rows of the offers** (#314)
  - 22x and 22w, asked by the owner while playing the league of 1.0 (2026-12-13): 22x before the release v0.4.0 (owner, 2026-12-13), which then shows the estimate of an armour piece bettered; after 1.0d, its rules being measured on the bases and the lines of the data of 1.0 (Claude Code's advice); 22w after the release, a comfort of the list that the data of 1.0 shouldn't wait on (Claude Code's advice, the owner's to change):
  - [ ] **22x, the defences of an armour piece searched** (model: Opus 5.5 for the measure and the mock-up, Fable 5.2 for the code, the lines a defence counts being a matching of the game data; owner, 2026-12-13): for an armour piece or a shield, a group of filters of its defences under the group **Item**, as **Weapon** for a weapon: the armour, the evasion, the energy shield, and the block of a shield, each with its minimum alone filled, at 90 % of its value rounded down as a DPS, the maximum left empty (owner, 2026-12-13: a maximum would leave out the offers better than the item). Today the defences are read and shown in the item block, never searched: an armour piece is compared by its lines alone, though two pieces reach one total by different lines (the base, the quality, the runes, a hybrid). First the measure on the trade site, within the limits of [Trade site usage](docs/trade-site-usage.md): the ids of these filters in its `/data/filters` (the DPS are `pdps` and `edps` among its `equipment_filters`), and whether it compares a defence at the quality of the item or at the maximum quality (two searches around an item of a known quality), which decides the value sent. Then the mock-up, with a stop for the owner's choice before the code: the group and its name, "Armour" being one of its defences too. Then the code, its rules measured on the test items before they are decided (the armour pieces that gain an estimate, the estimates that move): a defence checked at first when it compares the item, as a DPS (`dps_filters` in `src/ui/item_stats/properties.rs`), and the lines it counts unchecked, as those of a DPS (`specs.md`, Stat filters), or the search would filter twice. Its split (the measure, the mock-up and `specs.md`, then the code) is proposed at its start; it would grow `src/trade/query.rs` (422 lines, `Property` and its ids) and `src/ui/item_stats/properties.rs` (347) by about sixty lines, tests aside. One code review on Fable 5.2; no hand test expected.
  - [ ] **22w, the offers listed by rarity** (model: Opus 5.5; owner, 2026-12-13, while playing the league of 1.0): the offers of a normal, magic or rare item listed by rarity, white, blue or yellow. Today the three come mixed: the search asks the trade site for any item of the base that isn't unique (`RarityFilter::NotUnique` in `src/trade/query.rs`, the option `nonunique` of its filter `rarity`), and the row of an offer doesn't tell its rarity, which only the color of the name in its tooltip does (`specs.md`, List of offers). Mock-up first, with a stop for the owner's choice before the code, three leads side by side: a filter **Rarity** in the group **Item** of the filters (any, normal, magic or rare), one search for the rarity chosen; the list in three parts, the cheapest offers of each rarity, which takes three searches where there is one today, to weigh against the limits of [Trade site usage](docs/trade-site-usage.md); the rarity of each offer told in its row, the search left as it is, which costs no request. To decide with them: the rarity searched at first (any, as today, or that of the copied item), and whether the estimate follows it, a white base being bought to craft on and a rare for its modifiers. The options of the trade site for one rarity are read in its `/data/filters` first. Its split (the mock-up and `specs.md`, then the code) is proposed at its start; it would grow `src/trade/query.rs` (422 lines) and `src/ui/item_stats/properties.rs` (347) for a filter, `src/ui/offers_block/rows.rs` (741) for the rows. One code review on Opus 5.5; no hand test expected.
- [x] **Release v0.2.0** (#260, #261; v0.2.0 published on 2026-11-19)
- [x] **Release v0.2.1** (#270; v0.2.1 published on 2026-11-21)
- [x] **Release v0.2.2** (#275; v0.2.2 published on 2026-11-22)
- [x] **Release v0.3.0** (#290; v0.3.0 published on 2026-11-29)
- [ ] **21a, the Windows executable signed** (owner, 2026-11-29; a part of step 21 brought before it, the entry of [backlog.md](backlog.md), Features, moved to [Code signing](docs/code-signing.md)): so that Smart App Control lets the application run and Windows names a publisher, through the SignPath Foundation, free. Its form asks for a reputation that the project doesn't have yet, so the application waits for the post on Reddit after Path of Exile 2 1.0, and Certum stays the fallback (owner, 2026-11-29). Four sub-steps:
  - [x] **21a1, the plan** (#291)
  - [x] **21a2, the code signing policy and the privacy policy on the site** (sylent-dev/exile-market.sylent.tools#46)
  - [ ] **21a3, the application** (model: Opus 5.5; outside the repository, the owner fills in the form): right after the post on Reddit, 2 to 4 days after 1.0. The reputation is filled in then, with the thread, the Discord and the downloads of 1.0. If SignPath refuses, Certum is weighed again with the owner.
  - [ ] **21a4, the signature in `release.yml`** (model: Fable 5.2, what installs code on a player's machine; once SignPath accepts): the product name and version set in the metadata of `exile-market.exe` and enforced by SignPath, its signing request with a timestamp, approved by hand, before the archive is made; one code review on Fable 5.2; the Release workflow run by hand; one test by hand on the owner's laptop (a fresh download, Smart App Control on, the publisher in the properties of the file); the alert explained again in the README and on the download page. Released as v0.4.1, the signature alone (owner, 2026-12-09).
- [x] **The refactoring pass before 1.0** (R1 to R16, #292 to #313, and the release v0.3.1, #296; ended at `1fc7af4`, 2026-12-09)
- [ ] **Release v0.4.0** (model: Opus 5.5; owner, 2026-12-09): after the pass of Path of Exile 2 1.0 (section above; whether it waits for 1.0d and 1.0e is decided after 1.0b) and after 22x (owner, 2026-12-13), unsigned: the data of 1.0, the defences of an armour piece searched (22x) and the refactoring pass before 1.0, following [Releases](docs/releases.md); the security audit first; the main hand-test guides run again before the tag (Linux, and Windows on the owner's laptop), the pass having touched 123 files since v0.3.1; "alpha" in place of "pre-alpha" in `README.md` and in its notes (owner, 2026-12-09: complete for what it promises, bugs still possible; "beta" too early, without the signature nor the automatic updates), the notes of the past versions left as they are, the application writing it nowhere. The paragraph of the macOS archives of its notes, copied from one version to the next, written again as in `README.md` (the macOS client of 1.0, not tried yet). Then the post on Reddit with it, then 21a3, and the signature of 21a4 as v0.4.1.
- [ ] **23. Second retrospective** (model: Opus 5.5): much later, after the polish and the players' reports (owner, 2026-11-17), the same sorting on the lessons written since the first one, with the players' reports as well (the automatic updates and the installers of step 21 above all, for the template).
- [ ] **24. Price fallback** (model: Fable 5.2): a plan B, after the polish, for when poe2scout can't be reached: the price of a currency or a unique from the trade site (its currency exchange, or the median of its cheapest offers), on a click only, with a search block of its own in the price block; the cached prices stay shown with their age until then. Within the [Trade site usage](docs/trade-site-usage.md) guardrails: never when an item is copied, never in the background, never a local copy of poe2scout (poe2scout reads the currency exchange API of Grinding Gear Games and the trade site from one server; every player doing it would be far more requests). Mock-up first.
- [ ] **25. Responsive layout and price history** (model: Opus 5.5): at the very end, after the price fallback (owner's choice on 2026-10-31): wireframes then mock-up of the medium and wide layouts with the visual style, then these layouts in the application, with the 7-day history chart in the wide layout.
