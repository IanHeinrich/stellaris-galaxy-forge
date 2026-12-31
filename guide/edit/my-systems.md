---
title: My systems
description: Save a system you built to a list in the app, add it to your other saves, and share it as a file.
aliases: [saved systems, save a system, copy a system, custom system, story system, system template, export a system, import a system, share a system, missing mod]
---
# My systems <Badge type="tip" text="Save" />

Save a system you built, then add it to any other save. My systems is a
list stored on your PC. It works with saves from Stellaris 4.0 or
later.

## Save a system to your list

1. Right-click the system on the map and select "Save to My systems…". The
   button is also on the system's page in the Inspector. Any system works,
   including the ones the game made.
2. Change the name if you like.
3. Click Save.

The system is saved as it is in the app now, with the edits you haven't
saved yet. Your open save doesn't change.

A saved system has its stars, planets, moons, asteroids and belts, with
their names, looks, deposits, planetary features and modifiers. It also
keeps:

- its anomalies and archaeological sites, except a site on a star
- its megastructures, unowned and at the stage they have reached, when the
  app has your Stellaris folder. A saved hyper relay joins the relays its
  new hyperlanes lead to.
- its habitats, unowned and without their colonies. Their orbitals are
  megastructures, so they come when the others do.
- its ring world, unowned and without its colonies, each section built,
  damaged, ruined or still a frame. Ruins and frames are megastructures,
  so they come when the others do.
- its [orbit lines](../system/planet-pages.md#show-an-orbit-line) and
  [inner radius](../reference/glossary.md#inner-radius), made larger if its
  planets reach past it
- the flags its initializer lists for the star and sets on its planets, and
  those its ring world set, when the app has your Stellaris folder. An
  empire's start keeps only its ring world's.

These stay behind:

- colonies, and the empire it belonged to
- starbases, stations, fleets and rifts
- Quantum Catapults and other megastructures the app can't add, with what
  they did to the planets
- habitats around something that stays behind
- whatever orbits or was found on a ring world section
- the flags that events set on its planets and stars
- orbit lines around something that stays behind

The dialog lists what this system leaves behind.

To save a system again after changing it, use the same name. Click Replace
to update the one in your list, or "Keep both" to save this one under the
next number.

## Add a saved system to another save

1. Right-click empty space on the map and select "Add system here", then
   "My systems…". The [Add a system window](add-systems.md#preview-a-new-system)
   opens at your list.
2. Click a system to see it, and where it goes on the galaxy map.
3. Press Place or <kbd>Enter</kbd>.

![The Add a system window at My systems, with five saved systems and the picture, planets and place on the map of the highlighted one](../images/edit/my-systems.png)

The planets get new numbers in order, so a gap left by a deleted planet
closes. Asteroids take new names. A habitat keeps the name its colony
had, and so does a ring world section. A habitat that never had a colony
is named after the new system. No empire owns any of it. Its
archaeological sites start from the first chapter. With symmetry on, the
system is still added only once.

## Rename or delete a saved system

Click the system in the "Add a system" window. Rename, Export… and Delete
are under its facts. Deleting one can't be undone, but the systems you
already added from it stay in their saves.

## Share a system as a file

Export… writes the system to a file you can send to another player.

To add a file you were sent, open My systems in the "Add a system" window
and click Import…. You can pick several files at once. When you already
have a system with that name, the new one gets the next number.

## A system that needs a mod

A saved system can have things from a mod, such as planets, deposits,
anomalies or megastructures. When that mod isn't on, the row is marked
"Missing mod", and the pane says what is missing. You can still add the
system. In Stellaris 4.6.2:

- A planet or star of a type the game doesn't have can't be seen.
- A deposit, modifier or planetary feature it doesn't have is removed.
- An asteroid belt of a type it doesn't have looks like a rocky belt.

The app leaves out an anomaly, archaeological site or megastructure the game
doesn't have. Without your Stellaris folder, it leaves out every site and
flag.

Turn the mod on before you add the system to get all of it.

## Where the list is stored

Your systems are files in the app's data folder:

- Windows: `%APPDATA%\io.github.ianheinrich.galaxyforge\my-systems`
- macOS: `~/Library/Application Support/io.github.ianheinrich.galaxyforge/my-systems`
- Linux: `~/.local/share/io.github.ianheinrich.galaxyforge/my-systems`

An app update leaves them alone. The Windows uninstaller deletes them only if
you tick "Delete the application data", so export the ones you need first.
