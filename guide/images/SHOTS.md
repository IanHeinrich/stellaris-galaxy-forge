---
search: false
---
# Screenshot register

Every image in the guide, the page it is on and how to take it again
after the UI changes. Keep the file name when you retake a shot, so the
pages don't need editing.

## How the shots were taken

- `npm run tauri dev` or an installed copy, in a 1600×1000 window, dark
  theme. The current shots are from Linux, on a display of their own.
- The windows that fill the app, such as Add a system, Add a planet and
  the flag window, are shot in a 1330×880 window and cropped to the
  dialog. In a larger one their text is too small to read on the page.
- Game data from Stellaris 4.6.2 with no mods enabled. The status bar
  reads "Game data v4.6.2 · 0 mods".
- The Paint a Galaxy mod was installed but not enabled in the playset,
  which is why several dialogs show the orange "installed but not
  enabled" line. Keep that state if you retake those dialogs.
- Turn symmetry off first. It shows in every window that adds a system.
- Keep folder paths of your own out of the shot. On the Open screen,
  unfold the campaign, so its galaxy settings push the path out of view.
- The dock is 340 pixels wide. Drag its left edge to set it.
- Saved as PNG at 1x, cropped to the part of the window the page talks
  about.
- Numbered marks are not drawn into the images. A page wraps the image in
  `<Annotated>` and gives each mark's position in the image's own pixels.
  A retaken shot keeps its marks as long as the panel's layout is the
  same. If the layout moves, update the positions on the page.
- Always work on copies of the sample files in `testdata/`:
  - `4.5-day-one.sav` for every save shot unless a row says otherwise.
  - `4.4-early.paint.txt` for the Paint a Galaxy scenario shots.
  - `4.4-early.sav` for the export report and the orbit radii shot.
  - `4.4-early.scenario.txt` for the plain-scenario warning.

Several save shots follow from the same two edits on the 4.5 save. Draw
a lane from Xraneax #322 to Usksion, then add a Class M Red Giant with
no lanes at an empty spot left of the core. It is #601, named Trax Ofko
in the current shots.
The Issues, Changes and added-system shots show those edits.

## Get started

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `start/open-screen.png` | `start/open.md` | The Open screen on All, with the latest save card, Recent, Saves and the details pane | File → Open… with a copy of the 4.5 save in the game's save folder, written last so it is the newest save. The latest save card shows it, selected, and Recent leaves it out. The list shows whatever saves the machine has. |
| `start/open-mode.png` | `start/open.md`, `scenario/paint-a-galaxy.md` | "Open 4.5-day-one.sav" with Edit as save and Edit as scenario | Double-click the 4.5 save on the Open screen. Pick Edit as scenario so its checkbox shows. |
| `start/window.png` | `start/the-window.md` | The whole window, numbered by the page through `<Annotated>` | The 4.5 save with Soukias #576 selected, Tilt at 0°. Press Home, then zoom in four steps with the mouse over the core. |
| `start/file-menu.png` | `start/the-window.md` | The File menu with Open recent | Open the File menu with the Paint a Galaxy scenario open, after opening a copy of the 4.5 save, then 4.5-day-one. |
| `start/game-data-panel.png` | `start/game-data.md` | The game data menu with the install path, a chosen mods and saves folder and no mods | Shot from `npm run tauri dev` on Stellaris 4.6.2 game data. Choose a folder with Locate mods and saves folder… that holds a `save games` folder and a `dlc_load.json` with no mods enabled, then click "Game data v4.6.2 · 0 mods" in the status bar. |

## Find your way

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `map/map-zoomed-in.png` | `map/navigate.md` | The map zoomed in on names, resource counts and height rings | Zoom in on Xraneax, selected, with Names, System details and Heights on. |
| `map/search.png` | `map/search.md` | Search for "gaia" with its results and rings | Press F and type `gaia`. Crop to the top bar, the results and the map under them. |
| `map/pinned-rings.png` | `map/search.md` | The orange rings of a pinned "gaia" search | Pin `gaia` with Ctrl+Enter, close search and press Home. |
| `map/pinned-searches.png` | `map/search.md` | The Pinned tab with the "gaia" pin open | Open the Pinned tab in the dock and expand the pin. |
| `map/layers-menu.png` | `map/layers.md` | The Layers menu in a save | Open Layers in the top bar with the default layers plus Pinned searches. |

## Edit the map

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `edit/selected-system-ring.png` | `edit/select-and-move.md` | A selected system's yellow ring | Click a star and crop close around it. |
| `edit/system-inspector.png` | `edit/select-and-move.md` | A system's Overview tab | Select Soukias #576 and crop the dock below its tabs. |
| `edit/lane-drawn.png` | `edit/hyperlanes.md` | A newly drawn lane | Zoom in and drag from Xraneax's ring to Usksion. |
| `edit/lane-menu.png` | `edit/hyperlanes.md` | The right-click menu on a lane | Right-click the Usksion to Xraneax lane. |
| `edit/system-menu-save.png` | `edit/hyperlanes.md` | The right-click menu on a system in a save | Right-click Xraneax. |
| `edit/add-system-menu.png` | `edit/add-systems.md` | Add system here with Random system, the common stars, More systems…, Special systems… and Build a multi-star system… | Right-click empty space and hover Add system here. |
| `edit/star-builder.png` | `edit/add-systems.md` | The multi-star system builder | Right-click empty space, select Add system here, then Build a multi-star system…. Pick 3 stars, Two distant companions and G, M and K stars, with Join to nearby systems ticked. |
| `edit/special-picker.png` | `edit/add-systems.md` | The Add a system window at the special systems: the groups with the build button under them, rows with their stars and tags, and Seddom's picture, facts, small map and options | On the 4.5 day-one sample, right-click an empty spot just outside the galaxy's west edge, hover Add system here and select Special systems…. Click Seddom, which shows both options, and tick Join to nearby systems. Crop to the window. |
| `edit/my-systems.png` | `edit/my-systems.md` | The Add a system window at My systems, with five saved systems | On the 4.5 day-one sample, save five systems of different stars under names of your own. Right-click empty space, hover Add system here and select My systems…. Click one and tick Join to nearby systems. Crop to the window. |
| `edit/added-system-inspector.png` | `edit/add-systems.md` | An added system's page | Select #601 after adding it. |
| `edit/connect-brush-options.png` | `edit/brushes.md` | The Connect lanes brush and its options | Press C with the Size at 40 and hover the tool so its tooltip shows. |
| `edit/paint-brush-options.png` | `edit/brushes.md` | The Paint brush options | In the Paint a Galaxy scenario, press B with Size 400 and Lanes on New and nearby. Crop the option bar. |
| `edit/erase-brush-options.png` | `edit/brushes.md` | The Erase brush options | In the same scenario, press E with Size 400. Crop the option bar. |
| `edit/symmetry-control.png` | `edit/brushes.md` | The Symmetry menu | Click the Symmetry button under the tools with symmetry off. |
| `edit/symmetry-6-fold.png` | `edit/brushes.md` | 6-fold rotation guides over the whole galaxy | In the Paint a Galaxy scenario, pick Rotate 6 and the Paint brush at Size 400. Turn off Names and the Initializers layers, then press Home. |
| `edit/height-brush-options.png` | `edit/heights.md` | The Height brush in Raise mode | Press H, pick Raise, Size 40, Strength 10. Crop the option bar. |
| `edit/height-ripple-options.png` | `edit/heights.md` | The Height brush in Ripple mode | Pick Ripple with the Ripples preset, Size 40. Crop the option bar. |
| `edit/shape-pending.png` | `edit/shapes.md`, `scenario/for-mod-authors.md` | A pending circle in the scenario's empty core: gold new systems and lanes, one hollow point left out, the centre and turn handles, and the size readout | In the Paint a Galaxy scenario, turn off Names and the Initializers layers. Press O, pick Circle and Outline, tick Don't place on top of existing systems, and set Size to 100 (20% of the galaxy) with 24 systems and Lanes Off. One point lands beside an existing system. Zoom in on the circle and crop the map right of the options. |
| `edit/shape-options.png` | `edit/shapes.md` | The Shape options for a circle outline: shape buttons, Fill, Size and form, Systems, Lanes and Place | With the same circle pending, crop the options panel. |
| `edit/shape-galaxy.png` | `edit/shapes.md` | A pending Starburst galaxy beside the Shape options | Make a new blank scenario (Medium), press O, pick Galaxy, set Galaxy shape to Starburst, press Whole galaxy and drag System density to dense, with Lanes New and nearby and Generate lanes like the game ticked. Zoom out one step. Crop the map with the options and the status bar. |
| `edit/heights-ripple-tilted.png` | `edit/heights.md` | A ripple of raised and sunk systems, tilted | Drop a Ripple at Size 400 around the core, then set Tilt to 37°. |
| `edit/empires-tab.png` | `edit/empires.md` | The Empires tab | Open the Empires tab in the dock. |
| `edit/empire-page.png` | `edit/empires.md` | The player empire's page | Open Test Empire #0 from the Empires tab. Independent map colour is on in this save. |
| `edit/territory-marks.png` | `edit/empires.md` | The Territory options and the marked systems: six striped green, two striped red | On the 4.5 save, press T and zoom in on the Lishian Shard. Pick Unowned and mark Mizar and Plessis. Pick Test Empire and mark Vinh, Duhr, Crimdor, Aglcilles, Cazzabius and Kongath. Crop the tool strip, the options and the map beside them. |
| `edit/emblem-picker.png` | `edit/empires.md` | The window for an empire's name, flag and colours | On Test Empire's page, click Edit name, flag and colours. Wait for the emblems, the flag and both borders to show, then crop the window. |
| `edit/leaders.png` | `edit/empires.md` | The leaders window | Open `4.6-late.sav`, open the leaders of the Steccashian League, set Carax's rarity to the second one and Morezac's to the third, and choose Morezac. Crop to the window. |
| `edit/add-leader.png` | `edit/empires.md` | The Add a leader window | Click Add leader and choose Legendary. Crop to the window. |
| `edit/add-relic.png` | `edit/empires.md` | Adding a relic in the relics window | Open `4.6-late.sav`, open the relics of the Steccashian League, click Add relic and choose Plasmic Core. Crop to the window. |
| `edit/technologies.png` | `edit/technologies.md` | The technologies window | Open `4.6-late.sav`, open the technologies of the first empire and search for "big ships". Crop to the window. |

## Inside a system

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `system/system-view.png` | `system/system-view.md` | The system view with the dock | On the unedited save, open Xraneax #322 with nothing selected inside it and the Hyperlanes section open. Full window. |
| `system/orbit-radii.png` | `system/system-view.md` | Orbit radii in a system view | On the 4.4 save, open Amory and press 2. |
| `system/megastructures.png` | `system/system-view.md`, `system/megastructures.md` | A system with a megastructure, drawn from its game model | On the 4.5 day-one sample, add a finished Dyson Sphere to Soukias #576 and crop to the star and its inner planets. |
| `system/system-view-planet-selected.png` | `system/arrange-planets.md` | A selected planet with its radius line | In Xraneax, click Baloryz. |
| `system/planet-menu.png` | `system/arrange-planets.md` | The right-click menu on a planet | In Xraneax, select Baloryz, TF-B-63 and JQQ-1-6498, then right-click Baloryz. |
| `system/planet-page.png` | `system/planet-pages.md` | A planet's page | Click Baloryz and crop the dock. |
| `system/deposit-picker.png` | `system/deposits-and-modifiers.md` | The window that adds deposits and blockers | On Baloryz's page, click Add deposit or blocker… and click Hot Springs. Crop to the window. |
| `system/add-planet.png` | `system/arrange-planets.md` | The Add a planet window | In Xraneax, right-click empty space, select Add planet here and Choose a planet…, then click Gaia World and wait for its picture. Crop to the window. |
| `system/planet-look.png` | `system/planet-pages.md` | The window for a planet's look | On Baloryz's page, click Edit look and wait for the pictures. Crop to the window. |
| `system/guardian.png` | `system/system-view.md` | The Ether Drake in its system | Open Pleeturi #56 in the system view and crop around the star. |
| `system/edit-several-planets.png` | `system/edit-several-planets.md` | Three planets selected | In Xraneax, Ctrl-click Baloryz, TF-B-63 and JQQ-1-6498. |
| `system/belts-section.png` | `system/belts.md` | The Belts section | Xraneax's page, scrolled to Belts. |
| `system/add-megastructure-dialog.png` | `system/megastructures.md` | The Add megastructure dialog with the Dyson Sphere's finished stage picked | On a copy of `testdata/4.5-day-one.sav`, open Xraneax #322, right-click the star and select Add megastructure…. Dyson Sphere opens picked, on its finished stage. Crop to the dialog. |
| `system/add-ring-world.png` | `system/megastructures.md` | The Add megastructure dialog on Ring World, set to clear the system | On a fresh copy of the same save, right-click Xraneax #322's star, select Add megastructure…, filter for ring world and pick Ring World. Click the Ring tile, set quadrants A to D to Finished, Frame, Ruined and Damaged, and pick Clear system. Crop to the dialog. |
| `system/megastructure-drag.png` | `system/megastructures.md` | A Science Nexus dragged over a star that can't take it | On the same copy, add a finished Science Nexus to Baloryz in Xraneax #322. Drag the Nexus and hold it over the star, so the star is ringed in red and the tooltip says it can't be attached to a star. Crop to the system, from the Nexus's label down past the star's labels. |
| `system/add-equatorial-shipyard.png` | `system/megastructures.md` | The Add megastructure dialog on the Equatorial Shipyard, with the Moons choice | With Gigastructural Engineering enabled, on a late 4.6 save, open the system view of a system that has a molten planet with a moon (Boibos I). Right-click the planet, select Add megastructure…, search for equatorial and pick Equatorial Shipyard. Crop to the window. |

## Build a galaxy

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `scenario/new-scenario-dialog.png` | `scenario/make-a-scenario.md` | The New scenario dialog | File → New scenario… with the defaults. |
| `scenario/export-report.png` | `scenario/make-a-scenario.md` | The Export as scenario dialog | Open the 4.4 save and use File → Export as scenario… |
| `scenario/scenario-window.png` | `scenario/make-a-scenario.md` | A Paint a Galaxy scenario with nothing selected | Open the Paint a Galaxy scenario, press Home and hover the Tiyanki leviathan for its card. Full window. |
| `scenario/game-setup.png` | `scenario/make-a-scenario.md` | The Galaxy and Game setup sections | The same scenario with nothing selected. Crop the dock. |
| `scenario/scenario-top-bar.png` | `scenario/make-a-scenario.md` or the window page | The Scenario, Initializers and Scripts layer groups | Crop the right of the top bar in the Paint a Galaxy scenario. |
| `scenario/paint-mod-not-enabled.png` | `scenario/paint-a-galaxy.md`, `reference/troubleshooting.md` | The warning on opening a Paint a Galaxy scenario | Open the Paint a Galaxy scenario with the mod installed and not enabled. |
| `scenario/plain-scenario-warning.png` | `reference/troubleshooting.md` | The warning on opening a plain scenario | Open the plain scenario with "Don't warn me again" never ticked. |
| `scenario/spawn-point-section.png` | `scenario/spawn-points.md` | A seat's Spawn point section | In the Paint a Galaxy scenario, select Deneb #4 and crop the section. |
| `scenario/seat-choices.png` | `scenario/spawn-points.md` | The Seat list open | As above, open Seat. Sol shows "in use". |
| `scenario/scenario-system-inspector.png` | `scenario/fallen-empires-marauders-lgates.md` | A scenario system's page | Select Mar-Adetta #122, which isn't a seat, and fold its Star class, Planets and Belts sections. |
| `scenario/plain-scenario-unticked.png` | `scenario/for-mod-authors.md` | The question a plain scenario opens with, for a mod author's own file | Open a copy of `4.4-early.scenario.txt` with its first three comment lines removed, saved as `example_mod_galaxy.txt` in `map/setup_scenarios` of a folder outside the game. Crop to the dialog. |
| `scenario/mod-author-diff.png` | `scenario/for-mod-authors.md` | A VS Code inline diff with two changed position lines between comments | In the same file, add `# Core worlds` above system 0 and `# Outer rim - added in 1.2` above system 4, and commit it to git. In Galaxy Forge, set Grugmora to x 131.5, y 22.4 and Wanambis to x -188.25, then save. Open the diff in VS Code's inline view and crop lines 37 to 43. |
| `scenario/changed-on-disk-bar.png` | `scenario/for-mod-authors.md` | The bar for a scenario that changed on disk while it had unsaved edits | With that file open, make one edit and leave it unsaved, then change a comment in the file in a text editor. Crop to the bar. |
| `scenario/initializer-browser.png` | `scenario/initializers.md` | The initializer browser: the groups, rows with their stars and tags, and an example of basic_init_02 with its facts | Select Mar-Adetta and press Shift+I. basic_init_02 is its current one. The boxes on the page mark the search, the groups, the list, the example and the buttons at the foot. |
| `scenario/prepare-section.png` | `scenario/prepare.md` | Prepare for a new game | File → Prepare for a new game… with Keep everything. Crop the dock. |

## Save and avoid problems

| File | Page | Shows | How to take it |
| --- | --- | --- | --- |
| `safety/issues-tab.png` | `safety/issues.md` | The Issues tab on From my edits | After adding #601 with no lanes, open the Issues tab. |
| `safety/changes-tab.png` | `safety/undo.md` | The Changes tab with two edits | After the lane and the added system, open the Changes tab and click the second row. |
| `safety/backups.png` | `safety/saving.md` | The Backups block of a save with two backups, the older one with its edits open | Move two systems and save, then move one and save. Choose File → "Backups…" and click "2 edits". |
