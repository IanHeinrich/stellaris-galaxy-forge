# Maintaining

The runs, workflows and procedures a maintainer needs now and then. The
rules every change follows are in [engineering-rules.md](engineering-rules.md).

## Test mechanics

- The integration tests of sgf-core, sgf-gamedata and sgf-app each build
  as one binary, so their shared `tests/common` compiles once and their
  tests run in parallel. A new test file is declared in that crate's
  `tests/main.rs`, and a test there fails if one is missing.
- sgf-core's `corpus.rs` and `scenario_corpus.rs` are binaries of their
  own, so their timings run alone. `sample_counts.rs` is one too, because
  counting a late game would slow every test beside it.
- In sgf-core, open a sample save with `common::open()`, `open_4_5()` or
  `open_3_4()`. Each reads and indexes its save once per binary and hands
  every test a copy. Call `Session::open` on a path only when the test is
  about opening, saving or reloading a file.
- In sgf-gamedata, a test that needs the real install reads
  `common::INSTALL`, which loads it once.
- Keep sgf-core's tests single-threaded, because the harness already gives
  every core a test. `sample_counts.rs` is the exception: little runs
  beside it, and one late game takes far longer than the other samples, so
  it reads its samples and their species pages on threads. In sgf-gamedata,
  where the other tests finish early, splitting a slow test across threads
  helps.
- A test that takes more than a few seconds in a debug build gets a look
  before more cases are added to it.
- The dev profile builds dependencies with `opt-level = 2`. The tests run
  three to four times slower without it.
- `SGF_REQUIRE_INSTALL=1` turns the tests that skip without a real
  Stellaris install into failures.

## Corpus and install runs

Each of these is skipped when its variable is unset.

- `cargo test --release -p sgf-core --test corpus --test scenario_corpus
  -- --nocapture` runs both corpus binaries. `corpus` times opening the
  saves in `SGF_CORPUS_DIR` against the budget, adds a system to each 4.x
  save and removes it, and exports each save for Paint a Galaxy.
  `scenario_corpus` round-trips the scenario scripts in
  `SGF_SCENARIO_DIR`. Run them in release after touching the load path.
- `SGF_SEQUENCES=500 cargo test -p sgf-core --test integration
  op_sequences -- --nocapture` runs that many random sequences of up to
  twenty edits on each of the 4.5 and 4.6 samples, where the usual run does
  13. `SGF_SEQUENCES_SEED=<number>` picks other ones. Run it with a seed
  not tried before after adding an op or changing what an add, a removal
  or an undo writes. It takes about four minutes and prints how often each op
  was applied, and a failure lists the shortest edits that show it. It
  also fails when a kind of edit was tried often enough to judge and
  never applied.
- `sgf gamedata --report` lists what the install and the enabled mods
  define that the editor cannot show: planet classes with no name, disc
  or `planet_size`, star classes with no map icon or with other than one
  star body, and the load's diagnostics by kind. Each row names the mod
  whose file won. `--limit N` cuts each list to N rows, and 0 prints all.
- `SGF_PLAYSET=1 cargo test -p sgf-gamedata --test integration
  playset_report::the_enabled_mods -- --nocapture` loads the enabled mods
  as the app does, prints that report and fails on a parse error or an
  unreadable file.
- `SGF_INITIALIZER_CORPUS=1 cargo test -p sgf-gamedata --release --test
  integration initializer_corpus -- --nocapture` reads the initializers of
  the install and of every installed mod, enabled or not, each mod on its
  own over the base game. It resolves every initializer as the scenario
  view does, fails on a panic, a parse error or an unreadable file, and
  prints one line per source.
- `SGF_PATCH_DAY_SAVE=<save> SGF_PATCH_DAY_OUT=<empty folder> cargo test
  -p sgf-app patch_day -- --nocapture` makes one edit of every kind on that
  save, with the installed game's own definitions. The folder gets a save
  for each edit, saves that hold about ten edits each, and `edits.json`,
  which lists what each save holds and what could not be made. The save
  itself is only read.

## CI

- `ci.yml` runs on every PR that changes more than documentation, and
  `release.yml` calls it on every push to `main`.
- The `Lint` job runs on Ubuntu: the script tests, `bash
  scripts/version.sh check`, fmt, clippy, and the app's lint, Vitest and
  build.
- The `Test` jobs run on Windows, Ubuntu and macOS. Shard 0 of each runs
  everything except sgf-core's integration tests. The other shards run
  those, which take most of the time, split by `bash
  scripts/test-shard.sh <index> <count>`.
- Every Ubuntu `Test` job checks the diff of `app/src/generated/`, so a
  hand edit there or a missed regenerate fails.
- `Checks (<os>)` reports passed only when `Lint` and every `Test` job
  passed.
- The `Test` jobs compile through sccache. A job whose workspace library
  sources match an earlier run on `main` or on the same PR reuses those
  libraries.
- The jobs take the sample saves from GitHub's cache through
  `.github/actions/samples`, because every Git LFS download counts towards
  a monthly limit.
- Vitest keeps its transformed modules in `app/node_modules/.vitest-cache`
  between runs, and the `Lint` job restores the cache the last run on
  `main` saved. Tests read file lists at run time through `test/files`, not
  `import.meta.glob`, because a glob expanded into a cached module goes
  stale when a file it matched moves.
- A change that touches only documentation (the list is in
  `scripts/docs-only.sh`) skips the `Lint` and `Test` jobs, and the
  required `Checks` jobs pass without them.
- `workshop/uploader` is its own Cargo package outside the workspace. The
  `Workshop uploader` workflow checks it when `workshop/` or
  `CHANGELOG.md` changes.

## When the game updates

1. Save a day-one game on the new version and run `bash
   scripts/game-update.sh <save> --late <late save>`, with a late-game
   save of the new version too. To get one, load the last version's late
   save (`testdata/*-late.sav`) in the new game, play a day and save it
   under a new name. `SGF_LATE_SAVE` can name it in place of `--late`, and
   without one the script says so and skips those checks. It builds
   `sgf`, checks the install parses, and checks each save loads, passes
   `sgf check`, round-trips byte for byte and exports. `sgf check` also
   lists what of a save the editor doesn't know, such as a key every save
   should have.
   Then the script runs the workspace tests with the install required.
   A save's check step says `LOOK` instead of `PASS` when it has warnings
   or something unfamiliar, and the script then exits 3.
2. Read what it prints for each save. The key paths are the ones no 4.x
   sample has, and the ones every sample has that the save lacks, each at
   the highest point where it differs. A second list holds what the newest
   sample of its kind, late game or not, has and the save lacks. Look
   there for the sections the core reads. The days and hours are the
   numbers that read as a date: one that `SetDate` doesn't move may be a
   new dated field.
   `crates/sgf-core/src/keys.rs` names every key and
   `docs/format-notes.md` records the shape.
   `crates/sgf-core/src/keys/paths.rs` lists where a save holds each key
   and from which version until which. Once the new save is a sample
   (step 4), its tests name every path the save lacks. Give such a row an
   `until`, or make it `rare` with the reason, and add a row for a key's
   new place. The snapshot beside them lists the `rare` paths the newest
   sample lacks: read what it gains before accepting it. A test in
   `crates/sgf-cli/tests/shape.rs` names each path new in the newest
   sample that nothing reads: read it, or list it there with the reason.
3. What the editor copies by hand from the game's files is compared with
   the install by `crates/sgf-gamedata/tests/copied_from_game*.rs`, which
   step 1 runs. Fix what they name.
4. Add a save from a new major or minor version to `testdata/` under LFS,
   so the tests cover it from then on.
5. Make one edit of every kind on the day-one save and on the late one,
   with the `patch_day` run above. Load the group saves in the
   game, and the single ones where a group crashes, logs an error or has
   lost an edit. Look for the edits themselves too, because the game skips
   a key it no longer knows, often without an error. Turn a broken edit off
   as `compat/README.md` says.
6. Check in the game what step 5 can't see, using the lines of
   `.github/pull_request_template.md` for each:
   - an edited scenario, started as a new game;
   - how things are drawn: stars, planet sizes and looks, nebulae, flags,
     borders and map colours;
   - what a player does next with an edit, such as surveying, colonising
     or building at an added body, or flying through an added wormhole.
7. Update the version claims in `README.md`,
   `guide/reference/versions.md` and `docs/game-data-notes.md`.

## The version

`VERSION` at the repo root is the single version. Change it with `bash
scripts/version.sh set <x.y.z>` or `bump patch|minor|major`, which also
updates the root `Cargo.toml`, `Cargo.lock`, `app/package.json` and
`app/package-lock.json`. `version.sh check` in CI fails when they differ.

## The changelog

`CHANGELOG.md` follows Keep a Changelog. Every PR adds one file under
`changelog.d/` (its README says how) or takes the `skip-changelog` label,
and the required `Changelog entry` check enforces it. Separate files keep
open PRs from conflicting in `CHANGELOG.md`. An entry describes what a
player can now see or do. Tooling, tests, refactors and anything else
that leaves the app the same take the label.

The changelog uses a small subset of Markdown, because the update dialog
and the Workshop change note each parse it: `###` headings, `- ` bullets
at the start of a line, one nested level of `- ` bullets at two spaces,
and wrapped lines indented under their bullet. A plain line on its own,
such as `Saves`, may label the list under it. Inline, only `code`,
`**bold**` and `[links](url)`. Anything else shows as plain text. Both
parsers' tests read the real `CHANGELOG.md`.

## Releases

1. Bump the version: `bash scripts/version.sh bump minor` (or `patch` or
   `major`).
2. Run `bash scripts/changelog.sh collect`. It folds the `changelog.d/`
   files into `## [Unreleased]`, grouped by kind, and deletes them.
3. Rewrite the Unreleased section into the release notes: one line per
   feature, with at most one short sub-bullet. The details belong in the
   user guide.
4. Run `bash scripts/changelog.sh release $(cat VERSION)`. It collects any
   file still left and renames Unreleased to `## [x.y.z] - YYYY-MM-DD`
   with a fresh Unreleased above it.
5. Bring the translations up to date (see Translations at release below).
6. Review the diff and open it as a PR.

Merging that PR to `main` runs the checks and the three platform builds
side by side. Once all of them pass, `release.yml` tags `v<x.y.z>` and
publishes a GitHub Release whose notes are that changelog section, so a
tag always has its assets. Merging anything else runs the checks and
releases nothing. To rebuild a release for an existing tag, run the
`Release` workflow from the Actions tab and enter the tag.

To release a patch without what `main` holds since the last tag, push a
branch `release-<x.y.z>` cut from that tag and open the fix and the
version bump as a PR into it. Make the branch's `.github/workflows` and
`.github/actions` match `main`'s first (`git restore --source=origin/main
--staged --worktree -- .github/workflows .github/actions`), because
GitHub refuses a tag whose workflow files differ from `main`'s, and the
`Version` job stops the release when they do. Merging that PR releases as
a merge to `main` does. Then merge the same fix and changelog section
into `main` only once the new tag exists, or `main` would release that
version itself. GitHub Pages takes deployments from `main` alone, so the guide
step of that release fails. Run the `Guide` workflow from `main` with no
tag to publish the new release's guide.

The user guide is then built from the new tag and published to GitHub
Pages, so the site describes the version players can download. To publish
the guide without a release, run the `Guide` workflow from the Actions
tab. Left empty, it rebuilds the latest release tag. Given `main`, it
publishes what is on `main`, which may describe unreleased features.
GitHub Pages must have "GitHub Actions" as its source.

Once the GitHub Release is out, run `cargo workshop push` with Steam open
(`workshop/README.md`). It posts the changelog sections since the last
push as the Workshop change note, with any description or image changes.

## Translations at release

A feature PR adds English text only. The release PR brings every language
under `app/src/locales/` up to date, because a release stops while any
language has a missing or stale line. The `prepare-x.y.z` PR runs that
check, and `release.yml` runs it again before the builds start, which
also covers a `release-x.y.z` patch. Every PR fails on a broken line (a
placeholder or plural form that doesn't match), because that is a bug
whenever it lands.

For each language folder, from the repository's root:

1. `bash scripts/l10n.sh status` lists the missing lines, the stale lines
   (the English changed since they were translated) and the orphaned
   lines (the English no longer has them). `apply` deletes the orphaned
   ones.
2. `bash scripts/l10n.sh todo <tag> --json` lists what to translate: each
   key with its English and, for a stale line, the old translation.
3. `bash scripts/l10n.sh glossary <tag> --install "<Stellaris folder>"`
   lists the game's own words for the terms those keys use, so the
   translation says what the player reads in game. Leave out `--install`
   when `SGF_STELLARIS_DIR` is set. The list is a hint: a common word such
   as "Open" has several game translations, so pick the one that fits.
4. Translate the lines into a JSON file of keys and texts, then run
   `bash scripts/l10n.sh apply <tag> <file>`. It checks every line and
   writes them into the language's files with their fingerprints.
   `app/src/locales/README.md` has the rules for placeholders and plurals.
5. Run `bash scripts/l10n.sh status --check` until it passes, then
   `npx vitest run src/lib/i18n` in `app/`.

A language translated by machine has `{ "machineTranslated": true }` in
its `_meta.json`, which `apply --machine` writes.

A player's correction is a PR that changes `text` and leaves `from` alone.
Check that it touches one language folder, that
`status --check --broken-only` still passes, and that a game term in the
line matches `glossary <tag> --all`. If you don't read the language, ask
in the PR for a second speaker.

## Signing and the updater

- The repository secrets `TAURI_SIGNING_PRIVATE_KEY` and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` sign the bundles for the updater.
  The public key is compiled into every build (`plugins.updater.pubkey`
  in `app/src-tauri/tauri.conf.json`). Keep the private key, because a
  new key would stop every installed copy from updating.
- `createUpdaterArtifacts` lives in `app/src-tauri/tauri.release.conf.json`
  and only the release workflow merges it in with `--config`, so a local
  `npm run tauri build` needs no key and writes no `.sig` files.
- The `publish` job writes `latest.json` from the merged assets and
  `bash scripts/changelog.sh update-notes <x.y.z>`: the sections of the
  last five releases, newest first, each under a `### Version x.y.z`
  line. The update dialog shows the versions newer than the running app,
  so a player who skipped releases sees them all. The app reads it from
  `releases/latest/download/latest.json`, so a release must be the latest
  to be offered. A future prerelease would need `--latest=false`.
