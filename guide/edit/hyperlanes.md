---
title: Hyperlanes
description: Draw and cut hyperlanes, link several selected systems at once, join a split galaxy and fix lane lengths.
aliases: [lanes, connections, link systems, connect systems, connect nearby systems, link every pair, every pair, nearby, add lanes, cut lane, remove lane, isolate, join, mesh, prevent lane, lane length]
---
# Hyperlanes <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Hyperlanes join systems. You can draw them one at a time, in broad
strokes with a [brush](brushes.md), or between every system you select.

## Draw a hyperlane

Zoom in until a ring appears around a star, then drag from the ring to
another system. <kbd>Shift</kbd>+drag from the star works at any zoom.

![A new hyperlane between a selected system and the star whose ring it was dragged to](../images/edit/lane-drawn.png)

## Cut a hyperlane

Hover a lane and click the "×" at its middle, or right-click the lane
and select Cut.

To remove all of a system's lanes, right-click the system and select
"Isolate".

![The right-click menu on the lane from Usksion to Xraneax, with Cut](../images/edit/lane-menu.png)

![The right-click menu on the system Xraneax in a save, with Open system view and Isolate](../images/edit/system-menu-save.png)

## Link or cut several systems at once

Select two or more systems to add lanes between them or cut the ones
they share. The Inspector's Hyperlanes section has an Add lanes block
and an Existing lanes block.

In Add lanes, Link sets which lanes the button adds:

- Every pair links each selected system to every other one. It works on
  up to 5 systems.
- Nearby connects each system to the systems near it, so it suits a large
  selection.

Nearby's Density slider sets how many lanes it adds. The left end lays
the fewest lanes, and the new lanes form no loops of their own. At the
right end, each system links to every neighbour. Like the game is ticked
by default. It links the selection in small clusters joined by single
lanes, as the game does. Untick it for an even spread of lanes.

Point at the "Add N lanes" button to preview the new lanes on the map.

Existing lanes has "Cut lanes between them" and "Isolate them". Cut lanes
removes only the lanes that join two selected systems. Isolate removes
every lane from each selected system, including lanes to systems outside
the selection. Each button shows how many lanes or systems it changes.

The right-click menu on a selected system has the same actions: "Link
every pair", "Link nearby", "Cut lanes between them" and "Isolate them".
Each shows a count in brackets.

## Join a split galaxy

If the galaxy is in separate pieces, click "Join" beside Components in
the Inspector. It connects the pieces with the shortest hyperlanes
that don't cross any others.

## Reset a lane's length <Badge type="tip" text="Save" />

Click "Reset length" on a lane's page, or right-click the lane and
select "Reset length". Either sets the stored length to the distance
between its systems. The game uses that stored length as the lane's
travel cost.

A lane's page marks the length with "!" when it doesn't match the
distance. With several systems selected, "Reset lane lengths" in the
Inspector's Hyperlanes section resets the lanes of those systems whose
length is off.

## Prevent a lane <Badge type="info" text="Scenario" />

Right-click a hyperlane and select "Cut and prevent" so the game never
generates it. Right-click a prevented lane and select "Allow" to undo
that.
