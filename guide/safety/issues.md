---
title: Issues
description: What each problem in the Issues tab means and how to fix it.
aliases: [issues, errors, warnings, validate, problems, broken lanes, isolated system, disconnected galaxy, fix map, crash on load, damaged save, corrupt save]
---
# Issues <Badge type="tip" text="Save" /> <Badge type="info" text="Scenario" />

Press <kbd>I</kbd> to open the Issues tab. It lists problems with the
map, errors first.

## Read the Issues tab

Click an issue to jump to it. Errors are broken data the game can't be
expected to cope with, such as a hyperlane written at only one end.
Warnings are worth a look, such as a system with no hyperlanes, which
you may have meant.

<Annotated :marks="[
  { n: 1, box: [8, 62, 320, 46], label: 'From my edits, Already in the file, Everything' },
  { n: 2, box: [8, 110, 232, 30], label: 'Show one kind of issue' },
  { n: 3, box: [8, 150, 324, 164], label: 'An issue: what it means, what to do, and the systems it affects' },
  { n: 4, box: [231, 260, 78, 20], label: 'A fix button' }
]">

![The Issues tab on From my edits, showing a split galaxy with Join islands and a system with no hyperlanes](../images/safety/issues-tab.png)

</Annotated>

The sections below explain each issue by the name the tab gives it,
what it does in game and how to fix it.

## Hyperlanes

### Hyperlane written at one end only

Cut the lane and draw it again, which writes both ends. Stellaris writes
a hyperlane into both of the systems it joins, and only one end of this
one is written.

### Hyperlane to a system that is not here

Right-click the system and choose Isolate, which clears every hyperlane
it has. Then draw the good ones again. The lane leads to a system the
file does not contain, so the map cannot draw it. The editor cannot cut
this one lane.

### Hyperlane from a system to itself

Open the system and cut the lane to itself from its Hyperlanes list. The
system is joined to itself. The lane isn't visible on the map.

### The same hyperlane written twice

No action is needed. The file lists this hyperlane twice. Stellaris also
writes these duplicates in its own saves, and they do no harm. Deleting
the lane removes both copies.

### System with no hyperlanes

Draw a hyperlane to a neighbour, or leave it if you meant it. Nothing
links this system to the rest of the galaxy. Fleets can reach it only
through a bypass, such as a wormhole or a gateway, or with a jump drive.
You can also [delete the system](../edit/add-systems.md#delete-systems) in a
scenario, in a save from Stellaris 4.6 or later, or if you added it since
you opened the save.

### Galaxy split into unconnected pieces

Click Join islands to reconnect the pieces with the shortest hyperlanes
that don't cross any others, or undo the edit that split them. Your
edits have broken the galaxy into more pieces than it had when the file
opened. A fleet in one piece cannot reach the others.

## Wormholes and gateways

### Wormhole or gateway the game cannot load

For a wormhole pair, click Renumber. The pair keeps its places and gets
new ids, and the save loads.

For a gateway or a hyper relay, delete it and add it again.

The editor cannot repair any other kind yet. The issue says so when it
names one.

A version of the editor before 0.27.4 gave this wormhole pair or gateway
an id the game already uses, and the game crashes while it loads the
save. The issue names the wormhole pair or the gateway.

## Links inside the save

A save names its planets, fleets, colonies and wormholes by number in many
places, and those places have to agree. Galaxy Forge checks this
[when you save](saving.md#when-save-finds-a-broken-link), and lists what
your edits broke here until the next save.

### Broken link in the save

Undo your edits one at a time and save after each, until the save goes
through. Galaxy Forge doesn't write a save with this problem over your
own. If you saved it as a copy, don't play the copy. The save skips a system's number, names something that is not there,
or has two parts that disagree, in a way that can crash the game or break
a wormhole. If you didn't expect it,
[report a bug](../reference/report-a-bug.md) with the save
you opened.

### Links in the save disagree

Keep a backup of the save you opened before you play this one. One part of
the save names something that is not there, or two parts disagree.
This is rare in saves Stellaris wrote, and the game may cope with it.
Some of these do harm: a colony on a planet that names no colony loses
its stability and stops working.
If you didn't expect this,
[report a bug](../reference/report-a-bug.md) with that
save and the issue's text.

### Part of the save is damaged

Load the save in Stellaris and save it again there, then open the new
save. The part is damaged, or written in a way Galaxy Forge doesn't know.
The map and the pages leave it out and show the rest, and it stays in the
file as it was. If the issue is still there after that,
[report a bug](../reference/report-a-bug.md) with the save.

A line under the top bar tells you when you open a save like this. Click
"View issues" to see which parts are damaged. Click an issue to go to its
system, if the map still shows it. Some damage shows up only when an edit
needs the damaged part. The line and the issue appear then.

You can edit everything that doesn't need the damaged part. An edit that
does is refused, and the message names the part:

- A damaged system can't be edited. A system with a hyperlane to it can't
  be moved, swapped or isolated. The other systems move as usual.
- You can't delete a system, a fleet or a planet while a part that could
  name it is damaged. The same goes for moving a fleet or giving
  something to another empire. You can't delete a fleet while a planet or
  an empire is damaged, for example. A damaged nebula doesn't stop you
  deleting a system that was there when you opened the save.
- You can't move a system into or out of a nebula while its planets or
  its nebula cloud are damaged.
- While one of a system's hyperlanes is damaged, you can't remove
  hyperlanes from that system or its neighbours.

A system with a damaged position is shown at the galaxy's centre. Move it
to give it a new position. Until then it gets no new hyperlanes, and you
can't move its neighbours.

Moving a system or a nebula repairs its position only if the position is
there and isn't a number. The same goes for setting a nebula's radius. If
the position or the radius is missing from the file, the edit is refused.

The systems of a damaged empire keep it as their owner, with "(damaged)"
after its name. You can't give them to another empire.

## Positions and space

### System far outside the galaxy edge

Leave it if you meant it, or drag it in towards the galaxy edge. The
system is more than half again the galaxy's radius out, further than
the editor adds a new system.

### Positions shifted before the game reads them

No action is needed. This scenario shifts every position before the
game places its systems. The map shows the positions as the file writes
them, so the galaxy in game will be somewhere else. Start a game on this
map to see where the systems end up.

### Position written as a range

No action is needed. The position here is written as a range. The
generator picks a point inside it every time it builds the galaxy, and
the map shows the system at the middle. Moving the system pins it to
one point.

### Position or radius with no value

Define the variable as a number in the scenario file, above the system or
nebula that uses it, and write its name without quotes. Or move the system
or nebula on the map, which writes its position as numbers.

The position, or the nebula's radius, uses a variable that the file
doesn't give a number above it, or a sum such as `@[ core_x / 2 ]`. The
map reads it as 0, and so does the game (tested on 4.6.2). There are two
exceptions:

- If your mod defines the variable in `common/scripted_variables`, the
  game reads that one and puts the system in the right place.
- If the file sets the variable to another variable or to a sum, as in
  `@b = @a` or `@b = @[ 3 + 4 ]`, the game doesn't load the scenario.

### Nebula list does not match the map

Move the system or change the nebula's radius until the two agree. The
save lists each nebula's systems separately from where those systems
lie, and here the two disagree. The list itself cannot be edited here.

### System in the L-Cluster's space

When it generates the galaxy the game keeps a patch of space for the
L-Cluster, and this system is in it. The map shows that patch as a
circle. Move the system clear of the circle if you want the L-Cluster
left to itself.

## Scenario export

### Wormholes and gates left behind

The export couldn't write some of the save's bypasses into the scenario.

- A plain scenario has no way to say where a wormhole goes, so the
  export drops every wormhole pair. On a map for Paint a Galaxy the export
  keeps them, and the mod opens them on day one. The export drops only
  a pair with an end in a system it left out.
- Gateways and L-Gates are dropped unless the system's initializer
  builds them again.

You can't put the dropped ones back as they were. On a map for Paint a
Galaxy you can
[link new wormhole pairs](../edit/wormholes.md#link-wormholes-on-a-paint-a-galaxy-map).
Otherwise the game places its own, as the galaxy settings decide.

### Seat on a start written for one empire

Select the system and pick a generic start with Choose… in the
Inspector's Initializer section. The Paint a Galaxy export does this for
you. This seat is on a starting system written for one named empire.
The generator offers that start to no other empire, so the seat fits
only the one that began there.

## Scenario settings

### Galaxy settings do not match the map

Click Update counts. This file's settings and the map disagree on how
many empires, fallen empires or marauders there are. The new game screen
would offer numbers the map cannot seat.

### Another file in the mod uses this name

Change the name at the top of the galaxy Inspector, or rename the other
file. Two files in the mod are listed under the same name. The game shows
one galaxy size per name, so one of them never reaches the new game
screen.

### Far more systems than the largest galaxy

No action is needed if the game runs well for you. Otherwise remove some
systems. The scenario has many more systems than the biggest galaxy
size the game and your mods offer. A galaxy this large may slow the
game, especially later in the campaign.

### Initializer used more often than the game allows

Give the extra systems another initializer. The game limits how many
systems may use this initializer. Systems past the limit may not get
what the initializer puts there, or the game may place it only once.

### System with more than one effect block

Open the file in your text editor and move what you need from the
earlier blocks into the last one. The system's script has more than one
effect block. The game runs only the last and skips the others, so
nothing in them happens. Galaxy Forge shows and edits the last one.

## Fallen empires

### System in a fallen empire's space

Move the system clear of the ring, or fit the zones again. The system is
inside the ring where Paint a Galaxy builds this fallen empire, and the
mod needs that ring clear.

### Two fallen empire zones overlap

Move one of the zones, or fit the zones again. Two zones' rings cover
the same space, and the mod cannot build two fallen empires there.

### Fallen empire zone off the edge of the map

Move the zone's system further in, or fit the zones again. The zone's
centre lies off the canvas Paint a Galaxy paints on, so the mod has
nowhere to build the fallen empire.

### No fallen empire zones on the map

Click Fit zones… to add some. Paint a Galaxy builds fallen empires only
in a fallen empire zone. This map has none, so a game started on it gets
no fallen empires, whatever the game setup asks for.

### Fallen empire with no way in

Click Use nearest systems to link the systems around it. This zone takes
hand-picked connections, and no system links to it. The fallen empire
gets no hyperlane, so it starts cut off from the galaxy.

### Link to a fallen empire that is not there

Click Unlink to drop the connection. This system is set to connect to a
fallen empire zone, and no zone claims that connection.

### Two fallen empires share a connection

Open one of the zones and give it a connection of its own. Both zones
take the same connection, so every system linked to it joins both
fallen empires.

### Long link to a fallen empire

No action is needed. Link a nearer system if you want a shorter lane.
The link to this fallen empire zone reaches from further off than Paint
a Galaxy's own rule allows, and the mod adds the hyperlane anyway.

## Spawn points

### Two seats reserved for the same empire

Open a seat's Spawn point section and give it a different reservation. A
reservation keeps a seat for the one empire that has its trait. More
than one seat here is reserved for the same empire, and it can only
start on one.

### More than one seat weighted for the player

Clear Weighted for its empire on the seats that are not yours. You can
start on only one of these seats, and you can't choose which. It comes
down to the order the game places empires in.

### Reserved seats need another mod

Click Subscribe ↗, then enable the mod in your playset. A seat reserved
for one empire only works with the
[Reserved Spawns submod](https://steamcommunity.com/sharedfiles/filedetails/?id=3762808682).
That submod is not in your playset, so these seats are filled at
random.

### Systems near a seat left for the game to fill

Give them an initializer, or apply Prepare for a new game with
[Keep leviathans, marauders and L-Gates away from starting positions](../scenario/prepare.md#keep-leviathans-marauders-and-l-gates-away-from-starting-positions)
ticked. That option turns them into normal systems.

These systems are within 2 hyperlane jumps of a seat and have no
initializer. The game fills them at random when a new game starts, so
they may get a leviathan, a marauder home, an L-Gate or voidworms right
next to a starting empire.

## Marauders

### One marauder clan with two homes

Give the others a different clan's home, or an ordinary start. A
marauder clan has one home, and more than one system here claims to be
the same clan's. The clan spawns from only one of them.

### Outpost with no clan home beside it

Draw a hyperlane from the outpost to its clan's home. An outpost only
works with a hyperlane to its clan's home. This one has none, so nothing
spawns there.

### Marauder clan short of outposts

Click Add the outposts to complete the clan. A marauder clan is a home
with two outposts, each joined to it by a hyperlane. This home has
fewer.

- With no outposts, the tab shows a warning. On a plain scenario
  nothing adds them. On a map for Paint a Galaxy the mod adds both on
  day one.
- With one outpost, the tab shows it as information. The clan still
  works, and nothing adds the second.

### Marauder clan beside an empire seat

No action is needed. Move the home away from the seat if you would
rather the raids were spread. This clan's home is close to an empire
seat, so whoever starts there takes the raids first.

## Planets

### Two bodies in the same place

Open the system view and drag one along its orbit, or type a new angle
on its planet page. Two planets or moons share an orbit and an angle, so
in the game one sits on top of the other.

### Megastructure in another system than its planet

Move the planet to any other system, and the megastructure goes with it.
You can then move the planet back. A planet with an Arc Furnace can't be
moved, so delete the furnace and add a new one at the planet. If you
don't want the megastructure, delete it. The planet was moved and its
megastructure stayed behind. The game doesn't bring the two together
(tested on 4.6.2).
