# Exile Market

A price checker for Path of Exile 2, free and open source, for Windows and Linux. Copy an item in the game and see its price in a small window over the game.

Its site, with screenshots and answers to the common questions: [exile-market.sylent.tools](https://exile-market.sylent.tools/).

- **Currencies and uniques**: their price at once, in three currencies, from [poe2scout](https://poe2scout.com).
- **Rare, magic and normal items, and jewels**: their stats and tiers, each stat a filter to tick, then the offers of similar items on the official trade site, and a price estimated from them.
- The game in English or French, and the interface in both.

Exile Market is an alpha: it does everything it promises, but bugs are still possible: report them through the bug icon of the title bar.

Ask for help, share an idea or find a group on the [Discord server](https://discord.gg/nYRxbNankS).

## Download

Take the archive of your system from the [latest release](https://github.com/sylent-dev/rust-exile-market/releases/latest):

| System | Archive |
|---|---|
| Windows | [`exile-market-windows-x64.zip`](https://github.com/sylent-dev/rust-exile-market/releases/latest/download/exile-market-windows-x64.zip) |
| Linux | [`exile-market-linux-x64.tar.gz`](https://github.com/sylent-dev/rust-exile-market/releases/latest/download/exile-market-linux-x64.tar.gz) |

Unpack it and start `exile-market.exe` (Windows) or `exile-market` (Linux). There is nothing to install. The application tells you when a new version is out, and you download it the same way.

The executable isn't signed for now, so Windows may show an alert at the first launch. If it offers "More info", choose it, then "Run anyway". If it only offers OK, Smart App Control may be blocking it: while it is on, Windows runs no unsigned application. Turning it off (Windows Security, App & browser control, Smart App Control settings) lets Exile Market start; on older versions of Windows, it then can't be turned back on without reinstalling Windows.

The checksums of the archives are in `SHA256SUMS.txt`, on the page of the release.

The macOS archives (`exile-market-macos-arm64.tar.gz` for an Apple chip, `exile-market-macos-x64.tar.gz` for an Intel one) do less: there, Exile Market shows the item copied in the game (Ctrl+C), without the price-check hotkey nor the window over the game, and macOS refuses the unsigned executable at first (System Settings, Privacy & Security, Open Anyway). They are less tested: Path of Exile 2 has a macOS client since its version 1.0, which Exile Market hasn't been tried with yet.

## Set the display mode of the game

Put the game in **windowed fullscreen** or in a **window**. Exclusive fullscreen isn't supported: Ctrl+D copies nothing, and the D reaches the game.

## Copy an item

Exile Market reads the clipboard while it runs, and keeps only what looks like a Path of Exile 2 item. It doesn't need the focus.

- **Ctrl+D**, with the pointer over an item in the game (Windows and Linux): the item is copied and its price shows in a small window beside the panel of the game. It closes once the cursor moves away; a click in it keeps it open, the game slightly darkened behind it, until a click outside it or Esc (uncheck **Close when the cursor moves away** in the settings to keep it until a click outside it, as before). If another application already uses Ctrl+D, the window says so: choose another key in the settings.
- **Ctrl+C**, the copy of the game: the price shows in the main window of Exile Market.

A search on the trade site runs when you click it, and by itself the first time Ctrl+D shows a rare, magic or normal item, a jewel or a skill gem, within the limits of the trade site: uncheck **Search the offers on the hotkey** in the settings to search on a click only.

## Troubleshooting

### Wayland

Exile Market is an X11 application: on a Wayland desktop it runs through XWayland, like the game under Proton, so that it can read what the game copies without having the focus. Most desktops start XWayland on their own, and it was tried on KDE Plasma (Bazzite). The price-check hotkey and the window over the game were tried on that desktop only: on another one (GNOME…), they may not behave the same, and a report through the bug icon of the title bar helps. If the window can't open, a message says what is missing: install XWayland (the package `xwayland` on most distributions), then start the application again.

### "The clipboard can't be read."

The band goes away by itself as soon as the clipboard can be read again.

- On Linux, the clipboard is read through X11: check that XWayland is running (`echo $DISPLAY` prints something in a terminal of your session), then start the application again.
- On Windows, another application may be holding the clipboard, such as a clipboard manager or a remote desktop: close it.

If it stays, report it with the bug icon of the title bar.

### The price check moves the character (Windows)

With the movement on the keyboard (W A S D), the D of Ctrl+D also moves the character to the right, and the stash closes. Choose other keys in the settings (General, **Price check in the game**): Ctrl+G, Alt+G, F3 or F4. A fix is on its way ([issue #401](https://github.com/sylent-dev/rust-exile-market/issues/401)).

## What it connects to

- **[poe2scout](https://poe2scout.com)**: the prices of the selected league, at launch, when you change the league, and every hour.
- **The official trade site** (pathofexile.com): the names of the items and of the stats, once a day; the offers, when you click a search, and the first ones of an item to estimate shown by Ctrl+D (a setting turns it off). Never with an account or a cookie.
- **GitHub**: at launch, to see whether a new version is out. The bug report opens in your browser, once you have seen what it holds; nothing is sent without you.

It doesn't modify the game nor read its memory. Ctrl+D sends the game the Ctrl+C of one copy, once per press.

**The risk for your account**: Exile Market looks up offers on the official trade site through an interface Grinding Gear Games doesn't document, which goes against section 7i of their terms of use, as their [developer documentation](https://www.pathofexile.com/developer/docs) says, and these terms allow them to close an account without notice. Using it is at your own risk.

## Files on your computer

| | Linux | Windows | macOS |
|---|---|---|---|
| Settings | `~/.config/exile-market/` | `%APPDATA%\exile-market\config\` | `~/Library/Application Support/exile-market/` |
| Item history | `~/.local/state/exile-market/` | `%LOCALAPPDATA%\exile-market\data\` | `~/Library/Application Support/exile-market/` |
| Log | `~/.local/state/exile-market/` | `%LOCALAPPDATA%\exile-market\data\` | `~/Library/Logs/exile-market/` |

The item history is `item-history.json`: the last 50 items copied, with their price and your filters, until you click Clear history. It stays on your computer. If the application fails at a launch or can't read the file, it is set aside as `item-history.invalid.json`, which you can delete.

The log is `exile-market.log`, and `exile-market.previous.log` for the previous session. The texts copied outside the game are never written to it.

## Support the project

Exile Market is free and stays free. If it saves you time, you can support its development with a donation on [Ko-fi](https://ko-fi.com/sylentdev). A donation is voluntary and unlocks nothing: every feature is for everyone.

## License

Copyright (C) 2026 Sylent.

Exile Market is free software, under the GNU General Public License, version 3 or (at your option) any later version, with the additional terms of its section 7 given in [assets/NOTICE.md](assets/NOTICE.md): see [LICENSE](LICENSE). It comes with no warranty. Its source code is in [this repository](https://github.com/sylent-dev/rust-exile-market).

Some of what the executable holds isn't under this license, and stays under its own terms ([assets/NOTICE.md](assets/NOTICE.md), [assets/game-data/NOTICE.md](assets/game-data/NOTICE.md)):

- the icons, the names of the items and the game data belong to Grinding Gear Games, and are used in a free, non-commercial tool;
- the fonts Manrope and JetBrains Mono are under the SIL Open Font License 1.1;
- the Lucide icons are under the ISC license;
- the libraries are under their licenses, gathered in `THIRD-PARTY-LICENSES` in each release archive;
- the logo isn't under the GPL, and a modified version distributed to others must carry another name and another logo; a fork made only to contribute to this project isn't concerned.

## Disclaimer

This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

## Build from source

With Rust 1.95 or later (`rust-version` in `Cargo.toml`):

```sh
cargo build --release
```

The executable is `target/release/exile-market`. See [specs.md](specs.md) for the expected behavior, [roadmap.md](roadmap.md) for the steps, and [docs/releases.md](docs/releases.md) to publish a version.
