## What changed

<one or two sentences>

- [ ] A `changelog.d/` file describes the change, or this PR carries the `skip-changelog` label
- [ ] A bug fix comes with a test that fails without the fix
- [ ] A change to what the map or panels draw has been looked at in the running app
- [ ] A change players can see updates its page in `guide/` and its search questions

## In-game checks

Tick the ones this change touches; the game is the oracle for anything it reads.

- [ ] A moved system loads at its new position with its lanes intact and travel cost following the recomputed length
- [ ] An added lane is drawn and a fleet can jump it in both directions
- [ ] A cut lane is gone and the pathfinder routes around it
- [ ] An isolated system loads with no lanes
- [ ] The game's own re-save opens in the editor with the edits in place
- [ ] The app's view of a region matches the game at the same zoom: star colours, borders, names and emblems, and at system zoom the resource icons, fleet markers and starbase or bypass colours
- [ ] A nebula added, resized, moved, renamed or removed shows in-game with the members the editor listed
- [ ] A cut lane between two waystations ends the wayline and the game loads without complaint
- [ ] A scenario loads with the intended orientation (no mirrored galaxy)
- [ ] A scenario system with a new initializer or spawn weight spawns as written
- [ ] A prevented lane is not generated; an edited header key takes effect
- [ ] An edited scenario in a local mod is picked up by auto-reload while the app is open
- [ ] An L-Gate outcome set in the editor is the one that spawns when a gate opens
- [ ] A system given a new star class loads with that star drawn on the galaxy map and in the system view
- [ ] A single star body given a new type or size loads drawn that way in the system view, and a month passes cleanly
- [ ] An empire given new map colours shows them as its border and fill; one set back to flag colours shows those
- [ ] An empire given a new emblem, background and flag colours shows that flag in game, its ships take the new primary colour, and with Independent Map Color off its border and fill follow the new colours; the player's new flag shows on the load game screen
- [ ] A renamed AI empire shows its new name in game and keeps it after a government reform. The player's renamed empire shows its new name in game and on the load game screen. A pre-FTL civilisation shows the same age in the app as in game
- [ ] An empire's stored resources load as set: one raised, one it never held, one below 0 and one taken away. A month passes cleanly
- [ ] An empire given new ethics shows them, a civic added that doesn't fit shows as inactive, and a civic with a councillor removed is gone: its council seat is gone too, its leader is free, and a month passes cleanly
- [ ] An empire given technologies, one with a repeatable level, lists them as researched, and one taken away is gone. Research set to finish completes on the first day, a technology added to the research options is among the next ones the game gives, and a month passes cleanly
- [ ] An empire given a new relic and one moved from another empire shows both, the other empire no longer has the one that moved, a removed one is gone, and a month passes cleanly after a save and reload
- [ ] Two empires whose truce was ended have none and can declare war on each other, a freed subject has no overlord, one given to another overlord keeps its terms under the new one, and a month passes cleanly after a save and reload
- [ ] A renamed ruler and a renamed leader show their new names, a leader given a new age or level shows it, one with frozen ageing too, and all hold after a month and a save
- [ ] A trait added to a leader and one removed show in the leader's window, and a raised level's trait picks are offered there and can be taken
- [ ] An added system loads with its bodies, names and lanes; it can be surveyed, claimed and colonised, and survives a save and reload
- [ ] With the middle one of three added systems removed, the save loads, the renumbered system keeps its lanes and bodies, and it survives a save and reload
- [ ] In one 4.6 save the app wrote: a system the save already had deleted, one with a single lane and one in a nebula. The save loads, the systems and the lanes to them are gone from the galaxy map, and a month passes cleanly after a save and reload
- [ ] A deposit added to an uncolonised planet shows on its page in game, a removed one is gone, and both hold after a save and reload
- [ ] A deposit added to or removed from a colonised planet shows in game; districts over a lowered cap are demolished within a month, and a building or zone that needed a removed deposit goes
- [ ] A planet given a new size loads drawn at that size and a month passes cleanly
- [ ] An ocean world given the Ocean Paradise model shows that look in game, a planet whose initializer model was set back to Default shows its class's look, and both hold after a month and a save and reload
- [ ] An uncolonised planet given a new class shows it in game, with Colonize offered once it becomes habitable and gone once it becomes barren. A player colony given another habitable class keeps its districts and pops, and a planet with a model of its own shows the new class's look. A month passes cleanly
- [ ] A planet renamed shows the new name in game, its moons show it in theirs, and both hold after a save and reload
- [ ] A modifier added to a planet shows in the planet view with its effect, a timed one expires, a removed one is gone; a planet feature added both ways shows as a feature
- [ ] A dig site added to a planet shows in game and can be excavated, an event-only type too; a removed one is gone, one removed while a fleet excavates it too, and both hold after a save and reload
- [ ] A planet given its terraforming candidate modifier from the modifier picker offers terraforming once Climate Restoration is researched; with the modifier removed it no longer does
- [ ] A planet moved while a construction ship is still starting a megastructure at it gets the megastructure built over the planet's new place
- [ ] With Gigastructural Engineering, an asteroid given an Asteroid Industrial Site Candidate modifier from the modifier picker lets that site be built there; with the modifier removed it can't, and an asteroid that keeps another candidate still offers that one
- [ ] An anomaly added to a planet the player has surveyed shows in game and a science ship can research it; one added to a planet you haven't surveyed turns up when you survey it; a removed one is gone. Remove an anomaly the player had already found: the Situation Log has no entry left for it
- [ ] An added system rolled again loads as the new roll, with its name, position and lanes kept
- [ ] An added system renamed shows the new name on the galaxy map, its star, planets and moons
- [ ] A special layout placed in a save loads with its fixed bodies, flags and name
- [ ] A system added with a layout whose bodies have no orbit distance (a black hole system) loads with its planets where the app placed them, none on the star or on the orbit of the body before it, and a month passes cleanly
- [ ] A system added with Sol loads with each planet on the same side of the star, and Jupiter's four moons on the same sides of Jupiter, as in the game's own Sol (`testdata/4.4-early.sav`), and a month passes cleanly
- [ ] A nebula made turbulent or calm shows the change on its members in game
- [ ] A nebula added in a save draws its cloud over its members, and a system inside it is cloaked as the game's own members are
- [ ] The app's Sol from `testdata/4.4-early.sav` matches the game's Sol view: each planet on the same side of the star, the belts at the same radii, each moon about its planet
- [ ] Baxom (system 33) shows two stars either side of an empty centre with its planets circling the centre, and Alpha Centauri (system 278) shows the far companion's planets circling that star with their moons about them, as the game draws them
- [ ] In Sol, the system view's arrow to Alpha Centauri points where the game's own lane arrow does
- [ ] A scenario system with a `random` or unknown initializer opens in the system view with faint placeholder planets, which cannot be selected, rolled by the game's rules for its star, and the game rolls its own planets at generation
- [ ] In one 4.5 save the app wrote: a planet moved along its orbit, a planet with moons moved across orbits, a planet made a moon of a planet with a higher id, a moon detached, a belt added to a system without one, a belt's kind and radius changed, an inner radius moved, a companion star moved with its planets, a planet moved to orbit a companion star, a planet given a ring and one with its ring removed. Each body loads where the app drew it with its moons about it, the new moon is listed under its planet, the belt shows at its new radius and kind, the new ring shows and the removed one is gone, and all stay put after a month and a save and reload
- [ ] In one 4.5 save the app wrote: a planet added to an owned system, a planet added to an unowned system and a moon added to a planet. Each shows in game with its name, the moon under its planet. A science ship can survey the added planet and the added moon, and the added planet can be colonised once surveyed
- [ ] In one 4.5 save the app wrote: a planet with a moon, a colony, a planet with a station and a moon on its own moved to other systems, one placed at a chosen orbit, and a colony and a station moved into another empire's system. Each loads in its new system with its moons, pops and station, and the moon as a planet. The station passes to the other empire on load and the colony about a month later, and all hold after a save and reload
- [ ] In one 4.5 save the app wrote: a bare planet with moons deleted, a lone moon deleted, a colony removed with its planet kept (one with an orbital ring if the save has one), and a colonised planet deleted. The save loads, the deleted bodies are gone from the system view, the planet whose colony was removed shows uncolonised with no owner and can be colonised again, the empire's planet and army lists no longer show what went, and a month passes cleanly after a save and reload
- [ ] In one 4.5 save the app wrote: an AI empire's capital colony removed, a species' home planet deleted, a habitat deleted, a colony removed with an army or building under construction, an occupied colony removed, a fallen empire colony removed whose planet the system's citadel orbits, a moon with a mining station deleted, a planet with an unresearched anomaly deleted, a planet an event target names deleted and a planet with a dig site deleted. The save loads, and the first month passes with no crash: the empire picks a new capital or carries on without one, the queued construction is dropped or finishes, the citadel stays, the station is gone, the dig site is gone and a ship excavating it stops cleanly, and all of it holds after a save and reload
- [ ] In one 4.5 save the app wrote: a planet with moons, a feature and a deposit copied to another system, a colonised planet and an asteroid copied with it, a planet copied from another save, and a planet copied to a point in its own system. Each loads with its class, size, look, moons, deposits and name, the colonised planet's copy has no colony, and all hold after a month and a save and reload
- [ ] A natural wormhole moved in the system view loads with its ring at the new point, a fleet flies to that point and jumps through, and it stays put after a save and reload
- [ ] A wormhole pair added in a save loads with a wormhole in both systems and on the galaxy map, a science ship explores it, a fleet jumps through, and it stays after a save and reload
- [ ] A wormhole pair removed in a save loads with no wormhole in either system or on the galaxy map, and the game runs on for a few years without a crash
- [ ] In one 4.5 save the app wrote: a system raised, one sunk, a ripple of about 50 systems from the Height brush, and a system set back to flat. Each star sits at its height on the galaxy map with its lanes following, the flat one sits on the plane, and all hold after a month and a save and reload. A 3.x save given a height loads with that star raised
- [ ] In one 4.5 save the app wrote: a Hyper Relay inside the network, a Science Nexus, an Arc Furnace, a ruined Orbital Ring round a colony, a Dyson Swarm, a structure part-way through an upgrade and a ruined gateway deleted. Each is gone from the system view and the outliner, the Timeline still names the Nexus and its system, fleets route around the deleted relay with no broken bypass icon, the colony keeps its pops and is offered Build Orbital Ring, the furnace's planet shows, the Arc Furnace's mining bonus is gone from its system's planets and the Dyson Swarm's modifier from its star, and nothing comes back after a month and a save and reload
- [ ] In one 4.5 save the app wrote: two Hyper Relays in neighbouring systems, a gateway, a Dyson Sphere on a star, a Science Nexus owned by the player on a gas giant, a ruined Orbital Ring round a colony, an unowned ruined Dyson Sphere, an Arc Furnace and a Dyson Swarm. Each shows in game where the app drew it, a fleet routes through the relays, the gateway works with another, research appears from the Nexus, Repair is offered on the ruin, no second structure is offered on those bodies, the Arc Furnace's mining bonus shows on its system's planets and the Dyson Swarm's modifier on its star, nothing spawns, and all hold after a month and a save and reload
- [ ] In one 4.5 save the app wrote: a finished ring world with a colonised section, a fallen empire's home ring with its deep-space citadels, Lachium's mixed ring and a habitat deleted. The save loads, each system stays as left after a month, the colony's pops are gone, the citadels stay where they stood and orbit the star, and Build Ring World is offered again where the system's flag was cleared
