# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the version
numbers follow [Semantic Versioning](https://semver.org/). Entries under
Unreleased ship with the next release. `docs/maintaining.md` says how
a release is made.

## [Unreleased]

## [1.0.0] - 2027-01-02

### Added

- **Empires**
  - Give systems to another empire with the new Territory tool (T), or one at a
    time. Colonies, stations and armies go with them.
  - Change any empire's ethics, civics and stored resources.
  - Add or remove a species' traits.
  - Add, remove or set any empire's technologies and research, see why one isn't
    a research option, and browse them as a tree.
  - Add a relic to any empire, remove one, or move one from another empire.
  - Move a pre-FTL civilisation to another age, or remove it.
  - Survey or reveal systems, or the whole galaxy, for any empire.
- **Diplomacy**
  - See what empires think of each other and why, with their pacts, truces and
    wars, as a graph, a table or colours on the map.
  - End a war or a truce, or take one empire out of a war.
  - Free a subject, or give it to another overlord.
  - Change a federation's members and president.
  - Set up a War in Heaven between two fallen empires you pick.
- **Leaders**
  - Hire, dismiss or move leaders, and change their name, level, age, rarity and
    traits. You can make them immortal too.
  - Add paragons to any empire, or take them from another one.
- **Fleets**
  - See every fleet and its power in the system view, then move or delete one, or
    several at once. This works on guardians too.
- **Systems and planets**
  - Save a system to My systems and add it to your other saves, or share it as a
    file. Colonies, starbases and fleets stay behind.
  - See a large preview of a system, planet or moon before you add it.
  - Choose the landscape behind a planet, and give a star a different look.
- **The galaxy**
  - Change the crisis, difficulty, mid-game and end-game years, and the date.
  - Symmetry works in saves, not only in scenarios.
- **Backups and bug reports**
  - Restore a backup from the app, look at it on the map first, or protect it
    from being deleted.
  - Report a bug from the Help menu, without an account.
- **Command line**
  - `sgf check`, `sgf backups`, `sgf restore` and `sgf save-system`.

### Changed

- Saving checks the new file before it replaces your save, and stops if an edit
  broke something that could crash the game.
- If an edit turns out to be broken in your Stellaris version, it can be turned
  off without an update.
- Arranging systems into a shape keeps linked systems near each other, and each
  empire in one piece where it can.
- Planets that are occupied or have a megastructure can be moved.
- Empire borders, names and emblems look much closer to the game.
- The Empires tab shows each empire's flag, ruler and ethics, and an empire's
  page shows everything you can edit as cards.
- Deposits, traits, civics, megastructures and other long lists are chosen in
  large windows that say what each one does.
- Large edits to a late-game save use much less memory.
- All the new text is in every language. The translations are made by machine,
  so please report any that read badly.
- Checked with Stellaris 4.6.2.

### Fixed

- Deleting a system, planet or colony no longer leaves parts of it behind in the
  save.
- A planet that lost its colony earlier in the game can be deleted or changed.
- Moving a planet takes its Orbital Ring and the fleets there with it.
- A save with a damaged part opens, and the Issues tab names the part.
- Saving works while another program is reading the file, and includes the text
  you are still typing.
- A save exported for Paint a Galaxy keeps all its fallen empire zones.
- Scenarios that define variables such as `@core_x = 120` open.
- Planets of one class no longer all look the same in the system view, and black
  holes are as large there as in the game.
- Names match the game's for habitats, moons, asteroids and waystations.
- Menus and windows work better from the keyboard and with a screen reader.
- The map is sharp on a display scaled above 100%, and the window opens where all
  of it fits on the screen.
- On Windows, double-clicking the title bar of a maximised window restores it.
- On Linux, game data no longer reloads over and over.

## [0.31.3] - 2026-12-23

### Fixed

- You can keep editing while an update downloads. Galaxy Forge asks about
  unsaved changes just before it installs.
- On Stellaris 4.6 saves, removing a colony or deleting its planet tells you
  how many buildings go with it. Removing a deposit warns you if a zone or
  building there needs it.
- If Windows refuses access to a file, saving stops. Before, the file could
  be replaced without a backup.

## [0.31.2] - 2026-12-21

### Added

- You can add a Major Orbital or a Minor Orbital to a planet, moon or star
  without a habitat.
- With a mod that has four-star systems, such as Real Space, you can add a
  random one or build your own.

### Changed

- Every list of stars starts with the game's regular stars. More stars…
  opens the rest in a window you can search, with binaries, trinaries and
  the stars your mods add.
  - It is in the Shape tool, "Add system here", the star builder and the
    star fields in the Inspector.
- Random stars are now named "Random, as in the game", because they follow
  the game's own odds.

### Fixed

- Saves with a quotation mark in a species biography or a name, such as
  `12"`, now open.
- Renaming an empire or adding a habitat no longer damages the save when
  the name has quotation marks in it.
- Random stars, binaries and trinaries work with Real Space, in the Shape
  tool and in "Add system here".
- A long list of stars no longer pushes the Shape tool's Place button off
  the screen.

## [0.31.1] - 2026-12-19

### Fixed

- The Simplified Chinese translation uses the game's name for trinary
  stars, 三合星.

## [0.31.0] - 2026-12-19

### Added

- Localisation for German, Spanish, French, Polish, Brazilian Portuguese,
  Russian, Japanese, Korean and Simplified Chinese. Galaxy Forge uses the
  language Stellaris is set to.
  - The translations were made by machine, so there may be mistakes. To
    correct one, or to pick another language, click Language in the Help
    menu.

### Fixed

- Dig sites show the name the game gives them, such as "Tiyanki Grave
  Mound".
- In the Layers menu, an empire with several precursors lists them one
  under another.
- The window's close button stays in view when a scenario is open in a
  narrow window.

## [0.30.0] - 2026-12-17

### Added

- An empire can have more than one precursor. Its page in the Inspector
  lists each one, and the Add field gives it another.
  - The game helps only one of Vultaum, Yuht, First League, Irassian and
    Cybrex along when its chain stalls. The page names the ones this
    affects.
- A megastructure's page has a Type field that changes it to another stage
  or a related type, such as a Dyson Swarm into a Dyson Sphere.
  - It keeps its owner and place, and needs the game data loaded.
- A body in a save can keep an orbit line, so the line stays when the body
  changes class or is deleted.
  - Orbit lines in the system view now look as they do in the game, with
    none on stars, habitats and ring world segments.

### Changed

- You can add a megastructure to a planet, moon or star that already has
  one, or move one onto it. A body still takes only one orbital.

### Fixed

- Deleting an Arc Furnace from a planet that also has an orbital shows the
  planet again.

## [0.29.0] - 2026-12-12

### Added

- An empire's page in the Inspector has a precursor field. You can set any
  of the nine there until the empire makes progress on that precursor's
  chain.
  - Zroni, Baol, Jinxon and adAkkaria each start on a planet you pick. Each
    of these four can belong to only one empire in a galaxy, and the field
    names the empire that has it.
- You can add and remove flags on the galaxy, systems, planets and empires.
  A flag can go on every selected system or planet at once, or be painted
  across the map with the Flag brush (G).
  - Hover over a flag to see what it does and which event sets it. Tick a
    precursor on a system's page to put the system in that precursor's
    region.

### Changed

- The Precursors layer fills and names each precursor's region. Before, it
  put a ring on every star. Hover over the map to highlight the regions
  under the pointer.
- Star lists show a repeated star once with a count, such as "Class F Star
  ×3 + Class G Star".

### Fixed

- The Inspector and the star picker name the four stars of Stewart's
  Resolve. They used to say "Quaternary Stars".
- Systems with two or more stars that only events place now show every
  star when a mod replaces the game's star class file.

## [0.28.0] - 2026-11-26

### Added

- Delete a system your Stellaris 4.6 save already had, along with
  everything in it: planets, colonies, starbases, fleets, megastructures
  and wormholes. The confirmation lists what goes.
  - An empire's capital or starting system can't be deleted.
- Add ruined megastructures, ambient objects such as derelict ships, and
  system modifiers to a scenario's systems.
  - Drag a ruin or an ambient object to move it, or type its Distance and
    Angle.
- Move a megastructure that stands at its own point in a save, such as a
  Hyper Relay or a Gateway, by typing its Distance and Angle.
- Delete an L-Gate or a quantum catapult on its own in the system view.
- The user guide has a page for mod authors who write scenarios by hand,
  and a Roadmap page.

### Fixed

- The setup screen for a scenario made from a save has a Close button when
  your choices change nothing, where Apply was greyed out.
- A scenario system with two effect blocks shows and edits the last one,
  the one the game runs.
- Some megastructures added to a system nobody owns, such as a Science
  Nexus, were black in game. Delete one and add it again to fix it in a
  save.

## [0.27.9] - 2026-11-25

### Fixed

- Deleting a megastructure no longer deletes the colony on its planet. A
  Galactic Hall, or a structure on a colonised habitat, used to delete the
  colony too.
- Galactic Halls no longer appear in Add megastructure. One added from there
  had no Ideology and no modules.
- In Stellaris 4.6 saves, deleting a megastructure clears it from its
  planet. Galaxy Forge will refuse to move a planet with a megastructure
  or change its class (for now).

## [0.27.8] - 2026-11-20

### Fixed

- Saves that crash on load because of a wormhole pair or gateway added
  with Galaxy Forge before 0.27.4 show an error in the Issues tab.
  - To fix a wormhole pair, click Renumber beside the error. To fix a
    gateway or hyper relay, delete it and add it again.

## [0.27.7] - 2026-11-17

### Fixed

- A planet's Class list now offers the Shrouded World. The Add planet and
  Add moon menus list it too, along with the Shattered and Broken Worlds.

## [0.27.6] - 2026-11-06

### Fixed

- Add system works on saves that used to fail with an error about the
  save's last system. You still can't add a new system to a save with a
  real gap in its system ids.

## [0.27.5] - 2026-11-03

### Added

- Experimental support for Real Space - System Scale. Planets, stars and
  megastructures in the system view are the size they are in the game next
  to their orbits. Before, they looked about six times too large.

### Fixed

- Systems from a mod that writes its star lists the older way, such as
  Hypothetical Stars, get the right star in the scenario view and when
  added. Before, they showed a G star.

## [0.27.4] - 2026-11-01

### Fixed

- Adding a gateway or a wormhole pair no longer makes some later-game
  saves crash while they load.

## [0.27.3] - 2026-10-29

### In memory

- Rest in peace, Sir Patrick Stewart (1940–2026). Picard is a big part of
  why a lot of us wanted to explore the galaxy in the first place.
  Engage.

### Added

- You can choose the folder that holds your Stellaris mods and saves, on
  the "Before you start" card or in the Game data panel.
  - Galaxy Forge warns you when that folder has no mods.

### Fixed

- Galaxy Forge finds your mods and saves in a moved Stellaris folder
  that the game's launcher settings point to.

## [0.27.2] - 2026-10-24

### Changed

- The Open screen now shows your latest save at the top, highlighted.

### Fixed

- Add modifier lists the markers mods put on planets, such as
  Gigastructural Engineering's Asteroid Industrial Site Candidates.
- A megastructure whose construction has only just started now moves with
  its planet when you move the planet.
- The Open screen now updates when the game writes new saves while Galaxy
  Forge is open.
- The Open screen's filter can now find saves by file name.
- The undo list and the Issues tab name systems as the game does.

## [0.27.1] - 2026-10-20

### Fixed

- Modded stars placed by events, such as Gigastructures' class O star, now
  show in the Add system menu.
- The loading bar for game data looks better and shows progress more
  accurately.

## [0.27.0] - 2026-10-18

### Added

- Add binary and trinary systems to a save, rolled as the game would or
  built from the stars you choose.
- More of the game's unique and special systems can be added to a save,
  including clusters such as the Junk Ratlings and the Legendary Leader's
  sites.
  - They come with their anomalies, dig sites and ruined megastructures,
    and are chosen from a searchable list.
- Rotate a selection of systems around a point.
- Swap two systems. They trade places, hyperlanes included.

### Changed

- The Inspector's page for several selected systems is tidier.
- New hyperlanes form clusters the way the game's do, unless you turn
  that off.

## [0.26.1] - 2026-10-14

### Added

- Square and hex grids can line the shape's edge with systems too.

### Changed

- The update window is larger, and shows the notes for every version since
  yours.

### Fixed

- Moving or resizing a large shape before you place it is much smoother.

## [0.26.0] - 2026-10-14

### Added

- The Shape tool (O) places a whole shape of systems at once, in saves and
  scenarios. It has circles, lines, polygons, rectangles, stars, swirls and
  the game's galaxy shapes.
- Arrange selected systems into a shape, such as a ring or a grid.
  Right-click a selection and choose Arrange.
- The Spread brush (R) evens out the spacing of systems. Hold Alt to pull
  them together instead.
- Generate lanes like the game: new lanes form small clusters of systems
  with a few lanes between them, like the game's galaxies.
- Every option on the brushes and the Shape tool has a tooltip.

### Changed

- You can add systems past the edge of the galaxy, out to half again its
  size.
- Lane density now changes the number of lanes evenly along the whole
  slider.
- Systems you've added are marked with a small, faint plus.

### Fixed

- Adding systems to a save no longer gets slower as you add more.
- The Add megastructure dialog opens faster with big mods.

## [0.25.1] - 2026-10-13

### Added

- Add Gigastructural Engineering's Equatorial Shipyard. Choose whether to
  remove the planet's moons, as the game does, or keep them.

### Fixed

- Gateways, Hyper Relays and L-Gates you add now go where you click.
- The pictures in the Add megastructure dialog load much faster, and
  ring-shaped megastructures are easier to see.
- Messages about megastructures are clearer, such as why one can't be
  added or moved.
- Large resource amounts in the system view no longer overlap.
- Dragging a megastructure no longer stutters. It turns to its new facing
  when you drop it.

## [0.25.0] - 2026-10-13

### Added

Saves

- Megastructures are now fully rendered in the system view, using their game
  models.
- Add, move and delete megastructures, including ring worlds, with support for
  Gigastructural Engineering.
  - Add megastructures at any construction stage or ruined.

Scenarios

- The system view shows what each system's initializer places and what the
  game can roll for its planets.
- Open a script file in your own text editor, such as VS Code, at the line
  you're looking at.

Both

- When a file you have open is updated outside Galaxy Forge, the updates now
  show in the app, or it asks first if you have unsaved changes to that file.
- Search finds star types, such as `pulsar`.

### Fixed

Saves

- Dragging a planet now moves its stations and megastructures with it in game.

Both

- The system view sizes planets and stars by class, as the game does.
- Keys pressed in a dialog no longer change the map behind it.

## [0.24.0] - 2026-10-07

### Added

- The user guide is much bigger and has moved to a dedicated website:
  [ianheinrich.github.io/stellaris-galaxy-forge](https://ianheinrich.github.io/stellaris-galaxy-forge/).
  - It covers a lot, so use the search to find what you need. It finds
    the right section when you use a different word for it, such as
    "Z coordinate" for system height.
  - Help → User guide opens it, and the Issues tab, the main dialogs and
    the brush bars have a "?" that opens the page about them.

## [0.23.0] - 2026-10-07

### Added

- Copy and paste planets, within a save or from one save to another.
- Edit several planets in a system at once: size, class, ring, deposits
  and modifiers.

### Fixed

- Moons no longer have a Ring checkbox.

## [0.22.1] - 2026-10-06

### Fixed

- A planet or moon added after deleting one no longer shows twice.

## [0.22.0] - 2026-10-06

### Added

- Improved experience for converting saves into static galaxy scenarios,
  with a setup screen.
  - Choose what the new game keeps, from starting positions to fallen
    empires, and see the result on the map before you apply it.

### Changed

- A scenario made from a save starts New Game with that save's settings.

### Fixed

- Empires on a plain scenario start on a homeworld their species likes, at
  the usual size and with the usual starting deposits.

## [0.21.0] - 2026-10-05

### Added

- Better support for big mods such as Planetary Diversity and
  Gigastructural Engineering. Modded planets show their art, and the class
  picker and Add system's Special menu list what these mods add.
- Long pickers have a filter box.
- Planets, moons and stars can be opened in the system view from the
  inspector.

### Changed

- Pickers and modifiers show their effects in a card beside the list.
- The inspector is tidier, and stations show the resource they gather.

### Fixed

- Fixed false star warnings in Gigastructures systems.
- Fixed the Issues tab after Open save as scenario.

## [0.20.1] - 2026-10-04

### Changed

- The scenario planet page in the Inspector now has the same layout as a
  save planet's, with deposits grouped by type and an About section.
- The undo list now names each system by its name and number.
- The command line now applies edits from JSON files with `sgf apply`,
  which replaces the one-edit commands such as `sgf move` and `sgf lane`.
  `sgf add-system` and `sgf add-body` no longer need `--generate` or
  `--roll`.

### Fixed

- Fixed planets orbiting the second star of a binary system being treated
  as moons. They can now have moons and use the planet-only classes.
- Fixed the system view letting you drag a moon onto a habitat or another
  moon. It now refuses, as Add moon does.
- Fixed modded asteroids showing as round planets in the system view.
- Fixed anomaly descriptions losing words on the planet page and in Add
  anomaly.
- Fixed an empire's Data tab not updating after you rename it or change
  its flag.
- Fixed planet sizes missing from a scenario system's Planets list and
  Initializer section, and from the initializer browser.
- Fixed changes to a mod's deposits, anomalies, terraforming, game rules
  or galaxy settings not showing until you restarted the app.
- Fixed a save renamed to `.txt` opening as a scenario. It now opens as a
  save.
- Fixed the map freezing with mods that set the empire name width to zero
  or less.

## [0.20.0] - 2026-10-04

### Added

- Added system heights to saves. Raise or lower systems in the Inspector,
  or paint them with the new Height brush (H).
- Added a Tilt slider to view the map at an angle like the game's
  camera.
- Added a Heights layer that marks raised and sunk stars.

### Fixed

- Fixed the way empire borders are drawn, and empire name placement, to
  be more like the game.
- Fixed hyperlanes between two Hyper Relays to be thicker.
- Fixed empire names built from a species name to use the game's
  adjective, such as "Hissman Consciousness".

## [0.19.0] - 2026-09-29

### Added

- Add planets and moons to a save's systems, or delete them. Right-click
  in the system view to add or delete one. A new planet gets its size
  and deposits from the game's rules. Stars and ring worlds can't be
  deleted.
- Change a planet's class from its page, such as turning a barren world
  into an ocean world.
- Change a planet's skin separately from its class.
- Delete a colony without deleting the planet.
- Add or remove anomalies and archaeological dig sites on a planet's
  page.
- Add or remove wormhole pairs in a save by selecting two systems and
  right-clicking.
- Wormholes are now visible in the system view, and can be moved to new
  positions within the system.
- In the system view, a planet's name shows its megastructures, dig
  site, anomaly and pre-FTL civilisation.
- Support for Paint a Galaxy's latest update. Reserved seats can be
  named Alpha to Omega.

### Changed

- Preferred seats are now 1st Player seats, to match Paint a Galaxy's
  latest update. Maps you already made need no changes.
- The recent list keeps your last 10 files, shows the names you gave
  your saves and drops files you've deleted. It has a Clear button.
- Descriptions of deposits, modifiers and dig sites show under their
  lists instead of as hover tips.
- Shattered worlds look broken apart in the system view.
- You can add systems and planets to Ironman saves.

### Fixed

- In a save converted for Paint a Galaxy, an AI placed ahead of you can
  no longer take your seat.
- Moving a planet with its System field shows the new system, centred on
  the planet.

## [0.18.0] - 2026-09-28

### Added

- Edit a save's planets directly from their pages. Rename them, change
  their size, and add or remove deposits, blockers, and modifiers.
  Colonies can be edited too. The page warns you when an edit will cause
  the game to remove something, such as districts that exceed a lowered
  cap.
- Rename an empire directly from its page in the Empires tab in the
  Inspector.
- A planet's page now shows any anomaly waiting on it, and a pre-FTL
  civilisation's page shows its age.
- When the Details layer is enabled, the system view shows which planets
  are colonised, along with their owner's flag.
- The Points of Interest layer can now highlight Contingency hubs, the
  Horizon Signal, holy worlds, and Cutholoids. These are off by default
  and can be enabled from the Layers menu.
- The galaxy page for a save now shows its game setup, including the
  crisis and end-game year, as well as whether the Kaleidoscope will
  appear.

### Changed

- The Terraforming Candidate checkbox has been removed. Add the
  candidate modifier from the Modifiers section instead.
- Saves now open with the map border and L-Cluster guide enabled.
- Habitats, ring worlds, and broken planets look sharper in the system
  view. Tomb worlds now show their surface.

### Fixed

- Exporting a save for Paint a Galaxy now keeps Contingency hubs near a
  fallen empire.

## [0.17.0] - 2026-09-28

### Added

- Move planets to another system in a save. Ctrl- or Shift-click
  planets in the system view to select several, right-click to cut
  them, then right-click another system to paste. Paste works on the
  galaxy map and inside the other system's view.
  - A planet takes its moons and its own mining or research station
    with it. Other fleets stay where they are.
  - In the system view, a single planet lands where you right-click.
  - A moon moved on its own becomes a planet.
  - A colony or station moved into another empire's system goes to
    that empire. A station changes owner when the save loads, and a
    colony about a month later. The paste menu warns you first.
  - The planet page has a System field for moving one planet.
  - Stars, planets with a megastructure and occupied planets can't be
    moved.
- Change an empire's flag on its page: the emblem, the background, and
  the primary and secondary colours. Emblems and backgrounds from your
  mods are listed too.
- The Precursors layer shows where each precursor's anomalies can turn
  up in a save. Each precursor has its own ring colour. A system two
  precursors share shows a split ring. A system no precursor reaches
  shows a grey ring.
  - The Layers menu lists each precursor with its number of systems.
    Click the eye beside one to hide it.
  - Search finds systems by their precursor, such as "Vultaum" or
    "First League".

### Fixed

- The Independent Map Color checkbox on an empire's page now works as
  it does in game. With it off, the map uses the flag colours and the
  page shows them.

## [0.16.0] - 2026-09-27

### Added

- Edit a system's layout in a save from the system view. Scenarios
  can't be edited this way yet.
  - Drag planets, moons and companion stars to new orbits.
  - Drop a planet on another planet or star to make it orbit that body.
  - Add, move and remove asteroid belts, and change their kind.
  - Give a planet a ring or take it away.
  - Lock a body to what it orbits so a drag can't move it elsewhere.
- Each kind of asteroid belt looks different in the system view.
- The Issues tab lists bodies that stand in the same place.

### Changed

- The Terraforming checkbox's hint names the techs and ascension perks
  your empire needs.
- Faint planets in a rolled scenario system follow the game's rules for
  its star.

### Fixed

- A scenario system with the Previously Terraformed layout shows one
  star, not two.
- Small fixes to the system view's tooltips, labels, status bar and
  undo.
- A planet that keeps a terraforming candidate from an earlier class
  shows the Edit mark.

## [0.15.0] - 2026-09-26

### Added

- Double-click a system, or select it and press M, to open the system
  view. It shows the star, the planets on their orbits, their moons and
  the asteroid belts. Esc, M or the Galaxy link at the top left returns
  to the galaxy map.
  - Planets show their surface, atmosphere and rings, lit from their
    star.
  - Stars show their surface in their class's colours, taken from your
    game files. Pulsars have their beams and swirl of haze. Neutron
    stars have their jets and wisps. Black holes are black with their
    swirl round them.
  - Each body's name sits under it. A colonised planet's name has a bar
    in its owner's colour. With System details on, the body's resources
    show under its name.
  - A system inside a nebula shows faint clouds behind it.
  - Names, System details and Nebulae have their own settings in the
    system view. The other layer buttons and the galaxy's tools are
    hidden there.
  - Orbit radii, on key 2 in the system view, labels each orbit with
    its radius. A selected body shows a line out to it with its radius.
  - Click a body to open its page in the Inspector. Green arrows at the
    edge point along each hyperlane. Double-click one to go to the next
    system.
- Scenario systems open in the system view too.
  - Each shows one example roll of what its initializer sets, with each
    body placed within its ranges. Roll again, next to the system's
    name, rolls another.
  - Select a body to see its distance range as a band and its angle
    range as a wedge. What the distance and angle are measured from is
    outlined in blue.
  - A body's page lists its orbit step, its angle step and whether it
    has a ring. The angle step names the body it turns from. Click the
    name to go to that body.
  - A system with no initializer shows faint placeholder planets. The
    game rolls its planets when the game starts.
- Add system lists Sol and more of the game's named systems, such as
  Barnard's Star, New Bratulla, the Great Wound, Vultaumar and Tiyana
  Vek. They come without their empires, pre-FTL civilisations, guardians
  and fleets. Sol has the Solar System's planets and moons, with their
  names and models. Earth is an uncolonised continental world and no one
  lives there.

### Changed

- Symmetry is on Shift+M. M now opens and leaves the system view.

### Fixed

- Planets and moons of an added system are placed round their star and
  planet as the game places them. An added Sol has each planet and moon
  on the same side as in a new game.
- Planets of an added system no longer line up in a row when the game
  leaves their positions to chance.
- Added black hole systems, and other layouts that leave a planet's
  distance to chance, no longer put a planet on the orbit of the one
  before it or on its star.
- An added Big Rip system's desert world no longer rolls blockers. The
  game leaves them off that world.
- The Inspector shows a system's inner and outer radius when the save
  writes them with decimals.

## [0.14.1] - 2026-09-25

### Changed

- Hyper relays no longer show the megastructure icon beside a system's
  name. On the Bypasses layer, the square that marks a relay is much
  fainter.

### Fixed

- On the Waylines layer, each waystation's level now shows when zoomed
  out. Zoomed in, the station has only its white ring.

## [0.14.0] - 2026-09-25

### Added

- Barren, frozen, toxic and grey goo planets have a Terraforming
  candidate checkbox on their page. It does what the console's
  `add_modifier` does. The planet can then be terraformed with Climate
  Restoration, plus Hydrocentric for frozen worlds or Detox for toxic
  ones. In a system's planet list, these planets show an Edit mark.
- On the command line, `sgf add-system --generate` can roll the new
  system again before saving. `sgf nebula add` picks a name from the
  save when you leave one out.

### Changed

- A system added inside a nebula joins it, with the nebula's cloud and
  cloaking.
- Added systems roll their deposits with the game's own minimums. A
  habitable world no longer always gets a blocker.
- The planet page shows the yields of Dragon Hoard and the artifact
  deposits.
- The dock's tabs move onto a second row when the dock is narrow, so
  their names are no longer cut off.
- The L-Gate, a nebula's name and radius, and a system's position use
  the same edit boxes as every other field.
- Auto-reload picks up more of a mod's files, including its deposits,
  planet and star classes, modifiers and name lists.
- The export report and the add-system picker use the game's names for
  mods and star classes.

### Fixed

- Del and Edit → Delete remove a system you added to a save.
- Opening a save no longer turns symmetry off the next time you start
  the app.
- Pinned searches past the sixth no longer hide the rings of the first
  six.
- Without game data, planet lists and pages show class names such as
  "Tropical World", and stars keep their Edit mark.
- A mod's ordinary systems no longer show the Unique badge.
- Adding a marauder clan right after a paint stroke no longer fails.
- Arrow keys no longer drop presses when you nudge a selection quickly.
- A system's issue ring shows its worst issue.

## [0.13.0] - 2026-09-25

### Added

- You can add star systems to a save. Right-click empty space and pick
  "Add system here" for a random system, or one around a star you choose.
  It comes with planets, moons, asteroid belts and deposits, rolled from
  the game's own rules at the save's resource abundance. Adding systems
  needs game data and a Stellaris 4.x save that isn't Ironman.
  - The new system opens on its page. Until you reopen the file you can
    roll it again, change its star, rename it or delete it. A small green
    plus marks it on the map.
  - Right-click a selection to delete every system in it that you added.
    The save's original systems cannot be deleted.
  - You can also add the game's unique systems, such as Zevox.
- Planets, moons, stars and asteroids in a save have their own inspector
  page. It shows deposits with the game's art and what each one gives,
  blockers and what clearing them costs, modifiers, moons, and a summary
  for colonies.
- A save system's planet list shows how far out each body orbits.

### Changed

- "New nebula here" places the nebula straight away, using names from the
  game's own name-lists. You can rename it on its page. Once the names run out,
  or in a scenario without game data, it's called New Nebula.
- Symmetry is disabled for saves.
- The Connect brush says when the lane density is too low to add any
  lanes.

### Fixed

- Nebulae added in the editor now show the 'cloud' graphics inside their systems and
  correctly hide ships, as the game's own nebulae do. A system that joins or leaves
  a nebula gains or loses both.
- A planet's orbital station link opens the station, not an unrelated
  ship.
- The update screen formats release notes with their headings and
  bullets.

## [0.12.0] - 2026-09-24

### Added

- A system's stars can be edited in a save: type and size per star, or
  one star class for several selected systems at once.
- Binary and trinary systems show each of their stars on the map.
- In a Stellaris 4.5 save, an empire's map colours can be picked from
  its inspector page.
- The inspector has a Back button, and fields you can edit have an
  outlined style.

### Changed

- The L-Gate outcome is hidden again each time you open a save.

### Fixed

- Hyperlanes can be added and removed in saves from Stellaris 3.4 to
  3.9.
- Waystations no longer clutter the whole-galaxy view or get dimmed
  under empire territories.

## [0.11.1] - 2026-09-23

### Changed

- Saves open with the Star classes and Colonies layers on.

### Fixed

- "Reset layers to defaults" no longer makes every later document open
  with the layers of the one that was open at the time.

## [0.11.0] - 2026-09-23

### Added

- Search finds systems by what is in them, such as "salvager", "gaia",
  "l-gate" or "leviathan". Every match is highlighted on the map.
- Pinned searches. Pin a search and its systems are highlighted in their
  own colour on every save you open.
- The Galaxy panel can reveal which L-Gate outcome the save rolled, and
  change it until a gate opens. It stays hidden until you click Reveal.
- Save asks before replacing a file that changed on disk since you
  opened it, for example after Stellaris autosaved over it.

### Changed

- Preventing lanes in a scenario is done from the map's right-click
  menus instead of the Inspector. It follows the symmetry mode.
- A crash or power cut during a save can no longer leave a half-written
  file behind.

### Fixed

- Salvager Enclaves are labelled as such on the map instead of just
  "Enclave".

## [0.10.1] - 2026-09-23

### Changed

- Alt on the Erase brush with "Lanes only" connects lanes instead of painting systems.
- Delete removes the selected systems on a scenario, one or several, after a confirm. Edit > Delete does the same.
- Shift+F with a nebula selected frames the nebula.
- `sgf export` names a scenario after the output file, as the app does. `sgf gamedata` reports the largest galaxy size and the Paint a Galaxy mod's status.

### Fixed

- The system selected after painting or adding one could be the wrong one.
- The Open screen asked its questions in a different order from the File menu, and asked the Paint question for a painted scenario outside the mod's folder.
- After a failed open the inspector could still show the previous document.
- A Join that left islands apart reported it as an error. "View issues" saved the dock's state as a preference.
- Removing a system after renaming or moving it left an empty line in the scenario file. A Paint seat with a hand-edited value above its range is now folded into range.
- The warning after adding an isolated system names the system, and the selection summary no longer says "1 lanes".
- The brush circle follows Alt without a pointer move, and switching tool by key clears the hover hints.
- Errors while watching the game files show in the status bar instead of being missed.

## [0.10.0] - 2026-09-22

### Added

- Brushes for building galaxies by hand. In a scenario, Paint scatters
  systems as you drag and joins them with hyperlanes, and Erase removes
  them. Connect and Cut draw and remove hyperlanes in saves too. Each
  stroke is one undo step.
- Symmetry mirrors or rotates your edits about the galaxy centre, 2 to 8
  ways. Adding, moving and deleting systems, lanes, initializers and
  brush strokes all repeat. Pick it from the button under the tools.
- Join islands links separate clusters of systems into one galaxy.
- Delete several selected systems of a scenario at once.
- A filter box for long selections.
- The Issues panel warns when a scenario has far more systems than the
  game's largest galaxy, or uses an initializer more times than the game
  allows.

### Changed

- A tidier window. The top bar is one row with File, Edit, View and Help
  menus, and it replaces the window's title bar. Tools, undo and redo sit
  on a strip down the left of the map.
- Dragging on empty space draws a selection box.
- The Open dialog is rebuilt. Tabs split saves from scenarios, saves are
  grouped by empire, and a details panel describes the selected file.
- Opening a scenario handles Paint a Galaxy more clearly. It asks before
  editing a plain scenario for the mod, and warns when the mod is off.

### Fixed

- Large scenarios stay quick. They open faster, and painting, deleting
  and selecting thousands of systems no longer freezes the editor.

## [0.9.0] - 2026-09-22

### Added

- The Windows installer, the portable app and the `sgf` command-line tool
  are signed. Windows no longer warns that the publisher is unknown.

### Changed

- The Issues tab says what each issue is, what it costs you in game and
  how to put it right. Hovering a flagged system on the map shows the
  same words.
- Issue headings drop the internal code in front of them and no longer
  run off the edge of the panel.
- Saving a map with issues offers a third choice, View issues. It takes
  you to the list and leaves a bar there with Save anyway on it, so you
  can read what was flagged and then save without starting over.
- The filter buttons read "From my edits", "Already in the save" and
  "Everything".
- A marauder clan's two other systems are called outposts rather than
  raid bases, in the inspector and the Issues tab alike.
- A system's Hyperlanes list cuts one lane at a time. This is the only
  way to remove a lane the map cannot draw, such as one from a system
  to itself.

### Fixed

- A system a wormhole reaches is no longer reported as having no
  hyperlanes, and nor is one whose gateway is open when another gateway
  is open elsewhere. A system reached only by its L-Gate is now a note,
  since the L-Gates may never be opened.
- A hyperlane the save lists twice is reported once instead of once per
  end, and as a note. Stellaris writes these duplicates itself and they
  do no harm.
- Empire seats that the Paint a Galaxy export has already given a
  generic start are no longer flagged as needing one.
- Right-clicking no longer opens a menu offering Back, Refresh and
  Print. The map, the panels and text boxes keep the menus they had.

## [0.8.0] - 2026-09-22

### Changed

- Empire borders and fills use the map colours set in Stellaris 4.5's
  empire creator. Empires without map colours keep their flag colours.
- Adding a marauder clan from the map, or the raid bases a marauder home
  is missing, is a single undo step.
- The "Listed under shapes" row in Game setup is renamed "Supported
  shapes", and the note after saving into Paint a Galaxy no longer tells
  you to choose Elliptical. The game's new-game screen treats a static
  map as a galaxy size and never asks for a shape.

## [0.7.0] - 2026-09-21

### Added

- Full Paint a Galaxy integration. This mod fixes native Stellaris spawn
  issues, ensuring custom empires actually appear. The editor now tracks
  your installation, supports all mod-specific data, and automatically
  saves scenarios to the correct directory.
- Custom Fallen Empire placement. Create, move, and configure Fallen
  Empire zones. Connect them to your network by manually drawing
  hyperlanes or letting the mod auto-link to the nearest systems.
- Native Marauder clans. Spawn clans in empty space or across three
  selected systems without needing any mods. The map displays them
  exactly as the game does, complete with black borders and skull
  emblems.
- Turn finished saves into fresh scenarios. Export an existing save to
  create a custom scenario that retains the original Fallen Empires and
  inherits the previous game's settings. The United Nations of Earth
  starts at its old capital. Any other empire's old capital is the
  likeliest start, not a certain one.
- In-editor game setup. Configure galaxy shapes and entity counts for new
  scenarios directly in the app. An "Update counts" button automatically
  syncs these values based on your current map.
- Save validation. The editor now prompts for confirmation before you
  accidentally save a map with unresolved issues.
- UI enhancements. Added visual guide layers for the map edge and
  L-Cluster, alongside detailed hover tooltips for all map icons.

### Changed

- Moving a system on a save with many empires no longer hitches on
  release. The territories are recomputed in a worker and the outlines
  follow a beat later. The recompute itself is cheaper too, since only
  the pieces of territory near the moved system are rebuilt.

### Removed

- The "Reserve for a human player" and "Reserve for the AI" checkboxes
  on a spawn point, and the `sgf spawn reserve` command. The game does
  not evaluate `is_ai` while it lays out a galaxy, so the modifier the
  editor wrote never held a seat for anyone or barred anyone from it. A
  spawn point is now a spawn point for any empire. A modifier already in
  a file is kept and listed as written.

## [0.6.1] - 2026-09-20

### Changed

- Backups are capped at eight per file: the original, the three newest
  and four spread over the time between. Older ones in between are
  deleted as new ones arrive.
- A save that changes nothing writes nothing and makes no backup.

## [0.6.0] - 2026-09-20

### Added

- The app checks for a newer release at launch and shows a badge. The
  dialog installs and restarts, opens the releases page, skips the
  version or leaves the decision for later.
- The Help menu adds the app's version, a manual check and a switch for
  the check at launch.

## [0.5.2] - 2026-09-20

### Changed

- A nebula is moved by dragging its ring, and resized only by the four
  handles that appear on the ring once it is selected. Its name and
  centre marker now just select it. A nebula whose name sits on a star
  could not be dragged without moving the star first. The cursor shows a
  move arrow on the ring and a resize arrow on a handle.

## [0.5.1] - 2026-09-20

### Changed

- The open screen's footer carries a "New scenario…" button and a
  "Browse…" button beside one sentence about opening a save as a save or
  as a scenario, in place of the keyboard hints and the two rows at the
  end of the list.
- A save opens with hyperlanes, systems, names, system details, empires
  and nebulae drawn, and every other layer off. Layers you switch on
  yourself still stay on across opens. Reset to defaults restores the
  set for the kind of document that is open. Scenarios keep their
  defaults.
- The open screen no longer lists dynamic scenarios (the game's own
  `setup_scenario` files and any other `.txt` without a
  `static_galaxy_scenario` block), which the editor cannot open. A static
  scenario that fails to read is still listed with the reason.

## [0.5.0]

### Added

- A new scenario can start from a blank canvas, a day-one save or a
  Paint a Galaxy export.
- Waystations, waylines, gateways and L-Gates are drawn on the map.
- A spawn point can be reserved for the AI as well as for a human
  player.

### Changed

- Moving a nebula in a save moves only the cloud. Its systems stay
  where they are.
- The layer group buttons switch a whole group on or off, and the layers
  you pick are remembered.
- More of the app can be used from the keyboard, and edits no longer
  wait for a search or the inspector.
- Bypass icons and leviathan names come from your install's files.

### Removed

- The search box's command mode. Every command it listed is in a menu
  or on a key.

### Fixed

- A scenario named with a quote or a backslash no longer writes a file
  the game cannot read.
- A mod that redefines a vanilla country wins over vanilla, as it does
  in the game.
- Day-one scripts no longer claim systems they might not match, and
  scripted wormholes pair with the right systems.
- Many smaller fixes to undo, nebulae, labels, layers and game data
  reloads.

## [0.4.0]

### Added

- Systems that scripts or day-one events give to an empire are drawn as
  its territory.
- The inspector opens planets, fleets, starbases, megastructures and
  systems with their contents and source text.
- A scenario's header keys, spawn points, prevented lanes and nebulae
  can be edited.
- Wormholes and gateways that a scenario's scripts place are drawn on
  the map.
- Game data reloads itself when its files change.
- Releases are published on GitHub.

### Fixed

- A leviathan's system no longer draws as an empire when a save is
  opened as a scenario.
- Empire flags that use mod colours draw on the map.

## [0.3.0]

### Added

- A new layout with a tabbed dock, a top bar with search and layer
  toggles, and a status bar.
- Static galaxy scenarios open, edit and save like saves. In a scenario
  you can also add, delete and name systems and pick their initializers.
- An initializer browser with search, filters and a preview of what each
  one spawns.
- A search palette finds systems, empires, planets, fleets, stations and
  nebulae by name.
- The Open screen lists recent documents, your campaigns and every
  scenario from your mods and the install.

### Changed

- The middle mouse button pans the map. A left drag on empty space
  draws a selection box.

### Removed

- The editing lock. A drag always moves a system.

## [0.2.0]

### Added

- The map uses your install's star art, icons and names, matching your
  DLC and the save's mods.
- Empire territories look as they do in the game, with each empire's
  colours, emblem and name.
- Leviathans, enclaves, marauders, fallen empires and landmarks are
  marked on the map.
- Zooming in shows each system's owner, starbase, resources and fleets.
- Moving a system across a nebula's edge updates the nebula.
- Saves in Steam Cloud are badged, and saving one asks you to confirm
  first.

## [0.1.0]

### Added

- Open a Stellaris save and see its galaxy.
- Move systems, and add or cut hyperlanes, one at a time or for a whole
  selection.
- Undo and redo every edit.
- Save keeps a backup of the original, and leaves everything you didn't
  edit as it was.
- The `sgf` command-line tool makes the same edits from a terminal.
