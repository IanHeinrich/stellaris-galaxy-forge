---
title: Game data and mods
description: How Galaxy Forge reads your Stellaris install and enabled mods, and what to do when it can't find them.
aliases: [install folder, stellaris folder, locate stellaris, game path, mods, modded, playset, star art, localisation, names, game data off, game data unavailable, reload, unload, load at start, auto-reload, plain stars, before you start, setup, user folder, mods not found, moved mod folder, documents folder, save folder, mods and saves folder, language, translation, russian, chinese, spanish, german, french]
---
# Game data and mods <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Galaxy Forge reads star art, names, planet classes and initializers from
your Stellaris install and the mods in your playset. The app calls this
game data. Nothing from the game comes with Galaxy Forge. It reads game
data each time it starts, unless you turn off Load at start.

## Set it up the first time

The first time you start Galaxy Forge, a "Before you start" card asks
about game data. Leave "Load Stellaris game data" ticked and click
Continue. Galaxy Forge finds a Steam install by itself. Loading takes a
few seconds at each start.

If you installed Stellaris somewhere else, click "Change install…" and
pick the Stellaris folder.

## Point it at Stellaris

If the card says "Stellaris was not found", click "Locate Stellaris…"
and pick the folder the game is in, such as
`steamapps\common\Stellaris` in your Steam library.

Once a file is open, "Locate Stellaris…" is in the Game data panel too.

## Find your mods and saves

Stellaris keeps your mods, your playset and your saves in one folder,
apart from the install. It is usually
`Documents\Paradox Interactive\Stellaris`. If you moved it, for example
to another drive, and set the new place in the game's launcher settings,
Galaxy Forge finds it there. The card and the Game data panel then say
"from the game's launcher settings" after the folder.

If the Mods and saves row says "no mods found", click "Locate mods and
saves folder…". Pick the folder that holds your `mod` folder,
`dlc_load.json` or `save games` folder, or the `mod` folder itself.
Galaxy Forge remembers it, and the Open screen lists the saves in it.
To go back to the folder Galaxy Forge finds by itself, click "Use the
default folder".

## Check what it loaded

Click the Game data button, at the right end of the status bar, to open
the panel. The button shows the game version and how many mods Galaxy
Forge loaded, such as "Game data v4.5.1 · 0 mods".

![The Game data panel with the install folder, a chosen mods and saves folder, mods, Load at start, Reload, Unload, Locate Stellaris, Locate mods and saves folder and Use the default folder](../images/start/game-data-panel.png)

- Install shows the Stellaris folder it reads.
- Mods and saves shows the folder your mods, playset and saves are in.
  "Locate mods and saves folder…" picks another one.
- Mods lists the mods in the playset Stellaris last started with, in
  load order. A mod marked "missing" is in your playset but its files
  aren't on this machine.
- Diagnostics lists files it couldn't read, when there are any.
- Overrides counts the things that more than one mod or file defines.
  Click it to see which one the game uses for each.
- Load at start reads game data each time the app starts.
- Reload reads the install and your playset again. After you change
  your playset in the launcher, start Stellaris once with it, then click
  Reload.
- Unload clears game data from the app until you load it again. Your
  game files stay as they are.

## Language

Galaxy Forge shows names from the game, such as planets, stars and
megastructures, in the language Stellaris is set to. It reads the
language from Stellaris's settings when it loads game data. Without a
setting from Stellaris, it uses your system's language if Stellaris has
it, and English if not.

To pick another language, open the Help menu and click the Language
row. Game data loads again in the new language. The first row in the
list, such as "Same as Stellaris", goes back to the automatic choice.

Menus and messages follow the same language. Galaxy Forge is written in
English and translated by machine into the other nine languages Stellaris
has, so some lines will read oddly. To correct one, pick that language
and click "Correct the translation on GitHub" under the list.

The user guide is in English.

## Keep up with mod updates

While game data is loaded, Galaxy Forge watches the install and mod
folders. When a file in them changes, such as a mod update, it reloads
that part by itself. The panel says how many folders it is watching.

If files change too often, the status bar shows "Auto-reload paused".
Click Resume to start watching again.

## Work without game data

You can edit without game data. The button then says "Game data off", or
"Game data unavailable" when Galaxy Forge couldn't read the install. The
map shows plain stars and generated names. To read game data straight
away, click "Load now" in the panel or under the Open screen's list.

You need game data for:

- Adding systems, planets and moons.
- Changing a star's class or a planet's class and look.
- The initializer browser, and the Initializers and Scripts layers in a
  scenario.
- The Precursors layer.
- Sorting a scenario's systems in
  [Prepare for a new game](../scenario/prepare.md).
