### Fixed

- When an empire's resources, leaders, government or species can't be read,
  its page says why and has a "Try again" button. Those parts used to be
  missing from the page. A planet's page does the same, and so
  does the class you pick on a scenario planet's page.
- A link to a planet that can't be read, or that isn't there any more, opens
  its page, which says why. It used to do nothing.
- A link to something you deleted says it isn't there. It used to show the old
  page, then close it.
- An open page no longer goes blank while you change the language or reload
  game data, and the path above it changes language too. The names on it stay
  readable until the new ones are here, and a scenario planet's page stays
  open.
- In the initializer list, typing a name and pressing Enter picks the first
  initializer found. It used to pick "Random (no initializer)", which took
  the system's initializer away.
- If game data reloads while you choose an initializer for a system, your
  choice stays highlighted. The list used to jump to "Random (no
  initializer)", so "Assign" took the system's initializer away.
- A megastructure's page follows a change of its type, with undo and redo.
- The "Type" list of a megastructure words every stage the same way. It could
  say "Stage 1 of 3: Stage 1" or "Stage 2 of 6: (stage 1)".
- If game data reloads while you add an ambient object and the one you picked
  is gone, nothing is picked. "Add" used to place the first one in the list.
- "Pin" in the window of special systems is off while the search finds
  nothing. It used to pin a system the list didn't show.
