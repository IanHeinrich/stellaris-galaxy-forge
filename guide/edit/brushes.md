---
title: Brushes and symmetry
description: Connect, cut, paint and erase in broad strokes with the brushes, and mirror or repeat your edits with symmetry.
aliases: [brush, paint, erase, spread, gather, even spacing, relax, scatter systems, bulk, symmetry, mirror, rotate, rotation, radial, tool strip, flag brush, paint flags, precursor region brush]
---
# Brushes and symmetry <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

The brushes on the tool strip work in broad strokes. Each stroke is one
undo step. While a brush is active, its options show beside the tool
strip. Every brush has a Size option, and <kbd>[</kbd> and <kbd>]</kbd>
resize it too.

## Connect and cut lanes with a brush

The Connect lanes (<kbd>C</kbd>) and Cut lanes (<kbd>X</kbd>) brushes
add and cut hyperlanes under the brush. Hold <kbd>Alt</kbd> to swap the
two. The Connect brush has a Lane density option. The left end lays the
fewest lanes, and the new lanes form no loops of their own. At the right
end, each system links to every neighbour. Generate lanes like the game is
ticked by default. It links the swept systems in small clusters joined by
single lanes, as the game does. Untick it for an even spread of lanes.

![The Connect lanes brush active on the tool strip, with its Size, Lane density and Generate lanes like the game options](../images/edit/connect-brush-options.png)

## Paint and erase systems <Badge type="info" text="Scenario" />

Paint systems (<kbd>B</kbd>) scatters new systems under the brush and
joins them with lanes. Erase systems (<kbd>E</kbd>) removes them. Hold
<kbd>Alt</kbd> to swap the two.

Paint has these options:

- Density goes from sparse to dense. The number beside it is the
  distance between painted systems.
- Lanes picks which lanes a stroke adds: Off, Among new, or New and
  nearby, which also links the new systems to the ones around them.
- Lane density sets how many lanes a stroke adds. The left end lays the
  fewest lanes, and the new lanes form no loops of their own. At the right
  end, each system links to every neighbour.
- Generate lanes like the game links the new systems in small clusters
  joined by single lanes, as the game does. It is ticked by default.
  Untick it for an even spread of lanes. Lane density still sets how many
  lanes each cluster keeps. Under New and nearby, the lanes to the systems
  around the stroke are the usual mesh. The option is hidden while Lanes
  is Off.

The Connect brush, Paint, the Inspector's Nearby choice and Link nearby
in the right-click menu share Lane density and Generate lanes like the
game, so a change in one shows in the others.

![The Paint brush options: Size, Density, Lanes set to New and nearby, Lane density and Generate lanes like the game](../images/edit/paint-brush-options.png)

Erase has these options:

- Target sets what the brush removes. Systems removes the systems and
  their lanes. Lanes only removes the lanes and leaves the systems.
- Tick Also erase special systems to let the brush remove systems with
  an initializer, a spawn point or another special role. Leave it
  unticked to keep them.

![The Erase brush options: Size, Target set to Systems, and Also erase special systems](../images/edit/erase-brush-options.png)

To lay systems out in a ring, a line or a star, use the Shape tool on
[Draw shapes of systems](shapes.md).

The Height brush (<kbd>H</kbd>) is on the
[System heights](heights.md#shape-heights-with-the-height-brush) page.

## Spread and gather systems

Spread systems (<kbd>R</kbd>) moves the systems under the brush towards
even spacing. Drag it over a clump to spread the systems out, or over a
hole to close it up. Hold the brush still to keep spreading. It adds and
removes nothing. Hold <kbd>Alt</kbd> to turn it into Gather, which pulls
the systems under the brush towards its centre.

Spread has these options:

- Strength sets how far each pass moves a system.
- Tick Also move special and home systems to let the brush move points
  of interest such as guardians and fallen empires, spawn points,
  wormhole and gateway systems, and empires' homes. Leave it unticked to
  keep them in place. With no game data loaded, the brush can't tell
  which systems are points of interest, so only the others stay.

Lanes stay, and their lengths follow the systems. The brush stops a
system short:

- where the move would make two lanes cross
- where a new system couldn't be added: past half again the galaxy's
  radius in a save, or half again past the map's square in a scenario
- in a save, 10 units from another system, the gap the game keeps between
  systems it places. Two systems already closer than that can still move
  apart.

Under symmetry, each system's copies move with it, and a system on a
mirror line or at the centre of a rotation stays on it.

## Paint flags onto systems <Badge type="tip" text="Save" />

The Flag brush (<kbd>G</kbd>) adds a system flag to every system it
sweeps. Hold <kbd>Alt</kbd> to remove the flag instead.

Its Flag option starts with the precursor regions of the open save, one
swatch per precursor. Click a swatch to paint that precursor's region.
Other flag… opens a window with every system flag, and a small map marks
the systems that have the selected one. Search for one or type a new name,
then click Use this flag.

While the Flag brush paints a precursor's region, the Precursors layer
shows. The layer goes back to how it was when you pick another tool.

The brush rings each system the stroke will change. A precursor's region
uses the precursor's colour, and any other flag uses the accent colour.
With <kbd>Alt</kbd> held, the rings are red. A system that already has the
flag, or lacks it while <kbd>Alt</kbd> is held, gets no ring. The region
outlines change when you let go.

To add or remove a flag on one system, use its page in the Inspector, as
[Flags](flags.md) explains.

## Use symmetry <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Symmetry mirrors your edits around the centre of the galaxy or repeats
them around it. Click the Symmetry button under the tools and pick
"Mirror left–right", "Mirror top–bottom", or a 2-, 3-, 4-, 6- or 8-fold
rotation. <kbd>Shift</kbd>+<kbd>M</kbd> turns symmetry off, and on again
with the last choice. Symmetry stays as you left it when you open another
file.

![The Symmetry menu, with Off, the two Mirror buttons and the Rotate choices](../images/edit/symmetry-control.png)

![A scenario with 6-fold rotation on, its six guide lines meeting at the centre of the galaxy](../images/edit/symmetry-6-fold.png)

These edits repeat:

- moving systems
- adding and cutting lanes
- every brush stroke, and [shapes](shapes.md#use-symmetry-with-a-shape)
- [adding a system](add-systems.md), except a cluster or, in a save, a
  special system
- deleting systems. In a save, only the systems you added since you opened
  the file are deleted with the one you picked.
- in a scenario, setting initializers and spawn points

Other edits change only what you picked. That includes heights you type,
turning a selection, giving systems to another empire and everything
inside a system.

A move or a cut needs a system in the matching place on the other side. In
a save there often isn't one, because the game's galaxies aren't
symmetric. The edit then changes only the systems it finds, and a message
says that some places had none.
