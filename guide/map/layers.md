---
title: Layers
description: Switch what the galaxy map shows, from hyperlanes and names to territories, precursors and spawn points.
aliases: [overlay, show, hide, toggle, number keys, territory, borders, precursor, precursors, anomalies map, waylines, map border, l-cluster]
---
# Layers <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Layers decide what the map shows. The Layers menu in the top bar lists
every layer. Select "Reset to defaults" at the bottom of the menu to put
every layer back to how it started.

## Switch the main layers

The number keys <kbd>1</kbd> to <kbd>9</kbd> switch the main map layers.

| Key | Layer |
| --- | --- |
| <kbd>1</kbd> | Hyperlanes |
| <kbd>2</kbd> | Systems |
| <kbd>3</kbd> | Names |
| <kbd>4</kbd> | System details |
| <kbd>5</kbd> | Empires |
| <kbd>6</kbd> | Bypasses |
| <kbd>7</kbd> | Points of interest |
| <kbd>8</kbd> | Nebulae |
| <kbd>9</kbd> | Issue highlights |

## See where precursors can turn up <Badge type="tip" text="Save" />

Turn on Precursors in the Layers menu to see where each precursor's
anomalies can turn up in a save. Anomalies appear when a science ship
surveys a planet, so the layer shows the systems that can have them,
not the planets that will.

Each precursor's region has an outline and a light fill in its own
colour, and its name on the map. Regions often overlap. Where two regions
share systems, their outlines cross and their fills mix into a new tint.
While the layer is on, empire territories turn a faint grey and the
hyperlanes dim, so the regions stand out.

Hover over the map to highlight the regions under the pointer. They fill
more strongly, the other regions fade, and a tooltip names them. Hover over
a system to list its precursors.

The first line under Precursors is your empire and its precursor. Click
it to [choose your empire's precursor](../edit/precursors.md#choose-or-change-your-empire-s-precursor).

The menu lists every precursor with its number of systems. Click the eye
beside a precursor to hide or show its region. Click the rest of the row
to show that region alone: only it is filled and named, and the other
regions fade to a thin line. Click the row again to show every region.

To see which systems belong to a region, turn on Rings around systems under
Precursors in the Layers menu, then zoom in close. Each system in a region
gets a ring in that precursor's colour. A system in two regions shows a
split ring, and a system in none has a thin grey ring. The rings are off
until you turn them on.

The layer needs game data from your Stellaris install. To move a region,
tick or untick its precursor on a system's page, as
[Flags and precursor regions](../edit/flags.md#move-a-precursor-region)
shows.

## Every layer

The menu lists the layers in three groups. A layer only shows in the
menu when the open file can have it.

![The Layers menu in a save, with its Map, Overlays and Editing groups and the number key beside each main layer](../images/map/layers-menu.png)

### Map

| Layer | Shows |
| --- | --- |
| Hyperlanes | The lanes between systems. |
| Systems | The stars. |
| Star classes | Each star with the icon of its class, such as a pulsar or a black hole. With it off, every star has the same icon. |
| Names | System names. |
| System details | The icons, resources, habitable planets and fleets under each system when you zoom in. |
| Orbit radii | The radius of each orbit, in a [system view](../system/system-view.md) only. |
| Megastructures and starbases | Each megastructure and starbase as its model from the game, in a [system view](../system/system-view.md#megastructures-and-starbases) only. |
| Colonies | The owner's flag and colour on a colony's name. |
| Heights | A ring on each star above or below the galaxy plane, in a save. See [System heights](../edit/heights.md). |

### Overlays

| Layer | Shows |
| --- | --- |
| Empires | Each empire's territory. |
| Day-one claims | The systems scripts give to empires on day one, in a scenario. |
| Day-one bypasses | The bypasses scripts place on day one, in a scenario. |
| Bypasses | Wormhole pairs, gateways, the L-Gate and other bypasses. |
| Waylines | Waystations and the waylines between them, in a save. |
| Points of interest | A ring and a label on special systems, such as leviathans and enclaves. Each kind has its own row under it. |
| Precursors | Where each precursor's anomalies can turn up, in a save. |
| Pinned searches | A ring around the systems each [pinned search](search.md#pin-a-search) finds. |
| Initializer keys | Each system's [initializer](../scenario/initializers.md), in a scenario. |
| Spawn points | The systems empires can start on, in a scenario. |
| Fallen empire zones | The rings where Paint a Galaxy builds fallen empires. |
| Marauder clans | The clans' homes and outposts, in a scenario. |
| Nebulae | The nebulae. |
| Map border | The edge of the galaxy, or the square a scenario is drawn in. |
| L-Cluster | The space kept for the L-Cluster. |

### Editing

| Layer | Shows |
| --- | --- |
| Issue highlights | A ring around each system the [Issues tab](../safety/issues.md) names. |

## Layers in a scenario <Badge type="info" text="Scenario" />

In a scenario the menu groups the layers by where they come from:
Scenario, Initializers and Scripts. Initializers and Scripts each have
an "all" switch. Press <kbd>0</kbd> to toggle the Initializers group,
and <kbd>&#96;</kbd> or <kbd>~</kbd> to toggle the Scripts group. Both groups need
game data from your Stellaris install.
