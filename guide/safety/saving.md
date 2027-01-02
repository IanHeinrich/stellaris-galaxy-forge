---
title: Save, back up and restore
description: Save your edits, see the backups Galaxy Forge keeps, and put one of them back.
aliases: [save, save as, backup, backups, bak, restore, restore a backup, open a copy, open backup, look at a backup, preview a backup, restore this version, never delete, protect a backup, go back to an earlier version, original save, undo save, revert, overwrite, changed on disk, reload, edited in another editor, vs code, keep my changes, stellaris running, game running, broken link, save refused, save as a copy, links disagree]
---
# Save, back up and restore

Each time Galaxy Forge saves over a file, it keeps the file that was
there as a backup. The earliest backup is the file as it was before
Galaxy Forge first saved over it.

## Save your edits

Press <kbd>Ctrl</kbd>+<kbd>S</kbd> to save to the file you opened. To
save somewhere else, choose "Save as…"
(<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>). Only the parts you changed are rewritten. Everything
else is copied unchanged.

If the file has changed on disk since you opened or last saved it,
Galaxy Forge asks before overwriting it. See
[Save says the file changed on disk](../reference/troubleshooting.md#save-says-the-file-changed-on-disk).

If a save fails, the status bar says why until a save works. See
[The last save failed](../reference/troubleshooting.md#the-last-save-failed).

When you close a file with unsaved changes, open another one or close
Galaxy Forge, it asks whether to save your changes. "Save" writes them and
goes on. If that save fails, Galaxy Forge says why. The file then stays
open with your changes, as it does if you cancel a question it asks. "Don't save" loses them, and Cancel leaves
the file open.

When your edits cause [issues](issues.md), Save asks "Save this map?"
first and lists the first three. It doesn't ask about the ones the file already had. The first save
of a scenario made from a save asks about all of its issues.

"Save anyway" saves the map as it is. "View issues" opens the Issues tab
and pauses the save. The tab then shows its own "Save anyway" button.
Cancel writes nothing.

## When Save finds a broken link

Before Galaxy Forge replaces your save, it checks that the parts of the
edited save that name each other still agree, such as a colony and its
planet. Only links that your edits broke count. Problems the save already
had when you opened it never stop a save.

- "Save the edited version as a copy?" means the save could crash
  Stellaris or break a wormhole. Galaxy Forge doesn't write it, and your edits stay open.
  "Save as a copy" writes the edited save to another file, so you can send
  it with a bug report. Don't play the copy.
- "Save with links that disagree?" means the game may cope, or part of it may
  stop working. "Save anyway" writes the save and keeps a backup as usual.
  Galaxy Forge doesn't ask about the same links again until you open the
  save again.

Cancel writes nothing. Either way, the
[Issues tab](issues.md#links-inside-the-save) lists the links until the
next save.

Both are bugs in Galaxy Forge, so please
[report them](../reference/report-a-bug.md). To save
without them, undo your edits one at a time and save after each, until the
save goes through.

## Save while Stellaris is running

Stellaris can save over the file while it runs, and that undoes your
edits. When you save a save while Stellaris is running, Galaxy Forge
warns you first. Quit to the main menu or close Stellaris before you
play the edited save.

After "Save anyway", Galaxy Forge doesn't warn again until you close the
file or restart Stellaris. Cancel writes nothing. Scenarios get no
warning, because the game only reads them.

If Galaxy Forge can't check whether Stellaris is running, it says so and
asks before it saves. Close Stellaris if it is open, then click "Save
anyway". It asks in the same way when another check before saving fails.

## When the file changes on disk

Galaxy Forge notices when another program saves the file you have open,
such as your text editor or Stellaris. Its own saves don't count.

- A scenario with no unsaved changes reloads by itself. The map stays
  where it was, and the systems you selected stay selected if the file
  still has them. The status bar says "Reloaded my_galaxy.txt after it
  changed on disk."
- A scenario with unsaved changes shows a bar under the top bar.
  "Reload" reads the file again. Your unsaved changes and their undo
  history are lost. "Keep my changes" leaves your edits as they are.
  The status bar then shows "Changed on disk" until you save, and Save
  asks whether to overwrite the other version.
- A save always asks, with or without unsaved changes, because Stellaris
  may have saved over it. "Not now" leaves the save as you opened it.
- If the file was moved or deleted, the status bar says so. Save writes
  it again.

Galaxy Forge also checks the file when you switch back to its window.

## Find the backups

The backups sit beside the file, named `<name>.sav.bak-<date>-<time>`,
such as `2250.03.14.sav.bak-20261008-143205`. A scenario's backups
follow the same rule, with `.txt` in place of `.sav`. You can open a
file with a backup's name, but you have to save it under another name.

- A backup is made whenever a save replaces a file. That includes
  "Save as…" over an existing file, and "Overwrite" when the game
  changed the file.
- A save that changes nothing writes nothing and makes no backup.
- Up to eight backups are kept per file: the earliest, the three newest
  and four spread across the rest.
- The earliest is never removed to make room. It stays until you move
  or delete it.

### Keep one from being deleted

To protect a backup, tick "Never delete" on it in the
[list on the Open screen](#restore-a-backup). Saving then never deletes
it. It doesn't count towards the eight, and you can restore it like any
other. Galaxy Forge adds `-kept` to the end of its file name.

If you untick the box, a later save can delete the backup. To delete a
protected one yourself, remove the file from its folder.

The backup marked Original or Earliest has no box, because saving never
deletes it. If you protected it before it became the earliest, it keeps
its box until you untick it.

## Restore a backup

1. With the file open, choose File → "Backups…". For any other file,
   choose File → Open… and select the file. The backups are at the bottom
   of the details on the right. In a narrow window, click Details to see
   them. For a file that didn't open, click "Show backups" on the Open
   screen.
2. Find the version you want. Each backup shows when it was replaced, the
   in-game date it holds, and the edits you saved over it. Click
   "2 edits" to see every one of them.
3. Click "Restore…" under it, and Restore to confirm.

![Two backups of a save, the newer one with its "Never delete" box and the older one marked Original with its two edits listed](../images/safety/backups.png)

The file you restored over becomes a backup itself, so you can restore it
again. If the file is open with unsaved changes, Galaxy Forge asks
whether to save them first. Undo starts again from the restored file.

If Stellaris is running, quit to the main menu or close it before you
play the restored save. Stellaris can save over the file while it runs.
If Galaxy Forge can't check whether Stellaris is running, the question
before the restore says so.

- "Edits not recorded" means Galaxy Forge has no list of edits for that
  backup, because an older version, another computer or the
  [command line](../reference/command-line.md#restore-a-backup) made it, or
  its list was too old to keep. You can still restore it.
- "Can't be read" means the backup is damaged. Galaxy Forge doesn't
  restore it.
- If you deleted or moved the open file, File → "Backups…" still lists
  its backups, and restoring one puts the file back.

You can also [restore a backup from the command line](../reference/command-line.md#restore-a-backup).

### Open a copy first

To look at a backup on the map before restoring it, click "Open a copy"
under it. If the open file has unsaved changes, Galaxy Forge asks before
it closes that file.

A bar under the top bar says which version the copy is.

- To go back to this version, click "Restore this version…", and Restore
  to confirm. The restored file then opens. The button is there only while
  the copy has no edits, so undo any you made.
- To keep the copy as a file of its own, press
  <kbd>Ctrl</kbd>+<kbd>S</kbd> and choose where it goes. Galaxy Forge
  suggests a name such as `2250.03.14 restored.sav`, beside the original.
- To leave without saving, click "Close copy".

Editing or saving the copy never changes the backup.

### Restore the original

The backup marked Original is the file as it was before Galaxy Forge
first saved over it. Restore it as you would any other. A backup marked
Earliest is the oldest one left, when the original has been removed. If
you deleted older backups yourself, the oldest one left can say Original
when its edits were not recorded.
