import { useEmpirePrecursorStore } from "./empires/empirePrecursorStore";
import { useFlagStore } from "./flagStore";
import { useGeneratorStore } from "./gameData/generatorStore";
import { useInspectorStore } from "./inspectorStore";
import { useLandedEdits } from "./pages/landedEditsStore";
import { usePageStore } from "./pages/pageStore";
import { usePlanetDataStore } from "./bodies/planetDataStore";
import { usePrepareStore } from "./prepareStore";
import { FILE_SCOPED, pickers } from "./resetScopes.file";
import { useAddBodyStore } from "./pickers/addBodyStore";
import { useMapPlacementStore } from "./pickers/mapPlacementStore";
import { useAddSystemStore } from "./pickers/addSystemStore";
import { useInitializerBrowserStore } from "./pickers/initializerBrowserStore";
import { useStarBuilderStore } from "./pickers/starBuilderStore";
import { useStarPickerStore } from "./pickers/starPickerStore";
import { useToolStore } from "./toolStore";

/**
 * What belongs to the open document: what was read from its file, Prepare's choices and the map's
 * tilt. `bindStores` runs each whenever another document starts opening or none is left.
 */
export const DOCUMENT_SCOPED: readonly (() => void)[] = [
  ...FILE_SCOPED,
  () => usePrepareStore.getState().reset(),
  () => useToolStore.getState().setTilt(0),
  () => useToolStore.getState().dropShape(),
  () => useToolStore.getState().resetTerritory(),
  () => useLandedEdits.setState({ brought: 0 }),
  () => useInspectorStore.setState({ groups: {}, classPicks: {}, reveal: null }),
];

/**
 * What the loaded game data answers for. `bindStores` runs each whenever the game data loads,
 * reloads or goes away.
 */
export const GAME_DATA_SCOPED: readonly (() => void)[] = [
  () => usePlanetDataStore.getState().noteGameData(),
  () => useGeneratorStore.getState().clear(),
  () => useAddBodyStore.getState().noteGameData(),
  () => void useMapPlacementStore.getState().drop(),
  () => useAddSystemStore.getState().noteGameData(),
  () => useInitializerBrowserStore.getState().noteGameData(),
  () => useStarBuilderStore.getState().noteGameData(),
  () => useStarPickerStore.getState().noteGameData(),
  () => useInspectorStore.getState().dropClassPicks(),
  () => useFlagStore.getState().clear(),
  () => useEmpirePrecursorStore.getState().dropReads(),
  () => usePageStore.getState().noteGameData(),
  () => pickers().forEach((picker) => picker.getState().noteGameData()),
];
