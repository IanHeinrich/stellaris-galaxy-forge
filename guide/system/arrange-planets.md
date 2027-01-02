---
title: Arrange planets and moons
description: Move planets, moons and stars inside a system, and add new planets and moons.
aliases: [move planet, drag planet, orbit, make moon, add planet, add moon, add asteroid, new planet, choose a look, lock orbit, binary system, trinary, inner radius, move orbital ring, move station, mining station, research station]
---
# Arrange planets and moons <Badge type="tip" text="Save" />

In the [system view](system-view.md) you can drag bodies to new orbits
and add planets and moons. To take one out, see
[Delete a planet or moon](colonies.md#delete-a-planet-or-moon).

## Move planets and moons

In a save, drag a planet, moon or asteroid to move it. Its moons move
with it. In a binary or trinary system you can drag the stars too, and
their planets move with them. A star at the system's centre stays where
it is. Ring world sections stay where they are too, and can't have
moons.

The body's distance and angle follow the pointer, in whole units and
whole degrees. Near another orbit, it snaps to that orbit. Hold
<kbd>Shift</kbd> to snap the angle to 15° steps. Hold <kbd>Ctrl</kbd> to
change only one of them: drag along the orbit to change the angle, or
across orbits to change the distance. While <kbd>Ctrl</kbd> is held, the
body stays with what it orbits. Press <kbd>Esc</kbd> during a drag to
put it back.

Mining and research stations, an Orbital Ring and fleets parked at the
body move with it, and so do the stations of its moons. A megastructure
built at it, such as an Arc Furnace, moves with it too. Fleets on their
way to or from the body are not moved. An
[orbit line](planet-pages.md#show-an-orbit-line) at its orbit moves with it,
unless another body shares that orbit.

![A selected planet in the system view, with a line out to it from the star and its orbit radius of 90](../images/system/system-view-planet-selected.png)

## Make a planet a moon, or a moon a planet

Drop a planet on another planet to make it a moon of that planet. Drag
a moon away from its planet to make it a planet again. A planet that
has moons of its own can't become a moon. A moon keeps its name after
it moves to another planet, so Sol IIIa can end up orbiting Sol IV.

In a binary or trinary system, drop a planet on another star to make it
orbit that star. Its moons come with it. It lands where you drop it,
clear of the star. Near one of the star's orbits, it lands on that
orbit.
To bring it back, drop it on the star at the centre or drag it well away
from its star.

## Lock a body to what it orbits

To move a body without it becoming a moon or leaving what it orbits,
right-click it and select Lock to, followed by what it orbits. A locked
body shows a small lock. You can still drag it along its orbit and out
or in, but it stays with its planet or star. Select Unlock on the same
menu to let it go. The lock lasts only while the save is open. It isn't
saved in the file.

![The right-click menu on the planet Baloryz, with Lock to the star, Add moon and Delete planet](../images/system/planet-menu.png)

## Move a body with the keyboard or by number

<kbd>Shift</kbd>+arrow moves the body whose page is open. Left and Right
move it along its orbit, and Up and Down move it out and in. Each press
moves it 1° or 1 unit. <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+arrow moves it
10° or 10 units. The arrows on their own still pan the view.

You can make the same edits in the Orbit block on the body's page.

- Orbits picks the star at the centre, another star or a planet. A new
  moon goes on the next free moon orbit of its planet. A planet moved to
  another star goes just past that star's outermost planet. A body moved
  to the star at the centre stays where it is.
- Orbit radius is its distance from what it orbits.
- Angle is where it stands on that orbit, in degrees. A moon's radius
  and angle are measured from its planet.

If you move a planet or a belt near or past the system's
[inner radius](../reference/glossary.md#inner-radius), the inner radius
moves out with it. The inner radius is the circle the hyperlane exits
sit on. How far it moves out follows the defines in your install and
mods.

## Add planets and moons

In a Stellaris 4.x save, right-click empty space in the system view and
select Add planet here. The planet goes where you right-clicked. To add
a moon, right-click a planet and select Add moon. The moon goes on the
next free moon orbit of its planet, clear of the moons on the orbits
beside it.

Select Random or one of the classes you added last to add it at once.
Select Choose a planet… or Choose a moon… to see every class first.

"+ Add planet…" on a system's page opens the same list. Select Place on the
map there, then click where the planet goes in the system view. Press
<kbd>Esc</kbd> to cancel. "+ Add moon…" on a planet's page adds a moon to
that planet. Random picks a class for the next free orbit, and
the planet keeps it wherever you click.

The highlighted class is shown as it would be placed, in a large picture
with its name and size. Under it are the choices that class has:

- Size is Random until you click Choose. Then set it with the slider or type
  it. The coloured part of the slider is the sizes the class has in the game.
  You can go smaller or larger: the slider ends at twice the largest of them,
  and the field takes any number.
- Ring gives a planet a ring or takes it away.
- Look opens a second page with every model and landscape, as
  [Edit look](planet-pages.md) does for a planet that is already there.
  Confirm look keeps what you chose and Back drops it. A look changes
  nothing else about the planet.
- Orbit shows where it goes. Around puts it around the star, or around a
  planet as a moon. The list leaves out the classes a moon can't have. In a
  binary or trinary system a new planet goes around the star at the centre.
  Drag it to another star once it is added.

![The Add a planet window on Gaia World, with the classes on the left, and the planet's picture, size, ring, look and orbit on the right](../images/system/add-planet.png)

Shuffle rolls another one, and Place adds the one in the picture.

Galaxy Forge rolls the rest by the game's rules, read from your install.
Random picks a class that suits the orbit. The size comes from the
class's range, and the body gets the deposits a new body would. The new
body is selected and its page opens, where you can change its name, size
and deposits. Adding it is one edit, so one undo takes it away.

- A new planet takes the numeral after the system's highest, so a planet
  added to Meissa after Meissa IV is Meissa V. A moon takes the letter
  after its planet's moons, so the first moon of Meissa IV is Meissa IVa.
  An asteroid gets a name like the game's other asteroids.
- Stars, moons and asteroids can't be given a moon.
- Adding a planet or moon needs game data loaded.
- If a new planet or moon sits past the system's inner radius, the inner
  radius moves out with it, as it does when you move a planet there.
- The new body starts unsurveyed. The game fills in the rest when you
  load the save.
