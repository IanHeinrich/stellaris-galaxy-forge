---
title: Add and delete systems
description: Add a new star system, a special system such as Sol or Zevox, or a system from an initializer, and delete systems again.
aliases: [new system, add star, create system, special system, sol, zevox, trappist, junk ratlings, legendary leader, special cluster, binary system, trinary system, multi-star system, quaternary system, binary star, alpha centauri, procyon, sirius, join special system, reroll, rename system, delete system, remove system, galaxy edge, outside the galaxy]
---
# Add and delete systems <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Right-click empty space on the map to add a system. The menu has
different choices in a save and in a scenario.

## Add a system to a save <Badge type="tip" text="Save" />

Right-click empty space and select "Add system here", then "Random, as in
the game" or a star. Hover an entry to see its star, planets, belts and
notable bodies.

Random can roll a binary or trinary too, about as often as the game
does.

The menu lists the game's regular stars. More stars… opens a list of every
star, with binaries, trinaries and the stars your mods add. Search it, or
pick a group on the left. The panel on the right says what the system will
have.

![The right-click menu on empty space, with Add system here open on Random, the regular stars, More stars…, Multi-star system and Special…](../images/edit/add-system-menu.png)

The spot can be as close to a neighbour as you like, but not on the very
same point. The dashed ring marks the 10 units the game keeps clear round
a system it places.

A system added inside a nebula joins it. To add many systems at once,
draw a [shape](shapes.md#in-a-save).

### Stars from mods

More stars… includes modded stars, even ones a mod places only
through its own events, such as Gigastructures' class O star, quasar
and Birch core. Picking one rolls one of the mod's systems for that
star. Random never gives one.

## Add a binary, trinary or four star system <Badge type="tip" text="Save" />

Right-click empty space and select "Add system here", then "Multi-star
system". Random binary and Random trinary roll one as the game would,
from the game's own pairs and trios of stars.

A mod can add ordinary systems of four stars, as Real Space does. The menu
then has Random quaternary too, and the builder has a four-star
arrangement. The base game's one four-star system, Stewart's Resolve, is
under [Special…](#add-a-special-system).

To choose the stars yourself, select "Build one…". A picker opens beside
the spot.

![The binary and trinary builder beside the right-clicked spot, with Two distant companions chosen, three star slots, the preview of where each star goes and the map icon the system will show](../images/edit/star-builder.png)

1. Pick an arrangement. In a close pair or close trio the stars sit near
   the middle. A distant companion is a star far out with planets of its
   own.
2. Pick each star. Any star type can go in any slot, and you can use one
   more than once. "The game's pairs" fills the slots with one of the
   game's own combinations. More stars… beside them has the combinations
   your mods add.
3. Press Place or <kbd>Enter</kbd>.

The preview shows where each star goes, numbered as the slots are.
Planets are generated to suit each star, so a black hole gets few
planets and no habitable worlds. Tick "No planets" to add the stars
alone.

"Shows on the galaxy map as" sets the star class the save records for
the system. The picker chooses a class that fits your stars, and you can
pick another. Stellaris shows that class's icon on its galaxy map and
gives the system that class's effects, such as a pulsar's on shields.

"Join to nearby systems" connects the new system to its neighbours, as
in the Special list.

## Add a special system <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Right-click empty space in a save and select "Add system here", then
"Special…". A list of the game's special systems opens beside the spot,
with the map left in view. Type in the search field to find one by name.

![The Special picker beside the right-clicked spot, with its groups, Seddom highlighted, and its detail pane listing what Seddom comes with and without](../images/edit/special-picker.png)

The list has these groups:

- Pinned and Recent. Press <kbd>Ctrl</kbd>+<kbd>D</kbd> or the star on a
  row to pin it.
- Clusters, such as Sol and its neighbours or the Junk Ratlings, which
  the game places as a group. Each row shows how many members it has.
- Unique systems, such as Zevox, Sol and Alpha Centauri.
- Other special systems, such as Trappist.
- One group for each mod that adds special systems.

Some rows show a mark:

- A warning mark means the galaxy already has that system and the game
  normally places only one. You can still add another.
- A DLC tag names the DLC the system belongs to.
- A lock means the save doesn't have the DLC the system belongs to. You
  can still add the system, but its events won't run.

The pane on the right shows the highlighted system's star, planets,
belts and notable bodies. Press Place or <kbd>Enter</kbd>, or
double-click a row, to add it at the spot. Place is greyed out only when
the spot can't take a system, and the pane says why.

A cluster places all its members, joined to each other, as one edit,
with its first member at the spot. The map shows where each one would
go, and the pane lists them. The other members keep 10 units from every
system where there is room, and as far as they can where there isn't.
Press Shuffle to roll their places again.
A member that can't go where it was rolled shows red and the pane says
why. Place stays greyed out until a shuffle or another spot works.

"Join to nearby systems" connects what you place to its neighbours, as
a shape's New and nearby option does. The map shows these connections
before you place. Untick it to place it unconnected to the rest of the
galaxy. The picker remembers your choice.

A cluster's first system is also in the list on its own. If you add it
alone, its events look for the rest of its cluster, which isn't there.
The pane says so.

A special system comes with its own anomalies and dig sites. The pane
lists them under "Comes with", and what the system lacks under "Comes
without". A system built round a ruined megastructure, such as a ruined
Dyson Sphere or ring world, comes with its ruins too.

To add the system without any of these, untick "Add its anomalies, dig
sites and megastructures". The picker remembers your choice.

Some of what the game gives a special system is missing:

- Empires, colonies and pre-FTL civilisations. Sol's Earth, for example,
  is an uncolonised continental world.
- Fleets and guardians, and any starbase.
- An anomaly or dig site the script puts on a planet it picks at random, or
  a dig site on a star.
- Debris, wrecks and storms.
- Planets the game's script spawns there, such as Seddom's
  Huanghun. The pane lists these as "some of its planets".

If the galaxy already has the system, the game's events about it stay
with the one that is there. The pane says so.

In a scenario, right-click empty space and select "New special
system…". The same picker opens, with the clusters too. The game builds
each system from its initializer when the galaxy is made, so there is
no option to leave anything out and no "Comes with" or "Comes without"
list. A DLC shows as a tag only: the game you start decides. The game
also names the systems, so the pane lists a cluster's systems by their
initializers.

## Systems outside the galaxy edge

In a save, you can add systems past the galaxy edge, out to half again
the galaxy's radius. The game puts some systems past the edge itself,
such as the L-Cluster's. The map still draws the edge at the galaxy's
radius.

Add system here and the Shape tool both stop at that limit. Further
out, Add system here is greyed out with the reason under it, and a shape
leaves those points out. Once a system is added, you can move it further
out.

In a scenario, the Shape tool reaches half again past the map's square,
out to 750 on every side.

## Reroll an added system <Badge type="tip" text="Save" />

Click Reroll on an added system's page to roll new planets around the
same star. For a special system, Reroll builds that system again. Picking a
different star class there rolls a regular system around that star.
The name, position and lanes stay.
Megastructures you have added in the system go with the old planets.

Reroll is refused while the system holds a planet you moved in from another
system. Move it out first.

An added multi-star system also has Arrangement, Stars and Map icon on its
page. Changing one builds the system again around your choice. Pick
"One star" under Arrangement to turn it back into a single star.

<Annotated :marks="[
  { n: 1, box: [8, 119, 330, 24], label: 'Name' },
  { n: 2, box: [8, 145, 330, 24], label: 'Star class' },
  { n: 3, box: [8, 171, 330, 24], label: 'Reroll the bodies' },
  { n: 4, box: [8, 242, 95, 42], label: 'Delete system' },
  { n: 5, box: [8, 304, 330, 160], label: 'Position and height' }
]">

![The page of a system added this session, with its Name, Star class, Reroll and Delete system](../images/edit/added-system-inspector.png)

</Annotated>

## Rename a system

In a save, you can rename a system you added this session. Type a new
name in the Name field on its page. Its star and planets take the new
name.

In a scenario, you can rename any system. Type into the name at the top
of its page. A system with no name shows "Random name", and Stellaris
picks one when the game starts.

## Add a system to a scenario <Badge type="info" text="Scenario" />

Right-click empty space to add a system. "New system from…" adds one
that spawns from the [initializer](../scenario/initializers.md) you pick.
To add many at once, use the [Paint systems brush](brushes.md#paint-and-erase-systems).

## Delete systems

In a save, you can delete the systems you added since you opened the
file. To delete one, select it and press <kbd>Delete</kbd>, or
right-click it and select "Delete system". To delete several, select
them and click "Delete N added systems" at the bottom of the Inspector,
or right-click one and select "Delete N added systems".

In a save from Stellaris 4.6 or later, you can also delete a system the
save already had, one at a time. Select it and press <kbd>Delete</kbd>,
right-click it and select "Delete system", or click "Delete system" on
its page.

Check the confirmation before you agree. It lists what goes with the
system, and an empire that owns the system loses everything in it. These
are deleted with the system:

- its planets and moons, with their colonies and pops
- its starbases, and its mining and research stations
- every fleet in it, with the armies, leaders and arkship colonies aboard
- its megastructures, including gateways, Hyper Relays, L-Gates and
  quantum catapults
- a natural wormhole, with its other end
- a shroud tunnel
- a pre-FTL civilisation whose homeworld it is
- its dig sites
- a psionic aura or astral rift it holds
- its hyperlanes

You can't delete:

- an empire's capital system, because the game would leave that empire
  without a capital
- an empire's starting system
- a system with a wormhole or a megastructure you added since you opened
  the file. Delete the wormhole or megastructure first.

The menu and the page say which one stops it.

In a scenario, select systems and press <kbd>Delete</kbd>, or click
"Delete N systems" at the bottom of the Inspector.
