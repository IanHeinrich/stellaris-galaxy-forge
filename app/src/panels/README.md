# `panels/`

One folder per slice of the UI: `addSystem/` (the "Add a system" window: its rows, their stars,
and the pictures, facts and options of the one highlighted), `browser/` (the dock's lists), `browseDialog/`
(the frames of the large windows over the map), `chrome/`
(the top bar, its menus, the dock frame, the status bar and the map's tool
rail), `dialogs/` (what several dialogs are made of), `file/` (the launch and open screens), `initializers/` (the initializer
browser, which picks a scenario system's initializer or adds one, with the rows, pictures and facts
of `addSystem/`), `inspector/` (the
right-hand pane), `overlays/` (dialogs, the context menu, the map tooltip,
and in `add/` the "Add a planet" window),
`savedSystems/` (My systems: the dialogs that save and rename one, and what the "Add a system"
window says of them), `search/` (the palette), `specialPicker/` (the pin of a row and the notes on a
pick, which several browse dialogs show), `starBuilder/` (the choices and the
result of the builder of a multi-star system) and `starPicker/` ("Choose a star": every star a
star slot or a shape can take, in a browse dialog). A file more than one
folder uses sits at the root of `panels/`. `ScriptSnippet` there shows every
piece of script text the app shows: the Initializer sections' groups and the
Inspector's Source tab. `ChangeList` is the numbered list of edits in the Changes
tab and under a backup on the Open screen. `Dialog.tsx` holds `Dialog` and `DialogFrame`, the
title, body and foot of buttons (Cancel first, the primary action last) every
dialog with a form uses; its rules (`.dialog*`, `button.primary`) are in
`App.css`. `dialogs/QuestionDialog.tsx` is every question and notice: Cancel first with the focus, the
yellow button last. `overlays/AskedDialog` shows what `store/questionStore` asks in one.
`dialogs/focusBack.ts` gives the focus back to what opened a dialog as it closes.
`dialogs/ProgressBar.tsx` is the one progress bar, `dialogs/folders.ts` picks the install and the mods and saves
folder, and `overlays/usePlacedBeside.ts` places a menu, a submenu or a card in the window beside what
opened it. `browseDialog/WindowFrame` is the frame of
every large window over the map: it alone says where one sits and what the keyboard does in it.
`BrowseDialog` there is the browser, with a search, groups, a list and a detail pane, `KindBrowser` that
browser for any `PickerKind` with a `window`, `BuilderDialog` the builder, with its choices on the left
and the result on the right (`overlays/builders/` holds those that aren't a folder of their own), and
`WindowFoot` the foot of a window that does one thing. `gridKeys.ts` holds the list and grid keyboards (`listStep`,
`gridStep`) and `scrollParents.ts` the walk up to the boxes that scroll.
`inspector/HoverCard.tsx` is the Inspector's hover card and
`inspector/useHoverCard.ts` its wiring.
`Boundary.tsx` keeps a failure in one part of the window from taking the rest down: `AreaBoundary`
puts a message in the place of an area, and `overlays/overlayList.ts` lists every dialog, menu and
tooltip over the map with what closes it when it fails.
`panels.css` holds `.pop-surface`, the surface every popover wears, and
`.listbox-option`, the states an option or tile of a listbox shows, and `.check-row`, a checkbox
and its words as a row to press.
The root also holds `useBodyName` (the names a body shows), `useAddSystemPreview`
(the spawn buffer drawn while a spot is offered for a new system), `StarDiagram` (a layout's stars
alone, each with its art), `StarPickers` (a star slot and the map icon picker), `useStarClassItems`
(a star class picker's rows), `initializerEntry`
(opening the initializer browser), `paintMod` (opening the Workshop pages),
`ReadLine` (the line in place of a list that is being read or couldn't be, with
"Try again"), `ReadNote` (the same under a field of an edit block) and `Select`. `PlanetIcon` sits in `inspector/`, because only its pages use it.

## Stylesheets

`App.css` keeps design tokens, element resets, the app frame (`.app`, `.main`,
`.map-area`, `.map-host`, `.top-bar`, `.status-bar`, `.dock*`) and the
primitives three or more panels use (`.badge`, `.swatch`, `.tri`, `.filter-input`,
`.muted`/`.hinted`/`.warn`/`.spacer`, `kbd`, `.progress-*`, `button.icon`,
`button.link`, and `.segmented`, a row of buttons styled from `aria-pressed`,
`aria-checked` or `aria-selected`). Everything else belongs to the folder that draws it, imported
by the components that folder owns. A folder has at most one stylesheet of its
own, nested folders included. `overlays/` is the exception, with `loading.css`
and `addWindows.css` beside `overlays.css`, `builders/builders.css` for the builders there and `add/add.css`. `technologies/` is another, with
`tree/tree.css` for its tree. `inspector/selection/` and `overlays/contextMenu/` have no
stylesheet, and `inspector/system/sections/` has none of its own. The
`panels/` root's own components, such as `IconPicker`, keep theirs in
`panels.css`.

`inspector/entity/` is the other exception, with a sheet in each of `bodies/`,
`empires/`, `leaders/`, `megastructures/` and `picker/`. Only `entity.css`
imports them, ahead of its own rules, so they load as one block in one order.
Some rules of equal specificity can meet on one element, so that order is part
of what is drawn.

## Editable fields

The inspector is the only place a value is edited. Every entity has one page
there, and a page edits only its own entity: its children are summarised
read-only and link to their own pages. List pencils open a page. A right-click
menu never changes a value a page has a field for. Paste is the exception: it
moves cut planets, and so changes the system a planet page's System field shows.

- Every editable value uses the one field style from `EditField.tsx`: an
  outlined, lightly tinted box whose pencil, chevron or swatch always shows.
  Plain text is information.
- A page puts its editable fields first, in an `EditBlock`, then an About
  block of what it only shows.
- `LockedRow` marks a value the user would expect to edit but cannot yet. Other
  read-only values carry no mark.
- A link to another page (`LinkRow`, `DrillLink`) is underlined text, never a
  box.
- A change is one op, applied as soon as the field commits. Undo takes it back,
  so there is no Apply, Cancel or edit mode.
- Prepare for a new game, on the Galaxy page, is the exception. Its rows choose
  one batch that changes many systems at once, so the player reviews it first.
  Apply writes it as one edit, and Undo takes it back.

- A planet's or a star's look is another. Its Look row says what is set, and Edit look opens a builder window
  over the map, because a model and a landscape are chosen by eye. Save changes writes it as one edit.
- So is an empire's name, flag and colours, from the button under the flag on its page.

`overlays/builders/` holds both windows. What they share is `TilePane` (a search over a `TileList`),
`Picture` (the large picture, which keeps the last one up until the next lands) and
`chosen`, which drops from a draft what is as it was.

For a planet, `LookPanes` (the model and landscape tiles, with the line that
only the look changes) and `LookResult` (the large pictures and the ring) take a `LookPlanet` and a
`PlanetLook` and give back the part that was chosen. They send no edit, so the "Choose a look" page of
`overlays/add/`, for a planet that isn't there yet, shows them too. `LookField` is the page's row, which opens `LookWindow` through
`planetLookStore`. The window reads its planet as the page does and holds only what the player chose,
so an edit made meanwhile shows in it and Save changes doesn't take that edit back. It closes when
the planet or the document goes. Its pictures come from `planetLook` in `map/system/look.ts`, the
rule the system view draws by. A star has the same window. Its large picture is the system view's own,
of that star alone (`StarPicture`), since its lights are drawn by the view and not baked.

For an empire, `EmpireLookWindow` opens through `empireLookStore`. `lib/empires/empireLook.ts` says
what a draft makes of the empire and which edit saves it. The borders beside the flag are the galaxy
map's own layers over the made-up galaxy in `map/still/borderSample.ts`, so the window sets no
border width, strength or colour of its own.

## Entity pages

`inspector/entity/` has a folder for each subject: `bodies/`, `empires/`,
`leaders/` (with species), `megastructures/` (with fleets, wormholes and ambient
objects) and `picker/`, the list and rows every picker is built from. What
several subjects share stays at its root.

Every page is made of the same parts, so a page holds only what is its own:

- `inspector/PageHead.tsx` is the head: the name or the field that edits it, the id, icon and
  badges, an action such as closing the page, and the line below. `HeadClose` is the ×. An empire's
  has a `picture`, with its button under the name.
- `entity/ReadPage.tsx` is the frame of a page that is one read of its own (leader, species,
  wormhole): its head stands while the rest is read, and says why when it can't be.
- `entity/PageBlock.tsx` is a block that stands on a read of its own. When the read fails, the
  block keeps its title, says why and has "Try again", and the rest of the page stays.
  `entity/useSystemContents.ts` and `SystemContentsLine` do the same for a page that shows
  part of its system's contents. A read that fails after an edit says so as a first one does,
  though the older answer is still held.
- `browseDialog/WallDialog.tsx` is a large window whose things are a wall of pictures, with a pane on
  the chosen one. `relics/RelicsWindow.tsx` and `leaders/LeadersWindow.tsx` are two. `browseDialog/EditFoot.tsx` is the foot of a
  window whose edits are made at once.
- `inspector/PartPage.tsx` is the frame of one part of an empire's page. The empire's page is cards
  (`entity/empires/overview/`), and each opens its part as a page above it, a `country_part` entry
  from `store/empires/countryParts.ts`, so Back, Esc and the breadcrumb lead back to the empire.
- `inspector/parts.tsx` has `BlockTitle`, `SystemLinkRow` and the rows, sections and links, and
  `entity/RowParts.tsx` has `RemoveButton` and `ConfirmLine`. `HoverRow.tsx` is a row with a
  hover card.

## Lists

`inspector/InspectorList.tsx` draws every list of rows in the inspector. The caller gives the
items, a key for each and what draws one, and may give a limit, a filter, groups and an Add
button. It shows 8 rows (`TALL_LIST_LIMIT`, 5, for tall ones) and a button for the rest, and the
filter from 10. A group has its own heading and button, and can start folded.

`useKeptScroll` opens each page at its top, and Back returns to where the page was.
`usePageFold` keeps what was opened, by page and list, through edits and the pages opened from it.
Another document starts folded.

A row an edit adds is shown past the limit and scrolled to. `store/follow/landedEdits.ts`
says which rows those are: the ones that come as an edit made on this page and selection lands, or
with an answer it had read again. A redo counts as an edit. Rows that come with a selection, a first
read, a reload or an undo are not added ones, and nor are the bodies of a new initializer or of a
system rolled again: the list starts afresh. This goes by a row's key, so a key is the row's id and
not its place in the list. `among` lists the keys where a row stands for several things, once for
each, so that another copy of a deposit counts. A list that can gain its first row stays up while it
is empty, with `empty` in its place.

`inspector/oneList.test.ts` fails on another list that cuts its rows short or has a filter of its
own, and names the few that aren't rows: tables of fields, chips and names in a sentence.

## Leader and species rows

`leaders/LeadersWindow.tsx` shows an empire's leaders, and edits the chosen one with the fields of
their own page (`entity/leaders/LeaderFields.tsx` and `LeaderTraits.tsx`). `LeaderRank.tsx` draws the
game's mark and colour for a renowned or legendary one.

`lib/leaders/speciesFamilies.ts` puts a species and its subspecies in one family, and those of one
name and one difference in traits in one row. `SpeciesVersions.tsx` draws the rows, for the empire's
Species section and a species page's Other versions.

## The body page

`inspector/entity/bodies/BodyPage.tsx` is the one page for a planet, moon or star,
in a save and in a scenario. A `BodySource` for each kind of document
(`bodySources.ts`) reads the body and the rows the page lists, and gives
the page the adapter that edits it. The page then lists its sections in
order, in the `SECTIONS` table: deposits, modifiers, anomaly, dig site,
the empires that surveyed it, a save body's flags, colony, About, moons, a scenario body's flags,
initializer and delete. Each section takes the same
`PlanetSectionProps`, and leaves itself out where it has nothing to show.
`planetOffers` says which edits the page offers. The deposit, modifier, anomaly
and dig site pickers are each a `PickerKind` (its store, its words and its
chips) given to one `EntityPicker`, which draws the button. A kind with a
`window` lists in a large window over the map, which stays open for more adds
or takes one choice. `picker/pickerWindows.tsx` lists those windows for
`overlays/overlayList.ts`, and a new kind goes there too. A kind without one,
such as ethics and resources, lists in a `PickerMenu` in place of its button.
Every row's button is made by `addButton` in `picker/pickerItem.ts`.

The sections are in folders of `bodies/`: `deposits/`, `modifiers/`, `sites/`
(anomaly and dig site), `class/` (class, size, look and star), `orbit/` (orbit,
moons and system) and `rolls/`, what a scenario leaves to chance.

`BoundsField` is a number a scenario may leave to a draw, so it edits a
`Bounds`: one field for a fixed value, or one for each end of a range.
`RadiusAngleFields` (`inspector/`) are the Radius and Angle rows of a thing
placed about a point, built on it. A page sends a geometry edit through
`useGeometryEdit` and shows the refusal beside the field.

Several bodies selected in the system view open
`inspector/selection/BodySelectionView.tsx`. Where the document's
capabilities have `edit_bodies`, its `BodySelectionFields` draws the planet page's Size, Class, Ring, Deposits
and Modifiers for all of them, with the body page's own field, row and
picker components. Their adapter, `bodiesEdits` in
`store/bodies/planetEditAdapter.ts`, sends each change as one batch. In a save it
then draws `flags/FlagSpreadBlock`, the Flags block the system selection's
"Precursors and flags" also uses, which sends each change as one batch through
`setFlagOn` in `store/flagStore.ts`. Both hold the page's lock, so a second
click sends nothing while an edit is out, and both report the line that says
what the last change did.

A system's Overview is a list of sections in `inspector/system/overviewSections.ts`,
each with the capability it needs, so a kind of document shows the sections
it supports. A row there that leads to a page with fields opens it through
`openOnOverview` (`inspector/system/`), because the tab otherwise stays the one the
list was read on.
