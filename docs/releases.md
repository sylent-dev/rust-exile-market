# Releases

## Publish a version

1. Run the `security-auditor` subagent on `main` and fix the findings the owner approves (a critical or high one blocks the release), and run the guides of `docs/tests/linux/` again ([the list](tests/README.md)); those of Windows may run once the version is online.
2. Update `version` in `Cargo.toml` (then run `cargo build` to update `Cargo.lock`), write the notes of the version in `docs/release-notes/v<version>.md` (for the players: the download, the display mode the game needs, what changed, the known limits) and its [patch notes](#the-patch-notes) in English and French, and merge them into `main`.
3. Run the Release workflow by hand on `main` (Actions, Release, Run workflow) and wait for its builds on every system: a tag can't be moved, so a build that fails at the tag costs a version number.
4. Tag the merged commit with the same version and push the tag:

   ```sh
   git switch main && git pull
   git tag v0.1.0
   git push origin v0.1.0
   ```
5. Once it is published, ask the owner what weighed on them and what worked well since the last version, and answer the same question honestly (owner, 2026-12-27): five minutes, and a line in [the lessons](lessons.md) for what comes out of it.

The [Release workflow](../.github/workflows/release.yml) builds the archives for Windows, macOS and Linux and publishes them as a GitHub release, with their checksums (`SHA256SUMS.txt`) and the notes of `docs/release-notes/<tag>.md`. The release is a normal one, never a pre-release: `releases/latest`, which the download page and the README link to, skips the pre-releases. It fails if the tag does not match the version of `Cargo.toml`, if the notes or the patch notes of the version are missing, if its commit isn't on `main` (a commit that went through a pull request and its checks; a guard against a tag put by mistake, since the workflow that runs is the one of the tagged commit), or if a security advisory on a dependency isn't sorted yet (`cargo deny check advisories`: update the dependency, or list the advisory in `deny.toml` with its reason). A ruleset of the repository keeps the tags `v*` from being moved or deleted: a wrong tag is replaced by the next version, never pushed again.

The version of Rust is pinned in `rust-toolchain.toml`: the release is built by the compiler the checks of `main` ran with. Dependabot proposes the new versions; each action of the workflows is pinned to a commit the same way (`.github/scripts/pinned-actions.sh`, run by the CI).

Between two releases, the [Advisories workflow](../.github/workflows/advisories.yml) checks the advisories every day and fails, with an email to the owner, on a new one: a flaw that reaches the players calls for an urgent fix and a patch release.

## The patch notes

The page of the patch notes of the site (`sylent-dev/exile-market.sylent.tools`) reads them from `main` when it is built: `docs/patch-notes/en/v<version>.md` and `docs/patch-notes/fr/v<version>.md`, one file per version and per language. This path is read by the site: moving or renaming it breaks its page. The site shows the versions that have a tag, and is built again every day by its Deploy workflow (planned at 04:17 UTC, started by GitHub hours later), so a new version shows on its page the day after the tag at the latest, with nothing to do. To show it at once, run that workflow by hand (Actions, Deploy, Run workflow, or `gh workflow run Deploy -R sylent-dev/exile-market.sylent.tools`).

Each note is short and written for a player, the same points in both languages:

```markdown
---
version: 0.2.0
date: 2026-11-20
---

- **New**: one sentence, without technical words.
- **Fixed**: what the player saw, and what they see now.
```

- `date`: the day of the tag, `YYYY-MM-DD`; `version`: without the `v`.
- One line per change a player notices, from one to six, each starting with **New**, **Changed** or **Fixed** (French **Nouveau**, **Modifié**, **Corrigé**), the news first; the notes of `docs/release-notes/` keep the detail.
- The French note addresses the player with « vous », as the interface does, and names the items, the currencies and the windows with the words of the interface and of the game in French.
- Never the name of a competitor (`CLAUDE.md`, Interface design).

The Release workflow stops, building nothing, when the notes of the version of `Cargo.toml` (`docs/release-notes/` and both patch notes) are missing, or when a patch note doesn't say this version in its header (a copy of the previous one), run by hand as well as at the tag: the run by hand of step 3 tells it before the tag.

## What an archive holds

Each archive keeps its name from one version to the next (`exile-market-windows-x64.zip`, `exile-market-linux-x64.tar.gz`, `exile-market-macos-x64.tar.gz`, `exile-market-macos-arm64.tar.gz`), and so does the folder inside it: the buttons of the download page link to `releases/latest/download/<archive>`, which a rename breaks.

- the executable (`exile-market` or `exile-market.exe`) and `README.md`;
- `LICENSE`, the GNU General Public License;
- `THIRD-PARTY-LICENSES`, the licenses of the libraries built into the executable, generated by `cargo-about` (`about.toml`, `about.hbs`);
- under `assets/`, at the paths of the repository: `NOTICE.md`, `game-data/NOTICE.md`, the licenses of the fonts (`fonts/ofl-*.txt`) and of the icons (`icons/isc-lucide.txt`). A new embedded file under another license adds its text to the `Package` step of the workflow.

## The licenses of the dependencies

The workflow runs `cargo deny check licenses` first (`deny.toml`), and `cargo about` refuses the same licenses (`accepted` in `about.toml`, kept the same): a dependency under a license not listed stops the build, on the pull request that changes `Cargo.lock` too. Before adding a license to both lists, read it and check that it is compatible with `GPL-3.0-or-later`.
