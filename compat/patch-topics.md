# What a Stellaris patch can break

Find each topic the patch notes mention. Under it are the edits that write
that part of a save, by the names known-problems.json takes. Names in the
same bullet go together, so list them all in the entry.

A new building or event, or a changed number, rarely breaks an edit. Look for
things removed, renamed, replaced or made to work in a new way.

## Leaders, traits and the council

Dangerous: new or removed leader classes, a new level cap or way to gain
levels, reworked traits, or council seats that work differently.

- Level: `SetLeaderLevel`
- Age: `SetLeaderAge`
- Rarity: `SetLeaderTier`
- Immortality: `SetLeaderImmortal`
- Name: `RenameLeader`
- Traits: `AddLeaderTrait`, `RemoveLeaderTrait`
- Civics, which can bring a council seat: `AddCivic`, `RemoveCivic`
- Deleting a fleet, which takes its commander: `DeleteFleet`
- Hiring, adding and dismissing: `RecruitLeader`, `AddLeader`,
  `RemoveLeader`
- Moving a leader to another empire: `SetLeaderEmpire`
- Adding a paragon, with their species, event target, flags and any event
  that starts their story: `AddParagon`
- Adding Gray, by an event left waiting on the empire: `AddGray`

## Ethics, civics, government and factions

Dangerous: ethics or civics reworked, a new kind of government, or a new
number of ethics or civics.

- Ethics: `SetEmpireEthics`
- Civics: `AddCivic`, `RemoveCivic`
- A pre-FTL civilisation's age, which brings its civics and government:
  `SetPreFtlAge`

## Empire names, flags and colours

Dangerous: changes to the empire creator, flags or map colours.

- Name: `RenameEmpire`
- Flag: `SetEmpireFlag`
- Map colours: `SetEmpireMapColors`

## Technology and research

Dangerous: technologies removed or renamed, research areas changed, or a new
way to deal, queue or finish research.

- Technologies researched and the levels of repeatable ones:
  `SetTechnologies`
- What an empire is researching, its progress and its stored points:
  `SetCurrentResearch`, `SetStoredResearch`
- Adding a technology to the research options: `SetTechnologyOnOffer`

## Relics

Dangerous: relics removed or renamed, or a new place for an empire to keep
them.

- Adding, removing and moving a relic: `AddRelic`, `RemoveRelic`, `MoveRelic`

## Diplomacy

Dangerous: changes to wars, how they end, truces, subjects or the terms of
their agreements, federations and who may join or lead one, or new words or
limits for how good relations are.

- Ending a war, or taking one empire out of it: `DeleteWar`, `RemoveFromWar`
- Setting up a War in Heaven, by the game's own flags and events:
  `AddWarInHeaven`
- Ending a truce: `RemoveTruce`
- Adding or taking out a federation's member, or changing its president:
  `AddToFederation`, `RemoveFromFederation`, `SetFederationPresident`
- Freeing a subject, or giving it to another overlord: `SetOverlord`

## Resources, trade and deposits

Dangerous: a resource removed or replaced, or stockpiles or planet deposits
that work differently.

- What an empire has stored: `SetStoredResource`
- Deposits: `AddDeposit`, `RemoveDeposit`

## Pops, jobs, colonies, districts and zones

Dangerous: any rework of pops, jobs, colonies, armies or how a planet is
owned. A colony is linked to many parts of a save, so an edit that removes or
moves one can crash the game.

- Removing a colony: `RemoveColony`
- A species' traits: `AddSpeciesTrait`, `RemoveSpeciesTrait`
- Removing a pre-FTL civilisation, with its colonies: `DeletePreFtl`
- Deleting a planet or moon: `DeleteBody`
- Deleting a system: `DeleteSystem`
- Giving a system to another empire: `SetSystemOwner`
- Moving a planet to another system: `MoveBodyToSystem`
- A planet's class: `SetBodyClass`
- Habitats: `AddHabitat`
- Ring worlds: `AddRingWorld`, `DeleteRingWorld`

## Planets, moons and terraforming

Dangerous: planet classes added or replaced, terraforming reworked, or
planet modifiers, sizes or models that work differently.

- Adding a planet or moon: `AddBody`
- Deleting one, the save's own or one just added: `DeleteBody`
- Class: `SetBodyClass`
- Size: `SetBodySize`
- Model, ring and landscape: `SetBodyModel`, `SetBodyRing`,
  `SetBodyLandscape`
- Name: `RenameBody`
- Modifiers: `AddBodyModifier`, `RemoveBodyModifier`
- Orbit: `MoveBody`, `SetBodyParent`
- Moving a planet to another system: `MoveBodyToSystem`

## Asteroid belts, orbits and the system view

Dangerous: changes to belts, system size or how a system is drawn.

- Belts: `AddBelt`, `RemoveBelt`, `SetBeltRadius`, `SetBeltKind`
- Orbit lines: `AddOrbitalLine`, `RemoveOrbitalLine`
- System size: `SetInnerRadius`
- Moving a planet or moon: `MoveBody`, `SetBodyParent`

## Megastructures, orbitals, habitats and ring worlds

Dangerous: new build stages, a megastructure replaced or built in a new way,
orbital rings or habitats reworked, or a new limit on what a planet can have.

- Adding and removing: `AddMegastructure`, `RemoveMegastructure`
- Deleting one the save already had: `DeleteMegastructure`
- Moving: `MoveMegastructure`
- Changing its type or stage: `SetMegastructureType`
- Habitats: `AddHabitat`
- Ring worlds: `AddRingWorld`, `DeleteRingWorld`
- Edits that carry or delete what is in a system: `DeleteSystem`,
  `DeleteBody`, `MoveBodyToSystem`, `SetSystemOwner`

## Starbases, stations, borders and ownership

Dangerous: changes to starbases, outposts, mining and research stations,
sectors, vassals, occupation or how systems change hands.

- Giving a system to another empire: `SetSystemOwner`
- Deleting a system: `DeleteSystem`
- Deleting a planet, with its station: `DeleteBody`
- Moving a planet, with its station: `MoveBody`, `SetBodyParent`,
  `MoveBodyToSystem`

## Fleets, ships and armies

Dangerous: changes to fleets, ship design, fleet orders, armies or
reinforcement.

- Moving a fleet: `MoveFleet`
- Deleting a fleet: `DeleteFleet`
- Edits that take or hand over fleets: `DeleteSystem`, `SetSystemOwner`,
  `DeletePreFtl`

## Wormholes, gateways, hyper relays and the L-Cluster

Dangerous: a new way to travel between systems, or wormholes, gateways or
relays reworked.

- Wormholes in a save: `AddWormholePair`, `RemoveWormholePair`,
  `MoveWormhole`
- Gateways, relays and L-Gates: `AddMegastructure`, `RemoveMegastructure`,
  `DeleteMegastructure`, `MoveMegastructure`, `SetMegastructureType`
- What is in the L-Cluster: `SetLGateOutcome`
- Edits that touch every link of a system: `DeleteSystem`, `SwapSystems`

## Precursors, anomalies, archaeology and events

Dangerous: precursors handed out in a new way, a precursor or its chain
reworked, or changes to dig sites, anomalies, situations or relics.

- Precursors: `AddPrecursor`, `RemovePrecursor`
- Anomalies: `AddAnomaly`, `RemoveAnomaly`
- Dig sites: `AddDigSite`, `RemoveDigSite`
- A pre-FTL civilisation's age, with the situation that counts to the next:
  `SetPreFtlAge`
- What events look for: `AddFlag`, `RemoveFlag`, `AddEventTarget`

## Surveys, exploration and intel

Dangerous: changes to surveying, sensor range, intel or first contact.

- Surveyed planets: `SetSurveyed`, `SetSurveyedBodies`
- Revealed systems: `AddVisitedSystem`, `AddVisitedSystems`

## Galaxy generation, stars and new systems

Dangerous: new star classes, multi-star systems reworked, or changes to how
the game makes a galaxy or adds a system during play.

- Adding a system to a save: `AddSystemFromSpec`, `ReplaceSystemFromSpec`
- Removing a system added since the file was opened: `RemoveSystem`,
  `RemoveSystems`
- Deleting a system the save already had: `DeleteSystem`
- Star class: `SetStarClass`
- Name: `RenameSystem`

## The galaxy map and hyperlanes

Dangerous: changes to hyperlanes, travel time or where systems stand. These
have rarely changed.

- Moving systems: `MoveSystem`, `MoveSystems`, `RotateSystems`
- Swapping two systems: `SwapSystems`
- Height above the galactic plane: `SetSystemHeights`
- Adding hyperlanes: `AddLane`, `AddLanes`, `AddLanePairs`
- Cutting hyperlanes: `RemoveLane`, `RemoveLanes`, `RemoveLanePairs`,
  `IsolateSystem`, `IsolateSystems`
- Hyperlane length: `NormaliseLaneLength`, `NormaliseLaneLengths`

## Nebulae

Dangerous: nebulae, storms or cloaking reworked.

- Adding and removing: `AddNebula`, `RemoveNebula`
- Position and size: `MoveNebula`, `SetNebulaRadius`
- Name: `RenameNebula`
- Turbulence and clouds: `SetNebulaTurbulent`

## Dates, difficulty, crises and galaxy settings

Dangerous: new or replaced galaxy settings, or timers that work differently.

- The date, which moves every dated value in the save: `SetDate`
- Galaxy settings: `SetGalaxySetting`
- The L-Cluster outcome: `SetLGateOutcome`

## Scenarios and map modding

Dangerous: modding notes about static galaxy scenarios, system initializers,
spawn weights or script effects. Give the entry a game range and no save
range, because a scenario has no save version.

- Systems: `AddSystem`, `AddSystems`, `RemoveSystem`, `RemoveSystems`,
  `RenameSystem`
- Initializers: `SetInitializer`
- Scenario settings: `SetHeaderField`, `SetHeaderKeys`, `SetHeaderList`
- Empire spawns: `SetSpawnWeight`, `SetSpawnScript`, `SetHomeSystem`
- Fallen empire zones: `SetFeZone`, `SetFeLinks`, `SetFeLinkFlags`
- Wormhole pairs: `SetWormholePair`, `SetWormholeEnds`
- Prevented hyperlanes: `PreventLane`, `AllowLane`
- Ruins: `AddMegastructure`, `RemoveMegastructure`, `MoveMegastructure`
- Ambient objects: `AddAmbientObject`, `MoveAmbientObject`,
  `RemoveAmbientObject`
- System modifiers: `AddSystemModifier`, `RemoveSystemModifier`
