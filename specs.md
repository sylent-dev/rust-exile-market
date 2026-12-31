# Specifications

## Purpose

rust-exile-market is a small desktop application that gives the price of a Path of Exile 2 item, with its stats and the offers of the trade site, as soon as the player copies it in the game with Ctrl+C.

- Users: Path of Exile 2 players on Windows, macOS and Linux, including Wayland desktops such as Bazzite (KDE Plasma), where the game runs through Proton.
- Game client: English or French. The application understands the item text in both languages.
- Volume: one item at a time, compared against the prices of a few thousand items of the selected league, and one search on the trade site when the player asks for the offers.
- Version 1 prices every kind of item:
  - **fixed-name items** (currency and the other items of the currency exchange: fragments, essences, runes, soul cores, omens, uncut gems…, and unique items) from a public price database;
  - **rare, magic and normal items and jewels**, which have no market price, from the offers of similar items on the trade site.

The single source of truth of the interface is the mock-up [docs/mockups/narrow-styles.html](docs/mockups/narrow-styles.html) and its folder `docs/mockups/narrow-styles/` (style B · Slate). The wireframe [docs/wireframes/window-layouts.excalidraw](docs/wireframes/window-layouts.excalidraw) only fixed the first layout and isn't kept up to date.

## Design principles

- One small window, a companion to the game: beside the game on the same screen, or on a second screen.
- Minimalist: nothing that doesn't help to decide (no redundant text, no counter that says nothing, no decoration).
- Dark interface made of full-width bands, without frames or cards.
- White is the color of the main action; the other colors are kept for a meaning: the item rarities, the league (softcore or hardcore), the warnings, better or worse.
- Short, factual messages. No pop-ups for errors: they are shown inside the window.
- The interface is available in English and in French; English is the reference language. The French messages use the formal "vous", like the French game client. The tiers of the modifiers keep the English word the players use, in French too: T1, T2, T3… (the French client says "palier").
- Version 1 has the narrow layout only (see [Window layout](#window-layout)).

## Visual style

### Colors

| Token | Value | Use |
|---|---|---|
| Band A | `#0f1216` | Title bar, price block, status bar; the fill of the unchecked boxes and radios and of the min–max fields ([Shapes](#shapes)). |
| Band B | `#151a20` | Item block, offers block, settings, bug report. |
| Band of the tabs | `#090b0d` | The tabs of the settings and of the main window, 40 % darker than the title bar above, so that the two bands don't run into each other (owner, 2026-12-25). |
| Alternate row | `#1a2028` | Every other row of the offers, of the item history and of the market. |
| Control | `#1d242d` | Pills, a min–max field being typed in, the waiting countdown. |
| Control line | `#2a3440` | Separators, hover of the pills, Copy whisper of a seller away, the row under the pointer or open. |
| Popular | `#2b2119` (`#3f2d1e` on hover and open) | The title of Popular in the Market tab (owner, 2026-12-29). |
| Days | `#202a35`, `#252e3a`, `#29333f`, `#323d4c`, `#3a485a`, `#435268` | The bars of the price of a currency, from the oldest day. |
| Bubble | `#20272f` | What opens over the content: the tooltip of an offer, the bubble of a new league. |
| Darker shade | `#161b21` | The left half of the band at the bottom of the tooltip of an offer. |
| Text | `#e3e8ef` | Main text. |
| Weak text | `#8692a3` | Labels, secondary lines. |
| Faint text | `#556070` | Status bar, search age, roll ranges. |
| Main action | `#f2f5f9` (white), text on it `#0f1216` | Search and refresh blocks, checked boxes, opened gear, "Copied". |
| Softcore league | background `#13263a` (`#1a3350` on hover) | League block and list. |
| Hardcore league | background `#351417` (`#4a1b20` on hover) | League block and list, background of the lit Corrupted tag. |
| Warning band | background `#8a6a10`, text `#f8edc2` | Errors under the title bar. |
| Warning text | `#f0b85a` | Uncertain price, suspicious offer, away seller. |
| Rise / fall | `#5fcf80` / `#e66a5c` | Trend, roll differences, seller online / offline. |
| Instant buyout | `#5cc8e8` (cyan) | The bolt of an offer of instant buyout: something quick, electric (owner, 2026-11-28). |
| Veil | `#000000` at 20 % | Over the game while the window over the game is pinned (owner, 2026-12-20). |
| Rarities | normal `#d0d0d0`, magic `#8888ff`, rare `#ffff77`, unique `#c26a2c`, currency `#b4a787`, gem `#1ba29b` | Item names, as in the game. |
| Modifiers | `#8f8fff` | Implicit and explicit modifiers, as in the game. |
| Attributes | strength `#e0473f`, dexterity `#3fbf4f`, intelligence `#5aa7f0` | The attributes of the requirements and the defences they raise, as in the game; a little apart from the rise and fall colors. |
| Runic Ward | `#8acbf6` (sky blue) | The label of the Runic Ward of a runeforged base, lighter than the blue of the energy shield, written next to it. |
| Tier 1 | `#ff8c1a` | Tier of a modifier at its best tier: a vivid orange that stands out. |
| Origins | desecrated `#3fbf4f`, fractured `#c9ad7a`, crafted `#7cc7d9`, Vaal `#e0423a` | The word of the origin of a modifier after its range, and the band of an unrevealed modifier (12 % of the desecrated green), close to the colors of the game. |
| States, lit | text / background: corrupted `#ff6b5e` / `#351417`, fractured `#c9ad7a` / `#352914`, sanctified `#ecd98a` / `#352f14`, mirrored `#a9c6ff` / `#141f35`; on hover `#4a1b20`, `#4a391b`, `#4a411b`, `#1b2b4a` | A state tag lit as a filter: light on a dark background of its hue, as light and as saturated as the hardcore red. |

### Typography

- **Manrope** for all the text: item name 20 px weight 800, body 13.5 px, labels 11 px uppercase with letter spacing, small texts 11.5 to 12 px.
- **JetBrains Mono** for the numbers that line up (prices, offers), weight 600. Both fonts are embedded, under the SIL Open Font License.
- **Numbers**, the same in every language: a point before the decimals, no thousands separator, three significant digits and two decimals at most, without trailing zeros (`12.4`, `0.25`, `123`). Exalted Orbs have no decimals from 10; under 0.01, `<0.01`. From 1,000, `K` with one decimal (`1.3K`, `9K`), none from 100,000 (`125K`); from a million, `M` (`1.2M`).
- **A price reads with what is compared first**: the orb before the amount in the price block, where the eye looks for a currency; the amount before the orb in the offers and their tooltip, where it compares the amounts from row to row ("10 div").
- **Currency abbreviations**, the same in every language, as the players write them: `div`, `c`, `ex`.
- **Durations**: the number glued to its unit, one letter each, in every language: `8s`, `12m`, `3h`, `5d` (owner, 2026-12-26). The countdown of the waiting block alone writes its unit under its number ([Title row and waiting time](#title-row-and-waiting-time)).

### Shapes

- **Action blocks are flat**, the height of their band, glued to its edge: the league block, and in the corner of the title row of the offers a square (search, its spinner, the countdown, search again). The icons of the title bar have no block.
- **Small information elements are rounded** by 3 px: tags, inputs, checkboxes, pills.
- **The unchecked boxes and radios and the min–max fields are pressed into their block** (owner, 2026-11-19): the fill of Band A, no line, a dark shadow inside along the top and the left, a light one along the bottom and the right. A field being typed in takes the fill of Control: the caret tells where the keys go.
- **Secondary actions are pills** with a verb: "Check on trade", "Show 6 stats", "Copy whisper".
- **What opens over the content** (the tooltip of an offer, the bubble of a new league) is a plain rectangle, rounded by 4 px, with a shadow, without an arrow toward what it belongs to.
- **The scroll bar** is thin at rest, and widens under the pointer.

### Icons and logo

- **Icons are drawn as lines**, in the color of the text; the gear and the bug come from [Lucide](https://lucide.dev) (ISC license). The bolt of the instant buyout, filled, is drawn for the application.
- **They are aligned on the lowercase letters** next to them, by eye on the real screen, not on the box of the text.
- **The emblem** (`assets/logo/emblem.svg`) is white in the title bar, without the name, like the other icons; the empty window has it as a faint watermark behind its text, so that it takes no height.
- **The application icon**, which the system shows, is the emblem alone in the flat red of the download page (`#e5383b`), its inner ring at 55 %, without a tile or an edge (owner, 2026-11-09).
- **The orbs** of the price block and the icons of the currency exchange are embedded ([Images](docs/images.md)): nothing is downloaded while the player plays.

### Hover and motion

- **Pills and the league block** get one shade lighter under the pointer; so does a tag, lit or not, without any border.
- **The tag of the open places**, in the title of its group: off, white text on the background of the pills; lit, dark text on white.
- **The icons of the title bar** are in weak text, white under the pointer; the gear stays white while the settings are open, the bug while the bug report is.
- **The icons of the offers move under the pointer**, in about 0.2 s with a slight overshoot: search grows by 15 %, refresh by 12 % with a quarter turn, the chevron of more offers slides down by 2 px.
- **The buttons at the bottom of the tooltip of an offer** (owner, 2026-11-28): their label grows by 4 %, without a change of shade; the bolt of an offer of instant buyout lights up while **Check on trade** is under the pointer.
- **What slides**, the mark under the tab of the settings and the white pill of the log in the bug report, takes 0.22 s and slows down at its end, without an overshoot (owner, 2026-11-04).
- **A category of the market opens** in 0.46 s, its title first, then its rows one after the other, while the one left folds in 0.15 s, and the bars of a currency rise in 0.3 s, both slowing down at their end (owner, 2026-12-29).
- **The veil over the game** shows and goes at once: a fade would draw its window several times (owner, 2026-12-20).
- **The keyboard focus** has no design of its own, the default of the toolkit is kept.

## Features

### Item detection

#### Clipboard watching

- The application watches the clipboard while it runs, without needing the focus: the player copies the item in the game with Ctrl+C, and the window updates.

#### Advanced copy and in-game trade

- **The advanced copy** is the one read: the `{ … }` header of each implicit and explicit modifier gives its affix, its tier and its ranges. The game writes it with Ctrl+C as with Ctrl+Alt+C.
- **An item copied from the in-game trade** (another player's listing) comes without these headers, some of its lines marked: `(implicit)`, `(rune)`, `(enchant)`, `(fractured)`, `(desecrated)`, `(crafted)` or `(mutated)`. It is read all the same, its tiers and its ranges found as told below.

##### Marks and sections of the in-game trade

- **A marked line** has the origin or the kind its mark tells, `(mutated)` being the Vaal modifier of a corrupted unique. An unmarked line is an explicit modifier, but in a section with a line marked `(implicit)`, `(rune)` or `(enchant)`: every line of the section is then of that kind, the game maybe marking a modifier of several lines on its last line only.
- **A section that mixes one of these three marks with another mark**, a format never seen, isn't read, is never taken for the explicit modifiers, and writes a warning to the log.
- **The explicit modifiers** of an identified item are the first section without these marks after the item level, and only it, when:
  - a line has a number, unlike a description;
  - or each of its lines is a stat of the game data, the only modifier of a magic waystone maybe having no number;
  - or, for a unique, another section follows it, its flavour text ("Reflects opposite Ring" of Kalandra's Touch).
  - Otherwise the item is read without explicit modifiers: a magic item whose only modifier was removed keeps its description.

##### Tiers of a rare or magic item

- **The affix and the tier** of each explicit line are found from its value, in the modifier tables of the base. How the lines are read, the bounds of the search and its measures are in [Game data](docs/game-data.md#reading-a-copy-of-the-in-game-trade).
- **When the application can't tell, it doesn't decide** (owner, 2026-11-10): a line has no tier rather than one that may be wrong, shown as sure.
- **Each line is read alone**, unless a line would then have no tier, or the item more prefixes or suffixes than it can, or two fractured modifiers (a Fracturing Orb fractures one only). Lines that follow each other are then read together, as the hybrid modifier their values fit.
- **Lines that pure modifiers hold alone and a hybrid holds together** stay without tier while the item has room for either reading, whether they follow each other or not: `30% increased Energy Shield` and `+30 to maximum Life` of a helmet are the pure T6 and T8, or their hybrid T3.
- **A hybrid whose lines are apart**, the copy sorting its lines by stat, is never shown as one modifier: its lines stay without tier ([backlog.md](backlog.md)).
- **A stat on two lines**, their marks being different (`172% increased Physical Damage` and `79% increased Physical Damage (desecrated)` of a bow), is never two modifiers of one type, which an item can't have: one line is the pure modifier, the other a hybrid with the lines next to it. Where each can only be the pure one, both stay without tier.
- **A value in two tiers** takes the worst of them, among the tiers the item level allows. A crafted line that none of those holds is read among all of them: an essence adds its modifier in its own tier, whatever the level of the item.
- **A line a prefix and a suffix both hold** (`18% increased Rarity of Items found` of a helmet) keeps the affix the item has room for, or both while it has room for either.
- **When the lines read alone overflow the room of the item**, a line keeps its tier only if every reading that fits gives it the same. When none fits, the tables are out of step with the game: the tiers stay shown, with every affix.
- **A sanctified item** gets no tier: each of its values can have left its tier, for the tier next to it too (owner, 2026-11-11). Its lines show neither tier nor bar, a note saying why ([Items from the in-game trade](#items-from-the-in-game-trade)).

##### Lines that add up two modifiers

- **The game writes two modifiers of one stat as one line**, without the details: the `258% increased Physical Damage` of a bow is a pure 179% and the 79% of the hybrid with `+195 to Accuracy Rating`, whose line stays apart.
- **Such a line is split** into the two modifiers whose values add up to it, when no other reading holds it and only one way fits the affixes the item can have.
- **Two ways that differ by two neighbouring tiers of one part** are one split, with both tiers of that part. A part in three tiers leaves the line without tier.
- **In doubt, no tier**, for the line and the other lines of its hybrid: when it splits in other ways (`30% increased Rarity of Items found` of a tiara, the prefix T1 and the suffix T2, or the T2 and the T1), or when another reading of the item reads these lines otherwise ([The other readings and their doubts](docs/game-data.md#the-other-readings-and-their-doubts)).
- **When the application can't look at every way** within its bounds, no line keeps its tier, and the log says so.

##### Ranges of a unique

- **A unique copied from the in-game trade has no range**, so that nothing tells whether a line varies. Its ranges come from the price database, which writes them with the modifiers of each unique, in the answer downloaded with the prices.
- **Each line is matched** with a modifier of the database by its stat, or by an id of the trade site they share, so that a French copy gets its ranges too. Of two lines of one stat, each takes the modifier whose range holds its value.
- **A range of one value** is a line that never varies, when it is the copied value. Otherwise the database wrote the value of one copy, and the line gets no range.
- **Only a line of one number** gets a range, the database writing those of `Adds # to #` wrong.
- **A line with a number that gets no range** is a filter unchecked at its value, without bar nor range, since nothing tells whether it varies (owner, 2026-10-30): the Vaal modifier, a line added by a patch, a range across zero, and every line of a unique the database doesn't list, or before the prices arrive.

##### Lines without tier and items read as usual

- **A line whose tier can't be found** (a value no tier holds, a stat the tables don't know) keeps its filter, without tier nor bar, with a word saying why on a copy of the in-game trade.
- **What both copies write the same** is read as usual: the currencies, the gems, the items without modifiers, the unidentified items without implicit, and the runes and the enchantments, which have no header in either copy.

#### Price-check hotkey

On Linux and Windows. None on macOS, on standby: the game has a client there since its version 1.0, but there is no Mac to test on (owner, 2026-12-13; [backlog.md](backlog.md), Features).

- **Ctrl+D pressed in the game** copies the item under the cursor, so that the player no longer presses Ctrl+C, and shows its price in the [window over the game](#window-over-the-game). The application sends Ctrl+C to the game, and the item arrives through the clipboard like a copy of the player: at the press of D on Windows, at its release on Linux, where the application gets every key until then.
- **Only in the game**: the key is taken only while the game is the active window, so that Ctrl+D stays to the others (in a browser, it adds a bookmark), the main window of the application among them.
  - The game is told by the class `steam_app_2694490` on Linux (Steam, through Proton), or by its exact title "Path of Exile 2" on both systems, never a folder of the File Explorer titled so.
  - The window over the game leaves the key taken, while a field is edited in it as on a single screen, where it becomes the active window: Ctrl+D still copies there.
  - While the desktop tells no active window, the key stays as it was. When the active window can't be followed, the key is taken in every window, written to the log.
  - The log tells the class of the window each copy went to, and of each other window the first time it is active, never its title (the page of a browser), so that a client of the game not known yet can be found there.
- **The keyboard is left as the player holds it**:
  - a Ctrl still held stays held; released already, it is pressed around C;
  - a Shift held (Ctrl+Shift+D) is released first, since Ctrl+Shift+C isn't the copy, then pressed again last;
  - an Alt held (Alt+D) stays held, Ctrl+Alt+C giving the same text: pressed again, it could stay held for the game when the player releases it meanwhile;
  - on Linux, a modifier of the hotkey released before its key, which the game didn't see, is released once more for it.
- **On Linux, the keys go through X11** (XWayland under Wayland), as the game run by Proton does: the hotkey isn't heard while a Wayland window has the focus.
- **On Windows, a game run as administrator** never gets the keys, and Windows doesn't tell it: the player copies with Ctrl+C.
- **A key taken by another application** leaves the hotkey off, told in the band of the warnings and in the settings ([Error handling](#error-handling)), and in the log once until it changes. It is tried again each time the game becomes the active window, so that the hotkey comes back once the other application quits.
- **The keys**, Ctrl+D by default, are chosen in the [settings](#settings), or written in the settings file (`[hotkey]`, `keys = "Alt+D"`), and shown in the empty window too.
  - A function key (F1 to F12), alone or with Ctrl, Shift or Alt; or a letter or a number with Ctrl or Alt, since it would type in the chat of the game without them. Never Ctrl+C nor Ctrl+Alt+C, which the hotkey sends itself.
  - Keys that can't be read or used give Ctrl+D, written to the log, the other settings kept.
  - New keys replace the previous ones at once, and the hotkey turned off gives its key back at once.

#### Copied texts and the last items

- **Only the texts that look like an item** are read: they start with the item class line of the game, in English or in French (`Item Class: `), and aren't longer than any item (16 KB or 300 lines). Any other copied text, a whisper copied by the application among them, leaves the last item shown.
- **The same item copied again** after another text shows again, with the latest known price. Copied twice in a row with Ctrl+C, it leaves the same text in the clipboard, and the window as it is.
- **The last 50 items copied are remembered**, known by their exact copied text, with their filters as the player set them ([Stat filters](#stat-filters)) and their last offers ([Offers block](#offers-block)), with Ctrl+C as with Ctrl+D, in both windows. One of them copied again comes back as the player left it, with the latest known price, and goes back to the first place; one item more makes the oldest one forgotten. They are kept from one launch to the next, but for their offers ([Item History](#item-history)).

#### What is read from the copy

- The item class, the rarity, the name, the base type (without "Exceptional" nor "Superior"), the stack size, the item level, the quality (with its kind for a catalyst), the sockets, the requirements, the granted skill, the damage and the speed of a weapon, the defences of an armour piece, the properties of a waystone, the level of a gem (the number only of `Level: 20 (Max)`), the states, and the modifiers with their tiers and ranges. The words of each language are in `src/item/labels.rs`.

### Window layout

From the top: the title bar, the band of the warnings when there are any, the band of the tabs, the content of the one shown in one column, and the status bar. The wider layouts are step 25 of the [roadmap](roadmap.md).

- **Title bar**, in place of the one of the system: the emblem, the league block, then on the right the icons Report a bug, Settings, Minimize and Close. No Maximize, which a narrow window doesn't need. Its empty space moves the window, whose edges still resize it.
  - **The emblem** goes back to the tabs from any screen, like the logo of a site to its home page, and closes the list of the leagues. Its tooltip: "Home".
  - **The gear** opens and closes the [settings](#settings), **the bug** the [bug report](#bug-report).
- **League block**: the name of the league on the color of its mode, blue for softcore, red for hardcore, the only sign of the mode on screen. Its tooltip says it: "Softcore · Change the league".
  - **The names**: a hardcore league goes without its "HC " prefix, and both permanent leagues read "Standard".
  - **By default**, the first current softcore league of the price database.
  - **A click** opens the list of the leagues under the block, its chevron turned down: a line per league, softcore on the left and hardcore on the right, each on its color, the current ones first, the permanent ones last, the chosen one lighter. A name too long is cut with "…", and shows whole in its tooltip.
  - **The list closes** at a league chosen, at a click elsewhere or at Escape.
- **Status bar**: the age of each source, "poe2scout 12m ago · GGG trade 2m ago", which grows by itself.
  - **The prices**: "poe2scout 3h ago (offline)" while the price database can't be reached, "poe2scout 3h ago (unreadable)" while its answer can't be read; "poe2scout: downloading prices…" during the first download of a league, "poe2scout: no prices yet" when it failed.
  - **The trade site**: "GGG trade: next search in 4m" during a wait of more than a minute.
  - **While the settings are open**, the version and the author in place of the ages ([Saving and status bar](#saving-and-status-bar)).
- **Warnings**: a dark yellow band right under the title bar ([Error handling](#error-handling)), a line per warning. One too long for a line puts each of its sentences on a line of its own, so that none is cut in the middle (owner, 2026-11-18).
- **The size and the place of the window** come back at the next launch, on a screen still connected.
- **Before the first item**, over the emblem: "Copy an item in the game with Ctrl + D. The price shows up here." Under it, in weak text, the most discreet place (owner, 2026-11-01): "Play in windowed fullscreen: in fullscreen, the game lets no application copy the item or show its price over it."
  - **The keys** are those of the hotkey, and Ctrl + C wherever it doesn't copy (macOS, turned off, its key taken, unable to listen), so that the window never invites to press a key that does nothing.
  - **With a history kept**, the same invitation, but for its note, is over the list ([Item History](#item-history)).
- **During the first download of a league**, the invitation would be wrong. In its place: "Downloading the prices of Forbidden Rites", a bar that grows with each request, and a sentence drawn at random at each download, among ten ("Counting the Exalted Orbs one by one…"). An item copied meanwhile shows normally.

### Item History and Market

The main window has two tabs (owner, 2026-12-28), in the style of those of the settings; the window over the game has none. Item History is the one shown at the launch (owner, 2026-12-30). The approved [mock-up](docs/mockups/narrow-styles.html) is the reference of their look.

#### What both tabs share

- **A row unfolds in place** at a click anywhere on it, and folds at the next one. Opening one folds the one that was open. The open one stays lit, in the gray of the hover, and a dark gap closes what it unfolds.
- **No chevron on a row** (owner, 2026-12-28): the pointer over it tells that it opens. The title of a category alone has one, to the side while folded, down once unfolded.
- **The title of what is open** (an item, a category, a currency under the title of its category) stays at the top while its content scrolls, so that it folds from anywhere.
- **The same columns**: the name, the price, then a weak detail (the age of the copy, the change of the price). The backgrounds alternate from the first row.
- **A price is never written twice**: an item open shows it in its block, no longer on its row.
- **Every row is in the list**, scrolled with the wheel: the double chevron is kept for the offers, where it asks the trade site for more (owner, 2026-12-29).
- **A price of low reliability**, on fewer than 10 units exchanged in the last hour, is in weak gray with its change; once unfolded, its volume is in the yellow of the warnings. More than half of the currencies stand on so few (355 of 638 on 2026-11-09).
- **The tooltip of a row** tells only what the row doesn't, after half a second (owner, 2026-12-29): why its price is gray, "Low reliability: 3 exchanged in an hour", "none exchanged in an hour" without any, since poe2scout counts units and not trades, unless it is open, and its whole name when the window cuts it.

#### Item History

- **The last 50 items copied** (owner, 2026-12-29), the last one first, each on two lines: its name, then its base, since the name of a rare says nothing alone; the class of an item named by its base ("Rings"), with the level of a skill gem, which its block loses with its title ("Skill Gems · Level 19"; owner, 2026-12-30); "Unidentified" for one that is. An item copied less than a minute ago is "<1m" old.
- **Without a price, a row says why** (owner, 2026-12-30): "Not searched", then "Searching…" or "No estimate" for an item to estimate; "No price yet" for another one; "3 possible" for an unidentified unique, whose base has several (57 of 421 on 2026-12-28), without the range of their prices, which says nothing.
- **An item that can't be read** (owner, 2026-12-30) has its message over the list until the next copy: neither kept nor counted, so that a change of the game never fills the list with them.
- **An estimate whose offers aren't kept** (owner, 2026-12-30), after a launch or another league, tells its age in the offers block: "Searched 1d ago. Search again to see its offers."
- **The price is that of the copy** (owner, 2026-12-30), for a unique as for a currency, or the first one known after it: the age on the row tells when, and a new copy or a new search brings it up to date.
  - **A price already more than an hour old at the copy** (owner, 2026-12-30; the first ones of a launch, or offline), or read while the prices download, gives way to the next ones: poe2scout gives new ones every hour.
  - **The uniques an unidentified item can be** (owner, 2026-12-30) have the latest known prices: none of them is its price.
  - **Another league chosen** prices the open item again; the others keep the price of their copy, without a word on their league (owner, 2026-12-30).
- **Kept from one launch to the next** (owner, 2026-12-29): the text copied, the time of the copy, the filters and the last estimate, never without its filters; the price of the copy too, with the days and the volume of a currency. Not the offers, out of date by then.
  - **At the launch** (owner, 2026-12-31), every item is folded: the last one open would fill the window with a price of the day before.
  - **The invitation to copy is over the list** (owner, 2026-12-31), at its head, where the next item will open: "Copy an item in the game", under it "The price shows up here.", and the keys at the right. It scrolls with the list, and stays until the first copy, one that can't be read too, whose message takes its place: no cross, and an older item opened or an Undo leaves it there.
  - **The last item copied, still in the clipboard at the launch**, is no new copy: it stays folded, with its price and its estimate, or cleared. Another one, copied while the application was closed, shows as a copy.
  - **A price that would still give way to the next ones** is kept as it is (owner, 2026-12-31): they may come days later. An item without any takes the first one known.
  - **A list cleared** stays cleared, without its Undo (owner, 2026-12-31).
  - **An item whose lines are cut otherwise**, at the launch (a new version of the application) or when the names of the trade site arrive, loses the filters of its lines, and its estimate with them.
  - **A copy dated later than the launch**, the clock of the system having been ahead that day, is dated of the launch, its search too (owner, 2026-12-31): it would read "<1m" until the clock catches up.
- **A price of low reliability** is gray on the row of an item too (owner, 2026-12-30): a unique or an estimate on fewer than 5 offers, in the words of the [price block](#price-block) in the tooltip.
- **An item copied** brings this tab back, at the first place and open, with its blocks: the item, the price, the offers.
- **An older item opened** keeps its place in the list: a new copy alone brings it to the first one.
- **A currency** unfolds as in the Market tab, with its price, its days and its volume at the time of the copy; under its name, its category in the language of the interface, or its class when the application doesn't know it yet.
  - **A stack** is worth the whole of it, in the orb it reads best in, and so is "Also worth"; under its name, "Stack of 7 · 5.24 ex each", the price of one, that of its bars, of its change and of its offers; "Stack of 7 · 347 = 1 div" when that price is turned around.
  - **Without a price**, its name, then why ([Special cases](#special-cases)).
  - **An orb under the pointer**, or its amount, has the tooltip of the [price block](#price-block).
  - **Without its effect** (owner, 2026-12-29): the game shows it on the item.
- **Clear history** (owner, 2026-12-28) is in a band over the list, across from the number of items ("24 items"), always in view: red under the pointer, without a question nor a tooltip. The invitation of the first launch comes back, with a bubble: "24 items cleared.", **Undo**.
  - **The bubble stays until the next copy read** (owner, 2026-12-30), without a cross nor a delay: that copy forgets the items cleared for good; one that can't be read, which isn't kept, leaves them.
  - **The item still in the clipboard**, copied again with Ctrl + C right after, stays cleared (owner, 2026-12-30): nothing changes in the clipboard, and reading it again would bring the item back at once, without its Undo. The hotkey copies it.
- **Before the first item**, the tab shows the invitation of the [window layout](#window-layout).

#### Market

- **From the top**: the search, **Popular**, then the categories of the currency exchange of the game, each with the number of its currencies. They aren't always the groups of the trade site: Omen of Light is of Abyss, not of Ritual. Popular alone is open at the opening; one category is open at a time.
- **Without the prices of the league yet** (owner, 2026-12-30), their download shows in place of the list, or "Prices unavailable, retrying…", as in [the market over the game](#the-market-over-the-game).
- **Popular** holds the Divine, the Chaos and the Exalted Orbs, which stay in their category too. Its ground is slightly orange, since it isn't a category of the game (owner, 2026-12-29).
- **The categories**: Currency, the most looked at, then the others from A to Z in the language of the player (owner, 2026-12-29): Abyss, Atziri's Temple, Breach, Conquerors, Delirium, Essences, Expedition (with Verisium), Fragments, Idols, Lineage Gems, Ritual, Runes, Soul Cores and Uncut Gems.
- **The title of a category**: its name, the number of its currencies and its chevron, on one gray out of two, without any image (owner, 2026-12-30: the two grays are enough).
- **A category opened** goes up under the search, wherever it was, and its rows rise after it, so that the prices are always found at the same place; folded, it goes back to where it was clicked, as near as the list allows (owner, 2026-12-29).
- **A category open** shows its currencies from the most exchanged, without a sort menu: the units exchanged in the last hour, at the median price of the last 7 days, so that one wrong price moves no row (owner, 2026-12-29). The rows keep their place when the prices refresh, until it is opened again, so that none moves under a click (owner, 2026-12-29); the results of a search too, until the text changes (owner, 2026-12-30).
- **The search**, "Search a currency or a category", a flat band as wide as the window, looks in every category, and its results take the place of the list. It finds a name whatever the accents, the case and the punctuation ("jewellers" finds the Jeweller's Orbs), but two words that a hyphen or a French apostrophe separates are typed apart: "uul netol", not "uulnetol".
  - **Their order**: the names that start with the text typed, then those with a word that does, then the others, a name found in the other language among them, each from the most exchanged.
  - **A category** (owner, 2026-12-29), found by the start of a word of its name, in either language: the rest of its currencies come after the names, under its own in weak text. No currency of Ritual or Delirium has the name of its category in its own, and a single one of Abyss.
- **A row**: the icon of the currency, its name, its price, its change over the last 7 days in the orb of that price, however large. A currency without a price reads "No price yet", and isn't listed when the trade site no longer lists it either, but for the lineage gems, none of which it lists; one whose only day of prices is today has no change.
- **The orb of a price** is the one it reads best in: Divine Orbs from 2, else Chaos Orbs from 1, else Exalted Orbs. When two or more make one orb, the price is turned around: "4.2 = 1 ex". No currency is priced in itself: the Divine Orb is in Chaos Orbs, the Chaos Orb in Exalted Orbs, the Exalted Orb in Divine Orbs ("347 = 1 div"), a stack of them in Chaos Orbs until it makes 2 Divine Orbs.
- **A currency unfolded** (owner, 2026-12-29):
  - **on the left, a bar per day for 7 days**, the older the fainter, the last one, the price of the row, in the color of the change, gray for a price stable, of low reliability or without a day before. A price that moves by less than 10 % stays nearly flat, and a day without a price leaves its place empty.
  - **under the bars**, the price of the first day on the left, "Dec 22: 509 div", that of the bar under the pointer in its place, and the last date on the right. Dates, never "7 days ago" nor "now": the history keeps them for days.
  - **on the right**, "Also worth", its price in the other orbs, from a hundredth of one, and "Exchanged", the units exchanged in the last hour, "180/h", the same in every language, or, in its place, on the day of the bar under the pointer, "4.4K": the days are downloaded with the prices, where the last 24 to 72 hours would take a request for each currency.
  - **at the bottom**, the search of the offers, as under an item, whose offers come there, without **Check on trade** (owner, 2026-12-29): they give a look at the prices asked before going to Ange, whose currency exchange sells at once in the game, where the trade site takes many more steps.
  - **Its offers are kept** (owner, 2026-12-30) when it folds, until another league or the end of the session: each search counts in the limits of the trade site, and their age is told. An answer goes to the currency that asked, even folded since, and a search that failed is forgotten, as for [an item copied again](#no-offer-and-items-copied-again).
  - **A lineage gem** (owner, 2026-12-30) is searched there as the other currencies, from half its price: its offers have neither tooltip nor suspicious ones, both compared with an item copied.
  - **Another category opened, or another text searched**, folds it.

### Window over the game

On Linux and Windows, the [hotkey](#price-check-hotkey) shows the price in the game, beside the item (owner, 2026-11-01). How each system does it, and what was tried in the game, is in the [technical choices](docs/technical-choices.md).

#### Opening, content and place

- **Every Ctrl+D opens it**, even on the item it already shows; on another item, it moves beside that one. On an empty cell, nothing opens ([the market](#the-market-over-the-game) from v0.7.0).
- **A marker in the clipboard**: just before the copy, the hotkey replaces the item in the clipboard with "Exile Market: copying an item from the game", kept out of the history of the clipboard, since the same item copied again would change nothing in it. Any other text stays. When the game copies nothing, the marker stays in place of the item.
- **When it can't open at the right place**, the item only shows in the main window, and an open window over the game closes rather than show it beside another item: the pointer or the window of the game can't be read, or the clipboard can't be prepared. When the clicks that close it can't be read, it no longer opens, written to the log.
- **A Ctrl+C** only updates the main window, and closes the window over the game, which would show an item beside one it isn't (owner, 2026-11-01).
- **What it shows**: the item, the price and the offers of the main window, with the same actions, at the width of the narrow layout, without the title bar: the league can't be changed there. Its status bar has the ages of the sources on the left, and on the right the league on the color of its mode, not clickable. The main window shows the same item and keeps its place, minimized or not.
- **A currency** (owner, 2026-12-29) shows there as in the [Item History](#item-history), the change of its price in place of the age of the copy, rather than the item and price blocks: its days and its volume are always in view, without a button, in a lower window. No search of the market in it, which would take the keys of the game at each currency copied.
- **Where**: beside the panel of the game the item is in, which it never covers, left of the inventory for an item on the right half of the game, right of the stash otherwise. Its top is level with the pointer, the application not knowing where the item starts, and moves up as much as the window of the game needs.
- **As high as its content**, which grows with the stats shown, up to the height of the game; past it, its content scrolls.

#### Focus and keyboard

- **The game keeps the focus and the keyboard**: a click in the window stays in it, and the keys go to the game, but while a min or max field is edited, or [on a single screen](#on-a-single-screen) on Linux.
- **On Windows, a click in the window takes the focus** for a moment: the window gives it back to the game once the button is released. A click that opens a link (Check on trade) leaves it to the browser, one in a field keeps it. When Windows refuses to give it back, a click in the game does.
- **A click in a min or max field** gives the keyboard to the window, so that the number typed doesn't reach the game (its flasks and charms). The status bar says it, in the color of the text, in place of the ages: "Keys go here · Esc: back to the game" from v0.7.0 (owner, 2026-12-29), the longer line of today being cut beside the name of a long league. Enter gives them back too.
- **The game gets the keyboard back** as soon as no field is edited: Enter, Esc, a click elsewhere in the window, the window closed. The number typed is settled as when the player leaves the field. A keyboard that went to another window meanwhile (a click in the main window, Alt+Tab) stays there.
- **Ctrl+D while a field is edited** gives the keyboard back to the game before the copy, and leaves the field. When Windows refuses, nothing is copied, so that the clipboard keeps what the player had in it.

#### On a single screen

On Linux, on a single screen in windowed fullscreen, the game holds the pointer: the window over the game would get neither the hover nor the clicks. The game lets the pointer go once another window is the active one (owner, 2026-11-07).

- **The window becomes the active window** of the desktop while the game holds the pointer, looked for when it opens and for 3 seconds after. The game stays above the taskbar.
- **The keys then go to it**, not to the game, which its status bar says the whole time: "Keys go here · Esc: back to the game" from v0.7.0 (owner, 2026-12-29), the two longer lines of today being cut beside the name of a long league.
- **Esc closes it**, and the game is the active window again. A first Esc leaves the field edited, or closes the tooltip of an offer.
- **Every other key does nothing**, unless a field is edited: the keys of the game (Tab its map, Space its dodge, 1 to 5 its flasks and charms) neither move in the window, nor press its buttons, nor type. Alt+F4 does nothing either, and Ctrl+C copies nothing.
- **Ctrl+D still copies**: the game is made the active window for the copy, then the window opens on the new item. On an empty cell, a window not pinned becomes the active one again about two seconds later.
- **When the desktop refuses**, the window behaves as on two screens, written to the log, and tries again at the next opening.

#### Closing

An action of the player always closes it, so that it has no Close button.

- **A click outside it**, in the game or in another window; a tap or a long press on a Windows touchscreen counts as a click. The click reaches the game too, unless the window is pinned ([The veil over the game](#the-veil-over-the-game)).
- **The game left** (owner, 2026-12-14): another window made the active one (Alt+Tab, the main window of the application, the browser that Check on trade opens), or the windows of the game gone, without the 5 seconds of Close with the game ([Settings](#settings)). The keyboard and the active window stay where the player went, and an item that arrives after only shows in the main window.
  - **Never because of its own windows**: one of its fields edited, or the window itself made the active one.
  - **It is the rule of the hotkey**, heard only in the game: the window stays open only where Ctrl+D would open it. While the desktop tells no active window, both stay as they were; a click outside and the game closed still close the window.

#### Closing by moving away

The click outside that closed the window reached the game too: an item picked up, the character moved (a player and the owner, 2026-12-19). With the setting **Close when the cursor moves away**, on by default ([Settings](#settings)), the window lives in two states (owner, 2026-12-20):

- **Opened** by Ctrl+D, it closes 300 ms after the pointer left the zone that keeps it, unless the pointer comes back in the zone: two cells of the inventory around the point where Ctrl+D was pressed, a cell and a half around the window, and the way between them, as in the menus of the desktops. That the pointer went in the window changes nothing (owner, 2026-12-31: the window was lost without wanting it, above all just past its edge).
- **Pinned** by a click or a turn of the wheel in it, it stays wherever the pointer goes, until a click outside it.

In each state, the game left closes it, and Ctrl+D on another item opens it there. A pointer already away when the item arrives closes it after the same 300 ms. The setting counts from the next opening, on another item too.

##### The veil over the game

- **While the window is pinned**, a veil darkens the game under it ([Visual style](#visual-style)). A click on it closes the window and the veil, and never reaches the game, neither its press nor its release, at which the game picks an item up.
- **The veil never takes the focus**: the game keeps the keyboard. Where the window over the game had it, the game gets it back after the click.
- **The next click is the game's**, the second one of a double-click too (owner, 2026-12-25: a known limit). On Windows, the veil takes one click per answer of the interface, so that a frozen interface doesn't take every click of the player from every program.
- **The wheel and the side buttons** close nothing: on Linux, the veil takes them; on Windows, they go to the game, as its keys do.

##### Ctrl+D and Esc while pinned

- **Ctrl+D** closes the window and the veil, then copies the item under the pointer and opens on it: one press, as everywhere else. On an empty cell, both stay closed. With the pointer in the pinned window, what is copied isn't settled ([backlog.md](backlog.md)).
- **Esc** closes the window and the veil. Where the game has the keyboard (Windows, two screens on Linux), the application takes the key from it only while the window is pinned, or the game would close its panels instead. While a field is edited, a first Esc leaves it.
- **Esc stays the game's** there while the window isn't pinned, with Ctrl, Shift, Alt or Super held, or when another application holds the key, written to the log.

#### Display mode

The game must be in windowed fullscreen or in a window. In exclusive fullscreen, Ctrl+D copies nothing and D reaches the game (checked by the owner on 2026-11-01). The empty window, the README, the download page and the release notes say it.

#### The market over the game

Built in v0.7.0 ([roadmap](roadmap.md)): until then, nothing opens without an item. Settled by the owner on 2026-12-28 and 2026-12-29; the approved [mock-up](docs/mockups/narrow-styles.html) is the reference of its look.

- **Ctrl+D with no item under the cursor** opens the search and the rows of Popular of the [Market tab](#market), with the same unfolded block, over the status bar: neither tabs nor categories, so that it hides little of the game; the search finds a category too. An item that comes later takes its place.
- **Where**: on the right of the cursor, on its left near the edge of the game, its top level with it, or higher when ten results wouldn't fit under it. This place is chosen once, so that the search never moves while the player types; a currency unfolded past the bottom scrolls into view.
- **The hotkey pressed again with no item under the cursor** opens it anew beside the cursor, its search emptied (owner, 2026-12-31), as another item moves the window beside it.
- **The search has the keyboard from the opening**, without a click. Should Windows refuse it, a click in the search gives it.
- **The first letter typed pins the window**, as a click in it does: the cursor may leave, and the veil shows. Before it, the window [closes by moving away](#closing-by-moving-away), so that a Ctrl+D missed in a fight soon gives the keys back.
- **While text is typed**, the results take the place of Popular, ten in view, the others with the wheel. Without any: "No currency found for “anul”".
- **Enter** unfolds the row in gray, and folds it again: the first result, then the one ↓ and ↑ or the cursor go to. None is in gray at the opening. The search keeps the keyboard, for another name.
- **Esc** closes the window at once, whatever is typed, and gives the keyboard back to the game.
- **The status bar** says where the keys go with the line of a [single screen](#on-a-single-screen), and shows the ages of the sources while the game has the keyboard.
- **Without the prices of the league yet**, their download shows in place of the rows, or "Prices unavailable, retrying…".
- **Its key** is that of the price check, or one of its own ([Hotkey](#hotkey)).

### Item block

#### Name and base

- **The name of the item**, in its rarity color, as the game writes it ("Exceptional Chiming Staff").
- **Check on trade**, a pill at the top right, opens the browser on the search for this item in the selected league, on the trade site of the language of the item, among the sellers of the setting **Sellers** ([Settings](#settings)): a unique by its name and base type, the others by their base, with the filters as the player left them. None for an item of the currency exchange, bought at once from Ange in the game ([Market](#market)). No pill while the league, or the base of a magic item, isn't known.
- **Under the name**, the base type of a rare or unique item, with "Exceptional" for an exceptional base, then the item class in gray: "Wanderer Coat · Body Armours". The class alone for the other items, named by their base.
- **A waystone** is named without its tier ("Burning Waystone"), its base and its tier under it, "Waystone · T12", without its class, which only repeats its name. A magic waystone whose base isn't known yet (the names of the trade site not downloaded) shows as any magic item, its tier in its name.
  - The color of the tier tells its band at a glance, here and on the bar of its tier in its filters (owner, 2026-10-31): T1 to T5 white, T6 to T10 the yellow of the warnings, T11 to T15 the orange of tier 1, T16, a corrupted waystone raised one tier, the corrupted red.
- **A skill gem** has its level after its class, "Skill Gems · Level 2", in a color that tells its top levels (owner, 2026-11-01): up to 19 white, 20, the highest of the gem itself, the orange of tier 1, 21, raised by the corruption, the corrupted red.
  - Its tags take the same colors: a quality of 20 % orange, above it red; 5 sockets, the most a gem has, orange. Not on the other items, where a quality of 20 % is usual.

#### Facts and tags

Under the base type, the facts the item has, in this order.

- **The main values of its base**, the most important when choosing a weapon or an armour, each label in gray and its number in white bold:
  - of a weapon, its DPS, of each kind it deals: "Physical DPS **245**  Elemental DPS **44**";
  - of an armour piece or a shield, its defences, "Armour **412**  Evasion **380**", the label in the color of the attribute the defence comes from (Colors), the block of a shield in gray; a runeforged base ends with its **Runic Ward**, in sky blue, a defence without attribute;
  - of a waystone, its properties, as the game writes them, "Item Rarity **+11%**", so that they stay in sight with the stats folded (owner, 2026-10-31). A name too long is written short, "Revives", the name of the game in its tooltip.
  - The values are those of the game, with the quality, the modifiers and the runes: the tooltip of a DPS says it, not to take it for the DPS of the base.
- **The skills it grants** (a staff, a shield).
- **The requirements**, always visible, in gray, each attribute in its color as in the game: "Requires Level 65 · 145 Dex".
- **The tags**: its states, its quality (`Q 20%`), its sockets (`2 sockets`), its item level (`ilvl 81`) and its stack (`Stack 7/20`). The tiers and the open affixes show in the stats only.
- **The state tags** Corrupted, Twice Corrupted, Sanctified, Fractured and Mirrored are filters of the offers search ([Usual sockets, special modifiers and states](#usual-sockets-special-modifiers-and-states)), which a click lights or turns off: gray at first, then in the light color of the state on a dark background of the same hue. The tooltip says what the tag searches, "Corrupted or not" gray, "Corrupted offers only" lit; Twice Corrupted gray reads "Corrupted or not" too. The other tags, Unidentified among them, aren't clickable.

#### Stats

- **Show 6 stats**, a pill that counts the modifiers (**Show filters** for an item without modifiers), unfolds the stats and then reads **Hide stats** (**Hide filters**). They stay unfolded for the next items copied, until the player folds them, not from one launch to the next.
- **On its row**, the number of active filters ("3 filters"), when the row has room for it; with the stats unfolded, **Uncheck all** and **Reset** at the right end, before **Check on trade** in the item history, or together on a row of their own under it when the window has no room for all (French; owner, 2026-12-30), each only when it has something to do ([Changing the filters](#changing-the-filters-and-local-stats)).

##### Groups and layout of the stats

- **The groups**, each under a small title:
  - of a rare, magic or normal item and of a jewel, the filters of the item first (Stat filters): **Item**, then **Waystone**, **Defences** or **Weapon**, then **Pseudo**, the totals the trade site adds up from several modifiers, hidden by a [setting](#settings); then its modifiers, **Enchant**, **Runes**, **Implicit**, **Prefixes**, **Suffixes** and **Explicit**;
  - of a unique, **Enchant**, **Runes**, **Implicit** (those of its base) and **Unique** (its own, no prefix nor suffix);
  - of a skill gem, **Gem**.
- **In each group**, the modifiers that vary first, then those that never vary, those not revealed yet last. The lines of one modifier stay together.
- **"min – max"**, in small gray on the right of the first title, above the range fields.
- **A filter** starts with its checkbox. A stat of a unique that never varies isn't a filter, the name of the unique already fixing it: it starts at the left edge.
- **The text of a stat** takes four lines at most (owner, 2026-11-01: the longest French sentences show whole at the default width), cut with "…" past them, and whole in its tooltip.
- **A stat the game writes on several lines** is one text, its lines joined by a space, with one filter, bar, tier and origin under it, so that nothing comes between its lines. When two of its lines have a bar or a tier each ("Alternating every 5 seconds:" of a unique), it keeps a row per line.
- **The range field** has a column of its own on the right, which the text never runs under. The text of a line without range field runs over that column, so that it wraps less.

##### Bars, tiers and ranges

- **A modifier** is written in the modifier color of the game, without the "fixed value" marker of the game, too long for the narrow layout.
- **Its bar** tells where its value falls, only when its value varies: none for a line without number or of one possible value. On a rare or magic item, such a line is still a filter, without range field: a fixed implicit, "5% increased Movement Speed", searches every base that has it.
- **The bar of a unique**, and of an implicit modifier of any item, covers its range, written next to it: `40–60`. When a range comes from the price database ([Item detection](#item-detection)), a note under the stats says it: "The rolls are those of poe2scout." (owner, 2026-10-30).
- **The bar of a prefix or a suffix** covers every tier of the modifier on the base of the item, from the lowest roll of its worst tier to the highest of tier 1, so that a full bar means close to the best possible: it answers at a glance whether a roll is good, without knowing what a tier is (owner, 2026-11-19).
  - A line with several numbers takes the average of where each falls.
  - A line fixed in its tier ("+3 to Level of all Projectile Skills") has a bar when the other tiers roll other values.
- **Its tier and the range of that tier** follow the bar, `T2 135–154`: tier 1 in a vivid orange, tiers 2 and 3 in white, the others faint.
  - **A hybrid** reads as one modifier: its lines follow each other, each with its checkbox, its range field and its bar, and its tier with the ranges of all its lines goes under the last one, `T5 15–25 · 8–12`.
  - **A modifier of one tier only on its base** shows the range alone, `5–15`, its bar and its range field over it: its T1 would read as "the best" while it is "the only one". So does a modifier whose tier the game doesn't write (the Genesis tree of the Breach). Such are the modifiers of a jewel, of a lord of the Abyss, of the Breach, of a Perfect or corrupted essence, of a waystone and of a tablet.
  - **A fixed value** has its tier alone under it, "T2", not "T2 2", or nothing when it has no tier to show, in both copies: the number is already on the line (owner, 2026-10-30). A range of one value other than the value stays, "T2 30" under `29(30)% reduced Attribute Requirements`.
  - **A sanctified item** keeps the values and the tiers the advanced copy writes, a value outside the range of its tier too.

##### Origins and special lines

- **The origin** of a modifier follows the range of its tier, small, in its color: "T3 33–38 Desecrated", "Fractured", "Crafted".
- **The currency that added it** takes its place, in the cyan of the crafted modifiers, "Essence" or "Alloy", when the game writes no tier for it, so that a line without tier says why, in both copies (owner, 2026-10-31).
  - A fractured or desecrated modifier keeps its origin.
  - On a copy of the in-game trade, a line that is also an ordinary tier names no currency, and only a line marked crafted is read as an alloy's.
  - The alloy of a part of a line that adds up two modifiers is named after that part, the line then without "Crafted".
- **"Vaal"**, the word of the game in every language, in the corrupted red, follows the range of the Vaal modifier of a corrupted unique, in its group **Unique**: "100–150 Vaal".
- **A line of a unique written without header**, the same on every copy ("Reflects opposite Ring" of Kalandra's Touch), shows like a stat that never varies.
- **A desecrated modifier not revealed yet** is a line of its group without checkbox, "Unrevealed desecrated prefix" (owner, 2026-11-01), in the desecrated green on a faint band of that green, like the row of the game.
- **A line of a Time-Lost jewel** leaves out the words the game writes before it ("Small Passive Skills in Radius also grant"), a small tag, "Small" or "Notable", telling them after its range.

##### Prefixes and suffixes

- **Their fill** follows the title, "2 of 3 · 1 open": one of each at most on a magic item, two on a jewel or a rare tablet, three otherwise, with those a rune or an implicit adds or takes away ("4 of 4" with `+1 Suffix Modifier allowed`), ten at most either way, so that a forged text can't freeze the application.
- **A corrupted rare waystone** shows its count alone, "Suffixes 6": the corruption adds one of each (4 and 4) or makes them all of one affix, and nothing can change it any more (owner, 2026-10-31).
- **The group Explicit**, after them, holds what belongs to neither: a line in doubt or without tier found, a line that can be a prefix or a suffix, a line that adds up one of each, and a modifier whose header the application doesn't know (after a patch), without tier nor bar.
- **While a modifier has no affix known**, the open places are a most, "1 of 3 · up to 1 open", since it takes one of them: each affix has at most the places it has left, and at most the places both have left less one. Nothing follows the count once none can be open (owner, 2026-11-18: "transparency is a good thing").
- **The open places** are a tag that a click lights, a filter of the search, on an item that can still be crafted ([The open prefixes and suffixes](#the-open-prefixes-and-suffixes)); plain words on a waystone and on a corrupted, sanctified or mirrored item.
- **An affix without a modifier** isn't drawn, unless that tag has a place to search: its title alone then, "Prefixes 0 of 1 · 1 open" over the suffix of a magic ring (owner, 2026-12-25).

##### Items from the in-game trade

An item copied from the in-game trade ([Item detection](#item-detection)) shows like one of the advanced copy, the tiers found looking like any other.

- **A note under the stats** tells where they come from, once a tier is found or a line is in doubt: "The tiers are found from the values." (owner, 2026-10-29).
- **An affix chosen since the prefixes or the suffixes are full** isn't told: the room of the item makes it certain (owner, 2026-10-29).
- **A line a prefix and a suffix both hold** goes into **Explicit**, without bar nor bounds in its range field ([backlog.md](backlog.md)), the tier and range of each one under the other, its affix after them in gray, "T1 16–19 Prefix", "T1 15–18 Suffix"; then its origin on a line of its own, the line having it whichever affix it is (owner, 2026-10-29).
  - The modifier of a lord of the Abyss names him, "Amanamu Prefix", so that a row without tier number reads as "the only one", not as an unknown tier (owner, 2026-10-30).
  - A tier without range is written in the style of its affix, "T2 Suffix", so that both read as one.
- **A modifier whose tier the game doesn't write** shows as in the advanced copy: the range of the tier its value is in, its bar and its range field over it, so that an item looks the same copied either way (owner, 2026-10-30). A fixed value of such a modifier has neither range field nor anything under it.
- **A line that adds up two modifiers** has no bar, and its range field no bounds: the tier and range of each part one under the other, a fixed value written too, never its amount, which the sum doesn't tell.
  - **The part of a hybrid** says "Hybrid" after its range, its tooltip naming the other side, so that two hybrids on one item can't be mixed up: "With +195 to Accuracy Rating" on that line; "With 75–79 of 258% increased Physical Damage" on the other lines of the hybrid, which have their bar and their range field over its tiers, its tier under the last of them.
  - **A prefix and a suffix added up** go into **Explicit**, the prefix first, counted in both fills: "T1 16–19 Prefix", "T1 15–18 Suffix". The tooltip of "Suffix" tells them from a line that can be either: "Added up with the prefix on this line" (owner, 2026-10-29). A hybrid among them says "Hybrid prefix" or "Hybrid suffix" (owner, 2026-10-30).
  - **A part in two neighbouring tiers** shows both over the range of both, "T1/T2 155–179", the worst alone being the least likely (owner, 2026-10-29).
- **A line without tier says why** in the place of its tier, small and gray, or a player could take it for a bug (owner, 2026-11-18):
  - **"Uncertain tier"** under a line in doubt, one word for every doubt, since the search doesn't tell which modifiers rolled. The note then adds the reason, seen without the pointer: "A tier is uncertain when several modifiers fit its value."
  - **"No tier found"** under a line whose value no modifier holds on the base (an item copied before a patch), its tooltip "No known modifier holds this value.". Under such a line marked crafted, "Crafted" alone, which already says why: the game data hold the crafts of the alloys only.
  - **No word** when the tiers weren't searched: the base of a magic item not known yet, or unknown to the game data. A sanctified item has a note of its own: "The values of a sanctified item can leave their tier: none is found."

##### Filters and lines the trade site can't search

- **A filter** has its checkbox on the left and its range field on the right ([Range field](#range-field)). The runes and the enchantment are filters too, unchecked, a rune being easy to change.
- **A line the trade site can't search** (a modifier a patch added, reworded or took out, or a line read wrong) isn't a filter: the "not allowed" sign, in the color of the warnings, takes the place of its checkbox, without range field nor count among the active filters. Its tooltip: "The trade site can't search this line." / "The offers may not have it."

### Price block

#### Uniques

An item of the currency exchange has a block of its own, in place of this one and of the item block ([Item History](#item-history)).

- **The price** in **Divine Orbs**, **Chaos Orbs** and **Exalted Orbs**, side by side, each with its orb icon, so that it is readable at any time of the league.
- **An amount too small to matter**, under 0.1 Divine Orb or 0.1 Chaos Orb, isn't shown, and the currencies left move to the left: an item worth 1 Exalted Orb shows only "1" with its orb, in the first column. The Exalted Orbs are always shown.
- **On the right of the title**, the number of offers behind the price ("23 offers").
- **The trend**, the change first, in green when the price rises and in red when it falls, without icon: "+4% over the last 3 days", "−11% over the last 7 days" (a real minus sign). It compares the price with the oldest known one of the last 7 days: fewer days for an item listed lately. Under 1 % of change, "Stable over the last 7 days" in gray; no trend without a past price.
- **The name of an orb under the pointer** (owner, 2026-11-06 and 2026-11-18): over the icon of an orb or its amount, in every price of the block, a tooltip writes its name, then in gray what one orb is worth in the others: "Divine Orb" / "1 = 712 Exalted Orbs", "Chaos Orb" / "1 = 70 Exalted Orbs", "Exalted Orb" / "712 = 1 Divine Orb". A new player knows which orb they see, the Greater and Perfect Orbs sharing the icon of their orb, and every player reads the rate of the day.
  - The rate is the one the prices of the block are converted with, from the price database ([Data sources](#data-sources)): over the last hour, not that of the instant at the exchange of the game.
  - It is written whole from 10, never cut short with "K" as the prices are, since a rate is read for its precision ("1 = 1049 Exalted Orbs"), and with two decimals at most under 10.
  - The tooltip is in the language of the interface, the name as the trade site writes it, while the currencies of the offers are named in the language of the item.
  - In the window over the game, it opens without taking the focus of the game.
- **A price that stands on too little** says it on a small line under the title, in the yellow of the warnings, with its reason: "Low reliability: 4 offers" on fewer than 5 offers, "no offer lately" without any.
  - A reliable price says nothing: a mark would promise what a price of the trade site can't (owner, 2026-11-17 and 2026-11-18).
  - The amounts stay as they are (owner, 2026-11-10).

#### Estimated price (rare, magic and normal items, jewels, skill gems)

- **Before the search**, the title is already **Estimated price**, with faint dashes in place of the three amounts, their orbs faint, then one line that leads with the action: "Search the offers below to estimate its price." (owner, 2026-11-21).
- **After the search**, the estimate is the median of the 5 cheapest similar offers, the suspicious ones left out, in the three currencies, with the number of similar offers found on the right of the title ("18 similar").
  - **How it is made**, on a line under it, with the range of the offers counted, from the cheapest to the dearest, which tells at a glance how far apart they are: "Median of the 5 cheapest similar offers, 2 to 3 div." The range is in Divine Orbs when the median reaches one, in Exalted Orbs under it; there is none when both ends are written the same, nor for one offer.
  - **With fewer than 5 offers counted**, the median of all of them: "Median of the 3 similar offers, 40 to 300 ex.", or "Price of the only similar offer.", and "Low reliability: 3 similar offers" under the title, as for a fixed price. Both count the offers of the median, the right of the title those found: "6 similar", then "Low reliability: 4 similar offers" when two are suspicious.
- **The offers are compared in Exalted Orbs**, with the rates of the price database, the trade site sorting them with its own: the Chaos and Divine Orbs at the rates the block shows, another item of the currency exchange at its price there, a Vaal Orb or a Mirror (owner, 2026-11-01).
- **An offer that isn't counted**, nor ever suspicious: without a price; in a currency the price database doesn't price (a Wombgift), or prices on fewer than 10 units exchanged in the last hour, some of these prices being absurd (a Lesser Charging Rune at 40,156 ex), even that of a Mirror in a thin league (owner, 2026-11-01); or of another kind of quality than the one searched ([List of offers](#list-of-offers)).
- **A suspicious offer** is under a quarter of the reference price, whatever currency it is in. That reference is the median of the first 10 offers, the answer to the search, those that aren't counted left out: it holds as long as fewer than half of them are bait, and doesn't move when the next 10 load.
- **Without an estimate**, the title and the dashes stay, and the line under them follows the search:
  - none while searching, since it would ask for a search already under way (owner, 2026-12-16);
  - "No similar offer is paid in a currency with a reliable price." when no offer is counted, some for their currency;
  - none after a search without any offer, or whose offers are all of another kind of quality: the offers block says what to do, or the kind of each offer;
  - the line before the search until the rates of the league are known.
- **A rare or magic item whose search has no filter that compares it** ([Filters that compare the item](#filters-that-compare-the-item)), a jewel too, gets no estimate: its offers are any items of its base, and the cheapest of them would read as its price (owner, 2026-11-10). They stay shown, none marked suspicious.
  - While its filters, as the player left them, compare none of its stats, the line under the dashes says "Check a stat that sets this item apart to estimate it.", before, during and after a search; nothing when none can be checked (an unidentified item, lines the trade site can't search).
  - A waystone of any rarity, priced first by its tier, a normal item and a skill gem keep their estimate whatever is checked.
- **The search block beats twice** when an item whose price block asks to search the offers shows, so that the eye finds where to click (owner, 2026-11-21): a ring of the white of the block spreads 12 px around it and fades, 0.7 s a beat, from 0.3 s after the copy. In both windows, at each copy of such an item before its first search, and only while the white search block shows: not during a wait, nor when the hotkey searches in its place ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)).

#### Special cases

| Situation | Behavior |
|---|---|
| Unidentified unique | The price of the unique of its base type, when it has only one. Otherwise, "Identify the item to get its price.", then the possible uniques with the price of each, in Divine Orbs from one Divine Orb and in Exalted Orbs under it, its orb with the tooltip above; "No offers" in gray for a unique without a price. Its offers aren't searched. |
| Fixed-name item missing from the price data | "No price found for this item in <league>." |
| Fixed-name item whose price isn't known yet | The reason, in one line: "The prices of <league> are downloading…" during the download of a league without a cache; without any known price, "Prices unavailable, retrying…" when the price database can't be reached and "Prices can't be read, retrying…" when it answers something the application can't read; "The French item names are downloading…" for a unique copied in French, or an unidentified unique, before the names of the trade site arrive. An item of the currency exchange doesn't wait for them, its names being embedded, but for one added since. |

### Stat filters

The offers search uses the stats of the copied item as filters, like the trade site, so that the offers found are comparable.

#### Uniques and the value of a line

- **Unique items**: each modifier with a range is a filter, checked, with the value of the copied item as its limit, whatever the setting **Filters start at**: the rolls of a unique set its price closely, and its offers are many. A modifier without a range is the same on every copy and isn't a filter. A legacy unique, rolled in a range that changed since, keeps its value: the range of its field is widened to hold it.
- **A line better lower** ("18% reduced Movement Speed", "increased Mana Cost", read from its words as in the tooltip of an offer) is searched with a maximum, its minimum left empty, so that the offers found are at least as good. Its bar still shows where its value falls in its range, so that it reads with the range written next to it.
- **A line with several numbers** is worth their average, as on the trade site: "Adds 24 to 51 Physical Damage" is searched at 37.5. A number the game always writes the same in the line is left out: "20% chance to gain Onslaught for 3 seconds…" is 20.

#### Rare and magic items

Every modifier of a rare or magic item or of a jewel is a filter that starts at a share of its value, to find comparable items and not only identical ones.

##### The number a filter starts at

- **The share** is a minimum at 90 % of the copied value, or a maximum at 110 % for a line better lower. The setting **Filters start at** (Settings) chooses it from 70 % to 100 %, and every 90 % and 110 % of this section and of the waystones follows it: at 95 %, a maximum at 105 %; at 100 %, the value itself.
- **Rounded** to the decimals of the copied number, two at most, to fit in its field: 12.2 gives 11, not 10.98. An average takes the decimals of its rolls: 37.5, from 30 and 45, gives 34. A long value may still overflow its field (12.34 gives 11.11).
- **Never beyond the copied value**: the item always passes its own filter.
- **A rune, an enchantment and what a corruption added** start at their own value, unchecked, a rune being easy to change.

##### Pseudo totals

The trade site adds up the lines of every group (implicit, explicit, rune, enchantment…) in totals, searched in place of these lines, in a group **Pseudo**. Each is checked, with a minimum at 90 % of the total, unless it doesn't compare the item ([Filters that compare the item](#filters-that-compare-the-item)): a Prismatic Ring whose resistances are those of its implicit. A total of zero or below isn't a filter.

- The **total elemental resistance**: fire, cold and lightning, each element of a line counted (`+10% to all Elemental Resistances` is 30, `+12% to Cold and Chaos Resistances` is 12 here and 12 in the chaos one).
- The **total chaos resistance**.
- The **total maximum life** and the **total maximum mana**, when the item has a line of life or of mana: each point of strength counts twice in the life, each point of intelligence twice in the mana, also from `+# to all Attributes`.
- A **total for each attribute** with a line of its own (`+# to Strength`, `+# to Strength and Dexterity`), `+# to all Attributes` added to it. `+# to all Attributes` alone is one total ("+10 total to all Attributes"), not three.
- The **total rarity of the items found**, last, with one modifier of it or two (owner, 2026-12-27): "32% total increased Rarity of Items found" for a ring of 15% and 17%, searched from 29, where two filters would let through a ring with one of the two. The trade site has no pseudo stat of it, but compares its ordinary stat by the sum of the prefixes and suffixes, fractured and desecrated too ([Trade site usage](docs/trade-site-usage.md)): the total counts those alone. An implicit, a rune, an enchantment or a crafted modifier has another id and stays a line of its own, so that the item always passes its own filter. No such total on a waystone nor on a tablet, whose rarity is that of the map.

##### Two modifiers of one stat

- **Two prefixes or suffixes of one stat**, both checked, fractured or desecrated too, are searched as one filter, since the trade site adds them up: an accuracy from 184 and another from 60 are searched from 244. So is the item rarity while the pseudo totals are hidden. A total checked with one of its lines stays a filter of its own.
- **An empty limit** adds nothing on the side of zero (the minimum of an increase, the maximum of a reduction), and leaves the sum without that limit otherwise; so does a line without number ("Loads an additional bolt").
- **A line of the sum left unchecked** only widens the limits, a reduction the minimum and an increase the maximum, since the trade site adds it up all the same: on a Time-Lost jewel, "20% increased Effect of Small Passive Skills in Radius" checked alone, from 18, is searched from -7 beside the 25% reduced of the larger radius.
- **Any other line** keeps the filter of its own fields, since two of them written the same may be two stats ([local and global stats](#changing-the-filters-and-local-stats)): those of a waystone, a tablet or a unique, an implicit, a rune, an enchantment, a crafted modifier, what a corruption added.

##### DPS and defences

- **The physical and elemental DPS** of a weapon, each kind it deals, in a group **Weapon**, with a minimum at 90 % of its value, rounded down. The physical one is checked; the elemental one too when it is at least the physical one, so that a weapon mostly elemental is compared with elemental ones. On a rare or magic weapon, a DPS that doesn't compare the item starts unchecked, and the elemental one is checked in place of the physical one when it alone compares.
- **The defences** of an armour piece or a shield (owner, 2026-12-26), in a group **Defences** right under the group **Item**: the armour, the evasion, the energy shield, the block and the Runic Ward it has, in this order, so that two pieces that reach one total by different lines are compared by it. Each has a minimum at 90 % of its value, rounded down, and no maximum, which would leave out better offers.
  - **Checked**: the armour, the evasion and the energy shield, each when it compares the item, and always on a normal item, priced by its base. **Unchecked**: the block and the Runic Ward.
- **The quality compared**: the trade site compares the armour, the evasion, the energy shield, the Runic Ward and the physical DPS at 20 % of quality, or at the quality of the item when it is higher or when the item is corrupted ([Trade site usage](docs/trade-site-usage.md)). The filter shows and searches that number, the item block keeping those of the game: a crown without quality that shows 333 and 93 is searched as "Armour: 399" from 359 and "Energy Shield: 111" from 99.
  - It is the lowest value the number shown can stand for (half a point under it), brought to 20 % and rounded down, so that the item always passes its own filter. For the physical DPS, each bound of the physical damage is brought to 20 % so, then averaged and multiplied by the attacks per second: a mace that shows 118 to 175 at 1.10 is searched as "Physical DPS: 193" from 173.
  - A sanctified or mirrored item, whose comparison wasn't measured, keeps its own number, as a corrupted one: too low at worst, never above the item.
  - **Said once, in the title of the group**: "at 20% quality" after **Defences** or **Weapon**, in the style of the fill of the prefixes, only when a number of the group was brought to 20 %. Its tooltip: "The trade site compares every offer at 20% quality, or at its own when higher."

##### Lines checked at first

- **A line that a DPS, a defence or a pseudo total checked at first counts** starts unchecked, since it is counted already:
  - by a total, the lines it adds up;
  - by a defence of the item, the lines that add to it or increase it (`+69 to maximum Energy Shield`; `69% increased Armour and Energy Shield`, counted by either of the two); a ring or an amulet has no defence of its own, and nothing counts such a line there;
  - by the physical DPS, the increased and the added physical damage; by the elemental one, the added fire, cold and lightning damage; by both, the increased attack speed. Neither counts the added chaos damage, nor the elemental damage with attacks, which any item gives.
- **The other modifiers of a magic item** start checked, those too that a DPS, a defence or a total left unchecked would count.
- **Every modifier of a rare item or jewel** starts unchecked, its implicits too (owner, 2026-11-10): its value lies in the few modifiers its buyer needs, which the application can't tell, and every modifier checked left few offers. The player checks what matters for them, or turns on the setting below.

##### The modifiers of a rare checked from a tier

The setting **Check the modifiers of a rare item** (Settings; the request of a player, owner, 2026-12-24), on *None* at first, lets the first search, above all the one the hotkey starts, hold the lines that matter.

- **On** `T1`, on the tiers 1 and 2 or on the tiers 1 to 3, a prefix or a suffix of a rare item starts checked when its tier, the one shown under the line, is among those chosen, 1 being the best: a fractured, desecrated or crafted modifier as any other, each line of a hybrid by the tier of its modifier, and a copy from the in-game trade by the tiers found from its values ([Tiers of a rare or magic item](#tiers-of-a-rare-or-magic-item)). A tier measures a roll within the game, not what the market pays for: the player unchecks what they don't need.
- **Unchecked all the same**:
  - a line that a DPS, a defence or a total checked at first counts; when that one starts unchecked, or the pseudo totals are hidden, the tier decides;
  - a modifier of one tier only on its base, written without number ([Items from the in-game trade](#items-from-the-in-game-trade)), which tells nothing of the roll: a modifier of a jewel, a minion modifier of the Breach, the modifier of a lord of the Abyss;
  - a tier 1 that the copy writes and no modifier table holds, after a patch: the application can't tell whether it is the best of several tiers or the only one (owner, 2026-12-24). It stays drawn as the copy writes it. A tier beyond the first tells there are several, and is checked on the word of the copy;
  - a line without tier ("Uncertain tier", "No tier found", an item whose tiers aren't searched, a sanctified item from the in-game trade), and a line the trade site can't search;
  - a line outside the prefixes and the suffixes: an implicit, a rune, an enchantment, what a corruption added;
  - every line of an item with an unrevealed modifier ([Usual sockets, special modifiers and states](#usual-sockets-special-modifiers-and-states)).
- **A line with two tiers** goes by the worst of them, and is never checked when one of them is written without number: a line that can be a prefix or a suffix, a part in two neighbouring tiers ("T1/T2"), a line that adds up two modifiers. The other lines of a hybrid go by the tier of the hybrid alone.
- **It compares the item**, as any line of a modifier checked: a rare that nothing else compares then has an estimate, and the hotkey searches it at once ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)).
- **Changed while an item is shown**, the lines the player hasn't changed follow the new choice, a filter the player changed is kept, and **Reset** brings back the checks of the setting.
- **A magic item, a unique and a waystone** keep their own rules.
- **The choice stops at the tier 3**: up to the tier 5, half of the rare test items started with four stat filters or more (15 of 30, measured on 2026-12-24), past which a rare finds few offers. Since the defences are searched, the tiers 1 to 3 reach half too (25 of 48), and the choice stays: a defence leaves far more offers than a line (owner, 2026-12-26).

##### Base type and item level

- **The base type** is checked, without range field (a waystone has none: [Waystones and gems](#waystones-and-gems)). Unchecked, the offers may have any base of its category on the trade site, a bow among all the bows, a life flask among the life flasks, and the item class of the copied text is written in faint text under it, "Class searched: Bows", cut with "…" past its column and then whole in a tooltip.
- **A base the game data doesn't know** has no class: unchecked, the offers may have any base type, but only when another filter narrows the search. With nothing else checked, the base type is still searched, never every item of the league.
- **The item level** is unchecked, with the level of the item as its minimum: a player who checks it usually looks for a level of crafting.

#### Filters that compare the item

- **A filter that compares the item** rules out items of its base, those that have nothing but what the base gives; a filter any item of the base may pass says nothing of a rare or magic item (owner, 2026-11-10 and 2026-11-11). It decides the totals, the defences and the DPS checked at first (above) and the estimate ([Price block](#price-block)).
- **Compare the item**:
  - a line of a prefix or a suffix, fractured, desecrated or crafted too, and a line its corruption added, also with an empty field, the offers then having that stat;
  - a pseudo total that adds up such a line, with a minimum beyond what the lines of the base reach, or with an empty field when they give it nothing;
  - a DPS, the armour, the evasion, the energy shield or the Runic Ward with a minimum beyond what the base reaches;
  - a property of a waystone or of a gem.
- **Don't**: an implicit, a rune, an enchantment, a total, a DPS or a defence the base reaches, the block of a shield, the base type, the rarity, the item level, the sockets, the quality, the required level, the number of unrevealed modifiers, the open prefixes and suffixes.
- **What the base gives** ([game data](docs/game-data.md)): its implicit modifiers at the end of their range; its runes and enchantments at their value, since one goes on any item of the base; its damage and its defences with its runes, without its modifiers, at the usual quality (20 %, or its own when higher).
  - **The best roll of an implicit**: a number without range is a fixed value in the advanced copy, and unknown in a copy from the in-game trade, which writes no range: no total that adds it up then compares. On a ring, an amulet or a jewel, told by the item class of the copy, the usual quality of a catalyst raises it, the advanced copy writing the range without it (read so by prudence on the one copy known).
  - **An enchantment of a copy from the in-game trade** counts as an enchantment, the mark of a corruption not being known there.
  - The base is that of the item, also when its base type is unchecked and the search spans its category, whose other bases may reach more: the damage and the defences of the bases aren't in the game data.

#### Normal items, sockets and quality

- **Normal items** (e.g. an exceptional base): the base type, the rarity, the number of augmentable sockets, the item level and the defences or the DPS, checked; the quality, checked above 20 % only. An exceptional base is searched by what makes it exceptional, its sockets above those its base usually has or its quality above 20 %, since the trade site doesn't know its name ("Exceptional Mammoth Targe").
- **The other filters of the group Item**, for the rare and magic items and the jewels:
  - **the augmentable sockets**, with those of the item as their minimum, checked when the item has more than its base usually has, or is corrupted (no socket can be added any more);
  - **the quality**, a filter above 20 % with that of the item as its minimum, checked except on a rare, whose craft is usually done; for a charm, at any quality, checked from 10 %; for a flask, from 20 %, checked above it;
  - **the required level** of a rare for leveling (a required level and an item level of 75 or under), unchecked, as a maximum: the offers a character of that level can use. The tooltip of its field says "Lower is better".
- **The rarity** of a normal, magic or rare item, a jewel, a waystone, a flask, a charm and a tablet too, right after the base type (the first of the group for a waystone), without range field: "Rarity: Normal", "Rarity: Magic", "Rarity: Rare", the name in the color of the rarity.
  - **Checked at first** (owner, 2026-12-15): the offers of its rarity alone. The three rarities came mixed, the cheapest first, so that a normal bow, bought to craft on, was priced by rare and magic ones, and no rarity is the cheapest on every base ([Trade site usage](docs/trade-site-usage.md)). The offers of another rarity with the same stats come back when the player unchecks the box: any rarity that isn't unique, nothing written under it. One search either way.
  - Checked, it counts among the active filters, goes with the base type or with its category, and is in the link **Check on trade** too. It neither compares the item nor narrows the search of a base the game data doesn't know.
  - A unique, searched by its name, and an unidentified unique have no such filter; nor have a skill gem and an item missing from the currency exchange, searched among any rarity that isn't unique.

#### Waystones and gems

- **The tier of a waystone**, the first filter of its group **Waystone**, under the group **Item**: "Tier: 12", checked, its range field "12 – 12", which the player widens ("11 –") to compare more offers on a thin market (owner, 2026-11-18). Under it, a bar of its tier over 1 to 16 and the tier after it ("T12"), both in the color of the tier (Item block), which tells how dangerous, and how rewarding, the map is. A waystone has no filter of its base: it is always searched among its category, at any tier once this filter is unchecked. An estimate over several tiers mixes their values: the player's choice, the tier of each offer in its tooltip.
- **The properties of a waystone**, after its tier, named in full: "Revives available: 3", "Item rarity: +11%", "Pack size: +9%", "Monster rarity: +25%", "Monster effectiveness: +13%", "Waystone drop chance: +50%", with a minimum at 90 % of a percentage, rounded down, and the number of the revives. A property of zero or below isn't a filter. The item rarity and the drop chance are checked, what the players run a map for; the others and the modifiers aren't: a buyer pays for the bonuses of a waystone, not for its monsters (owner, 2026-10-31).
- **The properties of a skill gem**, in a group **Gem**, each with its value as its minimum, without a filter of the base above it, the name of the gem being always searched (owner, 2026-11-01): its level, "Level: 15", always checked, so that it isn't compared with gems of level 1 sold for nothing; its quality, "Quality: 12%", checked from 16 %; its sockets, "Sockets: 3", checked from 3, every gem having 2. A quality of zero isn't a filter. A support gem, without level, has no filter.

#### Usual sockets, special modifiers and states

- **The usual sockets of a base**, from its category: two for a body armour, a two-handed weapon, a bow, a crossbow, a staff, a quarterstaff or a talisman; one for the other armour pieces, the shields, the bucklers, the foci and the one-handed weapons; none for the jewellery, the jewels, the quivers, the flasks and the charms.
- **An unrevealed modifier** isn't a filter: the group **Item** gets a filter of their number, "Unrevealed modifiers: 1", checked with that number as its minimum. The other stats of the item start unchecked, since an unrevealed modifier can change them: its lines, its pseudo totals, its DPS and its defences, not the filters of the group **Item**. In faint text under the stats: "An unrevealed modifier can change the item: its other stats start unchecked."
- **A desecrated or fractured modifier** is searched by its explicit id, which finds the offers where the line is desecrated, fractured or plain; so is the **Vaal modifier** of a corrupted unique, a filter like its other modifiers (checked on the trade site, 2026-10-28).
- **The quality of a catalyst** on a ring, an amulet or a jewel, in the group **Item**, short with its kind, "Mana quality: 40%", unchecked, with its value as its minimum; a kind the application doesn't know keeps the words of the game ("Quality (Speed Modifiers): 20%"). The trade site doesn't tell the kinds apart (checked on 2026-10-28), which the tooltip of its text says: "The trade site searches any kind of quality: the offers of another kind aren't counted in the estimate." (see Offers block).
- **The states of the item**, its state tags (Item block: corrupted, twice corrupted, sanctified, fractured, mirrored): gray at first, the offers with or without that state; lit by a click, the offers of that state only, the tag then counting among the active filters (owner, 2026-10-28).
  - **A clean item**, without state tag, keeps its clean offers only: offers that aren't corrupted, and for a normal, magic or rare item, which can still be crafted, neither sanctified nor mirrored. An offer that can't be crafted any more would pull its estimate down (owner, 2026-10-28).

#### The open prefixes and suffixes

- **The offers that still have a place to craft** (the request of a player; owner, 2026-12-25): a filter for the open prefixes, another for the open suffixes, each the tag of the title of its group, "1 open", so that it takes no height. Off at first, on every item.
- **A click** lights the tag, white, and searches the offers with at least as many open places as the item; a click on the tag lit turns the filter off.
- **Fewer places than the item**: with two open places or more, once a tag of the group is lit, one tag more comes beside it for each smaller number, "1 or more" beside "2 open", "2 or more" then "1 or more" beside "3 open". One is lit at a time, and they go when the filter is off. Always a number or more: an offer with more places suits a player who crafts too.
- **In doubt** ("up to 1 open", a modifier without affix known), the same tag searches one open place or more whatever its number, without another tag beside it.
- **On which items**: a rare or magic item or a jewel, identified, that can still be crafted (neither corrupted, sanctified nor mirrored), on each affix with an open place, an unrevealed modifier taking its place. Not on a waystone, searched by its tier and its properties; nor on a normal item, an unidentified one or a unique, which have no prefixes nor suffixes to count.
- **It doesn't compare the item**: lit alone, the price block still asks for a stat that sets the item apart. It counts among the active filters, one for each affix; **Uncheck all** and **Reset** turn it off; like any filter, lighting it doesn't search, and an item remembered keeps it.
- **Its tooltip**, as that of a state tag: "With an open prefix or not" while the filter is off; once it is on, what each tag searches, "1 open prefix or more", "2 open prefixes or more"; the same of the suffixes. A screen reader says a tag as a checkbox with these words.
- **The trade site counts the open places as the application does** ([Trade site usage](docs/trade-site-usage.md)); not measured on a tablet.

#### Range field

- **The range field** of a filter: its minimum, a dash, its maximum (`52 –`, `245 – 310`, `– 18`), in one field. An empty half has no limit and shows nothing, the title of the column naming them. Each half has a fixed width, for three characters (a decimal point counts as one), or four on the row of a stat whose range reaches them (`+(1500-3000) Armour…` of a few uniques); the field never grows with what is typed. The number is centered in its half, written from the middle, and 1 point smaller than the other numbers of the stats, so that their text keeps its width.
- **Its tooltip**, on the whole field, none when it has nothing to say:
  - first, in the main text color, on a filter that starts at a share of the value of the item, where its number comes from: "90 % of 76"; "110 % of 18" for a line better lower; "110 % of -15" for the minimum of a negative value, further from zero; "The value of the item" at 100 %. It stays once the player changes the number, at the share of the setting of the moment. No such line on a limit brought back within the rolls the field accepts;
  - then those rolls, "Rolls 40 to 60" (the rolls of today for a legacy unique; none for a line with several numbers, whose field holds their average); for a rare, from the lowest roll of its worst tier to the highest of tier 1, with their tiers under them, small and gray ("T13–T1");
  - then, in gray, "Lower is better" for a line better lower.
- **Each half takes a number only**: digits, one decimal point, a minus sign first for a negative stat; no letter, not even the `e` of an exponent, also when a text is pasted.
- **When the player leaves a half**, a number out of the bounds is brought back to the nearest one, a half without a number has no limit, and a minimum above the maximum brings the other half to the same number.
- **The bounds of a stat** are those of every tier, not only the tier of the copied item: the range of a unique; for a rare, from the lowest roll of the worst tier to the highest of the best one.
- **The bounds of a property** are the values the game gives it (checked on the trade site from 2026-10-28 to 2026-11-01), widened to hold the value of the item: the item level from 1 to 100, the sockets from 0 to 6 (0 to 5 for a gem), the level of a gem from 1 to 21, the required level from 1 to 90, the tier of a waystone from 1 to 16, the quality from 0 to the highest of its kind of item:

| Highest quality | Items |
|---|---|
| 75 % | The rings; an item the game data doesn't know |
| 50 % | The amulets |
| 40 % | The one-hand maces |
| 30 % | The other weapons, the armour pieces and the quivers |
| 23 % | The flasks, the charms and the gems |
| 20 % | The others |

#### Changing the filters, and local stats

- The player can check or uncheck a filter and change its minimum and its maximum (a budget, or to leave out the offers far better than the item). Changing a filter doesn't search: the player clicks the search or refresh block, within its waiting time.
- **A click on the text of a filter checks it** (the request of a player, 2026-12-19), as its checkbox does: its whole column up to its range field, the lines under it included (its bar, its tier and its ranges, the class searched), the pointer a hand over them, without a change of shade. Under the last line of a hybrid, its tier and its ranges check that line alone. The tooltips of the text stay where they are; the text is no longer selected by a drag. Only the checkbox takes the keyboard (Tab), so that each filter is one stop. A line the trade site can't search, without checkbox, isn't a filter: its text does nothing.
- **Every stat unchecked at once, and the filters back to their start** (owner, 2026-12-17 and 2026-12-25): two pills at the right end of the row of the stats pill, only with the stats unfolded, of the height and the colors of **Hide stats**: what does something is a pill, a filter to light is a small tag. Neither searches.
  - **Uncheck all** unchecks every stat: the modifiers, the pseudo totals, the DPS, the defences, the properties of a waystone and the open prefixes and suffixes, so that the player then checks the one or two lines that matter. What the item is stays: the group **Item**, the tier of a waystone and the state tags; so do the numbers of the fields. Its tooltip: "Unchecks every stat: modifiers, totals, DPS and defences. The base and the rarity stay."; for a waystone, "Unchecks every stat: properties and modifiers. The tier and the rarity stay."
  - **Reset** brings every filter back to how the item started: its checkboxes, its numbers (at the share of the setting of the moment), its state tags and the tags of its open places; a number being typed is dropped. Its tooltip: "Back to the filters this item started with, its numbers too." On an item remembered too, it goes back to that start, not to the filters the player had before **Uncheck all**.
  - **One with nothing to do isn't drawn**, so that what shows can be clicked: **Uncheck all** once no stat is checked, or on an item without a stat to uncheck (a skill gem, a normal item without a line, a DPS nor a defence); **Reset** while the filters are as the item started.
  - **Their place**: what shows is always at the right edge, 6 px apart, **Reset** on the left of **Uncheck all** when both act. The second click of a double click does nothing on either, since the other one is under the pointer by then.
  - When the row has no room for the number of active filters beside both pills, the number isn't drawn; the pills are never cut.
- **The filters belong to the item copied**, the state tags lit too: another item shows its own, by default or as the player left them when it is one of the last 50 items copied ([Item detection](#item-detection)). A number being typed when another item arrives is settled, as leaving the field does, in both windows.
- **When the names of the trade site arrive** and the item, read again, changes the shape of its modifiers (the lines of a hybrid of a magic item joined), the choices of the player on its modifiers are forgotten, since they would fall on other lines; so are those of an item remembered that comes back with another shape. Those on the base type, the rarity, the properties and the pseudo totals stay; so does a tag of the open places lit, which asks at most for the places the new reading leaves open, and for nothing while it leaves none.
- **A local and a global stat** written the same (`+150 to Accuracy Rating` of a weapon, which counts for its attacks only, or of a ring, for every attack) have two ids on the trade site: both are searched in a "count" group of minimum 1, which finds the item with either. Two such lines add up only among the prefixes and suffixes of a magic or rare item (equipment, jewel, flask or charm), ordinary, fractured or desecrated, which give one of the two alone (every pair a base can have, data of the game of 1.0, read on 2026-12-27). Elsewhere, the two may stand on one item: the accuracy an alloy gives a weapon is global beside a local one, and an Overseer Tablet may hold the Azmeri Spirits of the map and those of its boss, 1 and 2, which no tablet has from 3.

### Offers block

#### Title row and waiting time

- **Until the offers show**, the band is only its title row, 48 px high: "OFFERS", a small line under it, and a square block in the top right corner, which keeps its place from one state to the next. A line too long for the window (a translation at the smallest width, 360 px) is cut with "…", and shows whole in a tooltip.
- **Before the first search**: "One search per click, within the limits of the trade site.", and the white **search block** with a magnifying glass, which beats twice for an item to estimate ([Estimated price](#estimated-price-rare-magic-and-normal-items-jewels-skill-gems)). The line gives way to that of a long wait (below), then, while the hotkey leaves the searches to a click, to "The last search failed: click to search." ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)).
- **While searching**: "Searching the trade site…", and the spinner in the block, on a dark background.
- **After the search**: "searched 2m ago" under the title, the number of offers on the right, and in the corner the **waiting block**, then, once a new search is allowed, the refresh icon on white.
  - **The number of offers**: "10 of 3797", or "10 of 13 online" when every seller searched is online or away: the setting **Sellers** on *In person*, and an item of the currency exchange.
  - **The countdown**: its number in extra bold over its unit in small capitals ("8" over "SEC", "28" over "MIN", the same in every language), both in the gray of a block that takes no click, white being for what is clicked (owner, 2026-12-26). Each digit is as wide as the widest, so that the number stays in place as it counts down. Its tooltip says the same in a sentence: "Next search in 8s".
- **The waiting time** lasts at least 10 seconds after a search, longer when the limits announced by the trade site require it. It applies to every item, and to the next launch too ([Local files](#local-files)): a wait kept so shows from the first item copied, without a click to learn it.
  - **A long wait**, of more than a minute, says when to come back, in yellow: "Trade site limit reached: next search in 4m.", over the list of the offers, or in the small line of the title row before any. After a refusal, that line says it whatever is left of the wait.
  - **A refusal that isn't a limit** (HTTP 403) says "Refused by the trade site: next search in 1m." in its place, and under the row "If it happens again, report it." ([Error handling](#trade-site)). One kept from the last launch reads as a limit, its file not telling the two apart (owner, 2026-12-26).

#### The first search started by the hotkey

The price-check hotkey starts the first search of the item it copies, so that the estimate of a rare comes without a click (the request of a player; owner, 2026-12-14 and 2026-12-16). The setting **Search the offers on the hotkey** turns it off ([Settings](#settings)).

- **When**: an item to estimate ([Estimated price](#estimated-price-rare-magic-and-normal-items-jewels-skill-gems)) shown by the hotkey, exactly where its search block would beat: before its first search, its filters comparing it, no wait left and no answer awaited. It is the search of a click, with the filters as they are, through the gate of every search, so that the limits of the trade site and the 10 seconds after a search hold: never more searches than a click could send. The block is the spinner at once, without a beat. The log tells it, so that a bug report shows a search the player didn't click.
- **Never by itself**:
  - at a Ctrl+C: a text copied elsewhere may be no request at all;
  - for a currency or a unique, whose price shows at once;
  - for an item remembered with its offers, which shows them ([No offer and items copied again](#no-offer-and-items-copied-again));
  - for an item none of whose filters compares it, whose price block asks for a stat.
- **A wait holds it back**: the item shows the countdown, then the white block, which the player clicks. Nothing is searched by itself at the end of the wait, which would spend a search every 10 seconds while the loot is sorted. The hotkey pressed again on that item, once its block is white again, searches it.
  - The wait of a refusal met during the session by the download of the item names, or by another Exile Market, is known only once a search is held back: the search of the hotkey isn't sent, the item shows the limit of the trade site, and its block, which beats no more, waits for a click.
- **A failure or a refusal leaves the searches to a click** (owner, 2026-12-16): once a search failed (no answer, an error, an answer that can't be read) or was refused (HTTP 429 or 403), the hotkey searches nothing by itself, whatever the item it copies and whatever asked that search (the hotkey, a click, the next offers), until the trade site answers a search or a fetch of offers again, even with no offer. A trade site that may be turning the application down gets no request nobody clicked.
  - **It counts** the answers the searches received since the launch, and a refusal kept from the last launch whose wait still runs. A wait where nothing was sent changes nothing.
  - **It leaves out**, a risk the owner accepted on 2026-12-17 ([Trade site usage](docs/trade-site-usage.md)), a refusal met during the session by the download of the item names or by another Exile Market and, from before a relaunch, a failure or a refusal whose wait is over: one search of the hotkey may then leave without a click, once any wait is over.
  - **The player is told**, since the search block looks ready and they expect the hotkey to search: "The last search failed: click to search.", in the faint text of the line it replaces, wherever the hotkey would search otherwise (on Linux and Windows, turned on, its setting on). While more than a minute is left of the wait of a refusal, the yellow line shows first, which says when to come back (owner, 2026-12-26).
- **What it costs**, accepted by the owner ([Trade site usage](docs/trade-site-usage.md)): more searches than the clicks of the player would send, spent on loot nobody would have searched, the search wanted then waiting.

#### List of offers

- **The first 10 offers**, from the cheapest, among the sellers of the setting **Sellers** ([Settings](#settings)): by default the offers of instant buyout, bought at once from the trade site even while their seller is offline, and those in person of a seller online or away, which alone leave out most of the market ([Trade site usage](docs/trade-site-usage.md)).
- **Each row** shows the asked price with the icon of its currency, its name after it in weak text, in the language of the item, or of the interface in the [Market tab](#market) ("Exalted Orb"), then the listing time after a mark. Every other row is lighter.
  - **The mark**: for an offer in person, a dot for the seller status, green online, yellow away, red offline (a seller gone since the search, among the next offers); for an offer of instant buyout, which has no seller status, a cyan bolt of the same size, its name under the pointer (owner, 2026-11-28).
  - **Every currency is named**, the three orbs too (owner, 2026-11-01): a screen reader reads the name, and some currencies share an icon, as the Perfect Exalted Orb and the Exalted Orb. A name too long for its column is cut with "…", and shows whole in a tooltip on a row of the currency exchange, which has no other.
- **The item level** (owner, 2026-12-09), for a normal, magic or rare item, a jewel too: a column "ILVL" between the price and the listing time, in the color of the text at the level of the copied item or above, faint below, since an offer of a lower level is less comparable, and often why it is cheaper. An offer without a level leaves its cell empty. No column for a unique, whose modifiers don't depend on its level, a waystone, told by its tier, nor a gem, by its own level.
- **The rarity** (owner, 2026-12-15), for a normal, magic or rare item, a jewel and a waystone too: a bar 3 px wide on the left edge of the row, in the color of the rarity of the item offered, whether the rarity is searched or not ([Normal items, sockets and quality](#normal-items-sockets-and-quality)). No bar for a unique, a gem nor the currency exchange, whose offers are all of one kind, nor for a rarity the trade site doesn't tell.
- **A screen reader** reads the price, the rarity, the level, then the instant buyout: "2 Divine Orb, rare, ilvl 82, Instant buyout".
- **An offer priced in Waystones**, or in a currency the application doesn't know (added to the trade site since the icons were taken), is left out without a word: such prices pollute the market, a waystone isn't even stackable, and the application doesn't encourage them (owner, 2026-11-01). The trade site can't leave them out itself, its price filter taking a single option (checked on 2026-11-01), and still counts them in its total: "6 of 84". A page whose offers are all left out shows only the double chevron, which fetches the next ones.
- **An item of the currency exchange** is searched among the items, by its name, since the trade site asks for an account on its currency exchange ([Trade site usage](docs/trade-site-usage.md)). Its offers have the price of one unit, the size of the stack offered, "Stack", and the listing time; without that column for an item without stacks, as an uncut gem (owner, 2026-12-30). They come from the sellers in person, whatever the setting **Sellers**: it can't be listed for instant buyout.
  - **In one orb**, the one the lower of its price and its usual one reads best in, as a row of the [Market tab](#market): the trade site compares the orbs with rates of its own.
  - **From half its price**, the cheapest offers being bait: half the lower of its price and its usual one, the median of the last 7 days in that orb, so that a price wrong for an hour doesn't hide the honest offers (owner, 2026-12-30). None is told suspicious, then. An item the price database has no price for: all its offers, in any currency.
  - **Neither a search nor a block of offers** (owner, 2026-12-30): before its price is downloaded, the cheapest offers being bait; for the Exalted Orb, which none offers near its price, a small part of a Divine Orb; for the items the trade site doesn't list among its own, whose search it would refuse ([Trade site usage](docs/trade-site-usage.md)).
  - **A lineage gem** is searched among the items like any gem, the trade site no longer listing it on its exchange, but shows as the currency it is once priced: neither filter nor **Check on trade** (owner, 2026-12-30), which stays in the tooltip of each of its offers.
- **A suspicious offer**, usually bait or a mistake, has its amount struck through, its price and the name of its currency faint, and "?" after that name. It is under a quarter of the reference price, that of the price database for a unique or a lineage gem, and isn't counted in an estimate ([Estimated price](#estimated-price-rare-magic-and-normal-items-jewels-skill-gems)). A price of low reliability judges no offer: it would tell honest ones (owner, 2026-11-18).
- **An offer the estimate doesn't count** has its price, its icon and the name of its currency faint, and the reason after that name, after a faint dot. It is never suspicious.
  - **For its currency**, without price or priced on fewer than 10 units exchanged: "Lesser Charging Rune · not counted" (owner, 2026-11-18). Not for a unique, which has no estimate, nor before the prices of the league are known.
  - **For its kind of quality**, when the copied item has the quality of a catalyst and was searched with it, a minimum or a maximum in its field: the trade site then finds the offers of any kind, and those of another one have another market. The kind is written as its filter, so that it isn't read as the name of a buyer: "Divine Orb · Attack quality" (owner, 2026-11-01). The note of the estimate says it too: "Median of the 5 cheapest similar offers of mana quality." A kind the application doesn't know, on the item or on the offer, can't be told apart: the offer counts.
  - The offers shown are those of the last search: a filter changed since changes nothing until the next one.
- **The next offers**: a double chevron under the list, the whole width clickable, loads 10 more. A spinner takes its place while they come. When they can't, the reason shows in weak text above the chevron, which asks them again: "The trade site can't be reached.", "The answer of the trade site can't be read.", "The trade site refused this search." or "The trade site asks for an account."; nothing for a limit, which the waiting block tells.

#### No offer and items copied again

- **No offer**: "No offer with these filters." ("No offer online with these filters." when every seller searched is online or away), then "Uncheck a stat or lower a minimum, then search again.", only when none is left to fetch. For an item without filters, a support gem or a lineage gem, "No offer for this item." alone ("No offer online for this item." in the same case). For a currency, which has none either: "No offer online near its price." alone, cheaper ones being left out, or "No offer online for this item." when it has no price (owner, 2026-12-30).
- **An item copied again** among the last 50 ([Item detection](#item-detection)) shows its last offers, with their age ("searched 5m ago"), and the double chevron loads the next ones of its own search, even after the search of another item; fewer come when the trade site withdrew some since.
  - A search left before its answer came keeps it, for the item that asked. One that failed or was refused isn't kept: the item comes back as before its first search, the waiting time still counted.
  - The offers of every item are forgotten when the league changes, but for the age of the search behind an estimate of the item history.
- **An unidentified unique**: "Identify the item to search its offers.", without a search block, its offers being searched by the name it doesn't show yet.

#### Offer tooltip and whisper

##### Opening and closing

- Only the offers of items have a tooltip: a row of the currency exchange doesn't light up and opens nothing.
- The row under the pointer lights up one shade, which shows it can be clicked, and opens the tooltip of its item above it, or below when there is no room above. The tooltip stays a few tenths of a second after the pointer leaves the row, and while the pointer is inside it. A click on the row pins it; a click elsewhere or Escape closes it.

##### The item offered

- **At the top**, the name in the color of its rarity, the price with the icon of its currency, without its name (owner, 2026-11-01), then on a line the base, the item level and "Corrupted".
- **The requirements** under it, for a skill gem, a weapon or an armour piece (a shield, a focus, a quiver…), as in the item block: "Requires Level 70 · 67 Dex · 67 Int", each attribute in its color, without difference, the level of the character being unknown (owner, 2026-11-01).
- **A suspicious offer** adds "Be careful: far below the market price." in yellow.
- **Its modifiers**, in groups: the enchantments, the runes, the implicit then the explicit ones. A line the copied item has at the same place shows its difference: green when better, red when worse, gray when the better side is unknown. A line with several numbers ("Adds 5 to 82 Lightning Damage") compares their averages, of the numbers of its stat only, as its range field.
  - **Better higher**, except where the words of the line say lower (those of its English string for a line in another language): a cost, a penalty, what acts against the player ("increased Mana Cost", "reduced Movement Speed", "Charges per use"). Not where they turn it back: "reduced Duration of Bleeding on You", "Damage taken Recouped as Life", a buff on the player.
  - **Unknown**: a line about the enemies or the monsters ("#% more Monster Life" of a waystone), unless the player hits them ("Critical Hits ignore Enemy Monster Elemental Resistances"), and a conversion, which depends on the build ("Converted to", "Physical Damage taken as Fire Damage").
  - **The rewards of the monsters of a map** are better higher, their number, their rarity, what they drop, their experience: they make a map harder at first, but are a bonus in the end (owner, 2026-10-31).
- **The quality of a catalyst**, when the copied item has one, on a line of its own above the modifiers, short like its filter ("Mana quality: 46%"), gray with its difference; white, no catalyst being needed any more, from the maximum of its item, 20 % and its modifiers `+#% to Maximum Quality`; red without difference when it is of another kind. Searched with that quality, such an offer adds in gray "Another kind of quality: not counted in the estimate."

##### An offer of waystone or of gem

- **The properties of a waystone**, when the copied item is one, in a group above the modifiers, in the order of the game and written like their filters ("Revives available: 0", "Item rarity: +14%"), in gray with their difference. Each is better higher, the revives too: a buyer pays for the bonuses of the map.
  - One the copied waystone has and the offer lacks is written faint, at 0, with its loss in red ("Monster effectiveness: 0%", −13), so that the buyer sees what they give up (owner, 2026-10-31). Not when a property of the offer can't be read, since it may be that one: better no loss than a false one.
  - Its tier is short after its base, in its color: "Waystone · T12 · ilvl 81".
- **A skill gem**, when the copied item is one with a level (owner, 2026-11-01): the line under the name writes the item class in place of the name of the gem again, and its level in the colors of the item block: "Skill Gems · Level 16 · Corrupted". Its quality and its sockets have a group above the modifiers, written like their filters with their difference, better higher: gray, white at their top, 20 % or more and 5 sockets. A quality the offer lacks is written faint, at 0, with its loss.

##### Check on trade and Copy whisper

At the bottom, a band out to the edges of the tooltip, in two halves of the same width (owner, 2026-11-28).

- **An offer of instant buyout**: on the left, on the darker shade, "Instant buyout" over the gold the buyer pays, very small ("15.1K gold"), a faint cyan bolt behind them; on the right, **Check on trade** on the white of the main action. No **Copy whisper**: such an offer is bought on the trade site by a player signed in there, which the application never is.
- **An offer in person**: the seller status on its line above the band, its dot and "Online" or "Away"; **Check on trade** on the left, on the darker shade; **Copy whisper** on the right, on white while the seller is online, on the control line while they are away, the whisper being less likely to be answered.
- **A seller gone offline** since the search has their status alone, "Offline", without band: they can't answer a whisper, and Check on trade would open a search without them.
- **Check on trade** opens the browser on the search that found the offers, whatever the player changed since, narrowed to the seller of the offer: the trade site can't open one offer by a link, and that search most often holds this offer alone. There, signed in, the player buys an offer of instant buyout, or sends the whisper of an offer in person without pasting it.
- **Copy whisper** copies the message of the trade site, in the language of the item ("@seller Hi, I would like to buy your…"), on one line, its line breaks and other control characters replaced by a space, so that the chat of the game takes it as one message. It then reads "Copied" with a check mark for 2 seconds; or, when the system refuses the text (another application holds the clipboard), "Not copied, try again" in red, darker on white (`#b8382e`), until a click tries again or the tooltip closes.
- The application never signs in to the player's account, so it never sends a direct whisper and never travels to a hideout.

### Settings

#### Opening and tabs

The gear opens the settings in place of the content of the window, and stays lit while they are open. The gear again, or Escape, closes them; so does an item copied in the game, so that its price shows.

- **Two tabs by topic** (owner, 2026-12-25), one page having its last rows under the edge of the window at its first size: each tab fits in it, in both languages. A setting goes to **General** only when it has no topic of its own; **Search** has the offers and the filters.
- **They open again on the tab left**, tuning the filters going back and forth between an item and the settings, and on General at a new launch.
- **In a window too low**, the settings scroll under their tabs, which stay in place, from the top at each opening and at each change of tab.
- **Each group has its label**, under a line but for the first, so that the groups stand out (owner, 2026-11-28). Under the title of a checkbox, or under the choices of a setting, one short line says what it does.

#### General

- **Language**: *System* by default, *English* or *Français*. *System* takes the first of the preferred languages of the system the interface has, English otherwise. The language of the copied items never changes the interface, which would change without the player asking: it only chooses the item names used to find the prices, and the trade site to search.
- **Always on top**, off by default: the window stays above the others, for a player with a single screen, the game in a window or in windowed fullscreen.
- **Close with the game** (owner, 2026-11-06), off by default, on Linux and Windows: the application quits once Path of Exile 2, seen open, has closed, so that launching the application first doesn't close it.
  - The game has closed once its windows have been gone for 5 seconds in a row, so that a window it makes again doesn't close the application in the middle of a game.
  - A game that crashes, or closes for a patch, closes it too: the player starts both again (owner, 2026-11-17). The log says "Closing with the game", so that this end isn't taken for a crash.

#### Hotkey

In the tab General, on Linux and Windows, like the [hotkey](#price-check-hotkey).

- **Price check in the game**, on by default. Off, the key is released at once. On, or its keys changed, the key is taken at once while the game is the active window, otherwise when it next is. Its line says what it does, or, in the color of the warnings, that the key is taken by another application ([Error handling](#hotkey-window-and-clipboard)).
- **Its keys**, in a button on the right of its row, open a list: **Ctrl+D**, the default players know, **Ctrl+G**, **Alt+G**, **F3** and **F4**, the chosen one checked. Two keys at most, three being awkward to press in the game (owner, 2026-11-03), and none of the four others a default of the game, of its chat, of Exiled Exchange 2 or of the systems, checked on 2026-11-03 ([Technical choices](docs/technical-choices.md)).
  - **A key chosen** closes the list, is saved and replaces the previous one at once. A click elsewhere, Escape (before the settings), the wheel or another tab closes the list; a click on another setting closes it and still changes that setting.
  - **Opened from the keyboard**, the list starts on the chosen keys, the arrows go from row to row, Enter chooses, and the keyboard goes back to the button. Opened with the mouse, no row takes the keyboard.
  - **Keys written by hand** in the settings file show in the button, without a row checked.
  - **Shift** is written "Maj" in French, as on French keyboards.
- **Market in the game**, on by default, from v0.7.0 (owner, 2026-12-29), under the price check: [the market over the game](#the-market-over-the-game). Off, it never opens.
  - **Its key** is that of the price check, which it follows, the first of its list ("Same key"): the market opens when no item is under the cursor.
  - **A key of its own**, among the others of the list, opens it wherever the cursor is; the key of the price check then opens nothing on an empty cell. Taken by another application, its line says it as that of the price check.
- **Close when the cursor moves away**, on by default (owner, 2026-12-20): the window over the game closes by itself ([Closing by moving away](#closing-by-moving-away)); off, on a click outside it. The interface says the cursor, these documents and the code the pointer, which the system reads.

#### Search

- **Search the offers on the hotkey**, on by default (owner, 2026-12-14), on Linux and Windows: the hotkey starts [the first search](#the-first-search-started-by-the-hotkey) of an item to estimate; off, a search runs on a click only. It applies to the next copy.
- **Sellers**: *Instant buyout and in person* by default, *Instant buyout*, or *In person*, for a player who doesn't want to pay the gold of the instant buyout. It applies to the next search and to the links of **Check on trade**. No choice has the offers in person of sellers offline, which can't be bought and would lower the estimates ([Trade site usage](docs/trade-site-usage.md)).
- **Show the pseudo totals**, on by default. Off, the group **Pseudo** of a rare or magic item and of a jewel is neither shown nor searched, and the lines a total would count start as when none counts them ([Pseudo totals](#pseudo-totals)).
- **Check the modifiers of a rare item** (owner, 2026-12-24): the tiers whose modifiers start checked ([The modifiers of a rare checked from a tier](#the-modifiers-of-a-rare-checked-from-a-tier)), *None* by default, `T1`, `T1` and `T2`, or `T1` to `T3`; past T3, half of the rare test items would start with four stat filters or more. An arrow joins the two tiers of a pill, since `T1–T3` may read as T1 and T3 alone. The line under the pills says what the one chosen does.
- **Filters start at** (owner, 2026-12-14): the share of the values of the item its filters start at ([The number a filter starts at](#the-number-a-filter-starts-at)), from 70 % to 100 % in steps of 5 %, 90 % by default. The line under the pills says what the share costs: lower, more offers, the weaker ones first; at 100 %, fewer offers, a rare searched by its totals keeping one to three ([Trade site usage](docs/trade-site-usage.md)). It leaves out what starts at the value of the item already: a unique, the item level, the sockets, the quality, a gem, the tier of a waystone.
- **These last three apply at once**, to the item shown too: the filters the player hasn't changed start again, one changed is kept, and the offers stay those of the last search until the next one.

A screen reader says a choice of the last two with its setting, in words: "Check the modifiers of a rare item: T1 to T3".

#### Saving and status bar

- **The settings are saved** as soon as they change. One missing from the file of an older version takes its default.
- **At the bottom of each tab**: "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.", which their guidelines ask for ([Images](docs/images.md)).
- **The status bar**, while the settings are open: "Exile Market 0.1.0 · Made by Sylent · Support on Ko-fi", with a newer version when one is out ([Updates](#updates)). In a window too narrow, the author is cut with "…", the links staying whole.
- **Support on Ko-fi** opens the donation page (`https://ko-fi.com/sylentdev`). A donation is voluntary and unlocks nothing: the link stays in the settings, never in the title bar nor in a bubble (owner, 2026-11-14), and in the status bar, where it shows without scrolling (owner, 2026-12-16).

### Updates

At launch, the application asks GitHub for its latest release, once. When it is newer than the running version, a bubble under the league block says "Exile Market **0.2.0** is available.", with a **Download** pill, which opens the page of the release in the browser, and a close icon (owner, 2026-11-04). The player installs it: the automatic updates are step 21 of the [roadmap](roadmap.md).

- **Its place**: under the bubble of a new league when both show, over the item, the empty window or the download of the prices; not over the settings nor the bug report, nor in the window over the game, which has no title bar.
- **Download** hides it until the next launch, where it comes back while the running version is still older: the player may not have installed it.
- **Closed**, it stays closed for that version during the league of the moment, the first current league of the price database, whatever league the player plays. A newer version brings it back, and so does a new league, when an old version is the likeliest to break (owner, 2026-11-04).
- **The status bar of the settings** has the newer version too, "Exile Market 0.1.0 · 0.2.0 available · …", a link to the same page, for a player who closed the bubble.
- **Nothing shows** without network, before the first release, or when the answer can't be read; the log says why.

### Bug report

#### Opening and preview

A bug in the title bar, left of the gear, opens a preview of the report that will open on GitHub, in place of the content of the window (owner, 2026-11-04: in sight, one click from the item where a player sees a bug). It opens and closes as the settings do; the gear opens the settings in its place. The window over the game has no bug, without a title bar.

The preview shows what the report carries, exactly as it will be sent:

- **Sent with the report**: the version, the system, the languages of the interface and of the last item, the league and the settings. A line more when the trade site told its limits, since the launch, in a way the application couldn't read, with what the trade site wrote: the reading can then be fixed from the issue alone, the last lines of the log soon no longer holding it (owner, 2026-11-29).
- **Log**: its last lines, each with its time, its level and its message, in a box that scrolls. The windows other than the game are written "another window": their names never help with a bug, and tell what the player runs.
  - **Two pills choose the session**, "This session" or "The previous one", one at a time, both halving the lines of each in the address. The previous one is chosen at once when it ended without closing (a crash), the player opening the application again to report it. No choice without a log of the previous session.
- **Join the item: Headhunter**, checked by default: its text as copied from the game joins the report. It is the item open in the main window, or else the last one copied since the launch. Not checked when the report opens from the [Market tab](#market), which doesn't show it: a search refused there has nothing to do with it (owner, 2026-12-30). For an item that couldn't be read, "Join the item that couldn't be read", its text being the most useful part. A name too long is cut with "…", the whole sentence in a tooltip. No checkbox before the first item, nor after a launch until one is open or copied: all are folded, and the last one may be of another day (owner, 2026-12-31).

#### Open on GitHub and Copy the log

- **Open on GitHub** opens the bug report form of the repository in the browser, its fields filled through the address. The player signs in, says what happened and sends it: nothing is sent from the application, which holds no GitHub token. Under the pills: "A GitHub account is needed."
- **The address** keeps under about 6,000 characters once encoded, GitHub answering an error from about 6,900 (measured on 2026-11-04): the summary and the item first, then the last lines of the log that fit.
- **Copy the log** copies the whole log of the session chosen, written the same way, for when its last lines aren't enough: its last 60,000 bytes, GitHub taking 65,536 characters in an issue. The first line of a log cut says so. The pill reads "✓ Copied" until the preview closes, while that log is the one chosen; refused by the system, "Not copied, try again" in red. No pill when the log can't be read.

#### Language and privacy

- **The report is in English**, the language of the issues, whatever the language of the interface.
- **It holds nothing the player doesn't see**: the texts copied outside the game are never logged, and the home folder is written `~`.
- **GitHub only** (owner, 2026-11-04), not Discord: why is in the [technical choices](docs/technical-choices.md#bug-report).

### Data sources

- **The prices** of the fixed-name items, their offer counts and their history come from a public price database of the economy of Path of Exile 2 ([Technical choices](docs/technical-choices.md#price-database)): those of the selected league, downloaded at startup and when the league changes, then every hour. A copied item is priced at once from them, without a request.
  - **The first download of a league** takes about 26 seconds, one request per second, and its prices arrive by category: the currency, the other items of the currency exchange, then the uniques. A copied orb is priced after a few seconds.
- **The offers, the estimates and the item names** in English and French come from the official trade site, searched when the player clicks, and once by itself for an item to estimate that the hotkey copies ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)), never in the background, within the limits the site announces.
- **The trade id of each modifier line and the ranges of its tiers** come from data of the game embedded in the application, generated again after each patch ([Game data](docs/game-data.md)): they work offline. A line they don't know yet is looked up among the stats of the trade site, downloaded with the item names; once they are, a line is searched only by the ids they list.
- **The application identifies itself** to both, and keeps its requests to a minimum.

## Local files

The settings and the window are in the configuration directory of the user (`~/.config/exile-market/` on Linux, `%APPDATA%\exile-market\config\` on Windows), the others, but the log and the item history, in the cache directory.

| File | Content |
|---|---|
| `settings.toml` | The settings, the league chosen, and the bubbles closed (new leagues, an update with the league it was closed in). |
| `window.ron` | The size and the place of the window. |
| `prices-….json`, one per league | The last prices downloaded, with the modifiers of each unique and their ranges, used at startup and while the price database can't be reached. |
| `item-names.json` | The item names and the stats of the trade site in English and French, downloaded again every day; the old ones stay while the trade site can't be reached. A name that can't be read is left out, unless more than half of a list can't be, which fails the answer. When it tries again: [Technical choices](docs/technical-choices.md#item-names-in-french). |
| `trade-refusal.json` | The end of the wait the trade site asked for by refusing a request (HTTP 429 or 403), read at the launch and again before each request: neither a new launch nor a second Exile Market shortens it. A wait of more than a day, which no refusal asks, is ignored. |
| `item-names-wait.json` | The same for a refused download of the item names, an hour at least, which the searches don't wait for. |
| `trade-limits.json` | What the application knows of the limits of the trade site, written when a search leaves and after each answer: a new launch shortens neither the 10 seconds between two searches nor a window. A file in doubt (the clock of the system set back, a file written by hand) is read on the safe side, a wait longer rather than shorter ([Trade site usage](docs/trade-site-usage.md)). |
| `item-history.json` | The last 50 items copied, without their offers ([Item History](#item-history)), written every 30 seconds when they changed, and at the end. Named `item-history.loading.json` for the first 5 seconds of a launch, and `item-history.invalid.json` once set aside ([Error handling](#hotkey-window-and-clipboard)). In the folder of the log, but in `~/Library/Application Support/exile-market/` on macOS. |
| `exile-market.lock` | Empty, locked while Exile Market runs, so that a second launch knows it ([Error handling](#hotkey-window-and-clipboard)). |
| `exile-market.log` | What happened during the session: the start, the items copied by their class line, the lines whose stat isn't known, the errors, a crash. The one of the previous session is kept as `exile-market.previous.log`. Never the texts copied outside the game. In `~/.local/state/exile-market/` on Linux, `%LOCALAPPDATA%\exile-market\data\` on Windows, `~/Library/Logs/exile-market/` on macOS. |

A file of the cache or an item history that can't be read, or of another version, is ignored; what can't be written ends with the application.

## Error handling

### Prices and leagues

| Situation | Behavior |
|---|---|
| The price database can't be reached: no answer, or an error status | The cached prices are used, with the band "The price database can't be reached. Last updated 3h ago."; without any, "Prices unavailable, retrying…". |
| It answers something the application can't read: another form, or without what it needs (a current league, the rate of a currency) | Told apart, so that the player doesn't check their network (owner, 2026-11-18): "The answer of the price database can't be read. Last updated 3h ago.", or "Prices can't be read, retrying…". No "report it": every player sees it at once. |
| The next attempts | Every minute while nothing answers, one request each time. After an error status or an answer that can't be read, the same download would fail the same way, maybe after twenty requests: after 1, 2, 4… minutes, an hour at most, starting over at the first success or at another league. The band goes away at the first success. |
| An item of an answer that can't be read | It is left out, and the others are priced. More than half of a list fails the answer, the complete prices of the cache being worth more than a few new ones. The list of the leagues is read whole or not at all, so that no league is taken for ended by mistake. |
| The league chosen has ended | The permanent league of its mode is chosen, without a message: it is where the game moves the characters. |
| A new league has started while the player is on a permanent one | A bubble under the league block, for the league of the same mode: "Rise of the Abyssal has started.", with a **Switch** pill that chooses it and a close icon. Closed, or a league chosen, it doesn't come back for that league. |

### Hotkey, window and clipboard

| Situation | Behavior |
|---|---|
| The key of the hotkey is taken by another application | The band of the warnings: "Ctrl+D is taken by another application. Choose another key in the settings." (owner, 2026-12-31: with a history kept, the empty window hardly shows). The invitation to copy shows Ctrl + C, without repeating it; the line of the hotkey in the settings says it too (owner, 2026-11-03). The other application is never named. It is known once the game is the active window, when the application tries to take the key, and both go away as soon as it gets it, or the hotkey is turned off. |
| The window can't open | A dialog of the system says it, in the language of the settings, the application having nothing to draw in: the cause, what to do, then the error. Two causes the player can act on, no X11 display on Linux and no OpenGL 2.1; any other is to report on GitHub, with the path of the log. The terminal has the same text, and the log the whole error. Without a dialog tool on Linux, the terminal and the log only. An error once the window is open only goes to the log. |
| Exile Market is launched while it already runs | The second launch says "Exile Market is already open." in a dialog of the system, with where its window may be, then quits (owner, 2026-11-20). It knows it by a lock on a file, which the system releases even after a crash ([Local files](#local-files)), and leaves the files of the first untouched, its log too. When the lock can't be taken for another reason, the application starts as usual: two Exile Market are worth more than none. |
| The application crashes, or is killed, in the first seconds after a launch | The next launch starts without the item history, whose reading may be the cause: an application that no longer opens would be worse. The file is moved aside as `item-history.invalid.json`, next to it, for a bug report, and the log says it. The last item copied, still in the clipboard, isn't read again either. |
| The item history can't be read (a file damaged or changed by hand) | The same: it is moved aside, and the history starts again. |
| The item history can't be written (a full disk) | The log says it once, and each save tries again, every 30 seconds and at the end. |
| The windows of the desktop can't be followed | Close with the game never acts, and the window over the game no longer closes with the game, until the next launch. The reason goes to the log once. |
| The active window of the desktop can't be followed | The hotkey is heard in every window ([Price-check hotkey](#price-check-hotkey)), and the window over the game closes at a click outside it or with the game, no longer when another window becomes the active one. The reason goes to the log once. |
| The clipboard can't be read (a Wayland desktop that forbids it) | The band "The clipboard can't be read.", which goes away by itself; the README helps (Troubleshooting). |
| The clipboard refuses a text the application copies (a whisper, the log) | The pill reads "Not copied, try again" in red, and a click tries again. The reason goes to the log. |
| A copied text starts like an item but can't be read | "This item couldn't be read. Copy it again, or copy another item." |

### Trade site

The price and the stats show normally in each case.

| Situation | Behavior |
|---|---|
| The trade site can't be reached: no answer, or a status from 500, a trouble which may pass | "The trade site can't be reached." in the title row of the offers, with the search block to try again. |
| It turns a search down: a status from 400 to 499, but 401, 403 and 429, likely after a patch renames a stat | Told apart, since trying again doesn't help (owner, 2026-11-10): "The trade site refused this search." in yellow, and under the row "Uncheck a filter and search again. If it happens again, report it.", the search block still there; for an item without filters, as a currency or a support gem, "If it happens again, report it." alone (owner, 2026-12-29). The reason it gives goes to the log. |
| It asks for an account (HTTP 401) | The cause and where the offers are, nothing to report (owner, 2026-12-29): "The trade site asks for an account." in yellow, and under the row "Exile Market searches without one. See the offers in your browser, with Check on trade.", the search block still there; for a currency, which has no link, "Exile Market searches without one." alone. |
| It answers something the application can't read: another form, or more than half of the offers of a page | "The answer of the trade site can't be read." in yellow, and under the row "The game may have changed. Report it, so that Exile Market can be fixed." Up to half of a page, the offers that can't be read are left out. |
| It refuses a request (HTTP 429 or 403), as when the same IP address also uses it in a browser | Nothing is sent to it for the time it gives (`Retry-After`, a minute without it, longer when its limits tell a longer restriction): no search, no download of the item names, nor after a new launch ([Local files](#local-files)). The application never retries by itself. The title row tells the wait ([Title row and waiting time](#title-row-and-waiting-time)). A 403 names no limit and its cause isn't known: the player is asked to report it, the log telling more (owner, 2026-11-18). |

"report it" opens the bug report, underlined under the pointer, in the main window only: the window over the game has no bug report, and its words are plain there.

### Settings file

| Situation | Behavior |
|---|---|
| A value can't be read (written by another version, or by hand) | It takes its default alone, the other settings are kept, and a setting the application doesn't know is ignored. |
| The file isn't TOML, or is longer than the settings can be (64 KiB) | It is moved aside as `settings.invalid.toml`, next to it, and the default settings are used. |
