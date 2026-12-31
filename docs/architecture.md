# Architecture

This page explains how Stellaris Galaxy Forge holds a document in memory
and how an edit gets from the map to the file. The README has the short
version. The rules every change follows are in
[engineering-rules.md](engineering-rules.md).

## The pieces

```mermaid
flowchart LR
  subgraph app["Desktop app"]
    UI["React panels<br/>and PixiJS map"]
    Shell["sgf-app<br/>Tauri commands"]
  end
  CLI["sgf<br/>command line"]
  Core["sgf-core<br/>the document model"]
  GD["sgf-gamedata<br/>install and mods"]
  File[(".sav or<br/>scenario .txt")]
  Install[("Stellaris install<br/>and mods")]

  UI -->|"edits over IPC"| Shell
  Shell --> Core
  Shell --> GD
  CLI --> Core
  CLI --> GD
  GD --> Core
  Core -->|"open, save"| File
  GD -->|"read at runtime"| Install
```

- `sgf-core` is the Rust core. It opens a save or a scenario, indexes
  it, projects the galaxy from it, applies edits and writes the file
  back. It has no idea a UI exists.
- `sgf-gamedata` reads the user's Stellaris install and active mods at
  runtime. That covers system initializers, star and planet classes,
  localisation, textures and the scripts that place things at game
  start. When a mod file changes, a file watcher rebuilds the registry
  it affects. It also rolls the systems added to a save from the
  install's own rules, reads what building a megastructure leaves in a
  system, and bakes the sprites the system view draws from the game's
  models.
- `sgf` is the command line. `sgf apply` runs the same edits from a
  terminal, as ops written in JSON files. It is also the test harness
  for the core.
- The desktop app is a Tauri 2 shell (`sgf-app`) around a React and
  TypeScript UI with a PixiJS map. The UI never touches bytes. It sends
  edits to the core over IPC and redraws from what comes back.

## Where things live

```
crates/
  sgf-core/        the document model
  sgf-gamedata/    the user's install and mods
  sgf-cli/         the sgf binary
app/
  src-tauri/       the Tauri shell
  src/             the React + TypeScript UI
compat/  docs/  guide/  scripts/  server/  testdata/
workshop/  changelog.d/  .github/
```

The tables below go one level deeper. Each path is relative to the
folder in the table's heading.

### `crates/sgf-core/src`

The document model. It knows nothing about a UI.

| Path | What's in it |
| --- | --- |
| **Reading the file** | |
| `archive/` | The `.sav` zip: inflates `gamestate` and `meta`, and writes backup-then-persist |
| `document.rs` | A loaded document (original bytes, index, overlay), and whether it is a save or a scenario |
| `scan.rs` | The index, built in one pass: the span of every statement and id-keyed block |
| `lexer.rs` | Tokens: bare and quoted scalars, braces, equals |
| `cst.rs`, `cst/` | A concrete syntax tree for the statements an edit has to read |
| `span.rs` | Byte ranges |
| `date.rs`, `paths.rs`, `rng.rs` | Dates on the game's calendar, comparing two paths as the file system does, and seeded random numbers |
| `keys.rs`, `keys/paths.rs` | The statement keys the formats read, and where a save holds each and in which versions |
| **Editing** | |
| `session/` | Holds the document, graph and history. `file.rs` opens, saves and restores, `edit.rs` applies, undoes and redoes, `journal.rs` tells which edits a save wrote, and the rest answer the reads the shell and CLI ask for. `Session::save(query)` hands out the save-only queries in `save.rs` (a system's construction site, where planets can move, copying and pasting planets, the op that adds a ring world, what clearing one takes) and refuses them for a scenario or a save before 4.0, naming the query |
| `ops/` | Every edit. `op.rs` has the `Op` enum, and `Op::reach` in `reach.rs` gives each op the document kinds that take it and how its details go stale. `payload/` has what the ops take, one file a subject. The format's planner builds each op's edits and description. `edit.rs` is what it plans in, `plan.rs` commits all of an op's edits or none of them, and `error.rs` holds the refusals. `rules/` decides what an edit may do to the graph. `history.rs` puts bytes back for undo, and `values.rs` says how much of each slot it keeps. `switches.rs` reads the list of edits turned off. `Created` lists the systems, planets, megastructure rows and ambient objects an op added, as its writer names them |
| `overlay.rs` | Patches keyed to original offsets: replace a span or insert at one |
| `emit/` | Writes the bytes of an edited statement, copying its indentation. `megastructure.rs` writes a `megastructures` row and the bypass it stands for |
| `message.rs`, `message/` | Text for the player as a key and its arguments, which the app words in the player's language |
| `format/` | The `Format` trait. `save/` and `scenario/` are the only per-format code |
| `format/save/galaxy/`, `format/save/details/` | Reading a save: the galaxy the map draws, and a system's planets, fleets and starbase |
| `format/save/read/` | What both a writer and a page need to read. Nothing in it imports a writer |
| `format/save/write/` | The save ops, in a folder for each subject: `bodies/`, `empires/`, `fleets/`, `leaders/`, `map/` (systems, lanes, nebulae and wormholes) and `megastructures/`. What several subjects share sits beside them, and `game_tables.rs` holds what is copied from the game's files |
| `format/save/*.rs` | What else a save says. `site.rs` reads the bodies of a system as a `ConstructionSite`, which gamedata replays a build chain against. `ring_world.rs` says which bodies and rows make up a ring world. `added.rs` lists what a session added |
| `format/scenario/` | Reading a `static_galaxy_scenario` into the same galaxy. `write/` holds its ops, and `paint.rs` and `fe_zone.rs` read the Paint a Galaxy statements |
| **Reading the galaxy back** | |
| `projections/` | Caches read from the index. `galaxy/` is the galaxy graph, beside the names, the readers the formats share, and `geometry.rs`, where a system's bodies stand about their parents |
| `entity/` | Reads any one entity of the file for the inspector. `facts/` holds what each kind's page shows |
| `placements.rs` | The statements of an effect block that place a ruin, an ambient object or a modifier in a system |
| `search.rs`, `search/` | Finds systems and entities by name or id, and systems by what they hold. `search/star_types.rs` finds the star classes a galaxy has |
| `validate/` | Checks for what the game could not cope with. `references/` checks the links between parts of a save, `unfamiliar.rs` finds what the editor does not know in a save, and `paint.rs` and `scenario.rs` hold the checks that apply to only one kind of file |
| `guides.rs` | Where the game places things at generation (the L-Cluster circle) |
| **Other files** | |
| `prepare/` | Preparing a scenario for a new game: the rows its systems sort into, the choices each row offers, the presets, and the one batch that writes a set of choices. Which systems stand in each row is sgf-gamedata's `prepare.rs` |
| `export/` | Writes a save's galaxy out as a scenario, as a draft with a report. `policy.rs` decides what is kept. `paint/` adds the Paint a Galaxy header, seats and fallen empire zones |
| `backup.rs`, `backup/` | The backups beside a saved file: which are kept (the original, the three newest and four spread over the rest), listing them and putting one back. `backup/records.rs` keeps what each save changed, in a file outside the save folder |
| `library.rs`, `library/` | Where this machine keeps its saves, and what each campaign folder holds, for the Open screen |
| **Tooling** | |
| `views/` | The IPC types. ts-rs exports them to `app/src/generated` |
| `shape.rs` | Every key path of a gamestate with its count, and the difference between two |
| `synth.rs` | Synthetic saves for stress tests |
| `../tests/` | Each op applied to the sample saves and snapshotted with insta, the round trip, corpus timing, and `constants.rs`, which writes `app/src/generated/constants.ts` |

### `crates/sgf-gamedata/src`

The user's install and mods, read at runtime.

| Path | What's in it |
| --- | --- |
| **Finding the files** | |
| `install/` | Finds Steam, the install and the mods (Paint a Galaxy by its Workshop id), and works out load order and overrides. `layers.rs` is the one `Layout` of vanilla and mod layers that every reader goes through. `script.rs` parses definition folders and keeps the last definition of a key, except in the two first-wins folders. `walk.rs` is the one walk over an effect block. `inline_script.rs` reads `inline_script` calls |
| `lib.rs`, `meter.rs` | `GameData`, with every registry behind an `Arc`, so a reread shares what did not change. `GameData::read` loads them, and `GameData::derive` works out the ones read from other registries: the megastructure types and the marked planet classes. `meter.rs` counts how far a load has got |
| `game_data/` | The groups of `GameData`'s registries: `galaxy` (shapes, sizes, settings, names), `bodies` (stars, planets, deposits, belts), `structures` (megastructures, bypasses, starbases, ships), `empires`, `leaders` and `drawing` (sprites, models, colours of text). What every group reads stays on `GameData`: the variables, the initializers, the script index, the scripted triggers and the localisation |
| `reload.rs` | Rereads only the registry a changed file belongs to. `RegistryKind` names the kinds |
| `complete.rs` | What the app and `sgf` take from the install for an edit. `GameData::complete` fills in the parts of an op its caller left out, and `GameData::fit` tells a session the install's sizes, star classes, names and ring world types |
| `mod_compatibility/` | The one place that names a mod: the megastructure families the add dialog holds back, the shader tables of the model baker, the wormhole event of Paint a Galaxy, and the Workshop items the app links to |
| **Definitions** | |
| `registries/` | One file for each kind of definition: star and planet classes, deposits, resources, ship sizes, starbase levels, country types, bypasses, galaxy shapes, defines, gfx, scripted triggers, and what empires, leaders and species are made of (governments, civics, ethics, traits, portraits, precursors). `terraform_links.rs` says which modifier makes a planet a terraforming candidate |
| `registries/megastructure*.rs` | The megastructure types. `megastructures.rs` reads each type with where it is placed, `megastructure_families.rs` links the stages, ruins, ring worlds and gateways, `megastructure_swaps.rs` reads what a finished stage turns into, and `megastructure_offers.rs` decides which types the add dialog offers |
| `loc/` | Localisation files and language-keyed names |
| `textures/` | DDS decoding, the sprite cache, empire flags (`flag.rs`), planet landscapes, and the planet and star discs the system view draws (`sphere.rs`, `planet_disc.rs`, `star_disc.rs`, `shatter.rs`). `model/` bakes a megastructure's, starbase's or portrait's model into a sprite |
| `fonts.rs` | The typeface the map writes empire names in |
| `initializers.rs` | `solar_system_initializers`: what a system will spawn |
| `scripts/` | Events, effects and on_actions: who claims what on day one |
| `special.rs` | Leviathans, enclaves, marauders, fallen empires, landmarks |
| `condition.rs` | A trigger block compiled to the conditions the crate can judge. A `Subject` judges them, and what it cannot answer is unknown |
| `weight.rs` | A weight block: a base, its factors and its modifiers |
| `flag_catalogue.rs`, `flag_catalogue/` | Every flag the install and the mods set, test or remove, with where each is used |
| `ambient_object_views.rs` | The ambient objects as a scenario system's browser lists them |
| **Empires and leaders** | |
| `empires/` | What the install says of empires and leaders: paragons (`paragons/`), rolling a new leader and their face, the trait picks of a level, precursors, pre-FTL ages, and what a civic asks |
| **Megastructures** | |
| `construction.rs` | What a type's build chain leaves, as steps on the system, its owner, the body it is built at or the system's planets, with the effects it could not place listed beside them |
| `construction/` | `replay.rs` replays a chain against a `ConstructionSite`. `layout.rs` reads the rows and planets a finished stage spawns and removes. `habitat.rs`, `ring_world.rs` and `spawned.rs` turn a layout into the planets and rows the core adds. `body_marks.rs` says what a build leaves on its body, and `scenario_megastructure_fits.rs` which ruins a scenario system can be given |
| `construction/dismantle.rs` | What a type's `on_dismantle_complete` takes back |
| `generate/megastructure.rs`, `generate/ruin.rs` | Builds the op that adds a megastructure, a habitat or a ring world to a save, or a ruin to a scenario system, and says which types go at a spot and why the save would refuse the others |
| `construction/megastructure_views.rs` | The types as the add dialog shows them, with their effects and the picture of the game's construction card |
| **Reading what an initializer places** | |
| `initializers/structures.rs`, `initializers/structure_spawns.rs` | The megastructures and starbase an initializer places, in the shape a save's rows have |
| `initializers/stated.rs` | What an initializer block states beyond its bodies, and every statement the reader does not model |
| `initializers/spawn_rolls.rs`, `initializers/rolls.rs`, `initializers/feature_roll.rs` | What the game can roll for each body of a scenario system: the class, the ring, the deposits and the planet features |
| **Rolling a system for Add system** | |
| `generate/` | Rolls a system from the install's rules, with its random numbers from `rng.rs` at the root. `save.rs` builds the bodies and systems added to a save |
| `generate/multi_star.rs`, `generate/cluster.rs` | A binary or trinary built star by star, and a cluster of systems from the Special menu |
| `generate/picks.rs` | The classes the Add system and Add body menus offer |
| `initializers/orbit_walk.rs` | Places each planet and moon of an initializer as the engine does. The roller, the example roll and the scenario details all use it |
| `generate/layouts.rs` | The `misc_system_init` layouts the generator can build |
| `generate/deposit_roll.rs` | The deposits a generated body rolls |
| `generate/body_effects.rs` | What a layout's `init_effect` does to a body it places |
| `generate/naming.rs` | Names for the systems and nebulae the editor places |
| `generate/menu.rs` | The Special menu of Add system |
| `generate/summary.rs` | The hover card of an Add system pick |
| **What the panels show** | |
| `initializers/details.rs` | A scenario system's details from its initializer, the example roll the system view shows, and each save body's star class and whether it is a moon |
| `choices/planet_views.rs` | What the planet page shows from the install |
| `choices.rs`, `choices/` | The planet the page's pickers ask about, and what each offers to add: anomalies, deposits, dig sites, modifiers, models and landscapes, and a scenario system's modifiers |
| `prepare.rs` | Which row of Prepare for a new game each system of a scenario stands in |
| `report.rs` | What `sgf gamedata --report` lists: what the install and the mods define that the editor cannot show, draw, add or follow |
| `resolver.rs` | Gives details and exports the install's definitions when game data is loaded. Without game data they use the save's own keys |
| `views/` | The IPC types, one file per family of registries |
| `../tests/` | Tests against a fixture mod in `tests/fixtures`, and against the real install when there is one |

### `crates/sgf-cli`

The `sgf` binary. `cli.rs` declares it, and `commands/` has one file per
verb. `apply.rs` runs the edits that JSON files hold.

### `app/src-tauri`

The Tauri 2 shell, `sgf-app`.

| Path | What's in it |
| --- | --- |
| `src/commands/mod.rs` | What the command modules share: running a closure over the open session off the caller's thread (`with_session`, `with_open`, `with_open_mut`), `require` and `with_capable`, which refuse a command when the open document's `Capabilities` lack what it needs, and `game_data`, which refuses one that needs game data when none is loaded. Also `fit_to_game_data`, which sizes the open session by the loaded defines |
| `src/commands/session.rs` | Opening, reloading, editing, undoing and saving the one open document, exporting a scenario, and checking the file on disk |
| `src/commands/backup.rs` | Listing a file's backups and restoring one, over the open session when the file is its own |
| `src/commands/listing.rs` | The save, campaign and scenario listings |
| `src/commands/entity.rs` | Reading the open document: a system, one entity and search |
| `src/commands/leaders.rs`, `empires.rs` | The leaders and species of the open save, and its empires: government, resources, map knowledge, pre-FTL ages and precursors |
| `src/commands/bodies.rs` | A planet's or moon's page, where a save's planets can move, copies of them to paste, and rolling a new one |
| `src/commands/scenario.rs` | What the loaded scripts say about a scenario's systems: owners, bypasses, details and rolls |
| `src/commands/gamedata.rs` | Loading, reloading and unloading the install's game data, and its textures and map font |
| `src/commands/registries.rs`, `names.rs`, `choices.rs` | What the loaded data holds: a list for each registry, the localisation, and what the pickers offer |
| `src/commands/add_system.rs`, `nebula.rs` | Rolling a system, and placing a nebula |
| `src/commands/megastructures.rs` | The megastructure, habitat, ring world and ambient object adds, and the list of types that go at a spot. The megastructure ones call the join in sgf-gamedata's `generate/megastructure.rs` and apply the op it returns. Also deleting a megastructure with what its dismantle takes back, and a ring world with the flags each ring leaves |
| `src/commands/prepare.rs` | Preparing the open scenario for a new game |
| `src/commands/paint.rs` | A Paint a Galaxy scenario's fallen empire zones and header counts |
| `src/commands/editors.rs` | Opening script files in the user's editor, and the app's links in the browser |
| `src/commands/bug_report.rs` | The bug report the player reads and sends, its files, and what the web view logs |
| `src/commands/update.rs` | The updater, with the update it found, and the setting that also lets the list of broken edits be downloaded |
| `src/events.rs`, `src/links.rs` | The names of the events the shell emits, and the app's own links with the check of which URLs it opens |
| `src/editors/` | Which text editors this machine has, and how each opens a file at a line |
| `src/state/` | What the shell keeps between commands, behind mutexes: the open session (`document.rs`), and the game data and texture cache (`game_data.rs`). Game data carries a generation that counts every load and accepted rebuild. `BackupRecords` (`backups.rs`) writes what each save changed on a thread of its own, in order, and `flushed` waits for it |
| `src/known_problems.rs` | Downloading the list of edits known to be broken (`compat/known-problems.json`), keeping its last good copy, and matching it to the installed Stellaris version for the open session |
| `src/bug_report/` | Sending a bug report. `mod.rs` takes it through its steps, `server.rs` asks the report server and reads its answers, `report.rs` writes the report the player reads, and `files.rs` finds the files and copies what is sent |
| `src/web.rs` | The set-up of the HTTP client that the two above share |
| `src/link/` | The `galaxyforge://report-a-bug` link. `mod.rs` reads it and gives it to the web view, and `handover.rs` passes it to a copy of the app that already runs |
| `src/shared_folder.rs` | A folder the running copies of the app share, and whether another copy runs |
| `src/log.rs`, `src/log/` | The log a bug report can carry, with personal paths taken out |
| `src/game.rs` | Whether Stellaris is running |
| `src/views.rs` | The shell's own IPC types: the answers of the adds, Prepare's preview and edit, the updater, the bug report, and the document watcher's report |
| `src/watch/` | Watches the install and mod roots game data was read from (`mod.rs`, `guard.rs`), and the open document's file (`document.rs`). `file.rs` watches one file for the document and for the install's version, and a folder for links. `changes.rs` is the OS watcher both use, without the reads Linux reports |
| `linux.desktop` | The desktop entry of the Linux packages: Tauri's own with `%u`, without which no link reaches the app |
| `tests/` | The commands end to end on the sample save. `constants.rs` writes `app/src/generated/shell.ts`: the event names and the releases and guide URLs |

### `app/src`

React and TypeScript. The folders are layers, listed from the top. A
layer imports only from the layers below it. `lib/README.md` and
`panels/README.md` state the rule and its exceptions.

| Path | What's in it |
| --- | --- |
| `panels/` | The React tree: `chrome/` (top bar, dock, status bar), `inspector/`, `browser/` (the dock's lists), `file/` (Open screen, New scenario), `search/`, `overlays/` (the dialogs and menus), `browseDialog/` (the frame of the large windows over the map, and the browser and the builder made from it), `initializers/`, `specialPicker/` and `starPicker/` (what fills them), and `starBuilder/` |
| `map/` | The PixiJS renderer. `MapController` runs the ticker and handles resize, the wheel and the pan keys for whichever scene is showing. `GalaxyScene` has the galaxy's camera, layers and bindings. `tilt.ts` and `drawnPositions.ts` say where the lean of the galaxy plane and the heights put each system, and every galaxy layer draws through them |
| `map/interaction/` | The Select and brush models, and `pointerBridge.ts`, which feeds both scenes their input |
| `map/layers/` | The galaxy map's layers, one file each. `highlights/` has the brush, drag and symmetry overlays |
| `map/picking/` | What lies under the pointer |
| `map/still/` | Pictures drawn once into a window by the map's own layers, all with one renderer. `SampleGalaxy.ts` draws a few systems of the open galaxy or of a made-up one, `surroundings.ts` picks those round a new system, and `borderSample.ts` makes up a galaxy to show an empire's border in |
| `map/system/` | The system view. `sources.ts` reads one `SceneSubject` (the system's details, roll, node and neighbours) for either kind of document, and `context.ts` turns it into what the layers draw. `picking.ts` names what lies under the pointer as one `SceneTarget`. `targets.ts` gives each target its tooltip and its drag: `bodyDrag.ts` for a body, `handles.ts` for a belt or the inner radius, and `freeDrag.ts` for anything at a point of its own. `camera.ts` fits the view to the system. `structures/` has a file for each kind of structure, which says what it is drawn from and what a click, a menu and a drag do with it. `drawnLayers.ts` makes the layers that draw a system without its labels or handles, and `picture/` draws one with them for a window. `layers/` has bodies, structures, orbits, belts, labels, radii, exits, handles, locks, wormholes, nebula, the highlight and the rolled placeholders |
| `store/` | Zustand stores and the functions that send edits. Every edit runs through the queue in `store/editor/editorEdits.ts`. `store/README.md` says which file holds what |
| `lib/` | Pure helpers over the generated types: `geometry/`, `brush/`, `placement/`, `shapes/`, `i18n/`, `scenario/`, `megastructures/`, `empires/`, `leaders/`, `initializer/`, `details/`, `visual/`, `keys.ts`. `lib/README.md` says what each holds |
| `api/` | One function per Tauri command, one file per module of `src-tauri/src/commands`, all re-exported by `ipc.ts`. They call the shell through `invoke.ts`, which logs what fails |
| `generated/` | ts-rs output, `constants.ts` and `shell.ts`. `cargo test --workspace` rewrites it, so don't edit it by hand |
| `locales/` | The app's text, a folder for each language. `locales/README.md` says how it is written and translated |
| `guide/` | A test that the user guide names every key, layer and issue kind |
| `test/` | Builders and stand-ins the tests of every layer share. `ipc.ts` is the one set of command spies, `setup.ts` mocks the shell's commands and events for every test file, and `README.md` says how to open a document in a test. `store/storeFixture.ts` resets every store for a test |

### The rest of the repository

| Path | What's in it |
| --- | --- |
| `Cargo.toml` | The workspace: `crates/*` and `app/src-tauri` |
| `VERSION` | The version number. `scripts/version.sh` copies it into the manifests |
| `CHANGELOG.md`, `changelog.d/` | Keep a Changelog. Each PR adds a file to `changelog.d/`, and the release folds them into `CHANGELOG.md` |
| `docs/` | This file, the engineering rules, `maintaining.md`, the format and game-data facts, the Paint a Galaxy notes, `adr/`, `media/` and a page of links to the user guide |
| `guide/` | The user guide, published with each release |
| `compat/` | The list of edits known to be broken, which the app downloads |
| `server/reports/` | The server that takes bug reports |
| `scripts/` | Shell scripts for the version, the changelog, translations, a new game version and the CI jobs, with two Python helpers |
| `testdata/` | The 3.4, 4.4, 4.5 and 4.6 sample saves and two late games (git-lfs), the 4.4 save's scenario and Paint exports, a scenario as Paint a Galaxy writes one, the Issues fixtures, a grammar fixture and two add-system specs |
| `workshop/` | The Steam Workshop page, and the uploader that pushes it to Steam (its own Cargo package) |
| `.github/` | `workflows/`: `ci.yml` runs the checks on three OSes, and a docs-only change passes them without a build. `release.yml` tags, builds and publishes. The others check the changelog entry, the report server and the Workshop uploader, and publish the guide. `actions/` holds the set-up and sample-save steps, and the PR template lists the in-game checks |

## What a session holds

```mermaid
flowchart LR
  subgraph open["1. Open"]
    direction TB
    F1[(".sav or .txt")] -->|"inflate once"| B1["Original bytes<br/>never modified"]
    B1 -->|"one scan"| I1["Index<br/>statement spans"]
    I1 --> G1["Galaxy graph<br/>systems, lanes,<br/>nebulae, countries"]
    I1 -->|"on first use"| D1["Details<br/>planets, fleets,<br/>starbases"]
  end
  subgraph edit["2. Edit"]
    direction TB
    E2(["An edit from<br/>the UI or CLI"]) -->|"new bytes"| O2["Overlay<br/>patches keyed to<br/>original offsets"]
    E2 -->|"old and new bytes"| H2["History"]
    O2 -->|"re-read touched<br/>statements"| G2["Galaxy graph"]
  end
  subgraph save["3. Save"]
    direction TB
    B3["Original bytes"] --> S3["Spliced in one pass"]
    O3["Overlay"] --> S3
    S3 --> F3[("New file,<br/>old one kept<br/>as a backup")]
  end
  open ==> edit ==> save
```

A save is a zip with two members, `gamestate` and `meta`. A scenario is
a plain text file. The session inflates or reads the text once and keeps
those original bytes unchanged for as long as it is open.

The index comes from one linear pass over the text. It records the byte
span of every top-level statement. Inside the sections that hold
entities, it also records the span of every id-keyed block. Structure
comes from counting braces. The game writes keys at column 0 at any
depth, so indentation means nothing. The index is the only structure
the editor keeps about the file as a whole, apart from what the
document caches beside it. A save keeps its `nebula` sections and the
systems, planets, deposits, dig sites and wormholes an op added, both read
back from the overlay after every edit. It also keeps the countries that
have found each planet's anomaly and what clearing each blocker costs,
read on first use. The index of an inner section (`planets.planet`,
`starbase_mgr.starbases`, `archaeological_sites`) is built the first time
an address needs it. A scenario keeps its own index of the statements it
reads. The `meta` bytes of a save are held beside the original, with the
version an op rewrote. There is no typed model of the file, and nothing is
ever serialised from one.

The galaxy graph is a projection read from the index. It holds systems
with their positions and lanes, nebulae with their members, and
countries with the systems they own. The details projection covers
planets, deposits, fleets, starbases and archaeological sites. It is
built the first time something asks for it. Both projections are
caches. An edit updates or invalidates them, and they are never written
back.

Every edit writes its replacement bytes into the overlay. A replacement
is keyed to the offset, in the original, of the statement it replaces.
A new statement is keyed to the offset it is inserted at, plus a
sequence number. Each statement has one slot, and a later edit to the
same statement replaces what is in it. The original bytes are never
modified.

When an edit is applied, the history records the edit, a description
for the change log, and the contents of each slot the edit wrote,
before and after. Undo puts those old bytes back, and redo puts the edit's bytes
back. A `Batch` applies several edits
as one history entry. If any of them is refused, the document is left as
it was.

An op is a variant of `Op`. Its row from `Op::reach` says which document
kinds take it, whether it leaves the details projection stale and how that
is brought up to date (read again in place, or built again), whether it
reclassifies systems, whether it needs a 4.x save, and whether it takes a
second step once the first is committed. The format's planner for the op
decides its edits and its description, in terms of the primitive in
`ops/edit.rs`. `ops/plan.rs` commits the edits together, and
`ops/error.rs` holds the reasons an op is refused.

## An edit, end to end

```mermaid
sequenceDiagram
  participant UI as UI or CLI
  participant Op as Op
  participant Graph as Galaxy graph
  participant Fmt as Format
  participant Ov as Overlay
  participant Hist as History
  UI->>Op: move system 419 to (x, y)
  Op->>Graph: what changes? position, lane lengths
  Op->>Fmt: write each touched statement
  Fmt->>Ov: bytes into the statement's slot
  Ov-->>Graph: re-read touched statements
  Op->>Hist: push the old and new bytes
  Op-->>UI: new graph state and validator issues
```

1. The UI or the CLI sends an edit: move system 419 to (x, y).
2. The core decides what changes on the galaxy graph. Here that is the
   system's position, and the stored length of each of its lanes on
   both ends.
3. The format writes the bytes for each touched statement and puts them
   in the overlay. Emitted text copies the indentation of the statement
   it replaces.
4. The graph re-reads the touched statements, so the map and the
   inspector show the new state.
5. The old and new bytes of those statements go onto the history.
6. The validator runs over the graph and reports what the game could not
   cope with.

On save, the core streams the original bytes from start to end into a
new file beside the old one. Where an overlay slot replaces a span, the
slot's bytes go out instead of the original ones. An inserted statement
goes out at its insertion offset. The new file is then read back from
disk. It must hold exactly the bytes meant. A save's `gamestate` and
`meta` must pass the scan that opening makes of `gamestate`, and a
scenario must pass the index that opening builds. A file that fails is
deleted and replaces nothing.

An edited save has one more check, in `validate/references/`: every link
between two parts of the save must still hold, such as a colony and its
planet. It reads the bytes just read back, and the index is dropped when
it ends. Findings the opened file already had don't count. The opened
file is only checked when the written one has a finding, so most saves
pay for one check and opening pays for none. A finding known to crash the
game or break a wormhole refuses the save, and the player can write a
copy elsewhere. Any other asks first. A save the check can't read is
saved.

Then the old file is copied to `<name>.sav.bak-<stamp>` and the new
one replaces it in one step.

## When the file changes on disk

The open document is watched. The session notes the file's length and
modification time when it opens the file and again after each save. The
shell watches the file's folder, and checks again when the window gets
focus back. A change that doesn't match the stamp reloads a scenario
with no unsaved edits, keeping the view: the camera, the tilt, the
hidden empires and the selection where the file still holds it.
Everything read from the old bytes is reset. Prepare keeps its choices
and reads its preview again. With unsaved edits, or for a save, the app
asks: Reload reads the file again and clears undo history; Keep my
changes leaves both. The app's own saves update the stamp under the
session lock, so they never reload.

Save still checks: if Stellaris (or anything else) has written the file
since, a save in place refuses with `changed_on_disk` and the app asks.
Overwrite saves again with `force`, and the backup-then-persist path
keeps the other version as the backup; Save As picks another
file; Cancel writes nothing. A save to a different path is not checked,
because the file dialog already asked about overwriting it.

Game data is watched too: a change under a loaded root rereads the
registries its folder feeds, each through its loader over the whole
layout, so override and `replace_path` rules hold as in a full load.

## Edits turned off

`compat/known-problems.json` on `main` lists edits known to be broken, by
Stellaris, save and app version. The shell downloads it at start, once an
hour and when the installed Stellaris version changes, if "Check for
updates at start" is on. The last good copy stays in the app's data
folder for when a download fails. `Session::apply` refuses an op the list
turns off. Undo and redo never ask. A debug build downloads nothing; set
`SGF_KNOWN_PROBLEMS` to a local file to try a list in one.
`compat/README.md` says how an entry is written.

The app lists what holds for the open document in a notice, from
`knownProblemsStore`. No control knows its op: a refusal and an
`EditResult` hold the known problem, and the edit queue in
`store/editor/editorEdits.ts` shows it in a dialog. Before a save,
`Session::turned_off_edits` says which edits made since the last one are
off now.

## When something fails

Nothing in the log or the report leaves the PC unless the player copies
or sends it. `api/invoke.ts` is the only file that calls Tauri's `invoke`, so
every refused or failed command reaches the log from there, and
`api/appErrors.ts` sends the errors and rejected promises nothing else
took.

Each area of the window stands in an `AreaBoundary` (`panels/Boundary.tsx`).
When one fails, a message with "Try again" takes its place and the rest
goes on. `panels/overlays/overlayList.ts` lists the dialogs and menus with
what closes each, so one that fails is closed as Cancel would and never
leaves a save waiting for its answer. `map/mountMap.ts` takes the canvas
and its listeners down when the map can't start, draw a frame or follow
a store.

`bugReportStore` holds the report, the notice after a crash and the
dialog for a crash the app lives on from. If the shell crashed while
changing the open document, Save asks before it writes over the file.

## Sending a bug report

`src/bug_report/` in the shell sends the form in Help > "Report a bug" to
the report server. The web view only follows the `sgf://bug-report` event.
The server's address and routes can't change once a release has them, so an
unknown error code goes by its status and unknown fields are ignored.

A report starts with a ticket. If the server asks for a robot check, its
page opens in the browser and the shell waits until it is done. The page
has to be on the server's own host. The text goes next, and once the
server has it the report counts, whatever happens to the files. Each file
is copied before it is sent, so a save can replace it meanwhile. The copies
are in the app's cache folder, which a start empties when no other copy of
the app runs.

`Held::before_edits` in `state/document.rs` knows the backup with the file as it was
before this session's edits. A debug build sends to the address in
`SGF_REPORTS_URL` when it is set.

`galaxyforge://report-a-bug` opens the form. The installers register the
scheme from `plugins.deep-link` in `tauri.conf.json`, which the Tauri
bundler reads. The app itself registers nothing, so the no-install zip has
no link. Any web page can open a link, so it takes no parameters, and any
other link of the scheme only brings the app up.

On Windows and Linux a link starts the app. If another copy runs, `run`
hands the link over before it opens a window: it leaves a file in the
`links` folder of the app's cache and waits up to four seconds. The running
copy's web view answers with `take_link`, so a copy that hangs or is closing
never takes a link, and the launch then opens it itself. An ordinary launch
hands nothing over, so two copies can still run side by side. macOS gives
the link to the running copy as an event.

`bugReportStore` opens the form over any dialog that is up and leaves that
dialog as it was. It waits for a document that is loading or saving and for
an update that is installing. The link is lost if the update ends the app,
because a form opened sooner would close with what the player had typed.

## Ownership

Who owns a system comes from three places. `sgf-core` reads the
structure written in the text. In a save, that is the countries and
the systems they hold. In a scenario, it is the marauder roles and
fallen empire zones, read from the initializers and flags the scenario
names. `sgf-gamedata` works out what that text means at game start: the
scripted owners and day-one claims that its initializer chains and
events hand out.

In the app, `composeOwnership` in `lib/empires/ownership.ts` merges the two into
a single owner table. A scenario's marauder clan (a home and the raid
bases hyperlaned to it) becomes one synthetic owner in that table, and
the scripted marauder country behind it is dropped. A single map layer
paints every owner in the table.

## Scenario profiles

A scenario is written for a profile. `Plain` is the game's own static
galaxy script. `PaintAGalaxy` is the same script decorated for Oatmeal
Problem's mod. The export builds a plain draft, and `export/paint`
decorates it with the mod's header, a spawn script on every seat, the
fallen empire zones and the wormhole flags.

Reading a scenario needs no profile. The scenario format picks out the
mod's statements from the bytes (`format/scenario/paint.rs`,
`fe_zone.rs`), so the editor keeps them in a scenario another tool
wrote for the mod.

In the app, `lib/scenario/paint.ts` decides whether a document is a Paint one. It
goes by the file's content, the choice made when the file was created,
and where the file is. `store/file/paintModStore.ts` holds the standing
choice and the mod's install state. `sgf-gamedata` finds the mod itself
(`install/mods.rs`).

## The format seam

A save and a scenario share the byte model, the index, the graph, the
edits and the history. What differs between them is behind the `Format`
trait. It says which statements hold systems, lanes and nebulae, which
edits the format supports, and how each edit's bytes are written. Each
op's row in `Op::reach` says which kinds take it. A scenario can add and
remove any system and set what it spawns. A save can add systems and
remove the ones added this session. It can also edit its bodies: star
classes, planet sizes, classes and models, orbits and belts, moons, deposits,
modifiers, anomalies and dig sites. It can delete planets and moons,
remove colonies, move a planet to another system, move wormholes, add and
remove wormhole pairs, set system heights, and change an empire's name,
flag and map colours. It can add a megastructure of any type the install
defines, a habitat as a planet, or a whole ring world, move a
megastructure within its system, and delete megastructures and ring
worlds. A save stores lane lengths, and a scenario does not.
An edit decides what changes on the graph, and the format writes the bytes.

The planet page is one `BodyPage` for every kind of document. A
`BodySource` for each kind reads the body and the rows its page lists, and
gives the page the adapter that edits it. A system's geometry is edited
through one adapter per kind too, and `lib/documentKinds.ts` holds the other
things that differ between kinds as one row each. The scene reads a system
through one `SceneSubject`, and the system view's drags go through one
`SceneTarget`. `app/src/lib/README.md` and `app/src/panels/README.md` say
which module holds what.

## Megastructures

An add that needs the install is built in `sgf-gamedata`, not in the
shell. `generate::megastructure_op`, `habitat_op` and `ring_world_op`
take the game data and the session, read the system through
`Session::save`, and return the `Op` with the effects of the build that
the op does not write, as unsure or unwritten. The shell's command
checks the document's capability, calls the function and applies the
op. `megastructure_fits` builds the same ops for each type and asks the
session whether it would refuse them, so the Add megastructure dialog
shows the core's own refusals.

What a build leaves in a system comes from the install. `construction.rs`
reads a type's build chain into steps, `construction/replay.rs` replays
them against the system as the save holds it, and the result rides on
the op as a `MegastructureConstruction`: timed modifiers, deposits and
owner variables. `construction/layout.rs` reads the rows and planets a
finished stage spawns, which `habitat.rs` and `ring_world.rs` turn into
`AddHabitat` and `AddRingWorld`. [ADR 0008](adr/0008-construction-model.md)
says what is replayed and what is only listed.

The document keeps the construction of a row added this session beside
the row, so `RemoveMegastructure` takes it back with the row. A row the
file held goes with `DeleteMegastructure`, which takes back what the
install says its dismantle removes. `DeleteRingWorld` clears the flags
`GameData::ring_flags` lays out for each ring size. `lay_out_rings`
assumes the rings were built nearest the star first, each on the section
flags the earlier rings took, so two rings built in another order can
leave a section flag behind when one is deleted while the other stands.
Without game data a megastructure is deleted with nothing taken back, and
a ring world delete clears the base game's flags.

The core names no mod. It learns which megastructure types make up a ring
world from the loaded install (`RingWorldTypes`, set by the shell), and
`sgf-gamedata/src/mod_compatibility/` is the one place that holds facts
about particular mods.

The system view draws a megastructure or a starbase from a sprite baked
from the game's model, in a save and in a scenario.
[ADR 0007](adr/0007-baked-model-sprites.md) says why.
