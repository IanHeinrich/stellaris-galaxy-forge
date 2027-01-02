---
title: Ambient objects
description: Add, move or delete an ambient object, such as a derelict ship, a wrecked station or a debris field, in a scenario's systems.
aliases: [ambient object, ambient objects, derelict ship, abandoned ship, wreck, wrecked station, debris, debris field, add ambient object, move ambient object, delete ambient object, scenery]
---
# Ambient objects <Badge type="info" text="Scenario" />

In a scenario, you can add, move and delete a system's ambient objects.
They are its scenery: derelict ships, wrecked stations, debris fields,
clouds and storms. The game places them in the system when a new game
starts. Adding needs the game data loaded.

## Add an ambient object

1. Click "+ Add ambient object…" on the system's page.
2. Pick an object from the list. Type in the box above the list to
   filter it.
3. Click "Place on the map", then click where the object goes in the system
   view. Press <kbd>Esc</kbd> to cancel.

In the system view, you can also right-click empty space where the object
goes and select Add ambient object here.

The object's page opens in the Inspector. Press <kbd>Ctrl</kbd>+<kbd>Z</kbd>
to take it out again.

Objects the game's initializers place come first, under Placed in
systems. Every other object, including your enabled mods' ones, is under
Other objects. The preview beside the list says whether the game shows
the object's name, whether you can select it in the game, and which
initializers place it. Click a group on the left to list only its objects.

When two objects have the same name, each shows its key under the name.
Above the key is whether the game shows its name and lets you select it,
if the two differ in that.

Objects with no model, such as clouds and storms, show as a plain square
in the list and a plain ring in the system view.

## Move or delete an ambient object

- Drag an ambient object in the system view, or type a Distance and
  Angle in the Position block on its page.
- To remove one, click Delete ambient object at the bottom of its page.
  Galaxy Forge asks first, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> puts it
  back.
- Rows marked From the initializer or From the file can't be moved or
  deleted. Several of the same object share a row, with their number. The system view leaves out the objects the initializer
  places, because the game picks their spot.
- To hide ambient objects, press <kbd>7</kbd> in a system view, or turn
  off Megastructures and starbases in the Layers menu. They share that
  layer with the megastructures. Adding an ambient object or a
  megastructure turns the layer back on.

## Objects in a binary or trinary system

The Distance and Angle on an ambient object's page are measured from the
system's main star, because the game places the object about that star.
Where the initializer puts the main star at random, the object moves
with the star when a new game starts.
