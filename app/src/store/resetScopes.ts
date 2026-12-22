import { useClassRollsStore } from "./classRollsStore";
import { setRollWithin } from "./detailsStore";
import { useEmpirePrecursorStore } from "./empirePrecursorStore";
import { useEntityStore } from "./entityStore";
import { useFlagStore } from "./flagStore";
import { systemRadiiOf, useGameDataStore } from "./gameDataStore";
import { useGeneratorStore } from "./generatorStore";
import { useInspectorStore } from "./inspectorStore";
import { usePlanetDataStore } from "./planetDataStore";
import { usePrepareStore } from "./prepareStore";
import { FILE_SCOPED, PICKERS } from "./resetScopes.file";
import { useSpecialPickerStore } from "./specialPickerStore";
import { useStarBuilderStore } from "./starBuilderStore";
import { useStarPickerStore } from "./starPickerStore";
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
  () => useInspectorStore.setState({ groups: {}, classPicks: {}, reveal: null }),
];

/**
 * What the loaded game data answers for. `bindStores` runs each whenever the game data loads,
 * reloads or goes away.
 */
export const GAME_DATA_SCOPED: readonly (() => void)[] = [
  () => usePlanetDataStore.getState().clear(),
  () => useGeneratorStore.getState().clear(),
  () => useSpecialPickerStore.getState().close(),
  () => useStarBuilderStore.getState().close(),
  () => useStarPickerStore.getState().close(),
  () => useInspectorStore.getState().dropPages({ bodies: true }),
  () => useInspectorStore.getState().dropClassPicks(),
  () => useClassRollsStore.getState().clear(),
  () => useFlagStore.getState().clear(),
  () => useEmpirePrecursorStore.getState().dropReads(),
  () => useEntityStore.getState().staleAllGovernments(),
  () => setRollWithin(systemRadiiOf(useGameDataStore.getState()).min_inner),
  ...PICKERS,
];
