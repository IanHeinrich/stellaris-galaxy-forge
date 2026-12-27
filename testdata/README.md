# Test data

The sample files the tests run on. The `.sav` files are stored with
git-lfs, so run `git lfs install` once after cloning.

## Saves

- `4.4-early.sav`: Stellaris 4.4, early game.
- `4.5-day-one.sav`: Stellaris 4.5.0, day one. The player empire has
  Independent Map Color on.
- `4.6-day-one.sav`: Stellaris 4.6.0, day one, with Willpower. Three
  planets have a megastructure, in 4.6's list form.
- `4.5-late.sav`: Stellaris 4.5.0, the year 2420, with no `player` block, so
  no empire is the player's. It has 176 colonies on planets where the day-one
  save has 31, 616 megastructures (452 hyper relays among them), 3354 fleets,
  a war and two federations. One planet keeps the id of a colony that is gone.
- `4.6-late.sav`: Stellaris 4.6.2, the year 2300, from a new game
  fast-forwarded with the console, so nobody played it. It has 69 colonies on
  planets where the day-one save has 21, 87 megastructures (52 hyper relays
  among them), 2247 fleets, 39 waystations and a federation. One planet keeps
  the id of a colony that is gone.
- `3.4.sav`: Stellaris 3.4.5, for lane edits on the brace shape 3.4 to
  3.9 write.
- `issues.sav` and `issues.paint.txt` are built to raise as many findings
  as one file can, so every kind the Issues tab shows has a real example
  behind it. `crates/sgf-core/tests/issues.rs` asserts what each of them
  raises and says how the two were made.

Personal saves are only committed with their owner's agreement. Larger
local saves are found through `SGF_CORPUS_DIR` (see
[docs/maintaining.md](../docs/maintaining.md)).

### Adding a save

`crates/sgf-core/tests/sample_counts.rs` has a column for each save above
except `issues.sav`, and fails for a save without one. The numbers come
from a script that shares no code with the editor, because a reader that
finds nothing in a new version would otherwise agree with itself.

1. Put the save in `testdata/` and count it with the others:
   `python scripts/sample_counts.py testdata/[0-9]*.sav`.
2. Compare its column with the last version's. Look up every row that fell
   to 0 in the save's text: `sgf shape <save> --diff <other>` lists the keys
   that moved. If the list moved, the script needs the new place, and
   probably the reader does too.
3. Check one colony, one fleet and one leader against the game's own
   windows.
4. Paste the column into the test and commit it with the save.

When the test fails, look in the save's text before changing a number. A
list we can't read yet is written as `0 of 37`, what we read and what the
save has. Whoever mends the reader writes the 37 alone.

## Scenarios

- `4.4-early.scenario.txt` and `4.4-early.paint.txt` are the 4.4 save's
  galaxy exported as a plain scenario and for Paint a Galaxy.
- `paint_a_galaxy.txt` is a scenario as the Paint a Galaxy mod writes one.
- `scenario_grammar.txt` holds every statement shape the scenario grammar
  allows.

## Other fixtures

- `mura.json` and `dorellion.json` are add-system specs, one system each,
  that the core and CLI tests add to the sample saves.
- `saved-system-1.json` is a made-up system in the first format of a saved
  system's file, which every later version has to open. Leave it as it is.
- `orbit_rules.json` holds the system layout cases the core and the app
  both run (`crates/sgf-core/tests/orbit_rules.rs` and
  `app/src/lib/details/orbitReach.test.ts`), so the two copies of those
  rules agree.

