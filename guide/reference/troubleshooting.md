---
title: Troubleshooting
description: What to do when an edit goes missing, Save or Open warns you, the map looks plain, or you find a bug.
aliases: [troubleshooting, problem, problems, not working, broken, error, bug, crash, report, github issue, edits gone, changed on disk, overwrite, mod not enabled, playset, plain scenario, warning, plain stars, no art, restore, failed its check, not saved, access denied, read-only]
---
# Troubleshooting

## My edits are gone when I load the save

First check that you loaded the file you edited. If it's a cloud save,
Steam Cloud may have put the original back over your edited copy. Before
you play an edited cloud save, close Steam or turn off Steam Cloud for
Stellaris. See [Steam Cloud](../safety/steam-cloud.md).

## Save says the file changed on disk

Pick one of the dialog's three choices:

- "Save As…" saves your edits to another file and leaves the game's
  version alone.
- "Overwrite" saves over it. The game's newer version is kept beside it
  as a backup.
- "Cancel" writes nothing.

The file has changed on disk since you opened or last saved it, often
because Stellaris saved over it. You see this after choosing "Keep my
changes" when the file changed. You also see it when Galaxy Forge
couldn't tell whether the file changed, as can happen on a network
drive.

## Save says the new file failed its check

Galaxy Forge didn't save, and your file is as it was. Your edits are
still open. Undo the last edit and save again, then
[report a bug](#report-a-bug) and say which edit it was.

## Save says access is denied

The file may be read-only. In File Explorer, right-click the file,
select Properties and untick Read-only, then save again.

## Open warns that Paint a Galaxy isn't enabled

![The Open dialog warning that the Paint a Galaxy mod is installed but not enabled](../images/scenario/paint-mod-not-enabled.png)

Before you play the map, turn the mod on in your playset in the
launcher. If the mod isn't installed, subscribe to it on the Workshop
first. Continue opens the file anyway. The warning means the scenario is
for the Paint a Galaxy mod, and the mod isn't in your playset. See
[Export and play](../scenario/play.md#play-a-paint-a-galaxy-map).

## Open warns that a scenario isn't for Paint a Galaxy

![The Open dialog for a plain scenario, with the For the Paint a Galaxy mod checkbox ticked](../images/scenario/plain-scenario-warning.png)

Keep "For the Paint a Galaxy mod" ticked to edit the scenario for the
mod, which most maps need. Untick it only for a map that belongs to a
mod of your own. Open shows this warning when the scenario was written
without Paint a Galaxy. "Don't warn me again" stops the question. "Warn
on plain scenarios" in the Help menu turns it back on. See [Paint a Galaxy](../scenario/paint-a-galaxy.md).

## Stars look plain and names look wrong

Click the Game data button in the status bar, then "Load now", or
"Locate Stellaris…" to pick the game's folder. Galaxy Forge hasn't read
your Stellaris install. The button says "Game data off" or "Game data
unavailable".
See [Game data and mods](../start/game-data.md).

## Put the original save back

Each time Galaxy Forge saves, it keeps the file it replaces as a
backup. See
[Restore the original](../safety/saving.md#restore-the-original).

## The Issues tab warns about something

The Issues tab lists problems on the map, errors first. The
[Issues](../safety/issues.md) page explains each one, what it does in
game and how to fix it.

## Report a bug

Open an issue on
[GitHub](https://github.com/IanHeinrich/stellaris-galaxy-forge/issues)
and attach the save or scenario if you can. That makes the problem much
easier to reproduce. If you don't have a GitHub account, leave a comment
on the
[Workshop page](https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137)
instead.

These help me find the problem:

- The Galaxy Forge version, from the Help menu
- The Stellaris version and your operating system
- The mods in your playset
- What you did, what you expected and what happened instead
