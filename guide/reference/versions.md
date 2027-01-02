---
title: Supported game versions
description: Which Stellaris versions Galaxy Forge works with, which edits need a newer save, and what to expect after a game update.
aliases: [game version, stellaris version, supported versions, compatibility, compatible, 4.4, 4.5, 4.6, 3.10, 3.14, 3.x, older version, old save, patch, game update, dlc, tested, turned off, disabled, greyed out, grayed out]
---
# Supported game versions

Galaxy Forge works with saves and scenarios from Stellaris 4.0 through
4.6, the current version. A few edits need a newer save, and hyperlane
editing also works on some older ones.

## Which edits work on which saves

| What | Works on |
| --- | --- |
| Galaxy map edits: moving systems, hyperlanes, nebulae | 4.x saves |
| Hyperlane edits | 3.4 to 3.9 saves |
| System view, planet, empire and wormhole edits | 4.x saves |
| Megastructures: add, move, delete | 4.x saves |
| Game setup: difficulty, crisis, years | saves from 4.6 or later, older ones untested |
| The save's date | saves from 4.6 or later, older ones untested |
| Fleets: move, delete | saves from 4.6 or later, other 4.x saves untested |
| Surveying planets, revealing systems | saves from 4.6 or later, older ones untested |
| Diplomacy: wars, truces, subjects, federations | saves from 4.6 or later, older ones untested |
| Pre-FTL civilisations: age, removal | saves from 4.6 or later, older ones untested |
| Empire border and fill colours | saves from 4.5 or later |
| Deleting a system the save already had | saves from 4.6 or later |
| Scenarios, with their ruins, ambient objects and system modifiers | 4.x |

Ironman saves work too.

You can also change the game setup of a save from before 4.6, but I
haven't tested that in the game.

## Edit a save from before 4.0

A notice says so when you open a save from before version 4.0 of the game.
You can edit the map, but colonies, rings and some details of planets and
fleets aren't shown.

Hyperlane editing also works on saves from 3.4 through 3.9. Adding
systems and planets, copying planets, editing anomalies and removing
pre-FTL civilisations need a 4.x save, and Galaxy Forge refuses them on
an older one. So do the pre-FTL ages that add blockers to the planet, which
are Machine Age and later in the base game.

I haven't tested saves from 3.10 to 3.14. They're laid out like 4.x
saves, but they're still 3.x saves, so the edits that need 4.x are
refused on them too.

## After a game update

Adding systems and editing stars, planets, colonies, empires and
wormholes are the edits most likely to need a fix after an update. They
go deeper into the save. Moving systems and editing nebulae touch parts
of the save that rarely change between versions.

If the art or names from your install stop working, the map falls back
to plain stars and generated names. Anything Galaxy Forge doesn't
understand is copied through as it was.

## An edit is turned off

A message that says "Turned off for Stellaris 4.7" means the edit you
tried is known to go wrong in that version, or that nobody has checked it
there yet. Galaxy Forge refuses the edit so that it can't damage your
save. Undo and redo still work, also for a turned-off edit you made
earlier.

When you open a file, a notice says how many edits are off. "See which"
lists them, and "See the problem" opens the bug report for an edit that
has one. Nothing in the app turns an edit back on, but you can wait or
update:

- Most edits come back by themselves once they've been checked or the
  problem is gone. That needs "Check for updates at start" in the Help
  menu to be ticked.
- If the message says to update Galaxy Forge, [update the
  app](../start/install-and-update.md#update-the-app).

A warning such as "This edit may not work properly in Stellaris 4.7" shows
the first time you make a doubtful edit. The edit is made, and you can
undo it.

The notice "Galaxy Forge hasn't been checked with Stellaris 4.7 yet" means
your game is newer than any version I've tested, but your edits may still
work.

If you made an edit before it was turned off, Save asks before it writes
the edit to your file. Pick Cancel and undo the edit to leave it out.

## Galaxy Forge doesn't recognise parts of a save

This notice means the save isn't written the way Galaxy Forge expects. A
game update can cause it, and so can a mod or another save editor. You can
still edit and save. An edit may miss something, so check it in the game
before you play on. [The backup](../safety/saving.md#find-the-backups) holds the save as it
was.

"Report a bug" in the notice helps me add support. The report lists
the parts Galaxy Forge didn't recognise. See
[Report a bug](report-a-bug.md).

## Use mods

Galaxy Forge reads the mods in your playset, so modded systems show with
their own names and art. See [Game data and mods](../start/game-data.md).
Load an edited save with the DLC and mods it was made with. See
[Go back to your campaign](../safety/back-to-campaign.md).
