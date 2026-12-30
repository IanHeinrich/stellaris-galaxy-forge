---
title: Megastructures
description: Add, move, delete or change the stage of a megastructure in a save, such as a Hyper Relay, a Science Nexus or a ruined Orbital Ring, add a habitat, add or delete a whole ring world, or add a ruin to a scenario system.
aliases: [megastructure, add megastructure, move megastructure, drag megastructure, megastructure distance, megastructure angle, megastructure position, delete megastructure, remove megastructure, change megastructure stage, dyson sphere, dyson swarm, science nexus, hyper relay, relay, gateway, arc furnace, orbital ring, ruined orbital ring, ruined megastructure, megastructure owner, cosmogenesis world, ring world, ringworld, add ring world, delete ring world, shattered ring, add habitat, delete habitat, habitat central complex, equatorial shipyard, processing ring, megastructure moons, scenario ruin, add ruin to scenario, delete ruin, add orbital, major orbital, minor orbital]
---
# Megastructures <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

In a Stellaris 4.x save, you can add a megastructure already built, move
it within its system, change its stage or delete it. You can also add
habitats and whole ring worlds. In a scenario, you can add, move and delete ruins:
see [Ruins in a scenario](#ruins-in-a-scenario). Adding needs the game
data loaded.

In the [system view](system-view.md), each megastructure looks as it does
in the game. A system with no megastructures still shows the
Megastructures section in the Inspector, with the button that adds one.

![A system with a Dyson Sphere, as it looks in the game](../images/system/megastructures.png)

## Add a megastructure

You can add any stage of the megastructures in the base game and your
enabled mods, ruins included.

From the system's page:

1. Click "+ Add megastructure…" under the megastructures.
2. Pick a megastructure from the list. Each says at the right whether it
   goes around a star, around a planet or in empty space. The groups on the
   left list only one of those, or only ruins.
3. Click a stage, then choose the star, planet or empty space in Where.
   Where lists only the places that take that stage.
4. Click the Add button. For empty space it says "Place on the map". Click
   where the megastructure goes in the system view, or press
   <kbd>Esc</kbd> to cancel.

From the system view:

1. Open the system in the system view.
2. Right-click where the megastructure goes:
   - For a Science Nexus, a Dyson Sphere or anything else built on a
     body, right-click the planet, moon or star and select Add
     megastructure.
   - For a Hyper Relay, a Gateway or an L-Gate, right-click empty space
     and select Add megastructure here.
3. Pick a megastructure from the list. Type in the box above the list to
   filter it, or click a group on the left, such as a mod's.
4. Click a stage in the tiles beside the list.
5. Click the Add button.

<Annotated :marks="[
  { n: 1, box: [10, 108, 228, 610], label: 'The megastructures, with a filter above and the groups on the left' },
  { n: 2, box: [244, 108, 512, 603], label: 'Its stages, ruins included, with where it goes and its owner under them' },
  { n: 3, box: [761, 108, 268, 603], label: 'The picked stage as the game shows it' },
  { n: 4, box: [812, 756, 216, 36], label: 'Add' }
]">

![The Add megastructure dialog on the star Xraneax, with the Dyson Sphere's finished stage picked](../images/system/add-megastructure-dialog.png)

</Annotated>

The stage's picture is above the tiles. Its description, monthly output
and empire effects are under them, as in the game's construction menu,
with the modifiers and deposits it adds.

The new megastructure's page opens in the Inspector. Press
<kbd>Ctrl</kbd>+<kbd>Z</kbd> to take it out again, with everything it
added.

With Gigastructural Engineering, a Dyson Sphere, a Matrioshka Brain and
the other megastructures that come in a version for each star class are
one entry each. Add picks the version for the class of the star you
right-clicked.

### Its effects and owner

- It comes with the modifiers and deposits that building it gives, such
  as an Arc Furnace's mining bonus or a Dyson Swarm's star modifier.
- It belongs to the empire that owns the system. In a system no one
  owns, it has no owner, so an Arc Furnace there adds no mining bonus.
- The game's other build effects don't happen. A Dyson Sphere doesn't
  freeze the system's planets.
- The status bar says how many effects Galaxy Forge left out, if any.

### Where each one goes

| Megastructure | Where |
| --- | --- |
| Dyson Sphere and others built round a star | A star only |
| Science Nexus, Arc Furnace and others built at a planet | A planet or moon, not a star |
| Hyper Relay, Gateway, L-Gate | Empty space, one of each per system |

A Hyper Relay links to the relays in the next systems, and a Gateway to
every other gateway. Gateway has a second row called Ness, which the
game uses for the Treasure Hunters origin. A Ness gateway links to
nothing until an event in the game links it, and it can share a system
with an ordinary one. Gateways that a mod adds link to the others of
their kind if the mod lets them lead anywhere. An L-Gate is added
closed and links to the L-Cluster when the L-Gates open.

A planet, moon or star can hold several megastructures, as in the game,
such as an orbital beside a Dyson Swarm or an Arc Furnace. It holds one
orbital. Some look stacked on the same body, as they do in the game.

Deleting or moving one megastructure leaves the others as they are. An
Arc Furnace deleted from a planet with an orbital gives the planet its
look back, and the orbital stays.

### Megastructures that change their planet

Some megastructures change the class or size of their planet, such as
Gigastructural Engineering's Automated Strip Mine. The dialog then has a
Planet choice:

- Change to changes the planet as the game does. The dialog opens with
  this picked.
- Keep adds only the megastructure, and the planet keeps its class.

### Megastructures you can't add

Select a greyed-out megastructure to read why.

| Megastructure | Why |
| --- | --- |
| Alderson Disk and others that also build planets or sections | Greyed out, not supported yet |
| Planetary Computer and others that turn their planet into a special class | Greyed out, not supported yet |
| Deep Space Citadel, Nomad waystations | Not in the list, because they become a starbase |
| Later stages of the Quantum Catapult | Not in the list, not supported yet |
| Arkships, repaired Gigastructural Engineering warships | Not in the list, because they are ships. The wrecked warships are listed. |
| Galactic Crucible, Behemoth egg, Shroud Seal | Not in the list, because they are crisis and event structures |
| Galactic Hall | Not in the list, because an added one has no ideology and no modules |

## Add an Equatorial Shipyard

With Gigastructural Engineering, add an Equatorial Shipyard to a planet
like any other megastructure. Building one in the game removes the
planet's moons, so on a planet with moons the dialog has a Moons choice:

- Remove its moons, as the game does. The dialog opens with this picked.
- Keep its moons leaves the moons where they are.

![The Add megastructure dialog on the Equatorial Shipyard, with the Moons choice set to remove the planet's 2 moons](../images/system/add-equatorial-shipyard.png)

Undo brings back any moons it removed.

## Add a habitat

1. Right-click a planet or star in the system view and select Add
   megastructure.
2. Pick Habitat Central Complex.
3. Click Add.

You get the finished habitat, orbiting where the game puts one. Its page
opens in the Inspector.

- It has no owner and no colony. Colonise it in the game.
- It has the habitat skin of the empire that owns the system.
- The restored Habitat Central Complex also adds the major orbital round
  the planet or star, unless it has an orbital already.
- You can add more than one habitat, or one round an asteroid or a black
  hole. You can't add one round a moon.

To delete a habitat, right-click it and select Delete planet. An orbital
it came with goes with the last habitat round that planet or star. One
you added yourself stays.

## Add an orbital

You can add a Major Orbital or a Minor Orbital without a habitat.

1. Right-click a planet, moon or star in the system view and select Add
   megastructure.
2. Pick Major Orbital or Minor Orbital.
3. Click Add.

- It belongs to the empire that owns the system.
- In the game, habitats put Minor Orbitals at moons and asteroids and
  Major Orbitals everywhere else. You can add either one anywhere.
- A planet, moon or star holds one orbital.
- A mining or research station there stays. The game removes the station
  when a habitat adds the orbital.

## Add a ring world

Clear system in step 5 deletes the system's planets, moons, belts and
colonies. The dialog opens with Keep picked.

1. Right-click the star in the system view and select Add megastructure.
2. Pick Ring World and click the Ring tile. The Site tile adds only the
   construction site.
3. With Gigastructural Engineering, pick a Size, from Ring World up to
   Gargantuan.
4. Pick a stage for each quadrant, A to D, or give them all one stage
   with Set all.
5. Under Planets, pick Keep or Clear system. With Clear system, the line
   beside the button lists what goes.
6. Click Add Ring World.

<Annotated :marks="[
  { n: 2, box: [374, 116, 126, 116], label: 'The Ring tile' },
  { n: 3, box: [248, 504, 504, 26], label: 'Size' },
  { n: 4, box: [248, 530, 504, 150], label: 'A stage for each quadrant' },
  { n: 5, box: [248, 682, 240, 26], label: 'Keep or Clear system' }
]">

![The Add megastructure dialog on Ring World, with a stage for each quadrant and Clear system picked](../images/system/add-ring-world.png)

</Annotated>

| Stage | What you get |
| --- | --- |
| Finished | Ring sections with no colony. Colonise them in the game. |
| Frame | The frame the game builds before the sections |
| Ruined | A ruined section |
| Damaged | Damaged sections. The larger Gigastructural Engineering rings have none. |

- A ring world needs a system with one star.
- Rings of different sizes can share a system, and you don't have to
  add the smaller one first.
- Clear system is off when a starbase orbits a planet it would delete.

Undo brings back everything it cleared.

## Move within a system

Drag a megastructure in the system view. Hover over it first to see how
it moves, or why it stays where it is.

| Megastructure | How it moves |
| --- | --- |
| Hyper Relay, Gateway, L-Gate | Anywhere in the system. <kbd>Shift</kbd> snaps the angle to 15° steps. |
| Science Nexus and others beside their planet | Anywhere, and it still moves with its planet. To put it back, right-click it and select the Snap to item for its planet. |
| Orbital Ring, Arc Furnace, Dyson Sphere and others round their planet or star | Drop it on another planet, moon or star. Dropped anywhere else, it goes back. |

While you drag, the planets, moons and stars it can go to are ringed. A
red ring means that one can't take it, and the status bar says why.

A megastructure that moves anywhere in the system, such as a Hyper Relay,
also has a Position block at the top of its page in the Inspector. To
move the megastructure, type its distance from the system's centre in the
Distance box or its angle in degrees in the Angle box.
<kbd>Ctrl</kbd>+<kbd>Z</kbd> moves it back.

![A Science Nexus dragged over the star Xraneax, which is ringed in red, with the reason beside it](../images/system/megastructure-drag.png)

To take a megastructure to another system, [move its
planet](copy-and-move-planets.md#move-planets-to-another-system).

The modifiers and deposits it added stay where they were. Ring world
sections, Quantum Catapults, parts of a larger structure and a finished
Equatorial Shipyard can't be moved.

## Change the stage

To change a megastructure's type, open its page in the Inspector and pick
another stage in the Type field: a stage of its build chain, or of a chain
built onto it. It keeps its owner and its place, and one undo changes it
back. It needs the game data loaded.

- An upgrade under way stops.
- A stage works wherever it is, even where the game wouldn't build it,
  such as round a black hole.
- What the new stage does elsewhere in the system doesn't happen, so no
  worlds freeze.

## Delete a megastructure

To remove a megastructure, right-click it in the system view and select
Delete megastructure, or click the button at the bottom of its page.
Galaxy Forge asks first, and one undo puts it all back.

- Load the game data first, or the modifiers and deposits it added
  stay. With the data loaded, they go with it, as when it is dismantled
  in the game.
- Its links go with it, such as a Hyper Relay's, a gateway's, an L-Gate's
  or a quantum catapult's.
- Its planet always stays, with any colony, and can take a new
  megastructure, such as a new Orbital Ring in place of a ruined one.
- Anything else it did stays. Planets a Dyson Sphere froze stay frozen.

You can delete an L-Gate or a quantum catapult the save already had on
its own, the same way.

## Delete a ring world

Right-click any section of the ring, ruined or not, and select Delete
ring world. The whole ring goes, because a single section can't be
deleted.

- The confirmation lists the planets that go and any colonies on them.
- Other planets in the system stay, such as the Interloper beside a
  shattered ring.
- One undo puts the whole ring back.

## Ruins in a scenario <Badge type="info" text="Scenario" />

In a scenario, you can add a ruined megastructure to a system, move it
and delete it. The game places it in the system when a new game starts.
The list holds the ruins the game's initializers place with no owner,
such as a ruined Gateway, and the ones your enabled mods place.

From the system's page, click "+ Add megastructure…" and follow the steps
in [Add a megastructure](#add-a-megastructure). From the system view:

1. Open the system in the system view.
2. Right-click where the ruin goes:
   - For a ruin round a star, right-click the system's star and select
     Add megastructure.
   - For a ruin at its own point, such as a ruined Gateway, right-click
     empty space and select Add megastructure here.
3. Pick a ruin from the list.
4. Click the Add button.

Disabled Gateway has two versions. Ruined is the ordinary gateway, and
Ness is the one the game uses for the Treasure Hunters origin.

The ruin's page opens in the Inspector. A ruin has no owner, so the
dialog has no Owner row. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd> to take it
out again.

### Where a ruin goes

| Ruin | Where |
| --- | --- |
| Ruins round a star | The system's star, one ruin per star |
| Ruins at their own point | Empty space |

- In empty space, a ruin round a star is greyed out. Right-click the
  star to add it.
- Only the system's main star takes a ruin. On a planet, a moon or
  another star, the menu greys out Add megastructure and says why.
- A star that already has a ruin from the scenario greys out the list.

### Move or delete a ruin

- Drag a ruin at its own point in the system view, or type a Distance
  and Angle in the Position block on its page. A ruin on the star stays
  there.
- To remove a ruin, click Delete megastructure at the bottom of its
  page. Galaxy Forge asks first, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> puts
  it back.
- Rows marked From the initializer or From the file can't be moved or
  deleted.
