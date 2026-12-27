---
title: System heights
description: Raise or sink systems above and below the galaxy plane, one at a time or with the Height brush.
aliases: [height, z coordinate, z axis, 3d, vertical, elevation, raise, lower, flatten, tilt, ripple, dome, crater]
---
# System heights <Badge type="tip" text="Save" />

In a save, each system can sit above or below the galaxy plane. The
game shows a raised star with a line down to the plane, and its
hyperlanes follow it. Stars start flat, at 0.

## Set a system's height

Drag the Height slider under Position on a system's Overview tab. The
map shows the new height as you drag, and the edit is made when you let
go. Click Flat to put the height back to 0.

## Change several systems at once

Select the systems. In the Height block of the Inspector's Position
section, pick Set to, Raise by or Lower by, type a value and click Apply.
Flatten puts them all back at 0. The strip at the top of the block shows
their heights.

## Shape heights with the Height brush

The Height brush (<kbd>H</kbd>) on the tool strip has four modes:

- Set gives everything under the brush one height.
- Raise lifts the middle most and the edge least. Hold <kbd>Alt</kbd> to
  lower instead.
- Smooth evens out the systems under it.
- Ripple raises and lowers systems in rings around the spot where you let
  go of the mouse button. Hold <kbd>Alt</kbd> to swap the raised and
  lowered rings. Start from the Ripples, Waves, Dome or Crater preset. The
  graph shows the shape before you click.

With [symmetry](brushes.md#use-symmetry) on, the brush works on every side
of the galaxy at once. A height you type or set with the slider changes
only the systems you selected.

![The Height brush options in Raise mode, with Size and Strength](../images/edit/height-brush-options.png)

![The Height brush in Ripple mode, with its presets, the shape graph, Height, Wave spacing and Fade out](../images/edit/height-ripple-options.png)

## See the heights

The Heights layer is on by default. A star above the galaxy plane has
an amber ring, and a star below it has a blue ring. A star at height 0
has no ring.

The Tilt slider at the bottom right tilts the map so you can see the
heights. The Stellaris mark is the game's own camera angle.
Double-click the slider to lay the map flat. Everything works while
tilted, including moving systems and editing lanes.

![The galaxy tilted to 37°, with a ripple of amber raised rings and blue sunk rings around the core](../images/edit/heights-ripple-tilted.png)

## Heights in a scenario

These tools are hidden in a scenario, because the game ignores heights
there.
