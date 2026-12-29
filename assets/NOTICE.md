# Assets notice

The files listed here are embedded in the executable, or are the sources of those that are; a release archive holds only this notice and the texts of the licenses.

The images in `currencies/` and `exchange/` are Path of Exile 2 icons, © Grinding Gear Games, and so are the names of the items in `exchange/currencies.ndjson` and the images in `categories/`, bands of its illustrations and screenshots. They are **not** covered by the license of this project (GPL-3.0-or-later), and are used here only to show prices in a free, non-commercial tool.

| File | Item | Source |
|---|---|---|
| `currencies/exalted-orb.png` | Exalted Orb | `web.poecdn.com`, through the poe2scout API |
| `currencies/divine-orb.png` | Divine Orb | `web.poecdn.com`, through the poe2scout API |
| `currencies/chaos-orb.png` | Chaos Orb | `web.poecdn.com`, through the poe2scout API |

The images in `exchange/` are the icons of the items of the currency exchange, the currencies an offer may be priced in, taken from the trade site (`/api/trade2/data/static`) and the CDN `web.poecdn.com` by `tools/exchange-icons`, shrunk to 36 px; each is named by the id of its item on the trade site (`vaal.png`).

The images in `categories/` stand behind the titles of the categories of the Market tab, for now in its mock-up alone.

| File | Cut out of |
|---|---|
| `categories/popular.jpg` | ["Fate of the Vaal Concept and Environment Art", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/5193306/43ef919befaffb1bd25489288a47a4f9b9e5440c.jpg) |
| `categories/currency.jpg` | ["Fate of the Vaal Concept and Environment Art", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/5193306/b17f6d0abf9d5ff373a58d47f004fdc2be6a9cb6.jpg) |
| `categories/essences.jpg` | [the Steam page of Path of Exile 2](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2694490/69140f666c152c1af0cefb077fbc0b770f87e569/ss_69140f666c152c1af0cefb077fbc0b770f87e569.1920x1080.jpg) |
| `categories/delirium.jpg` | [the page of the Delirium league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/delirium/Panel3/Screenshot2.jpg) |
| `categories/breach.jpg` | [the page of the Breach league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/breach/poster.jpg) |
| `categories/abyss.jpg` | [the page of the Delirium league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/delirium/Panel9/Screenshot1.jpg) |
| `categories/atziris-temple.jpg` | ["Fate of the Vaal Concept and Environment Art", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/5193306/5089f018ea43630cd24e2b40ecb47a5e1da03ba2.jpg) |
| `categories/fragments.jpg` | ["Fate of the Vaal as Core Path of Exile 2 Mechanic", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/44770983/c28f86814d81190a4fa8d6eca10cb9ed66a72b2f.jpg) |
| `categories/runes.jpg` | [the page of the Delirium league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/delirium/Panel9/Screenshot3.jpg) |
| `categories/ritual.jpg` | [the page of the Incursion league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/incursion/Panel5/Screenshot1.jpg) |
| `categories/soul-cores.jpg` | ["Path of Exile 2 Monster Art", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/44770983/70f1cf33eeec269fc55f71679b7b7da6b806eabb.jpg) |
| `categories/idols.jpg` | ["Path of Exile 2 Environment Art", Steam news of Path of Exile 2](https://clan.akamai.steamstatic.com/images/44770983/6032feb3c1678bcbbaf7547a40003f8d1ac7d77b.jpg) |
| `categories/uncut-gems.jpg` | [the Steam page of Path of Exile 2](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2694490/2028c61a964a5e1f8a7ff3e6d8a6bee64153af1f/ss_2028c61a964a5e1f8a7ff3e6d8a6bee64153af1f.1920x1080.jpg) |
| `categories/expedition.jpg` | [the page of the Expedition league, `pathofexile.com`](https://web.poecdn.com/protected/image/promo/expedition/screenshots/Panel5/Screenshot3.jpg) |
| `categories/lineage-gems.jpg` | [the Steam page of Path of Exile 2](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2694490/ss_2f4e929d04f39cda41c4bed0494d913001f97976.1920x1080.jpg) |
| `categories/conquerors.jpg` | [the Steam page of Path of Exile 2](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/2694490/cfee74ea0e4abcd5617b65b789b53541df3b5a31/ss_cfee74ea0e4abcd5617b65b789b53541df3b5a31.1920x1080.jpg) |

Only the icons of the prices belong in `currencies/` and `exchange/`, so that the application can show them offline. The application shows no icon of the copied items.

The fonts in `fonts/` are under the SIL Open Font License 1.1, not under the license of this project. They are static instances (one weight per file), made with fontTools from the variable fonts of Google Fonts; neither font declares a Reserved Font Name.

| File | Font | License |
|---|---|---|
| `fonts/manrope-regular.ttf`, `fonts/manrope-semibold.ttf`, `fonts/manrope-extrabold.ttf` | [Manrope](https://github.com/googlefonts/manrope), © 2018 The Manrope Project Authors | `fonts/ofl-manrope.txt` |
| `fonts/jetbrains-mono-semibold.ttf` | [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), © 2020 The JetBrains Mono Project Authors | `fonts/ofl-jetbrains-mono.txt` |

The icons in `icons/` come from [Lucide](https://lucide.dev), © Lucide Icons and Contributors, under the ISC license (`icons/isc-lucide.txt`); their stroke color is changed to white, so that the application can tint them.

| File | Lucide icon |
|---|---|
| `icons/bug.svg` | `bug` |
| `icons/settings.svg` | `settings` |

`icons/bolt.svg`, the bolt of an offer of instant buyout, is drawn for Exile Market and covered by the license of this project; white too, to tint.

The files in `logo/` are © Sylent, all rights reserved, and are not covered by the license of this project: `emblem.svg` (the emblem without the text, white so that the application can tint it), and the application icon, `icon.svg` (the emblem in the red of the download page) and the `icon.png` and `icon.ico` rendered from it by `scripts/app-icon.py`. They may be conveyed with an unmodified copy of Exile Market.

As additional terms under section 7 (points c and e) of the GNU General Public License, the name "Exile Market" is not licensed for use by modified versions: a modified version distributed to others must carry another name, and must not use the files in `logo/`. A fork or a branch made only to contribute to this project is not concerned.

The files in `game-data/` are generated from the data of Exiled Exchange 2 (MIT license), which comes from the files of the game and belongs to Grinding Gear Games: see `game-data/NOTICE.md`.

## Additional permission

The executable combines the program with the images, names, data, fonts and icons listed above, which stay under their own terms. As an additional permission under its section 7, the author of Exile Market allows you to convey the program, modified or not, combined with them, each staying under its own terms. The name and the logo stay under the rule above.

This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
