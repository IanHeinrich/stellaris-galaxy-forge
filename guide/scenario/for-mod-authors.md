---
title: For mod authors
description: Rework a hand-written scenario in your mod on the map, beside your text editor and git, and see what Galaxy Forge leaves alone.
aliases: [mod author, modder, modding, total conversion, overhaul, map mod, setup_scenarios, hand-made map, hand-written, text editor, cwtools, git, version control, diff, comments, formatting, key order, plain scenario, without paint a galaxy, prune, big map]
---
# For mod authors <Badge type="info" text="Scenario" />

This page is for authors of total conversions and map mods who write
`map/setup_scenarios/*.txt` by hand. Open your mod's scenario in Galaxy
Forge to move, add and delete systems, rework hyperlanes and assign
initializers on the map. Write initializers in your text editor as before.

## Your comments and formatting stay

Galaxy Forge rewrites only the lines your edits touch. Every other byte
of the file is copied as it was.

- Comments, blank lines, key order and formatting stay as you wrote them.
- Keys Galaxy Forge doesn't know stay too.
- Opening and saving with no edits writes the same bytes. A test checks
  this on a set of real scenarios.
- A new line copies the indentation of the lines around it.
- Undo and redo put back the exact bytes.

After a save, `git diff` shows only the lines your edits touched.

![A diff after moving two systems in Galaxy Forge: only their two position lines changed, and the comments around them are as written](../images/scenario/mod-author-diff.png)

## Edit a plain scenario without Paint a Galaxy

If you open a scenario that isn't written for Paint a Galaxy, Galaxy Forge
asks whether to edit it for the
[Paint a Galaxy mod](paint-a-galaxy.md). For your own mod, answer no:

![The Open dialog for a plain scenario with For the Paint a Galaxy mod unticked, and the warning that shows under it](../images/scenario/plain-scenario-unticked.png)

1. On the Open screen, click "Browse…" and pick the scenario in your
   mod's folder or git checkout.
2. Untick "For the Paint a Galaxy mod". The warning under the box
   says to go on only for a mod of your own that handles homeworlds,
   marauders and fallen empires.
3. To skip the question next time, tick "Don't warn me again".
4. Click Continue.

Galaxy Forge remembers the box on this computer, for new scenarios too.
With the box unticked, your edits are written as a plain scenario that
doesn't need Paint a Galaxy.

With the box ticked, opening and saving still write nothing on their
own. Your edits are written for Paint a Galaxy instead. For example, a
new system with a spawn weight gets the mod's spawn script.

A bar under the top bar suggests saving the map into Paint a Galaxy.
Click "Not for me" to hide it for good.

A file that Galaxy Forge or Paint a Galaxy didn't make gets no
`# created by` line from a save.

## Work beside your text editor

You can have the scenario open in Galaxy Forge and in your text editor
at the same time. [Save, back up and restore](../safety/saving.md#when-the-file-changes-on-disk)
has the details.

- After you save in your text editor, a scenario with no unsaved edits
  in Galaxy Forge reloads by itself.
- With unsaved edits, a bar offers "Reload" and "Keep my changes".

  ![The bar that says the scenario changed on disk, with Reload and Keep my changes](../images/scenario/changed-on-disk-bar.png)

- Save asks before it writes over a file that changed on disk.
  "Overwrite" backs up the other version first.
- Rows on the Scripts tab and spawn rows open the scenario in your
  text editor at their line. While you have unsaved edits, it opens at
  the top.
  [Open a script in your editor](initializers.md#open-a-script-in-your-editor)
  says how to pick the editor.

Add `*.bak-*` to your `.gitignore`. Each save leaves a backup beside the
file, named `<name>.txt.bak-<date>-<time>`, and up to eight are kept. In
a git checkout they land in `map/setup_scenarios`. Galaxy Forge's own
Open list skips them.

## Rework a big map

![A pending circle of 23 gold systems joined by lanes in the empty core of a scenario](../images/edit/shape-pending.png)

- [Delete systems](../edit/add-systems.md#delete-systems): select
  them and press <kbd>Delete</kbd>.
- Clear an area with the
  [Erase brush](../edit/brushes.md#paint-and-erase-systems) or by
  [erasing with a shape](../edit/shapes.md#erase-with-a-shape).
- Fill an area with the Paint brush, [shapes](../edit/shapes.md) and
  [symmetry](../edit/brushes.md#use-symmetry).
- [Rotate a selection](../edit/select-and-move.md#rotate-a-selection)
  or [swap two systems](../edit/select-and-move.md#swap-two-systems).
- Link a selection with "Link every pair" or "Link nearby", or cut it
  loose with "Isolate them". See
  [Link or cut several systems at once](../edit/hyperlanes.md#link-or-cut-several-systems-at-once).
- [Join a split galaxy](../edit/hyperlanes.md#join-a-split-galaxy) with
  the shortest lanes that cross no others.
- Mark lanes the game must never generate with
  ["Cut and prevent"](../edit/hyperlanes.md#prevent-a-lane).
- [Assign one initializer](initializers.md#choose-a-systems-initializer)
  to every selected system.
- Type an initializer's key into [search](../map/search.md) to find the
  systems that use it. The
  [Initializer keys layer](../map/layers.md#every-layer) shows each
  system's initializer on the map.

## Initializers from your mod

Galaxy Forge reads initializers from the game and from the mods enabled
in your launcher playset. It doesn't read the mod your scenario is in
unless that mod is enabled. Enable it, start Stellaris once with the
playset, then click Reload in the
[Game data panel](../start/game-data.md#check-what-it-loaded).

- A mod whose descriptor's `path` points at a git checkout outside the
  `mod` folder is read from there.
- A file of the same name, or `replace_path`, replaces the game's file.
- An initializer defined twice resolves to the first one read, as in
  the game.
- An initializer Galaxy Forge hasn't read shows "(not in your game
  data)" beside its name in the Inspector's Initializer section.

## Check the map before you commit

The [Issues tab](../safety/issues.md) lists lanes to missing systems,
lanes written at one end only, duplicate lanes, isolated systems, a
split galaxy, systems far outside the galaxy edge and more.

The [command line](../reference/command-line.md) tool works on
scenarios too. `sgf validate my_map.txt` prints every issue and exits
with 1 if one is an error. `apply`, `prepare`, `nebula`,
`new-scenario` and `export-scenario` also take scenarios. `inspect`,
`shape` and `roundtrip` read saves only.

## Limits

Galaxy Forge doesn't edit initializers yet. It opens each one in your
text editor at its line.

Galaxy Forge doesn't fully read these yet:

- If the file uses `coordinate_transform`, the map shows each system
  where the file puts it, before the transform. Moving a system writes
  a plain position.
- If a position or a nebula's radius uses an `@variable`, define it in
  the same file, above the system or nebula. Galaxy Forge doesn't read
  `common/scripted_variables` here, so it reads such a value as 0 and
  lists it on the Issues tab. Moving a system replaces the variable with a number.
- If a position is a `min`/`max` range, the system shows halfway between
  the two. Moving it replaces the range with a single position.
- `remove_hyperlane` lines are ignored.

The [Issues tab](../safety/issues.md) doesn't check for two systems with
the same id, or for initializer names that don't exist. CWTools or the
game's error log catches those.

Other limits:

- You can't jump from a system on the map to its line in the file.
- New scenarios, and files made by Galaxy Forge or Paint a Galaxy,
  start with a `# created by` comment. You can't turn it off.
- Work on your own copy, not in a Steam Workshop folder. Galaxy Forge
  lets you save there, but Steam overwrites those files whenever the
  mod updates.

## What's planned

The [Roadmap](../reference/roadmap.md) has the next scenario work, such
as initializer editing and galaxies that don't need Paint a Galaxy.

## Report a problem

If a save changes lines you didn't edit, that's a bug.
[Report it](../reference/troubleshooting.md#report-a-bug) with the
scenario, or the smallest part of it that shows the problem.
