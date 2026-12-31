# Details of the steps to come

What each step of the [roadmap](../roadmap.md) that isn't started yet must cover, in its order: its reasons, the owner's choices, what is left to decide or to measure. Read the section of a step when the step starts (`grep -n '^## ' docs/roadmap-details.md`), not at every session. Its text then leaves this file for its line in the roadmap, where its commits are listed, and goes from there to the [archive](roadmap-archive.md) once merged. The numbers are those the steps got when they were written down, not their order.

## 28. The modifiers of a tablet checked at first

Model: Opus 5.6; Fable 5.2 if the guardrails of the trade site change.

Owner, 2026-12-31, after an evening of tablets priced one by one: a tablet is worth what its modifiers are together, and checking them by hand at each copy is the whole work. Today a rare tablet starts with none checked, as any rare, and a magic one with its modifiers from 90 % of their value (`specs.md`, Lines checked at first).

Decided with the owner that day:

- **Tablets alone**: the waystones wait (`backlog.md`, Features).
- **Every modifier checked at the copy**, so that the first search already compares the tablet.
- **No constraint on the values**: the minimum of each is the lowest value its modifier can have, written in its field, empty when its range isn't known; no maximum.

Open, in this order:

1. **What a search of the trade site holds**, measured first, on the owner's go: it answered 400, "Query is too complex", four times on 2026-12-31 while the owner checked the filters of a tablet by hand (their log; the count of filters isn't in it), and once for a weighted sum (`docs/trade-site-usage.md`, 2026-12-27). How many stat filters a search without a login holds, with a minimum and without; the `complexity` each answer gives, which the log could tell.
2. **The words of that refusal**: "The trade site refused this search." and "Uncheck a filter and search again. If it happens again, report it." today (`specs.md`, Error handling), where nothing is to report.
3. **The rules a tablet meets**: a magic tablet, and the implicit of a tablet; the settings "Check the modifiers of a rare item" and "Filters start at", which a tablet would no longer follow; Uncheck all and Reset; the estimate, every modifier checked leaving few offers; whether the game data hold the range of each modifier of a tablet.

Size: to read at its start.

## 29. The key of the hotkey kept from the game on Windows

Model: Fable 5.2 (the keys of the game).

[Issue #401](https://github.com/sylent-dev/rust-exile-market/issues/401) (owner, 2026-12-31; their laptop, Windows 11, version 0.6.2, the movement on the keyboard): Ctrl+D on an item of the stash moves the character a step to the right, which closes the stash; in the inventory the step is hardly seen. `RegisterHotKey` keeps the message of the press from the game, which still reads D as held; under X11 the grab gives the key whole to the application, and nothing moves.

Read on 2026-12-31: Exiled Exchange 2 has the same report open (its issue 1114, 2026-12-16, Windows 11), though it sends a release of the key as soon as it hears the hotkey (`keyToggle(nonModKey, "up")` in `main/src/shortcuts/Shortcuts.ts`); its author calls it a race.

Decided with the owner that day: out of v0.7.0, in a patch version of its own, before the post on Reddit, which brings players on Windows; the README tells the workaround meanwhile (Troubleshooting).

In this order:

1. **A throwaway probe** (an `explore/` branch, never merged), tried by the owner in the stash of the game on the laptop, both leads behind a switch, so that one session answers for both:
   - **the key released for the game** as soon as the hotkey is pressed, before the clipboard is prepared: about 20 lines in `src/hotkey/windows.rs`; the first to try (owner);
   - **the key taken from the game** by a low-level hook of the keyboard (`WH_KEYBOARD_LL`) in place of `RegisterHotKey`. The hook names the key in a struct read with `unsafe` only, forbidden in the application (the hook of the mouse goes by its message alone, `src/overlay/windows/mouse_hook.rs`): a dependency or an exception, to weigh with the owner. Whether the game still reads a key a hook took isn't known.
2. **The fix the probe shows**, its tests, the guide of the hotkey on Windows. If neither lead holds: a word in the settings beside the list of the keys (mock-up first).

## 21a, the Windows executable signed

Owner, 2026-11-29; a part of step 21 brought before it, the entry of [backlog.md](../backlog.md), Features, moved to [Code signing](code-signing.md).

So that Smart App Control lets the application run and Windows names a publisher, through the SignPath Foundation, free. Its form asks for a reputation that the project doesn't have yet, so the application waits for the post on Reddit, after the release v0.7.0, and Certum stays the fallback (owner, 2026-11-29). The plan (21a1) and the policies on the site (21a2) are done; two sub-steps left:

- **21a3, the application** (model: Opus 5.6; outside the repository, the owner fills in the form): right after the post on Reddit (owner, 2026-12-19, rather than 2 to 4 days after 1.0). The reputation is filled in then, with the thread, the Discord and the downloads of 1.0. If SignPath refuses, Certum is weighed again with the owner.
- **21a4, the signature in `release.yml`** (model: Fable 5.2, what installs code on a player's machine; once SignPath accepts): the product name and version set in the metadata of `exile-market.exe` and enforced by SignPath, its signing request with a timestamp, approved by hand, before the archive is made; one code review on Fable 5.2; the Release workflow run by hand; one test by hand on the owner's laptop (a fresh download, Smart App Control on, the publisher in the properties of the file); the alert explained again in the README and on the download page. Released alone (owner, 2026-12-09: a version of its own, right after the one of the post), as the next patch version, step 29 being one too (owner, 2026-12-31).

## 23. Second retrospective

Model: Opus 5.6.

Much later, after the polish and the players' reports (owner, 2026-11-17): after the release v0.7.0 and the post on Reddit, while the answer of SignPath is awaited, with the reports of the players of the post too (owner, 2026-12-19), the same sorting on the lessons written since the first one, with the players' reports as well (the automatic updates and the installers of step 21 above all, for the template).

## 27. The minimum of a stat set on its bar

Model: Opus 5.6; the probe of the drag over the game on Fable 5.2.

Owner, 2026-12-26; the headline of v0.8.0, after the market and the post on Reddit: a comfort of the search, not what brings a player, and the rest of the version is picked once v0.7.0 is out. Its reasons: a limit set without the keyboard, which a click in a min–max field takes from the game today (`specs.md`, Focus and keyboard); a limit set in tiers, which the bar of a line already spans, where the field holds a number; and Exiled Exchange 2 has sliders (the owner: bars on the full width, ugly), to read in its source before the mock-up, to aim above it.

Decided with the owner that day:

- **One handle, of the minimum**, on the bar of a line: dragged, it snaps to the tiers of the line (from tier to tier, no free value); on a unique, whose bar spans the rolls of the line, to its rolls.
- **A click on the bar** jumps the same way: the fallback too, should a drag not hold over the game.
- **Either checks the filter and fills its field**; the maximum stays in the field.

Set aside: a second handle for the maximum (a maximum leaves out the offers better than the item, as the owner ruled for the defences on 2026-12-13, and two handles overlap on a bar of 96 px); a free drag (0.6 px a point of Life on that bar).

Open, in this order:

1. **A throwaway probe** of a drag in the window over the game, on one screen and on two, in each display mode: on one screen the game takes the pointer back a second or two after it becomes the active window (`specs.md`, Window over the game, On a single screen), and what that does to a drag under way isn't known.
2. **How Exiled Exchange 2 does it**, read in its source.
3. **The mock-up**, two or three leads: the size of the bar and the look of the handle (at rest, hovered, dragged); where the handle sits while the minimum starts at 90 %, between two tiers; a line better lower, whose limit is its maximum; the keyboard, each filter being one stop today, its checkbox.
4. **The lines of two numbers** (`Adds 12 to 26 Physical Damage`): their bar is the average of two places and their field the average of two numbers; snapped to a tier, the minimum would be the average of the lowest of each number. In the step if the mock-up reads well, in `backlog.md` otherwise.

Left to `backlog.md` (Features): the filters without a bar, the totals, the DPS and the defences, those that start checked on a rare.

Size, read on 2026-12-26 and to measure again at its start: `roll_bar` in `src/ui/item_stats/view.rs` draws the bar in 12 lines and senses nothing, in a file of 665 lines (the handle in a file of its own); `StatRoll` holds a share and no scale; the bounds of each tier are already worked out for the bar (`src/ui/item_stats/affixes.rs`). About 150 to 250 lines, tests aside, in two or three sub-steps (the probe and the reading; the mock-up and `specs.md`; the code), one hand test (the drag over the game), the touch of Windows left to the tester.

## 1.0b2, the copies of the stash and of the in-game trade

Model: Fable 5.2; when the owner copies them, which holds no release back.

What the league hadn't given yet on 2026-12-13, copied into `inputs/`, English and French: a waystone, a tablet, a Time-Lost jewel, a gem, a currency, a flask, one item from the in-game trade, and the copies [backlog.md](../backlog.md) waits for (Waiting on others) when met. Covers:

- check the names of the properties of a waystone (`waystone_properties` in `src/item/labels.rs`; French `Efficacité des Monstres` from Exiled Exchange 2, not seen in a copy yet, but written so by the French trade site on 2026-10-31): an unknown name is logged (`ParseWarning::UnknownWaystoneProperty`);
- check the words a Time-Lost jewel writes before its lines (`radius_skills` in `src/item/labels.rs`, English and French): reworded, a line shows them whole, without its tag of the passive skills;
- the format of a copy from the in-game trade, without headers;
- the items whose modifiers Path of Exile 2 1.0 changed, copied again when met (1.0d3; [Game data](game-data.md), The checks on the advanced copies): a crossbow and a mace with added lightning or physical damage, a weapon with a critical hit chance, a staff and a focus with spell damage or spell levels, a French Time-Lost jewel with the regeneration of the mana or the stun threshold, one upgraded to Large, and the bow copied from the in-game trade before 1.0, two lines of which the tables of 1.0 no longer hold (the tiara still finds every tier). The two lists of the test of the lookup then shrink (`UNKNOWN_LINES` and `NO_TABLE`, `src/game_data/modifiers/lookup/game_tests.rs`), the older list by ranges of the same file (`missing`), which names six of the same modifiers, joining them as one, and the tests named for the same rows from both copies get their one list back, which the mace and the French ring split today (`the_owners_rare_items_show_the_same_rows_from_the_in_game_trade`, `the_owners_unset_ring_and_helmet_of_amanamu_show_their_rows_from_the_in_game_trade`; code review of 1.0d3).

Commits: the copies kept as test items with their tests; one fix per cause found, two at most. One code review, on Fable 5.2 when the parser changes. Adds no hand test; about 10 minutes of copies in the game for the owner.

## 21. Automatic updates

Model: Fable 5.2.

After the first release, if the application finds its players: the new version downloaded in the background and installed at the next launch, like Discord, with a signature checked before installing anything; Velopack (a real installer for Windows and macOS) or the `self_update` crate (the executable replaced), and Flathub for Linux, whose system updates it; to decide with the installers of the first release. The new version started once the old one has quit: the lock of 22m makes a launch while another runs quit with "already open".

## 24. Price fallback

Model: Fable 5.2.

A plan B, after the polish, for when poe2scout can't be reached: the price of a currency or a unique from the trade site (its currency exchange, or the median of its cheapest offers), on a click only, with a search block of its own in the price block; the cached prices stay shown with their age until then. Within the [Trade site usage](trade-site-usage.md) guardrails: never when an item is copied, never in the background, never a local copy of poe2scout (poe2scout reads the currency exchange API of Grinding Gear Games and the trade site from one server; every player doing it would be far more requests). Mock-up first.

## 25. Responsive layout and price history

Model: Opus 5.6.

At the very end, after the price fallback (owner's choice on 2026-10-31): wireframes then mock-up of the medium and wide layouts with the visual style, then these layouts in the application, with the 7-day history chart in the wide layout (that of the currencies brought before it in the narrow layout, step 26).
