---
title: Troubleshooting
description: What to do when an edit goes missing, Save or Open warns you, the map looks plain, or you find a bug.
aliases: [troubleshooting, problem, problems, not working, broken, error, bug, crash, report, edits gone, changed on disk, overwrite, mod not enabled, playset, plain scenario, warning, plain stars, no art, restore, failed its check, not saved, save failed, won't open, couldn't open, damaged save, corrupt save, access denied, read-only]
---
# Troubleshooting

## My edits are gone when I load the save

First check that you loaded the file you edited. If it's a cloud save,
Steam Cloud may have put the original back over your edited copy. Before
you play an edited cloud save, close Steam or turn off Steam Cloud for
Stellaris. See [Steam Cloud](../safety/steam-cloud.md).

## A save or scenario won't open

The Open screen says "Couldn't open", with the file's name and the
reason. The save may be damaged or corrupt, or the file moved or deleted. A save
with only one damaged part usually opens. See
[Part of the save is damaged](../safety/issues.md#part-of-the-save-is-damaged).

If the file has backups, click "Show backups" beside the message. Then
click "Restore…" under the version you want, or "Open a copy" to look at
it first. See [Restore a backup](../safety/saving.md#restore-a-backup).

If there is no "Show backups" button, the file has no backup that can be
read. For a save, try an earlier one from the same campaign.

## Save says the file changed on disk

Pick one of the dialog's three choices:

- "Cancel" writes nothing.
- "Save as…" saves your edits to another file and leaves the game's
  version alone.
- "Overwrite" saves over it. The game's newer version is kept beside it
  as a backup.

The file has changed on disk since you opened or last saved it, often
because Stellaris saved over it. You see this after choosing "Keep my
changes" when the file changed. You also see it when the file changes
while Galaxy Forge is saving.

## Save says the new file failed its check

Galaxy Forge didn't save, and your file is as it was. Your edits are
still open. Undo the last edit and save again, then
[report a bug](report-a-bug.md) and say which edit it was.

## The last save failed

The status bar says "The last save failed" and why. The message stays
until a save works, even if you go on editing. Your edits are still open,
so fix the cause and save again, or choose "Save as…" to save somewhere
else.

## Save says access is denied

Windows didn't let Galaxy Forge replace the file. Your file is as it was
and your edits are still open. Choose File → "Save as…" and pick another
folder.

Save can also stop for one of these reasons. Fix it and save again:

- The file is read-only. In File Explorer, right-click the file, select
  Properties and untick Read-only.
- Another program is using the file. Close that program.
- The disk is full. Free some space on that drive.
- The folder is missing. Put it back, or use "Save as…".

## Open warns that Paint a Galaxy isn't enabled

![The Open dialog warning that the Paint a Galaxy mod is installed but not enabled](../images/scenario/paint-mod-not-enabled.png)

Before you play the map, turn the mod on in your playset in the
launcher. If the mod isn't installed, subscribe to it on the Workshop
first. Open opens the file anyway. The warning means the scenario is
for the Paint a Galaxy mod, and the mod isn't in your playset. See
[Export and play](../scenario/play.md#play-a-paint-a-galaxy-map).

## Open warns that a scenario isn't for Paint a Galaxy

![The question for a plain scenario, with Open as it is and Open for the mod](../images/scenario/plain-scenario-warning.png)

Click "Open for the mod" to edit the scenario for Paint a Galaxy, which
most maps need. Click "Open as it is" only for a map that belongs to a
mod of your own. Open shows this warning for a plain scenario, one that
was written without Paint a Galaxy.

"Don't warn me again" stops the question, and such scenarios then open as
they are. "Warn on plain scenarios" in the Help menu turns it back on. See
[Paint a Galaxy](../scenario/paint-a-galaxy.md).

## Stars look plain and names look wrong

Click the Game data button in the status bar, then "Load now", or
"Locate Stellaris…" to pick the game's folder. Galaxy Forge hasn't read
your Stellaris install. The button says "Game data off" or "Game data
unavailable".
See [Game data and mods](../start/game-data.md).

## A list couldn't be read

Click "Try again" beside the message. If it comes back, click the Game
data button in the status bar and then Reload.

## Put the original save back

Each time Galaxy Forge saves, it keeps the file it replaces as a
backup. See
[Restore the original](../safety/saving.md#restore-the-original).

## The Issues tab warns about something

The Issues tab lists problems on the map, errors first. The
[Issues](../safety/issues.md) page explains each one, what it does in
game and how to fix it.

## A part of Galaxy Forge stopped working

Click "Try again" where the message is. The rest of the window still
works, so you can save. If the message comes back, click "Report a bug".

"Galaxy Forge hit a problem" means something went wrong and the app
carried on. If the message says your last change may be incomplete, save
a copy with "Save as…" in the File menu and keep the original file.
Save asks before it writes over that file.

## Report a bug

Choose "Report a bug" in the Help menu. [Report a bug](report-a-bug.md)
says what is sent and who sees it.
