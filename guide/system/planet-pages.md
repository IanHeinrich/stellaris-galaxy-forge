---
title: Planet pages
description: Open a planet, moon, star or asteroid page and change its name, size, class, look, landscape and ring.
aliases: [planet page, edit look, scenario planet page, never placed, planet name, ring chance, start planet, edit planet, rename planet, planet size, planet class, change planet type, planet model, look, skin, landscape, planet background, ring, orbit line, orbit ring, moon, asteroid, tomb world, post-apocalyptic, previously terraformed]
---
# Planet pages <Badge type="tip" text="Save" />

Click a body in a system's Planets list, or a moon in a body's own Moons
list, to open its page in the Inspector, on its Overview tab. In a save,
[search](../map/search.md) finds a planet by name too.

A star's page has its type, size and look to edit: see
[Stars](../edit/stars.md).

Deposits, modifiers, anomalies and archaeological sites are on
[Deposits and modifiers](deposits-and-modifiers.md). A planet's colony
is on [Colonies and deleting planets](colonies.md), and the empires that
surveyed it are on [Surveys and map knowledge](../edit/surveys.md).

<Annotated :marks="[
  { n: 1, box: [8, 110, 320, 94], label: 'Name, size and class' },
  { n: 2, box: [8, 207, 320, 25], label: 'Its look, with Edit look for its model, ring and landscape' },
  { n: 3, box: [8, 234, 320, 24], label: 'The system it is in' },
  { n: 4, box: [8, 295, 320, 50], label: 'Orbit radius and angle' },
  { n: 5, box: [8, 358, 320, 130], label: 'A line at its orbit' },
  { n: 6, box: [8, 496, 325, 368], label: 'Deposits and blockers' }
]">

![The page of the planet Baloryz, with its name, size, class, look, orbit and deposits](../images/system/planet-page.png)

</Annotated>

## Rename a planet or moon

Rename a planet or moon in its Name field. Moons named after a planet
take its new name too.

## Change a planet's size

Change a planet's or moon's size in its Size field. If you make a colony
smaller, the game demolishes districts over the lowered cap within a
month.

## Change a planet's look

In a save, a planet's or moon's Look row says what it has in place of
its class's own look. To change it:

1. Click Edit look. A window opens with the models and landscapes on the
   left and large pictures of the planet and its landscape on the right.
2. Choose a model, such as the Ocean Paradise, Earth or Previously
   Terraformed look. The ones the game uses for the planet's class come
   first.
3. Choose a landscape, and tick Ring if you want one.
4. Click Save changes. One undo takes all of it back.

![The window for the look of Baloryz, with the models and landscapes on the left, and the planet and its landscape on the right](../images/system/planet-look.png)

This only changes how the planet looks. Its class, habitability and
districts stay the same.

To go back to the look of the planet's class, choose Default at the top
of the models. Terraforming or any other class change in the game also
resets the model. Changing the model needs a Stellaris 4.x save.

## Change a planet's landscape

The landscape is the planet background you see when you open a planet in
the game. Choose it in the Edit look window, which a star's page has too.
The list has every landscape in the game and your mods, such as Junkheap.

The first one goes back to the landscape of the planet's class. Changing
a planet's class or a star's type in Galaxy Forge also goes back to it.

## Change a planet's class

In a Stellaris 4.x save, change a planet's or moon's class in its
Class field. Deposits, modifiers and any colony stay. The planet takes
the new class's look and landscape. You can
[choose others](#change-a-planet-s-look) afterwards.

- A colonised planet can only change to another habitable class with
  ordinary districts, such as continental, ocean or tomb world.
- Habitats and ring segments have
  [choices of their own](#change-to-a-synaptic-lathe-or-a-shattered-ring).
- Stars, arks, astral scars and the parts of a ring world that can't be
  colonised keep their class.
- Any other planet with no colony can become a Shrouded World or a
  Shattered World.

## Change to a Synaptic Lathe or a shattered ring

In a Stellaris 4.x save, use the Class field to change a habitat to a
Synaptic Lathe or back, or a ring segment to a shattered ring segment or
back. The colony stays.

- The colony keeps the districts that fit the new class. The others are
  removed with their buildings. A line under the field says how many
  before you pick.
- A colony that loses all its districts also loses its defence armies
  when the next month starts.
- A Synaptic Lathe looks like one built in the game. A Lathe changed to
  a habitat takes the look of its owner's habitats. It is a plain station
  if it has no owner, or if the game has no habitat in that empire's
  style.
- A colony changed to or from a Synaptic Lathe has no housing until the
  end of its first month.
- A ring segment changed to a shattered one loses all its districts and
  their housing. The game rebuilds none of them, so queue new ones there.

## Add or remove a ring

In a Stellaris 4.x save, click Edit look on a planet's page, then tick
Ring to give it a ring or clear it to take the ring away. Click Save
changes. A moon has the checkbox only while it has a ring, so you can
take the ring off.

## Show an orbit line

Most planets and moons show a line along their orbit, as in the game.
Stars, habitats, ring world segments and a few other classes have no
line of their own, so their orbits look empty.

A save can also hold a line at an orbit on its own. That line stays
when the body changes class, such as a gas giant ignited into a star,
and when the body is deleted. It works in Stellaris 3.10 saves and
later.

- On a body's page, the Orbit line block says whether its class has
  a line. Tick Keep a line at this orbit to add one there, and untick
  it to take the line away.
- To do the same for several bodies, select them and use the Orbit line
  checkbox under All selected. Bodies that share an orbit share one
  line.
- The Orbit lines section on the system's page lists the lines that no
  body sits on, such as the old orbits of Sol in the geocentric start.
  Click × beside one to remove it.

When you [move a body](arrange-planets.md#move-planets-and-moons), its
orbit's line moves with it, unless another body shares that orbit.

## A scenario body's page <Badge type="info" text="Scenario" />

In a scenario, a body's page shows what its initializer says about it.
Nothing on the page can be edited yet.

- The Name, Class, Size, Ring and Model rows are each set by the
  initializer, rolled by the game or decided when a new game starts.
  [Values with a dotted underline](system-view.md#rolled-values-and-how-many-planets-spawn)
  have an explanation.
- A line under the name says when some games don't have the body, and
  how many bodies like it the game places.
- A start planet has a "start planet" mark beside its name, and a home
  planet a "home planet" mark.
- The page lists the deposits, modifiers, anomaly and flags the
  initializer states.
- A Stopped row lists what the initializer stops on the body, such as
  Blockers, Planet features or Anomaly.
- The Initializer section shows Script at game start, the lines the
  game runs for the body, and Other initializer lines.

A row reads "Suits its class" where only the class the body gets
decides its model, ring, deposits or planet features. To see what the
class could give, click What it can roll under the Deposits or Planet
features row. To see what one of the classes gives, click it in the
Class row's list
([See what one class rolls](deposits-and-modifiers.md#see-what-one-class-rolls)).

An unnamed body shows the name the game gives it, made from the
system's name, such as "Yunak II" or "Yunak IIa". The game numbers
planets in order, so where some bodies before it may not be placed, the
name is rolled. Hover over the name to see every name it can have.
Lists, links and the system view show the first one, such as
"Yunak II". A row of the Planets list that stands for several planets
shows the names they can have, such as "Yunak II to IV". An asteroid's
Name row reads "Random", because the game draws asteroid names at
random.

A rolled class lists the classes that fit the body's orbit, likeliest
first. Where the orbit is a single distance and the system's star is
fixed, each class has a bar and its odds. A class picked from a named
list of classes lists every class in the list. The game may roll any of
them, even one that doesn't fit the orbit. More than four classes
without odds show as a row of icons. Hover over an icon to see the
class's name. Click a class to see the body as that class, and click Any
to go back. A rolled ring shows its chance.

Some bodies are never placed, because none of the classes they can roll
fit their orbit. They show "never placed" on their row and their page,
and look faint in the system view. A moon of a planet that is never
placed is never placed either. A row of several planets counts only the
ones the game can place.

Some bodies are only placed in some games. Where a body can land at
several distances, or the system's star is rolled, no class may fit in
some games. The game then leaves the body out.

## Go back

Use the breadcrumb above the page to go back. Click "‹" to go back one
step, a name in it to go to that page, or "Galaxy" for the Galaxy page.
