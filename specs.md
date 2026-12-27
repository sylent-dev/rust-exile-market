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
| Band A | `#0f1216` | Title bar, price block, status bar; the fill of the unchecked boxes and radios and of the min–max fields (Shapes). |
| Band B | `#151a20` | Item block, offers block, settings. |
| Alternate row | `#1a2028` | Every other row of the offers. |
| Control | `#1d242d` | Pills, a min–max field being typed in, gear block, waiting countdown, tooltip (`#20272f`). |
| Control line | `#2a3440` | Separators, hover of the pills, Copy whisper of a seller away (step 22s). |
| Text | `#e3e8ef` | Main text. |
| Weak text | `#8692a3` | Labels, secondary lines. |
| Faint text | `#556070` | Status bar, search age, roll ranges. |
| Main action | `#f2f5f9` (white), text on it `#0f1216` | Search and refresh blocks, checked boxes, opened gear, "Copied". |
| Softcore league | background `#13263a` (`#1a3350` on hover) | League block and list. |
| Hardcore league | background `#351417` (`#4a1b20` on hover) | League block and list, background of the lit Corrupted tag. |
| Warning band | background `#8a6a10`, text `#f8edc2` | Errors under the title bar. |
| Warning text | `#f0b85a` | Uncertain price, suspicious offer, away seller. |
| Rise / fall | `#5fcf80` / `#e66a5c` | Trend, roll differences, seller online / offline. |
| Instant buyout | `#5cc8e8` (cyan) | The bolt of an offer of instant buyout, in the list and in its tooltip (step 22s; owner, 2026-11-28: "a little something quick, electric"; rejected: gray, read as disabled; yellow, the color of a seller away and of the warnings; white). |
| Darker shade | `#161b21` | The left half of the band at the bottom of the tooltip of an offer (step 22s). |
| Band of the tabs | `#090b0d` | The tabs of the settings, under the title bar and 40 % darker than it (step 20e, owner, 2026-12-25: in the same color, the two bands ran into each other). |
| Veil | `#000000` at 20 % | Over the game window while the window over the game is pinned (step 20c, owner, 2026-12-20; set aside: 50 %, the darkness of the probe). |
| Rarities | normal `#d0d0d0`, magic `#8888ff`, rare `#ffff77`, unique `#c26a2c`, currency `#b4a787`, gem `#1ba29b` | Item names, as in the game. |
| Modifiers | `#8f8fff` | Implicit and explicit modifiers, as in the game. |
| Attributes | strength `#e0473f`, dexterity `#3fbf4f`, intelligence `#5aa7f0` | The attributes of the requirements and the defences they raise (armour, evasion, energy shield), as in the game; a little apart from the rise and fall colors. |
| Runic Ward | `#8acbf6` (sky blue) | The label of the Runic Ward of a runeforged base, a defence without attribute; lighter than the energy shield blue, written next to it. |
| Tier 1 | `#ff8c1a` | Tier of a modifier at its best tier: a vivid orange that stands out. |
| Origins | desecrated `#3fbf4f` (the green of the dexterity), fractured `#c9ad7a`, crafted `#7cc7d9`, Vaal `#e0423a` (the corrupted red) | The word of the origin of a modifier after its range, and the band of an unrevealed modifier (12 % of the desecrated green), close to the colors of the game. |
| States, lit | text / background: corrupted `#ff6b5e` / `#351417`, fractured `#c9ad7a` / `#352914`, sanctified `#ecd98a` / `#352f14`, mirrored `#a9c6ff` / `#141f35`; on hover `#4a1b20`, `#4a391b`, `#4a411b`, `#1b2b4a` | A state tag lit as a filter: its text in a light color of its state on a dark background of the same hue, the backgrounds of the lightness and saturation of the hardcore red; to tune by eye. |

### Typography

- **Manrope** for all the text: item name 20 px weight 800, body 13.5 px, labels 11 px uppercase with letter spacing, small texts 11.5 to 12 px.
- **JetBrains Mono** for the numbers that line up (prices, offers), weight 600.
- Both fonts are under the SIL Open Font License and embedded in the executable.
- Numbers: a point between the integer and the decimal parts in every language, no thousands separator (`12.4`, `950`). At most three significant digits and two decimals, without trailing zeros (`12.4`, `0.25`, `123`); Exalted Orbs without decimals from 10 (`17`, but `0.1` for a cheap item); under 0.01, `<0.01`. From 1000, an amount is shortened with `K`, rounded to one decimal, without a trailing `.0` (`1.3K`, `27.6K`, `9K` for 8990); from 100 000, without decimals (`125K`); from a million, with `M` (`1.2M`). The same in every language.
- A price reads with what is compared first: the orb before the amount in the price block, where the eye looks for a currency; the amount before the orb in the offers and their tooltip, where the eye compares the amounts from row to row ("10 div", as the players write it).
- Currency abbreviations, the same in every language, as the players write them: `div`, `c`, `ex` ("Unit price: 0.25 div · 2.49 c · 182 ex").
- Durations: the number glued to its unit, without a space, in every language: `8s`, `12m`, `3h`, `5d` ("poe2scout 12m ago", "il y a 3h"); the minutes are written "m", one letter as the other units ("min" until step 22ag4, the owner's choice on 2026-12-26). The countdown of the waiting block alone writes its unit under its number ([Title row and waiting time](#title-row-and-waiting-time)).

### Shapes

- **Action blocks are flat**, the height of their band, glued to its edge: the league block in the title bar; in the offers band, a 48 px square in the corner of its title row (search, its spinner, the countdown, search again). The icons of the title bar have no block: only the icon.
- **Small information elements are rounded by 3 px**: tags, inputs, checkboxes (15 px, drawn check mark), pills.
- **The unchecked boxes and radios and the min–max fields are pressed into their block** (step 22i, the owner's choice on 2026-11-19, lead 4 of the mock-up section "Soft relief (22i)"; set aside: today's, flat on Band A with the line of today, raised, a bevel of 1 px, pressed in with the line of today): the fill of Band A, no line, its place made transparent (1 px for a box and a field, 2 px for a radio, as the mock-up draws them at scale 1), and inside it a shadow offset by 1 px and blurred over 2.5 px, black at 70 % along the top and the left, white at 3 % along the bottom and the right. Checked, a box or a radio stays as it is. A field being typed in takes the fill of Control, with no line of the main action (set aside: nothing, a line of the weak text under it, a line of the faint text around it): the caret tells where the keys go, and over the game the status bar says it (Keyboard). egui casts a shadow outside a shape only (epaint 0.38): the shape is painted as a mesh, a vertex at the center of each pixel near its edges, colored as the shadow inside of the mock-up. A box or a radio pressed in has no sign of the pointer over it nor of the keyboard, the mock-up drawing none: the pointer turns into a hand.
- **The scroll bar is rounded by 1 px**: thin at rest, its ends are round; widened under the pointer (the floating bar of egui), they are nearly square.
- **Secondary actions are pills** with a verb: "Check on trade", "Show 6 stats", "Copy whisper".
- What opens over the content (the tooltip of an offer, the bubble of a new league) is a plain rectangle, radius 4 px, with a shadow, without an arrow toward what it belongs to.

### Icons and logo

- Icons are drawn as lines (stroke about 1.8 px), in the color of the text: search, refresh, double chevron, check mark, minimize, close; the gear and the bug are the "settings" and "bug" icons of [Lucide](https://lucide.dev) (ISC license).
- Icons are aligned on the lowercase letters next to them, by eye on the real screen (e.g. text 0.5 px up next to an icon), not on the box of the text.
- The title bar shows the **emblem** (`assets/logo/emblem.svg`, white, 16 px) without the name; the empty window shows the emblem as a faint watermark behind its text (190 px, 2.25 % opacity), so that it takes no height.
- The **application icon**, which the system shows in its taskbar, its window switcher and for the Windows executable, is the emblem alone in the flat **red** of the download page (`#e5383b`), its inner ring at 55 %, without a tile or an edge (`assets/logo/icon.svg`, rendered at each size by `scripts/app-icon.py`; mock-up section "Application icon (17a)", chosen by the owner on 2026-11-09 to match `exile-market.sylent.tools`). The emblem of the title bar stays white like the other icons of the interface: the shape carries the identity.
- The Exalted, Divine and Chaos Orbs of the price block come from `assets/currencies/`. The icons of the items of the currency exchange, the currencies the offers are priced in, come from `assets/exchange/` with their English and French names, taken from the trade site by a tool (`tools/exchange-icons`) and embedded in the application: nothing is downloaded while the player plays.

### Hover and motion

- Pills and the league block: background one shade lighter on hover.
- A state tag, without any border: gray, the background of the hover of the pills (control line) and its text in the main text color; lit, its background one shade lighter (the hover of the States row).
- The tag of the open places (step 22ae), in the title of its group, without any border: off, its text in the main action white on the background of the pills, the control line under the pointer; lit, its text in the color of the title bar on the main action white, pure white under the pointer.
- Icons of the title bar: in the weak text color, white on hover; the gear stays white while the settings are open, the bug while the bug report is open.
- Search block: the icon grows by 15 %; refresh block: the icon grows by 12 % and turns a quarter; show more: the double chevron slides down 2 px. About 0.2s, a slight overshoot.
- The buttons of the band at the bottom of the tooltip of an offer (step 22s; owner, 2026-11-28): their label grows by 4 % with a slight overshoot, about 0.2 s, without a change of shade; on an offer of instant buyout, its bolt lights up from 10 % to 30 % while **Check on trade** is under the pointer. Rejected: a shade darker on the white and lighter on the darker shade, alone or with either.
- The mark under the tab of the settings shown (step 20e) slides to the tab clicked and takes its width, in 0.22 s, slowing down at its end: the motion of the white pill of the log in the bug report. The settings under it change at once.
- The veil over the game (step 20c) shows and goes at once, without a fade: a window of its own, which a fade would ask to draw several times (owner, 2026-12-20).
- No motion when the system asks for reduced motion.
- No specific design for the keyboard focus: the default of the toolkit is kept.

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
- **A key taken by another application** leaves the hotkey off, told in the empty window and in the settings ([Error handling](#error-handling)), and in the log once until it changes. It is tried again each time the game becomes the active window, so that the hotkey comes back once the other application quits.
- **The keys**, Ctrl+D by default, are chosen in the [settings](#settings), or written in the settings file (`[hotkey]`, `keys = "Alt+D"`), and shown in the empty window too.
  - A function key (F1 to F12), alone or with Ctrl, Shift or Alt; or a letter or a number with Ctrl or Alt, since it would type in the chat of the game without them. Never Ctrl+C nor Ctrl+Alt+C, which the hotkey sends itself.
  - Keys that can't be read or used give Ctrl+D, written to the log, the other settings kept.
  - New keys replace the previous ones at once, and the hotkey turned off gives its key back at once.

#### Copied texts and the last items

- **Only the texts that look like an item** are read: they start with the item class line of the game, in English or in French (`Item Class: `), and aren't longer than any item (16 KB or 300 lines). Any other copied text, a whisper copied by the application among them, leaves the last item shown.
- **The same item copied again** after another text shows again, with the latest known price. Copied twice in a row with Ctrl+C, it leaves the same text in the clipboard, and the window as it is.
- **The last 10 items copied are remembered**, known by their exact copied text, with their filters as the player set them ([Stat filters](#stat-filters)) and their last offers ([Offers block](#offers-block)), with Ctrl+C as with Ctrl+D, in both windows. One of them copied again comes back as the player left it, with the latest known price, and goes back to the first place; an eleventh item makes the oldest one forgotten. They are kept while the application runs, not from one launch to the next.

#### What is read from the copy

- The item class, the rarity, the name, the base type (without "Exceptional" nor "Superior"), the stack size, the item level, the quality (with its kind for a catalyst), the sockets, the requirements, the granted skill, the damage and the speed of a weapon, the defences of an armour piece, the properties of a waystone, the level of a gem (the number only of `Level: 20 (Max)`), the states, and the modifiers with their tiers and ranges. The words of each language are in `src/item/labels.rs`.
### Window layout

The window has a title bar, then three bands (item, price, offers), then a status bar.

| Window width | Layout |
|---|---|
| Narrow (version 1) | One column: item, price, offers. |
| Medium and wide (later) | The same blocks rearranged in two or three columns, with the price history in the wide layout (see the roadmap). |

- **Title bar** (band A, 28 px), in place of the title bar of the system: the emblem, the league block, then on the right the Report a bug, Settings, Minimize and Close icons, without borders (each clickable on 36 px across). There is no Maximize: the narrow window doesn't need it. The empty space of the bar moves the window; the edges of the window still resize it.
  - The league block shows the league name on a background tinted with the color of its trade (blue for softcore, red for hardcore), with a white chevron pointing right, which turns down while the list of the leagues is open. The color is the only sign of the trade on screen; the tooltip says it: "Softcore · Change the league". A hardcore league is shown without its "HC " prefix ("HC Forbidden Rites" shows as "Forbidden Rites", in red). A click opens the list of the leagues under the block: one line per league, its softcore trade on the left and its hardcore trade on the right, each on the color of its mode, glued together without a panel, 94 % opaque so that the item shows through a little, the corners of the list rounded by 3 px, with the shadow of the bubbles, 4 px under the title bar; without lines between them; the chosen league keeps the lighter background of the hover; the current leagues first, then the two permanent ones, both shown as "Standard". A name too long for its half is cut with "…" and shown whole in its tooltip. A click on a league chooses it and closes the list; a click elsewhere, Escape or the emblem closes it too. By default, the first current softcore league given by the price database.
  - The emblem goes back to the item (or to the empty window before the first item) from any screen, like the logo of a site to its home page: clickable from the left edge to the league block, with the tooltip "Home".
  - The gear opens the [settings](#settings), and closes them.
  - The bug opens the [bug report](#bug-report), and closes it.
- **Status bar** (band A): the age of each source, e.g. "poe2scout 12m ago · GGG trade 2m ago"; "poe2scout 3h ago (offline)" while the price database can't be reached, "poe2scout 3h ago (unreadable)" while it answers something the application can't read; "poe2scout: downloading prices…" while the prices of a league are downloaded and none of that league are known yet (first launch, or another league chosen without a cache); "poe2scout: no prices yet" when it can't be reached and no price is known; "GGG trade: next search in 4m" during a long wait; the version and the author while the settings are open. The ages follow the time without a new event.
- Warnings appear as a dark yellow band right under the title bar (see [Error handling](#error-handling)). Several warnings at once share the band, one line each, 4 px apart. A warning that doesn't fit on one line puts each of its sentences on a line of its own ("La réponse de la base des prix est illisible." then "Dernière mise à jour il y a 3h."), so that none is cut in the middle while it has room; one that fits stays on one line (owner, 2026-11-18, mock-up section "Error texts (22c)").
- The window can be resized and moved to another screen. Its size and position are restored at the next launch, on a screen that is still connected.
- Before the first item, the window shows the emblem and "Copy an item in the game with Ctrl + D. The price shows up here." (Ctrl + C on macOS, which has no hotkey, and wherever the hotkey doesn't copy: turned off in the settings, its key taken by another application, or unable to listen, so that the invitation never shows a key that does nothing; step 14c3a), then, in faint text under it, "Play in windowed fullscreen: in fullscreen, the game lets no application copy the item or show its price over it." (mock-up section "Windowed fullscreen note (14b1)", the owner's choice on 2026-11-01: the most discreet place; no bubble, and no Help in the settings for now). No text of the interface names another application.
- While the prices of the league are downloaded and none of that league are known yet, this invitation would be wrong: it gives way to "Downloading the prices of Forbidden Rites" (the league name in the text color), a bar of 220 × 4 px that grows with each request (white on the color of the controls, corners rounded by 2 px), and a short funny sentence on money and the market in faint text under it, drawn at random at each download among ten (like Discord), e.g. "Counting the Exalted Orbs one by one…". An item copied meanwhile shows normally.

### Window over the game

On Linux and Windows, the [hotkey](#price-check-hotkey) shows the price in the game, beside the item (owner, 2026-11-01). How each system does it, and what was tried in the game, is in the [technical choices](docs/technical-choices.md).

#### Opening, content and place

- **Every Ctrl+D opens it**, even on the item it already shows; on another item, it moves beside that one. On an empty cell, nothing opens.
- **A marker in the clipboard**: just before the copy, the hotkey replaces the item in the clipboard with "Exile Market: copying an item from the game", kept out of the history of the clipboard, since the same item copied again would change nothing in it. Any other text stays. When the game copies nothing, the marker stays in place of the item.
- **When it can't open at the right place**, the item only shows in the main window, and an open window over the game closes rather than show it beside another item: the pointer or the window of the game can't be read, or the clipboard can't be prepared. When the clicks that close it can't be read, it no longer opens, written to the log.
- **A Ctrl+C** only updates the main window, and closes the window over the game, which would show an item beside one it isn't (owner, 2026-11-01).
- **What it shows**: the item, the price and the offers of the main window, with the same actions, at the width of the narrow layout, without the title bar: the league can't be changed there. Its status bar has the ages of the sources on the left, and on the right the league on the color of its mode, not clickable. The main window shows the same item and keeps its place, minimized or not.
- **Where**: beside the panel of the game the item is in, which it never covers, left of the inventory for an item on the right half of the game, right of the stash otherwise. Its top is level with the pointer, the application not knowing where the item starts, and moves up as much as the window of the game needs.
- **As high as its content**, which grows with the stats shown, up to the height of the game; past it, its content scrolls.

#### Focus and keyboard

- **The game keeps the focus and the keyboard**: a click in the window stays in it, and the keys go to the game, but while a min or max field is edited, or [on a single screen](#on-a-single-screen) on Linux.
- **On Windows, a click in the window takes the focus** for a moment: the window gives it back to the game once the button is released. A click that opens a link (Check on trade) leaves it to the browser, one in a field keeps it. When Windows refuses to give it back, a click in the game does.
- **A click in a min or max field** gives the keyboard to the window, so that the number typed doesn't reach the game (its flasks and charms). The status bar says it, in the color of the text, in place of the ages: "Keys go to this window · Enter or Esc: back to the game".
- **The game gets the keyboard back** as soon as no field is edited: Enter, Esc, a click elsewhere in the window, the window closed. The number typed is settled as when the player leaves the field. A keyboard that went to another window meanwhile (a click in the main window, Alt+Tab) stays there.
- **Ctrl+D while a field is edited** gives the keyboard back to the game before the copy, and leaves the field. When Windows refuses, nothing is copied, so that the clipboard keeps what the player had in it.

#### On a single screen

On Linux, on a single screen in windowed fullscreen, the game holds the pointer: the window over the game would get neither the hover nor the clicks. The game lets the pointer go once another window is the active one (owner, 2026-11-07).

- **The window becomes the active window** of the desktop while the game holds the pointer, looked for when it opens and for 3 seconds after. The game stays above the taskbar.
- **The keys then go to it**, not to the game, which its status bar says the whole time: "Keys go here · Esc or move away: back to the game" until the window is pinned, "Keys go here · Esc or click outside: back to the game" once it is, or with the setting off ([Closing by moving away](#closing-by-moving-away)).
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

The click outside that closed the window reached the game too: an item picked up, the character moved (a player and the owner, 2026-12-19). With the setting **Close when the cursor moves away**, on by default ([Settings](#settings)), the window lives in three states (owner, 2026-12-20):

- **Opened** by Ctrl+D, it closes once the pointer moves away, as a tooltip: out of a circle of a cell and a half of the inventory around the point where Ctrl+D was pressed, and out of the way from there to the window, so that the pointer can reach it, as in the menus of the desktops.
- **Entered**, it closes 250 ms after the pointer leaves it, unless the pointer comes back.
- **Pinned** by a click or a turn of the wheel in it, it stays wherever the pointer goes, until a click outside it.

In each state, the game left closes it, and Ctrl+D on another item opens it there. A pointer already away when the item arrives closes it at once. The setting counts from the next opening, on another item too.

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

### Item block

#### Name and base

- **The name of the item**, in its rarity color, as the game writes it ("Exceptional Chiming Staff").
- **Check on trade**, a pill at the top right, opens the browser on the search for this item in the selected league, on the trade site of the language of the item, among the sellers of the setting **Sellers** ([Settings](#settings)): a unique by its name and base type, an item of the currency exchange on its exchange page, the others by their base, with the filters as the player left them. No pill while the league, or the base of a magic item, isn't known.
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
- **On its row**, the number of active filters ("3 filters"), when the row has room for it; with the stats unfolded, **Uncheck all** and **Reset** at the right end, each only when it has something to do ([Changing the filters](#changing-the-filters-and-local-stats)).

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

#### Fixed-name items (currency exchange and uniques)

- **The price** in **Divine Orbs**, **Chaos Orbs** and **Exalted Orbs**, side by side, each with its orb icon, so that it is readable at any time of the league.
- **An amount too small to matter**, under 0.1 Divine Orb or 0.1 Chaos Orb, isn't shown, and the currencies left move to the left: an item worth 1 Exalted Orb shows only "1" with its orb, in the first column. The Exalted Orbs are always shown. The unit price of a stack leaves these amounts out too.
- **A stack**: the large price is always the value of what was copied, the whole stack, with "Stack of 7" on the right of the title and the unit price on a small line: "Unit price: 0.25 div · 2.49 c · 182 ex".
- **On the right of the title**, the number of offers behind the price of a unique ("23 offers"). An item of the currency exchange always has plenty: the size of its stack instead, nothing for a single item.
- **The trend**, the change first, in green when the price rises and in red when it falls, without icon: "+4% over the last 3 days", "−11% over the last 7 days" (a real minus sign). It compares the price with the oldest known one of the last 7 days: fewer days for an item listed lately. Under 1 % of change, "Stable over the last 7 days" in gray; no trend without a past price.
- **The name of an orb under the pointer** (owner, 2026-11-06 and 2026-11-18): over the icon of an orb or its amount, in every price of the block but the unit price, a tooltip writes its name, then in gray what one orb is worth in the others: "Divine Orb" / "1 = 712 Exalted Orbs", "Chaos Orb" / "1 = 70 Exalted Orbs", "Exalted Orb" / "712 = 1 Divine Orb". A new player knows which orb they see, the Greater and Perfect Orbs sharing the icon of their orb, and every player reads the rate of the day.
  - The rate is the one the prices of the block are converted with, from the price database ([Data sources](#data-sources)): over the last hour, not that of the instant at the exchange of the game.
  - It is written whole from 10, never cut short with "K" as the prices are, since a rate is read for its precision ("1 = 1049 Exalted Orbs"), and with two decimals at most under 10.
  - The tooltip is in the language of the interface, the name as the trade site writes it, while the currencies of the offers are named in the language of the item.
  - In the window over the game, it opens without taking the focus of the game.
- **A price that stands on too little** says it on a small line under the title, in the yellow of the warnings, with its reason: "Low reliability: 4 offers" for a unique on fewer than 5 offers, "Low reliability: 3 trades" for an item of the currency exchange on fewer than 10 trades, "no offer lately" or "no trade lately" without any.
  - A reliable price says nothing: a mark would promise what a price of the trade site can't (owner, 2026-11-17 and 2026-11-18).
  - The amounts stay as they are: more than half of the items of the exchange stand on so few trades (355 of 638 on 2026-11-09), and fainter amounts would cast doubt on them all (owner, 2026-11-10).

#### Estimated price (rare, magic and normal items, jewels, skill gems)

- **Before the search**, the title is already **Estimated price**, with faint dashes in place of the three amounts, their orbs faint, then one line that leads with the action: "Search the offers below to estimate its price." (owner, 2026-11-21).
- **After the search**, the estimate is the median of the 5 cheapest similar offers, the suspicious ones left out, in the three currencies, with the number of similar offers found on the right of the title ("18 similar").
  - **How it is made**, on a line under it, with the range of the offers counted, from the cheapest to the dearest, which tells at a glance how far apart they are: "Median of the 5 cheapest similar offers, 2 to 3 div." The range is in Divine Orbs when the median reaches one, in Exalted Orbs under it; there is none when both ends are written the same, nor for one offer.
  - **With fewer than 5 offers counted**, the median of all of them: "Median of the 3 similar offers, 40 to 300 ex.", or "Price of the only similar offer.", and "Low reliability: 3 similar offers" under the title, as for a fixed price. Both count the offers of the median, the right of the title those found: "6 similar", then "Low reliability: 4 similar offers" when two are suspicious.
- **The offers are compared in Exalted Orbs**, with the rates of the price database, the trade site sorting them with its own: the Chaos and Divine Orbs at the rates the block shows, another item of the currency exchange at its price there, a Vaal Orb or a Mirror (owner, 2026-11-01).
- **An offer that isn't counted**, nor ever suspicious: without a price; in a currency the price database doesn't price (a Wombgift), or prices on fewer than 10 trades, some of these prices being absurd (a Lesser Charging Rune at 40,156 ex), even that of a Mirror in a thin league (owner, 2026-11-01); or of another kind of quality than the one searched ([List of offers](#list-of-offers)).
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
| Fixed-name item whose price isn't known yet | The reason, in one line: "The prices of <league> are downloading…" during the download of a league without a cache; without any known price, "Prices unavailable, retrying…" when the price database can't be reached and "Prices can't be read, retrying…" when it answers something the application can't read; "The French item names are downloading…" for an item copied in French, or an unidentified unique, before the names of the trade site arrive. |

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
- **The filters belong to the item copied**, the state tags lit too: another item shows its own, by default or as the player left them when it is one of the last 10 items copied ([Item detection](#item-detection)). A number being typed when another item arrives is settled, as leaving the field does, in both windows.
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
- **Each row** shows the asked price with the icon of its currency, its name after it in weak text, in the language of the item ("Exalted Orb"), then the listing time after a mark. Every other row is lighter.
  - **The mark**: for an offer in person, a dot for the seller status, green online, yellow away, red offline (a seller gone since the search, among the next offers); for an offer of instant buyout, which has no seller status, a cyan bolt of the same size, its name under the pointer (owner, 2026-11-28).
  - **Every currency is named**, the three orbs too (owner, 2026-11-01): a screen reader reads the name, and some currencies share an icon, as the Perfect Exalted Orb and the Exalted Orb. A name too long for its column is cut with "…", and shows whole in a tooltip on a row of the currency exchange, which has no other.
- **The item level** (owner, 2026-12-09), for a normal, magic or rare item, a jewel too: a column "ILVL" between the price and the listing time, in the color of the text at the level of the copied item or above, faint below, since an offer of a lower level is less comparable, and often why it is cheaper. An offer without a level leaves its cell empty. No column for a unique, whose modifiers don't depend on its level, a waystone, told by its tier, nor a gem, by its own level.
- **The rarity** (owner, 2026-12-15), for a normal, magic or rare item, a jewel and a waystone too: a bar 3 px wide on the left edge of the row, in the color of the rarity of the item offered, whether the rarity is searched or not ([Normal items, sockets and quality](#normal-items-sockets-and-quality)). No bar for a unique, a gem nor the currency exchange, whose offers are all of one kind, nor for a rarity the trade site doesn't tell.
- **A screen reader** reads the price, the rarity, the level, then the instant buyout: "2 Divine Orb, rare, ilvl 82, Instant buyout".
- **An offer priced in Waystones**, or in a currency the application doesn't know (added to the trade site since the icons were taken), is left out without a word: such prices pollute the market, a waystone isn't even stackable, and the application doesn't encourage them (owner, 2026-11-01). The trade site can't leave them out itself, its price filter taking a single option (checked on 2026-11-01), and still counts them in its total: "6 of 84". A page whose offers are all left out shows only the double chevron, which fetches the next ones.
- **An item of the currency exchange** has the price per unit, the stock and the listing time. Its offers are paid in Exalted Orbs, in Divine Orbs for the Exalted Orb itself, and come from the sellers in person, whatever the setting **Sellers**: it can't be listed for instant buyout.
- **A suspicious offer**, usually bait or a mistake, has its amount struck through, its price and the name of its currency faint, and "?" after that name. It is under a quarter of the reference price, that of the price database for a fixed-name item, and isn't counted in an estimate ([Estimated price](#estimated-price-rare-magic-and-normal-items-jewels-skill-gems)). A price of low reliability judges no offer: it would tell honest ones (owner, 2026-11-18).
- **An offer the estimate doesn't count** has its price, its icon and the name of its currency faint, and the reason after that name, after a faint dot. It is never suspicious.
  - **For its currency**, without price or priced on fewer than 10 trades: "Lesser Charging Rune · not counted" (owner, 2026-11-18). Not for a unique, which has no estimate, nor before the prices of the league are known.
  - **For its kind of quality**, when the copied item has the quality of a catalyst and was searched with it, a minimum or a maximum in its field: the trade site then finds the offers of any kind, and those of another one have another market. The kind is written as its filter, so that it isn't read as the name of a buyer: "Divine Orb · Attack quality" (owner, 2026-11-01). The note of the estimate says it too: "Median of the 5 cheapest similar offers of mana quality." A kind the application doesn't know, on the item or on the offer, can't be told apart: the offer counts.
  - The offers shown are those of the last search: a filter changed since changes nothing until the next one.
- **The next offers**: a double chevron under the list, the whole width clickable, loads 10 more. A spinner takes its place while they come. When they can't, the reason shows in weak text above the chevron, which asks them again: "The trade site can't be reached.", "The answer of the trade site can't be read." or "The trade site refused this search."; nothing for a limit, which the waiting block tells.

#### No offer and items copied again

- **No offer**: "No offer with these filters." ("No offer online with these filters." when every seller searched is online or away), then "Uncheck a stat or lower a minimum, then search again.", only when none is left to fetch.
- **An item copied again** among the last 10 ([Item detection](#item-detection)) shows its last offers, with their age ("searched 5m ago"), and the double chevron loads the next ones of its own search, even after the search of another item; fewer come when the trade site withdrew some since.
  - A search left before its answer came, failed or refused isn't kept: the item comes back as before its first search, the waiting time still counted.
  - The offers of every item are forgotten when the league changes.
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

#### Opening, language and window

The gear opens the settings, which replace the content of the window in the narrow layout; the gear stays lit while they are open. A second click on the gear, or Escape, closes them. An item copied in the game closes them too, so that its price shows up. In a window too low for them, they scroll under their tabs, which stay in place, like the bug report, from the top at each opening and at each change of tab; the wheel closes the list of the keys of the hotkey, which would otherwise stay without its button.

The settings are sorted in **two tabs by topic** (step 20e, owner, 2026-12-19 and 2026-12-25; mock-up section "Settings in tabs (20e)", 6, 7, 10 and 16), because on one page they took 938 px for 664 shown at the first size of the window, their last two rows under its edge; each tab fits in it, in both languages:

- **General** ("Général"): the groups **Language**, **Game** and **Hotkey**.
- **Search** ("Recherche"): the groups **Offers** ("Offres"), the search on the hotkey and the sellers; and **Filters** ("Filtres"), the pseudo totals, the modifiers of a rare checked at first and the values the filters start at.
- **The rule**: a setting goes to General only when it has no topic of its own; the market (step 26) will take a tab of its own.
- **Their look**: the names, in the size of the body, weight 600, from the left edge of the settings and 20 px apart, on a band of their own glued under the title bar (Colors, Band of the tabs); the one shown in the main text color, over a white mark of 2 px as wide as its name, on the edge of the settings; the others in weak text, in the main text color under the pointer or with the focus of the keyboard. No title "Settings": the gear, lit, says it.
- **A click** on a tab shows it, and closes the list of the keys of the hotkey if it is open. The settings open again on the tab left (tuning the filters goes back and forth between an item and the settings), and on General at a new launch: the tab isn't saved in the settings file. A screen reader says a tab, selected or not.
- Rejected: *Normal* and *Advanced* (the owner's first idea), which hides the settings players asked for behind a word that says not to touch them, and would part the settings of the market; the title kept above the tabs; always General when the settings open again; for the look, pills, which read as one more setting beside those of **Filters start at**, two halves, the one shown in the color of the settings (the owner's second choice), the names in the place and the font of the title, an underline over a line across the window.

- **Language**: *System* (default), *English* or *Français*.
  - *System*: the language of the system, when the interface has it (one of the preferred languages of the system, in their order); English otherwise.
  - *English* or *Français*: the interface stays in that language.
  - The language of the copied items never changes the interface, so that it never changes without the player asking: it only chooses the item names used to find the prices and the trade site to search (`fr.pathofexile.com` for a French item).
- **The checkbox rows** (mock-up section "Close with the game (20a1)", D wide chosen by the owner on 2026-11-17): each checkbox alone on the left, its title on its right, and under the title, in faint text, one short line that says what it does, as wide as the settings (under the keys of the hotkey too); the rows of the checkboxes 12 px apart, closer than the other fields.
- **The groups of the settings** (mock-up section "Pseudo totals (20b)", D chosen by the owner on 2026-11-17): each under a label, like Language: in the tab General, **Language**, then **Game** ("Jeu"), Always on top and Close with the game, then **Hotkey** ("Raccourci"), the price check in the game and Close when the cursor moves away; in the tab Search, **Offers** ("Offres"), then **Filters** ("Filtres") (step 20e, above; one group **Search** before). Each label in the main text color, 12 px, weight 800 (the mock-up says 700, which the application doesn't embed: its Manrope has 400, 600 and 800), and a line of the control line above each group but the first of its tab, 14 px over it (step 22s, owner, 2026-11-28: the groups didn't stand out; D among a white label, a line above, a line after the label, and both).
- **Always on top** (under Game): keeps the window above the other windows, for players with a single screen, when the game is in windowed or borderless mode. Off by default. Its line: "Keeps the window above the game." ("Garde la fenêtre au-dessus du jeu."; the modes of the game left out, so that it holds on one line, owner, 2026-11-17).
- **Close with the game** ("Fermer avec le jeu"; owner, 2026-11-06), under Always on top in Game, its line "Exile Market quits when Path of Exile 2 closes." ("Exile Market se ferme quand Path of Exile 2 se ferme."). Off by default; Linux and Windows only, like the hotkey (none on macOS, where nothing is built yet for the client of the game). Checked, the application quits once Path of Exile 2 was seen running and then closes, so that launching the tool before the game doesn't close it; checked while the game runs, it closes with it too. The game is seen running from its window, open, not only active. It is told closed once its window has been gone for 5 seconds in a row, so that a window the game makes again (a change of the display mode, maybe) doesn't close the application in the middle of a game: the application closes up to 5 seconds after the game (6 on Windows, whose windows are read once a second). A game that crashes, or closes for a patch, closes it as well: the player starts both again (owner, 2026-11-17). Before quitting, the application saves as when the player closes it, and writes "Closing with the game" in the log, before the line of every end, "Exile Market closed", so that the end isn't taken for a crash nor for the player's.
- **Search the offers on the hotkey** ("Chercher les offres au raccourci"; step 22aa, owner, 2026-12-14 and 2026-12-16, mock-up section "Auto-search (22aa)", A), first under Offers, its line "With the hotkey, an item to estimate is searched at once, within the limits of the trade site." ("Au raccourci, un objet à estimer est cherché tout de suite, dans les limites du site d'échange."). On by default (owner, 2026-12-14). Linux and Windows only, like the hotkey. Checked, the hotkey starts the first search of an item to estimate ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)); unchecked, a search runs on a click only, as before. It applies to the next copy. Kept with the hotkey in the settings file (`[hotkey]`, `searches = true`); a file written before it takes it on. Rejected: "Auto-search offers" (the owner's example), which doesn't say that a Ctrl+C doesn't search; "Estimate at once".
- **Show the pseudo totals** ("Afficher les totaux pseudo"; step 20b), first under Filters, its line "Resistances, life, mana, attributes and item rarity, added up." ("Résistances, vie, mana, attributs et rareté, additionnés."). On by default, so that nothing changes for whoever leaves it. Off, the **Pseudo** group of a rare or magic item and a jewel (see [Rare and magic items](#rare-and-magic-items)) isn't shown nor searched, and the lines a total would count start as when no total counts them: checked on a magic item; on a rare, whose modifiers start unchecked, the base type is left checked alone, and the price block asks for a stat ("Check a stat that sets this item apart to estimate it."). It applies at once, to the item shown too, like a filter the player changes: its offers stay those of the last search until the next one; a filter of a total the player changed is kept, and comes back with the group.
- **Check the modifiers of a rare item** ("Cocher les modificateurs d'un objet rare"; step 20d, the request of a player on 2026-12-19, owner's choices of 2026-12-24, mock-up section "Rare lines checked from a tier (20d)", 1, 3 and 11), under Filters after the pseudo totals and before **Filters start at**, the two settings that shape the filters an item starts with: its title on a line of its own, then four pills on one row, drawn as those of **Filters start at**: *None* ("Aucun"), `T1`, the tiers 1 and 2, and the tiers 1 to 3. **None** at first, the rule before the step: every modifier of a rare starts unchecked (owner's choice of 2026-11-10). Its line, under the pills, follows the pill chosen, one sentence on one line at the width the window starts at, in both languages (owner, 2026-12-24: what the choice does, not what it costs; in a window narrowed to its least width, the two longest French sentences take two lines): "Every modifier of a rare item starts unchecked." ("Tous les modificateurs d'un objet rare partent décochés."); "The modifiers of tier 1 of a rare item start checked." ("Les modificateurs de palier 1 d'un objet rare partent cochés."); "The modifiers of tiers 1 and 2 of a rare item start checked." ("Les modificateurs de paliers 1 et 2 d'un objet rare partent cochés."); "The modifiers of tiers 1 to 3 of a rare item start checked." ("Les modificateurs de paliers 1 à 3 d'un objet rare partent cochés.").
  - **A pill of several tiers** joins its two tiers with a small arrow drawn between them: `T1`, the arrow, `T2`, and `T1`, the arrow, `T3` (11 of the mock-up section, the owner's idea and choice on 2026-12-24: with a dash, `T1–T3` may read as T1 and T3, without T2). The arrow points right, a shaft and an open head, 11 px wide and 9 px high, a line of 1.5 px with round ends, drawn as the icons in the color of the text of its pill (dark in the white pill), 3 px from each tier, on the middle of the capitals. A screen reader says the setting, then the pill in words, as for the pills of **Filters start at** ("Check the modifiers of a rare item: T1 to T3", "Cocher les modificateurs d'un objet rare : T1 à T3"; "T1 and T2", "T1 et T2"; "None", "Aucun"). Rejected: 10, the dash; 12, the arrow of the font (`→`, which the Manrope of the application holds and would cost no code, Claude Code's advice: the arrow drawn takes a pill of its own kind, about 40 lines in `src/ui/widgets.rs`, whose row of pills draws one text per pill; 89 once written, in a file of its own, `src/ui/widgets/pill_label.rs`, and 24 for the arrow in `src/ui/icons.rs`).
  - It chooses the lines of a rare item that start checked, and nothing else ([Rare and magic items](#rare-and-magic-items), the modifiers of a rare checked from a tier): not those of a magic item, of a unique nor of a waystone.
  - It applies at once, to the item shown too, like **Filters start at**: its lines the player hasn't changed follow the new choice, a filter the player changed is kept, **Reset** brings back the checks of the setting, and its offers stay those of the last search until the next one. Saved in the settings file beside the share the filters start at, as the worst tier checked (`checked_tiers`, from 0 for *None* to 3); a value the application can't read takes *None* (Settings file), and a file written before it takes it on.
  - Rejected: a checkbox, then the pills of the tiers under it (2: the tier kept while it is off, for one control more); the tiers up to T5 (4: half of the rare test items then start with four stat filters or more) or T1 and T2 alone (5); a second sentence under the pills ("Each line checked finds fewer offers."); "T1 to T3" in words in a pill (owner).
- **Filters start at** ("Les filtres partent de"; step 22y, owner, 2026-12-14 and 2026-12-16, mock-up section "Filter start values (22y)", F2 with D1), last under Filters, its title on a line of its own, then seven pills on one row, `70 %`, `75 %`, `80 %`, `85 %`, `90 %`, `95 %` and `100 %` (the sign in each pill: alone after the last one, it read as an eighth choice; in the title, one more word), the one chosen white with dark text, the others in faint text on the dark of the controls, lighter under the pointer; a click chooses one. **90 %** at first, the rule before the step. Its line, under the pills: "A share of the item's values: similar items, not only identical ones. Lower finds more offers, weaker ones first." ("Une part des valeurs de l'objet : des objets proches, pas seulement identiques. Plus bas, plus d'offres, moins bonnes en tête."), and at 100 % "The values of the item: every offer is at least as good on each filter, but fewer are found." ("Les valeurs de l'objet : chaque offre le vaut au moins sur chaque filtre, mais on en trouve moins.").
  - It sets the share of the values of a rare, magic or normal item and of a jewel the filters of its lines, of its pseudo totals, of its defences and of its DPS start at, and of the percentages of a waystone ([Rare and magic items](#rare-and-magic-items), [Waystones and gems](#waystones-and-gems)): a minimum at that share of the value, a maximum at as much above it for a line better lower, rounded as before. Not the uniques, whose filters start at their values ([Uniques and the value of a line](#uniques-and-the-value-of-a-line)), nor the filters that start at the value of the item already (the item level, the sockets, the quality, a gem) or at the level of a waystone. Whether a total, a defence or a DPS compares the item is told at that share (Filters that compare the item).
  - It applies at once, to the item shown too: its filters the player hasn't changed start again at the new share, a filter the player changed is kept, and its offers stay those of the last search until the next one, like the pseudo totals. Saved as a whole number of per cent; one written by hand that isn't among the seven takes 90 %, as any value the application can't read (Settings file).
  - Why: a friend of the owner didn't understand why the minimum was under the item he had copied, which nothing in the window said; the tooltip of a range field now says where its number comes from (Range field). Measured on 2026-12-16 ([Trade site usage](docs/trade-site-usage.md)): a rare searched by its three totals found 4 offers at 90 %, and 3 or 1 at 100 %, every estimate of low reliability; a bow searched by its physical DPS, 551 and 361 offers, the same cheapest at both. On the 51 rare and magic test items, no total and no DPS stops comparing the item from 90 % down to 70 % (the first at 50 %): a low share costs no estimate there, only weaker items among the cheapest offers, which pull the estimate down; the line says so.
  - Rejected: a slider with its value written after it (F1, the owner's first word on 2026-12-14), and a gauge of seven small rectangles, filled up to the one chosen, as the speed of another project of the owner: seven values are seen and taken in one click as pills; 100 % at first (D2, the owner's first wish on 2026-12-14), which leaves a rare searched by its totals one or two offers (Claude Code's advice, left unanswered by the owner on 2026-12-16, as the uniques left out).
- **Sellers** ("Vendeurs"; step 22s, [issue #280](https://github.com/sylent-dev/rust-exile-market/issues/280)), under Offers after the search on the hotkey, its title on a line of its own, then three radios, one per line: *Instant buyout and in person* (default, "Achat immédiat et en personne"), *Instant buyout* ("Achat immédiat"), *In person* ("En personne"); its line "An offer of instant buyout is a real price, even with its seller offline." ("Une offre à achat immédiat est un vrai prix, même vendeur hors ligne."). The searches of items ask the trade site for `available`, `securable` or `online`; the links of **Check on trade** too. It applies to the next search; the offers shown stay those of the last one. Left out: *Any*, whose offers in person of sellers offline can't be bought and would lower the estimates; *In Person (Online in League)*, which found as many offers as *In person* (measured on 2026-11-28). In person is the choice of a player who doesn't want to pay the gold of the instant buyout. Mock-up section "Seller status (22s)", S1; rejected: a list on one row, a group of its own.

#### Hotkey

- **Hotkey** (step 14c3, mock-up sections "Hotkey setting (14c3)" and "Hotkey list (14c3b2)"; Linux and Windows only, none on macOS): under the label "Hotkey", a checkbox "Price check in the game" (on by default), its keys on the right of the row (Ctrl+D, or the keys of the settings file since step 14c3b1, see [Item detection](#item-detection)). Under the row, in faint text and under its keys too (the checkbox rows, above), "Copies the item under the cursor and shows its price over the game."; while its key is taken by another application, the line says it in the color of the warnings instead, its two sentences on two lines (the owner's choice on 2026-11-03, as in the empty window): "**Ctrl+D** is taken by another application." then "Choose another key, or copy with **Ctrl+C**." (the keys joined and in bold, owner's choice on 2026-11-03).
  - **The keys, a split button** (step 14c3b2, the owner's choices on 2026-11-03, option E of the mock-up section "Hotkey button split (14c3b2)"): the keys joined as text (`Ctrl+D`) on the dark of the controls, in the color of the text (faint while the hotkey is off), then a white square as high as the button with a chevron pointing right, like the one of the league, turned down while the list is open. The whole button opens and closes the list, its dark part lighter under the pointer; white stays the color of the main action, the chevron. The key caps are kept for the empty window only.
  - **The list** (step 14c3b2), under the button, its right edge on the right of the button, with the shadow and the opacity of the list of the leagues: one row per key, written as text, the chosen one checked on the left and on the lighter background of the hover; the first says "Default" on its right, in faint text. Five keys of two keys at most (the owner's choice: three keys are awkward to press in the game): **Ctrl+D** (the default, the key players know), **Ctrl+G**, **Alt+G**, **F3** and **F4**.
    Checked on 2026-11-03 against the keys of Path of Exile 2 (the owner's `poe2_production_Config.ini`, both schemes: Ctrl+Q, W, E, R, T cast the skills of the second bar, Ctrl+U opens the atlas; with WASD movement, W A S D move (Z Q S D on AZERTY), Ctrl+F is a skill, Ctrl+D detonates the mines, Ctrl+Z picks up; Alt held highlights the items, so that Alt with a key of the movement would stop the character; F1 shows the performance overlay, F8 takes a screenshot), the keys the chat and the stash keep (Ctrl+C, V, A, F, Ctrl+Enter; Ctrl+Alt+C, the advanced copy), the default keys of Exiled Exchange 2 (Ctrl+D, Ctrl+Alt+D, Shift+Space, F5, F9) and of the systems (Ctrl+F1 to F12 and Alt+F1 to F4 on KDE and GNOME, F12 kept by Windows for its debugger, Shift+Tab and F12 of Steam): G is used by no scheme and sits at the same place on QWERTY, AZERTY and QWERTZ, and the game leaves F3 and F4 free (tried in the owner's game). A click on a key chooses it: the list closes, the keys are saved and replace the previous ones at once (released, then grabbed while the game is the active window, otherwise when it next becomes it), and the line of the key taken goes away until the new keys are tried. A click outside the list, or Escape, closes it (Escape closes the list before the settings); a click on another setting closes it too, and still changes that setting.
    Opened from the keyboard, the list starts on the chosen keys (on the first row for keys written by hand), the arrows up and down go from row to row without leaving the list, Enter chooses, and the keyboard goes back to the button when the list closes; opened with the mouse, no row takes the keyboard, so that the button isn't left lit as under the pointer. The settings closed while the list is open, they open again without it. Keys of the settings file outside the list (written by hand) show in the button, with no row checked ("Other…" would show them, a later idea of step 20).
  - In French, Shift is written "Maj", as on French keyboards and in the French texts of Windows ("Ctrl+Maj+D"), in the button, the list, the sentences and the key caps of the empty window. Turned off, the key is released at once, and the line taken goes away; turned on, it is grabbed at once while the game is the active window, otherwise when the game next becomes it. A later idea, done only if players ask (step 20, More settings): "Other…", last in the list under a line, waits for the next keys ("Press the keys…" in the colors of the text and of the background swapped, pulsing softly, the line "Hold Ctrl or Alt with a letter or a number, or press F2 to F11. Esc: cancel."), a key that can't work refused with a line in the color of the warnings ("**Ctrl+C** copies the item already: choose another key."), the previous key kept; the rules of 14c3b (a tooltip of the keys allowed and of the danger zone, a warning for a risky key) are in the archive of step 14c3b (`docs/roadmap-archive.md`) and the mock-up section "Hotkey rules tooltip (14c3b)".
- **Close when the cursor moves away** ("Fermer quand le curseur s'éloigne"; step 20c, owner, 2026-12-20, mock-up section "Closing by moving away (20c)", name 2), under Hotkey after Price check in the game, its line "The window over the game closes once the cursor moves away; a click in it keeps it until a click outside." ("La fenêtre par-dessus le jeu se ferme dès que le curseur s'éloigne ; un clic dedans la garde jusqu'à un clic ailleurs."). On by default (owner, 2026-12-20: much friendlier). Its words are those the interface already uses (owner, 2026-12-20, after the code review of 20c4 found the first ones beside them): the cursor, as the line of the hotkey says ("under the cursor", rather than the pointer of the first name), "par-dessus le jeu" (rather than "sur le jeu") and "clic ailleurs" as in the status bar (rather than "clic à côté"). The specifications and the code keep the pointer for what the system reads. Linux and Windows only, like the hotkey. Checked, the window over the game closes when the pointer moves away, and a click in it pins it under the veil ([Closing by moving away](#closing-by-moving-away)); unchecked, it closes on a click outside it, as before. It applies at the next opening of the window over the game. Kept with the hotkey in the settings file (`[hotkey]`); a file written before it takes it on. Not under Game, where it would follow Close with the game, which quits the application: under the hotkey, it reads as the window of the price.

#### Saving and status bar

The settings are saved as soon as they change. The bottom of each tab shows, in faint text, the sentence "This product isn't affiliated with or endorsed by Grinding Gear Games in any way." While they are open, the status bar shows the version, the author and the link to the donation page in place of the age of the sources: "Exile Market 0.1.0 · Made by Sylent · Support on Ko-fi" ("Créé par Sylent · Soutenir sur Ko-fi" in French; the site of the author, `sylent.art`, removed on 2026-11-14), and a newer version when one is out (see [Updates](#updates)). "Support on Ko-fi" opens the donation page (`https://ko-fi.com/sylentdev`) in the browser, gray, white under the pointer and never underlined, without an icon: a donation is voluntary and unlocks nothing, so the link stays in the settings, never in the title bar nor in a bubble (mock-up section "Donation link (18b)", the owner's choice on 2026-11-14). It was first a line above the disclaimer, "Exile Market is free. Support it on Ko-fi", moved to the status bar once the settings grew past the window at its first size (mock-up section "Ko-fi in the status bar (22ac)", the owner's choice on 2026-12-16), so that it shows at every height without scrolling. When the line is too long for the window (a newer version out, in the narrowest window), the author is cut with "…", the newer version and the link staying whole.

### Updates

At launch, the application asks the GitHub releases for the latest version, once (the latest release, never a draft nor a pre-release). When it is newer than the running one, a bubble under the league block says "Exile Market **0.2.0** is available." ("Exile Market **0.2.0** disponible.", one line like the English, the owner's choice on 2026-11-04), the version in bold, with a **Download** pill ("Télécharger") that opens the page of the release in the browser, and a close icon; the player installs it (the automatic updates are step 21). Mock-up section "Update notice (15)", option A chosen by the owner on 2026-11-04.

- The bubble has the look and the place of the bubble of a new league; when both show, it goes under it, aligned on its left. It shows over the item, the empty window and the download of the prices, not over the settings, nor in the window over the game, which has no title bar.
- **Download** opens the page and hides the bubble until the next launch, where it comes back while the running version is still older: the player may not have installed it.
- **Closed**, the bubble doesn't come back for that version during the league of the moment, kept in the settings with the version. It comes back for a newer version, and when a new league starts while the application is still not up to date (the owner's choice on 2026-11-04): a new league is when an old version is the likeliest to break (new modifiers and uniques, maybe a change of the copied text or of the trade site). The league of the moment is the first current league of the price database, whatever the league the player plays; closed between two leagues (no current league), the bubble comes back once the next one starts; closed before the leagues arrive, the bubble takes the league of the moment that arrives as its league (or none, between two leagues).
- While a newer version is out, the status bar of the settings tells it after the running version: "Exile Market 0.1.0 · 0.2.0 available · Made by Sylent · Support on Ko-fi" ("0.2.0 disponible"), the new version a link to the page of the release, written like the link of the donation page (gray, white under the pointer, never underlined), so that a player who closed the bubble finds the version again; no button.
- Without network, before the first release (GitHub answers 404), or when the answer can't be read, nothing is shown; the log says why.

### Bug report

#### Opening and preview

A bug icon in the title bar, left of the gear (the "bug" icon of Lucide, tooltip "Report a bug"), opens the bug report: a preview of the report that will open on GitHub, in place of the content of the window, like the settings. Mock-up section "Bug report (16)", the owner's choices on 2026-11-04: the icon stays in sight while the first players find the bugs, one click from the item where they see one (a wrong tier, an odd price); it may become more discreet once the application is stable and the issues fewer (step 22).

- The bug stays lit while the preview is open. A second click on the bug, or Escape, closes it and shows again what the window showed; the gear opens the settings in its place; an item copied in the game closes it, like the settings. No bug in the window over the game, which has no title bar.
- **The preview**: the title "Report a bug", the sentence "The report opens on GitHub with the text below. Describe what happened there, then send it.", then what the report carries, as it will be sent, in boxes on the dark of the controls, in the monospace font:
  - under "Sent with the report": the version (`Exile Market 0.1.0`), the system (Linux with its desktop and X11 or Wayland, Windows or macOS with its version), the languages of the interface and of the last item copied, the league with its mode, and the settings (always on top, close with the game, the hotkey on or off and its keys, the closing by moving away on or off, the search on the hotkey on or off, the pseudo totals shown or hidden, the sellers searched, the share the filters start at, `Filters start at: 90 %`, the tiers of a rare checked at first, `Rare modifiers checked: none`, or `T1`, `T1 to T2`, `T1 to T3`, in words, a dash reading as two tiers; close with the game and the hotkey on Linux and Windows only), a line that wraps in the preview of the narrow window;
    A sixth line only when the trade site told its limits in a way the application couldn't read since the launch (its headers changed), `Trade site limits not read:` then each case met, joined by ` · `: `policy` and the name of the first policy the application didn't know, `rule` and the first rule it couldn't read (its name, its limits, ` / `, its state), `an answer without limits` when a search, or the fetch of its offers, succeeded without telling any. Mock-up section "Limits not read, in the bug report (22u)", lead 1, the owner's choice on 2026-11-29: the log tells each case once per launch, and that line soon leaves the last lines the address sends, while the summary is sent whole; with what the trade site wrote, the reading is fixed from the issue alone. Each text of the trade site is written on one line and cut at 200 characters, as in the log.
  - under "Log": the last lines of the log, the box scrolled to its end and scrolling inside, so that the window keeps its height. Each line is written short: its time, its level and its message, without the date. The names of the windows other than the game, which the log writes since step 14c1 (`steam`, `firefox`…), are written "another window": they never help with a bug and tell what the player runs. Under the box, in faint text: "Its last lines. The other windows are written "another window"." On the right of the label, two pills joined on the dark of the controls, "This session" and "The previous one" ("Cette session", "La précédente"), the chosen one white, choose the log sent, one at a time: both would halve the lines of each in the address, and after a crash the session in progress holds only its start. At a click, the white pill slides to the other one, its width following the word, in 220 ms that slow down at the end, without overshooting (mock-up section "Bug report log (16b2)", the owner's choices on 2026-11-04: the pills rather than tabs on the box or radios, the white telling a thing to click; the calmest of three slides); it is placed at once when the preview opens, never slid then.
    The previous one is chosen at once when its session ended without "Exile Market closed" (a crash, or a stop by the system: the player opens the application again to report it); in the first session, without a previous log, or with an empty one, or when it couldn't be kept at the start, there is no choice. A click during a slide turns the pill back from where it stands.
  - a checkbox "Join the item shown: **Headhunter**" ("Joindre l'objet affiché : **Chasseur de têtes**"; the colon in place of a comma, the owner's choice on 2026-11-04), checked by default when the window shows an item (or showed one under the settings): its text as copied from the game joins the report. Over an item that couldn't be read, "Join the item that couldn't be read", its text the most useful part of the report. No checkbox before the first item. A name too long for the window (a magic item, its affixes in its name) is cut with "…", never the start of the sentence, and the whole sentence shows in a tooltip.
#### Open on GitHub and Copy the log

- **Open on GitHub** (the white pill) opens in the browser the bug report form of the repository (`https://github.com/sylent-dev/rust-exile-market/issues/new?template=bug-report.yml&…`), its fields "Version and settings", "Item" and "Log" filled through the address. The player signs in to their own GitHub account, writes a title and what happened ("What happened?", "What did you expect?"), and sends it: nothing is sent from the application, which holds no GitHub token. The preview stays open, to copy the log after.
- The address has a limit: GitHub answers an error from about 6,900 characters (500, then 414 from 9,000; measured on 2026-11-04, signed out). The address keeps under about 6,000 characters once encoded: the summary and the item first, then the last lines of the log that fit; the preview shows exactly the lines sent.
- **Copy the log** (a pill on the dark of the controls, right of "Open on GitHub") copies the whole log of the session chosen, written the same way, to paste into the issue when its last lines aren't enough (its last 60,000 bytes, from the start of a line, under the 65,536 characters GitHub takes in the text of an issue, the limit its API names when it refuses a longer one, checked on 2026-11-13; a session of play logs a few kilobytes, so only a long session loses its first lines, and then its first line is "… (first lines left out)", in English as the log; the preview and the address keep only the last lines that fit in the address, which never reach that cut, and "Its last lines." says it already: the line is in the copy only); it turns to "✓ Copied" (the check mark before the word, in the weak color) until the preview closes, while the log copied is the one chosen: the other log, not copied yet, offers "Copy the log". When the system refuses the log, the pill reads "Not copied, try again" in red ("Non copié, réessayer"), never "Copied", and a click tries again. No pill when the log can't be read.
- Under the pills, in faint text: "A GitHub account is needed."
#### Language, privacy and GitHub only

- The report is written in English, the language of the issues, whatever the language of the interface; the texts of the preview are translated ("Signaler un bug", "Ouvrir sur GitHub", "Copier le journal").
- The report holds nothing the player doesn't see in the preview: the texts copied outside the game are never logged, the home folder is written `~`, and the names of the other windows are left out.
- GitHub only, the owner's choice on 2026-11-04: a Discord channel can't be prefilled (no address writes a message, and a webhook would put a secret in the application), nor follow a bug to its fix. When a Discord server exists, "Copy the log" may become "Copy the report", the whole report ready to paste into a channel (step 22).

### Data sources

- The prices of the fixed-name items, their offer counts and their history come from a public price database of the Path of Exile 2 economy (see [the technical choices](docs/technical-choices.md)). The application downloads the prices of the selected league at startup and when the league changes, then refreshes them every hour. A copied item is priced instantly from these local data, without a network request. During the download of a league without cache, the prices arrive category by category, the currency first, then the other items of the currency exchange, then the uniques: a copied orb is priced after a few seconds, without waiting for the whole download (about 26 seconds, one request per second).
- The offers, the estimates and the item names in English and French come from the official trade site. The application searches when the player clicks the search or refresh block, and once by itself for the first search of an item to estimate that the hotkey copies ([The first search started by the hotkey](#the-first-search-started-by-the-hotkey)), never in the background, and respects the limits announced by the trade site.
- The trade id of each modifier line and the range of every tier of a modifier come from data of the game embedded in the application, generated again after each patch of the game (see [Game data](docs/game-data.md)): they work offline, without a request. A line this data doesn't know yet (a modifier added by a patch) is looked up among the templates of the stats of the trade site, downloaded with the item names, and a line is searched only by the ids these templates list, once downloaded.
- The application identifies itself to both, and keeps its requests to a minimum.

## Local files

| File | Location | Content |
|---|---|---|
| Settings | The user's configuration directory (e.g. `~/.config/exile-market/` on Linux, `%APPDATA%\exile-market\config\` on Windows) | `settings.toml`: league, language, always on top, close with the game, the hotkey, the pseudo totals shown or hidden, the sellers searched, the share the filters start at, the tiers of a rare checked at first, the bubbles closed (new leagues, the update and the league it was closed in). |
| Window | The same directory | `window.ron`: the size and position of the window. |
| Price cache | The user's cache directory | The last downloaded prices, with the modifiers of each unique and their ranges, used at startup and when the network is unavailable. |
| Item names cache | The user's cache directory | The item names and the templates of the stats of the trade site in English and French, refreshed once a day; the old names stay while the trade site can't be reached, with a new attempt every hour (every minute while no name is known, unless the trade site refused: then an hour later at the earliest, after the delay it gives, and never during the wait of a refused search; and when the trade site answers with an error or with names the application can't read, or stops answering after the first of the six requests, after 1, 2, 4… minutes, an hour at most, since the six requests of a download would fail the same way each time). In an answer, a name the application can't read is left out, the others kept, unless more than half of a list can't be read, which fails the answer. |
| Trade site wait | The user's cache directory | `trade-refusal.json`: the end of the wait the trade site asked for by refusing a request (HTTP 429 or 403), as a time of the clock of the system, read at the launch and again before each request, the longest wait kept, so that two Exile Market that run at once share it; a time in the past, or more than a day ahead (the longest wait a refusal can ask; a clock set back since, or a file written by hand), is ignored, and so is a file the application can't read; the wait ends with the application when the file can't be written. |
| Item names wait | The user's cache directory | `item-names-wait.json`: the end of the wait of a refused download of the item names (an hour at least, or the delay of the refusal when longer), kept and read as the wait above, before each download; the searches don't wait for it. |
| Trade site limits | The user's cache directory | `trade-limits.json`: what the application knows of the limits of the trade site, written when a search leaves and after each answer, and read at the launch: the windows it told, the times of the requests of the application, the end of a restriction and the time of the last search, so that closing the application and launching it again shortens neither the 10 seconds between two searches nor a window. The file tells its times on the clock of the system. A file in doubt (a clock set back since, a file written by hand) is read on the safe side: a time of the past that would come after the launch is read as the launch, a window lasts a day at most, and once the file shows that its times are read later than they were (one of them after the launch, or a file written by a clock more than a second behind the clock of the system), none of its requests is taken from the counts of the trade site any more, where it would hide the requests of another tool; only the end of a restriction more than a day ahead, which no answer can ask, is ignored, as the wait of a refusal is. A file the application can't read, or of another version, is ignored, and what the application knows ends with it when the file can't be written. |
| Lock | The user's cache directory | `exile-market.lock`: empty, locked while Exile Market runs, so that a second launch knows it (see [Error handling](#hotkey-window-and-clipboard)). |
| Log | `~/.local/state/exile-market/` on Linux, `%LOCALAPPDATA%\exile-market\data\` on Windows, `~/Library/Logs/exile-market/` on macOS | `exile-market.log`: what happened during the session (start, items copied by their class line, the modifier lines whose stat isn't known, clipboard errors, panics), to follow the application and find the cause of a bug; the log of the previous session is kept as `exile-market.previous.log`. The texts copied outside the game are never logged. Its last lines can go with a [bug report](#bug-report), seen by the player first. |

None of these files are in the Git repository.

## Error handling

### Prices and leagues

| Situation | Behavior |
|---|---|
| No network or price database unreachable at startup | The cached prices are used, with the warning band "The price database can't be reached. Last updated 3h ago."; without a cache, "Prices unavailable, retrying…". A new attempt every minute: a refresh stops at its first failed request, so an outage costs one request per minute. When the price database does answer, but with an error or with something the application can't read, the same refresh would fail the same way, maybe after twenty requests: the next attempt then comes after 1, 2, 4… minutes, an hour at most, starting over at the first success or when the league changes. In an answer, an item the application can't read is left out, and the others are priced, unless more than half of a list can't be read, which fails the answer (the complete prices of the cache are worth more than a few new ones); the list of the leagues is read whole or not at all, so that a league is never taken for ended by mistake. A request left without answer after the first ones of a refresh were answered counts as an answer too. |
| Price database answers something the application can't read | Told apart from "can't be reached", which sends the player to check their network (owner's choice 1 B on 2026-11-18, mock-up section "Error texts (22c)"): a JSON of another form, a redirection, a body too large, no current league, no rate of a currency, too many categories or current leagues, a page of more items than asked, or more than half of a list unreadable. The warning band says "The answer of the price database can't be read. Last updated 3h ago." with the cached prices, "Prices can't be read, retrying…" without, and the status bar "poe2scout 3h ago (unreadable)". No "report it": when the price database changes, every player sees it at once. The attempts follow the rule above, and an error status (429, 500…) or no answer reads "can't be reached". |
| Refresh failure | The previous prices are kept, with the same warning band and their age in the status bar ("poe2scout 3h ago (offline)", or "(unreadable)" as above); a new attempt every minute (less and less often when the price database answers with an error, as at startup), and the band goes away at the first success. |
| Selected league no longer exists (end of league) | The permanent league of the same mode is selected, without a message: it is where the game moves the characters. Both show as "Standard", softcore or hardcore told by their color. |
| A new challenge league has started while the player is on Standard | A bubble under the league block: "Rise of the Abyssal has started.", with a **Switch** pill that selects it and a close icon. Closed, it doesn't come back for that league (kept in the settings). |

### Hotkey, window and clipboard

| Situation | Behavior |
|---|---|
| Key of the hotkey taken by another application (Exiled Exchange 2 takes Ctrl+D too) | Before the first item, the window invites to copy with Ctrl + C, with under it, in the color of the warnings, "**Ctrl+D** is taken by another application." then, on a line of its own, "Choose another key in the settings.", above the note on the display mode (a later idea, step 20: under them, a button "Use **Ctrl+G**" offering the next free key of the list, tried before it is offered, mock-up section "Hotkey list (14c3b2)"; not in the settings, where the list is one click away); the line of the hotkey in the settings says it too, its two sentences on two lines (the keys joined and in bold; mock-up section "Hotkey key taken (14c3a)", option B chosen by the owner on 2026-11-03, rather than a warning band). Known only once the game becomes the active window, when the application tries to grab the key; the lines go away as soon as the key is grabbed (the other application quit, tried again each time the game becomes the active window) or the hotkey is turned off. |
| The window can't open | The application can't draw anything: a dialog of the system tells it (`MessageBox` on Windows, `kdialog` on KDE then `zenity`, or the other way elsewhere, both open under Wayland too, an alert on macOS), in the language of the settings, titled "Exile Market", with the error sign of the system; the same text goes to the terminal, and the whole error to the log (mock-up section "Window can't open (17a)"). One message per cause the player can act on: no X11 display on Linux, "Exile Market can't open its window: it needs X11, or XWayland on a Wayland desktop." then "Install XWayland (the package xwayland on most distributions), then launch Exile Market again."; no OpenGL 2.1, the least egui draws with, "… it needs OpenGL 2.1 or later, which the graphics driver doesn't provide." then "Update the graphics driver, then launch Exile Market again."; any other cause, "Exile Market can't open its window." then "Report it on GitHub with its log, so that it can be fixed:" and the address of the issues, then the path of the log. Last, "Details:" and the error itself, without the place in the source that a winit error writes. Without any dialog tool (Linux), the terminal and the log only. An error once the window is open is only written to the log. |
| Exile Market launched while it already runs | The second launch quits at once with a message, rather than bringing the first window forward, which would need the two to talk (owner, 2026-11-20). Before anything else, even the log, the application takes a lock on `exile-market.lock` in the cache directory, which the system releases when it quits, even after a crash; when another Exile Market holds it, the second launch leaves the log of the first untouched and shows the dialog of the system of a window that can't open, in the language of the settings, with the sign of information rather than the error sign, nothing having failed (mock-up section "Already open (22m)", option A chosen by the owner on 2026-11-21): "Exile Market is already open." then "Its window may be minimized, or behind the game: look for it in the taskbar." ("Exile Market est déjà ouvert.", "Sa fenêtre est peut-être réduite, ou derrière le jeu : cherchez-la dans la barre des tâches."); the same text goes to the terminal. When the lock can't be taken for another reason (no home directory, a folder that can't be written), the application starts as usual and writes why to the log: two Exile Market are worth more than none. |
| The windows of the desktop can't be followed (the X server lost, a desktop that doesn't tell them) | Close with the game never acts, for that session: the application stays open, and the reason goes to the log once. The window over the game no longer closes with the game either: another window made the active one, or a click outside it, closes it. |
| The active window of the desktop can't be followed (the X server lost, a desktop that doesn't tell it) | The hotkey is heard in every window (see [Item detection](#item-detection)), and the window over the game no longer closes when another window becomes the active one: a click outside it closes it, and so does the game closed. The reason goes to the log once. |
| Clipboard unreadable (e.g. a Wayland desktop that forbids it) | The warning band "The clipboard can't be read." The help is in the README (Troubleshooting). |
| Clipboard refuses a text the application copies (whisper, log) | The pill reads "Not copied, try again" in red, and a click tries again; the reason goes to the log. |
| Copied text that starts like an item but can't be read | "This item couldn't be read. Copy it again, or copy another item.", without crashing; the next copy works normally. |

### Trade site

| Situation | Behavior |
|---|---|
| Trade site unreachable | The title row of the offers block shows "The trade site can't be reached.", with the search block to try again; the price and the stats are shown normally. An offer the application can't read is left out of its page, the others shown (more than half of them, and the answer can't be read, below); when the trade site turns a search down with an error, the reason it gives is written to the log. |
| Trade site turns a search down, or answers something the application can't read | Told apart from "can't be reached", which asks to try again (owner's choice 2 B on 2026-11-10, mock-up section "Thin prices and refused searches (17e3c)"): the small line of the title row, in yellow, says "The trade site refused this search." for an error status from 400 to 499 (but 403 and 429, below), the likely one after a patch renames a stat id, and under the row, "Uncheck a filter and search again. If it happens again, report it."; "The answer of the trade site can't be read." for an answer of another form (a redirection, a body too large, a JSON the application can't read, more than half of the offers of a page unreadable), and under it "The game may have changed. Report it, so that Exile Market can be fixed."; "report it" opens the bug report, in the color of the text and underlined under the pointer, in the main window only: the window over the game has no bug report, its words stay plain there. The search block stays, to search again. A status from 500 is a trouble of the trade site, which may pass: "The trade site can't be reached.". The reason the trade site gives goes to the log only. |
| Trade site refuses a search (HTTP 429 or 403, e.g. the same IP address also used the trade site in a browser) | The waiting block waits for the delay given by the trade site (`Retry-After`; a minute when it gives none; the restriction its limits tell, when longer), for every search (items and currency exchange); the application never retries by itself, and doesn't download the item names meanwhile. Closing the application doesn't end the wait: launched again before its end, it sends nothing to the trade site until then, and the waiting block shows what is left from the first item copied (the end of the wait is kept in the cache directory, see [Local files](#local-files)). A 429 is a limit: "Trade site limit reached: next search in 4m.". A 403 isn't, its cause not known yet: "Refused by the trade site: next search in 1m." in yellow, and under the row "If it happens again, report it.", whose log would tell the cause (owner's choice 2 B on 2026-11-18, mock-up section "Error texts (22c)"); not "The trade site refused this search.", whose hint to uncheck a filter wouldn't help. |

### Settings file

| Situation | Behavior |
|---|---|
| Settings file unreadable | A value the application can't read (written by another version, or by hand) takes its default alone, the other settings are kept, and a value it doesn't know is ignored. A file that isn't TOML at all, or longer than the settings can be (64 KiB), is moved aside as `settings.invalid.toml`, next to it, and the default settings are used; the file is rewritten at the next change. |
