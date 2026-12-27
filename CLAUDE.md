# CLAUDE.md

## Communication

- Always write to the owner in French, with « tu », never « vous ».
- Ask a few numbered open questions in plain text, the main one first, never multiple-choice forms: the owner answers freely, often by voice (read through the misspelled names). Ask when an answer or an instruction can be read two ways. An unanswered question takes Claude Code's recommendation.
- Keep a critical eye on the owner's ideas, on the roadmap and on Claude Code's own plans: a clear opinion with its reason, the consequence a choice hides, an alternative; then follow the owner's decision.
- Give the recommendation first, as one numbered plan the owner can accept with « go ». Ask only where a choice is really open.
- An opinion asked (« qu'en penses-tu ? », « tu penses que… ? ») gets an answer, then wait: no edit, commit or push before they decide. « Qu'est-ce qu'on fait ? » gets a plan, not an action.
- Explain a technical term the owner may not know the first time it comes up, in plain words with a short example.
- Size an option from the code (lines, files) before calling it costly. Read the source of a third-party tool or service, or try it, before saying how it behaves.
- Coherence first: before bringing a rule, a skill or a file from another project, check that it fits this one; before proposing to remove something, check who uses it.
- A practice that costs time, tokens or the machine is proposed first, with its gain and its cost, and becomes a rule only once accepted.
- Ask before running a command the owner pastes alone: they may be about to type it themselves.
- Never bring the schedule up unless the owner does: a date of the plan isn't a deadline.
- While the owner has said to wait, the end of a background task isn't their signal: one line of status, no command. Before a pause, say what is still running.

## Naming conventions

- Rust source files and module directories in snake_case, every other file and directory in kebab-case, standard names as they are (`Cargo.toml`, `README.md`). All in English.

## Language

- Everything in the project is written in English: code, comments, documentation, commit messages. In French: the translated strings, the review notes of `outputs/`, the guides of `docs/tests/` if useful to the testers, and the patch notes of `docs/patch-notes/fr/`.
- No text of the interface is hard-coded: each message is in the translation file of every language, English being the reference (`docs/technical-choices.md`).

## Writing documents

- A document says what is true today and why, in as few words as it takes. The history (what was tried, who found it, what changed) stays in Git and in the pull requests: one place for each fact, never copied into a second document.
- A decision of the owner keeps its date and its reason, in one sentence; a measure keeps its date and its source.
- `specs.md` holds the rules of today alone (owner, 2026-12-27): no rejected lead, no French text; a case leaves it once a test holds it, a measure once a note of `docs/` does.
- An entry of `backlog.md` is 40 words at most: what a player or the code loses, the lead, what it waits for, its date.
- A document names a file when it helps; the code points to the documents, not the reverse, so that a renamed function leaves no false text.

## Specifications and roadmap

- Before writing code: the expected behavior in `specs.md`, the steps in `roadmap.md`, the technical choices with their reasons in `docs/technical-choices.md`. Keep the three consistent. Read `specs.md` by section (`grep -n '^#' specs.md` first).
- Start each session by reading `roadmap.md`. Asked to continue, resume at the first unchecked step.
- Start each step by judging its split, then propose it to the owner and write it in `roadmap.md` before any code:
  - a sub-step is one coherent change, reviewed in one pass, tested on its own, about 30 minutes of work and four commits at most, listed in its line: a closed list; a small step stays whole, but short steps come before fewer reviews;
  - say what the split leaves out, how many hand tests it adds, and which file it grows: past about 800 lines of code (tests aside), or for a struct that gathers unrelated state, propose the split of that file first (`docs/code-quality.md`, Modules);
  - two small sub-steps may share a pull request, with a stop between them for the owner's word;
  - stop at a commit, never in the middle of one.
- Work that the line doesn't name and that needs its own commit: finish the commit under way, tell the owner its cost, and let them choose now, a sub-step, or `backlog.md`. A small refactoring in the files already touched is simply done.
- Each step has its own pull request, which checks its box. Once merged, its line keeps its title and its pull request number, in the first commit of the next pull request, never in one of its own. At a release, the lines go to `docs/roadmap-archive.md`, one line per step, and the version keeps one line in `roadmap.md`.
- `roadmap.md` stays short: the version under way in detail, one line per later step (its detail in `docs/roadmap-details.md` until it starts), in the order they are done.
- An idea or an edge case out of the current step goes to `backlog.md`, read only when the next work is chosen (steps 20 and 22, or no step left): then propose the next items with their cost.
- An urgent fix (a crash, a security alert, data written to the wrong place) jumps the roadmap: a `fix/` branch, its test, a pull request at once, a patch release, one line in `roadmap.md`. An idea to try first is an `explore/` branch, never merged, bounded by its question and ended by its answer written down.
- Before coding for a system, check on the real service or program that the game runs there, and weigh the cost with the owner.
- The limits and terms of an external service, and the risks the owner accepts, are recorded with their date in a note of `docs/` (`docs/trade-site-usage.md`, `docs/poe2scout-usage.md`).
- When the code depends on a file an external service reads from `main` only (an issue form of GitHub), two pull requests: first the specifications, the mock-up and that file, then the code, tried against the real service.
- When the pull request of a step is merged, tell the owner that the step is done and to type `/clear` before the next one.
- The note of the session in Claude Code's memory holds the current state only and is replaced each time; the commands and the pitfalls have a note of their own. The scripts written again each session are kept in `outputs/`.

## Interface design

- Order: a throwaway probe of the riskiest unknown (never pushed); a sketch of the structure if it is in question (`excalidraw-structures`), the current state and two leads side by side; an editable grayscale wireframe in `docs/wireframes/` (`excalidraw-wireframes`), title bar included; then the HTML mock-up in `docs/mockups/` (`html-mockups`); then the code.
- The approved mock-up is the single source of truth of the interface: a design change goes there first, then into `specs.md`, then into the code.
- Wait for the owner's approval of what they have been shown before writing it into `specs.md` or opening the pull request: « let's go » doesn't approve what they haven't seen.
- The mock-up is split into small files. A new section goes at the top of the page; past ten sections, a table of contents. Each open decision has its own control (`mockup-decisions`), removed once decided.
- Each time the mock-up changes, give its served link at once (`mockup-screenshots`): `python3 docs/mockups/serve.py 8771` in the background (another port only when a worktree serves on it), the page checked, then `http://127.0.0.1:8771/docs/mockups/<name>.html#section-<n>` with the titles of the section and of the windows to look at. Never a `file://` path.
- Before rewriting a wireframe the owner has open in VS Code, ask them to save it and close its tab, and commit their version first.
- The interface never names a competitor.
- Check a visual change of the application with a few screenshots of the window concerned (`egui-screenshots`), deleted once looked at. A test that needs extra code runs on a copy of the mock-up page. Stop a helper process by its PID, never with `pkill -f`.

## Connectors

- `.claude/settings.json` turns off the claude.ai connectors (`disableClaudeAiConnectors`), hides the unused skills from the model (`skillOverrides`; the owner still runs them with `/<name>`) and empties the attribution of the commits and pull requests (`attribution`): what is on is sent with every message.
- The shared skills and agents (`dependency-reviewer`…) come from [sylent-dev/claude-skills](https://github.com/sylent-dev/claude-skills), linked into `~/.claude/`: never copied into `.claude/`, where a copy would hide them. A lesson that improves one goes back there. The facts of this project they read are in `docs/agents.md`. `code-reviewer` and `security-auditor` are local, in `.claude/agents/`.

## Working folders

- `inputs/` holds what the owner gives, `outputs/` what Claude Code produces for them (`<YYYY-MM-DD>-<subject>.<ext>`). Both are ignored by Git and temporary: what must last is committed elsewhere. Read `inputs/` when the owner points to it; never commit, move or delete its files unless asked. Claude Code's own checks stay in its scratchpad.
- At the end of a numbered step, propose to tidy both (`tidy-io-folders`), and do it on the owner's word.
- The guides of the hand tests (`hand-test-guides`) go in `docs/tests/linux/` or `docs/tests/windows/`, named by feature, listed in `docs/tests/README.md`, in the pull request of their step. They stay blank, run again before a release and after a change of the game: the results come back in the conversation. None for macOS, on standby (owner, 2026-12-13).
- The hand tests on Windows never hold a release back: they may run once it is online (owner, 2026-12-27).
- The part in the game is the owner's: never a key or a pointer sent to the game by a script, a risk for the account.

## Git workflow

- Never commit or push to `main`: one branch per task from `main`, named `<type>/<short-description>` in kebab-case, one pull request, merged by the owner with **Squash and merge** only.
- Give the full link of a pull request each time it is opened or updated.
- One pull request open at a time, Dependabot's aside. Urgent work meanwhile: push its branch, open its pull request after the merge. In a conflict, merge `origin/main` into the branch, never a rebase and a force push, and run the checks again.
- Before pushing to the branch of a pull request, check that it is still open (`gh pr view <branch> --json state`).
- Work in the main project folder, which the owner has open, and switch it back to `main` after the merge. Use a worktree outside it only when they may be testing another branch there: ask, give its path, remove it once pushed.

## Commit messages

[Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/), for the titles of the pull requests too: `<type>(<optional scope>): <description>`, imperative, lowercase, no final period, 72 characters at most, then a body that says what and why. A breaking change takes `!` and a `BREAKING CHANGE:` footer.

| Type | Use for |
|---|---|
| `feat` | A new feature for the user. |
| `fix` | A bug fix. |
| `docs` | Documentation only, `CLAUDE.md` and doc comments included. |
| `style` | Formatting with no code change. |
| `refactor` | Neither a fix nor a feature. |
| `perf` | A performance improvement. |
| `test` | Tests only. |
| `build` | Build system or dependencies. |
| `ci` | CI configuration (`.github/`). |
| `chore` | Other maintenance (tooling, `.gitignore`, agents). |
| `revert` | Reverting a previous commit. |

- No trace of Claude in the history (owner, 2026-11-14): no `Co-Authored-By` trailer, no « Generated with Claude Code » line, no session link, even when the harness suggests them.

## Code review

- Before opening a pull request that changes code or its build (`src/`, tests, `Cargo.toml`, `build.rs`, `rust-toolchain.toml`, `.github/workflows/`), run the `code-reviewer` subagent once, on the whole branch. Not for a change of version alone.
- It writes in French to `outputs/<YYYY-MM-DD>-<branch>-code-review.md`. Summarize its findings to the owner as one numbered plan, apply only what they approve, then open the pull request. A low finding gets the same care as the others (owner, 2026-12-27).
- On critical code (the guardrails of the trade site, the matching of the game data, what installs code on a player's machine), review again after the fixes, with a test per fix, until no high or medium finding is left. When a second fix lands on the same case, look for the rule that makes the case impossible.
- A rule that reads the data (a heuristic, a threshold) is measured before it is decided: the wrong cases sorted by cause, the candidates behind a switch, the wrong answers gone against the right ones lost, what the prototype leaves out; the owner chooses, and the rule is written again with its tests.
- No mutation (the code made wrong to see whether a test catches it) without the owner's go, whatever its name: a probe that changes a rule, a fix taken out. Ask in a question of its own, never in a line of a plan, with how many and about how long; a subagent never runs one (owner, 2026-12-27).
- The test of a fix is written before the fix: seen failing, then passing.
- When the owner puts a review off, nothing replaces it: finish the step, say what is left, stop.
- Dependabot's pull requests: when the owner asks, run `dependency-reviewer` (`outputs/<YYYY-MM-DD>-dependency-review.md`) and give its summary table. Never merge, close or comment one unless asked.

## Lessons

- When the owner corrects how Claude Code works, or a practice proves useful, add it to `docs/lessons.md` at once, in 40 words at most, in the pull request under way. The retrospectives, held often rather than one big one at the end (step 23 next), sort the lessons into the template, this file, the skills or the agents, then remove them.

## Development

- Before committing, all of these pass, their exit codes written out (`…; echo CLIPPY=$?`), never piped into `| tail`:
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `cargo test --workspace --all-features`
- Before pushing code of Windows or macOS alone, run `scripts/clippy-windows.sh` and `scripts/clippy-macos.sh`. The CI runs the same checks, skipped for Markdown and `docs/`. Read the log of a failing job before removing it.
- Read `docs/code-quality.md` at the start of each step that changes code. Before each commit, reread the functions touched as a whole and refactor them (dead code, names, one rule in one place), most of all after the fixes of a review, and say what was refactored.
- Every acceptance scenario of `specs.md` a step touches becomes a test in the same pull request: its logic as unit tests, what only the window shows as a step of a hand-test guide. A bug that a test could have caught gets that test with its fix.
- Past a few hundred lines, the tests of a module move to `<module>/tests.rs` (the paths of `include_str!` are then one `../` deeper).
- `unsafe` is forbidden and Clippy pedantic is on (`[lints]` in `Cargo.toml`). `rust-version` is the minimum Rust version, built by the CI: raise it when a dependency or a feature needs it.
- A feature that depends on the desktop (a window over the game, the focus, the pointer) is checked in each setup the players have (one screen, two, each display mode); a small probe settles a cause before any fix.
- A probe on the owner's desktop, when the editor is a Flatpak: built in the scratchpad, copied to `~/.cache/<probe>/`, run with `flatpak-spawn --host <path>`, that command alone allowed in `.claude/settings.local.json` (never committed). If it takes the focus or sends keys or clicks, say how long it takes and to let go of the keyboard and the mouse, wait for the owner's go, then show a 3-2-1 countdown and an end notice (`notify-send`).

## Releases

- Follow `docs/releases.md`. A version tag that matches `Cargo.toml` publishes the release, an archive per system (`.github/workflows/release.yml`).
- Before every release, run the `security-auditor` subagent on `main` (`outputs/<YYYY-MM-DD>-security-audit.md`, in French), summarize it to the owner and fix what they approve before the tag. A critical or high finding blocks it. For a patch release, the owner may limit the audit to the changes since the last one.
