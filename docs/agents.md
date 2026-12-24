# Facts for the agents

The facts of this project that the shared review agents read: their method and the rules of each ecosystem live in [claude-skills](https://github.com/sylent-dev/claude-skills), installed in `~/.claude/agents/` and `~/.claude/agent-references/`. One `##` section per topic: an agent runs `grep -n '^## ' docs/agents.md`, then reads only its sections, and applies its generic rule when one is missing. When a fact here contradicts a rule of an ecosystem file, this file wins.

A fact already written elsewhere is referred to, not copied. Sections read so far: `dependency-reviewer` reads Project, Stack, Reviewed files, Read when and Dependencies.

## Project

Exile Market prices the items of Path of Exile 2: the player copies an item in the game, the application reads the copied text, asks poe2scout for its price, and searches the trade site of Grinding Gear Games on a click. Released as archives for Linux, Windows and macOS, to players who run it next to the game, often over it. What is at stake: a broken guardrail of the trade site closes the players' accounts (`docs/trade-site-usage.md`); what installs code on a player's machine.

## Stack

- Type: desktop application, released as an executable per system (`CLAUDE.md`, Releases).
- Languages: Rust (egui and eframe), Fluent for the texts (`locales/`).
- Dependency ecosystems: `cargo`, `rust-toolchain`, `github-actions` (`.github/dependabot.yml`).

## Reviewed files

`src/` (with its tests), `build.rs`, `tools/`, `Cargo.toml` (root and `tools/*/Cargo.toml`), `rust-toolchain.toml`, `deny.toml`, `about.toml`, `.github/` (`CLAUDE.md`, Code review).

## Read when

- A version upgrade set aside, or one to note for later: `backlog.md`, Code.
- The trade site or poe2scout (a crate of the network): `docs/trade-site-usage.md`, `docs/poe2scout-usage.md`.
- A hand test to name: `docs/tests/README.md`, by system (`linux/`, `windows/`).
- The libraries and why each one is there: `docs/technical-choices.md`.

## Dependencies

- Manifests: `Cargo.toml` at the root; `[target.'cfg(...)'.dependencies]` are X11 on Linux, Win32 on Windows, and `global-hotkey` on both; the members of `tools/` (the generator of the game data, the icons of the currency exchange) run on the owner's machine only and never ship. `rust-toolchain.toml` pins the Rust that builds the releases (Dependabot proposes the next one); `rust-version` is the minimum (`CLAUDE.md`, Development).
- CI (`.github/workflows/ci.yml`): format, Clippy and tests on Linux, Clippy on Windows and for macOS from Linux, the minimum Rust version; skipped when only Markdown files and `docs/` change. The tests never run on Windows or macOS.
- Release workflow (`.github/workflows/release.yml`): on a pull request that changes `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `about.toml` or the workflow itself, it checks the advisories and the licenses (`cargo deny --locked check advisories licenses`, `cargo about`) and builds the four archives: read its result too, above all for a crate of one system.
- Advisories workflow (`.github/workflows/advisories.yml`): `cargo deny --locked check advisories` every day, not on the pull requests.
- Licenses: `deny.toml` (each license compatible with GPL-3.0-or-later), with `about.toml` kept the same.
- Actions: each one pinned to a commit with its version in a comment; `.github/scripts/pinned-actions.sh`, run by the CI, fails on a tag or a branch.
- Move together: `egui`, `eframe` and `egui_extras` share one version, and `winit` follows the one of `eframe`; `image` follows the one of `egui_extras`; `fluent-syntax` follows the one of `fluent-bundle`; `x11rb` follows the one of `arboard`, `global-hotkey` and `winit`. The comments of `Cargo.toml` are the source.
- Sensitive, and their hand test (`docs/tests/`): the clipboard (`arboard`), the hotkey and the keys sent to the game (`global-hotkey`, `x11rb`, `enigo`, `winsafe`), the window (`eframe`, `winit`), the network (`ureq`, `rustls`): a real search, a copy pasted in another application.
- The veil over the game leans on what these versions do, read in their source and written with the file read in [Technical choices](technical-choices.md) (Veil over the game, Linux and Windows): `winit` makes a window the clicks go through a layered one, never sets its layered attributes, and shows a window that isn't active without activating it; `eframe` draws an immediate viewport before it applies the commands of its builder; `global-hotkey` registers a key with its own modifiers, on the thread of its manager on Windows, and carries out one order every 50 ms under X11; `winsafe` gives the layered attributes, the order of the windows and the hook of the mouse without `unsafe`. An update of one of them: read these again in the new source, and name the hand test (`docs/tests/windows/overlay-veil.md`, `docs/tests/linux/overlay-veil.md`).
- Must stay off: the `cookies` feature of `ureq`, so that no session cookie of the trade site is ever sent back (`Cargo.toml`, `docs/trade-site-usage.md`; `.github/scripts/no-session-cookie.sh` checks it in the CI).
