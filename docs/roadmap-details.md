# Details of the steps to come

What each step of the [roadmap](../roadmap.md) that isn't started yet must cover, in its order: its reasons, the owner's choices, what is left to decide or to measure. Read the section of a step when the step starts (`grep -n '^## ' docs/roadmap-details.md`), not at every session. Its text then leaves this file for its line in the roadmap, where its commits are listed, and goes from there to the [archive](roadmap-archive.md) once merged. The numbers are those the steps got when they were written down, not their order.

## 22ah. The total of a stat two modifiers give

Owner, 2026-12-27, on a ring of theirs with 15% of item rarity from a prefix and 17% from a suffix: in v0.6.1, before the market, so that it is done once and properly.

Today each line sends a filter of its own, from 14 and from 15, on the same stat. The trade site writes one line per stat, its modifiers added up (33 lines of the offers kept from the measure of 22x), so that a ring with a single 15% should pass both, and lower the estimate. The player can't correct it: a field stops at the best roll of its modifier, 19 and 18.

To measure first, on the owner's go:

- the trade site filters on the sum: a search from 29, more than one modifier gives;
- it has no pseudo total of the rarity (none among the 36 pseudo stats of Exiled Exchange 2, read on 2026-12-27), so that the total is searched with the ordinary stat;
- its weighted sum of several stats, if Path of Exile 2 has it, counts the fractured and the desecrated modifiers too, whose stats have ids of their own.

To decide on the mock-up: a line for the total among the pseudo totals, checked at first as they are (Claude Code's advice), and the stats that follow the rule. In the modifier tables (read on 2026-12-27, the ordinary modifiers alone), the rarity is the only stat of the equipment that a pure prefix and a pure suffix give (amulets, helmets, rings). A hybrid with another modifier gives five more: the accuracy (weapons, helmets), the Stun Threshold (boots, shields), the mana regeneration (rings, sceptres, staves, wands), the spell damage (staves, wands) and the spirit (sceptres). A pseudo total, a DPS or a defence counts the others already.

With it, the two low findings of the code review of v0.6.0: a test of the affixes allowed by two lines added up and by an infinite number added then taken away; and in `specs.md`, the bound of ten without the comparison with the items of the game, which no data of the repository measures.

## 26. The market

Owner, 2026-12-23; before the post on Reddit, the players waiting for it most by the owner's guess; after 20c5, which settles how the window over the game closes; with 25a (below), whose volume and line of the 7 days its rows may show.

The prices of the currencies with no item to copy, as the economy pages of the price sites show them (none named in the interface). Ctrl+D in the game with no item under the pointer opens, near the pointer, a window over the game with a search bar and the player's favorite currencies, for the moments a price is needed with nothing to copy (the owner's: an expedition); and the main window gets two parts in tabs, the item and the market, the tabs in the main window alone, never over the game. Drawn before it is coded (owner, 2026-12-23): the structure, the wireframes, then the mock-up.

The owner's choices of 2026-12-23: the favorites, which the player manages, shown at the opening, and the search bar alone while there is none; a search shows ten results, then "…" for the others; the hotkey of the price check, with a setting for the player who wants a key of its own for the market; the window near the pointer; the keyboard taken at the opening, so that the player types at once, Esc giving it back to the game and closing the window (Claude Code's advice, on a probe first).

To decide on the mock-up (the owner's "to see"): a setting that picks the categories shown, by league mechanic (the 14 groups of `assets/exchange/currencies.ndjson`: Currency, Fragments, Verisium, Runes, Expedition and the others); a few rows shown without a search, the dearest or the most traded lately; the columns of a row (Claude Code's advice: the icon, the name, the price, the change over 7 days); a click on a row (the advice: its price block, as if the currency were copied); what the market of the main window shows that the one over the game doesn't.

What the application has already (read on 2026-12-23): the icons of the 771 items of the currency exchange, with their English and French names and their group ([Images](images.md)), and the prices of the league from poe2scout, refreshed every hour (630 currencies of Conquerors of Wraeclast that day, each with its price, its trades and its daily prices of the last days): the market makes no request of its own and needs no new image.

What it changes: a Ctrl+D on an empty cell opens nothing today, the copy waited for up to a second (`COPY_WAIT`, `src/hotkey.rs`), so that the wait before the market opens is measured on real copies first, an item that comes later taking its place, and a Ctrl+D missed in a fight would open it (its setting turns it off); the window over the game never takes the keyboard but for a field clicked (`specs.md`, Focus and keyboard), so that the keys of the game always work: taking it at the opening is the riskiest unknown, settled by a throwaway probe on Linux (one screen and two) and on Windows (the owner's laptop) before any wireframe.

The skill gems, which no currency list prices, are out of it ([backlog.md](../backlog.md), Features; 26f until 2026-12-24).

Five sub-steps and 25a2, each split again at its start, their hand tests counted then (the opening over the game is tried in each setup of the players):

- **26a, the structure, the probe and what poe2scout gives** (with 25a1; model: Opus 5.6 for the drawing, Fable 5.2 for the probe, the keys of the game as in 20c5): the Excalidraw drawing of the structure (`excalidraw-structures` skill: the main window and the window over the game today, and two leads for the tabs and the market), and the throwaway probe of the keyboard taken at the opening of a window over the game, then given back, never pushed, its result written in `docs/`; the API of poe2scout read (25a1).
- **26b, the wireframes, the mock-up and `specs.md`** (model: Opus 5.6; a pull request without code): the window over the game (the search, the favorites, the ten results, no favorite yet, the line of the keyboard), the Market tab of the main window, the settings of the market, the pill **Show the market** of a copied currency (25a), each open decision with its control.
- **26c, the favorites and the search** (model: Opus 5.6): the logic apart from the window: the currencies of the league found by their English or French name, whatever their accents and their case, ten results, the favorites kept in the settings file.
- **26d, the Market tab of the main window** (model: Opus 5.6).
- **26e, the market over the game** (model: Fable 5.2, the keys of the game): the opening by the hotkey with no item copied, its wait, its place near the pointer, the keyboard taken and given back, its closing; the setting of a key of its own.

## 25a, the market of the currencies

Owner, 2026-12-20; a part of step 25 brought before it, done with step 26 since 2026-12-24: both show the prices of the currencies over 7 days, so one reading of poe2scout (in 26a) and one mock-up (26b).

For an item of the currency exchange, a pill **Show the market** (beside **Show filters** where an item has it; its place on the mock-up): how much of it was traded in the last 24, 48 or 72 hours, and its price over the last 7 days, from poe2scout. The currencies only, the other items later, little by little (owner, 2026-12-20): the trade site never tells an offer sold (gone, it may have been sold, withdrawn or priced again), and watching it in the background is out of its guardrails, so that a rare has no source of its sales; poe2scout counts the offers of a unique, not its sales.

- **25a1, what poe2scout gives** (in 26a; model: Opus 5.6): its API read in its source (the volume of a currency by day or by hour, and what it costs in requests within its 60 a minute), written down in [poe2scout usage](poe2scout-usage.md). The application already reads, with the prices, the daily prices of the last days and the trades behind the price of a currency. Its section of the mock-up is in 26b: two or three leads (the volume, a small line of the 7 days drawn by hand rather than `egui_plot` in the 420 px of the narrow layout, the pill).
- **25a2, the pill and its block** (model: Opus 5.6): the code, after 26d, which draws the line of the 7 days first; split once the API is known.

## 21a, the Windows executable signed

Owner, 2026-11-29; a part of step 21 brought before it, the entry of [backlog.md](../backlog.md), Features, moved to [Code signing](code-signing.md).

So that Smart App Control lets the application run and Windows names a publisher, through the SignPath Foundation, free. Its form asks for a reputation that the project doesn't have yet, so the application waits for the post on Reddit, after the release v0.7.0, and Certum stays the fallback (owner, 2026-11-29). The plan (21a1) and the policies on the site (21a2) are done; two sub-steps left:

- **21a3, the application** (model: Opus 5.6; outside the repository, the owner fills in the form): right after the post on Reddit (owner, 2026-12-19, rather than 2 to 4 days after 1.0). The reputation is filled in then, with the thread, the Discord and the downloads of 1.0. If SignPath refuses, Certum is weighed again with the owner.
- **21a4, the signature in `release.yml`** (model: Fable 5.2, what installs code on a player's machine; once SignPath accepts): the product name and version set in the metadata of `exile-market.exe` and enforced by SignPath, its signing request with a timestamp, approved by hand, before the archive is made; one code review on Fable 5.2; the Release workflow run by hand; one test by hand on the owner's laptop (a fresh download, Smart App Control on, the publisher in the properties of the file); the alert explained again in the README and on the download page. Released as v0.7.1, the signature alone (owner, 2026-12-09: a version of its own, right after the one of the post).

## 23. Second retrospective

Model: Opus 5.6.

Much later, after the polish and the players' reports (owner, 2026-11-17): after the release v0.7.0 and the post on Reddit, while the answer of SignPath is awaited, with the reports of the players of the post too (owner, 2026-12-19), the same sorting on the lessons written since the first one, with the players' reports as well (the automatic updates and the installers of step 21 above all, for the template).

## 27. The minimum of a stat set on its bar

Model: Opus 5.6; the probe of the drag over the game on Fable 5.2.

Owner, 2026-12-26; the headline of v0.8.0, after the market and the post on Reddit: a comfort of the search, not what brings a player, and the rest of the version is picked once v0.7.0 is out. Its reasons: a limit set without the keyboard, which a click in a min–max field takes from the game today (`specs.md`, Keyboard); a limit set in tiers, which the bar of a line already spans, where the field holds a number; and Exiled Exchange 2 has sliders (the owner: bars on the full width, ugly), to read in its source before the mock-up, to aim above it.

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

At the very end, after the price fallback (owner's choice on 2026-10-31): wireframes then mock-up of the medium and wide layouts with the visual style, then these layouts in the application, with the 7-day history chart in the wide layout (that of the currencies brought before it in the narrow layout, 25a).
