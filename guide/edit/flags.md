---
title: Flags and precursor regions
description: Add and remove the flags events and mods check on the galaxy, systems, planets and empires, and move precursor regions.
aliases: [flag, flags, event flag, global flag, country flag, star flag, planet flag, add flag, remove flag, precursor region, precursor, game rule, mod switch, select by flag, bulk flags]
---
# Flags and precursor regions <Badge type="tip" text="Save" />

Events, anomalies and mods check flags to decide what can happen. A flag
can mark a system as a precursor's region, record that a story has already
happened, or switch a mod's game rule on.

## Edit flags

The Galaxy page, a system's page and a planet's page each have a Flags
section. On an empire's page it is called Script flags, and you click it to
open it. Clear the selection to see the Galaxy page, whose flags apply to
the whole galaxy.

Each row shows the flag's name and the date it was set. A flag that runs
out shows how many days it has left. Hover over a row to see what the
flag allows or blocks, and which event sets it.

- Click ✕ on a row to remove the flag.
- Click "Add flag…" to add one. Search by name, or pick a group such as
  Spawn markers or a mod's flags. The details on the right say what sets
  the flag. For a system's flag, they also say how many systems have it
  and mark them on a small map. The window stays open, so you can add
  several in a row.
- You can type any name. If nothing in your game uses it, the row says
  so.

Undo takes back an add or a removal. You can't yet add a flag that runs
out.

Some flags end in a number the game adds, such as `prospected_by16777222`.
Hover over one to see the flag it was made from.

## Move a precursor region

A system's page starts with Precursor regions: one checkbox for each
precursor whose region the save has, in the colour the
[Precursors layer](../map/layers.md#see-where-precursors-can-turn-up)
uses. Tick a precursor to put the system in its region, or untick it to
take the system out.

## Several systems or planets

With several systems selected, click "Precursors and flags" in the
Inspector to open Precursor regions and Flags. With several planets selected in the system
view, the Inspector shows Flags below Modifiers. See
[Edit several planets at once](../system/edit-several-planets.md).

Each flag that any of them has gets one row, which says how many have it.

- Click "Add to the other N" to give the flag to every one that lacks it.
- Click "Remove from N" to take it off every one that has it.
- Click "Add flag…" to give a new flag to every one that lacks it.

A precursor's checkbox is ticked when all the selected systems are in its
region, and partly ticked when some are. Click a partly ticked box to put
the rest in, and click again to take them all out.

Each of these changes is one step, so one Undo takes it back. A line under
the section says what the last change did.

## Systems with a flag

On a system's flag row, click Select to select every system in the galaxy
with that flag. With several systems selected, the button on each row is
"Select systems with this flag". It replaces the selection.

Next to each precursor's checkbox, click Select to select every system in
that precursor's region. You can then change all of them at once,
for example to move the region with the checkboxes under "Precursors and
flags".

## What needs game data

The flag rows, their dates and timers, and ✕ work without game data. Add
flag, the hover card and Precursor regions need game data from your
Stellaris install.
