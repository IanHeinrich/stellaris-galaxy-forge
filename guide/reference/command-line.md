---
title: Command line
description: Read and edit saves and scenarios from a terminal with the sgf tool.
aliases: [cli, sgf, terminal, script, json, apply, batch, automation, add-system, export-scenario, prepare, seed, backups, restore]
---
# Command line

The `sgf` tool reads saves and scenarios from a terminal and applies
edits to them. It is on the
[Releases page](https://github.com/IanHeinrich/stellaris-galaxy-forge/releases)
beside the app. System ids are the numbers shown as `#123` in the app.
`sgf --help` lists every command, and `sgf <command> --help` its options.

`sgf inspect game.sav --galaxy` prints the save's header and counts its
systems, lanes and nebulae. It changes nothing.

## Commands

- Read a file: `inspect`, `validate`, `details`, `special`,
  `special-layouts`, `gamedata`. `special-layouts` lists the layouts a
  system can be rerolled from, and how many systems in the save already
  use each. `shape` and `roundtrip` check a save's structure: `shape`
  lists every key path with its count, and `roundtrip` writes the save
  out unchanged.
- Check that a save is sound: `check`. See [Check a save](#check-a-save).
- Put a backup back: `backups` and `restore`. See
  [Restore a backup](#restore-a-backup).
- Make a scenario: `export-scenario <sav> <out>` and
  `new-scenario <name> <out>`. Add `--profile paint-a-galaxy` to write
  it for Paint a Galaxy.
- Prepare a scenario for a new game: `prepare <scenario> --preset
  faithful|fresh|shell`. These are the presets from
  [Prepare for a new game](../scenario/prepare.md): `faithful` is Keep
  everything, `fresh` is Keep the galaxy and `shell` is Keep the layout.
  `--row <row>=<choice>` sets one row's choice over the preset's, and
  you can repeat it. `--roll-around-seats` unticks Keep leviathans,
  marauders and L-Gates away from starting positions.
- Edit a save or scenario: `apply <file> <edit.json>...`.
- Generate from your game data: `add-system` and `add-body` roll a
  system or a body from the install's rules. `planet-class` changes a
  planet's class and `nebula add` names a new nebula the way the app
  does. `pre-ftl-age <sav> <country> <age>` moves a pre-FTL civilisation
  to another age, and `remove-pre-ftl <sav> <country>` takes one out of
  the galaxy, leaving a tomb world with `--tomb-world`. They read the
  enabled mods too. `--no-mods` reads the base game only, and
  `--install <folder>` points at Stellaris.
- Copy planets: `copy-planet <sav> --body 99,402 --to 216` copies the
  planets, each with its moons, into system 216. `--at RADIUS,ANGLE`
  places a single copy, and `--from <other.sav>` copies from another
  save.
- Save a system to a file: `save-system`. See
  [`save-system` and `add-system --file`](#save-system-and-add-system-file).
- Decode a game texture to a PNG: `texture <key> -o <file.png>`, with a
  key such as `star_class:g_star`.

## Check a save

`sgf check game.sav` tells you whether a save is sound. Run it when a
save misbehaves, and put what it prints in your bug report. It doesn't
change the save, and it runs three checks:

- `roundtrip` writes a temporary copy and compares it with the save,
  byte for byte.
- `validate` looks for the problems that the
  [Issues tab](../safety/issues.md) lists when you open the save.
- `references` checks that the parts of the save that name each other
  agree, such as a colony and its planet.

The `unfamiliar` part lists what Galaxy Forge doesn't recognise in the
save, such as something it expects and can't find. A game update or
another tool can cause this, and an edit may then miss what it should
change. It doesn't fail the check, so the exit code can still be 0.
`unfamiliar: none` means nothing was listed.

If you edited the save, add `--against <original.sav>` with the save
from before the edit. The report then lists only the problems that the
original doesn't have. `--json` prints the report as data for a script,
with every problem listed. Without it, only the first ten of a kind are.

| Exit code | Meaning |
| --- | --- |
| 0 | The copy matches and there are no errors. There may be warnings. |
| 1 | The copy differs, or there is at least one error. |
| 2 | There is no report, because a file couldn't be read as a save. |

With `--against`, only problems that the original doesn't have count
towards the exit code.

## Restore a backup

Galaxy Forge keeps [backups](../safety/saving.md#find-the-backups) of a
save or scenario beside it. You can also
[restore one in the app](../safety/saving.md#restore-a-backup).

1. Close the file in Galaxy Forge.
2. Run `sgf backups game.sav`. It lists the backups, newest first. Each
   line has the backup's file name, when it was replaced, the in-game date
   and the size. The earliest one is marked `original`. One you
   [protected in the app](../safety/saving.md#keep-one-from-being-deleted)
   is marked `never deleted`.
3. Run `sgf restore game.sav <backup>` with the file name of the backup
   you want.

`game.sav` is then the same as that backup, byte for byte. The file it
replaced becomes a new backup, and `restore` prints its name. Restore that
one to undo the restore.

If the backup is damaged, `restore` says so and changes nothing.

## Add a system

`add-system <sav>` takes these options:

| Option | Action |
| --- | --- |
| `--seed N` | The random seed the system is rolled from. The same seed, save and game data give the same system. |
| `--at X,Y` | The system's X and Y coordinates on the galaxy map. |
| `--lane ID` | A system the new one is joined to by a hyperlane. Repeat it for more. |
| `--name NAME` | The system's name. Without it, the system gets an unused star name. |
| `--star-class sc_g` | Rolls the system around that star class. |
| `--layout NAME` | Builds the system from that initializer, plain or special. A special system comes with its anomalies and dig sites, as in the app. |
| `--no-extras` | With `--layout`, leaves out the anomalies and dig sites. |
| `--then-reroll N` | Rolls the system again from seed N before saving, keeping its name, position and lanes. |

For example: `sgf add-system game.sav --seed 7 --at -310,-95 --lane 169 -o out.sav`.

## `save-system` and `add-system --file`

1. Run `sgf save-system game.sav --system 123 -o reach.json` to write
   system 123 to `reach.json`. If the file is already there, it's
   replaced.
2. Run `sgf add-system other.sav --file reach.json --at -310,-95 -o out.sav`
   to add it to another save.

The file has the system's stars, planets, moons, asteroids and belts,
with their names, deposits, modifiers, anomalies, archaeological sites,
megastructures, habitats and ring world. Colonies, starbases and fleets
stay behind. `save-system` lists what it left out.

It reads your game data to tell which megastructures it can keep and
what the others added to the planets, to tell which flags come from the
system's initializer, and to note which mods the system uses. If it
can't find Stellaris, it prints a warning, leaves the megastructures and
flags behind, and keeps the deposits and modifiers they added. The
frames and ruins of a ring world are megastructures, so they stay behind
too.

With `--file`, `add-system` also takes `--lane` and `--name`. Without
`--name`, the system keeps the name it had. The options that roll a
system, such as `--seed` and `--layout`, don't work with `--file`.

`add-system` prints a warning for each planet class, star class,
deposit, modifier, anomaly, archaeological site or megastructure type
that isn't in your game data, with the name of its mod if the file has
it. The system is still added, without those anomalies, sites and
megastructures. If it can't find Stellaris, it adds no archaeological
sites and no flags.

`--no-mods` and `--install <folder>` work with both commands.

## Edit files

Each edit file holds one change as JSON. `type` is the name of one of
the edits the app makes, and the other fields are its values. This file
moves system 123:

```json
{ "type": "MoveSystem", "system": 123, "x": -150, "y": 80 }
```

`sgf apply game.sav move.json` applies it. If you give several files,
they're applied in the order listed. A `Batch` holds a list of edits
under `ops` and applies them as one step.

`apply` reads your game data and enabled mods, and fills in what your file
leaves out, as the app does. `--no-mods` reads the base game only, and
`--install <folder>` points at Stellaris. If `apply` can't find Stellaris,
it prints a warning and applies each edit as the file gives it.

A value your file gives is kept, but the rules in a `SetBodyClass`'s `from`
and `to` always come from your game data. If you give a
`SetMegastructureType` its own `kinds`, give its `marks`, `from` and `to`
as well.

An edit that takes values from your game data has to come first in its
`Batch`, or stand in a file of its own.

`apply` saves in place with the same backup as the app, or writes
elsewhere with `-o <file>`. If an edit is refused, `apply` names the
file and the edit, and writes nothing.

`apply` also checks the
[links inside the save](../safety/issues.md#links-inside-the-save). It
lists the ones your edits left disagreeing and still writes the save. If
one of them can crash the game or break a wormhole, it writes nothing.

Some common edits:

| `type` | Fields |
| --- | --- |
| `MoveSystem` | `system`, `x`, `y` |
| `AddLane` | `a`, `b`, `bridge` (usually `false`) |
| `RemoveLane` | `a`, `b` |
| `IsolateSystem` | `system` |
| `RenameSystem` | `system`, `name` |

Every edit and its fields are in the `Op` enum in
`crates/sgf-core/src/ops/op.rs`.

`add-system --print-spec` prints a rolled system as JSON.
Put it under `spec` in an `AddSystemFromSpec` edit to add the system
after you change it.
