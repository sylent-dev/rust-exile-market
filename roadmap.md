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
- 1.0c, the trade site and poe2scout after 1.0 (split on 2026-12-14; both serve the league of 1.0, Conquerors of Wraeclast, since 2026-12-13): the measure with its test data, then the fixes it asks for, one cause each:
- [x] **1.0c1, the measure and the real answers** (#325)
- [x] **1.0c2, the level of the monsters of a waystone** (#326)
- [x] **1.0c3, the stat ids the trade site doesn't list** (#330)
- [ ] **1.0d, the game data generated again** (model: Fable 5.2; once Exiled Exchange 2 and the RePoE fork have a commit for 1.0, `NOTICE.md` naming the version of the game RePoE exported): the checklist of the section "Generator" of [Game data](docs/game-data.md). Covers:
  - check the tiers and ranges given by the advanced copy (the copies of 1.0b1), and generate the game data again (stat ids and modifier tables), then look again at the tests on the data of the game (the `game_tests.rs` files of `src/game_data/modifiers/`, `src/game_data/lines/` and `src/game_data/stats/`, and the draw of `random_items.rs`), their lists and counts recorded again; every test that finds the stat of a line reads the stats of the game too, so a test of these that fails is first read as a change of the data, and the other tests, on data written by hand, must pass as they are (step 6 of the checklist).
  - what 1.0b1 found (2026-12-13): the two tests that record how far the data of before 1.0 are behind, to record again (`the_tables_of_before_1_0_are_behind_the_copies_of_1_0`, every tier then found, and `UNKNOWN_LINES` in `src/game_data/lines/game_tests.rs`, emptied of its lines of 1.0); the traps, a class new with 1.0 that has no category (`Category` in `src/game_data/bases.rs`, with its id on the trade site); the lines the French client writes in English (`50% increased Broken Stance Magnitude`), to see in the French data of Exiled Exchange 2 before deciding whether a line unknown in French is tried in English; the delay of a trap (`Le délai de Réarmement des Pièges est de 4 secondes`), which the trade site doesn't know either;
  - blocked upstream on 2026-12-14 (a throwaway run of the generator, nothing committed): both exports of 1.0 of the RePoE fork (`9f756c1`, 1.0.0.2.4, and `5fd57bd`, 1.0.0.2.8) have no English text in `data/stat_translations/*.json` (0 of 11,375 in `stat_descriptions.json`, 0 of 119 in that of the tablets), after an update of pypoe; two pull requests of `repoe-fork/repoe` fix it (#83 and #85, both open on 2026-12-15; the export that followed, `70f3cab`, 1.0.0.4, of 2026-12-14, read on 2026-12-15, has none either: 0 of 11,375 and 0 of 119; nor has `a017a63`, 1.0.0.5.2, of 2026-12-17, read that day: 0 of 11,381 and 0 of 119, both pull requests still open, without an answer of a maintainer). Before starting: an export that follows them (`gh api repos/repoe-fork/poe2/commits`), its translations read, not its commit title alone;
  - the cases the generator stops on at these commits (Exiled Exchange 2 at `dc2a099`), to decide with the owner, more than one, so 1.0d1 the cases and 1.0d2 the data: `stats.ndjson` of Exiled Exchange 2 now writes the stats that share one text as a group, `{"resolve": {"strat": …, "test": …}, "stats": […]}` (46 lines in English, 61 in French: `select` 27, `trivial-merge` 16 in English and 31 in French, `filter`, `only-type` and `with-ref` 1 each), where one line held both ids before 1.0 (Claude Code's advice: each group merged back into one stat with the ids of its members, the application unchanged, and the strategy that tells the local id from the global one noted in [backlog.md](backlog.md)); `is_essence_only` is `null` for every modifier of `mods.json` (44 `true` before); three new categories of bases in `items.ndjson`, `TrapTool` (22 bases), `Targe` (44, `Shield` down from 130 to 102; RePoE splits `Shield` into `TowerShield`, `Targe` and `CrestShield`) and `AssassinCoin` (2, of the domain `assassin_coin`, 353 modifiers), each needing its category and its id on the trade site, which 1.0c1 read: `weapon.trap` for the traps, none for the targes nor the Assassin Coins ([Game data](docs/game-data.md), Checks on the copied items); what comes after the texts isn't known, the generator stopping at its first error.

  Commits: each case the generator stops on, decided with the owner, in the generator and in [Game data](docs/game-data.md); the data generated again, with `NOTICE.md` and `report.md`; the `game_tests.rs` files and the counts of the draw recorded again; the tiers of the copies of 1.0b checked against the new tables. More than one case to decide makes the cases 1.0d1 and the data 1.0d2. One code review on Fable 5.2. Leaves out the currencies and the crafts (1.0e). Adds no hand test.
- [ ] **1.0e, the currencies and the crafts** (model: Fable 5.2; after 1.0d, on the diff of `report.md`). Covers:
  - check the bases of the modifiers of the essences and of the alloys (`ESSENCES` and `ALLOYS` in `tools/game-data/src/modifiers/currencies.rs`) against Craft of Exile, poe2db and the trade site, and add the new ones;
  - compare the crafts of the game (the crafted modifiers that aren't an alloy's, e.g. the `Motivating` of the owner's sceptre) with the lines of the alloys: crafts have no table, so a line marked crafted from the in-game trade that only an alloy holds is named "Alloy" (`Table::may_hold` in `src/game_data/modifiers/tables.rs`; no case known on 2026-10-31, second code review of 13k3d2); if a craft shares a line and a range with an alloy on a base, name no currency for that line;
  - decide on the `divisor` of a line without a number, which no table holds (parser review of 17e3, recommendation 14).

  Commits: the new essences and alloys, their bases checked; the crafts compared with the alloys, a fix only for a craft sharing a line and a range with an alloy; the decision on the `divisor`, written in [Game data](docs/game-data.md). One code review on Fable 5.2. Adds no hand test.

The refactoring pass before v0.4.0 (Steps, P1 to P7) comes before 1.0d, 1.0e and 22x (owner, 2026-12-17: 1.0d waits for its sources, and the pass readies the files 1.0d and 22x change); their code, guarded by their own reviews, is read by the pass after it. As soon as the RePoE fork has its English texts again, 1.0d goes first, between two pull requests of the pass.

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
  - 22x and 22w, asked by the owner while playing the league of 1.0 (2026-12-13), both before the release v0.4.0 (owner, 2026-12-13), 22x first: it betters the estimate of every armour piece, after 1.0d, its rules being measured on the bases and the lines of the data of 1.0 (Claude Code's advice); then 22w, which reads no data of the game:
  - [ ] **22x, the defences of an armour piece searched** (model: Opus 5.5 for the measure and the mock-up, Fable 5.2 for the code, the lines a defence counts being a matching of the game data; owner, 2026-12-13): for an armour piece or a shield, a group of filters of its defences under the group **Item**, as **Weapon** for a weapon: the armour, the evasion, the energy shield, and the block of a shield, each with its minimum alone filled, at 90 % of its value rounded down as a DPS, the maximum left empty (owner, 2026-12-13: a maximum would leave out the offers better than the item). Today the defences are read and shown in the item block, never searched: an armour piece is compared by its lines alone, though two pieces reach one total by different lines (the base, the quality, the runes, a hybrid). First the measure on the trade site, within the limits of [Trade site usage](docs/trade-site-usage.md): the ids of these filters in its `/data/filters` (the DPS are `pdps` and `edps` among its `equipment_filters`; read on 2026-12-14 by 1.0c1: `ar`, `ev`, `es` and `block`, and `ward` for the Runic Ward of a runeforged base, to weigh with them), and whether it compares a defence at the quality of the item or at the maximum quality (two searches around an item of a known quality), which decides the value sent. Then the mock-up, with a stop for the owner's choice before the code: the group and its name, "Armour" being one of its defences too. Then the code, its rules measured on the test items before they are decided (the armour pieces that gain an estimate, the estimates that move): a defence checked at first when it compares the item, as a DPS (`dps_filters` in `src/ui/item_stats/properties.rs`), and the lines it counts unchecked, as those of a DPS (`specs.md`, Stat filters), or the search would filter twice. Its split (the measure, the mock-up and `specs.md`, then the code) is proposed at its start; it would grow `src/trade/query.rs` (422 lines, `Property` and its ids) and `src/ui/item_stats/properties.rs` (347) by about sixty lines, tests aside. One code review on Fable 5.2; no hand test expected.
  - 22w, the offers listed by rarity (owner, 2026-12-13), in two sub-steps:
  - [x] **22w1, the measure, the mock-up and the specifications** (#331)
  - [x] **22w2, the code** (#332)
  - 22y and 22z, asked by the owner on 2026-12-14, both before the release v0.4.0, each one mock-up first; neither reads the data of the game, so they can come while 1.0d waits for its sources:
  - 22y, the values the filters start with, a setting (owner, 2026-12-14), in three sub-steps:
  - [x] **22y1, the measure, the mock-up and the specifications** (#333)
  - [x] **22y2, the share in the settings and in the filters** (#334)
  - [x] **22y3, the pills and the tooltip of a field** (#334)
  - [x] **22ac, the link to the donation page in the status bar of the settings** (#335)
  - 22z, every filter unchecked at once, and the way back to the start of the filters (owner, 2026-12-14; "Uncheck all" and "Reset", `specs.md`, Changing the filters), in two sub-steps:
  - [x] **22z1, the mock-up and the specifications** (#338)
  - [x] **22z2, the code** (#339)
  - 22aa, the first search started by the hotkey (owner, 2026-12-14, the request of a player), in two sub-steps, the second in two parts that shared one pull request:
  - [x] **22aa1, the mock-up and the specifications** (#336)
  - [x] **22aa2a, the setting and the line of the price block** (#337)
  - [x] **22aa2b, the first search started by the hotkey** (#337)
  - 22ab, a bug a friend of the owner met on Linux (owner, 2026-12-14): the window over the game, opened by Ctrl+D, stayed over the desktop once the game was left (Alt+Tab, or the game closed) and couldn't be closed. Before 1.0c3 (owner's go on 2026-12-14), and released with v0.4.0, without a patch release before it (owner, 2026-12-14). In three sub-steps, the cause before any code:
  - [x] **22ab1, the window over the game left open once the game is left: the cause and the rule** (#327)
  - [x] **22ab2, the window closed when the game is left, on Linux** (#328)
  - [x] **22ab3, the same on Windows** (#329)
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
- [ ] **The refactoring pass before v0.4.0** (owner, 2026-12-17; `refactoring-pass` skill), on the code changed since `1fc7af4`: 52 code files, +3,189 −812 lines out of tests. The review (2026-12-17, at `cd04c514`): three `code-reviewer` agents by area, the data on Fable 5.2 (15 minutes, 312,000 tokens), the desktop and the interface on Opus 5.5 (18 minutes, 203,000 tokens); 2 high, 11 medium and 13 low. No file passes 800 lines out of tests. The plan, accepted by the owner on 2026-12-17, is a closed list; one code review per pull request, again on P2 and P4 (critical code) until no high or medium finding is left. Adds no hand test; the guides of the hotkey and of the window over the game run again before the tag, P5 changing their code:
  - [x] **P1, the fixes and the missing test** (#340)
  - [x] **P1b, the DPS of a weapon without the noise of the floats** (#342)
  - [x] **P2, the rule of the first search started by the hotkey, written once** (#343)
  - [x] **P3, the tests on the stats of the game apart, and the log of the lines** (#344)
  - [x] **P4, the stats of an item on the trade site** (#345)
  - [x] **P5, the hotkey** (#346; model: Opus 5.5; `scripts/clippy-windows.sh` and `scripts/clippy-macos.sh`). No change of behavior. Commits: (1) the window active before (`LastActive`, `src/hotkey/grab.rs`), shared by Linux and Windows, with the test Linux lacks; (2) moves: `src/hotkey/copier.rs`, `hotkey/x11/in_game.rs` and `hotkey/windows/in_game.rs` out of `src/hotkey.rs`; (3) "is the game" and "isn't the game" written by one function of `src/logging.rs`, with a test of `short_log` on what it writes; (4) `HAS_THE_GAME` renamed for where the application works with the game, the texts that say "where the game runs" with it, and the merged branch taken out of `docs/tests/linux/overlay-game-left.md`. What differed: seven commits with the archive of P4, the review and this box, the line naming four; `ActiveChange` an enum (the window unchanged, changed, or the game left), so that "unchanged but leaving the game" can't be written; `OnTheirWay` and `SharedShortcut` left in `src/hotkey.rs` (836 lines, 437 after), which `PriceCheckHotkey` reads on macOS too; `Copier::new`; `x11::follow_game` named `follow_active_window`, which starts a thread, apart from `PriceCheckHotkey::follow_game`, a step at each frame; `ClassesTold::tell` on Windows; the two `impl ForegroundFollow` merged; the merged branch taken out of `docs/tests/linux/close-with-game.md` too. Adds no hand test. Code review on Opus 5.5 (9 minutes, 195,000 tokens): no change of behavior, no high nor medium, 4 low, applied on the owner's go of 2026-12-19 without a second pass (a visibility, an alias, a name, two comments).
  - [ ] **P6, the moves of the interface** (model: Opus 5.5, moves alone; one pull request with P7, with a stop between them). Commits: (1) the simulated click, written in nine test files, the wheel and the search of a drawn text in `src/ui/fixtures.rs`; (2) the tests of `settings_panel.rs`, `status_bar.rs`, `hotkey_list.rs` (`src/ui/`) and `src/filters.rs` in files of their own; (3) `src/ui/offers_block/rows.rs` (794 lines) split: what a row holds stays, its drawing goes to `offers_block/list.rs`.
  - [ ] **P7, the rules and the comments of the interface** (model: Opus 5.5). Commits: (1) the DPS shown worked out once (`src/item/weapon.rs`); (2) the minimum a filter starts at and the share its tooltip tells set together, in four places; (3) the comments outgrown or wrong, and the name of a test that promises more than it checks; (4) `docs`: the 72 functions and types without a doc comment (26 files). Then the end of the pass recorded in Reference.
- [ ] **Release v0.4.0** (model: Opus 5.5; owner, 2026-12-09): after the pass of Path of Exile 2 1.0 (section above; whether it waits for 1.0d and 1.0e is decided after 1.0b), after 22x and 22w (owner, 2026-12-13), after 22y, 22z and 22aa and after the refactoring pass P1 to P7 (owner, 2026-12-14), unsigned: the data of 1.0, the defences of an armour piece searched (22x), the offers listed by rarity (22w), the values the filters start with (22y), every filter unchecked at once and the way back to their start (22z), the first search started by the hotkey (22aa) and both refactoring passes, following [Releases](docs/releases.md); the security audit first; the main hand-test guides run again before the tag (Linux, and Windows on the owner's laptop), the pass having touched 123 files since v0.3.1; "alpha" in place of "pre-alpha" in `README.md` and in its notes (owner, 2026-12-09: complete for what it promises, bugs still possible; "beta" too early, without the signature nor the automatic updates), the notes of the past versions left as they are, the application writing it nowhere. The paragraph of the macOS archives of its notes, copied from one version to the next, written again as in `README.md` (the macOS client of 1.0, not tried yet). Then the post on Reddit with it, then 21a3, and the signature of 21a4 as v0.4.1.
- [ ] **23. Second retrospective** (model: Opus 5.5): much later, after the polish and the players' reports (owner, 2026-11-17), the same sorting on the lessons written since the first one, with the players' reports as well (the automatic updates and the installers of step 21 above all, for the template).
- [ ] **24. Price fallback** (model: Fable 5.2): a plan B, after the polish, for when poe2scout can't be reached: the price of a currency or a unique from the trade site (its currency exchange, or the median of its cheapest offers), on a click only, with a search block of its own in the price block; the cached prices stay shown with their age until then. Within the [Trade site usage](docs/trade-site-usage.md) guardrails: never when an item is copied, never in the background, never a local copy of poe2scout (poe2scout reads the currency exchange API of Grinding Gear Games and the trade site from one server; every player doing it would be far more requests). Mock-up first.
- [ ] **25. Responsive layout and price history** (model: Opus 5.5): at the very end, after the price fallback (owner's choice on 2026-10-31): wireframes then mock-up of the medium and wide layouts with the visual style, then these layouts in the application, with the 7-day history chart in the wide layout.
