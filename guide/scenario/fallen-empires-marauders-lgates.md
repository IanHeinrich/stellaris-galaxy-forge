---
title: Fallen empires, marauders and L-Gates
description: Place fallen empire zones and marauder clans on a scenario, see where fallen empires hold territory, and keep threats away from starting positions.
aliases: [fallen empire, fe zone, fallen empire territory, fallen empire borders, marauder, marauders, raiders, l-gate, lgate, leviathan, threats]
---
# Fallen empires, marauders and L-Gates <Badge type="info" text="Scenario" />

A scenario can say where fallen empires and marauder clans go.
Leviathans and the L-Gate come from initializers: a system with a
leviathan or L-Gate initializer gets one. The game can also roll them
onto the systems it fills at random.

## Add a fallen empire zone <Badge type="warning" text="Paint a Galaxy" />

On a map for Paint a Galaxy, right-click a system and select "Add fallen
empire zone". Drag the zone's ring to move it. To choose what the fallen
empire connects to, drag from a system's ring onto the zone's ring.

A system's page has Add zone in its Fallen empire zone section too, and
Fallen empire zone in the "+ Add…" menu under the system's name.

![A scenario system's page, with its Spawn point, Fallen empire zone and Initializer sections](../images/scenario/scenario-system-inspector.png)

## See a fallen empire's territory

Turn on the Empires layer to see a fallen empire's borders. In the
Empires tab, fallen empires are under Fallen empires. Select one of a
fallen empire's systems and the Inspector names it as the owner. This
needs game data from your Stellaris install.

A system whose initializer is a fallen empire's home, such as
`fallen_machine`, becomes that fallen empire's territory. So do the
systems that initializer gives outposts to, as long as each is within
the distance the initializer allows for it.

Galaxy Forge names a fallen empire by its kind, such as "Materialist
Fallen Empire", because the game names it at random when a new game
starts. Its colour comes from the same palette as other territories
with no colours of their own.

When two fallen empires of the same kind are on the map, a system
either could hold goes to the nearer home system. Moving a system
doesn't change which one holds it until you next change an initializer.

## Add a marauder clan

Right-click empty space and select "Add marauder clan here". This adds
the clan's home and its two outposts.

To make a clan from systems already on the map, select three systems
joined by hyperlanes. Click "Make these marauder clan N" in the
Inspector, or select it from the right-click menu. The system with a
hyperlane to both others becomes the clan's home, and the other two its
outposts.

## Keep threats away from starting positions

In [Prepare for a new game](prepare.md#keep-leviathans-marauders-and-l-gates-away-from-starting-positions),
leave "Keep leviathans, marauders and L-Gates away from starting
positions" ticked and click Apply. Every system the game would fill at
random within 2 hyperlane jumps of a starting position becomes a normal
system.
