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

## A part of Galaxy Forge stopped working

Click "Try again" where the message is. The rest of the window still
works, so you can save. If the message comes back, click "Report a bug".

"Galaxy Forge hit a problem" means something went wrong and the app
carried on. If the message says your last change may be incomplete, save
a copy with "Save as…" in the File menu and keep the original file.
Save asks before it writes over that file.

## Report a bug

Tell me about a bug or a problem from inside Galaxy Forge. You don't need
an account.

1. Choose "Report a bug" in the Help menu.
2. Say what went wrong and what you did just before.
3. Pick "In Galaxy Forge", or "In Stellaris afterwards" if you only saw
   the bug in the game.
4. Leave your email, Reddit or Steam name if you'd like an answer.
5. Untick any file you don't want to send, then click "Send".

You then get a report number, like GF-ACDEFG. Quote it if you write to me
about the bug.

If your browser opens a page with a check, finish it there. The report is
sent after that.

### Post the report yourself

If sending fails, or you'd rather post in public, use the buttons at the
bottom of the same window:

- "Copy and open Steam" copies the report and opens the
  [bug reports](https://steamcommunity.com/workshop/filedetails/discussion/3805578137/362140865547843122/)
  on the Workshop page. Paste it into a reply.
- "Copy and open GitHub" copies the report and opens a new issue to paste
  it into. You need a GitHub account.

The copy has what you typed, but not how to reach you. On GitHub you can
also attach the save or scenario and the two newest log files. "Open log
folder" shows where the logs are.

If the app won't start, write in the bug reports on the Workshop page.

### What the report contains

Click "Always sent: your versions, your mods and the end of the log" to
read the report before you send it. It lists the versions of Galaxy Forge,
Stellaris and your operating system, your mods and the last lines of the
log. The log lists the files you opened and saved, your edits and any
errors. Names from your save, such as systems, empires and leaders, can
appear in it.

These files go with the report unless you untick them:

- The two newest log files. Each start of Galaxy Forge begins a new one.
- The save or scenario you have open, as it was last saved. Save first if
  the bug is in an edit you haven't saved.
- The backup from before your edits, if you've saved them.
- Stellaris's error log, if you saw the bug in Stellaris.

If the files are too large together, the backup is left out first and then
the save. Galaxy Forge tells you which file wasn't sent.

### Who sees your report

Galaxy Forge sends nothing until you press "Send". Only I can see what you
send.

- The files and your contact detail go to a server of mine and are deleted
  after 90 days.
- What you typed and the report go into a private list on GitHub too. They
  stay there until the bug is dealt with or you ask me to delete them.

To have all of it deleted sooner, quote your report number in a
[GitHub issue](https://github.com/IanHeinrich/stellaris-galaxy-forge/issues)
or a comment on the
[Workshop page](https://steamcommunity.com/sharedfiles/filedetails/?id=3805578137).

If a check opens in your browser, it comes from Cloudflare, which tells
people from robots.
