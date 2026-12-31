### Changed

- Arrange puts systems joined by hyperlanes near each other, so fewer lanes
  cross, and keeps each empire's territory in one piece where it can. To send
  each system to the nearest free point as before, untick "Keep linked systems
  and empires together" under Systems.
- When Arrange keeps the hyperlanes, it swaps the ones that would cross for new
  ones nearby. To keep every lane, untick "Swap lanes that would cross".

### Fixed

- Arranging a whole galaxy into a filled shape opened the shape up to twice
  the size of the galaxy, and Arrange refused it. It now opens at a size that
  fits.
- When part of a grid was past the edge of the map, Arrange said the shape was
  too small. It now says how many systems are past the edge.
