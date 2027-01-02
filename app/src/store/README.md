# `store/`

`store/` holds the app's state and sends the edits, mostly as Zustand stores.
Its folders are by subject, and the root holds the stores every layer reads. A
file split by subject is named `<store>.<subject>.ts` and goes to the folder of
that subject, and its tests sit beside it. `panels/README.md` says which part of
the window is drawn from which slice.

## Where a file goes

- The root: the open document and what every layer reads of it, what binds and
  resets the stores, and the fixtures their tests share.
- `editor/`: edits of the galaxy map and of a scenario, the queue every edit
  runs on, symmetry, and what a tool holds and previews.
- `file/`: the Open screen, saving and restoring, and what is wrong with a file.
- `gameData/`: what is read from the install.
- `bodies/`: what a planet's or star's page reads and edits.
- `megastructures/`: megastructures, ring worlds, ambient objects and models.
- `empires/`: governments, ownership, resources and precursors of an empire,
  pre-FTLs and surveys.
- `leaders/`: leaders and their traits.
- `pickers/`: what pickers and browse dialogs share, and those whose subject has
  no folder above.
- `galaxy/`: what the dock and the galaxy map look up in the galaxy.
- `app/`: the editor itself: updates, bug reports, language, layout,
  preferences and which edits are turned off.
- `pages/`: what a page reads of the document.
- `follow/`: what follows what, by the subject that follows.

## The open document

- `fileSessionStore.ts`: opening and closing.
  `file/fileSessionStore.leave.ts` asks about unsaved changes before the document goes:
  whatever leaves it goes through `leave`, which runs the leaving in the step that finds
  nothing unsaved, and that has to stop edits as it starts,
  `file/fileSessionStore.saveGate.ts` asks the questions before a save,
  `file/fileSessionStore.writes.ts` writes the files,
  `file/fileSessionStore.restore.ts` puts a backup back and
  `file/fileSessionStore.refresh.ts` follows the file changing on disk.
- `galaxyStore.ts`: the galaxy the core sent. `empires/ownership.ts`,
  `precursors.ts` and `preparedMap.ts` compose what the map draws from it.
- `pages/kinds.ts` has a row for each kind of read, with what it asks for, its
  key and what makes it stale. `pages/pageStore.ts` keeps the answers, and
  `pages/usePage.ts` is how a page asks. `pages/pagePlace.ts` says which page and
  selection the inspector is on, and `pages/landedEditsStore.ts` counts what the
  edits made there bring it.
- `detailsStore.ts`: a system's bodies and roll.
- `issuesStore.ts` (with `issueNotes.ts`), `file/knownProblemsStore.ts`,
  `file/unfamiliarSaveStore.ts`, `file/damagedSaveStore.ts`: what is wrong with
  the file. `app/opCheckStore.ts`: which edits are turned off.
- `resetScopes.ts`, `resetScopes.file.ts`: what a closed document or reloaded
  game data resets. `bindStores.ts` lists in order what follows what, and
  `follow/` holds each follower.

## Edits

- An edit is a plain function that calls `applyOp` in `editor/editorEdits.ts`,
  or `runEdit` or `runAnswered` for one the core builds itself. Those queue it on
  `editor/editQueue.ts`, show its refusal in the status bar and select what it
  says, and it resolves to whether it applied. `editRoutes.test.ts` fails on any
  other route.
- `editor/editQueue.ts` is the one place that knows which edits were asked for and
  have not landed, and saving, closing and opening wait for it. Ask for an edit in
  the step that wants it, and read what it needs in the function given to `applyOp`,
  which runs in its turn. An edit asked for after a wait can be lost, and
  `editRoutes.test.ts` fails on one.
- `editorStore.ts`: the selection, hover, search rings and history, with undo
  and redo. `editor/editorStore.search.ts` runs the search.
- `editor/symmetricOps.ts` says which edits symmetry widens,
  `editor/symmetricEdits.ts` widens them, and `editor/placeSystems.ts` words
  and sends a placement.
- `commands.ts`: what a key press does.
- `bodies/planetEditAdapter.ts`: how a body's page and menus edit it in either
  kind of document. `bodies/planetEditAdapter.save.ts` is the save's row.
  `galaxy/systemGeometry.ts` does the same for where things stand in a system.
- The galaxy map: `editor/systemAddEdits.ts`, `editor/positionEdits.ts`,
  `editor/removalEdits.ts`, `editor/laneEdits.ts`, `editor/nebulaEdits.ts`,
  `editor/brushEdits.ts` and `editor/shapeEdits.ts`. A scenario's:
  `editor/feZoneEdits.ts`, `editor/marauderEdits.ts` and
  `editor/headerEdits.ts`, and `editor/wormholeEdits.ts` for both kinds.
- One subject each: `bodies/bodyEdits.ts`, `bodies/planetMoveStore.ts`,
  `bodies/planetRemoval.ts`, `megastructures/megastructureAdd.ts`,
  `megastructures/megastructureRemoval.ts`,
  `megastructures/megastructureType.ts`,
  `megastructures/ringWorldRemoval.ts`, `megastructures/ambientObjectAdd.ts`,
  `megastructures/placedRemoval.ts`, `empires/preFtlEdits.ts`,
  `empires/governmentEdits.ts`, `empires/empirePrecursorStore.ts`,
  `empires/surveys.ts`, `empires/systemHandover.ts`, `leaders/leaderEdits.ts`,
  `leaders/leaderDismissal.ts`, `fleetEdits.ts`, `prepareStore.ts`.
  `confirmDeletion.ts` is the question the removals ask.
- `questionStore.ts` asks a question in the app and hands back the answer. One about the
  document cancels itself when that document closes, is replaced or is read again, and when
  an edit, an undo or a redo lands. Don't ask one from inside the edit queue: its answer
  waits for the queue.
  A question that leads to an edit is asked with `askToGoOn` or `askToEdit`, which count the
  edit as asked for from the answer on.

## Pickers and browsers

- `pickers/pickerSlice.ts` is what every picker on a planet's or system's page
  keeps, and `pickers/pickOneSlice.ts` what one for a single thing adds. Its
  list is a `Read` (`lib/read.ts`): waiting, failed or ready. The pickers are
  the `*PickerStore.ts` files, each in the folder of what it picks, and
  `empires/governmentPicker.ts` for the ethic and civic ones.
  `pickers/heldRead.ts` keeps one answer for the ask last made, as an open
  picker does. A picker over a registry read with the game data gives
  `pickerSlice` the registry, and lists it again when it lands.
- `pickers/browseSlice.ts` is what every large browse dialog keeps, for
  `pickers/initializerBrowserStore.ts`, `pickers/addSystemStore.ts` and
  `pickers/starPickerStore.ts`. `pickers/addBodyStore.ts` keeps its own search and group.
  `pickers/mapPlacementStore.ts` keeps the one thing that waits for a click in the system view to
  say where it goes: a planet, a belt, a megastructure or an ambient object. `pickers/systemAdds.ts`
  says what a system's page can add, why one is off, and starts each.
  `pickers/restedRoll.ts` rolls what a window that adds something shows, once the choice has
  rested, so that what is placed is what was shown. `pickers/shownSystems.ts` is that roll of the
  first two, and their read of the special systems. `pickers/starBuilderStore.ts` keeps the
  choices of a multi-star system, and `galaxy/specialLinks.ts` the lanes a special system
  would take. `pickers/savedSystemsStore.ts` lists My systems for the "Add a system"
  window, `pickers/savedSystemActions.ts` is what that window does to one, and
  `pickers/saveSystemStore.ts` keeps the dialog that saves one.
- `flagStore.ts`, `pickers/flagPickerStore.ts`: the flag catalogue and flag
  edits.
- `browserRows.ts`, `galaxy/bypassSelectors.ts`: what the dock's lists and the
  bypass blocks look up.

## Game data

- `gameDataStore.ts`: loading the install. `gameData/gameDataStore.changes.ts`
  follows the game's files changing and keeps why a part couldn't be read,
  `gameData/gameDataStore.document.ts` asks what it says of the open document,
  and `gameData/gameDataStore.names.ts` resolves names.
- `gameData/gameDataStore.registries.ts`: a row for each registry read from the
  game's files, with what it asks for, needs and gives.
  `gameData/registryReads.ts` is how a component or an action reads one that
  loads on first use.
- `gameData/generatorStore.ts`, `gameData/nameFormatsStore.ts`,
  `bodies/planetDataStore.ts`, `app/opCheckStore.ts`: one read each, kept until
  it goes stale.
- `megastructures/modelPrewarm.ts`: asks for a document's models in the
  background.
- `batching.ts`, `reads.ts`: gathering requests, and dropping late replies.

## The window

- `toolStore.ts`, with `editor/toolStore.shape.ts` and
  `editor/toolStore.territory.ts`: the tool in hand and its settings.
- `sceneStore.ts`, `inspectorStore.ts`, `mapChromeStore.ts`,
  `app/layoutStore.ts`: which view shows, what the Inspector looks at, the menus
  and tooltip over the map, and the dock.
- `editor/shapePreview.ts`, `editor/heightPreviewStore.ts`: what a pending edit
  would do. `editor/settleSeats.ts` improves an Arrange's preview once its shape
  is left alone.
- `file/openScreenStore.ts`, `file/openScreenStore.backups.ts`,
  `file/recentsStore.ts`: the Open screen.
- `galaxy/watchlistStore.ts`, `galaxy/lgateStore.ts`, `app/languageStore.ts`,
  `file/paintModStore.ts`, `app/updateStore.ts`, `app/bugReportStore.ts`,
  `scriptEditorStore.ts`: one feature each.
- `app/prefs.ts`, `app/prefKeys.ts`: what persists on this machine.
