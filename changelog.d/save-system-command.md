### Added

- `sgf save-system` writes a system of a save to a file, and
  `sgf add-system --file` adds it to another save. The system keeps its
  stars, planets, moons, belts, names, deposits, modifiers, anomalies and
  archaeological sites. Its colonies, starbases, fleets and megastructures
  stay behind.

### Fixed

- A copied planet keeps the strength of its modifiers. One that was
  stronger or weaker than usual was pasted at its usual strength.
- You can paste a planet that has the same planetary feature twice.
