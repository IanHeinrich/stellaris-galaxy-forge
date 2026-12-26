### Fixed

- In the initializer list, typing a name and pressing Enter picks the first
  initializer found. It used to pick "Random (no initializer)", which took
  the system's initializer away.
- A list never moves your choice while game data reloads, so "Assign", "Add"
  and "Pin" only act on a row you picked.
- An open page no longer goes blank while you change the language or reload
  game data.
- When part of an empire's page can't be read, such as its leaders or its
  species, the page says why and has a "Try again" button. That part used to
  be missing.
- A link to something you deleted opens its page, which says it isn't there.
- A megastructure's page follows a change of its type, with undo and redo.
- The "Type" list of a megastructure words every stage the same way. It could
  say "Stage 1 of 3: Stage 1".
- "Add ambient object" closes when you open another file. It used to stay open
  over it.
- The arrow keys and Escape keep working in "Add ambient object" while game
  data reloads.
- The list of "Supported shapes" no longer shrinks and grows back while game
  data reloads.
