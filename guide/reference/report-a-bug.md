---
title: Report a bug
description: Send a bug report from inside Galaxy Forge without an account, and read what is sent and who sees it.
aliases: [bug, bugs, bug report, report, report a problem, github issue, feedback, contact, crash, log, privacy]
---
# Report a bug

Tell me about a bug or a problem from inside Galaxy Forge. You don't need
an account.

<p class="download">
  <VPButton tag="a" size="big" theme="brand" text="Open the report in Galaxy Forge" href="galaxyforge://report-a-bug" target="_self" />
</p>

Your browser may ask if it can open Galaxy Forge. If Galaxy Forge is
already open, the report opens there, so your save can go with it. The
button sends nothing.

If nothing happens, open Galaxy Forge yourself and choose "Report a bug"
in the Help menu. The button doesn't work with the no-install version on
Windows or the AppImage on Linux. If the Help menu has no "Report a bug",
[update Galaxy Forge](../start/install-and-update.md#update-the-app)
first.

## Fill in the report

1. Say what went wrong and what you did just before.
2. Pick "In Galaxy Forge", or "In Stellaris afterwards" if you only saw
   the bug in the game.
3. Leave your email, Reddit or Steam name if you'd like an answer.
4. Untick any file you don't want to send, then click "Send".

You then get a report number, like GF-ACDEFG. Quote it if you write to me
about the bug.

If your browser opens a page with a check, finish it there. The report is
sent after that.

## Post the report yourself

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

## What the report contains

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

## Who sees your report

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
