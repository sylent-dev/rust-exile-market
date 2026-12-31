# Test guides

The step-by-step guides of the tests by hand, in the game, kept to be run again: before a release, after Path of Exile 2 1.0, after a change of the code they test. Each one is a blank template: its results are given in the conversation or in the pull request, never written here.

- `linux/`: the tests of the owner, on Linux (Bazzite KDE).
- `windows/`: the tests of the Windows tester, who downloads the archive of the release workflow of the pull request. Not at hand step after step: they run every Windows guide at once before the first release (step 17 of `roadmap.md`).

They may be written in French, the language of the testers (an exception to the English of the project, see `CLAUDE.md`).

## Linux

- [Window over the game](linux/overlay-window.md) (14b1; a single screen since the fix after 17a; the beat of the search block, 22n)
- [Keyboard in the window over the game](linux/overlay-keyboard.md) (14b2)
- [Window over the game closed when the game is left](linux/overlay-game-left.md) (22ab2)
- [Window over the game closed when the cursor moves away](linux/overlay-moving-away.md) (20c4)
- [Veil over the game while the window is pinned](linux/overlay-veil.md) (20c5b, 20c5c)
- [Filters of the last items remembered](linux/remembered-filters.md) (#155)
- [Prices in other currencies](linux/prices-other-currencies.md) (#156)
- [Ctrl+D in the game only](linux/hotkey-game-only.md) (14c1)
- [Hotkey turned on or off, its key taken](linux/hotkey-setting.md) (14c3a)
- [Keys of the hotkey from the settings file](linux/hotkey-keys.md) (14c3b1)
- [Key of the hotkey chosen from a list](linux/hotkey-list.md) (14c3b2)
- [Update notice](linux/update-notice.md) (15, once a first release is out)
- [Bug report](linux/bug-report.md) (16b)
- [Executable: its name, its icon, a window that can't open, a second launch](linux/executable.md) (17a, 22m)
- [Close with the game](linux/close-with-game.md) (20a2b)
- [Tier of a waystone between a minimum and a maximum](linux/waystone-tier.md) (22g)
- [Limits of the trade site kept from one launch to the next](linux/limits-kept.md) (22p4)
- [First search started by the hotkey](linux/hotkey-search.md) (22aa2; the lines of a rare checked by their tier, 20d2)
- [The band of the tooltip of an offer, and Check on trade on its seller](linux/offer-band.md) (22s3b)
- [The tabs Item History and Market](linux/history-and-market.md) (26d)
- [Another desktop than KDE: the keyboard and the pointer, only checked on KWin](linux/other-desktops.md) (17e3b2; for a tester on another desktop, not run before the first release)

## Windows

- [Window over the game](windows/overlay-window.md) (14b3a; a touchscreen and the cursor while it is open, 22r)
- [Keyboard in the window over the game](windows/overlay-keyboard.md) (14b3b)
- [Window over the game closed when the game is left](windows/overlay-game-left.md) (22ab3)
- [Window over the game closed when the cursor moves away](windows/overlay-moving-away.md) (20c4)
- [Veil over the game while the window is pinned](windows/overlay-veil.md) (20c5d)
- [Window over the game on a second screen](windows/second-screen.md) (left to step 22)
- [Ctrl+D in the game only](windows/hotkey-game-only.md) (14c2)
- [Hotkey turned on or off, its key taken](windows/hotkey-setting.md) (14c3a)
- [Keys of the hotkey from the settings file](windows/hotkey-keys.md) (14c3b1)
- [Key of the hotkey chosen from a list](windows/hotkey-list.md) (14c3b2)
- [Bug report](windows/bug-report.md) (16b)
- [Executable: its name, its icon, a second launch](windows/executable.md) (17a, 22m)
- [A copy refused by the system](windows/copy-failure.md)
- [Three cases never tried on Windows](windows/unchecked-assumptions.md) (17e3b2)
- [Close with the game](windows/close-with-game.md) (20a2b)
