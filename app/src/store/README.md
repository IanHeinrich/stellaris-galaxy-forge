# `store/`

`store/` holds the app's state and sends the edits, mostly as Zustand stores.
The folder is flat but for `pages/` and `follow/`. A file split by subject is
named `<store>.<subject>.ts`, and its tests sit beside it. `panels/README.md`
says which part of the window is drawn from which slice.

## The open document

- `fileSessionStore.ts`: opening and closing.
  `fileSessionStore.saveGate.ts` asks the questions before a save,
  `fileSessionStore.writes.ts` writes the files,
  `fileSessionStore.restore.ts` puts a backup back and
  `fileSessionStore.refresh.ts` follows the file changing on disk.
- `galaxyStore.ts`: the galaxy the core sent. `ownership.ts`, `precursors.ts`
  and `preparedMap.ts` compose what the map draws from it.
- `pages/`: what a page reads of the document. `kinds.ts` has a row for each
  kind of read, with what it asks for, its key and what makes it stale.
  `pageStore.ts` keeps the answers, and `usePage.ts` is how a page asks.
- `detailsStore.ts`: a system's bodies and roll.
- `issuesStore.ts` (with `issueNotes.ts`), `knownProblemsStore.ts`,
  `unfamiliarSaveStore.ts`: what is wrong with the file, and which edits are
  turned off.
- `resetScopes.ts`, `resetScopes.file.ts`: what a closed document or reloaded
  game data resets. `bindStores.ts` lists in order what follows what, and
  `follow/` holds each follower, by the subject that follows.

## Edits

- An edit is a plain function that calls `applyOp` in `editorEdits.ts`, or
  `runEdit` or `runAnswered` for one the core builds itself. Those queue it on
  `editQueue.ts`, show its refusal in the status bar and select what it says,
  and it resolves to whether it applied. `editRoutes.test.ts` fails on any
  other route.
- `editorStore.ts`: the selection, hover, search rings and history, with undo
  and redo.
- `symmetricEdits.ts` widens an edit under symmetry, and `placeSystems.ts`
  words and sends a placement.
- `commands.ts`: what a key press does.
- `planetEditAdapter.ts`: how a body's page and menus edit it in either kind of
  document. `planetEditAdapter.save.ts` is the save's row.
  `systemGeometry.ts` does the same for where things stand in a system.
- The galaxy map: `systemAddEdits.ts`, `positionEdits.ts`, `removalEdits.ts`,
  `laneEdits.ts`, `nebulaEdits.ts`, `brushEdits.ts` and `shapeEdits.ts`. A
  scenario's: `feZoneEdits.ts`, `marauderEdits.ts` and `headerEdits.ts`, and
  `wormholeEdits.ts` for both kinds.
- One subject each: `bodyEdits.ts`, `planetMoveStore.ts`, `planetRemoval.ts`,
  `megastructureAdd.ts`, `megastructureRemoval.ts`, `megastructureType.ts`,
  `ringWorldRemoval.ts`, `ambientObjectAdd.ts`, `placedRemoval.ts`,
  `fleetEdits.ts`, `preFtlEdits.ts`, `governmentEdits.ts`, `leaderEdits.ts`,
  `leaderDismissal.ts`, `empirePrecursorStore.ts`, `surveys.ts`,
  `systemHandover.ts`, `prepareStore.ts`.
  `confirmDeletion.ts` is the question the removals ask.

## Pickers and browsers

- `pickerSlice.ts` is what every picker on a planet's or system's page keeps,
  and `pickOneSlice.ts` what one for a single thing adds. Its list is a `Read`
  (`lib/read.ts`): waiting, failed or ready. The pickers are the
  `*PickerStore.ts` files, and `governmentPicker.ts` for the ethic and civic
  ones.
- `browseSlice.ts` is what every large browse dialog keeps, for
  `initializerBrowserStore.ts`, `specialPickerStore.ts` and
  `starPickerStore.ts`. `starBuilderStore.ts` keeps the stars of a multi-star
  system, and `specialLinks.ts` the lanes a special system would take.
- `flagStore.ts`, `flagPickerStore.ts`: the flag catalogue and flag edits.
- `browserRows.ts`, `bypassSelectors.ts`: what the dock's lists and the bypass
  blocks look up.

## Game data

- `gameDataStore.ts`: loading the install. `gameDataStore.changes.ts` follows
  the game's files changing and keeps why a part couldn't be read,
  `gameDataStore.document.ts` asks what it says of the open document, and
  `gameDataStore.names.ts` resolves names.
- `gameDataStore.registries.ts`: a row for each registry read from the game's
  files, with what it asks for, needs and gives. `registryReads.ts` is how a
  component or an action reads one that loads on first use.
- `generatorStore.ts`, `nameFormatsStore.ts`, `planetDataStore.ts`,
  `opCheckStore.ts`: one read each, kept until it goes stale.
- `modelPrewarm.ts`: asks for a document's models in the background.
- `batching.ts`, `reads.ts`: gathering requests, and dropping late replies.
  `heldRead.ts` keeps one answer for the ask last made, as an open picker does.

## The window

- `toolStore.ts`, with `toolStore.shape.ts` and `toolStore.territory.ts`: the
  tool in hand and its settings.
- `sceneStore.ts`, `inspectorStore.ts`, `mapChromeStore.ts`,
  `layoutStore.ts`: which view shows, what the Inspector looks at, the menus
  and tooltip over the map, and the dock.
- `shapePreview.ts`, `heightPreviewStore.ts`: what a pending edit would do.
- `openScreenStore.ts`, `openScreenStore.backups.ts`, `recentsStore.ts`: the
  Open screen.
- `watchlistStore.ts`, `lgateStore.ts`, `languageStore.ts`,
  `paintModStore.ts`, `updateStore.ts`, `bugReportStore.ts`,
  `scriptEditorStore.ts`: one feature each.
- `prefs.ts`, `prefKeys.ts`: what persists on this machine.
