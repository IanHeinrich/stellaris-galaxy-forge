---
title: Initializers
description: Choose what a scenario system spawns, see an example of it, filter the list, and open its script in your editor.
aliases: [initializer, initialiser, solar system initializer, custom spawn system, system layout, shift i, browser, usage, mod filter, example system, shuffle, set as default, pin, open in editor, vs code, notepad++, sublime text, edit script, text editor]
---
# Initializers <Badge type="info" text="Scenario" />

An initializer is a definition, from the game or a mod, of what a
system spawns: its star, its planets and anything else the game places
there.

## Choose a system's initializer

Select one or more systems and press <kbd>Shift</kbd>+<kbd>I</kbd>, or
right-click a system and select "Set initializer…". The initializer
browser starts at the one in use, or with nothing picked where the
systems you selected differ. With several systems selected, the
Scripts block under "Set for all" in the Inspector has it too.

1. Pick a group on the left, or type in the search box.
2. Click a row to see an example of the system. The game rolls its own
   when it creates the galaxy, so numbers and planets can differ. Where
   they can, Shuffle shows another example.
3. Press "Use this system" or <kbd>Enter</kbd>, or double-click the row.
   <kbd>Shift</kbd>+<kbd>Enter</kbd> does the same and keeps the browser
   up for the next one.

<Annotated :marks="[
  { n: 1, box: [173, 10, 668, 37], label: 'Search' },
  { n: 2, box: [2, 62, 182, 662], label: 'Groups' },
  { n: 3, box: [188, 62, 344, 662], label: 'Systems, with their star, planets and how many are on this map' },
  { n: 4, box: [546, 66, 360, 602], label: 'An example of the system, and what its initializer places' },
  { n: 5, box: [518, 735, 388, 30], label: 'Set as default, Shuffle, Pin and Use this system' }
]">

![The initializer browser, with groups on the left, the list of systems, and an example of basic_init_02 on the right](../images/scenario/initializer-browser.png)

</Annotated>

Under the example are the resources and empires the initializer places,
how many systems on this map use it, its script name and where that is
defined. Click the count of planets and asteroids to list each body it places,
moons included.

"Random system" is first in the list. It leaves the choice to the game.
Systems from mods are under "From mods", with a group for each mod.

"Set as default" puts the initializer first in the menu when you
right-click empty space. Click "Clear default" to take it out again. Pin,
or <kbd>Ctrl</kbd>+<kbd>D</kbd>, adds a row to the Pinned group. The ones
you used last are under Recent.

To add a new system from an initializer, see
[Add a system to a scenario](../edit/add-systems.md#add-a-system-to-a-scenario).
The [system view](../system/system-view.md#see-how-a-scenario-system-rolls)
shows what a system's initializer places, with an example roll where it
leaves things to chance.

## Filter the list

Type words to filter the list by name, planet, script name, file, star,
usage or flag. A system shows only when it matches every word. Capitals,
accents and apostrophes make no difference. Use these prefixes to search
one field:

| Filter | Matches |
| --- | --- |
| `usage:` | The initializer's usage, as its file writes it |
| `mod:` | The mod's name, or the file the initializer is in |
| `class:` | The star class, as the file writes it or the game names it |
| `flag:` | The initializer's flags |
| `planets:>5` | Systems that can have more than 5 planets. `planets:<5` and `planets:5` work too. |

The [Initializer keys layer](../map/layers.md#every-layer) shows each
system's initializer on the map.

## Open a script in your editor

To edit a script, click Open file to open it in your own editor at the
line you're reading. Galaxy Forge shows script text but doesn't change
it. The Open file button is in the Initializer section, beside each
script on the Scripts tab, on the Source tab, on a body's page and in
the header of each script snippet. Where a value comes from a variable
or an inline script, click its name to open the file where it's set.

The first time you click it, Galaxy Forge asks which editor to use. It
lists the editors it finds on your computer: VS Code, VSCodium,
Notepad++, Sublime Text, JetBrains IDEs and Kate. "System default" opens
the file in the program your computer opens `.txt` files with. For
"Other…", click Browse… to pick the program, then type its arguments,
where `{file}` is the file and `{line}` the line.

With "Remember my choice" ticked, later files open straight away, and the
button names the editor, such as "Open in VS Code". Untick it to choose
each time. To change the editor or forget it, open the Help menu and
select "Change editor…" or "Forget editor".

Copy a file of the game or of a Workshop mod into a mod of your own
before you edit it. Those files open too, but Steam replaces them when
the game or the mod updates, and your changes are lost. The chooser and
the status bar say so each time you open one.

Save the scenario first to open its own file at the line. With unsaved
edits, the file on disk doesn't match what you see, so it opens at the
top.

If the editor doesn't start, the file opens in the system default
instead, and the status bar says so.
